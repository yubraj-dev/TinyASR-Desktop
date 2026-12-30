const hasIpc = () => typeof window.ipc !== "undefined" && typeof window.ipc.postMessage === "function";
const send = (cmd, payload = {}) => {
  if (hasIpc()) {
    window.ipc.postMessage(JSON.stringify({ cmd, payload }));
  }
};

const state = {
  view: "home",
  navStack: ["home"],
  navIdx: 0,
  historyTab: "all",
  modelsTab: "installed",
  traceTab: "timeline",
  selectedId: null,
  selectedChunk: 3,
  searchQuery: "",
  outputFormat: "SRT",
  audioLevel: { rms_db: -60, peak_db: -60, level_01: 0, device_name: "Default Windows Device", mic_available: true, stream_active: false },
  devices: ["Default Windows Device"],
  config: {
    recording_mode: "hold",
    selected_mic: "Default Windows Device",
    vad_threshold: 0.55,
    silence_delay_ms: 750,
    input_gain_db: 2.0,
    sound_cue: true,
    auto_paste_on_release: true,
    auto_punctuation: true,
    auto_detect_language: true,
    reduce_transparency: false,
    strict_offline_mode: false,
    show_trace_in_sidebar: false,
    launch_at_login: true,
    active_pack: "en-es-it-pt.tzf.gz",
    worker_threads: 4,
    soft_ram_limit_mb: 96,
    onboarding_completed: true,
    hotkey_dictate: "Ctrl+Space",
    hotkey_paste: "Ctrl+Shift+V"
  },
  capturingHotkey: null,
  history: [],
  models: [
    { file: "en-es-it-pt.tzf.gz", languages: "English · Spanish · Italian · Portuguese", size_mb: 34.0, speed_label: "128× RT", role: "pack", installed: false },
    { file: "hi-mr-ur.tzf.gz", languages: "Hindi · Marathi · Urdu", size_mb: 36.2, speed_label: "119× RT", role: "pack", installed: false },
    { file: "tinylid.bin.gz", languages: "Language auto-detection (75 codes)", size_mb: 4.0, speed_label: "Instant", role: "lid", installed: false },
    { file: "tinypar.tpar.gz", languages: "Punctuation & casing formatter", size_mb: 0.7, speed_label: "Instant", role: "par", installed: false },
    { file: "de-fr-nl-es.tzf.gz", languages: "German · French · Dutch · Spanish", size_mb: 35.4, speed_label: "124× RT", role: "pack", installed: false },
    { file: "silero_vad.onnx.gz", languages: "Silero VAD speech segmentation", size_mb: 1.9, speed_label: "Instant", role: "vad", installed: false },
    { file: "nepali-small-q5_1.bin", languages: "Nepali (tuned Whisper Small · Apache 2.0 · GGML)", size_mb: 181.0, speed_label: "whisper.cpp", role: "whisper", installed: false },
    { file: "ggml-base-q5_1.bin", languages: "Nepali + 98 langs (Whisper Base · GGML)", size_mb: 57.0, speed_label: "whisper.cpp", role: "whisper", installed: false },
    { file: "ngo-nepali-asr-v3-q4_k.bin", languages: "Nepali (tuned Whisper Large-v3-Turbo · GGML)", size_mb: 848.1, speed_label: "whisper.cpp", role: "whisper", installed: false }
  ],
  downloads: {},
  files: [],
  stats: {
    instruction_set: "CPU",
    ram_used_mb: 3.8,
    ram_total_mb: 128.0,
    sys_mb: 3.8, vad_mb: 0.0, buf_mb: 0.0, weights_mb: 0.0, free_mb: 124.2,
    cpu_total_ms: 0, vad_ms: 0, decode_ms: 0, punct_ms: 0, paste_ms: 0, speed_x: 0
  },
  recording: false,
  recStartMs: 0,
  recTimer: null,
  lastDeleted: null,
  toastTimer: null
};

const esc = (s) => String(s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));
const jellyIcon = (name, size = 18, cls = "") =>
  typeof window.jelly === "function" ? window.jelly(name, size, cls) : "";

function hydrateJelly(root = document) {
  root.querySelectorAll("[data-jelly]").forEach((el) => {
    el.innerHTML = jellyIcon(el.dataset.jelly, Number(el.dataset.jsize || 18), el.dataset.jcls || "");
  });
}

function updateEngineMeta() {
  const el = document.getElementById("engineMeta");
  if (el) el.textContent = `${Math.round(state.stats.ram_used_mb)} / ${Math.round(state.stats.ram_total_mb)} MB`;
}

function showToast(msg, undoItem = null) {
  const bar = document.getElementById("toastBar");
  const txt = document.getElementById("toastMsg");
  const btn = document.getElementById("toastUndo");
  txt.textContent = msg;
  bar.classList.remove("hidden");
  if (undoItem) {
    state.lastDeleted = undoItem;
    btn.classList.remove("hidden");
  } else {
    state.lastDeleted = null;
    btn.classList.add("hidden");
  }
  clearTimeout(state.toastTimer);
  state.toastTimer = setTimeout(() => bar.classList.add("hidden"), undoItem ? 5000 : 2800);
}

function showModal(html) {
  const bd = document.getElementById("modalBackdrop");
  const sh = document.getElementById("modalSheet");
  sh.innerHTML = html;
  bd.classList.remove("hidden");
}
function closeModal() {
  document.getElementById("modalBackdrop").classList.add("hidden");
}

function showOnboardingModal() {
  showModal(`
    <div style="display:flex;flex-direction:column;align-items:center;gap:12px;text-align:center">
      <div class="brand-mark" style="width:48px;height:48px;border-radius:12px;background:var(--accent)">${jellyIcon("voice", 24)}</div>
      <div style="font-size:24px;font-weight:500;letter-spacing:-0.02em">Set up TinyASR</div>
      <div style="font-size:13px;color:var(--text-sec)">Pick a language pack to download. Runs locally on CPU (~42 MB RAM).</div>
    </div>
    <div style="display:flex;flex-direction:column;gap:8px">
      <div class="pack-row active">
        <div>
          <div style="font-size:13px;font-weight:500">en-es-it-pt.tzf.gz</div>
          <div style="font-size:12px;color:var(--text-mut)">English · Spanish · Italian · Portuguese</div>
        </div>
        <span class="mono" style="font-size:12px;color:var(--text-sec)">34.0 MiB</span>
      </div>
      <div class="pack-row" style="background:var(--bg-raised)">
        <div>
          <div style="font-size:13px;font-weight:500">hi-mr-ur.tzf.gz</div>
          <div style="font-size:12px;color:var(--text-mut)">Hindi · Marathi · Urdu</div>
        </div>
        <span class="mono" style="font-size:12px;color:var(--text-sec)">36.2 MiB</span>
      </div>
    </div>
    <div class="hotkey-guide">
      <span>Dictate <kbd class="keycap">${esc((state.config.hotkey_dictate || "Ctrl+Space").replace(/\+/g, " + "))}</kbd></span>
      <span>Paste <kbd class="keycap">${esc((state.config.hotkey_paste || "Ctrl+Shift+V").replace(/\+/g, " + "))}</kbd></span>
      <span>Cancel <kbd class="keycap">Esc</kbd></span>
    </div>
    <div style="display:flex;justify-content:space-between;gap:12px">
      <button class="btn" id="obSkip">Skip for now</button>
      <button class="btn btn-primary" id="obContinue">Download &amp; continue</button>
    </div>
  `);
  document.getElementById("obSkip").onclick = () => {
    state.config.onboarding_completed = true;
    persistConfig();
    closeModal();
  };
  document.getElementById("obContinue").onclick = () => {
    state.config.onboarding_completed = true;
    persistConfig();
    closeModal();
    triggerDownload("en-es-it-pt.tzf.gz", true);
  };
}

