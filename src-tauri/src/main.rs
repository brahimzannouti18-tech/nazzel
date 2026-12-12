#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::thread;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, State,
};

// ---------------------------------------------------------------- state

#[derive(Clone, Serialize)]
struct Job {
    id: String,
    title: String,
    mode: String,
    status: String, // queued | downloading | processing | paused | done | error
    percent: f64,
    speed: String,
    eta: String,
    file: Option<String>,
    error: Option<String>,
}

#[derive(Serialize, Deserialize, Clone)]
struct Settings {
    net: String,       // wifi | both | mobile
    cookies: String,   // "" | chrome | firefox | edge | brave
    out_dir: String,   // "" = <Videos>\Nazzel
    fragments: u8,     // parallel connections
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            net: "both".into(),
            cookies: String::new(),
            out_dir: String::new(),
            fragments: 8,
        }
    }
}

struct AppState {
    jobs: Mutex<HashMap<String, Job>>,
    order: Mutex<Vec<String>>,
    children: Mutex<HashMap<String, Child>>,
    settings: Mutex<Settings>,
    settings_path: Mutex<PathBuf>,
}

// ---------------------------------------------------------------- helpers

fn bin_dir(app: &AppHandle) -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join("bin");
            if candidate.join("yt-dlp.exe").exists() || candidate.join("yt-dlp").exists() {
                return candidate;
            }
            return dir.to_path_buf();
        }
    }
    let _ = app;
    PathBuf::from(".")
}

fn tool(app: &AppHandle, name: &str) -> PathBuf {
    let dir = bin_dir(app);
    let exe = dir.join(format!("{}.exe", name));
    if exe.exists() {
        return exe;
    }
    let plain = dir.join(name);
    if plain.exists() {
        return plain;
    }
    PathBuf::from(name)
}

fn out_dir(settings: &Settings) -> PathBuf {
    if !settings.out_dir.trim().is_empty() {
        return PathBuf::from(settings.out_dir.trim());
    }
    let base = std::env::var("USERPROFILE").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join("Videos").join("Nazzel")
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Link {
    Wifi,
    Wired,
    Mobile,
    Unknown,
}

// Link detection is cached for a few seconds: run_job asks for it on every line the
// engine prints, and spawning a process per line would be wasteful.
static LINK_CACHE: Mutex<(u64, Link)> = Mutex::new((0, Link::Unknown));

fn detect_link() -> Link {
    // Windows only. NDIS media-type names ("802.11", "802.3", "Mobile Broadband") are
    // fixed English strings on every Windows locale, unlike netsh's translated labels.
    let script = "(Get-NetAdapter -Physical | Where-Object {$_.Status -eq 'Up'} |                   ForEach-Object {$_.MediaType}) -join ','";
    let out = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", script])
        .output();
    if let Ok(o) = out {
        if o.status.success() {
            let text = String::from_utf8_lossy(&o.stdout).to_lowercase();
            let text = text.trim();
            if text.contains("802.11") || text.contains("wireless") {
                return Link::Wifi;
            }
            if text.contains("802.3") || text.contains("ethernet") {
                return Link::Wired;
            }
            if text.contains("mobile") || text.contains("wwan") {
                return Link::Mobile;
            }
        }
    }
    Link::Unknown
}

fn link() -> Link {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut cache = match LINK_CACHE.lock() {
        Ok(c) => c,
        Err(_) => return detect_link(),
    };
    if cache.0 != 0 && now.saturating_sub(cache.0) < 5 {
        return cache.1;
    }
    let detected = detect_link();
    *cache = (now, detected);
    detected
}

// "wifi" means "unmetered only": Wi-Fi and a wired connection both qualify, because a
// desktop on Ethernet is not on mobile data. Only mobile data is held back.
// Detection failure counts as allowed, so a machine we cannot read never stalls a job.
fn allowed_now(net: &str) -> bool {
    match net {
        "wifi" => link() != Link::Mobile,
        "mobile" => link() == Link::Mobile || link() == Link::Unknown,
        _ => true,
    }
}

fn ytdlp_base(app: &AppHandle) -> Command {
    let mut cmd = Command::new(tool(app, "yt-dlp"));
    cmd.arg("--no-warnings")
        .arg("--no-playlist")
        .arg("--newline")
        .arg("--ignore-config")
        .arg("--socket-timeout").arg("30")
        .arg("--retries").arg("10")
        .arg("--continue")
        .arg("--no-mtime");
    let ff = tool(app, "ffmpeg");
    if ff.exists() {
        if let Some(dir) = ff.parent() {
            cmd.arg("--ffmpeg-location").arg(dir);
        }
    }
    cmd
}

fn push_job(state: &AppState, app: &AppHandle, job: Job) {
    let id = job.id.clone();
    if let Ok(mut jobs) = state.jobs.lock() {
        jobs.insert(id.clone(), job.clone());
    }
    if let Ok(mut order) = state.order.lock() {
        if !order.contains(&id) {
            order.insert(0, id.clone());
        }
    }
    let _ = app.emit("job", &job);
}

fn update_job(state: &AppState, app: &AppHandle, id: &str, f: impl FnOnce(&mut Job)) {
    if let Ok(mut jobs) = state.jobs.lock() {
        if let Some(job) = jobs.get_mut(id) {
            f(job);
            let snapshot = job.clone();
            drop(jobs);
            let _ = app.emit("job", &snapshot);
        }
    }
}

// ---------------------------------------------------------------- commands

#[tauri::command]
fn app_info(app: AppHandle, state: State<AppState>) -> serde_json::Value {
    let settings = state.settings.lock().map(|s| s.clone()).unwrap_or_default();
    let version = Command::new(tool(&app, "yt-dlp"))
        .arg("--version")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "not found".to_string());
    serde_json::json!({
        "app": env!("CARGO_PKG_VERSION"),
        "engine": version,
        "ffmpeg": tool(&app, "ffmpeg").exists(),
        "platform": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "out_dir": out_dir(&settings).to_string_lossy().to_string(),
    })
}

