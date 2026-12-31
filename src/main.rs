#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod clipboard;
mod config;
mod engine;
mod files;
mod models;

use audio::AudioMonitor;
use config::{count_words, load_config, load_history, save_config, save_history, AppConfig, TranscriptItem};
use global_hotkey::{
    hotkey::{Code, HotKey, Modifiers},
    GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState,
};
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicBool, AtomicU32, Ordering},
    Arc, Mutex,
};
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
    RebindHotkeys,
    ShowWindow,
    ShowPill,
    HidePill,
    PillRegion(Vec<(i32, i32, i32, i32, i32)>),
    QuitApp,
    TrayTooltip(String),
}

fn parse_hotkey(spec: &str) -> Option<HotKey> {
    let mut mods = Modifiers::empty();
    let mut key_code: Option<Code> = None;

    for raw in spec.split('+') {
        let part = raw.trim().to_ascii_lowercase();
        if part.is_empty() {
            continue;
        }
        match part.as_str() {
            "ctrl" | "control" => mods |= Modifiers::CONTROL,
            "alt" => mods |= Modifiers::ALT,
            "shift" => mods |= Modifiers::SHIFT,
            "win" | "super" | "meta" | "cmd" => mods |= Modifiers::SUPER,
            "space" => key_code = Some(Code::Space),
            "enter" | "return" => key_code = Some(Code::Enter),
            "tab" => key_code = Some(Code::Tab),
            "backquote" | "`" | "tilde" => key_code = Some(Code::Backquote),
            "minus" | "-" => key_code = Some(Code::Minus),
            "equal" | "=" => key_code = Some(Code::Equal),
            "semicolon" | ";" => key_code = Some(Code::Semicolon),
            "quote" | "'" => key_code = Some(Code::Quote),
            "comma" | "," => key_code = Some(Code::Comma),
            "period" | "." => key_code = Some(Code::Period),
            "slash" | "/" => key_code = Some(Code::Slash),
            "backslash" | "\\" => key_code = Some(Code::Backslash),
            "bracketleft" | "[" => key_code = Some(Code::BracketLeft),
            "bracketright" | "]" => key_code = Some(Code::BracketRight),
            "insert" | "ins" => key_code = Some(Code::Insert),
            "delete" | "del" => key_code = Some(Code::Delete),
            "home" => key_code = Some(Code::Home),
            "end" => key_code = Some(Code::End),
            "pageup" | "pgup" => key_code = Some(Code::PageUp),
            "pagedown" | "pgdn" => key_code = Some(Code::PageDown),
            "pause" => key_code = Some(Code::Pause),
            "capslock" => key_code = Some(Code::CapsLock),
            "f1" => key_code = Some(Code::F1),
            "f2" => key_code = Some(Code::F2),
            "f3" => key_code = Some(Code::F3),
            "f4" => key_code = Some(Code::F4),
            "f5" => key_code = Some(Code::F5),
            "f6" => key_code = Some(Code::F6),
            "f7" => key_code = Some(Code::F7),
            "f8" => key_code = Some(Code::F8),
            "f9" => key_code = Some(Code::F9),
            "f10" => key_code = Some(Code::F10),
            "f11" => key_code = Some(Code::F11),
            "f12" => key_code = Some(Code::F12),
            "a" => key_code = Some(Code::KeyA),
            "b" => key_code = Some(Code::KeyB),
            "c" => key_code = Some(Code::KeyC),
            "d" => key_code = Some(Code::KeyD),
            "e" => key_code = Some(Code::KeyE),
            "f" => key_code = Some(Code::KeyF),
            "g" => key_code = Some(Code::KeyG),
            "h" => key_code = Some(Code::KeyH),
            "i" => key_code = Some(Code::KeyI),
            "j" => key_code = Some(Code::KeyJ),
            "k" => key_code = Some(Code::KeyK),
            "l" => key_code = Some(Code::KeyL),
            "m" => key_code = Some(Code::KeyM),
            "n" => key_code = Some(Code::KeyN),
            "o" => key_code = Some(Code::KeyO),
            "p" => key_code = Some(Code::KeyP),
            "q" => key_code = Some(Code::KeyQ),
            "r" => key_code = Some(Code::KeyR),
            "s" => key_code = Some(Code::KeyS),
            "t" => key_code = Some(Code::KeyT),
            "u" => key_code = Some(Code::KeyU),
            "v" => key_code = Some(Code::KeyV),
            "w" => key_code = Some(Code::KeyW),
            "x" => key_code = Some(Code::KeyX),
            "y" => key_code = Some(Code::KeyY),
            "z" => key_code = Some(Code::KeyZ),
            "0" => key_code = Some(Code::Digit0),
            "1" => key_code = Some(Code::Digit1),
            "2" => key_code = Some(Code::Digit2),
            "3" => key_code = Some(Code::Digit3),
            "4" => key_code = Some(Code::Digit4),
            "5" => key_code = Some(Code::Digit5),
            "6" => key_code = Some(Code::Digit6),
            "7" => key_code = Some(Code::Digit7),
            "8" => key_code = Some(Code::Digit8),
            "9" => key_code = Some(Code::Digit9),
            _ => return None,
        }
    }

    let code = key_code?;
    let m = if mods.is_empty() { None } else { Some(mods) };
    Some(HotKey::new(m, code))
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
    live_stop: Arc<AtomicBool>,
    live_cancel: Arc<AtomicBool>,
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

fn begin_live_dictation(state: Arc<SharedState>, proxy: EventLoopProxy<UserEvent>) {
    {
        let Ok(mut rec) = state.is_recording.lock() else { return; };
        if *rec {
            return;
        }
        *rec = true;
    }
    state.live_stop.store(false, Ordering::SeqCst);
    state.live_cancel.store(false, Ordering::SeqCst);
    state.audio.begin_capture();
    let _ = proxy.send_event(UserEvent::TrayTooltip("TinyASR — Recording…".to_string()));
    let _ = proxy.send_event(UserEvent::ShowPill);
    push_js_event(&proxy, "recording", &serde_json::json!({ "active": true }));

    let cfg = state.config.lock().map(|c| c.clone()).unwrap_or_default();
    let st_bg = state.clone();
    let px_bg = proxy.clone();
    let stop_flag = state.live_stop.clone();
    let cancel_flag = state.live_cancel.clone();

    std::thread::spawn(move || {
        let res = st_bg.engine.stream_live(
            &cfg.active_pack,
            cfg.worker_threads,
            cfg.strict_offline_mode,
            || st_bg.audio.drain_capture_16k(),
            || stop_flag.load(Ordering::SeqCst) || cancel_flag.load(Ordering::SeqCst),
            |solid, draft| {
                if !cancel_flag.load(Ordering::SeqCst) {
                    push_js_event(
                        &px_bg,
                        "partial_text",
                        &serde_json::json!({ "solid": solid, "draft": draft }),
                    );
                }
            },
        );

        let _ = st_bg.audio.end_capture_16k();
        if let Ok(mut rec) = st_bg.is_recording.lock() {
            *rec = false;
        }

        if cancel_flag.load(Ordering::SeqCst) {
            let _ = px_bg.send_event(UserEvent::TrayTooltip(format!("TinyASR — Ready ({})", cfg.hotkey_dictate)));
            let _ = px_bg.send_event(UserEvent::HidePill);
            push_js_event(&px_bg, "decoding", &serde_json::json!({ "active": false }));
            push_js_event(&px_bg, "recording", &serde_json::json!({ "active": false, "cancelled": true }));
            return;
        }

        let _ = px_bg.send_event(UserEvent::TrayTooltip(format!("TinyASR — Ready ({})", cfg.hotkey_dictate)));
        let _ = px_bg.send_event(UserEvent::HidePill);
        push_js_event(&px_bg, "decoding", &serde_json::json!({ "active": false }));

        if !res.ok {
            push_js_event(&px_bg, "recording", &serde_json::json!({ "active": false, "error": res.text }));
            push_js_event(&px_bg, "toast", &serde_json::json!({ "kind": "error", "message": res.text }));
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
            item
        } else {
            return;
        };

        if let Ok(st_val) = serde_json::to_value(st_bg.engine.stats()) {
            push_js_event(&px_bg, "stats", &st_val);
        }

        if cfg.auto_paste_on_release {
            match clipboard::paste_at_cursor(&text) {
                Ok(_) => {}
                Err(e) if e == "ADMIN_UIPI_BLOCKED" => push_js_event(
                    &px_bg,
                    "recovery",
                    &serde_json::json!({ "kind": "admin_paste", "text": text }),
                ),
                Err(_) => {
                    let _ = clipboard::copy_text(&text);
                }
            }
        } else {
            let _ = clipboard::copy_text(&text);
        }

        push_js_event(
            &px_bg,
            "recording",
            &serde_json::json!({ "active": false, "item": new_item }),
        );
    });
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
                let hk_changed = state
                    .config
                    .lock()
                    .map(|c| c.hotkey_dictate != new_cfg.hotkey_dictate || c.hotkey_paste != new_cfg.hotkey_paste)
                    .unwrap_or(false);
                save_config(&new_cfg);
                if let Ok(mut c) = state.config.lock() {
                    *c = new_cfg;
                }
                let _ = proxy.send_event(UserEvent::SetTransparency(reduce));
                if hk_changed {
                    let _ = proxy.send_event(UserEvent::RebindHotkeys);
                }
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
            begin_live_dictation(state, proxy);
        }
        "cancel_recording" => {
            state.live_cancel.store(true, Ordering::SeqCst);
            state.live_stop.store(true, Ordering::SeqCst);
            if let Ok(mut rec) = state.is_recording.lock() {
                *rec = false;
            }
            push_js_event(&proxy, "recording", &serde_json::json!({ "active": false, "cancelled": true }));
        }
        "stop_recording" => {
            let was_rec = state.is_recording.lock().map(|r| *r).unwrap_or(false);
            if was_rec {
                state.live_stop.store(true, Ordering::SeqCst);
                let _ = proxy.send_event(UserEvent::TrayTooltip("TinyASR — Decoding…".to_string()));
                push_js_event(&proxy, "decoding", &serde_json::json!({ "active": true }));
            }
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
        "pill_region" => {
            let dpr = msg.payload.get("dpr").and_then(|v| v.as_f64()).unwrap_or(1.0);
            if let Some(arr) = msg.payload.get("rects").and_then(|v| v.as_array()) {
                let mut shapes = Vec::with_capacity(arr.len());
                for item in arr {
                    let x = (item.get("x").and_then(|v| v.as_f64()).unwrap_or(0.0) * dpr).floor() as i32;
                    let y = (item.get("y").and_then(|v| v.as_f64()).unwrap_or(0.0) * dpr).floor() as i32;
                    let w = (item.get("w").and_then(|v| v.as_f64()).unwrap_or(0.0) * dpr).ceil() as i32;
                    let h = (item.get("h").and_then(|v| v.as_f64()).unwrap_or(0.0) * dpr).ceil() as i32;
                    let r = (item.get("r").and_then(|v| v.as_f64()).unwrap_or(0.0) * dpr).round() as i32;
                    if w > 0 && h > 0 {
                        shapes.push((x, y, x + w + 1, y + h + 1, r.max(2)));
                    }
                }
                if !shapes.is_empty() {
                    let _ = proxy.send_event(UserEvent::PillRegion(shapes));
                }
            }
        }
        "open_privacy_settings" => {
            #[cfg(target_os = "windows")]
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "ms-settings:privacy-microphone"])
                .spawn();
        }
        "pick_files" => {
            let p = proxy.clone();
            std::thread::spawn(move || {
                let picked = files::pick_media_files();
                if picked.is_empty() {
                    return;
                }
                let list: Vec<serde_json::Value> = picked
                    .into_iter()
                    .map(|path| {
                        let name = path
                            .file_name()
                            .and_then(|s| s.to_str())
                            .unwrap_or("media")
                            .to_string();
                        serde_json::json!({
                            "name": name,
                            "path": path.to_string_lossy().to_string(),
                        })
                    })
                    .collect();
                push_js_event(&p, "files_picked", &serde_json::json!(list));
            });
        }
        "transcribe_file" => {
            let Some(path_str) = msg.payload.get("path").and_then(|v| v.as_str()).map(|s| s.to_string()) else {
                return;
            };
            let id = msg.payload.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
            let cfg = state.config.lock().map(|c| c.clone()).unwrap_or_default();
            let st_bg = state.clone();
            let px_bg = proxy.clone();
            std::thread::spawn(move || {
                let path = std::path::PathBuf::from(&path_str);
                let name = path.file_name().and_then(|s| s.to_str()).unwrap_or("media").to_string();
                let pcm = match files::load_audio_16k(&path) {
                    Ok(p) => p,
                    Err(err) => {
                        push_js_event(&px_bg, "file_error", &serde_json::json!({ "id": id, "error": err }));
                        return;
                    }
                };
                match st_bg.engine.transcribe_words_16k(&pcm, &cfg.active_pack, cfg.worker_threads, cfg.strict_offline_mode) {
                    Ok((words, duration_s, cpu_ms, speed_x)) => {
                        let cues = files::words_to_cues(&words, duration_s);
                        let word_count = words.len();
                        push_js_event(
                            &px_bg,
                            "file_done",
                            &serde_json::json!({
                                "id": id,
                                "name": name,
                                "duration_s": duration_s,
                                "cpu_ms": cpu_ms,
                                "speed_x": speed_x,
                                "words": word_count,
                                "cues": cues,
                            }),
                        );
                    }
                    Err(err) => {
                        push_js_event(&px_bg, "file_error", &serde_json::json!({ "id": id, "error": err }));
                    }
                }
            });
        }
        "export_file" => {
            let id = msg.payload.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
            let name = msg.payload.get("name").and_then(|v| v.as_str()).unwrap_or("transcript").to_string();
            let format = msg.payload.get("format").and_then(|v| v.as_str()).unwrap_or("SRT").to_string();
            let duration_s = msg.payload.get("duration_s").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
            let cues: Vec<files::SubtitleCue> = msg
                .payload
                .get("cues")
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();
            match files::export_cues(&name, &format, duration_s, &cues) {
                Ok(dest) => {
                    let dest_str = dest.to_string_lossy().to_string();
                    push_js_event(&proxy, "file_exported", &serde_json::json!({ "id": id, "path": dest_str }));
                    push_js_event(&proxy, "toast", &serde_json::json!({ "kind": "success", "message": format!("Saved to {}", dest_str) }));
                }
                Err(err) => {
                    push_js_event(&proxy, "toast", &serde_json::json!({ "kind": "error", "message": err }));
                }
            }
        }
        "open_path_folder" => {
            if let Some(p) = msg.payload.get("path").and_then(|v| v.as_str()) {
                #[cfg(target_os = "windows")]
                let _ = std::process::Command::new("explorer")
                    .arg(format!("/select,{}", p))
                    .spawn();
            }
        }
        _ => {}
    }
}

