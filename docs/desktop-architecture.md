# Nazzel Desktop — audit and proposed architecture

**Version:** 2 — 12 December 2026 (v1: audit + core architecture; v2 adds the UI system, the two Enhancement Studios, the players, the scheduler, the media library, Android parity, and an honest account of what enhancement can actually do on 4 GB of RAM)
**Status:** proposal for approval. Nothing in this document is built yet.
**Product:** «نزّل» / Nazzel — Windows desktop media downloader and manager, with browser integration.

---

## ملخص بالعربية

المنتج الأساسي غادي يكون برنامج ويندوز حقيقي كيتنصب بمثبت، كيخدم بوحدو بلا متصفح، وكيتعامل معاه المتصفح عبر Native Messaging.
المرحلة الأولى: محرك التحميل + الواجهة + التري + المثبت + خط البناء على GitHub Actions.
المرحلة الثانية: إضافات Chrome/Edge/Firefox + الشريط الطاير + قائمة كليك يمين.
المرحلة الثالثة: التحويل بالجملة، الترجمة، المكتبة، التحديث التلقائي.
المرحلة الرابعة (ماشي دابا): AI Enhancement Studio والمعالجة المرتبطة بحرارة المعالج.

---

## 1. Audit — what exists today and what is reusable

### 1.1 What is already built

| Asset | State | Reusable for desktop? |
|---|---|---|
| `app.py` — local HTTP server + job queue + yt-dlp/ffmpeg driver | Working, tested with real downloads (video, audio, upscale, parallel fragments) | **Logic yes.** The queue, progress parsing, format selection, cookie handling and error mapping port directly. The HTTP layer is throwaway. |
| `static/` — UI (AR/FR/EN, dark/light, quality grid, audio formats, settings, jobs) | Working, visually checked | **Yes, mostly as-is.** It is plain HTML/CSS/JS with a small `api()` layer. Swapping that layer for a desktop bridge is a contained change. |
| `extension/` — MV3 extension (content bar, service worker, popup) | Written, bar rendered and checked | **Partly.** Detection + bar UI carry over. The transport changes from `fetch(http://localhost)` to `chrome.runtime.sendNativeMessage`. Firefox needs an MV2/MV3 variant with `browser.*` and a native manifest. |
| Android APKs (`ma.nazzel.app`, `ma.nazzel.standalone`) | Built, signed, published | **No for desktop.** The standalone APK is the future companion; it already contains a working on-device engine design (NewPipe Extractor + tikwm) worth keeping. |
| Icon set (logo C, all densities, adaptive, favicon, PWA) | Done | **Yes.** `.ico`, `.png`, installer icon. |
| Release pipeline on GitHub (public repo, tags, release assets, anonymous download verified) | Working | **Yes.** Same repo, same pattern; the installer becomes an asset of the desktop release. |
| README (AR/FR/EN), `.gitignore`, hygiene rules | Done | **Yes.** |
| Language strings (AR/FR/EN, Darija-flavoured Arabic) | Done in the web UI | **Yes**, lift the dictionaries. |

### 1.2 What does not exist and must be built

- A Windows-native shell: tray, autostart, single instance, native menus, notifications.
- A native messaging host and its registration for three browsers.
- An installer and uninstaller, with shortcuts and (optionally) a protocol handler.
- An update mechanism.
- A real download engine process with pause/resume that survives app restarts and network loss.
- Batch/converter pipeline, subtitle handling, media library, duplicate detection.
- Everything in the spec's §7 hardware/resource management beyond a settings toggle.

### 1.3 Honest note on what "tested" means here

The current project has been verified by running it: real downloads from real URLs, file delivery, UI rendered and inspected, APK built and signed, release assets downloaded anonymously. There is **no Windows machine and no Windows toolchain in this environment**. Every Windows claim in this document is a plan, not a result, until the CI pipeline produces an installer and someone runs it.

---

## 2. Platform and stack decision