#[tauri::command]
fn probe(app: AppHandle, url: String) -> Result<String, String> {
    let out = ytdlp_base(&app)
        .arg("-J")
        .arg("--skip-download")
        .arg(&url)
        .output()
        .map_err(|e| format!("engine: {}", e))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).to_string();
        let tail: Vec<&str> = err.lines().rev().take(3).collect();
        return Err(tail.into_iter().rev().collect::<Vec<_>>().join(" | "));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

#[tauri::command]
fn start_download(
    app: AppHandle,
    state: State<AppState>,
    url: String,
    title: String,
    mode: String,
    height: u32,
    container: String,
    audio_format: String,
    upscale: bool,
) -> Result<String, String> {
    let id = format!("j{}", std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0));
    let job = Job {
        id: id.clone(),
        title: if title.trim().is_empty() { url.clone() } else { title },
        mode: mode.clone(),
        status: "queued".into(),
        percent: 0.0,
        speed: String::new(),
        eta: String::new(),
        file: None,
        error: None,
    };
    push_job(state.inner(), &app, job);

    let settings = state.inner().settings.lock().map(|s| s.clone()).unwrap_or_default();
    let dir = out_dir(&settings);
    let _ = std::fs::create_dir_all(&dir);
    let template = dir.join("%(title).80s [%(id)s].%(ext)s");

    let mut cmd = ytdlp_base(&app);
    if !settings.cookies.trim().is_empty() {
        cmd.arg("--cookies-from-browser").arg(settings.cookies.trim());
    }
    if mode == "audio" {
        cmd.arg("-f").arg("ba/b")
            .arg("-x")
            .arg("--audio-format").arg(&audio_format)
            .arg("--audio-quality").arg("0")
            .arg("--embed-metadata");
        if tool(&app, "ffmpeg").exists() {
            cmd.arg("--embed-thumbnail");
        }
    } else {
        let h = height.max(1);
        if upscale {
            cmd.arg("-f").arg("bv*+ba/b");
        } else {
            cmd.arg("-f").arg(format!("bv*[height<={0}]+ba/b[height<={0}]/b", h));
        }
        if container == "mkv" {
            cmd.arg("--merge-output-format").arg("mkv");
        } else if container != "original" {
            cmd.arg("--merge-output-format").arg("mp4")
                .arg("--remux-video").arg("mp4");
        }
    }
    cmd.arg("--concurrent-fragments").arg(settings.fragments.to_string())
        .arg("--progress-template")
        .arg("download:PROG|%(progress._percent_str)s|%(progress._speed_str)s|%(progress._eta_str)s|%(progress.downloaded_bytes)s|%(progress.total_bytes_estimate)s")
        .arg("--print").arg("after_move:filepath")
        .arg("-o").arg(&template)
        .arg(&url)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    let args: Vec<String> = cmd.get_args().map(|a| a.to_string_lossy().to_string()).collect();
    let program = cmd.get_program().to_string_lossy().to_string();
    let net = settings.net.clone();
    let dir2 = dir.clone();
    let id2 = id.clone();
    let app2 = app.clone();
    thread::spawn(move || {
        run_job(app2, id2, program, args, net, dir2);
    });

    Ok(id)
}

