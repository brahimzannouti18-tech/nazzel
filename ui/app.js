/* Nazzel desktop UI — talks to the Rust engine through Tauri commands. */
(function () {
  "use strict";
  var invoke = function () { return window.__TAURI__.core.invoke.apply(null, arguments); };
  var listen = function (name, cb) { return window.__TAURI__.event.listen(name, cb); };

  var I18N = {
    ar: { paste: "لصق", analyze: "تحليل الرابط", video: "فيديو", audio: "صوت فقط", quality: "الجودة",
      original: "أصلي", audioFormat: "صيغة الصوت", download: "تحميل", downloads: "التحميلات",
      qualityNote: "الجودات اللي كاينين بحق فهاد الفيديو.",
      topIs: "أعلى جودة فهاد الرابط:",
      audioNote: "أحسن جودة متوفرة. MP3 وWAV كيتحولو، والباقي كيتحفظ كيف ما هو.",
      settings: "الإعدادات", network: "الشبكة", netWifi: "واي فاي فقط", netBoth: "واي فاي + موبايل",
      netMobile: "موبايل فقط", netNote: "على «واي فاي فقط» التحميل كيتوقف إلا ما كانتش الواي فاي، وكيكمل ملي ترجع.",
      cookies: "ملفات تعريف الارتباط (يوتيوب/إنستغرام)", none: "بدون",
      folder: "مجلد التحميل (خليه خاوي للافتراضي)", conns: "عدد الاتصالات المتوازية (1-32)",
      close: "سد", save: "حفظ", saved: "تسجل", best: "أفضل", analyzing: "كنحلل الرابط…",
      empty: "حط رابط الأول", bad: "الرابط ماشي صحيح", started: "بدا التحميل", failed: "وقع مشكل",
      waitingWifi: "موقوف: كنسناو الواي فاي", queued: "فالانتظار", downloading: "كيتحمل",
      processing: "كيتعالج", done: "سالا", paused: "موقوف", err: "ما نجحش", copy: "نسخ",
      pasted: "تلصق", noClip: "ما لقيتش شي حاجة فالحافظة", engineMissing: "محرك yt-dlp ما كاينش فهاد النسخة",
      openFolder: "حل المجلد", file: "الملف" },
    fr: { paste: "Coller", analyze: "Analyser le lien", video: "Vidéo", audio: "Audio seul", quality: "Qualité",
      original: "Original", audioFormat: "Format audio", download: "Télécharger", downloads: "Téléchargements",
      qualityNote: "Uniquement les qualités réellement disponibles pour ce lien.",
      topIs: "Qualité maximale pour ce lien :",
      audioNote: "Meilleure qualité disponible.",
      settings: "Réglages", network: "Réseau", netWifi: "Wi-Fi seulement", netBoth: "Wi-Fi + données",
      netMobile: "Données mobiles", netNote: "En Wi-Fi seulement, le téléchargement se met en pause hors Wi-Fi.",
      cookies: "Cookies (YouTube/Instagram)", none: "Aucun",
      folder: "Dossier (vide = par défaut)", conns: "Connexions parallèles (1-32)",
      close: "Fermer", save: "Enregistrer", saved: "Enregistré", best: "Max", analyzing: "Analyse…",
      empty: "Collez un lien", bad: "Lien invalide", started: "Téléchargement lancé", failed: "Erreur",
      waitingWifi: "En pause : Wi-Fi requis", queued: "En attente", downloading: "Téléchargement",
      processing: "Traitement", done: "Terminé", paused: "En pause", err: "Échec", copy: "Copier",
      pasted: "Collé", noClip: "Rien dans le presse-papiers", engineMissing: "yt-dlp absent de cette version",
      openFolder: "Ouvrir le dossier", file: "Fichier" },
    en: { paste: "Paste", analyze: "Analyze link", video: "Video", audio: "Audio only", quality: "Quality",
      original: "Original", audioFormat: "Audio format", download: "Download", downloads: "Downloads",
      qualityNote: "Only qualities that actually exist for this link.",
      topIs: "Highest quality for this link:",
      audioNote: "Best available quality.",
      settings: "Settings", network: "Network", netWifi: "Wi-Fi only", netBoth: "Wi-Fi + mobile",
      netMobile: "Mobile data", netNote: "On Wi-Fi only, downloads pause when Wi-Fi is gone.",
      cookies: "Cookies (YouTube/Instagram)", none: "None",
      folder: "Folder (empty = default)", conns: "Parallel connections (1-32)",
      close: "Close", save: "Save", saved: "Saved", best: "Max", analyzing: "Analyzing…",
      empty: "Paste a link first", bad: "That link is not valid", started: "Download started", failed: "Something went wrong",
      waitingWifi: "Paused: waiting for Wi-Fi", queued: "Queued", downloading: "Downloading",
      processing: "Processing", done: "Done", paused: "Paused", err: "Failed", copy: "Copy",
      pasted: "Pasted", noClip: "Nothing in the clipboard", engineMissing: "yt-dlp is not bundled in this build",
      openFolder: "Open folder", file: "File" }
  };

  var state = {
    lang: "ar", theme: "dark", info: null, mode: "video", height: 0,
    container: "mp4", audioFormat: "mp3", settings: { net: "both", cookies: "", out_dir: "", fragments: 8 },
    jobs: {}, network: "wifi"
  };
  function t(k) { return (I18N[state.lang] || I18N.ar)[k] || k; }
  function $(id) { return document.getElementById(id); }
  function msg(text, cls) { var m = $("msg"); m.textContent = text || ""; m.className = "msg" + (cls ? " " + cls : ""); }
  function fmtBytes(n) { if (!n) return ""; var u = ["B", "KB", "MB", "GB"], i = 0, v = n; while (v >= 1024 && i < 3) { v /= 1024; i++; } return (v >= 10 ? Math.round(v) : v.toFixed(1)) + " " + u[i]; }
  function fmtDur(s) { if (!s) return ""; s = Math.round(s); var m = Math.floor(s / 60), sec = s % 60; return m + ":" + String(sec).padStart(2, "0"); }

  function applyLang() {
    document.documentElement.lang = state.lang;
    document.documentElement.dir = state.lang === "ar" ? "rtl" : "ltr";
    document.querySelectorAll("[data-i18n]").forEach(function (n) { n.textContent = t(n.getAttribute("data-i18n")); });
    document.querySelectorAll(".lang button").forEach(function (b) { b.classList.toggle("on", b.getAttribute("data-lang") === state.lang); });
    try { localStorage.setItem("nz.lang", state.lang); } catch (e) { }
    renderJobs(); renderBanner();
  }
  function applyTheme() {
    document.documentElement.setAttribute("data-theme", state.theme);
    try { localStorage.setItem("nz.theme", state.theme); } catch (e) { }
  }

  // ---------------------------------------------------------------- analyze
  function analyze() {
    var url = $("url").value.trim();
    if (!url) { msg(t("empty"), "err"); return; }
    if (!/^https?:\/\//i.test(url)) { msg(t("bad"), "err"); return; }
    var btn = $("analyzeBtn");
    btn.disabled = true;
    msg(t("analyzing"));
    invoke("probe", { url: url }).then(function (raw) {
      var data = JSON.parse(raw);
      if (data._type === "playlist" && data.entries && data.entries.length) data = data.entries[0];
      state.info = data;
      var formats = data.formats || [];
      var byHeight = {};
      formats.forEach(function (f) {
        if (f.vcodec === "none") return;
        var h = f.height;
        if (!h && f.resolution) {
          var m = String(f.resolution).match(/(\d+)\s*[x×]\s*(\d+)/);
          if (m) h = parseInt(m[2], 10);
        }
        if (!h || h < 2) return;
        var size = f.filesize || f.filesize_approx || 0;
        var score = (f.tbr || f.vbr || 0) + (f.fps && f.fps > 30 ? 0.5 : 0);
        var entry = { height: h, fps: f.fps || 0, ext: f.ext, size: size, vcodec: f.vcodec || "", _score: score };
        if (!byHeight[h] || score > byHeight[h]._score) byHeight[h] = entry;
      });
      state.heights = Object.keys(byHeight).map(function (h) { return byHeight[h]; })
        .sort(function (a, b) { return b.height - a.height; });
      state.height = state.heights.length ? state.heights[0].height : 0;
      $("mediaTitle").textContent = data.title || "";
      var meta = [];
      if (data.uploader || data.channel) meta.push(data.uploader || data.channel);
      if (data.duration) meta.push(fmtDur(data.duration));
      if (data.extractor_key) meta.push(data.extractor_key);
      $("mediaMeta").textContent = meta.join(" · ");
      var thumb = data.thumbnail;
      if (!thumb && data.thumbnails && data.thumbnails.length) thumb = data.thumbnails[data.thumbnails.length - 1].url;
      if (thumb) { $("thumb").src = thumb; $("thumb").style.display = ""; } else { $("thumb").style.display = "none"; }
      $("resultCard").style.display = "";
      renderQualities();
      msg("");
    }).catch(function (err) {
      msg(String(err).slice(0, 220), "err");
    }).then(function () { btn.disabled = false; });
  }

  function renderQualities() {
    var box = $("qualities");
    box.innerHTML = "";
    var list = state.heights || [];
    if (!list.length) {
      var none = document.createElement("p");
      none.className = "note";
      none.textContent = "—";
      box.appendChild(none);
      return;
    }
    var note = document.querySelector('[data-i18n="qualityNote"]');
    if (note) note.textContent = t("topIs") + " " + list[0].height + "p";
    list.forEach(function (q) {
      var b = document.createElement("button");
      b.className = "q" + (state.height === q.height ? " on" : "");
      var sub = [];
      if (q.size) sub.push(fmtBytes(q.size));
      if (q.fps && q.fps > 30) sub.push(Math.round(q.fps) + "fps");
      b.innerHTML = "<b>" + q.height + "p</b><small>" + sub.join(" · ") + "</small>";
      b.onclick = function () { state.height = q.height; renderQualities(); };
      box.appendChild(b);
    });
  }

  // ---------------------------------------------------------------- download
  function download() {
    if (!state.info) return;
    var btn = $("downloadBtn");
    btn.disabled = true;
    invoke("start_download", {
      url: state.info.webpage_url || $("url").value.trim(),
      title: state.info.title || "",
      mode: state.mode,
      height: state.mode === "video" ? state.height : 0,
      container: state.container,
      audioFormat: state.audioFormat,
      upscale: !!(state.heights && state.heights.length && state.height === state.heights[0].height)
    }).then(function (id) {
      state.jobs[id] = { id: id, title: state.info.title || "", status: "queued", percent: 0, mode: state.mode };
      renderJobs();
      msg(t("started"), "ok");
      $("jobsCard").style.display = "";
    }).catch(function (err) {
      msg(String(err).slice(0, 220), "err");
    }).then(function () { btn.disabled = false; });
  }

  // ---------------------------------------------------------------- jobs
  function jobRow(job) {
    var wrap = document.createElement("div");
    wrap.className = "job";
    var b = document.createElement("b");
    b.textContent = job.title || job.id;
    wrap.appendChild(b);
    var bar = document.createElement("div");
    bar.className = "bar";
    var fill = document.createElement("i");
    var pct = job.status === "done" ? 100 : (job.percent || 0);
    fill.style.width = pct + "%";
    bar.appendChild(fill);
    wrap.appendChild(bar);
    var st = document.createElement("div");
    st.className = "st";
    var left = document.createElement("span");
    var label = { queued: t("queued"), downloading: t("downloading"), processing: t("processing"), done: t("done"), paused: t("paused"), error: t("err") }[job.status] || job.status;
    left.textContent = label + (job.status === "downloading" ? " · " + Math.round(job.percent) + "%" + (job.speed ? " · " + job.speed : "") + (job.eta ? " · " + job.eta : "") : "");
    if (job.status === "done") left.className = "ok";
    if (job.status === "error") left.className = "err";
    if (job.status === "paused") left.className = "pause";
    st.appendChild(left);
    var right = document.createElement("span");
    if (job.status === "done" && job.file) {
      right.textContent = t("file") + ": " + job.file;
    } else if (job.error) {
      right.textContent = String(job.error).slice(0, 80);
    }
    st.appendChild(right);
    wrap.appendChild(st);
    return wrap;
  }

  function renderJobs() {
    var list = $("jobsList");
    var ids = Object.keys(state.jobs);
    $("jobsCard").style.display = ids.length ? "" : "none";
    list.innerHTML = "";
    ids.forEach(function (id) { list.appendChild(jobRow(state.jobs[id])); });
  }

  function renderBanner() {
    var banner = $("banner");
    var downloading = Object.keys(state.jobs).some(function (id) {
      var s = state.jobs[id].status;
      return s === "downloading" || s === "queued";
    });
    if (state.settings.net === "wifi" && state.network === "mobile" && downloading) {
      banner.style.display = "";
      banner.textContent = t("waitingWifi");
    } else {
      banner.style.display = "none";
    }
  }

  // ---------------------------------------------------------------- settings
  function loadSettings() {
    invoke("get_settings").then(function (s) {
      state.settings = s;
      $("cookies").value = s.cookies || "";
      $("outDir").value = s.out_dir || "";
      $("fragments").value = s.fragments || 8;
      document.querySelectorAll("#netopts button").forEach(function (b) {
        b.classList.toggle("on", b.getAttribute("data-net") === (s.net || "both"));
      });
      renderBanner();
    }).catch(function () { });
  }
  function saveSettings() {
    var payload = {
      net: (document.querySelector("#netopts button.on") || {}).getAttribute ? document.querySelector("#netopts button.on").getAttribute("data-net") : "both",
      cookies: $("cookies").value,
      out_dir: $("outDir").value.trim(),
      fragments: parseInt($("fragments").value, 10) || 8
    };
    invoke("set_settings", { settings: payload }).then(function () {
      state.settings = payload;
      msg(t("saved"), "ok");
      $("sheet").classList.remove("on");
      renderBanner();
    }).catch(function (e) { msg(String(e), "err"); });
  }

  // ---------------------------------------------------------------- boot
  function boot() {
    try { state.lang = localStorage.getItem("nz.lang") || "ar"; } catch (e) { }
    try { state.theme = localStorage.getItem("nz.theme") || "dark"; } catch (e) { }
    applyTheme(); applyLang();

    document.querySelectorAll(".lang button").forEach(function (b) {
      b.onclick = function () { state.lang = b.getAttribute("data-lang"); applyLang(); };
    });
    $("themeBtn").onclick = function () { state.theme = state.theme === "dark" ? "light" : "dark"; applyTheme(); };
    $("gearBtn").onclick = function () { $("sheet").classList.add("on"); loadSettings(); };
    $("closeSheet").onclick = function () { $("sheet").classList.remove("on"); };
    $("saveSheet").onclick = saveSettings;
    document.querySelectorAll("#netopts button").forEach(function (b) {
      b.onclick = function () {
        document.querySelectorAll("#netopts button").forEach(function (x) { x.classList.remove("on"); });
        b.classList.add("on");
      };
    });
    $("analyzeBtn").onclick = analyze;
    $("url").addEventListener("keydown", function (e) { if (e.key === "Enter") analyze(); });
    $("pasteBtn").onclick = function () {
      if (navigator.clipboard && navigator.clipboard.readText) {
        navigator.clipboard.readText().then(function (text) {
          if (text) { $("url").value = text.trim(); analyze(); } else { msg(t("noClip"), "err"); }
        }).catch(function () { $("url").focus(); });
      } else { $("url").focus(); }
    };
    $("downloadBtn").onclick = download;
    document.querySelectorAll(".tabs button").forEach(function (b) {
      b.onclick = function () {
        state.mode = b.getAttribute("data-mode");
        document.querySelectorAll(".tabs button").forEach(function (x) { x.classList.toggle("on", x === b); });
        $("videoPane").style.display = state.mode === "video" ? "" : "none";
        $("audioPane").style.display = state.mode === "audio" ? "" : "none";
      };
    });
    document.querySelectorAll("[data-cont]").forEach(function (b) {
      b.onclick = function () {
        state.container = b.getAttribute("data-cont");
        document.querySelectorAll("[data-cont]").forEach(function (x) { x.classList.toggle("on", x === b); });
      };
    });
    document.querySelectorAll("#formats .chip").forEach(function (b) {
      b.onclick = function () {
        state.audioFormat = b.getAttribute("data-fmt");
        document.querySelectorAll("#formats .chip").forEach(function (x) { x.classList.toggle("on", x === b); });
      };
    });

    invoke("app_info").then(function (info) {
      $("verLine").textContent = "v" + info.app + " · yt-dlp " + info.engine;
      $("footLine").textContent = (info.ffmpeg ? "ffmpeg ✓" : "ffmpeg ✗") + " · " + (info.out_dir || "");
      if (info.engine === "not found") msg(t("engineMissing"), "err");
    }).catch(function () { });

    invoke("network_state").then(function (n) { state.network = n; renderBanner(); }).catch(function () { });
    loadSettings();

    listen("progress", function (ev) {
      var d = ev.payload;
      if (state.jobs[d.id]) {
        state.jobs[d.id].status = "downloading";
        state.jobs[d.id].percent = d.percent || 0;
        state.jobs[d.id].speed = d.speed || "";
        state.jobs[d.id].eta = d.eta || "";
        renderJobs(); renderBanner();
      }
    });
    listen("stage", function (ev) {
      var d = ev.payload;
      if (state.jobs[d.id]) { state.jobs[d.id].status = d.stage === "processing" ? "processing" : "downloading"; renderJobs(); }
    });
    listen("finished", function (ev) {
      var d = ev.payload;
      if (state.jobs[d.id]) {
        state.jobs[d.id].status = d.error ? "error" : "done";
        state.jobs[d.id].file = d.file || null;
        state.jobs[d.id].error = d.error || null;
        state.jobs[d.id].percent = d.error ? state.jobs[d.id].percent : 100;
        renderJobs(); renderBanner();
      }
    });
    listen("network", function (ev) {
      state.network = (ev.payload || {}).state || "other";
      renderBanner();
    });
  }

  if (document.readyState === "loading") document.addEventListener("DOMContentLoaded", boot);
  else boot();
})();