### 2.1 The constraint that decides it

The spec asks for Windows 10, **4 GB RAM**, older Intel CPUs, integrated graphics, limited storage. That rules out Electron as the primary shell: a bundled Chromium costs ~150 MB on disk and 150–250 MB idle RAM before any download runs.

### 2.2 Recommendation: Tauri 2 (Rust shell + WebView2)

| Criterion | Tauri 2 | Electron | .NET 8 WPF |
|---|---|---|---|
| Installer size | 6–12 MB + sidecars | 80–150 MB | 15–25 MB |
| Idle RAM | 60–100 MB | 150–250 MB | 50–80 MB |
| UI reuse from current project | **Direct** (same HTML/CSS/JS) | Direct | Rewrite in XAML |
| Tray / autostart / single instance | Built in | Built in | Built in |
| Native messaging host | Small Rust binary | Small Node binary | Small C# binary |
| CI on `windows-latest` | Rust preinstalled, works | Works | Works |
| Risk | Rust learning curve, WebView2 dependency | Heavy footprint | Full UI rewrite, but most native |

**Decision:** Tauri 2. WebView2 is present on Windows 11 and on Windows 10 from the Evergreen runtime (already installed on the overwhelming majority of updated machines); the installer will include the bootstrapper for the rest.

**Fallback if Tauri blocks progress in phase 0:** switch the shell to .NET 8 WPF and keep the same engine and native-messaging design; the UI would be rebuilt in XAML. This is a shell swap, not an architecture change.

### 2.3 Components

```
┌───────────────────────────── Nazzel Desktop (per-user install) ─────────────────────────────┐
│                                                                                              │
│  nazzel-ui        Tauri window(s) + WebView2  →  the existing HTML/CSS/JS UI                 │
│      │  IPC (tauri commands)                                                                 │
│  nazzel-core      Rust service: job queue, settings, SQLite, file ops, tray, autostart        │
│      │  child processes                                                                      │
│  yt-dlp.exe       sidecar, versioned, updatable                                              │
│  ffmpeg.exe       sidecar, static build, with ffprobe                                        │
│                                                                                              │
│  nazzel-nmh.exe   native messaging host (tiny, no UI)  ←  Chrome / Edge / Firefox extensions  │
└──────────────────────────────────────────────────────────────────────────────────────────────┘
```

- **One process tree.** The UI and core live in the same app process; the core spawns yt-dlp/ffmpeg as children and owns their lifetime.
- **Single instance** enforced with a named mutex; a second launch focuses the running window and forwards the URL/arguments over the local IPC channel.
- **Browser extensions never talk to a socket directly.** They talk to `nazzel-nmh.exe` over stdio (native messaging), and the host forwards to the running app over a loopback channel with a per-install token. This is the only design that works the same in Chrome, Edge and Firefox without CORS or localhost-exposure problems.

---

## 3. Engine: yt-dlp and ffmpeg

- **Bundled, not downloaded at first run.** `yt-dlp.exe` (~17 MB) and `ffmpeg.exe`+`ffprobe.exe` (~80 MB combined, static) ship inside the installer under `resources/bin/`.
- **Versioned and replaceable.** `resources/bin/manifest.json` records versions and SHA-256. A background updater can replace `yt-dlp.exe` without touching the installer (yt-dlp ships nightly; a stale binary is the single most common cause of "it stopped working").
- **ffmpeg builds** from a pinned static release (gyan.dev or BtbN), checksum-verified at build time in CI, licence notices included in the installer.
- **Invocation model.** The core builds the argument vector, never a shell string. Progress is read from `--progress-template` lines (the exact format already used and tested in `app.py`), plus `--print after_move:filepath` for the final path.
- **Cancellation and resume.** Jobs are killed by process-group, and `--continue` resumes partial files. Download state lives in SQLite so a restart resumes the queue.
- **Pause/resume** is implemented by suspending the child process (`NtSuspendProcess` via the `windows` crate) or, more portably, by killing and resuming with `--continue`; both are tested in phase 1 and the better one kept.
- **DRM is explicitly out of scope.** Anything that requires decryption is refused with a clear message; this is a legal boundary, not a technical gap.

