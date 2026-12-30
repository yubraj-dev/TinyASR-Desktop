use crate::audio::resample_linear;
use crate::config::app_data_dir;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WordSpan {
    pub text: String,
    pub start: f32,
    pub end: f32,
    pub join: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubtitleCue {
    pub start: f32,
    pub end: f32,
    pub text: String,
}

pub fn exports_dir() -> PathBuf {
    let dir = dirs::download_dir().unwrap_or_else(|| app_data_dir().join("exports"));
    let _ = fs::create_dir_all(&dir);
    dir
}

pub fn load_audio_16k(path: &Path) -> Result<Vec<f32>, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();

    if ext == "wav" {
        if let Ok(pcm) = read_wav_16k(path) {
            return Ok(pcm);
        }
    }

    extract_with_ffmpeg(path)
}

fn find_ffmpeg() -> Option<PathBuf> {
    let candidates = [
        PathBuf::from("ffmpeg.exe"),
        app_data_dir().join("bin").join("ffmpeg.exe"),
        PathBuf::from(r"C:\Program Files\ShareX\ffmpeg.exe"),
        PathBuf::from(r"C:\ffmpeg\bin\ffmpeg.exe"),
        PathBuf::from(r"C:\ProgramData\chocolatey\bin\ffmpeg.exe"),
    ];
    for c in candidates {
        if c.as_os_str() == "ffmpeg.exe" {
            let mut probe = std::process::Command::new(&c);
            probe.arg("-version");
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                probe.creation_flags(0x0800_0000);
            }
            if probe.output().map(|o| o.status.success()).unwrap_or(false) {
                return Some(c);
            }
        } else if c.exists() {
            return Some(c);
        }
    }
    None
}

fn extract_with_ffmpeg(path: &Path) -> Result<Vec<f32>, String> {
    let Some(ff) = find_ffmpeg() else {
        return Err("ffmpeg not found. Install ffmpeg (or place ffmpeg.exe in %APPDATA%\\TinyASR\\bin\\) to transcribe video and non-WAV audio.".to_string());
    };

    let mut cmd = std::process::Command::new(ff);
    cmd.args([
        "-nostdin",
        "-v",
        "error",
        "-i",
        &path.to_string_lossy(),
        "-vn",
        "-ac",
        "1",
        "-ar",
        "16000",
        "-f",
        "s16le",
        "-",
    ]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }

    let out = cmd
        .output()
        .map_err(|e| format!("Failed to launch ffmpeg: {}", e))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() {
            "Could not extract audio stream from this file.".to_string()
        } else {
            format!("ffmpeg error: {}", err)
        });
    }
    if out.stdout.is_empty() {
        return Err("No audio track found in this file.".to_string());
    }

    let samples: Vec<f32> = out
        .stdout
        .chunks_exact(2)
        .map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0)
        .collect();
    Ok(samples)
}

