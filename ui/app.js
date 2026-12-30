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
  selectedId: 256,
  selectedChunk: 3,
  searchQuery: "",
  outputFormat: "SRT",
  audioLevel: { rms_db: -18, peak_db: -9, level_01: 0.65, device_name: "Default Windows Device", mic_available: true },
  devices: ["Default Windows Device", "Microphone Array (Realtek Audio)"],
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
    onboarding_completed: true
  },
  history: [
    {
      id: 256,
      title: "J7LiteCam build note",
      text: "J7LiteCam build note: test 40 Mbps in low light and keep noise reduction off for cleaner shadows tonight. Also confirm upright 16:9 output when holding the phone in landscape before pushing the release tag.",
      preview: "J7LiteCam build note: test 40 Mbps in low light and keep noise reduction off...",
      lang: "EN",
      pack: "en-es-it-pt.tzf.gz",
      duration_s: 9.4,
      words: 34,
      speed_x: 128,
      cpu_ms: 62,
      time_label: "16:58",
      date_group: "Today",
      pinned: false
    },
    {
      id: 255,
      title: "Verify encoderRotMatrix",
      text: "Verify encoderRotMatrix across all four orientations before tagging v0.4.0 release.",
      preview: "Verify encoderRotMatrix across all four orientations before tagging v0.4.0.",
      lang: "EN",
      pack: "en-es-it-pt.tzf.gz",
      duration_s: 6.2,
      words: 11,
      speed_x: 125,
      cpu_ms: 48,
      time_label: "16:41",
      date_group: "Today",
      pinned: true
    },
    {
      id: 254,
      title: "मीटिंग नोट्स पीडीएफ",
      text: "नमस्ते, आज शाम मीटिंग के लिए नोट्स तैयार कर लेना और पीडीएफ भेज देना।",
      preview: "नमस्ते, आज शाम मीटिंग के लिए नोट्स तैयार कर लेना और पीडीएफ भेज देना।",
      lang: "HI",
      pack: "hi-mr-ur.tzf.gz",
      duration_s: 5.8,
      words: 14,
      speed_x: 119,
      cpu_ms: 49,
      time_label: "15:19",
      date_group: "Today",
      pinned: false
    },
    {
      id: 253,
      title: "TinyASR 4 SIMD threads",
      text: "Switch TinyASR default thread count from two to four for faster first-token latency.",
      preview: "Switch TinyASR default thread count from 2 to 4 for faster first-token latency.",
      lang: "EN",
      pack: "en-es-it-pt.tzf.gz",
      duration_s: 4.1,
      words: 14,
      speed_x: 131,
      cpu_ms: 32,
      time_label: "14:07",
      date_group: "Today",
      pinned: false
    }
  ],
  models: [
    { file: "en-es-it-pt.tzf.gz", languages: "English · Spanish · Italian · Portuguese", size_mb: 34.0, speed_label: "128× RT", role: "pack", color: "blue", installed: true },
    { file: "hi-mr-ur.tzf.gz", languages: "Hindi · Marathi · Urdu", size_mb: 36.2, speed_label: "119× RT", role: "pack", color: "emerald", installed: true },
    { file: "tinylid.bin.gz", languages: "Language auto-detection (75 codes)", size_mb: 4.0, speed_label: "Instant", role: "lid", color: "violet", installed: true },
    { file: "tinypar.tpar.gz", languages: "Punctuation & paragraph formatter", size_mb: 0.7, speed_label: "Instant", role: "par", color: "amber", installed: true },
    { file: "de-fr-nl-es.tzf.gz", languages: "German · French · Dutch · Spanish", size_mb: 35.4, speed_label: "124× RT", role: "pack", color: "cyan", installed: false },
    { file: "silero_vad.onnx.gz", languages: "Silero VAD speech segmentation", size_mb: 1.9, speed_label: "Instant", role: "vad", color: "teal", installed: true }
  ],
  downloads: {},
  files: [
    { name: "client_call_dec30.m4a", meta: "42:18 · Decoding 74% · 5s left", progress: 74, status: "decoding" },
    { name: "j7litecam_field_test.mp4", meta: "06:44 · Complete · 129× RT", progress: 100, status: "done" },
    { name: "voice_memo_idea.wav", meta: "01:12 · Queued", progress: 0, status: "queued" }
  ],
  stats: {
    instruction_set: "AVX2 + FMA",
    ram_used_mb: 42.0,
    ram_total_mb: 128.0,
    sys_mb: 3.8, vad_mb: 1.6, buf_mb: 2.6, weights_mb: 34.0, free_mb: 86.0,
    cpu_total_ms: 62, vad_ms: 4, decode_ms: 49, punct_ms: 5, paste_ms: 4, speed_x: 128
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
      const bg = i === playedCount ? playheadColor : i < playedCount ? activeColor : "rgba(255,255,255,0.34)";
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
    const labels = {
      home: "Offline · Hold Ctrl + Space to dictate",
      files: "Batch mode · 16 kHz local ffmpeg extraction",
      audio: `Default input · ${state.audioLevel.device_name} · ${state.audioLevel.rms_db.toFixed(0)} dB`,
      settings: "Saved locally · %APPDATA%\\TinyASR\\config.json"
    };
    tc.innerHTML = `<div class="status-pill">${esc(labels[state.view] || "TinyASR Desktop")}</div>`;
  }
}