---

## 4. Native messaging host

- **Binary:** `nazzel-nmh.exe` — a few hundred KB, no UI, no dependencies. Reads length-prefixed JSON on stdin, writes length-prefixed JSON on stdout (Chrome/Edge/Firefox protocol).
- **Registration (per user, no admin):**
  - Chrome: `HKCU\Software\Google\Chrome\NativeMessagingHosts\com.nazzel.host` → path to `com.nazzel.host.json`
  - Edge: `HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.nazzel.host`
  - Firefox: `HKCU\Software\Mozilla\NativeMessagingHosts\com.nazzel.host` (manifest with `allowed_extensions`)
  - The installer writes these keys; the uninstaller removes them.
- **Security:** the host manifest lists only the published extension IDs (`allowed_origins`). The host rejects any message from an unlisted origin, and forwards to the app only over the loopback channel with the per-install token. No arbitrary command execution: the host accepts a closed set of message types (`probe`, `enqueue`, `status`, `ping`).
- **Message types (v1):**
  - `probe {url}` → `{title, duration, thumbnails, formats[{id,height,fps,ext,vcodec,acodec,filesize}], subtitles[]}`
  - `enqueue {url, formatId, mode, container, audioFormat, subtitles[]}` → `{jobId}`
  - `status {jobId}` → `{state, percent, speed, eta}`
- **Extension behaviour:** content script detects `<video>`, `og:video`, and known host patterns; shows a small badge near the player and in the toolbar; the panel is rendered by the extension (not injected into the page) so it cannot be broken by page CSS; it lists resolutions, formats, estimated sizes, durations, subtitle tracks, and video-only/audio-only.

---

## 5. Windows integration

| Feature | Approach |
|---|---|
| Tray | Tauri tray icon with menu: open, pause all, resume all, recent, settings, quit. Close-to-tray configurable. |
| Background execution | Tray-resident process; downloads continue with all windows closed. |
| Start with Windows | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` entry with `--minimized`; toggle in settings. |
| Clipboard monitor | Opt-in. Polls `GetClipboardSequenceNumber` (cheap, no hooks); on a change, matches the URL against supported hosts; shows a toast with "Download". |
| Drag and drop | URLs and files onto the window; files enter the converter/batch pipeline. |
| Context menu | `HKCU\Software\Classes\*\shell\Nazzel` for files (convert/extract audio), `...\Directory\shell` for folders (batch), and a URL handler via the `nazzel://` protocol. Per-user, no admin, removed cleanly on uninstall. |
| Notifications | Windows toast via the Tauri notification plugin. |
| Portable mode | A `portable.flag` next to the exe switches settings/DB/downloads to the app folder and skips registry writes. |
| Updates | Tauri updater: signed `latest.json` published as a release asset; the app checks on start and every 24 h, downloads in the background, installs on restart. |
| Multiple windows | Each window is an independent "workspace" with its own route; the queue is shared and shown in all of them. |

---

## 6. Installer

- **Inno Setup** (per-user, `PrivilegesRequired=lowest`): installs to `%LOCALAPPDATA%\Nazzel`, no UAC, uninstaller registered in Add/Remove Programs, Start-menu entry, optional desktop shortcut, optional "start with Windows", WebView2 bootstrapper if missing, protocol handler registration, native-messaging registration, and a checkbox to open the extension install pages.
- **Silent switches** for enterprise-ish use: `/SILENT /NORESTART`.
- **Uninstall** removes program files, shortcuts, registry keys and the native-messaging manifests; **keeps** user downloads and asks about settings.
- **Signing:** unsigned installers trigger SmartScreen. Options, in order of preference: (a) an OV/EV code-signing certificate (~$200–400/yr, EV clears SmartScreen immediately); (b) Azure Trusted Signing if his account qualifies; (c) ship unsigned for phase 1 and document the "More info → Run anyway" step honestly. I will not pretend an unsigned installer is frictionless.

