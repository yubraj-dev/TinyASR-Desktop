use crate::config::models_dir;
use flate2::read::GzDecoder;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

const HF_TINYASR_BASE: &str = "https://huggingface.co/TelegramMessenger/TinyASR/resolve/main/models";

#[derive(Debug, Clone, Serialize)]
pub struct ModelPackInfo {
    pub file: String,
    pub languages: String,
    pub size_mb: f32,
    pub speed_label: String,
    pub role: String,
    pub color: String,
    pub installed: bool,
    pub url: String,
}

pub fn catalog() -> Vec<ModelPackInfo> {
    let dir = models_dir();
    let entries: Vec<(&str, &str, f32, &str, &str, &str, String)> = vec![
        (
            "en-es-it-pt.tzf.gz",
            "English · Spanish · Italian · Portuguese",
            34.0,
            "128× RT",
            "pack",
            "blue",
            format!("{}/en-es-it-pt.tzf.gz", HF_TINYASR_BASE),
        ),
        (
            "hi-mr-ur.tzf.gz",
            "Hindi · Marathi · Urdu",
            36.2,
            "119× RT",
            "pack",
            "emerald",
            format!("{}/hi-mr-ur.tzf.gz", HF_TINYASR_BASE),
        ),
        (
            "de-fr-nl-es.tzf.gz",
            "German · French · Dutch · Spanish",
            35.4,
            "124× RT",
            "pack",
            "cyan",
            format!("{}/de-fr-nl-es.tzf.gz", HF_TINYASR_BASE),
        ),
        (
            "tinylid.bin.gz",
            "Language auto-detection (75 codes)",
            4.0,
            "Instant",
            "lid",
            "violet",
            format!("{}/tinylid.bin.gz", HF_TINYASR_BASE),
        ),
        (
            "tinypar.tpar.gz",
            "Punctuation & casing formatter",
            0.7,
            "Instant",
            "par",
            "amber",
            format!("{}/tinypar.tpar.gz", HF_TINYASR_BASE),
        ),
        (
            "silero_vad.onnx.gz",
            "Silero VAD speech segmentation",
            1.9,
            "Instant",
            "vad",
            "teal",
            format!("{}/silero_vad.onnx.gz", HF_TINYASR_BASE),
        ),
        (
            "nepali-small-q5_1.bin",
            "Nepali (tuned Whisper Small · Apache 2.0 · GGML)",
            181.0,
            "whisper.cpp",
            "whisper",
            "amber",
            "https://huggingface.co/rahulshah63/voiceledger-models/resolve/main/nepali-small-q5_1.bin".to_string(),
        ),
        (
            "ggml-base-q5_1.bin",
            "Nepali + 98 langs (Whisper Base · GGML)",
            57.0,
            "whisper.cpp",
            "whisper",
            "blue",
            "https://huggingface.co/ggerganov/whisper.cpp/resolve/main/ggml-base-q5_1.bin".to_string(),
        ),
        (
            "ngo-nepali-asr-v3-q4_k.bin",
            "Nepali (tuned Whisper Large-v3-Turbo · GGML)",
            848.1,
            "whisper.cpp",
            "whisper",
            "violet",
            "https://huggingface.co/nepalgetonline/ngo-nepali-asr-v3/resolve/main/ggml/ngo-nepali-asr-v3-q4_k.bin".to_string(),
        ),
    ];

    entries
        .into_iter()
        .map(|(file, langs, size_mb, spd, role, color, url)| ModelPackInfo {
            file: file.to_string(),
            languages: langs.to_string(),
            size_mb,
            speed_label: spd.to_string(),
            role: role.to_string(),
            color: color.to_string(),
            installed: dir.join(file).exists(),
            url,
        })
        .collect()
}

fn url_for(file: &str) -> String {
    catalog()
        .into_iter()
        .find(|m| m.file == file)
        .map(|m| m.url)
        .unwrap_or_else(|| format!("{}/{}", HF_TINYASR_BASE, file))
}

pub fn download_pack<F>(file: &str, strict_offline: bool, allow_once: bool, mut on_progress: F) -> Result<String, String>
where
    F: FnMut(f32, u64, u64),
{
    if strict_offline && !allow_once {
        return Err("OFFLINE_MODE".to_string());
    }
    let url = url_for(file);
    let dest = models_dir().join(file);
    let tmp = models_dir().join(format!("{}.part", file));

    let resp = ureq::get(&url)
        .call()
        .map_err(|e| format!("Download failed: {}", e))?;

    let total: u64 = resp
        .header("Content-Length")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);

    let mut reader = resp.into_reader();
    let mut out = File::create(&tmp).map_err(|e| format!("Cannot create file: {}", e))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    let mut downloaded: u64 = 0;

    loop {
        match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => {
                out.write_all(&buf[..n])
                    .map_err(|e| format!("Write error: {}", e))?;
                hasher.update(&buf[..n]);
                downloaded += n as u64;
                let pct = if total > 0 {
                    (downloaded as f32 / total as f32).clamp(0.0, 1.0)
                } else {
                    0.5
                };
                on_progress(pct, downloaded, total);
            }
            Err(e) => {
                let _ = fs::remove_file(&tmp);
                return Err(format!("Network interrupted: {}", e));
            }
        }
    }

    let verify_res = if file.ends_with(".gz") {
        verify_gzip(&tmp)
    } else if file.ends_with(".bin") {
        verify_ggml(&tmp)
    } else {
        Ok(())
    };

    if let Err(e) = verify_res {
        let _ = fs::remove_file(&tmp);
        return Err(format!("Corrupt model removed: {}", e));
    }

    fs::rename(&tmp, &dest).map_err(|e| format!("Finalize error: {}", e))?;
    let digest = format!("{:x}", hasher.finalize());
    Ok(digest)
}

fn verify_gzip(path: &Path) -> Result<(), String> {
    let f = File::open(path).map_err(|e| e.to_string())?;
    let mut gz = GzDecoder::new(f);
    let mut probe = [0u8; 4096];
    let n = gz.read(&mut probe).map_err(|e| e.to_string())?;
    if n == 0 {
        return Err("Empty gzip stream".to_string());
    }
    Ok(())
}

fn verify_ggml(path: &Path) -> Result<(), String> {
    let mut f = File::open(path).map_err(|e| e.to_string())?;
    let mut magic = [0u8; 4];
    let n = f.read(&mut magic).map_err(|e| e.to_string())?;
    if n < 4 {
        return Err("File too small to be a GGML model".to_string());
    }
    let valid = matches!(&magic, b"lmgg" | b"ggml" | b"ggmf" | b"ggjt");
    if !valid {
        return Err("Invalid GGML magic header".to_string());
    }
    Ok(())
}

pub fn remove_pack(file: &str) -> Result<(), String> {
    let dest = models_dir().join(file);
    if dest.exists() {
        fs::remove_file(dest).map_err(|e| e.to_string())?;
    }
    Ok(())
}