fn run_job(app: AppHandle, id: String, program: String, args: Vec<String>, net: String, dir: PathBuf) {
    let mut attempt: u32 = 0;
    loop {
        if !allowed_now(&net) {
            let _ = app.emit("stage", serde_json::json!({"id": id, "stage": "paused"}));
            thread::sleep(Duration::from_secs(3));
            continue;
        }
        attempt += 1;
        let child = Command::new(&program)
            .args(&args)
            .current_dir(&dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        let mut child = match child {
            Ok(c) => c,
            Err(e) => {
                let _ = app.emit("finished", serde_json::json!({
                    "id": id, "file": null, "error": format!("cannot start the engine: {}", e)
                }));
                return;
            }
        };
        let stdout = match child.stdout.take() {
            Some(s) => s,
            None => return,
        };
        let mut final_path: Option<String> = None;
        let mut err_buf: Vec<String> = Vec::new();
        let mut policy_paused = false;

        for line in BufReader::new(stdout).lines().flatten() {
            if !allowed_now(&net) {
                policy_paused = true;
                let _ = child.kill();
                break;
            }
            let line = line.trim().to_string();
            if let Some(rest) = line.strip_prefix("PROG|") {
                let parts: Vec<&str> = rest.split('|').collect();
                let pct = parts.get(0)
                    .and_then(|v| v.trim().trim_end_matches('%').trim().parse::<f64>().ok())
                    .unwrap_or(0.0);
                let speed = parts.get(1).unwrap_or(&"").trim().to_string();
                let eta = parts.get(2).unwrap_or(&"").trim().to_string();
                let _ = app.emit("progress", serde_json::json!({
                    "id": id, "percent": pct, "speed": speed, "eta": eta
                }));
                continue;
            }
            if line.starts_with("[Merger]") || line.starts_with("[ExtractAudio]")
                || line.starts_with("[VideoConvertor]") || line.starts_with("[Metadata]")
            {
                let _ = app.emit("stage", serde_json::json!({"id": id, "stage": "processing"}));
                continue;
            }
            if line.len() > 3 && line.chars().nth(1) == Some(':') {
                final_path = Some(line.clone());
                continue;
            }
            if !line.is_empty() {
                err_buf.push(line);
                if err_buf.len() > 8 {
                    err_buf.remove(0);
                }
            }
        }
        let _ = child.wait();

        if policy_paused {
            let _ = app.emit("stage", serde_json::json!({"id": id, "stage": "paused"}));
            thread::sleep(Duration::from_secs(3));
            continue;
        }
        if final_path.is_none() && attempt < 2 {
            // One automatic retry with --continue before reporting a failure.
            thread::sleep(Duration::from_secs(2));
            continue;
        }
        let _ = app.emit("finished", serde_json::json!({
            "id": id,
            "file": final_path,
            "error": if final_path.is_none() { Some(err_buf.join(" | ")) } else { None }
        }));
        return;
    }
}

#[tauri::command]
fn jobs(state: State<AppState>) -> String {
    let order = state.order.lock().map(|o| o.clone()).unwrap_or_default();
    let jobs = state.jobs.lock().map(|j| j.clone()).unwrap_or_default();
    let list: Vec<Job> = order.iter().filter_map(|id| jobs.get(id).cloned()).collect();
    serde_json::to_string(&list).unwrap_or_else(|_| "[]".into())
}

#[tauri::command]
fn cancel(state: State<AppState>, id: String) {
    if let Ok(mut children) = state.children.lock() {
        if let Some(child) = children.get_mut(&id) {
            let _ = child.kill();
        }
        children.remove(&id);
    }
    if let Ok(mut jobs) = state.jobs.lock() {
        if let Some(job) = jobs.get_mut(&id) {
            job.status = "error".into();
            job.error = Some("cancelled".into());
        }
    }
}

#[tauri::command]
fn get_settings(state: State<AppState>) -> Settings {
    state.settings.lock().map(|s| s.clone()).unwrap_or_default()
}

#[tauri::command]
fn set_settings(app: AppHandle, state: State<AppState>, settings: Settings) -> bool {
    if let Ok(mut current) = state.settings.lock() {
        *current = settings.clone();
    }
    if let Ok(path) = state.settings_path.lock() {
        let _ = std::fs::write(&*path, serde_json::to_string_pretty(&settings).unwrap_or_default());
    }
    let _ = app.emit("settings", &settings);
    true
}

#[tauri::command]
fn network_state() -> String {
    match link() {
        Link::Wifi => "wifi".into(),
        Link::Wired => "wired".into(),
        Link::Mobile => "mobile".into(),
        Link::Unknown => "unknown".into(),
    }
}

#[tauri::command]
fn open_folder(path: String) -> bool {
    Command::new("explorer").arg(path).spawn().is_ok()
}

// ---------------------------------------------------------------- app

fn show_main(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _argv, _cwd| show_main(app)))
        .manage(AppState {
            jobs: Mutex::new(HashMap::new()),
            order: Mutex::new(Vec::new()),
            children: Mutex::new(HashMap::new()),
            settings: Mutex::new(Settings::default()),
            settings_path: Mutex::new(PathBuf::from("settings.json")),
        })
        .invoke_handler(tauri::generate_handler![
            app_info, probe, start_download, jobs, cancel,
            get_settings, set_settings, network_state, open_folder
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let dir = handle.path().app_config_dir().unwrap_or_else(|_| PathBuf::from("."));
            let _ = std::fs::create_dir_all(&dir);
            let path = dir.join("settings.json");
            if let Some(state) = handle.try_state::<AppState>() {
                if let Ok(text) = std::fs::read_to_string(&path) {
                    if let Ok(parsed) = serde_json::from_str::<Settings>(&text) {
                        if let Ok(mut s) = state.settings.lock() { *s = parsed; }
                    }
                }
                if let Ok(mut p) = state.settings_path.lock() { *p = path; }
            }

            let open = MenuItem::with_id(app, "open", "Open Nazzel", true, None::<&str>)?;
            let folder = MenuItem::with_id(app, "folder", "Downloads folder", true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open, &folder, &sep, &quit])?;

            let _tray = TrayIconBuilder::with_id("main-tray")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("نزّل — Nazzel")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main(app),
                    "folder" => {
                        let settings = app.try_state::<AppState>()
                            .and_then(|s| s.settings.lock().ok().map(|g| g.clone()))
                            .unwrap_or_default();
                        let dir = out_dir(&settings);
                        let _ = Command::new("explorer").arg(dir).spawn();
                    }
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main(tray.app_handle());
                    }
                })
                .build(app)?;

            // Keep the network policy honest: tell the UI when it changes.
            let watcher = app.handle().clone();
            thread::spawn(move || {
                let mut last = String::new();
                loop {
                    thread::sleep(Duration::from_secs(4));
                    let now = network_state();
                    if now != last {
                        last = now.clone();
                        let _ = watcher.emit("network", serde_json::json!({"state": now}));
                    }
                }
            });

            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running Nazzel");
}