---

## 7. Build and release pipeline (GitHub Actions)

This is the part that makes the whole plan possible without a Windows machine here.

```yaml
name: desktop-release
on:
  push:
    tags: ['desktop-v*']
  workflow_dispatch:
jobs:
  windows:
    runs-on: windows-latest
    steps:
      - checkout
      - setup-node + npm ci + build web UI (existing static/)
      - setup Rust (rustup target x86_64-pc-windows-msvc)
      - fetch pinned yt-dlp.exe + ffmpeg/ffprobe, verify SHA-256
      - cargo tauri build            # produces nazzel.exe + MSI/NSIS bundle
      - iscc installer.iss           # Inno Setup (choco install innosetup)
      - sign (optional, if a certificate secret exists)
      - upload artifact + create/attach release asset
```

- **Runner cost:** public repository → GitHub-hosted runners are free; `windows-latest` is a 4-core/16 GB machine, enough for Tauri builds in ~10–15 minutes.
- **Verification done before writing this document:** the path was exercised on his account (see the note at the end of §9) — `windows-latest` runs, artifacts upload, and release assets download anonymously.
- **Versioning:** `desktop-v1.0.0` tags; the installer asset is `Nazzel-Setup-1.0.0.exe`; `latest.json` for the updater.

---

## 8. Data and settings