function setView(view, push = true) {
  state.view = view;
  if (push) {
    state.navStack = state.navStack.slice(0, state.navIdx + 1);
    state.navStack.push(view);
    state.navIdx = state.navStack.length - 1;
  }
  document.querySelectorAll(".nav-item").forEach((el) => {
    el.classList.toggle("active", el.dataset.view === view);
  });
  document.getElementById("navBack").disabled = state.navIdx <= 0;
  document.getElementById("navFwd").disabled = state.navIdx >= state.navStack.length - 1;
  document.getElementById("advancedNavGroup").classList.toggle("hidden", !state.config.show_trace_in_sidebar && view !== "trace");
  document.body.classList.toggle("reduce-transparency", !!state.config.reduce_transparency);
  send("set_mic_monitor", { active: view === "audio" });
  render();
}

function persistConfig() {
  document.body.classList.toggle("reduce-transparency", !!state.config.reduce_transparency);
  document.getElementById("advancedNavGroup").classList.toggle("hidden", !state.config.show_trace_in_sidebar && state.view !== "trace");
  send("save_config", state.config);
}

function waveBars(heights, playedCount, activeColor, playheadColor) {
  return heights
    .map((h, i) => {
      const bg = i === playedCount ? playheadColor : i < playedCount ? activeColor : "#D1D5DB";
      return `<span class="bar" style="height:${h}px;background:${bg}"></span>`;
    })
    .join("");
}

function renderTopbar() {
  const tc = document.getElementById("topbarCenter");
  if (state.view === "history") {
    tc.innerHTML = `<div class="seg-tabs">
      ${[["all", `All (${state.history.length})`], ["EN", "English"], ["HI", "Hindi"], ["pinned", "Pinned"]]
        .map(([k, l]) => `<button class="seg-tab ${state.historyTab === k ? "active" : ""}" data-htab="${k}">${l}</button>`).join("")}
    </div>`;
    tc.querySelectorAll("[data-htab]").forEach((b) => b.onclick = () => { state.historyTab = b.dataset.htab; render(); });
  } else if (state.view === "models") {
    const inst = state.models.filter((m) => m.installed).length;
    tc.innerHTML = `<div class="seg-tabs">
      <button class="seg-tab ${state.modelsTab === "installed" ? "active" : ""}" data-mtab="installed">Installed (${inst})</button>
      <button class="seg-tab ${state.modelsTab === "available" ? "active" : ""}" data-mtab="available">Available</button>
    </div>`;
    tc.querySelectorAll("[data-mtab]").forEach((b) => b.onclick = () => { state.modelsTab = b.dataset.mtab; render(); });
  } else if (state.view === "trace") {
    tc.innerHTML = `<div class="seg-tabs">
      ${[["timeline", "Timeline"], ["chunks", "Chunks"], ["json", "Raw JSON"]]
        .map(([k, l]) => `<button class="seg-tab ${state.traceTab === k ? "active" : ""}" data-ttab="${k}">${l}</button>`).join("")}
    </div>`;
    tc.querySelectorAll("[data-ttab]").forEach((b) => b.onclick = () => { state.traceTab = b.dataset.ttab; render(); });
  } else {
    tc.innerHTML = "";
  }
}

function renderHome(el) {
  const last = state.history[0];
  const heights = [6, 12, 8, 4, 4, 10, 16, 22, 14, 18, 24, 12, 6, 4, 10, 18, 22, 14, 8, 12, 6, 4, 6, 10];
  const rowIcons = ["voice", "transcribe", "globe", "sparkles"];
  const eyebrow = state.stats.speed_x > 0 ? `${state.stats.speed_x}× real-time` : "Local CPU";
  el.innerHTML = `
    <div class="panel hero-stage">
      <span class="hero-eyebrow">${eyebrow}</span>
      <button class="mic-orb-wrap" id="heroMicBtn" title="Dictate">
        <span class="mic-orb-inner">${jellyIcon("mic", 28)}</span>
      </button>
      <div class="hero-title">Dictate</div>
      ${last ? `
      <div class="last-wrap">
        <span class="last-label">#${last.id} · ${last.words} words</span>
        <div class="wave-pill">
          <button class="play-orb" id="homePlayBtn" title="Preview">${jellyIcon("play", 16)}</button>
          <div class="bars">${waveBars(heights, 13, "#18181B", "#D9480F")}</div>
          <span class="mono" style="font-size:12px;color:var(--text-sec)">0:0${Math.min(9, Math.round(last.duration_s))}</span>
        </div>
      </div>` : ""}
    </div>

    <div class="head-row">
      <span style="font-size:15px;font-weight:500">Recent</span>
      ${state.history.length > 0 ? `<button class="link-btn" id="seeAllBtn">See all ${state.history.length} ${jellyIcon("arrow-right", 13)}</button>` : ""}
    </div>

    <div class="recent-list">
      ${state.history.length === 0 ? `
        <div class="panel" style="display:flex;flex-direction:column;align-items:center;justify-content:center;gap:8px;padding:36px 24px;text-align:center">
          <div class="icon-tile" style="width:44px;height:44px;border-radius:22px">${jellyIcon("mic", 20)}</div>
          <span style="font-size:14px;font-weight:500;color:var(--text-pri)">No dictations yet</span>
        </div>
      ` : state.history.slice(0, 4).map((it, idx) => `
        <div class="recent-row" data-open-id="${it.id}">
          <div class="recent-txt">
            ${jellyIcon(it.lang === "HI" ? "globe" : rowIcons[idx % rowIcons.length], 16)}
            <span>${esc(it.preview)}</span>
          </div>
          <div class="recent-meta">
            <span>${it.lang === "HI" ? "Hindi" : "English"} · ${it.duration_s.toFixed(1)}s</span>
            <span class="mono">${it.time_label}</span>
          </div>
        </div>
      `).join("")}
    </div>
  `;
  document.getElementById("heroMicBtn").onclick = () => startRecording();
  const seeAll = document.getElementById("seeAllBtn");
  if (seeAll) seeAll.onclick = () => setView("history");
  const playBtn = document.getElementById("homePlayBtn");
  if (playBtn && last) playBtn.onclick = () => { state.selectedId = last.id; setView("history"); };
  el.querySelectorAll("[data-open-id]").forEach((row) => {
    row.onclick = () => { state.selectedId = Number(row.dataset.openId); setView("history"); };
  });
}