function renderHome(el) {
  const last = state.history[0];
  const heights = [6, 12, 8, 4, 4, 10, 16, 22, 14, 18, 24, 12, 6, 4, 10, 18, 22, 14, 8, 12, 6, 4, 6, 10];
  const rowIcons = ["voice", "transcribe", "globe", "sparkles"];
  el.innerHTML = `
    <div class="panel hero-stage">
      <div class="hero-glow-orange"></div>
      <div class="hero-glow-lime"></div>
      <span class="hero-eyebrow">Offline · ${state.stats.speed_x}× real-time · Zero cloud</span>
      <button class="mic-orb-wrap" id="heroMicBtn" title="Hold or click to dictate">
        <span class="mic-orb-inner">
          ${jellyIcon("mic", 30)}
        </span>
      </button>
      <div class="hero-title">Hold Ctrl + Space to speak</div>
      ${last ? `
      <div class="last-wrap">
        <span class="last-label">Last dictation · #${last.id} · ${last.words} words</span>
        <div class="wave-pill">
          <button class="play-orb" id="homePlayBtn" title="Preview">${jellyIcon("play", 18)}</button>
          <div class="bars">${waveBars(heights, 13, "#FF8A5B", "#FF5722")}</div>
          <span class="mono" style="font-size:11.5px;color:var(--text-sec)">0:0${Math.min(9, Math.round(last.duration_s))}</span>
        </div>
      </div>` : ""}
    </div>

    <div class="head-row">
      <strong style="font-size:15px">Recent dictations</strong>
      <button class="btn" style="height:28px;font-size:12px" id="seeAllBtn">See all ${state.history.length} ${jellyIcon("arrow-right", 13)}</button>
    </div>

    <div class="recent-list">
      ${state.history.slice(0, 4).map((it, idx) => `
        <div class="recent-row ${idx === 0 ? "first" : ""}" data-open-id="${it.id}">
          <div class="recent-txt">
            ${jellyIcon(it.lang === "HI" ? "globe" : rowIcons[idx % rowIcons.length], 15)}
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
  document.getElementById("seeAllBtn").onclick = () => setView("history");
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
      <input class="search-input" id="histSearch" placeholder="Search transcripts..." value="${esc(state.searchQuery)}" />
    </div>
    ${list.length === 0 ? `
      <div class="panel" style="flex:1;display:flex;flex-direction:column;justify-content:center;align-items:center;gap:14px;text-align:center">
        <div class="icon-tile" style="width:58px;height:58px;border-radius:29px;background:rgba(59,130,246,0.18);border-color:rgba(59,130,246,0.55)">${jellyIcon("search-x", 28)}</div>
        <strong style="font-size:18px">No search results</strong>
        <p style="font-size:13px;color:var(--text-sec);max-width:340px">No local transcripts match "${esc(state.searchQuery)}". Try fewer keywords or clear active filters.</p>
        <button class="btn btn-blue" id="clearHistSearch">Clear search</button>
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
            <span class="mono" style="font-size:11px;color:var(--text-mut)">#${active.id} · ${active.date_group}, ${active.time_label} · ${active.words} words · ${active.speed_x}× RT</span>
            <button class="btn" style="height:28px;padding:0 10px;font-size:12px" id="pinBtn">${active.pinned ? `${jellyIcon("bookmark", 13)} Pinned` : `${jellyIcon("bookmark", 13, "j-muted")} Pin`}</button>
          </div>
          <div style="font-size:22px;font-weight:600;letter-spacing:-0.02em">${esc(active.title)}</div>
          <div class="reading-body">${esc(active.text)}</div>
          <div class="wave-pill" style="width:100%">
            <button class="play-orb" id="clipPlayBtn">${jellyIcon("play", 18)}</button>
            <div class="bars">${waveBars(ch, 10, "#60A5FA", "#FF5722")}</div>
            <span class="mono" style="font-size:11px;color:var(--text-sec)">03.6 / ${active.duration_s.toFixed(1)}</span>
          </div>
        </div>
        <div class="head-row">
          <button class="btn" id="delBtn">Delete</button>
          <div style="display:flex;gap:8px">
            <button class="btn" id="traceBtn">Inspect Trace</button>
            <button class="btn" id="copyBtn">Copy</button>
            <button class="btn btn-lime" id="pasteBtn">${jellyIcon("check", 14)} Paste at cursor</button>
          </div>
        </div>
      </div>
    </div>`}
  `;
  const si = document.getElementById("histSearch");
  si.oninput = (e) => { state.searchQuery = e.target.value; render(); };
  const cs = document.getElementById("clearHistSearch");
  if (cs) cs.onclick = () => { state.searchQuery = ""; state.historyTab = "all"; render(); };
  el.querySelectorAll("[data-nid]").forEach((r) => {
    r.onclick = () => { state.selectedId = Number(r.dataset.nid); render(); };
  });
  if (active) {
    document.getElementById("pinBtn").onclick = () => {
      active.pinned = !active.pinned;
      send("toggle_pin", { id: active.id });
      render();
    };
    document.getElementById("copyBtn").onclick = () => {
      send("copy_text", { text: active.text });
      navigator.clipboard?.writeText(active.text).catch(() => {});
      showToast("Copied to clipboard");
    };
    document.getElementById("pasteBtn").onclick = () => {
      send("paste_text", { text: active.text });
      showToast("Pasted at cursor");
    };
    document.getElementById("traceBtn").onclick = () => setView("trace");
    document.getElementById("clipPlayBtn").onclick = () => showToast(`Playing #${active.id} (${active.duration_s.toFixed(1)}s)`);
    document.getElementById("delBtn").onclick = () => {
      showModal(`
        <strong style="font-size:18px">Delete dictation #${active.id}?</strong>
        <p style="font-size:13px;color:var(--text-sec);line-height:1.5">Removes the local audio clip and transcript permanently. Undo stays available for 5 seconds.</p>
        <div style="display:flex;gap:10px">
          <button class="btn btn-amber" style="flex:1" id="confirmDelBtn">Delete permanently</button>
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
  if (state.traceTab === "json") {
    el.innerHTML = `<div class="panel" style="flex:1;overflow:auto"><pre class="mono" style="font-size:12px;line-height:1.6;color:#E2E8F0;user-select:text">${esc(JSON.stringify({ transcript: active, engine: st }, null, 2))}</pre></div>`;
    return;
  }
  const dots = Array.from({ length: 96 }, (_, i) => {
    const col = i < 3 ? "#A78BFA" : i < 5 ? "#34D399" : i < 7 ? "#FBBF24" : i < 32 ? "#60A5FA" : "rgba(255,255,255,0.12)";
    return `<div class="mem-dot" style="background:${col}"></div>`;
  }).join("");

  el.innerHTML = `
    <div class="head-row">
      <div>
        <div class="page-title">Dictation trace #${active.id} (Advanced)</div>
        <div class="page-sub">${active.duration_s.toFixed(1)}s audio · ${active.words} words · ${st.cpu_total_ms} ms total CPU processing · ${st.speed_x}× real-time</div>
      </div>
      <div style="display:flex;gap:8px">
        <button class="btn" id="traceReplayBtn">${jellyIcon("play", 14)} Replay</button>
        <button class="btn" id="traceExportBtn">Export JSON</button>
      </div>
    </div>

    <div class="panel timeline-card">
      <div class="head-row">
        <span class="mono" style="font-size:10px;color:var(--text-sec)">AUDIO TIMELINE (0.0s – ${active.duration_s.toFixed(1)}s recording)</span>
        <span class="mono" style="font-size:10px;color:#C4B5FD">Selected: Chunk #0${state.selectedChunk} · INT4 Decode (${st.decode_ms} ms)</span>
      </div>
      <div class="lane"><span style="font-size:12px;color:var(--text-sec)">VAD speech</span>
        <div class="lane-track">
          <div class="span blue" style="left:0%;width:26%">Speech · 2.4s</div>
          <div class="span blue" style="left:30%;width:29%">Speech · 2.8s</div>
          <div class="span blue" style="left:63%;width:26%">Speech · 2.5s</div>
        </div>
      </div>
      <div class="lane"><span style="font-size:12px;color:var(--text-sec)">Silence</span>
        <div class="lane-track">
          <div class="span red" style="left:26%;width:4%"></div>
          <div class="span red" style="left:59%;width:4%"></div>
          <div class="span red" style="left:89%;width:9%">0.7s</div>
        </div>
      </div>
      <div class="lane"><span style="font-size:12px;color:var(--text-sec)">Decode &amp; Paste</span>
        <div class="lane-track">
          <div class="span violet" style="left:14%;width:14%" data-chunk="1">Chunk #01</div>
          <div class="span violet" style="left:45%;width:15%;gap:5px" data-chunk="3">Chunk #03 ${jellyIcon("sparkles", 11)}</div>
          <div class="span emerald" style="left:89%;width:10%">Paste</div>
        </div>
      </div>
      <div class="proc-strip">
        <span class="mono" style="font-size:9.5px">PROCESSING TIME (actual CPU work: ${st.cpu_total_ms} ms total)</span>
        <div class="proc-bar">
          <div style="width:6%;background:#60A5FA"></div>
          <div style="width:79%;background:#A78BFA"></div>
          <div style="width:8%;background:#FBBF24"></div>
          <div style="width:7%;background:#34D399"></div>
        </div>
        <span class="mono" style="font-size:9.5px;color:var(--text-sec)">VAD ${st.vad_ms}ms · Decode ${st.decode_ms}ms · Punct ${st.punct_ms}ms · Paste ${st.paste_ms}ms</span>
      </div>
    </div>

    <div class="split">
      <div class="panel" style="flex:1;display:flex;flex-direction:column;justify-content:space-between">
        <div class="head-row">
          <strong style="font-size:14.5px">Engine stats</strong>
          <span class="mono" style="font-size:9.5px;color:var(--text-mut)">Computed locally</span>
        </div>
        <div class="kpi-grid">
          <div><div class="kpi-label">CPU total</div><div class="kpi-val" style="color:#60A5FA">${st.cpu_total_ms} ms</div></div>
          <div><div class="kpi-label">Speed</div><div class="kpi-val" style="color:var(--lime)">${st.speed_x}× RT</div></div>
          <div><div class="kpi-label">Output</div><div class="kpi-val">${active.words} words</div></div>
          <div><div class="kpi-label">Model pack</div><div class="kpi-val">34.0 MiB</div></div>
        </div>
        <div class="progress-track" style="height:8px;display:flex;gap:3px;background:rgba(255,255,255,0.1)">
          <div style="width:60%;background:#60A5FA;border-radius:4px"></div>
          <div style="width:12%;background:#A78BFA;border-radius:4px"></div>
          <div style="width:8%;background:#FBBF24;border-radius:4px"></div>
        </div>
        <div style="font-size:11.5px;color:var(--text-sec)">Chunk #0${state.selectedChunk} inspector: ${state.config.worker_threads} SIMD threads (${st.instruction_set}) · 100% offline</div>
      </div>

      <div class="panel" style="width:390px;display:flex;flex-direction:column;justify-content:space-between;gap:12px">
        <div class="head-row">
          <strong style="font-size:14.5px">Memory window</strong>
          <span class="mono" style="font-size:11px;color:var(--text-sec)">${st.ram_used_mb.toFixed(1)} / ${st.ram_total_mb.toFixed(0)} MB</span>
        </div>
        <div class="mem-grid">${dots}</div>
        <div class="legend">
          <span><i style="background:#A78BFA"></i>Sys 3.8M</span>
          <span><i style="background:#34D399"></i>VAD 1.6M</span>
          <span><i style="background:#FBBF24"></i>Buf 2.6M</span>
          <span><i style="background:#60A5FA"></i>Wts 34M</span>
          <span><i style="background:rgba(255,255,255,0.28)"></i>Free 86M</span>
        </div>
        <div class="head-row">
          <span style="font-size:11.5px;color:var(--text-mut)">Soft limit at ${state.config.soft_ram_limit_mb} MB</span>
          <button class="btn" style="height:28px;font-size:11.5px" id="clearCacheBtn">Clear cache</button>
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
  const palette = {
    blue: ["#3B82F6", "rgba(59,130,246,0.2)", "rgba(59,130,246,0.55)"],
    emerald: ["#10B981", "rgba(16,185,129,0.2)", "rgba(16,185,129,0.55)"],
    violet: ["#8B5CF6", "rgba(139,92,246,0.2)", "rgba(139,92,246,0.55)"],
    amber: ["#F5A623", "rgba(245,166,35,0.2)", "rgba(245,166,35,0.55)"],
    cyan: ["#06B6D4", "rgba(6,182,212,0.2)", "rgba(6,182,212,0.55)"],
    teal: ["#14B8A6", "rgba(20,184,166,0.2)", "rgba(20,184,166,0.55)"]
  };
  const shown = state.modelsTab === "installed"
    ? state.models.filter((m) => m.installed)
    : state.models.filter((m) => !m.installed);
  const totalMb = state.models.filter((m) => m.installed).reduce((a, b) => a + b.size_mb, 0);

  el.innerHTML = `
    <div class="head-row">
      <div>
        <div class="page-title">Models &amp; packs</div>
        <div class="page-sub">${totalMb.toFixed(1)} MiB stored locally · INT4 Zipformer runs fully offline on CPU</div>
      </div>
      <button class="btn" id="importPackBtn">${jellyIcon("upload", 14)} Import .tzf.gz</button>
    </div>

    <div class="panel" style="padding:10px 12px;display:flex;flex-direction:column;gap:4px">
      ${shown.map((m) => {
        const [fg, bg, br] = palette[m.color] || palette.blue;
        const isAct = m.file === state.config.active_pack;
        const dl = state.downloads[m.file];
        return `
        <div class="pack-row ${isAct ? "active" : ""}">
          <div style="display:flex;align-items:center;gap:14px">
            <div class="icon-tile" style="background:${bg};border-color:${br}">${jellyIcon(m.role === "lid" ? "sparkles" : m.role === "par" ? "type" : m.role === "vad" ? "activity" : "globe", 19)}</div>
            <div>
              <div style="font-size:13.5px;font-weight:600">${esc(m.file)}</div>
              <div style="font-size:12px;color:var(--text-mut)">${esc(m.languages)}</div>
            </div>
          </div>
          <div style="display:flex;align-items:center;gap:14px">
            <span class="mono" style="font-size:11px;color:var(--text-sec)">${m.size_mb.toFixed(1)} MiB · ${m.speed_label}</span>
            ${dl ? `<span class="mono" style="color:#60A5FA;font-size:11px">${dl.pct}%</span>` :
              m.installed
                ? (m.role === "pack"
                    ? `<button class="btn ${isAct ? "btn-lime" : ""}" style="height:28px;font-size:11.5px" data-use="${m.file}">${isAct ? "Active" : "Set active"}</button>`
                    : `<span style="color:${fg};font-size:12px;font-weight:600">Loaded</span>`)
                : `<button class="btn btn-blue" style="height:28px;font-size:11.5px" data-dl="${m.file}">Download</button>`}
          </div>
        </div>
        ${dl ? `<div style="padding:0 14px 8px"><div class="progress-track"><div class="progress-fill" style="width:${dl.pct}%"></div></div></div>` : ""}`;
      }).join("")}
    </div>

    <div class="panel" style="display:flex;align-items:center;gap:12px;padding:13px 16px;background:rgba(139,92,246,0.13);border-color:rgba(139,92,246,0.45)">
      ${jellyIcon("info", 18)}
      <span style="font-size:12px;color:var(--text-sec)">Nepali (ne) isn't in TinyASR yet. Optional <strong>whisper.cpp</strong> fallback requires a one-time <strong>~75–142 MB</strong> download.</span>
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
      <strong style="font-size:18px">Strict offline mode is on</strong>
      <p style="font-size:13px;color:var(--text-sec);line-height:1.5">Allow a one-time download for <strong>${esc(file)}</strong> from Hugging Face or keep all traffic blocked?</p>
      <div style="display:flex;gap:10px">
        <button class="btn btn-violet" style="flex:1" id="dlOnceBtn">Download once</button>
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
        showToast(`Downloaded & verified ${file}`);
      }
      render();
    }, 300);
  }
}

function renderFiles(el) {
  el.innerHTML = `
    <div class="head-row">
      <div class="page-title">File transcription</div>
      <button class="btn btn-lime" id="addFilesBtn">${jellyIcon("plus", 13)} Add files</button>
    </div>
    <div class="drop-zone" id="dropZone">
      <div class="icon-tile" style="width:60px;height:60px;border-radius:30px;background:rgba(255,87,34,0.2);border-color:rgba(255,112,67,0.65)">${jellyIcon("upload", 26)}</div>
      <strong style="font-size:18px">Drop audio or video to transcribe</strong>
      <span style="font-size:12.5px;color:var(--text-sec)">WAV · MP3 · M4A · OGG · FLAC · MP4 — runs 100% offline</span>
    </div>
    <div class="head-row">
      <span style="font-size:14px;font-weight:500;color:var(--text-sec)">Queue (${state.files.length} files)</span>
      <div class="seg-tabs" style="height:30px">
        ${["TXT", "SRT", "VTT", "JSON"].map((f) => `<button class="seg-tab mono ${state.outputFormat === f ? "active" : ""}" style="font-size:10.5px;padding:0 11px" data-fmt="${f}">${f}</button>`).join("")}
      </div>
    </div>
    <div style="display:flex;flex-direction:column;gap:10px">
      ${state.files.map((f, idx) => `
        <div class="panel" style="padding:14px 18px;display:flex;flex-direction:column;gap:9px;${f.status === "decoding" ? "border-color:rgba(59,130,246,0.55)" : ""}">
          <div class="head-row">
            <div>
              <div style="font-size:13.5px;font-weight:600">${esc(f.name)}</div>
              <div style="font-size:11.5px;color:var(--text-sec)">${esc(f.meta)}</div>
            </div>
            <button class="btn ${f.status === "done" ? "btn-emerald" : ""}" style="height:30px;font-size:12px" data-fidx="${idx}">
              ${f.status === "done" ? `Export ${state.outputFormat}` : f.status === "decoding" ? "Pause" : "Remove"}
            </button>
          </div>
          ${f.status === "decoding" ? `<div class="progress-track"><div class="progress-fill" style="width:${f.progress}%;background:linear-gradient(90deg,#3B82F6,#8B5CF6)"></div></div>` : ""}
        </div>
      `).join("")}
    </div>
  `;
  const dz = document.getElementById("dropZone");
  dz.ondragover = (e) => { e.preventDefault(); dz.classList.add("dragover"); };
  dz.ondragleave = () => dz.classList.remove("dragover");
  dz.ondrop = (e) => {
    e.preventDefault();
    dz.classList.remove("dragover");
    for (const file of e.dataTransfer.files) {
      state.files.push({ name: file.name, meta: "Queued · Ready to decode", progress: 0, status: "queued" });
    }
    showToast("Added file(s) to queue");
    render();
  };
  document.getElementById("addFilesBtn").onclick = () => {
    state.files.push({ name: "recording_sample.wav", meta: "00:48 · Queued", progress: 0, status: "queued" });
    showToast("Added recording_sample.wav to queue");
    render();
  };
  el.querySelectorAll("[data-fmt]").forEach((b) => b.onclick = () => { state.outputFormat = b.dataset.fmt; render(); });
  el.querySelectorAll("[data-fidx]").forEach((b) => {
    b.onclick = () => {
      const idx = Number(b.dataset.fidx);
      const item = state.files[idx];
      if (item.status === "done") showToast(`Exported ${item.name}.${state.outputFormat.toLowerCase()}`);
      else { state.files.splice(idx, 1); render(); }
    };
  });
}

function renderAudio(el) {
  const segCount = 40;
  const activeSegs = Math.round(state.audioLevel.level_01 * segCount);
  const segsHtml = Array.from({ length: segCount }, (_, i) => {
    let bg = "rgba(255,255,255,0.14)";
    if (i < activeSegs) bg = i < 16 ? "#10B981" : i < 25 ? "#C6F432" : i < 31 ? "#F5A623" : "#FF5722";
    return `<span class="db-seg" style="background:${bg}"></span>`;
  }).join("");

  el.innerHTML = `
    <div class="page-title">Audio &amp; microphone</div>
    <div class="panel" style="display:flex;flex-direction:column;gap:14px">
      <div class="head-row">
        <div style="display:flex;align-items:center;gap:12px">
          <div class="icon-tile" style="width:40px;height:40px;border-radius:20px;background:rgba(255,87,34,0.22);border-color:rgba(255,112,67,0.65)">${jellyIcon("mic", 21)}</div>
          <div>
            <div style="font-size:14.5px;font-weight:600">${esc(state.audioLevel.device_name)}</div>
            <div style="font-size:12px;color:var(--text-mut)">Default Windows device · 16 kHz mono PCM f32</div>
          </div>
        </div>
        <select id="micSelect" class="btn" style="background:rgba(12,14,19,0.85);padding-right:10px">
          ${state.devices.map((d) => `<option value="${esc(d)}" ${d === state.config.selected_mic ? "selected" : ""}>${esc(d)}</option>`).join("")}
        </select>
      </div>
      <div class="db-meter" id="dbMeter">${segsHtml}</div>
      <div class="head-row">
        <span style="font-size:11.5px;color:var(--text-sec)" id="dbReadout">${state.audioLevel.stream_active ? `Live input level · ${state.audioLevel.rms_db.toFixed(0)} dB` : "Microphone idle — released when you leave Audio"}</span>
        <span class="mono" style="font-size:10.5px;color:${state.audioLevel.stream_active ? "#6EE7B7" : "var(--text-mut)"}" id="peakReadout">${state.audioLevel.stream_active ? `Peak ${state.audioLevel.peak_db.toFixed(0)} dB` : "OFF"}</span>
      </div>
    </div>

    <div class="split">
      <div class="panel" style="flex:1;display:flex;flex-direction:column;gap:20px">
        <strong style="font-size:15px">Silero VAD sensitivity</strong>
        <div class="slider-row">
          <div class="head-row"><span>Speech threshold</span><span class="mono" id="vadVal">${state.config.vad_threshold.toFixed(2)}</span></div>
          <input type="range" min="0.1" max="0.95" step="0.05" value="${state.config.vad_threshold}" id="vadSlider" />
        </div>
        <div class="slider-row amber">
          <div class="head-row"><span>Silence stop delay</span><span class="mono" id="silVal">${state.config.silence_delay_ms} ms</span></div>
          <input type="range" min="250" max="1500" step="50" value="${state.config.silence_delay_ms}" id="silSlider" />
        </div>
        <div class="slider-row emerald">
          <div class="head-row"><span>Software input gain</span><span class="mono" id="gainVal">+${state.config.input_gain_db.toFixed(1)} dB</span></div>
          <input type="range" min="0" max="12" step="0.5" value="${state.config.input_gain_db}" id="gainSlider" />
        </div>
      </div>

      <div class="panel" style="flex:1;display:flex;flex-direction:column;gap:12px">
        <strong style="font-size:15px">Recording mode</strong>
        ${[["hold", "Hold to talk (default)", "Hold Ctrl+Space while speaking; release to paste"],
           ["toggle", "Toggle lock", "Double-tap Ctrl to keep recording hands-free"],
           ["continuous", "Continuous notes", "Stream live chunks into a doc"]]
          .map(([k, t, d]) => `
            <div class="mode-row ${state.config.recording_mode === k ? "active" : ""}" data-mode="${k}">
              <div>
                <div style="font-size:13.5px;font-weight:${state.config.recording_mode === k ? "600" : "400"}">${t}</div>
                <div style="font-size:11.5px;color:var(--text-mut)">${d}</div>
              </div>
              <span>${state.config.recording_mode === k ? jellyIcon("check", 16) : ""}</span>
            </div>`).join("")}
        <div class="toggle-row" style="margin-top:4px">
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
  document.getElementById("chimeSwitch").onclick = () => { state.config.sound_cue = !state.config.sound_cue; persistConfig(); render(); };
}

function renderSettings(el) {
  const toggles = [
    ["auto_paste_on_release", "Auto-paste on release", "Preview first, paste at cursor when released"],
    ["auto_punctuation", "Auto-punctuation (tinypar)", "Restore commas, periods & casing"],
    ["auto_detect_language", "Auto-detect language (tinylid)", "Switch EN / HI packs automatically"],
    ["reduce_transparency", "Reduce transparency", "Use solid dark surfaces for max legibility"],
    ["strict_offline_mode", "Strict offline mode", "Block model downloads unless toggled off"],
    ["show_trace_in_sidebar", "Show Trace in sidebar (Advanced)", "Expose latency & memory inspector"],
    ["launch_at_login", "Launch at login", "Start quietly in Windows system tray"]
  ];

  el.innerHTML = `
    <div class="page-title">Settings</div>
    <div class="split">
      <div style="flex:1;display:flex;flex-direction:column;gap:16px">
        <div class="panel" style="display:flex;flex-direction:column;gap:12px">
          <strong style="font-size:14.5px;color:var(--amber)">Global hotkeys</strong>
          <div class="head-row"><span>Hold to dictate</span><div style="display:flex;gap:5px"><span class="keycap amber">Ctrl</span><span class="keycap amber">Space</span></div></div>
          <div class="head-row"><span>Toggle lock (hands-free)</span><div style="display:flex;gap:5px"><span class="keycap">Ctrl</span><span class="keycap">×2</span></div></div>
          <div class="head-row"><span>Paste last transcript</span><div style="display:flex;gap:5px"><span class="keycap">Ctrl</span><span class="keycap">Shift</span><span class="keycap">V</span></div></div>
          <div class="head-row"><span>Cancel recording</span><span class="keycap">Esc</span></div>
        </div>
        <div class="panel" style="flex:1;display:flex;flex-direction:column;gap:12px">
          <strong style="font-size:14.5px;color:var(--lime)">Rust engine</strong>
          <div class="head-row"><span style="color:var(--text-sec)">Worker threads</span><span class="mono" style="color:var(--sky);font-size:11.5px">${state.config.worker_threads} SIMD threads</span></div>
          <div class="head-row"><span style="color:var(--text-sec)">Soft memory limit</span><span class="mono" style="color:var(--sky);font-size:11.5px">${state.config.soft_ram_limit_mb} MB</span></div>
          <div class="head-row"><span style="color:var(--text-sec)">Instruction set</span><span class="mono" style="color:var(--sky);font-size:11.5px">${esc(state.stats.instruction_set)}</span></div>
          <div class="head-row"><span style="color:var(--text-sec)">Idle unload</span><span class="mono" style="color:var(--sky);font-size:11.5px">Stay warm</span></div>
        </div>
      </div>

      <div class="panel" style="flex:1;display:flex;flex-direction:column;justify-content:space-between">
        <div style="display:flex;flex-direction:column;gap:13px">
          <strong style="font-size:14.5px">Behavior, accessibility &amp; privacy</strong>
          ${toggles.map(([key, label, sub]) => `
            <div class="toggle-row">
              <div>
                <div style="font-size:13px">${label}</div>
                <div style="font-size:11.5px;color:var(--text-mut)">${sub}</div>
              </div>
              <div class="switch ${state.config[key] ? "on" : ""}" data-tkey="${key}"><span class="switch-knob"></span></div>
            </div>`).join("")}
        </div>
        <div class="head-row" style="border-top:1px solid var(--border-soft);padding-top:10px;margin-top:12px">
          <span style="font-size:11.5px;color:var(--text-mut)">TinyASR Desktop v0.1.0 · Apache 2.0</span>
          <span class="mono" style="font-size:10px;color:var(--lime)">Zero telemetry</span>
        </div>
      </div>
    </div>
  `;
  el.querySelectorAll("[data-tkey]").forEach((sw) => {
    sw.onclick = () => {
      const k = sw.dataset.tkey;
      state.config[k] = !state.config[k];
      persistConfig();
      render();
    };
  });
}

function render() {
  renderTopbar();
  const el = document.getElementById("viewContainer");
  if (state.view === "home") renderHome(el);
  else if (state.view === "history") renderHistory(el);
  else if (state.view === "trace") renderTrace(el);
  else if (state.view === "models") renderModels(el);
  else if (state.view === "files") renderFiles(el);
  else if (state.view === "audio") renderAudio(el);
  else if (state.view === "settings") renderSettings(el);
}

function startRecording() {
  if (state.recording) return;
  state.recording = true;
  state.recStartMs = Date.now();
  document.getElementById("liveOverlay").classList.remove("hidden");
  document.getElementById("loText").textContent = "Listening… speak naturally and release Ctrl+Space to paste.";
  const wave = document.getElementById("loWave");
  const updateWave = () => {
    const secs = Math.floor((Date.now() - state.recStartMs) / 1000);
    document.getElementById("loTime").textContent = `0:${String(secs).padStart(2, "0")} · ${state.config.active_pack.startsWith("hi-") ? "HI" : "EN"}`;
    const lvl = state.audioLevel.level_01 || 0.4;
    wave.innerHTML = Array.from({ length: 16 }, (_, i) => {
      const h = Math.max(4, Math.min(20, Math.round((Math.sin(Date.now() / 120 + i) * 0.5 + 0.5) * 18 * (0.4 + lvl))));
      const bg = i % 2 === 0 ? "#FF5722" : "#F5A623";
      return `<span class="bar" style="height:${h}px;background:${bg}"></span>`;
    }).join("");
  };
  updateWave();
  clearInterval(state.recTimer);
  state.recTimer = setInterval(updateWave, 100);
  send("start_recording");
}

function stopRecording() {
  if (!state.recording) return;
  state.recording = false;
  clearInterval(state.recTimer);
  if (hasIpc()) {
    document.getElementById("loText").textContent = "Decoding locally with Zipformer INT4…";
    send("stop_recording");
  } else {
    document.getElementById("liveOverlay").classList.add("hidden");
    showToast("Dictation saved & copied to clipboard");
  }
}

function cancelRecording() {
  if (!state.recording) return;
  state.recording = false;
  clearInterval(state.recTimer);
  document.getElementById("liveOverlay").classList.add("hidden");
  send("cancel_recording");
  showToast("Recording cancelled");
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
      const active = Math.round(data.level_01 * segs.length);
      segs.forEach((s, i) => {
        s.style.background = i < active ? (i < 16 ? "#10B981" : i < 25 ? "#C6F432" : i < 31 ? "#F5A623" : "#FF5722") : "rgba(255,255,255,0.14)";
      });
      const dr = document.getElementById("dbReadout");
      const pr = document.getElementById("peakReadout");
      if (dr) dr.textContent = data.stream_active ? `Live input level · ${data.rms_db.toFixed(0)} dB` : "Microphone idle — released when you leave Audio";
      if (pr) {
        pr.textContent = data.stream_active ? `Peak ${data.peak_db.toFixed(0)} dB` : "OFF";
        pr.style.color = data.stream_active ? "#6EE7B7" : "var(--text-mut)";
      }
    }
  } else if (name === "stats") {
    state.stats = data;
    render();
  } else if (name === "decoding") {
    if (data.active) {
      document.getElementById("liveOverlay").classList.remove("hidden");
      document.getElementById("loText").textContent = "Decoding locally with Zipformer INT4…";
    } else if (!state.recording) {
      document.getElementById("liveOverlay").classList.add("hidden");
    }
  } else if (name === "recording") {
    if (data.active) {
      if (!state.recording) startRecording();
    } else {
      state.recording = false;
      clearInterval(state.recTimer);
      document.getElementById("liveOverlay").classList.add("hidden");
      if (data.item) {
        state.selectedId = data.item.id;
        showToast(`Saved #${data.item.id} (${data.item.words} words · ${data.item.cpu_ms} ms · ${data.item.speed_x}× RT)`);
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
    showToast(`Verified ${data.file} (SHA ${data.sha256})`);
    if (state.view === "models") render();
  } else if (name === "recovery") {
    if (data.kind === "admin_paste") {
      showModal(`
        <strong style="font-size:18px;color:var(--amber)">Paste failed (Admin app)</strong>
        <p style="font-size:13px;color:var(--text-sec);line-height:1.5">Target window is running as Administrator. Transcript copied to clipboard — press Ctrl+V manually.</p>
        <div style="display:flex;gap:10px">
          <button class="btn btn-amber" style="flex:1" id="mCopy">Copy again</button>
          <button class="btn" style="flex:1" id="mClose">Done</button>
        </div>
      `);
      document.getElementById("mCopy").onclick = () => { send("copy_text", { text: data.text }); closeModal(); };
      document.getElementById("mClose").onclick = closeModal;
    } else if (data.kind === "download_failed") {
      delete state.downloads[data.file];
      showModal(`
        <strong style="font-size:18px;color:var(--coral)">Download failed / corrupt</strong>
        <p style="font-size:13px;color:var(--text-sec);line-height:1.5">${esc(data.error)}. Partial file removed so your cache stays clean.</p>
        <div style="display:flex;gap:10px">
          <button class="btn btn-danger" style="flex:1" id="mRetry">Retry download</button>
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
document.getElementById("loStopBtn").onclick = stopRecording;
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
  if (e.key === "Escape" && state.recording) cancelRecording();
  if (e.key === "Escape" && !document.getElementById("modalBackdrop").classList.contains("hidden")) closeModal();
});

hydrateJelly(document);
render();
send("init");