- **SQLite** (bundled via rusqlite) for jobs, history, library entries, presets.
- Files on disk under `%LOCALAPPDATA%\Nazzel\` (`downloads\`, `cache\`, `logs\`, `nazzel.db`).
- No telemetry, no account, no cloud. Settings exportable as JSON.


---

## 8b. Interface and experience

The product has to look like paid software, not like a web page in a frame.

- **Design system.** One token set (colour, spacing, radius, elevation, motion) shared by every screen, so nothing drifts. Two themes (dark default, light), both contrast-checked to WCAG AA.
- **Languages.** Arabic (RTL, Darija-flavoured), French, English. RTL is not a mirror hack: logical properties throughout, mirrored icons where direction matters, Arabic-first numerals where he prefers them. Language switch needs no restart.
- **Layout.** Responsive from 1024 px windows down to a 380 px narrow window: the sidebar collapses to icons, tables become cards. The app is usable on a small laptop screen.
- **Dashboard.** Customisable cards (active downloads, recent files, disk space, engine version, quick paste). Cards can be hidden and reordered; the arrangement is remembered.
- **Motion.** Short, purposeful transitions only: 120–200 ms, ease-out, no bouncing, no parallax. Everything respects a "reduce motion" setting, and the app stays responsive while a download runs — animation never blocks the queue.
- **Progress.** Every long action shows three things: what is happening, how far along, and what happens next. No spinner without a label, no progress bar that sits at 99%.
- **Settings.** Grouped by task (Downloads, Network, Conversion, Appearance, Language, Extensions, Advanced), searchable, with "restore defaults" per group. Nothing destructive without an inline confirmation.
- **Accessibility.** Full keyboard navigation, visible focus rings, screen-reader labels on every control, no colour-only status.

## 8c. Enhancement — what is real and what is not

This is the part where a promise is easiest to break, so it is written plainly.

**Audio Enhancement Studio** (default, ffmpeg-based, runs on a 4 GB machine in real time or faster):
- Noise reduction: `afftdn` (spectral denoise, tunable noise floor) and `arnndn` with a small RNNoise model (2 MB, CPU-only, genuinely fast).
- Wind removal: high-pass + adaptive `afftdn` profile tuned for low-frequency gusts.
- Hum removal: `bandreject`/`equalizer` at 50 Hz and 60 Hz plus harmonics.
- Echo reduction: `aecho` inverse shaping plus `adeclick`/`adeclip` for transient damage; true de-reverb needs a model and is listed under opt-in.
- Voice clarity: presence EQ (2–5 kHz), gentle compression (`acompressor`), de-esser via dynamic EQ.
- Loudness normalisation to EBU R128 (`loudnorm`), true-peak limiting, multi-band EQ (10 bands), batch processing.
- Before/after: A/B preview with the same playhead, waveform comparison, and the original always preserved (enhanced output is a new file, never an overwrite).

**Video Enhancement Studio:**
- Upscaling 480→720→1080→4K with `scale` + `lanczos`/`zscale`; sharpening with `unsharp`; denoise with `hqdn3d`/`nlmeans`; colour with `eq`/`colorbalance`; stabilisation with `vidstab`; frame interpolation with `minterpolate`.
- Every job states the source resolution and the output resolution **separately** ("720p → 1080p, interpolated"), so an upscaled file is never presented as if it were native detail.
- Hardware encoding used when available (`h264_nvenc`, `h264_qsv`, `h264_amf`), CPU `libx264` fallback.

**The honest part.** Real AI upscaling and AI denoise (Real-ESRGAN, SwinIR, GFPGAN-class models) need 50–500 MB models and either a GPU or a lot of CPU time. On a 4 GB machine with integrated graphics, a 5-minute 1080p clip through a Real-ESRGAN model is hours, and it can exhaust RAM. So:
- Phase 1–3 ships the ffmpeg pipeline above, which **actually runs** on his hardware.
- AI models are an explicit opt-in in phase 4: the app states the estimated time and RAM before starting, refuses when free RAM is below the threshold, and never silently queues a 6-hour job.
- No screen in the product will call the ffmpeg pipeline "AI". It is called enhancement, and it is described by what it does.

## 8d. Players

- **Video player:** SRT and ASS/SSA subtitles with styling, multiple audio tracks, speed 0.5–2×, picture-in-picture, frame capture to PNG, playlist, resume where he stopped, keyboard shortcuts, full-screen, and "open in player" from the library and from a finished download.
- **Audio player:** playlists, shuffle and repeat, 10-band EQ with presets, spectrum visualisation, metadata display and editing, resume, and gapless playback.
- Both are built on the same media pipeline the app already ships (WebView2 `<video>`/`<audio>` for playback, ffmpeg for anything that needs conversion on the fly). No extra runtime.

## 8e. Scheduler

- One-off and recurring schedules (date, time, days of week).
- Per-schedule priority, bandwidth cap, and a "pause during these hours" window.
- Rules: start only on Wi-Fi, only when idle, only when the battery is above a threshold, only when disk space is above a threshold.
- Scheduled batches: a saved list of links that runs as one job set.
- Schedules survive restarts; missed schedules run on next launch according to a per-schedule policy (run now / skip / ask).

## 8f. Download engine — performance and durability

- Segmented parallel downloading with configurable connections (default 8, 1–32), per-job and global limits.
- Priority queue with pause/resume/cancel per job and "pause all".
- Automatic retry with exponential backoff; HTTP range resume; every partial file resumable after a crash or a power cut.
- Persistent state in SQLite: on restart the queue comes back exactly as it was, including byte offsets.
- Integrity check after completion (size + container probe with ffprobe); a corrupt file is re-fetched automatically and never reported as done.
- Bandwidth limits per schedule and globally; mobile-data guard.

## 8g. Media library

- One index over everything downloaded or imported: title, channel, duration, resolution, codecs, size, date, tags, thumbnail.
- Search across all fields, filters (type, resolution, date, source, size), sortable columns, saved views.
- Duplicate detection by content hash plus duration/size heuristics, with a review screen that never auto-deletes.
- Metadata read and written through ffprobe/ffmpeg; sidecar subtitle management.
- Automatic folder organisation rules (by source, date, channel, resolution) with a dry-run preview.

## 8h. Android parity (later)

The standalone APK already exists and works. Parity means bringing enhancement, scheduling, resumable multi-download, the players and the library to Android. It is a separate product with its own engine constraints (no ffmpeg by default, no yt-dlp), so it is planned after the desktop product is stable, and the honest expectation is a reduced feature set with the same visual language.

---

## 9. Phases

**Phase 0 — pipeline proof (this is what starts now)**
Tauri 2 scaffold, tray icon with menu, single-instance enforcement, a real window with the design system shell, Inno Setup installer and uninstaller, all produced by a GitHub Actions `windows-latest` workflow and published as a release asset.
**Deliverable:** `Nazzel-Setup-0.1.0.exe` that installs without admin, opens, sits in the tray, refuses a second instance, and uninstalls cleanly.

**Phase 1 — the downloader**
Engine port from the existing code: extraction, quality/format/subtitle selection, audio extraction, cookies, parallel segments, resumable queue that survives restarts and network loss, integrity check, bandwidth limits. Tray behaviour, autostart, clipboard monitor, notifications, settings, AR/FR/EN, dark/light, dashboard.
**Deliverable:** a Windows app that replaces the web app completely, works offline apart from the source sites, and keeps downloading with every window closed.

**Phase 2 — browser integration**
Native messaging host, Chrome + Edge + Firefox extensions (detection, panel with resolutions/formats/sizes/durations/subtitles, video-only/audio-only, send to desktop), floating assistant, context menu, `nazzel://` protocol.