function renderHistory(el) {
  let list = state.history.slice();
  if (state.historyTab === "EN" || state.historyTab === "HI") list = list.filter((i) => i.lang === state.historyTab);
  if (state.historyTab === "pinned") list = list.filter((i) => i.pinned);
  if (state.searchQuery.trim()) {
    const q = state.searchQuery.toLowerCase();
    list = list.filter((i) => i.text.toLowerCase().includes(q) || i.title.toLowerCase().includes(q));
  }
  const active = list.find((i) => i.id === state.selectedId) || list[0];
  const ch = [6, 12, 18, 28, 16, 8, 4, 14, 24, 30, 18, 10, 16, 28, 20, 10, 6, 14, 22, 16, 8, 4, 12, 20, 16, 8, 6, 10];

  el.innerHTML = `
    <div class="head-row">
      <div class="page-title">History</div>
      <input class="search-input" id="histSearch" placeholder="Search" value="${esc(state.searchQuery)}" />
    </div>
    ${state.history.length === 0 ? `
      <div class="panel" style="flex:1;display:flex;flex-direction:column;justify-content:center;align-items:center;gap:12px;text-align:center">
        <div class="icon-tile" style="width:52px;height:52px;border-radius:26px">${jellyIcon("mic", 22)}</div>
        <span style="font-size:18px;font-weight:500">No dictations yet</span>
        <button class="btn btn-accent" id="emptyStartRec">Start dictating</button>
      </div>
    ` : list.length === 0 ? `
      <div class="panel" style="flex:1;display:flex;flex-direction:column;justify-content:center;align-items:center;gap:12px;text-align:center">
        <div class="icon-tile" style="width:52px;height:52px;border-radius:26px">${jellyIcon("search-x", 24)}</div>
        <span style="font-size:18px;font-weight:500">No search results</span>
        <p style="font-size:13px;color:var(--text-sec);max-width:320px">No transcripts match "${esc(state.searchQuery)}".</p>
        <button class="btn btn-primary" id="clearHistSearch">Clear search</button>
      </div>
    ` : `
    <div class="split">
      <div class="panel list-pane">
        ${list.map((it) => `
          <div class="note-row ${active && it.id === active.id ? "active" : ""}" data-nid="${it.id}">
            <div class="note-row-top">
              <span>${esc(it.title)}</span>
              <span>${it.pinned ? jellyIcon("bookmark", 13) : ""}</span>
            </div>
            <div class="note-row-meta">${it.date_group}, ${it.time_label} · ${it.duration_s.toFixed(1)}s · ${it.words}w · ${it.lang}</div>
          </div>
        `).join("")}
      </div>
      <div class="panel reading-pane">
        <div style="display:flex;flex-direction:column;gap:16px">
          <div class="head-row">
            <span class="mono" style="font-size:12px;color:var(--text-mut)">#${active.id} · ${active.date_group}, ${active.time_label} · ${active.words} words · ${active.speed_x}× RT</span>
            <button class="btn" id="pinBtn">${active.pinned ? `${jellyIcon("bookmark", 14)} Pinned` : `${jellyIcon("bookmark", 14, "j-muted")} Pin`}</button>
          </div>
          <div style="font-size:20px;font-weight:500;letter-spacing:-0.015em">${esc(active.title)}</div>
          <div class="reading-body">${esc(active.text)}</div>
          <div class="wave-pill" style="width:100%">
            <button class="play-orb dark" id="clipPlayBtn">${jellyIcon("play", 16)}</button>
            <div class="bars">${waveBars(ch, 10, "#18181B", "#D9480F")}</div>
            <span class="mono" style="font-size:12px;color:var(--text-sec)">03.6 / ${active.duration_s.toFixed(1)}</span>
          </div>
        </div>
        <div class="head-row">
          <button class="btn btn-del" id="delBtn">${jellyIcon("trash", 14)} Delete</button>
          <div style="display:flex;gap:8px">
            <button class="btn" id="traceBtn">${jellyIcon("activity", 14)} Inspect Trace</button>
            <button class="btn btn-primary" id="pasteBtn">${jellyIcon("check", 14)} Paste at cursor</button>
          </div>
        </div>
      </div>
    </div>`}
  `;
  const si = document.getElementById("histSearch");
  si.oninput = (e) => { state.searchQuery = e.target.value; render(); };
  const cs = document.getElementById("clearHistSearch");
  if (cs) cs.onclick = () => { state.searchQuery = ""; state.historyTab = "all"; render(); };
  const esr = document.getElementById("emptyStartRec");
  if (esr) esr.onclick = () => startRecording();
  el.querySelectorAll("[data-nid]").forEach((r) => {
    r.onclick = () => { state.selectedId = Number(r.dataset.nid); render(); };
  });
  if (active) {
    document.getElementById("pinBtn").onclick = () => {
      active.pinned = !active.pinned;
      send("toggle_pin", { id: active.id });
      render();
    };
    document.getElementById("pasteBtn").onclick = () => {
      send("paste_text", { text: active.text });
      showToast("Pasted at cursor");
    };
    document.getElementById("traceBtn").onclick = () => setView("trace");
    document.getElementById("clipPlayBtn").onclick = () => showToast(`Playing #${active.id} (${active.duration_s.toFixed(1)}s)`);
    document.getElementById("delBtn").onclick = () => {
      showModal(`
        <div style="font-size:18px;font-weight:500">Delete dictation #${active.id}?</div>
        <p style="font-size:13px;color:var(--text-sec);line-height:1.5">Deletes audio clip and transcript permanently.</p>
        <div style="display:flex;gap:12px">
          <button class="btn btn-danger" style="flex:1" id="confirmDelBtn">Delete permanently</button>
          <button class="btn" style="flex:1" id="cancelDelBtn">Cancel</button>
        </div>
      `);
      document.getElementById("cancelDelBtn").onclick = closeModal;
      document.getElementById("confirmDelBtn").onclick = () => {
        const removed = { ...active };
        state.history = state.history.filter((i) => i.id !== removed.id);
        send("delete_item", { id: removed.id });
        closeModal();
        showToast(`Deleted #${removed.id}`, removed);
        render();
      };
    };
  }
}

