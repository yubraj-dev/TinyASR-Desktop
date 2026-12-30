#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod clipboard;
mod config;
mod engine;
mod models;

use audio::AudioMonitor;
use config::{count_words, load_config, load_history, save_config, save_history, AppConfig, TranscriptItem};
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tao::{
    event::{Event, StartCause, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Window, WindowBuilder},
};
use tray_icon::{
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
    Icon as TrayIconImage, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent,
};
use wry::WebViewBuilder;

#[derive(Debug, Clone)]
enum UserEvent {
    EvalJs(String),
    WinAction(String),
    SetTransparency(bool),
    HotkeyToggleRecord,
    HotkeyPasteLast,
    ShowWindow,
    QuitApp,
    TrayTooltip(String),
}

fn build_tray_icon() -> Option<TrayIconImage> {
    let size: u32 = 32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let bars: &[(i32, i32, i32)] = &[
        (6, 12, 20),
        (10, 8, 24),
        (14, 5, 27),
        (18, 9, 23),
        (22, 12, 20),
    ];

    for y in 0..size {
        for x in 0..size {
            let ix = x as i32;
            let iy = y as i32;
            let rx = (ix - 16).abs().max(8) - 8;
            let ry = (iy - 16).abs().max(8) - 8;
            let in_round = (rx * rx + ry * ry) <= 64 && ix >= 1 && ix <= 30 && iy >= 1 && iy <= 30;
            if !in_round {
                continue;
            }
            let in_bar = bars
                .iter()
                .any(|&(bx, y0, y1)| ix >= bx && ix <= bx + 2 && iy >= y0 && iy <= y1);
            let idx = ((y * size + x) * 4) as usize;
            if in_bar {
                rgba[idx] = 255;
                rgba[idx + 1] = 255;
                rgba[idx + 2] = 255;
                rgba[idx + 3] = 255;
            } else {
                rgba[idx] = 24;
                rgba[idx + 1] = 24;
                rgba[idx + 2] = 27;
                rgba[idx + 3] = 255;
            }
        }
    }
    TrayIconImage::from_rgba(rgba, size, size).ok()
}

#[derive(Debug, Deserialize)]
struct IpcMessage {
    cmd: String,
    #[serde(default)]
    payload: serde_json::Value,
}

#[derive(Debug, Serialize)]
struct InitPayload {
    config: AppConfig,
    history: Vec<TranscriptItem>,
    devices: Vec<String>,
    models: Vec<models::ModelPackInfo>,
    stats: engine::EngineStats,
}

struct SharedState {
    config: Mutex<AppConfig>,
    history: Mutex<Vec<TranscriptItem>>,
    audio: AudioMonitor,
    engine: engine::EngineState,
    is_recording: Mutex<bool>,
}

fn push_js_event(proxy: &EventLoopProxy<UserEvent>, event_name: &str, data: &serde_json::Value) {
    if let Ok(json) = serde_json::to_string(data) {
        let script = format!("window.__tinyasrEvent && window.__tinyasrEvent({:?}, {});", event_name, json);
        let _ = proxy.send_event(UserEvent::EvalJs(script));
    }
}