fn read_wav_16k(path: &Path) -> Result<Vec<f32>, String> {
    let bytes = fs::read(path).map_err(|e| e.to_string())?;
    if bytes.len() < 44 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err("Not a standard RIFF WAVE file".to_string());
    }

    let mut pos = 12usize;
    let mut audio_fmt = 1u16;
    let mut channels = 1u16;
    let mut sample_rate = 16_000u32;
    let mut bits_per_sample = 16u16;
    let mut data_range: Option<(usize, usize)> = None;

    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let size = u32::from_le_bytes([bytes[pos + 4], bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]]) as usize;
        let start = pos + 8;
        let end = start.saturating_add(size).min(bytes.len());
        if id == b"fmt " && end - start >= 16 {
            audio_fmt = u16::from_le_bytes([bytes[start], bytes[start + 1]]);
            channels = u16::from_le_bytes([bytes[start + 2], bytes[start + 3]]).max(1);
            sample_rate = u32::from_le_bytes([
                bytes[start + 4],
                bytes[start + 5],
                bytes[start + 6],
                bytes[start + 7],
            ]);
            bits_per_sample = u16::from_le_bytes([bytes[start + 14], bytes[start + 15]]);
        } else if id == b"data" {
            data_range = Some((start, end));
            break;
        }
        pos = end + (size % 2);
    }

    let (d0, d1) = data_range.ok_or_else(|| "WAV missing data chunk".to_string())?;
    let pcm = &bytes[d0..d1];
    let ch = channels as usize;
    let mut mono = Vec::new();

    match (audio_fmt, bits_per_sample) {
        (1, 16) => {
            let step = 2 * ch;
            for frame in pcm.chunks_exact(step) {
                let mut sum = 0.0f32;
                for c in 0..ch {
                    let s = i16::from_le_bytes([frame[c * 2], frame[c * 2 + 1]]) as f32 / 32768.0;
                    sum += s;
                }
                mono.push(sum / ch as f32);
            }
        }
        (1, 24) => {
            let step = 3 * ch;
            for frame in pcm.chunks_exact(step) {
                let mut sum = 0.0f32;
                for c in 0..ch {
                    let o = c * 3;
                    let raw = ((frame[o] as i32) | ((frame[o + 1] as i32) << 8) | ((frame[o + 2] as i32) << 16)) << 8 >> 8;
                    sum += raw as f32 / 8_388_608.0;
                }
                mono.push(sum / ch as f32);
            }
        }
        (1, 32) => {
            let step = 4 * ch;
            for frame in pcm.chunks_exact(step) {
                let mut sum = 0.0f32;
                for c in 0..ch {
                    let o = c * 4;
                    let s = i32::from_le_bytes([frame[o], frame[o + 1], frame[o + 2], frame[o + 3]]) as f32 / 2_147_483_648.0;
                    sum += s;
                }
                mono.push(sum / ch as f32);
            }
        }
        (3, 32) => {
            let step = 4 * ch;
            for frame in pcm.chunks_exact(step) {
                let mut sum = 0.0f32;
                for c in 0..ch {
                    let o = c * 4;
                    let s = f32::from_le_bytes([frame[o], frame[o + 1], frame[o + 2], frame[o + 3]]);
                    sum += s;
                }
                mono.push((sum / ch as f32).clamp(-1.0, 1.0));
            }
        }
        _ => return Err("Unsupported WAV format — falling back to ffmpeg".to_string()),
    }

    Ok(resample_linear(&mono, sample_rate, 16_000))
}

pub fn words_to_cues(words: &[WordSpan], fallback_duration_s: f32) -> Vec<SubtitleCue> {
    if words.is_empty() {
        return Vec::new();
    }
    let mut cues: Vec<SubtitleCue> = Vec::new();
    let mut cur_text = String::new();
    let mut cur_start = words[0].start.max(0.0);
    let mut cur_end = words[0].end.max(cur_start + 0.2);
    let mut cur_words = 0usize;

    for (i, w) in words.iter().enumerate() {
        if !cur_text.is_empty() && !w.join {
            cur_text.push(' ');
        }
        cur_text.push_str(&w.text);
        cur_end = w.end.max(cur_start + 0.1);
        cur_words += 1;

        let next_gap = words
            .get(i + 1)
            .map(|n| (n.start - w.end).max(0.0))
            .unwrap_or(0.0);
        let ends_sent = w.text.ends_with('.') || w.text.ends_with('?') || w.text.ends_with('!') || w.text.ends_with('।');
        let cue_len = cur_end - cur_start;

        if ends_sent || next_gap > 0.65 || cur_words >= 10 || cue_len >= 4.5 || i + 1 == words.len() {
            let trimmed = cur_text.trim().to_string();
            if !trimmed.is_empty() {
                cues.push(SubtitleCue {
                    start: cur_start,
                    end: cur_end.max(cur_start + 0.3).min(fallback_duration_s.max(cur_end + 0.3)),
                    text: trimmed,
                });
            }
            cur_text.clear();
            cur_words = 0;
            if let Some(next) = words.get(i + 1) {
                cur_start = next.start.max(cur_end);
            }
        }
    }

    cues
}