function renderTrace(el) {
  const active = state.history.find((i) => i.id === state.selectedId) || state.history[0];
  const st = state.stats;
  if (!active) {
    el.innerHTML = `
      <div class="page-title">Trace</div>
      <div class="panel" style="flex:1;display:flex;flex-direction:column;justify-content:center;align-items:center;gap:12px;text-align:center">
        <div class="icon-tile" style="width:52px;height:52px;border-radius:26px">${jellyIcon("activity", 22)}</div>
        <span style="font-size:18px;font-weight:500">No trace yet</span>
        <button class="btn btn-accent" id="traceEmptyStart">Start dictating</button>
      </div>
    `;
    document.getElementById("traceEmptyStart").onclick = () => startRecording();
    return;
  }
  if (state.traceTab === "json") {
    el.innerHTML = `<div class="panel" style="flex:1;overflow:auto"><pre class="mono" style="font-size:12px;line-height:1.6;color:var(--text-pri);user-select:text">${esc(JSON.stringify({ transcript: active, engine: st }, null, 2))}</pre></div>`;
    return;
  }
  const dots = Array.from({ length: 96 }, (_, i) => {
    const col = i < 3 ? "#7C3AED" : i < 5 ? "#16A34A" : i < 7 ? "#D97706" : i < 32 ? "#2563EB" : "#E5E7EB";
    return `<div class="mem-dot" style="background:${col}"></div>`;
  }).join("");

  el.innerHTML = `
    <div class="head-row">
      <div>
        <div class="page-title">Dictation trace #${active.id}</div>
        <div class="page-sub">${active.duration_s.toFixed(1)}s · ${active.words} words · ${st.cpu_total_ms} ms · ${st.speed_x}× RT</div>
      </div>
      <div style="display:flex;gap:8px">
        <button class="btn" id="traceReplayBtn">${jellyIcon("play", 14)} Replay</button>
        <button class="btn" id="traceExportBtn">${jellyIcon("arrow-right", 14)} Export</button>
      </div>
    </div>

    <div class="panel timeline-card">
      <div class="head-row">
        <span class="mono" style="font-size:12px;color:var(--text-sec)">Audio timeline</span>
        <span class="mono" style="font-size:12px;color:var(--text-sec)">Selected: Chunk #0${state.selectedChunk} · INT4 Decode (${st.decode_ms} ms)</span>
      </div>
      <div class="lane"><span style="font-size:13px;color:var(--text-sec)">VAD speech</span>
        <div class="lane-track">
          <div class="span blue" style="left:0%;width:26%">Speech · 2.4s</div>
          <div class="span blue" style="left:30%;width:29%">Speech · 2.8s</div>
          <div class="span blue" style="left:63%;width:26%">Speech · 2.5s</div>
        </div>
      </div>
      <div class="lane"><span style="font-size:13px;color:var(--text-sec)">Silence</span>
        <div class="lane-track">
          <div class="span red" style="left:26%;width:4%"></div>
          <div class="span red" style="left:59%;width:4%"></div>
          <div class="span red" style="left:89%;width:9%">0.7s</div>
        </div>
      </div>
      <div class="lane"><span style="font-size:13px;color:var(--text-sec)">Decode &amp; Paste</span>
        <div class="lane-track">
          <div class="span violet" style="left:14%;width:14%" data-chunk="1">Chunk #01</div>
          <div class="span violet" style="left:45%;width:15%" data-chunk="3">Chunk #03</div>
          <div class="span emerald" style="left:89%;width:10%">Paste</div>
        </div>
      </div>
      <div class="proc-strip">
        <span class="mono" style="font-size:12px;color:var(--text-pri)">CPU time · ${st.cpu_total_ms} ms</span>
        <div class="proc-bar">
          <div style="width:6%;background:#2563EB"></div>
          <div style="width:79%;background:#7C3AED"></div>
          <div style="width:8%;background:#D97706"></div>
          <div style="width:7%;background:#16A34A"></div>
        </div>
        <span class="mono" style="font-size:12px;color:var(--text-mut)">VAD ${st.vad_ms} · Decode ${st.decode_ms} · Punct ${st.punct_ms} · Paste ${st.paste_ms} ms</span>
      </div>
    </div>

    <div class="split">
      <div class="panel" style="flex:1;display:flex;flex-direction:column;justify-content:space-between;gap:16px">
        <span style="font-size:15px;font-weight:500">Engine stats</span>
        <div class="kpi-grid">
          <div><div class="kpi-label">CPU total</div><div class="kpi-val">${st.cpu_total_ms} ms</div></div>
          <div><div class="kpi-label">Speed</div><div class="kpi-val">${st.speed_x}× RT</div></div>
          <div><div class="kpi-label">Output</div><div class="kpi-val">${active.words} words</div></div>
          <div><div class="kpi-label">Model pack</div><div class="kpi-val">34.0 MiB</div></div>
        </div>
        <div class="progress-track" style="height:8px;display:flex;gap:3px;background:#E5E7EB">
          <div style="width:60%;background:#2563EB;border-radius:4px"></div>
          <div style="width:12%;background:#7C3AED;border-radius:4px"></div>
          <div style="width:8%;background:#D97706;border-radius:4px"></div>
        </div>
        <div style="font-size:12px;color:var(--text-mut)">Chunk #0${state.selectedChunk} · ${state.config.worker_threads} threads</div>
      </div>

      <div class="panel" style="width:420px;display:flex;flex-direction:column;justify-content:space-between;gap:12px">
        <div class="head-row">
          <span style="font-size:15px;font-weight:500">Memory window</span>
          <span class="mono" style="font-size:12px;color:var(--text-sec)">${st.ram_used_mb.toFixed(1)} / ${st.ram_total_mb.toFixed(0)} MB</span>
        </div>
        <div class="mem-grid">${dots}</div>
        <div class="legend">
          <span><i style="background:#7C3AED"></i>Sys 3.8M</span>
          <span><i style="background:#16A34A"></i>VAD 1.6M</span>
          <span><i style="background:#D97706"></i>Buf 2.6M</span>
          <span><i style="background:#2563EB"></i>Wts 34M</span>
          <span><i style="background:#D1D5DB"></i>Free 86M</span>
        </div>
        <div class="head-row">
          <span style="font-size:12px;color:var(--text-mut)">Limit ${state.config.soft_ram_limit_mb} MB</span>
          <button class="btn" id="clearCacheBtn">Clear cache</button>
        </div>
      </div>
    </div>
  `;
  el.querySelectorAll("[data-chunk]").forEach((s) => s.onclick = () => { state.selectedChunk = Number(s.dataset.chunk); render(); });
  document.getElementById("traceReplayBtn").onclick = () => showToast(`Replayed trace #${active.id}`);
  document.getElementById("traceExportBtn").onclick = () => {
    send("copy_text", { text: JSON.stringify({ transcript: active, engine: st }, null, 2) });
    showToast("Trace JSON copied to clipboard");
  };
  document.getElementById("clearCacheBtn").onclick = () => showToast("Audio buffer cache cleared (2.6 MB freed)");
}