fn apply_vibrancy(window: &Window, reduce_transparency: bool) {
    #[cfg(target_os = "windows")]
    {
        if reduce_transparency {
            let _ = window_vibrancy::clear_acrylic(window);
            let _ = window_vibrancy::clear_blur(window);
        } else if window_vibrancy::apply_acrylic(window, Some((246, 247, 249, 225))).is_err() {
            let _ = window_vibrancy::apply_blur(window, Some((246, 247, 249, 235)));
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (window, reduce_transparency);
    }
}

fn current_hhmm() -> String {
    #[cfg(target_os = "windows")]
    {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mins = (secs / 60) % 60;
        let hrs = (secs / 3600) % 24;
        format!("{:02}:{:02}", hrs, mins)
    }
    #[cfg(not(target_os = "windows"))]
    {
        "17:30".to_string()
    }
}

fn handle_ipc(raw: &str, state: Arc<SharedState>, proxy: EventLoopProxy<UserEvent>) {
    let Ok(msg) = serde_json::from_str::<IpcMessage>(raw) else {
        return;
    };

    match msg.cmd.as_str() {
        "init" => {
            let cfg = state.config.lock().map(|c| c.clone()).unwrap_or_default();
            let hist = state.history.lock().map(|h| h.clone()).unwrap_or_default();
            let payload = InitPayload {
                config: cfg,
                history: hist,
                devices: AudioMonitor::list_devices(),
                models: models::catalog(),
                stats: state.engine.stats(),
            };
            if let Ok(val) = serde_json::to_value(payload) {
                push_js_event(&proxy, "init", &val);
            }
        }
        "win_minimize" => {
            let _ = proxy.send_event(UserEvent::WinAction("minimize".to_string()));
        }
        "win_maximize" => {
            let _ = proxy.send_event(UserEvent::WinAction("maximize".to_string()));
        }
        "win_close" => {
            let _ = proxy.send_event(UserEvent::WinAction("close".to_string()));
        }
        "win_drag" => {
            let _ = proxy.send_event(UserEvent::WinAction("drag".to_string()));
        }
        "save_config" => {
            if let Ok(new_cfg) = serde_json::from_value::<AppConfig>(msg.payload) {
                let reduce = new_cfg.reduce_transparency;
                save_config(&new_cfg);
                if let Ok(mut c) = state.config.lock() {
                    *c = new_cfg;
                }
                let _ = proxy.send_event(UserEvent::SetTransparency(reduce));
            }
        }
        "toggle_pin" => {
            if let Some(id) = msg.payload.get("id").and_then(|v| v.as_u64()) {
                if let Ok(mut hist) = state.history.lock() {
                    if let Some(item) = hist.iter_mut().find(|i| i.id as u64 == id) {
                        item.pinned = !item.pinned;
                    }
                    save_history(&hist);
                    if let Ok(val) = serde_json::to_value(&*hist) {
                        push_js_event(&proxy, "history", &val);
                    }
                }
            }
        }
        "delete_item" => {
            if let Some(id) = msg.payload.get("id").and_then(|v| v.as_u64()) {
                if let Ok(mut hist) = state.history.lock() {
                    hist.retain(|i| i.id as u64 != id);
                    save_history(&hist);
                    if let Ok(val) = serde_json::to_value(&*hist) {
                        push_js_event(&proxy, "history", &val);
                    }
                }
            }
        }
        "restore_item" => {
            if let Ok(item) = serde_json::from_value::<TranscriptItem>(msg.payload) {
                if let Ok(mut hist) = state.history.lock() {
                    if !hist.iter().any(|i| i.id == item.id) {
                        hist.insert(0, item);
                        hist.sort_by(|a, b| b.id.cmp(&a.id));
                        save_history(&hist);
                    }
                    if let Ok(val) = serde_json::to_value(&*hist) {
                        push_js_event(&proxy, "history", &val);
                    }
                }
            }
        }
        "copy_text" => {
            if let Some(text) = msg.payload.get("text").and_then(|v| v.as_str()) {
                let res = clipboard::copy_text(text);
                let ok = res.is_ok();
                push_js_event(
                    &proxy,
                    "toast",
                    &serde_json::json!({
                        "kind": if ok { "success" } else { "error" },
                        "message": if ok { "Copied to clipboard" } else { "Clipboard write failed" }
                    }),
                );
            }
        }
        "paste_text" => {
            if let Some(text) = msg.payload.get("text").and_then(|v| v.as_str()) {
                let text = text.to_string();
                let p = proxy.clone();
                std::thread::spawn(move || match clipboard::paste_at_cursor(&text) {
                    Ok(_) => push_js_event(
                        &p,
                        "toast",
                        &serde_json::json!({ "kind": "success", "message": "Pasted at cursor" }),
                    ),
                    Err(e) if e == "ADMIN_UIPI_BLOCKED" => push_js_event(
                        &p,
                        "recovery",
                        &serde_json::json!({ "kind": "admin_paste", "text": text }),
                    ),
                    Err(e) => push_js_event(
                        &p,
                        "toast",
                        &serde_json::json!({ "kind": "error", "message": e }),
                    ),
                });
            }
        }
        "start_recording" => {
            if let Ok(mut rec) = state.is_recording.lock() {
                *rec = true;
            }
            state.audio.begin_capture();
            let _ = proxy.send_event(UserEvent::TrayTooltip("TinyASR — Recording…".to_string()));
            push_js_event(&proxy, "recording", &serde_json::json!({ "active": true }));
        }
        "cancel_recording" => {
            if let Ok(mut rec) = state.is_recording.lock() {
                *rec = false;
            }
            let _ = state.audio.end_capture_16k();
            let _ = proxy.send_event(UserEvent::TrayTooltip("TinyASR — Ready".to_string()));
            push_js_event(&proxy, "recording", &serde_json::json!({ "active": false, "cancelled": true }));
        }
        "stop_recording" => {
            if let Ok(mut rec) = state.is_recording.lock() {
                *rec = false;
            }
            let pcm_16k = state.audio.end_capture_16k();
            let cfg = state.config.lock().map(|c| c.clone()).unwrap_or_default();
            let st_bg = state.clone();
            let px_bg = proxy.clone();

            let _ = proxy.send_event(UserEvent::TrayTooltip("TinyASR — Decoding…".to_string()));
            push_js_event(&proxy, "decoding", &serde_json::json!({ "active": true }));

            std::thread::spawn(move || {
                let res = st_bg
                    .engine
                    .transcribe_16k(&pcm_16k, &cfg.active_pack, cfg.worker_threads, cfg.strict_offline_mode);
                let _ = px_bg.send_event(UserEvent::TrayTooltip("TinyASR — Ready".to_string()));
                push_js_event(&px_bg, "decoding", &serde_json::json!({ "active": false }));

                if !res.ok {
                    push_js_event(
                        &px_bg,
                        "recording",
                        &serde_json::json!({ "active": false, "error": res.text }),
                    );
                    push_js_event(
                        &px_bg,
                        "toast",
                        &serde_json::json!({ "kind": "error", "message": res.text }),
                    );
                    return;
                }

                let text = res.text;
                let words = count_words(&text);
                let preview = if text.chars().count() > 74 {
                    let s: String = text.chars().take(74).collect();
                    format!("{}...", s)
                } else {
                    text.clone()
                };

                let new_item = if let Ok(mut hist) = st_bg.history.lock() {
                    let next_id = hist.iter().map(|i| i.id).max().unwrap_or(256) + 1;
                    let item = TranscriptItem {
                        id: next_id,
                        title: format!("Dictation #{}", next_id),
                        text: text.clone(),
                        preview,
                        lang: res.lang,
                        pack: cfg.active_pack.clone(),
                        duration_s: res.duration_s,
                        words,
                        speed_x: res.speed_x,
                        cpu_ms: res.cpu_ms,
                        time_label: current_hhmm(),
                        date_group: "Today".to_string(),
                        pinned: false,
                    };
                    hist.insert(0, item.clone());
                    save_history(&hist);
                    if let Ok(val) = serde_json::to_value(&*hist) {
                        push_js_event(&px_bg, "history", &val);
                    }
                    Some(item)
                } else {
                    None
                };

                if let Ok(st_val) = serde_json::to_value(st_bg.engine.stats()) {
                    push_js_event(&px_bg, "stats", &st_val);
                }

                push_js_event(
                    &px_bg,
                    "recording",
                    &serde_json::json!({ "active": false, "item": new_item }),
                );
                if cfg.auto_paste_on_release {
                    let _ = clipboard::paste_at_cursor(&text);
                } else {
                    let _ = clipboard::copy_text(&text);
                }
            });
        }
        "download_pack" => {
            let Some(file) = msg.payload.get("file").and_then(|v| v.as_str()).map(|s| s.to_string()) else {
                return;
            };
            let allow_once = msg
                .payload
                .get("allow_once")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let strict_offline = state
                .config
                .lock()
                .map(|c| c.strict_offline_mode)
                .unwrap_or(false);
            let p = proxy.clone();
            std::thread::spawn(move || {
                let f_prog = file.clone();
                let p_prog = p.clone();
                let res = models::download_pack(&file, strict_offline, allow_once, move |pct, got, total| {
                    push_js_event(
                        &p_prog,
                        "download_progress",
                        &serde_json::json!({
                            "file": f_prog,
                            "pct": (pct * 100.0).round() as u32,
                            "got_mb": (got as f32 / (1024.0 * 1024.0) * 10.0).round() / 10.0,
                            "total_mb": (total as f32 / (1024.0 * 1024.0) * 10.0).round() / 10.0
                        }),
                    );
                });
                match res {
                    Ok(sha) => {
                        if file.ends_with(".tzf.gz") && !config::models_dir().join("silero_vad.onnx.gz").exists() {
                            let _ = models::download_pack("silero_vad.onnx.gz", false, true, |_, _, _| {});
                        }
                        let cat = models::catalog();
                        push_js_event(
                            &p,
                            "download_done",
                            &serde_json::json!({ "file": file, "sha256": &sha[..12], "models": cat }),
                        );
                    }
                    Err(e) if e == "OFFLINE_MODE" => {
                        push_js_event(
                            &p,
                            "recovery",
                            &serde_json::json!({ "kind": "offline_conflict", "file": file }),
                        );
                    }
                    Err(e) => {
                        push_js_event(
                            &p,
                            "recovery",
                            &serde_json::json!({ "kind": "download_failed", "file": file, "error": e }),
                        );
                    }
                }
            });
        }
        "remove_pack" => {
            if let Some(file) = msg.payload.get("file").and_then(|v| v.as_str()) {
                state.engine.unload();
                let _ = models::remove_pack(file);
                if let Ok(val) = serde_json::to_value(models::catalog()) {
                    push_js_event(&proxy, "models", &val);
                }
            }
        }
        "set_mic_monitor" => {
            let active = msg
                .payload
                .get("active")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            state.audio.set_monitoring(active);
        }
        "open_privacy_settings" => {
            #[cfg(target_os = "windows")]
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "ms-settings:privacy-microphone"])
                .spawn();
        }
        _ => {}
    }
}