fn fmt_ts(secs: f32, sep: char) -> String {
    let total_ms = (secs.max(0.0) * 1000.0).round() as u64;
    let h = total_ms / 3_600_000;
    let m = (total_ms % 3_600_000) / 60_000;
    let s = (total_ms % 60_000) / 1000;
    let ms = total_ms % 1000;
    format!("{:02}:{:02}:{:02}{}{:03}", h, m, s, sep, ms)
}

pub fn export_cues(src_name: &str, format: &str, duration_s: f32, cues: &[SubtitleCue]) -> Result<PathBuf, String> {
    let fmt = format.trim().to_ascii_lowercase();
    let ext = match fmt.as_str() {
        "srt" => "srt",
        "vtt" => "vtt",
        "json" => "json",
        _ => "txt",
    };

    let stem = Path::new(src_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .filter(|s| !s.is_empty())
        .unwrap_or("transcript");

    let out_dir = exports_dir();
    let mut dest = out_dir.join(format!("{}.{}", stem, ext));
    if dest.exists() {
        let mut idx = 2u32;
        while dest.exists() && idx < 999 {
            dest = out_dir.join(format!("{}_{}.{}", stem, idx, ext));
            idx += 1;
        }
    }

    let content = match ext {
        "srt" => {
            let mut s = String::new();
            for (i, c) in cues.iter().enumerate() {
                s.push_str(&format!(
                    "{}\n{} --> {}\n{}\n\n",
                    i + 1,
                    fmt_ts(c.start, ','),
                    fmt_ts(c.end, ','),
                    c.text
                ));
            }
            s
        }
        "vtt" => {
            let mut s = String::from("WEBVTT\n\n");
            for c in cues {
                s.push_str(&format!(
                    "{} --> {}\n{}\n\n",
                    fmt_ts(c.start, '.'),
                    fmt_ts(c.end, '.'),
                    c.text
                ));
            }
            s
        }
        "json" => serde_json::to_string_pretty(&serde_json::json!({
            "file": src_name,
            "duration_s": duration_s,
            "cues": cues,
        }))
        .map_err(|e| e.to_string())?,
        _ => cues
            .iter()
            .map(|c| c.text.as_str())
            .collect::<Vec<&str>>()
            .join(" "),
    };

    let mut f = File::create(&dest).map_err(|e| format!("Cannot save export: {}", e))?;
    f.write_all(content.as_bytes())
        .map_err(|e| format!("Write failed: {}", e))?;
    Ok(dest)
}

#[cfg(target_os = "windows")]
pub fn pick_media_files() -> Vec<PathBuf> {
    use std::os::windows::process::CommandExt;
    let ps = r#"Add-Type -AssemblyName System.Windows.Forms; $d = New-Object System.Windows.Forms.OpenFileDialog; $d.Multiselect = $true; $d.Title = 'Select audio or video files'; $d.Filter = 'All media files|*.wav;*.mp3;*.m4a;*.aac;*.ogg;*.opus;*.flac;*.wma;*.mp4;*.mkv;*.mov;*.avi;*.webm;*.wmv;*.flv;*.ts;*.m4v;*.3gp;*.mpeg;*.mpg;*.ogv;*.mts;*.m2ts|All files (*.*)|*.*'; if ($d.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { $d.FileNames | ForEach-Object { Write-Output $_ } }"#;
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-STA", "-WindowStyle", "Hidden", "-Command", ps])
        .creation_flags(0x0800_0000)
        .output();
    match out {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout)
            .lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty())
            .map(PathBuf::from)
            .collect(),
        _ => Vec::new(),
    }
}

#[cfg(not(target_os = "windows"))]
pub fn pick_media_files() -> Vec<PathBuf> {
    Vec::new()
}
