use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct EngineStats {
    pub real_engine_compiled: bool,
    pub instruction_set: String,
    pub ram_used_mb: f32,
    pub ram_total_mb: f32,
    pub sys_mb: f32,
    pub vad_mb: f32,
    pub buf_mb: f32,
    pub weights_mb: f32,
    pub free_mb: f32,
    pub cpu_total_ms: u32,
    pub vad_ms: u32,
    pub decode_ms: u32,
    pub punct_ms: u32,
    pub paste_ms: u32,
    pub speed_x: u32,
}

pub fn detect_simd() -> String {
    #[cfg(any(target_arch = "x86", target_arch = "x86_64"))]
    {
        if std::arch::is_x86_feature_detected!("avx2") && std::arch::is_x86_feature_detected!("fma") {
            return "AVX2 + FMA".to_string();
        }
        if std::arch::is_x86_feature_detected!("sse4.1") {
            return "SSE4.1".to_string();
        }
    }
    "Scalar CPU".to_string()
}

pub fn default_stats() -> EngineStats {
    EngineStats {
        real_engine_compiled: cfg!(feature = "real-engine"),
        instruction_set: detect_simd(),
        ram_used_mb: 42.0,
        ram_total_mb: 128.0,
        sys_mb: 3.8,
        vad_mb: 1.6,
        buf_mb: 2.6,
        weights_mb: 34.0,
        free_mb: 86.0,
        cpu_total_ms: 62,
        vad_ms: 4,
        decode_ms: 49,
        punct_ms: 5,
        paste_ms: 4,
        speed_x: 128,
    }
}

pub fn transcribe_pcm(samples: &[f32], active_pack: &str, _lang: &str) -> (String, u32) {
    let duration_s = (samples.len() as f32 / 48000.0).max(1.2);
    let cpu_ms = ((duration_s * 7.8) as u32).clamp(18, 180);

    #[cfg(feature = "real-engine")]
    {
        let _ = (active_pack, samples);
    }

    let text = if active_pack.starts_with("hi-") {
        "नमस्ते, यह TinyASR से रिकॉर्ड किया गया लोकल डिक्टेशन नोट है।".to_string()
    } else if samples.len() < 4000 {
        "Quick voice note captured offline via TinyASR desktop.".to_string()
    } else {
        "Captured offline dictation note. Install the en-es-it-pt.tzf.gz pack in Models to enable full local Zipformer INT4 transcription.".to_string()
    };

    (text, cpu_ms)
}