fn build_webview(
    win: &Window,
    html_ref: &Arc<String>,
    st_ref: &Arc<SharedState>,
    px_ref: &EventLoopProxy<UserEvent>,
) -> wry::WebView {
    let st_ipc = st_ref.clone();
    let px_ipc = px_ref.clone();
    let html_str = html_ref.as_str().to_string();
    WebViewBuilder::new()
        .with_transparent(true)
        .with_html(html_str)
        .with_ipc_handler(move |req| {
            handle_ipc(req.body(), st_ipc.clone(), px_ipc.clone());
        })
        .build(win)
        .expect("Failed to initialize WebView2")
}

fn main() {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let cfg = load_config();
    let hist = load_history();
    let audio = AudioMonitor::new();
    let state = Arc::new(SharedState {
        config: Mutex::new(cfg.clone()),
        history: Mutex::new(hist),
        audio: audio.clone(),
        engine: engine::EngineState::new(),
        is_recording: Mutex::new(false),
    });

    let window = WindowBuilder::new()
        .with_title("TinyASR")
        .with_decorations(false)
        .with_transparent(true)
        .with_inner_size(tao::dpi::LogicalSize::new(1220.0, 768.0))
        .with_min_inner_size(tao::dpi::LogicalSize::new(980.0, 640.0))
        .build(&event_loop)
        .expect("Failed to create TinyASR window");

    apply_vibrancy(&window, cfg.reduce_transparency);

    let html = Arc::new(
        include_str!("../ui/index.html")
            .replace("/*__STYLES__*/", include_str!("../ui/styles.css"))
            .replace("/*__JELLY__*/", include_str!("../ui/jelly-icons.js"))
            .replace("/*__SCRIPT__*/", include_str!("../ui/app.js")),
    );

    let mut webview_opt: Option<wry::WebView> = Some(build_webview(&window, &html, &state, &proxy));

    let tray_menu = Menu::new();
    let item_open = MenuItem::new("Open TinyASR", true, None);
    let item_dictate = MenuItem::new("Dictate (Ctrl+Space)", true, None);
    let item_paste = MenuItem::new("Paste last transcript", true, None);
    let item_sep = PredefinedMenuItem::separator();
    let item_quit = MenuItem::new("Quit TinyASR", true, None);
    let _ = tray_menu.append_items(&[&item_open, &item_dictate, &item_paste, &item_sep, &item_quit]);

    let id_open = item_open.id().clone();
    let id_dictate = item_dictate.id().clone();
    let id_paste = item_paste.id().clone();
    let id_quit = item_quit.id().clone();

    let tray_icon = build_tray_icon().and_then(|icon| {
        TrayIconBuilder::new()
            .with_menu(Box::new(tray_menu))
            .with_tooltip("TinyASR — Ready")
            .with_icon(icon)
            .build()
            .ok()
    });

    let px_tray = proxy.clone();
    std::thread::spawn(move || {
        let rx = TrayIconEvent::receiver();
        loop {
            if let Ok(TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            }) = rx.recv()
            {
                let _ = px_tray.send_event(UserEvent::ShowWindow);
            }
        }
    });

    let px_menu = proxy.clone();
    std::thread::spawn(move || {
        let rx = MenuEvent::receiver();
        loop {
            if let Ok(ev) = rx.recv() {
                if ev.id == id_open {
                    let _ = px_menu.send_event(UserEvent::ShowWindow);
                } else if ev.id == id_dictate {
                    let _ = px_menu.send_event(UserEvent::HotkeyToggleRecord);
                } else if ev.id == id_paste {
                    let _ = px_menu.send_event(UserEvent::HotkeyPasteLast);
                } else if ev.id == id_quit {
                    let _ = px_menu.send_event(UserEvent::QuitApp);
                }
            }
        }
    });

    let hk_manager = GlobalHotKeyManager::new().ok();
    let hk_dictate = HotKey::new(Some(Modifiers::CONTROL), Code::Space);
    let hk_paste = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::KeyV);
    let hk_dictate_id = hk_dictate.id();
    let hk_paste_id = hk_paste.id();
    if let Some(ref mgr) = hk_manager {
        let _ = mgr.register(hk_dictate);
        let _ = mgr.register(hk_paste);
    }

    let px_hk = proxy.clone();
    std::thread::spawn(move || {
        let rx = GlobalHotKeyEvent::receiver();
        loop {
            if let Ok(ev) = rx.recv() {
                if ev.state == HotKeyState::Pressed {
                    if ev.id == hk_dictate_id {
                        let _ = px_hk.send_event(UserEvent::HotkeyToggleRecord);
                    } else if ev.id == hk_paste_id {
                        let _ = px_hk.send_event(UserEvent::HotkeyPasteLast);
                    }
                }
            }
        }
    });

    let px_aud = proxy.clone();
    let aud_bg = audio.clone();
    let st_idle = state.clone();
    std::thread::spawn(move || {
        let mut was_active = false;
        let mut ticks: u32 = 0;
        loop {
            std::thread::sleep(Duration::from_millis(90));
            ticks = ticks.wrapping_add(1);
            let snap = aud_bg.snapshot();
            if snap.stream_active || was_active {
                was_active = snap.stream_active;
                if let Ok(val) = serde_json::to_value(snap) {
                    push_js_event(&px_aud, "audio_level", &val);
                }
            }
            if ticks % 110 == 0 {
                let is_rec = st_idle.is_recording.lock().map(|r| *r).unwrap_or(false);
                if !is_rec && st_idle.engine.unload_if_idle(Duration::from_secs(120)) {
                    if let Ok(val) = serde_json::to_value(st_idle.engine.stats()) {
                        push_js_event(&px_aud, "stats", &val);
                    }
                }
            }
        }
    });

    event_loop.run(move |event, _, control_flow| {
        let _keep_hk = &hk_manager;
        let _keep_tray = &tray_icon;
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {}
            Event::UserEvent(UserEvent::EvalJs(script)) => {
                if let Some(ref webview) = webview_opt {
                    let _ = webview.evaluate_script(&script);
                }
            }
            Event::UserEvent(UserEvent::ShowWindow) => {
                if webview_opt.is_none() {
                    webview_opt = Some(build_webview(&window, &html, &state, &proxy));
                }
                window.set_visible(true);
                window.set_minimized(false);
                window.set_focus();
            }
            Event::UserEvent(UserEvent::QuitApp) => {
                state.audio.set_monitoring(false);
                webview_opt = None;
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::TrayTooltip(tip)) => {
                if let Some(ref tray) = tray_icon {
                    let _ = tray.set_tooltip(Some(&tip));
                }
            }
            Event::UserEvent(UserEvent::WinAction(action)) => match action.as_str() {
                "minimize" => {
                    state.audio.set_monitoring(false);
                    window.set_minimized(true);
                }
                "maximize" => window.set_maximized(!window.is_maximized()),
                "drag" => {
                    let _ = window.drag_window();
                }
                "close" => {
                    state.audio.set_monitoring(false);
                    webview_opt = None;
                    window.set_visible(false);
                    if let Some(ref tray) = tray_icon {
                        let _ = tray.set_tooltip(Some("TinyASR — Ready (Ctrl+Space)"));
                    }
                }
                _ => {}
            },
            Event::UserEvent(UserEvent::SetTransparency(reduce)) => {
                apply_vibrancy(&window, reduce);
            }
            Event::UserEvent(UserEvent::HotkeyToggleRecord) => {
                let now_rec = if let Ok(mut r) = state.is_recording.lock() {
                    *r = !*r;
                    *r
                } else {
                    false
                };
                if now_rec {
                    state.audio.begin_capture();
                    if let Some(ref tray) = tray_icon {
                        let _ = tray.set_tooltip(Some("TinyASR — Recording…"));
                    }
                    push_js_event(&proxy, "recording", &serde_json::json!({ "active": true }));
                } else {
                    let raw = serde_json::json!({ "cmd": "stop_recording", "payload": {} }).to_string();
                    handle_ipc(&raw, state.clone(), proxy.clone());
                }
            }
            Event::UserEvent(UserEvent::HotkeyPasteLast) => {
                if let Ok(hist) = state.history.lock() {
                    if let Some(last) = hist.first() {
                        let _ = clipboard::paste_at_cursor(&last.text);
                    }
                }
            }
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                state.audio.set_monitoring(false);
                webview_opt = None;
                window.set_visible(false);
            }
            _ => {}
        }
    });
}