function renderModels(el) {
  const shown = state.modelsTab === "installed"
    ? state.models.filter((m) => m.installed)
    : state.models.filter((m) => !m.installed);
  const totalMb = state.models.filter((m) => m.installed).reduce((a, b) => a + b.size_mb, 0);

  el.innerHTML = `
    <div class="head-row">
      <div>
        <div class="page-title">Models &amp; packs</div>
        <div class="page-sub">${totalMb.toFixed(1)} MiB installed</div>
      </div>
      <button class="btn" id="importPackBtn">${jellyIcon("upload", 14)} Import .tzf.gz</button>
    </div>

    <div class="panel" style="padding:12px;display:flex;flex-direction:column;gap:4px">
      ${shown.map((m) => {
        const isAct = m.file === state.config.active_pack;
        const dl = state.downloads[m.file];
        return `
        <div class="pack-row ${isAct ? "active" : ""}">
          <div style="display:flex;align-items:center;gap:12px">
            <div class="icon-tile">${jellyIcon(m.role === "lid" ? "sparkles" : m.role === "par" ? "type" : m.role === "vad" ? "activity" : "globe", 18)}</div>
            <div>
              <div style="font-size:13px;font-weight:500">${esc(m.file)}</div>
              <div style="font-size:12px;color:var(--text-mut)">${esc(m.languages)}</div>
            </div>
          </div>
          <div style="display:flex;align-items:center;gap:16px">
            <span class="mono" style="font-size:12px;color:var(--text-sec)">${m.size_mb.toFixed(1)} MiB · ${m.speed_label}</span>
            ${dl ? `<span class="mono" style="font-size:12px;color:var(--text-pri)">${dl.pct}%</span>` :
              m.installed
                ? ((m.role === "pack" || m.role === "whisper")
                    ? `<button class="btn ${isAct ? "btn-primary" : ""}" data-use="${m.file}">${isAct ? "Active" : "Set active"}</button>`
                    : `<span style="color:var(--text-sec);font-size:12px;font-weight:500">Loaded</span>`)
                : `<button class="btn btn-primary" data-dl="${m.file}">Download</button>`}
          </div>
        </div>
        ${dl ? `<div style="padding:0 16px 8px"><div class="progress-track"><div class="progress-fill" style="width:${dl.pct}%"></div></div></div>` : ""}`;
      }).join("")}
    </div>

    <div class="panel" style="display:flex;align-items:center;gap:12px;padding:12px 16px;background:var(--bg-raised)">
      ${jellyIcon("info", 16)}
      <span style="font-size:12px;color:var(--text-sec)">Nepali GGML models are in <strong>Available</strong> — running <code>.bin</code> packs uses <code>whisper-cli.exe</code> (in <code>%APPDATA%\\TinyASR\\bin\\</code> or PATH).</span>
    </div>
  `;
  document.getElementById("importPackBtn").onclick = () => showToast("Drop a .tzf.gz file into %APPDATA%\\TinyASR\\models\\");
  el.querySelectorAll("[data-use]").forEach((b) => {
    b.onclick = () => { state.config.active_pack = b.dataset.use; persistConfig(); showToast(`Active pack: ${b.dataset.use}`); render(); };
  });
  el.querySelectorAll("[data-dl]").forEach((b) => {
    b.onclick = () => triggerDownload(b.dataset.dl, false);
  });
}

function triggerDownload(file, allowOnce) {
  if (state.config.strict_offline_mode && !allowOnce) {
    showModal(`
      <div style="font-size:18px;font-weight:500">Strict offline mode is on</div>
      <p style="font-size:13px;color:var(--text-sec);line-height:1.5">Allow ${esc(file)} download?</p>
      <div style="display:flex;gap:12px">
        <button class="btn btn-primary" style="flex:1" id="dlOnceBtn">Download once</button>
        <button class="btn" style="flex:1" id="stayOffBtn">Stay offline</button>
      </div>
    `);
    document.getElementById("stayOffBtn").onclick = closeModal;
    document.getElementById("dlOnceBtn").onclick = () => { closeModal(); triggerDownload(file, true); };
    return;
  }
  state.downloads[file] = { pct: 4 };
  render();
  if (hasIpc()) {
    send("download_pack", { file, allow_once: allowOnce });
  } else {
    const iv = setInterval(() => {
      state.downloads[file].pct = Math.min(100, state.downloads[file].pct + 18);
      if (state.downloads[file].pct >= 100) {
        clearInterval(iv);
        delete state.downloads[file];
        const m = state.models.find((x) => x.file === file);
        if (m) m.installed = true;
        showToast(`Verified ${file}`);
      }
      render();
    }, 300);
  }
}

function renderFiles(el) {
  el.innerHTML = `
    <div class="head-row">
      <div class="page-title">File transcription</div>
      <button class="btn btn-primary" id="addFilesBtn">${jellyIcon("plus", 13)} Add files</button>
      <input type="file" id="filePicker" multiple accept="audio/*,video/*" class="hidden" />
    </div>
    <div class="drop-zone" id="dropZone">
      <div class="icon-tile" style="width:52px;height:52px;border-radius:26px">${jellyIcon("upload", 22)}</div>
      <span style="font-size:16px;font-weight:500">Drop files</span>
      <span style="font-size:12px;color:var(--text-mut)">Any audio or video format (MP4 · MKV · MOV · AVI · WEBM · MP3 · WAV · M4A…)</span>
    </div>
    <div class="head-row">
      <span style="font-size:14px;font-weight:500;color:var(--text-sec)">Queue (${state.files.length}) · Saves to Downloads</span>
      <div class="seg-tabs">
        ${["TXT", "SRT", "VTT", "JSON"].map((f) => `<button class="seg-tab mono ${state.outputFormat === f ? "active" : ""}" style="font-size:12px;padding:0 12px" data-fmt="${f}">${f}</button>`).join("")}
      </div>
    </div>
    <div style="display:flex;flex-direction:column;gap:8px">
      ${state.files.length === 0 ? `
        <div class="panel" style="display:flex;justify-content:center;align-items:center;padding:28px 24px;color:var(--text-mut);font-size:13px">
          No files in queue
        </div>
      ` : state.files.map((f, idx) => `
        <div class="panel" style="padding:16px 20px;display:flex;flex-direction:column;gap:8px">
          <div class="head-row">
            <div style="min-width:0">
              <div style="font-size:13px;font-weight:500;overflow:hidden;text-overflow:ellipsis;white-space:nowrap">${esc(f.name)}</div>
              <div style="font-size:12px;color:${f.status === "error" ? "var(--danger)" : "var(--text-mut)"}">${esc(f.exportedPath ? `Saved: ${f.exportedPath}` : f.meta)}</div>
            </div>
            <div style="display:flex;gap:8px;flex-shrink:0">
              ${f.exportedPath ? `<button class="btn" data-open-dir="${idx}">Open folder</button>` : ""}
              <button class="btn ${f.status === "done" ? "btn-primary" : ""}" data-fidx="${idx}">
                ${f.status === "done" ? `Export ${state.outputFormat}` : f.status === "decoding" ? "Cancel" : "Remove"}
              </button>
            </div>
          </div>
          ${f.status === "decoding" ? `<div class="progress-track"><div class="progress-fill" style="width:55%"></div></div>` : ""}
        </div>
      `).join("")}
    </div>
  `;
  const dz = document.getElementById("dropZone");
  const fp = document.getElementById("filePicker");
  dz.ondragover = (e) => { e.preventDefault(); dz.classList.add("dragover"); };
  dz.ondragleave = () => dz.classList.remove("dragover");
  dz.ondrop = (e) => {
    e.preventDefault();
    dz.classList.remove("dragover");
    if (hasIpc()) {
      showToast("Use Add files to pick audio or video from disk");
    } else {
      for (const file of e.dataTransfer.files) {
        state.files.push({ id: Date.now() + Math.random(), name: file.name, meta: "Queued", progress: 0, status: "queued" });
      }
      render();
    }
  };
  document.getElementById("addFilesBtn").onclick = () => {
    if (hasIpc()) send("pick_files");
    else fp.click();
  };
  fp.onchange = (e) => {
    for (const file of e.target.files) {
      state.files.push({ id: Date.now() + Math.random(), name: file.name, meta: "Queued", progress: 0, status: "queued" });
    }
    if (e.target.files.length > 0) showToast(`Added ${e.target.files.length} file(s)`);
    render();
  };
  el.querySelectorAll("[data-fmt]").forEach((b) => b.onclick = () => { state.outputFormat = b.dataset.fmt; render(); });
  el.querySelectorAll("[data-open-dir]").forEach((b) => {
    b.onclick = () => {
      const item = state.files[Number(b.dataset.openDir)];
      if (item?.exportedPath) send("open_path_folder", { path: item.exportedPath });
    };
  });
  el.querySelectorAll("[data-fidx]").forEach((b) => {
    b.onclick = () => {
      const idx = Number(b.dataset.fidx);
      const item = state.files[idx];
      if (item.status === "done") {
        send("export_file", {
          id: item.id,
          name: item.name,
          format: state.outputFormat,
          duration_s: item.duration_s || 0,
          cues: item.cues || []
        });
      } else {
        state.files.splice(idx, 1);
        render();
      }
    };
  });
}