#[cfg(target_os = "windows")]
fn apply_pill_region(win: &Window, shapes: &[(i32, i32, i32, i32, i32)]) {
    use tao::platform::windows::WindowExtWindows;
    use windows_sys::Win32::Graphics::Gdi::{
        CombineRgn, CreateRoundRectRgn, DeleteObject, SetWindowRgn, RGN_OR,
    };
    if shapes.is_empty() {
        return;
    }
    unsafe {
        let mut iter = shapes.iter();
        let &(x1, y1, x2, y2, r) = iter.next().unwrap();
        let total = CreateRoundRectRgn(x1, y1, x2, y2, r, r);
        if total.is_null() {
            return;
        }
        for &(ax1, ay1, ax2, ay2, ar) in iter {
            let part = CreateRoundRectRgn(ax1, ay1, ax2, ay2, ar, ar);
            if !part.is_null() {
                CombineRgn(total, total, part, RGN_OR);
                DeleteObject(part);
            }
        }
        let hwnd = win.hwnd() as _;
        SetWindowRgn(hwnd, total, 1);
    }
}

fn build_pill_window(
    target: &tao::event_loop::EventLoopWindowTarget<UserEvent>,
    ref_win: &Window,
    st_ref: &Arc<SharedState>,
    px_ref: &EventLoopProxy<UserEvent>,
) -> (Window, wry::WebView) {
    let pill_w = 560.0_f64;
    let pill_h = 148.0_f64;
    let mut scale = 1.0_f64;

    let mut pos = tao::dpi::LogicalPosition::new(400.0_f64, 18.0_f64);
    if let Some(m) = ref_win.primary_monitor().or_else(|| ref_win.current_monitor()) {
        scale = m.scale_factor();
        let mx = m.position().x as f64 / scale;
        let my = m.position().y as f64 / scale;
        let mw = m.size().width as f64 / scale;
        pos = tao::dpi::LogicalPosition::new(mx + (mw - pill_w) / 2.0, my + 18.0);
    }

    #[cfg(target_os = "windows")]
    let win = {
        use tao::platform::windows::WindowBuilderExtWindows;
        WindowBuilder::new()
            .with_title("TinyASR Pill")
            .with_decorations(false)
            .with_undecorated_shadow(false)
            .with_transparent(true)
            .with_always_on_top(true)
            .with_resizable(false)
            .with_focused(false)
            .with_skip_taskbar(true)
            .with_inner_size(tao::dpi::LogicalSize::new(pill_w, pill_h))
            .with_position(pos)
            .build(target)
            .expect("Failed to create overlay pill window")
    };
    #[cfg(not(target_os = "windows"))]
    let win = WindowBuilder::new()
        .with_title("TinyASR Pill")
        .with_decorations(false)
        .with_transparent(true)
        .with_always_on_top(true)
        .with_resizable(false)
        .with_focused(false)
        .with_inner_size(tao::dpi::LogicalSize::new(pill_w, pill_h))
        .with_position(pos)
        .build(target)
        .expect("Failed to create overlay pill window");

    #[cfg(target_os = "windows")]
    {
        use tao::platform::windows::WindowExtWindows;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        };
        unsafe {
            let hwnd = win.hwnd() as _;
            let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex | (WS_EX_NOACTIVATE as isize) | (WS_EX_TOOLWINDOW as isize));
        }
        let s = |v: f64| (v * scale).round() as i32;
        apply_pill_region(
            &win,
            &[
                (s(164.0), s(6.0), s(215.0), s(57.0), s(50.0)),
                (s(224.0), s(6.0), s(337.0), s(57.0), s(50.0)),
                (s(346.0), s(6.0), s(397.0), s(57.0), s(50.0)),
            ],
        );
    }

    let st_ipc = st_ref.clone();
    let px_ipc = px_ref.clone();
    let webview = WebViewBuilder::new()
        .with_transparent(true)
        .with_html(include_str!("../ui/overlay.html"))
        .with_ipc_handler(move |req| {
            handle_ipc(req.body(), st_ipc.clone(), px_ipc.clone());
        })
        .build(&win)
        .expect("Failed to initialize overlay pill WebView2");

    (win, webview)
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
        live_stop: Arc::new(AtomicBool::new(false)),
        live_cancel: Arc::new(AtomicBool::new(false)),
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

    let main_win_id = window.id();
    let mut webview_opt: Option<wry::WebView> = Some(build_webview(&window, &html, &state, &proxy));
    let mut pill_opt: Option<(Window, wry::WebView)> = None;

    let tray_menu = Menu::new();
    let item_open = MenuItem::new("Open TinyASR", true, None);
    let item_dictate = MenuItem::new("Dictate", true, None);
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
            .with_tooltip(&format!("TinyASR — Ready ({})", cfg.hotkey_dictate))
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
    let mut active_dictate = parse_hotkey(&cfg.hotkey_dictate)
        .or_else(|| parse_hotkey("Ctrl+Space"));
    let mut active_paste = parse_hotkey(&cfg.hotkey_paste)
        .or_else(|| parse_hotkey("Ctrl+Shift+V"));

    let dictate_id = Arc::new(AtomicU32::new(0));
    let paste_id = Arc::new(AtomicU32::new(0));
    if let Some(ref mgr) = hk_manager {
        if let Some(hk) = active_dictate {
            if mgr.register(hk).is_ok() {
                dictate_id.store(hk.id(), Ordering::SeqCst);
            }
        }
        if let Some(hk) = active_paste {
            if mgr.register(hk).is_ok() {
                paste_id.store(hk.id(), Ordering::SeqCst);
            }
        }
    }

    let px_hk = proxy.clone();
    let did_rx = dictate_id.clone();
    let pid_rx = paste_id.clone();
    std::thread::spawn(move || {
        let rx = GlobalHotKeyEvent::receiver();
        loop {
            if let Ok(ev) = rx.recv() {
                if ev.state == HotKeyState::Pressed {
                    if ev.id == did_rx.load(Ordering::SeqCst) && ev.id != 0 {
                        let _ = px_hk.send_event(UserEvent::HotkeyToggleRecord);
                    } else if ev.id == pid_rx.load(Ordering::SeqCst) && ev.id != 0 {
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

    event_loop.run(move |event, event_loop_target, control_flow| {
        let _keep_hk = &hk_manager;
        let _keep_tray = &tray_icon;
        *control_flow = ControlFlow::Wait;

        match event {
            Event::NewEvents(StartCause::Init) => {}
            Event::UserEvent(UserEvent::EvalJs(script)) => {
                if let Some(ref webview) = webview_opt {
                    let _ = webview.evaluate_script(&script);
                }
                if let Some((_, ref pill_wv)) = pill_opt {
                    let _ = pill_wv.evaluate_script(&script);
                }
            }
            Event::UserEvent(UserEvent::ShowPill) => {
                if pill_opt.is_none() {
                    pill_opt = Some(build_pill_window(event_loop_target, &window, &state, &proxy));
                }
            }
            Event::UserEvent(UserEvent::HidePill) => {
                pill_opt = None;
            }
            Event::UserEvent(UserEvent::PillRegion(shapes)) => {
                #[cfg(target_os = "windows")]
                if let Some((ref pill_win, _)) = pill_opt {
                    apply_pill_region(pill_win, &shapes);
                }
                #[cfg(not(target_os = "windows"))]
                let _ = shapes;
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
                pill_opt = None;
                webview_opt = None;
                *control_flow = ControlFlow::Exit;
            }
            Event::UserEvent(UserEvent::RebindHotkeys) => {
                if let Some(ref mgr) = hk_manager {
                    let (d_str, p_str) = state
                        .config
                        .lock()
                        .map(|c| (c.hotkey_dictate.clone(), c.hotkey_paste.clone()))
                        .unwrap_or_else(|_| ("Ctrl+Space".to_string(), "Ctrl+Shift+V".to_string()));

                    if let Some(old) = active_dictate.take() {
                        let _ = mgr.unregister(old);
                    }
                    if let Some(old) = active_paste.take() {
                        let _ = mgr.unregister(old);
                    }
                    dictate_id.store(0, Ordering::SeqCst);
                    paste_id.store(0, Ordering::SeqCst);

                    let mut warn: Option<String> = None;
                    if let Some(hk) = parse_hotkey(&d_str) {
                        if mgr.register(hk).is_ok() {
                            dictate_id.store(hk.id(), Ordering::SeqCst);
                            active_dictate = Some(hk);
                        } else {
                            warn = Some(format!("{} is already in use by another app", d_str));
                        }
                    } else {
                        warn = Some(format!("Unsupported shortcut: {}", d_str));
                    }

                    if let Some(hk) = parse_hotkey(&p_str) {
                        if mgr.register(hk).is_ok() {
                            paste_id.store(hk.id(), Ordering::SeqCst);
                            active_paste = Some(hk);
                        } else if warn.is_none() {
                            warn = Some(format!("{} is already in use by another app", p_str));
                        }
                    }

                    if let Some(ref tray) = tray_icon {
                        let _ = tray.set_tooltip(Some(&format!("TinyASR — Ready ({})", d_str)));
                    }
                    let msg = warn.unwrap_or_else(|| format!("Shortcut updated: {}", d_str));
                    push_js_event(&proxy, "toast", &serde_json::json!({ "message": msg }));
                }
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
                        let hk = state
                            .config
                            .lock()
                            .map(|c| c.hotkey_dictate.clone())
                            .unwrap_or_else(|_| "Ctrl+Space".to_string());
                        let _ = tray.set_tooltip(Some(&format!("TinyASR — Ready ({})", hk)));
                    }
                }
                _ => {}
            },
            Event::UserEvent(UserEvent::SetTransparency(reduce)) => {
                apply_vibrancy(&window, reduce);
            }
            Event::UserEvent(UserEvent::HotkeyToggleRecord) => {
                let is_rec = state.is_recording.lock().map(|r| *r).unwrap_or(false);
                if !is_rec {
                    begin_live_dictation(state.clone(), proxy.clone());
                } else {
                    state.live_stop.store(true, Ordering::SeqCst);
                    if let Some(ref tray) = tray_icon {
                        let _ = tray.set_tooltip(Some("TinyASR — Decoding…"));
                    }
                    push_js_event(&proxy, "decoding", &serde_json::json!({ "active": true }));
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
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if window_id == main_win_id {
                    state.audio.set_monitoring(false);
                    webview_opt = None;
                    window.set_visible(false);
                }
            }
            _ => {}
        }
    });
}