**Phase 3 — players, scheduler, library**
Built-in video and audio players, the download scheduler with windows and priorities, the unified media library with search, filters and duplicate review.

**Phase 4 — batch and conversion**
Batch downloader, video converter, audio converter, subtitle manager, automatic folder organisation, metadata editing.

**Phase 5 — enhancement**
Audio Enhancement Studio and Video Enhancement Studio on the ffmpeg pipeline described in §8c, with before/after preview, batch mode, and the original always preserved.

**Phase 6 — AI, later and opt-in**
Heavy AI models (upscaling, de-reverb, face restoration) as an explicit opt-in that states time and RAM before starting, with a hard refusal below a RAM threshold. Temperature-aware scheduling lands here too, because it only matters once the CPU is being pinned by models.

**Later / not promised now:** macOS and Linux builds, Android parity, cloud sync.

## 10. Acceptance tests mapped to the spec

| Spec §9 test | Phase | How it will be demonstrated |
|---|---|---|
| Detect a supported video in Chrome | 2 | Screen recording + extension badge on a real page |
| Detect a supported video in Edge | 2 | Same, Edge build |
| Select video or audio | 1–2 | Recording of the panel |
| Select quality and format | 1–2 | Recording |
| Send a task to the desktop program | 2 | Recording: click in browser → job appears in app |
| Pause and resume downloads | 1 | Recording, plus a DB state dump |
| Continue after network interruption | 1 | Recording with the adapter disabled mid-download |
| Batch conversions | 3 | Recording with 5 files |
| Process multiple files | 3 | Recording |
| Operate in the system tray | 1 | Recording |
| Run in low-resource mode | 1 | Task Manager capture of RAM/CPU |
| Install and uninstall successfully | 0 | Recording on a clean Windows 10 VM |

Every one of these is a recording produced from a real run, not a claim.

---

## 11. Risks

1. **No Windows machine in this environment.** Everything is validated through CI and through recordings someone makes on a real machine. I will label anything unverified as unverified.
2. **WebView2 absence** on old, un-updated Windows 10 → the installer bundles the bootstrapper.
3. **SmartScreen** on an unsigned installer → see §6.
4. **yt-dlp breakage** as platforms change → sidecar updater, and the app surfaces "update the engine" instead of failing silently.
5. **Scope.** The spec is a full media suite. Phase 0–1 is the honest "real product" line; the rest is sequenced, not promised.