function renderAudio(el) {
  const segCount = 40;
  const activeSegs = state.audioLevel.stream_active ? Math.round(state.audioLevel.level_01 * segCount) : 0;
  const segsHtml = Array.from({ length: segCount }, (_, i) => {
    let bg = "#E5E7EB";
    if (i < activeSegs) bg = i < 16 ? "#16A34A" : i < 25 ? "#84CC16" : i < 31 ? "#D97706" : "#DC2626";
    return `<span class="db-seg" style="background:${bg}"></span>`;
  }).join("");

  el.innerHTML = `
    <div class="page-title">Audio &amp; microphone</div>
    <div class="panel" style="display:flex;flex-direction:column;gap:16px">
      <div class="head-row">
        <div style="display:flex;align-items:center;gap:12px">
          <div class="icon-tile" style="width:40px;height:40px;border-radius:20px">${jellyIcon("mic", 20)}</div>
          <div>
            <div style="font-size:14px;font-weight:500">${esc(state.audioLevel.device_name)}</div>
            <div style="font-size:12px;color:var(--text-mut)">16 kHz mono</div>
          </div>
        </div>
        <select id="micSelect" class="btn" style="padding-right:12px">
          ${state.devices.map((d) => `<option value="${esc(d)}" ${d === state.config.selected_mic ? "selected" : ""}>${esc(d)}</option>`).join("")}
        </select>
      </div>
      <div class="db-meter" id="dbMeter">${segsHtml}</div>
      <div class="head-row">
        <span style="font-size:12px;color:var(--text-sec)" id="dbReadout">${state.audioLevel.stream_active ? `Live input level · ${state.audioLevel.rms_db.toFixed(0)} dB` : "Mic idle"}</span>
        <span class="mono" style="font-size:12px;color:var(--text-mut)" id="peakReadout">${state.audioLevel.stream_active ? `Peak ${state.audioLevel.peak_db.toFixed(0)} dB` : "Off"}</span>
      </div>
    </div>

    <div class="split">
      <div class="panel" style="flex:1;display:flex;flex-direction:column;gap:20px">
        <span style="font-size:15px;font-weight:500">Silero VAD sensitivity</span>
        <div class="slider-row">
          <div class="head-row"><span style="font-size:13px">Speech threshold</span><span class="mono" style="font-size:12px;color:var(--text-sec)" id="vadVal">${state.config.vad_threshold.toFixed(2)}</span></div>
          <input type="range" min="0.1" max="0.95" step="0.05" value="${state.config.vad_threshold}" id="vadSlider" />
        </div>
        <div class="slider-row amber">
          <div class="head-row"><span style="font-size:13px">Silence stop delay</span><span class="mono" style="font-size:12px;color:var(--text-sec)" id="silVal">${state.config.silence_delay_ms} ms</span></div>
          <input type="range" min="250" max="1500" step="50" value="${state.config.silence_delay_ms}" id="silSlider" />
        </div>
        <div class="slider-row emerald">
          <div class="head-row"><span style="font-size:13px">Software input gain</span><span class="mono" style="font-size:12px;color:var(--text-sec)" id="gainVal">+${state.config.input_gain_db.toFixed(1)} dB</span></div>
          <input type="range" min="0" max="12" step="0.5" value="${state.config.input_gain_db}" id="gainSlider" />
        </div>
      </div>

      <div class="panel" style="flex:1;display:flex;flex-direction:column;gap:12px">
        <span style="font-size:15px;font-weight:500">Recording mode</span>
        ${[["hold", "Hold to talk"], ["toggle", "Toggle lock"], ["continuous", "Continuous notes"]]
          .map(([k, t]) => `
            <div class="mode-row ${state.config.recording_mode === k ? "active" : ""}" data-mode="${k}">
              <span style="font-size:13px;font-weight:${state.config.recording_mode === k ? "500" : "400"}">${t}</span>
              <span class="ico-ok">${state.config.recording_mode === k ? jellyIcon("check", 16) : ""}</span>
            </div>`).join("")}
        <div class="toggle-row" style="margin-top:8px">
          <span style="font-size:13px;color:var(--text-sec)">Subtle start &amp; stop chime</span>
          <div class="switch ${state.config.sound_cue ? "on" : ""}" id="chimeSwitch"><span class="switch-knob"></span></div>
        </div>
      </div>
    </div>
  `;
  document.getElementById("micSelect").onchange = (e) => { state.config.selected_mic = e.target.value; persistConfig(); };
  document.getElementById("vadSlider").oninput = (e) => { state.config.vad_threshold = Number(e.target.value); document.getElementById("vadVal").textContent = state.config.vad_threshold.toFixed(2); persistConfig(); };
  document.getElementById("silSlider").oninput = (e) => { state.config.silence_delay_ms = Number(e.target.value); document.getElementById("silVal").textContent = `${state.config.silence_delay_ms} ms`; persistConfig(); };
  document.getElementById("gainSlider").oninput = (e) => { state.config.input_gain_db = Number(e.target.value); document.getElementById("gainVal").textContent = `+${state.config.input_gain_db.toFixed(1)} dB`; persistConfig(); };
  el.querySelectorAll("[data-mode]").forEach((m) => m.onclick = () => { state.config.recording_mode = m.dataset.mode; persistConfig(); render(); });
  document.getElementById("chimeSwitch").onclick = (e) => {
    state.config.sound_cue = !state.config.sound_cue;
    e.currentTarget.classList.toggle("on", !!state.config.sound_cue);
    persistConfig();
  };
}

function keyFromEvent(e) {
  const c = e.code || "";
  if (c === "Space") return "Space";
  if (c === "Enter") return "Enter";
  if (c === "Tab") return "Tab";
  if (c === "Backquote") return "`";
  if (c === "Minus") return "-";
  if (c === "Equal") return "=";
  if (c === "Semicolon") return ";";
  if (c === "Quote") return "'";
  if (c === "Comma") return ",";
  if (c === "Period") return ".";
  if (c === "Slash") return "/";
  if (c === "Backslash") return "\\";
  if (c === "BracketLeft") return "[";
  if (c === "BracketRight") return "]";
  if (/^Key[A-Z]$/.test(c)) return c.slice(3);
  if (/^Digit[0-9]$/.test(c)) return c.slice(5);
  if (/^F([1-9]|1[0-2])$/.test(c)) return c;
  if (["Insert", "Delete", "Home", "End", "PageUp", "PageDown", "Pause", "CapsLock"].includes(c)) return c;
  return null;
}

