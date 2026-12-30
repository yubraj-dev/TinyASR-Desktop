use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

fn default_hotkey_dictate() -> String {
    "Ctrl+Space".to_string()
}

fn default_hotkey_paste() -> String {
    "Ctrl+Shift+V".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub recording_mode: String,
    pub selected_mic: String,
    pub vad_threshold: f32,
    pub silence_delay_ms: u32,
    pub input_gain_db: f32,
    pub sound_cue: bool,
    pub auto_paste_on_release: bool,
    pub auto_punctuation: bool,
    pub auto_detect_language: bool,
    pub reduce_transparency: bool,
    pub strict_offline_mode: bool,
    pub show_trace_in_sidebar: bool,
    pub launch_at_login: bool,
    pub active_pack: String,
    pub worker_threads: u32,
    pub soft_ram_limit_mb: u32,
    pub onboarding_completed: bool,
    #[serde(default = "default_hotkey_dictate")]
    pub hotkey_dictate: String,
    #[serde(default = "default_hotkey_paste")]
    pub hotkey_paste: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            recording_mode: "hold".to_string(),
            selected_mic: "Default Windows Device".to_string(),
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
            active_pack: "en-es-it-pt.tzf.gz".to_string(),
            worker_threads: 4,
            soft_ram_limit_mb: 96,
            onboarding_completed: true,
            hotkey_dictate: default_hotkey_dictate(),
            hotkey_paste: default_hotkey_paste(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptItem {
    pub id: u32,
    pub title: String,
    pub text: String,
    pub preview: String,
    pub lang: String,
    pub pack: String,
    pub duration_s: f32,
    pub words: u32,
    pub speed_x: u32,
    pub cpu_ms: u32,
    pub time_label: String,
    pub date_group: String,
    pub pinned: bool,
}

pub fn app_data_dir() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("TinyASR");
    let _ = fs::create_dir_all(&dir);
    let _ = fs::create_dir_all(dir.join("models"));
    dir
}

pub fn models_dir() -> PathBuf {
    let dir = app_data_dir().join("models");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn config_path() -> PathBuf {
    app_data_dir().join("config.json")
}

fn history_path() -> PathBuf {
    app_data_dir().join("history.json")
}

pub fn load_config() -> AppConfig {
    let path = config_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<AppConfig>(&raw) {
            return cfg;
        }
    }
    let cfg = AppConfig::default();
    save_config(&cfg);
    cfg
}

pub fn save_config(cfg: &AppConfig) {
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(config_path(), json);
    }
}

pub fn count_words(text: &str) -> u32 {
    text.split_whitespace().count() as u32
}

pub fn seed_history() -> Vec<TranscriptItem> {
    let t256 = "J7LiteCam build note: test 40 Mbps in low light and keep noise reduction off for cleaner shadows tonight. Also confirm upright 16:9 output when holding the phone in landscape before pushing the release tag.";
    vec![
        TranscriptItem {
            id: 256,
            title: "J7LiteCam build note".to_string(),
            text: t256.to_string(),
            preview: "J7LiteCam build note: test 40 Mbps in low light and keep noise reduction off...".to_string(),
            lang: "EN".to_string(),
            pack: "en-es-it-pt.tzf.gz".to_string(),
            duration_s: 9.4,
            words: count_words(t256),
            speed_x: 128,
            cpu_ms: 62,
            time_label: "16:58".to_string(),
            date_group: "Today".to_string(),
            pinned: false,
        },
        TranscriptItem {
            id: 255,
            title: "Verify encoderRotMatrix".to_string(),
            text: "Verify encoderRotMatrix across all four orientations before tagging v0.4.0 release.".to_string(),
            preview: "Verify encoderRotMatrix across all four orientations before tagging v0.4.0.".to_string(),
            lang: "EN".to_string(),
            pack: "en-es-it-pt.tzf.gz".to_string(),
            duration_s: 6.2,
            words: 11,
            speed_x: 125,
            cpu_ms: 48,
            time_label: "16:41".to_string(),
            date_group: "Today".to_string(),
            pinned: true,
        },
        TranscriptItem {
            id: 254,
            title: "मीटिंग नोट्स पीडीएफ".to_string(),
            text: "नमस्ते, आज शाम मीटिंग के लिए नोट्स तैयार कर लेना और पीडीएफ भेज देना।".to_string(),
            preview: "नमस्ते, आज शाम मीटिंग के लिए नोट्स तैयार कर लेना और पीडीएफ भेज देना।".to_string(),
            lang: "HI".to_string(),
            pack: "hi-mr-ur.tzf.gz".to_string(),
            duration_s: 5.8,
            words: 14,
            speed_x: 119,
            cpu_ms: 49,
            time_label: "15:19".to_string(),
            date_group: "Today".to_string(),
            pinned: false,
        },
        TranscriptItem {
            id: 253,
            title: "TinyASR 4 SIMD threads".to_string(),
            text: "Switch TinyASR default thread count from two to four for faster first-token latency.".to_string(),
            preview: "Switch TinyASR default thread count from 2 to 4 for faster first-token latency.".to_string(),
            lang: "EN".to_string(),
            pack: "en-es-it-pt.tzf.gz".to_string(),
            duration_s: 4.1,
            words: 14,
            speed_x: 131,
            cpu_ms: 32,
            time_label: "14:07".to_string(),
            date_group: "Today".to_string(),
            pinned: false,
        },
    ]
}

pub fn load_history() -> Vec<TranscriptItem> {
    let path = history_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(items) = serde_json::from_str::<Vec<TranscriptItem>>(&raw) {
            return items;
        }
    }
    let items = seed_history();
    save_history(&items);
    items
}

pub fn save_history(items: &[TranscriptItem]) {
    if let Ok(json) = serde_json::to_string_pretty(items) {
        let _ = fs::write(history_path(), json);
    }
}