function formatHotkeyParts(spec) {
  return String(spec || "")
    .split("+")
    .filter(Boolean)
    .map((p) => `<span class="keycap">${esc(p)}</span>`)
    .join("");
}

function renderSettings(el) {
  const toggles = [
    ["auto_paste_on_release", "Auto-paste on release"],
    ["auto_punctuation", "Auto-punctuation (tinypar)"],
    ["auto_detect_language", "Auto-detect language (tinylid)"],
    ["reduce_transparency", "Reduce transparency"],
    ["strict_offline_mode", "Strict offline mode"],
    ["show_trace_in_sidebar", "Show Trace in sidebar"],
    ["launch_at_login", "Launch at login"]
  ];
  const dKey = state.config.hotkey_dictate || "Ctrl+Space";
  const pKey = state.config.hotkey_paste || "Ctrl+Shift+V";
  const capD = state.capturingHotkey === "hotkey_dictate";
  const capP = state.capturingHotkey === "hotkey_paste";

  el.innerHTML = `
    <div class="page-title">Settings</div>
    <div class="split">
      <div style="flex:1;display:flex;flex-direction:column;gap:16px">
        <div class="panel" style="display:flex;flex-direction:column;gap:12px">
          <div class="head-row">
            <span style="font-size:15px;font-weight:500;color:var(--text-sec)">Global hotkeys</span>
            <button class="link-btn" style="font-size:12px;color:var(--text-mut)" id="resetHotkeysBtn">Reset</button>
          </div>
          <div class="head-row">
            <span style="font-size:13px">Dictate</span>
            <button class="hotkey-btn ${capD ? "recording" : ""}" data-hk="hotkey_dictate" title="Click to change">
              ${capD ? "Press keys…" : formatHotkeyParts(dKey)}
            </button>
          </div>
          <div class="head-row">
            <span style="font-size:13px">Paste last transcript</span>
            <button class="hotkey-btn ${capP ? "recording" : ""}" data-hk="hotkey_paste" title="Click to change">
              ${capP ? "Press keys…" : formatHotkeyParts(pKey)}
            </button>
          </div>
          <div class="head-row"><span style="font-size:13px">Cancel recording</span><span class="keycap">Esc</span></div>
        </div>
        <div class="panel" style="flex:1;display:flex;flex-direction:column;gap:12px">
          <span style="font-size:15px;font-weight:500;color:var(--text-sec)">Rust engine</span>
          <div class="head-row"><span style="font-size:13px;color:var(--text-sec)">Worker threads</span><span class="mono" style="font-size:12px">${state.config.worker_threads} SIMD threads</span></div>
          <div class="head-row"><span style="font-size:13px;color:var(--text-sec)">Soft memory limit</span><span class="mono" style="font-size:12px">${state.config.soft_ram_limit_mb} MB</span></div>
          <div class="head-row"><span style="font-size:13px;color:var(--text-sec)">Instruction set</span><span class="mono" style="font-size:12px">${esc(state.stats.instruction_set)}</span></div>
          <div class="head-row"><span style="font-size:13px;color:var(--text-sec)">Idle unload</span><span class="mono" style="font-size:12px">Stay warm</span></div>
        </div>
      </div>

      <div class="panel" style="flex:1;display:flex;flex-direction:column;justify-content:space-between">
        <div style="display:flex;flex-direction:column;gap:16px">
          <span style="font-size:15px;font-weight:500">Preferences</span>
          ${toggles.map(([key, label]) => `
            <div class="toggle-row">
              <span style="font-size:13px">${label}</span>
              <div class="switch ${state.config[key] ? "on" : ""}" data-tkey="${key}"><span class="switch-knob"></span></div>
            </div>`).join("")}
        </div>
        <div class="head-row" style="border-top:1px solid var(--border-card);padding-top:12px;margin-top:16px">
          <span style="font-size:12px;color:var(--text-mut)">TinyASR Desktop v0.1.0 · Apache 2.0</span>
          <span class="mono" style="font-size:12px;color:var(--text-sec)">Zero telemetry</span>
        </div>
      </div>
    </div>
  `;
  el.querySelectorAll("[data-hk]").forEach((btn) => {
    btn.onclick = () => {
      state.capturingHotkey = state.capturingHotkey === btn.dataset.hk ? null : btn.dataset.hk;
      render();
    };
  });
  document.getElementById("resetHotkeysBtn").onclick = () => {
    state.capturingHotkey = null;
    state.config.hotkey_dictate = "Ctrl+Space";
    state.config.hotkey_paste = "Ctrl+Shift+V";
    persistConfig();
    showToast("Hotkeys reset to default");
    render();
  };
  el.querySelectorAll("[data-tkey]").forEach((sw) => {
    sw.onclick = () => {
      const k = sw.dataset.tkey;
      state.config[k] = !state.config[k];
      sw.classList.toggle("on", !!state.config[k]);
      persistConfig();
      if (k === "reduce_transparency" || k === "show_trace_in_sidebar") {
        setTimeout(() => render(), 190);
      }
    };
  });
}

let lastRenderedView = null;

function render() {
  updateEngineMeta();
  renderTopbar();
  const el = document.getElementById("viewContainer");
  const viewChanged = lastRenderedView !== state.view;
  lastRenderedView = state.view;
  if (state.view === "home") renderHome(el);
  else if (state.view === "history") renderHistory(el);
  else if (state.view === "trace") renderTrace(el);
  else if (state.view === "models") renderModels(el);
  else if (state.view === "files") renderFiles(el);
  else if (state.view === "audio") renderAudio(el);
  else if (state.view === "settings") renderSettings(el);
  if (viewChanged) {
    el.classList.remove("view-enter");
    void el.offsetWidth;
    el.classList.add("view-enter");
  }
}

function setLiveTranscript() {}
function showOverlay() {}
function hideOverlay() {}

function startRecording() {
  if (state.recording) return;
  state.recording = true;
  send("start_recording");
}

function stopRecording() {
  if (!state.recording) return;
  state.recording = false;
  send("stop_recording");
}

function cancelRecording() {
  if (!state.recording) return;
  state.recording = false;
  send("cancel_recording");
}

window.__tinyasrEvent = (name, data) => {
  if (name === "init") {
    state.config = data.config;
    state.history = data.history;
    state.devices = data.devices;
    state.models = data.models;
    state.stats = data.stats;
    if (state.history[0]) state.selectedId = state.history[0].id;
    document.body.classList.toggle("reduce-transparency", !!state.config.reduce_transparency);
    document.getElementById("advancedNavGroup").classList.toggle("hidden", !state.config.show_trace_in_sidebar);
    render();
    if (!state.config.onboarding_completed) showOnboardingModal();
  } else if (name === "history") {
    state.history = data;
    render();
  } else if (name === "models") {
    state.models = data;
    render();
  } else if (name === "audio_level") {
    state.audioLevel = data;
    const meter = document.getElementById("dbMeter");
    if (meter) {
      const segs = meter.querySelectorAll(".db-seg");
      const active = data.stream_active ? Math.round(data.level_01 * segs.length) : 0;
      segs.forEach((s, i) => {
        s.style.background = i < active ? (i < 16 ? "#16A34A" : i < 25 ? "#84CC16" : i < 31 ? "#D97706" : "#DC2626") : "#E5E7EB";
      });
      const dr = document.getElementById("dbReadout");
      const pr = document.getElementById("peakReadout");
      if (dr) dr.textContent = data.stream_active ? `Live input level · ${data.rms_db.toFixed(0)} dB` : "Mic idle";
      if (pr) pr.textContent = data.stream_active ? `Peak ${data.peak_db.toFixed(0)} dB` : "Off";
    }
  } else if (name === "stats") {
    state.stats = data;
    render();
  } else if (name === "partial_text") {
    setLiveTranscript(data.solid, data.draft);
  } else if (name === "decoding") {
    if (data.active) {
      showOverlay();
    } else if (!state.recording) {
      hideOverlay();
    }
  } else if (name === "recording") {
    if (data.active) {
      if (!state.recording) startRecording();
    } else {
      state.recording = false;
      clearInterval(state.recTimer);
      hideOverlay();
      if (data.item) {
        state.selectedId = data.item.id;
        showToast(`Saved #${data.item.id} (${data.item.words}w · ${data.item.cpu_ms} ms)`);
      } else if (data.error) {
        showToast(data.error);
      }
    }
  } else if (name === "download_progress") {
    state.downloads[data.file] = data;
    if (state.view === "models") render();
  } else if (name === "download_done") {
    delete state.downloads[data.file];
    state.models = data.models;
    showToast(`Verified ${data.file} (${data.sha256})`);
    if (state.view === "models") render();
  } else if (name === "recovery") {
    if (data.kind === "admin_paste") {
      showModal(`
        <div style="font-size:18px;font-weight:500">Paste failed (Admin app)</div>
        <p style="font-size:13px;color:var(--text-sec);line-height:1.5">Admin window blocked paste. Copied to clipboard.</p>
        <div style="display:flex;gap:12px">
          <button class="btn btn-primary" style="flex:1" id="mCopy">Copy again</button>
          <button class="btn" style="flex:1" id="mClose">Done</button>
        </div>
      `);
      document.getElementById("mCopy").onclick = () => { send("copy_text", { text: data.text }); closeModal(); };
      document.getElementById("mClose").onclick = closeModal;
    } else if (data.kind === "download_failed") {
      delete state.downloads[data.file];
      showModal(`
        <div style="font-size:18px;font-weight:500">Download failed / corrupt</div>
        <p style="font-size:13px;color:var(--text-sec);line-height:1.5">${esc(data.error)}.</p>
        <div style="display:flex;gap:12px">
          <button class="btn btn-primary" style="flex:1" id="mRetry">Retry download</button>
          <button class="btn" style="flex:1" id="mClose">Close</button>
        </div>
      `);
      document.getElementById("mRetry").onclick = () => { closeModal(); triggerDownload(data.file, true); };
      document.getElementById("mClose").onclick = closeModal;
      render();
    } else if (data.kind === "offline_conflict") {
      delete state.downloads[data.file];
      triggerDownload(data.file, false);
    }
  } else if (name === "files_picked") {
    let nextBase = Date.now();
    for (const f of data) {
      const id = nextBase++;
      state.files.push({ id, name: f.name, path: f.path, meta: "Transcribing locally…", status: "decoding", cues: [] });
      send("transcribe_file", { id, path: f.path });
    }
    if (state.view === "files") render();
  } else if (name === "file_done") {
    const it = state.files.find((f) => f.id === data.id);
    if (it) {
      it.status = "done";
      it.duration_s = data.duration_s;
      it.cues = data.cues;
      it.meta = `${data.duration_s.toFixed(1)}s · ${data.words} words · ${data.speed_x}× RT`;
    }
    showToast(`Finished ${data.name}`);
    if (state.view === "files") render();
  } else if (name === "file_error") {
    const it = state.files.find((f) => f.id === data.id);
    if (it) {
      it.status = "error";
      it.meta = data.error;
    }
    showToast(data.error);
    if (state.view === "files") render();
  } else if (name === "file_exported") {
    const it = state.files.find((f) => f.id === data.id);
    if (it) it.exportedPath = data.path;
    if (state.view === "files") render();
  } else if (name === "toast") {
    showToast(data.message);
  }
};

document.querySelectorAll(".nav-item").forEach((btn) => {
  btn.onclick = () => setView(btn.dataset.view);
});
document.getElementById("navBack").onclick = () => {
  if (state.navIdx > 0) { state.navIdx--; setView(state.navStack[state.navIdx], false); }
};
document.getElementById("navFwd").onclick = () => {
  if (state.navIdx < state.navStack.length - 1) { state.navIdx++; setView(state.navStack[state.navIdx], false); }
};
document.getElementById("winMin").onclick = () => send("win_minimize");
document.getElementById("winMax").onclick = () => send("win_maximize");
document.getElementById("winClose").onclick = () => send("win_close");
document.querySelectorAll("[data-drag='true']").forEach((el) => {
  el.onmousedown = (e) => {
    if (e.target.closest("button, input, select")) return;
    send("win_drag");
  };
});
const loStopEl = document.getElementById("loStopBtn");
if (loStopEl) loStopEl.onclick = stopRecording;
const loCancelEl = document.getElementById("loCancelBtn");
if (loCancelEl) loCancelEl.onclick = cancelRecording;
document.getElementById("toastUndo").onclick = () => {
  if (state.lastDeleted) {
    const it = state.lastDeleted;
    state.history.unshift(it);
    state.history.sort((a, b) => b.id - a.id);
    send("restore_item", it);
    state.lastDeleted = null;
    document.getElementById("toastBar").classList.add("hidden");
    render();
  }
};
window.addEventListener("keydown", (e) => {
  if (state.capturingHotkey) {
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") {
      state.capturingHotkey = null;
      render();
      return;
    }
    const key = keyFromEvent(e);
    if (!key) return;
    const parts = [];
    if (e.ctrlKey) parts.push("Ctrl");
    if (e.altKey) parts.push("Alt");
    if (e.shiftKey) parts.push("Shift");
    if (e.metaKey) parts.push("Win");
    if (parts.length === 0 && !/^F([1-9]|1[0-2])$/.test(key) && key !== "Pause") {
      showToast("Add Ctrl, Alt, Shift, or use an F-key");
      return;
    }
    parts.push(key);
    const combo = parts.join("+");
    const target = state.capturingHotkey;
    state.capturingHotkey = null;
    state.config[target] = combo;
    persistConfig();
    if (!hasIpc()) showToast(`Shortcut set to ${combo}`);
    render();
    return;
  }
  if (e.key === "Escape" && state.recording) cancelRecording();
  if (e.key === "Escape" && !document.getElementById("modalBackdrop").classList.contains("hidden")) closeModal();
});

hydrateJelly(document);
render();
send("init");
