use crate::config::models_dir;
use flate2::read::GzDecoder;
use serde::Serialize;
use std::fs::File;
use std::io::Read;
use std::sync::Mutex;
use std::time::Instant;

#[derive(Debug, Clone, Serialize)]
pub struct EngineStats {
    pub real_engine_compiled: bool,
    pub model_loaded: bool,
    pub active_pack: String,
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

pub struct TranscribeResult {
    pub text: String,
    pub lang: String,
    pub duration_s: f32,
    pub cpu_ms: u32,
    pub speed_x: u32,
    pub ok: bool,
}

pub struct EngineState {
    #[cfg(feature = "real-engine")]
    loaded: Mutex<Option<(String, tinyasr::Models)>>,
    #[cfg(not(feature = "real-engine"))]
    loaded: Mutex<Option<String>>,
    last_used: Mutex<Instant>,
    last_stats: Mutex<EngineStats>,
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

#[cfg(feature = "real-engine")]
fn run_whisper_cli(pcm_16k: &[f32], model_file: &str, threads: u32) -> TranscribeResult {
    let duration_s = ((pcm_16k.len() as f32 / 16_000.0).max(0.1) * 10.0).round() / 10.0;
    let model_path = models_dir().join(model_file);
    if !model_path.exists() {
        return TranscribeResult {
            text: format!("Model '{}' is not downloaded yet. Open Models → Available.", model_file),
            lang: "NE".to_string(),
            duration_s,
            cpu_ms: 0,
            speed_x: 0,
            ok: false,
        };
    }

    let local_bin = crate::config::app_data_dir().join("bin").join("whisper-cli.exe");
    let exe_path = if local_bin.exists() {
        local_bin
    } else {
        std::path::PathBuf::from("whisper-cli.exe")
    };

    let wav_path = crate::config::app_data_dir().join("tmp_whisper_16k.wav");
    if let Err(e) = write_wav_16k_mono(&wav_path, pcm_16k) {
        return TranscribeResult {
            text: format!("WAV write failed: {}", e),
            lang: "NE".to_string(),
            duration_s,
            cpu_ms: 0,
            speed_x: 0,
            ok: false,
        };
    }

    let t0 = Instant::now();
    let mut cmd = std::process::Command::new(&exe_path);
    cmd.args([
        "-m",
        &model_path.to_string_lossy(),
        "-f",
        &wav_path.to_string_lossy(),
        "-l",
        "ne",
        "-t",
        &threads.max(1).to_string(),
        "-nt",
        "--no-prints",
    ]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output();
    let _ = std::fs::remove_file(&wav_path);

    let elapsed_ms = (t0.elapsed().as_millis() as u32).max(1);
    let speed_x = ((duration_s * 1000.0) / elapsed_ms as f32).round().max(1.0) as u32;

    match out {
        Ok(res) if res.status.success() => {
            let text = String::from_utf8_lossy(&res.stdout).trim().to_string();
            if text.is_empty() {
                TranscribeResult {
                    text: "No Nepali speech detected.".to_string(),
                    lang: "NE".to_string(),
                    duration_s,
                    cpu_ms: elapsed_ms,
                    speed_x,
                    ok: false,
                }
            } else {
                TranscribeResult {
                    text,
                    lang: "NE".to_string(),
                    duration_s,
                    cpu_ms: elapsed_ms,
                    speed_x,
                    ok: true,
                }
            }
        }
        Ok(res) => TranscribeResult {
            text: format!("whisper-cli error: {}", String::from_utf8_lossy(&res.stderr).trim()),
            lang: "NE".to_string(),
            duration_s,
            cpu_ms: elapsed_ms,
            speed_x,
            ok: false,
        },
        Err(_) => TranscribeResult {
            text: "Nepali model downloaded! Place whisper-cli.exe in %APPDATA%\\TinyASR\\bin\\ (or PATH) to run GGML models.".to_string(),
            lang: "NE".to_string(),
            duration_s,
            cpu_ms: 0,
            speed_x: 0,
            ok: false,
        },
    }
}

#[cfg(feature = "real-engine")]
fn write_wav_16k_mono(path: &std::path::Path, samples: &[f32]) -> Result<(), String> {
    use std::io::Write;
    let mut f = File::create(path).map_err(|e| e.to_string())?;
    let data_bytes = (samples.len() * 2) as u32;
    f.write_all(b"RIFF").map_err(|e| e.to_string())?;
    f.write_all(&(36u32 + data_bytes).to_le_bytes()).map_err(|e| e.to_string())?;
    f.write_all(b"WAVEfmt ").map_err(|e| e.to_string())?;
    f.write_all(&16u32.to_le_bytes()).map_err(|e| e.to_string())?;
    f.write_all(&1u16.to_le_bytes()).map_err(|e| e.to_string())?;
    f.write_all(&1u16.to_le_bytes()).map_err(|e| e.to_string())?;
    f.write_all(&16_000u32.to_le_bytes()).map_err(|e| e.to_string())?;
    f.write_all(&32_000u32.to_le_bytes()).map_err(|e| e.to_string())?;
    f.write_all(&2u16.to_le_bytes()).map_err(|e| e.to_string())?;
    f.write_all(&16u16.to_le_bytes()).map_err(|e| e.to_string())?;
    f.write_all(b"data").map_err(|e| e.to_string())?;
    f.write_all(&data_bytes.to_le_bytes()).map_err(|e| e.to_string())?;
    for &s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        f.write_all(&v.to_le_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(feature = "real-engine")]
fn join_words_slices(slices: &[&[tinyasr::Word]]) -> String {
    let mut out = String::new();
    for words in slices {
        for w in *words {
            if !out.is_empty() && !w.join {
                out.push(' ');
            }
            out.push_str(&w.text);
        }
    }
    out.trim().to_string()
}

pub fn default_stats() -> EngineStats {
    EngineStats {
        real_engine_compiled: cfg!(feature = "real-engine"),
        model_loaded: false,
        active_pack: String::new(),
        instruction_set: detect_simd(),
        ram_used_mb: 3.8,
        ram_total_mb: 128.0,
        sys_mb: 3.8,
        vad_mb: 0.0,
        buf_mb: 0.0,
        weights_mb: 0.0,
        free_mb: 124.2,
        cpu_total_ms: 0,
        vad_ms: 0,
        decode_ms: 0,
        punct_ms: 0,
        paste_ms: 0,
        speed_x: 0,
    }
}

fn read_maybe_gz(path: &std::path::Path) -> Result<Vec<u8>, String> {
    let f = File::open(path).map_err(|e| format!("Cannot open {}: {}", path.display(), e))?;
    let mut out = Vec::new();
    if path.extension().and_then(|e| e.to_str()) == Some("gz") {
        let mut gz = GzDecoder::new(f);
        gz.read_to_end(&mut out)
            .map_err(|e| format!("Decompress failed for {}: {}", path.display(), e))?;
    } else {
        let mut r = f;
        r.read_to_end(&mut out)
            .map_err(|e| format!("Read failed for {}: {}", path.display(), e))?;
    }
    Ok(out)
}

impl EngineState {
    pub fn new() -> Self {
        Self {
            loaded: Mutex::new(None),
            last_used: Mutex::new(Instant::now()),
            last_stats: Mutex::new(default_stats()),
        }
    }

    pub fn stats(&self) -> EngineStats {
        self.last_stats
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| default_stats())
    }

    pub fn unload(&self) {
        if let Ok(mut guard) = self.loaded.lock() {
            *guard = None;
        }
        if let Ok(mut st) = self.last_stats.lock() {
            st.model_loaded = false;
            st.active_pack.clear();
            st.ram_used_mb = st.sys_mb;
            st.weights_mb = 0.0;
            st.vad_mb = 0.0;
            st.buf_mb = 0.0;
            st.free_mb = (st.ram_total_mb - st.sys_mb).max(0.0);
        }
    }

    pub fn unload_if_idle(&self, max_idle: std::time::Duration) -> bool {
        let is_loaded = self.loaded.lock().map(|g| g.is_some()).unwrap_or(false);
        if !is_loaded {
            return false;
        }
        let idle = self.last_used.lock().map(|t| t.elapsed()).unwrap_or_default();
        if idle >= max_idle {
            self.unload();
            return true;
        }
        false
    }

    #[cfg(feature = "real-engine")]
    fn ensure_loaded_inner<'a>(
        guard: &'a mut Option<(String, tinyasr::Models)>,
        active_pack: &str,
        threads: u32,
        strict_offline: bool,
    ) -> Result<&'a tinyasr::Models, String> {
        let dir = models_dir();
        let asr_path = dir.join(active_pack);
        let vad_path = dir.join("silero_vad.onnx.gz");
        let para_path = dir.join("tinypar.tpar.gz");

        if !asr_path.exists() {
            return Err(format!(
                "Model pack '{}' is not downloaded yet. Open Models and click Download.",
                active_pack
            ));
        }

        if !vad_path.exists() && !strict_offline {
            let _ = crate::models::download_pack("silero_vad.onnx.gz", false, true, |_, _, _| {});
        }
        if !vad_path.exists() {
            return Err(
                "Silero VAD file (silero_vad.onnx.gz) is missing. Open Models and download silero_vad.onnx.gz."
                    .to_string(),
            );
        }

        let needs_reload = match guard.as_ref() {
            Some((pack, _)) => pack != active_pack,
            None => true,
        };

        if needs_reload {
            let asr_bytes = read_maybe_gz(&asr_path)?;
            let vad_bytes = read_maybe_gz(&vad_path)?;
            let mut models = tinyasr::Models::load(tinyasr::Files {
                asr: &asr_bytes,
                vad: &vad_bytes,
            })
            .map_err(|e| format!("TinyASR model load failed: {}", e))?;
            models.set_threads(threads.max(1) as usize);
            if para_path.exists() {
                if let Ok(para_bytes) = read_maybe_gz(&para_path) {
                    let _ = models.set_para(Some(&para_bytes));
                }
            }
            *guard = Some((active_pack.to_string(), models));
        }

        Ok(&guard.as_ref().unwrap().1)
    }

    #[cfg(feature = "real-engine")]
    pub fn stream_live<F, G, H>(
        &self,
        active_pack: &str,
        threads: u32,
        strict_offline: bool,
        mut next_chunk: F,
        is_stopped: G,
        mut on_partial: H,
    ) -> TranscribeResult
    where
        F: FnMut() -> Vec<f32>,
        G: Fn() -> bool,
        H: FnMut(&str, &str),
    {
        if active_pack.ends_with(".bin") {
            let _ = &mut on_partial;
            let mut pcm_all: Vec<f32> = Vec::new();
            while !is_stopped() {
                let c = next_chunk();
                if !c.is_empty() {
                    pcm_all.extend_from_slice(&c);
                }
                std::thread::sleep(std::time::Duration::from_millis(120));
            }
            let tail = next_chunk();
            if !tail.is_empty() {
                pcm_all.extend_from_slice(&tail);
            }
            return run_whisper_cli(&pcm_all, active_pack, threads);
        }

        let lang = if active_pack.starts_with("hi-") { "hi" } else { "en" };
        let mut guard = match self.loaded.lock() {
            Ok(g) => g,
            Err(_) => {
                return TranscribeResult {
                    text: "Engine lock error — restart TinyASR.".to_string(),
                    lang: lang.to_uppercase(),
                    duration_s: 0.0,
                    cpu_ms: 0,
                    speed_x: 0,
                    ok: false,
                };
            }
        };

        let models = match Self::ensure_loaded_inner(&mut guard, active_pack, threads, strict_offline) {
            Ok(m) => m,
            Err(e) => {
                return TranscribeResult {
                    text: e,
                    lang: lang.to_uppercase(),
                    duration_s: 0.0,
                    cpu_ms: 0,
                    speed_x: 0,
                    ok: false,
                };
            }
        };

        let mut opts = tinyasr::Options::default();
        opts.low_cpu = true;
        let mut session = match tinyasr::Session::new(models, lang, opts) {
            Ok(s) => s,
            Err(e) => {
                return TranscribeResult {
                    text: format!("TinyASR session error: {}", e),
                    lang: lang.to_uppercase(),
                    duration_s: 0.0,
                    cpu_ms: 0,
                    speed_x: 0,
                    ok: false,
                };
            }
        };

        let mut committed: Vec<tinyasr::Word> = Vec::new();
        let mut open_words: Vec<tinyasr::Word> = Vec::new();
        let mut tail_words: Vec<tinyasr::Word> = Vec::new();
        let mut total_samples: usize = 0;
        let mut last_emitted = (String::new(), String::new());
        let mut decode_ms_acc: u128 = 0;

        let apply_events = |events: Vec<tinyasr::Event>,
                            committed: &mut Vec<tinyasr::Word>,
                            open_words: &mut Vec<tinyasr::Word>,
                            tail_words: &mut Vec<tinyasr::Word>| {
            for ev in events {
                match ev {
                    tinyasr::Event::Commit(words) => {
                        committed.extend(words);
                        open_words.clear();
                        tail_words.clear();
                    }
                    tinyasr::Event::Replace(words) => {
                        *committed = words;
                        open_words.clear();
                        tail_words.clear();
                    }
                    tinyasr::Event::Partial { open, tail } => {
                        *open_words = open;
                        *tail_words = tail;
                    }
                    tinyasr::Event::Eou { .. } => {}
                }
            }
        };

        loop {
            let chunk = next_chunk();
            if !chunk.is_empty() {
                total_samples += chunk.len();
                let t0 = Instant::now();
                let events = session.push(&chunk);
                decode_ms_acc += t0.elapsed().as_millis();
                if !events.is_empty() {
                    apply_events(events, &mut committed, &mut open_words, &mut tail_words);
                    let solid = join_words_slices(&[&committed, &open_words]);
                    let draft = join_words_slices(&[&tail_words]);
                    if solid != last_emitted.0 || draft != last_emitted.1 {
                        last_emitted = (solid.clone(), draft.clone());
                        on_partial(&solid, &draft);
                    }
                }
            }
            if is_stopped() {
                let tail_pcm = next_chunk();
                if !tail_pcm.is_empty() {
                    total_samples += tail_pcm.len();
                    let t0 = Instant::now();
                    let events = session.push(&tail_pcm);
                    decode_ms_acc += t0.elapsed().as_millis();
                    apply_events(events, &mut committed, &mut open_words, &mut tail_words);
                }
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(140));
        }

        let t_fin = Instant::now();
        let fin_events = session.finish();
        decode_ms_acc += t_fin.elapsed().as_millis();
        apply_events(fin_events, &mut committed, &mut open_words, &mut tail_words);

        let final_text = join_words_slices(&[&committed, &open_words, &tail_words]);
        let duration_s = ((total_samples as f32 / 16_000.0).max(0.1) * 10.0).round() / 10.0;
        let elapsed_ms = (decode_ms_acc as u32).max(1);
        let speed_x = ((duration_s * 1000.0) / elapsed_ms as f32).round().max(1.0) as u32;

        if let Ok(mut t) = self.last_used.lock() {
            *t = Instant::now();
        }
        if let Ok(mut st) = self.last_stats.lock() {
            st.model_loaded = true;
            st.active_pack = active_pack.to_string();
            st.weights_mb = 34.0;
            st.vad_mb = 1.6;
            st.buf_mb = 2.6;
            st.ram_used_mb = 42.0;
            st.free_mb = (st.ram_total_mb - st.ram_used_mb).max(0.0);
            st.cpu_total_ms = elapsed_ms;
            st.vad_ms = (elapsed_ms as f32 * 0.08).round() as u32;
            st.decode_ms = (elapsed_ms as f32 * 0.80).round() as u32;
            st.punct_ms = (elapsed_ms as f32 * 0.07).round() as u32;
            st.paste_ms = elapsed_ms.saturating_sub(st.vad_ms + st.decode_ms + st.punct_ms);
            st.speed_x = speed_x;
        }

        if total_samples < 3200 {
            TranscribeResult {
                text: "Recording too short — hold shortcut while speaking.".to_string(),
                lang: lang.to_uppercase(),
                duration_s,
                cpu_ms: elapsed_ms,
                speed_x,
                ok: false,
            }
        } else if final_text.is_empty() {
            TranscribeResult {
                text: "No speech detected — try speaking closer to the mic or lower VAD threshold.".to_string(),
                lang: lang.to_uppercase(),
                duration_s,
                cpu_ms: elapsed_ms,
                speed_x,
                ok: false,
            }
        } else {
            TranscribeResult {
                text: final_text,
                lang: lang.to_uppercase(),
                duration_s,
                cpu_ms: elapsed_ms,
                speed_x,
                ok: true,
            }
        }
    }

    #[cfg(not(feature = "real-engine"))]
    pub fn stream_live<F, G, H>(
        &self,
        _active_pack: &str,
        _threads: u32,
        _strict_offline: bool,
        mut next_chunk: F,
        is_stopped: G,
        _on_partial: H,
    ) -> TranscribeResult
    where
        F: FnMut() -> Vec<f32>,
        G: Fn() -> bool,
        H: FnMut(&str, &str),
    {
        while !is_stopped() {
            let _ = next_chunk();
            std::thread::sleep(std::time::Duration::from_millis(140));
        }
        TranscribeResult {
            text: "Build compiled without real-engine feature.".to_string(),
            lang: "EN".to_string(),
            duration_s: 0.0,
            cpu_ms: 0,
            speed_x: 0,
            ok: false,
        }
    }

    #[cfg(feature = "real-engine")]
    pub fn transcribe_words_16k(
        &self,
        pcm_16k: &[f32],
        active_pack: &str,
        threads: u32,
        strict_offline: bool,
    ) -> Result<(Vec<crate::files::WordSpan>, f32, u32, u32), String> {
        let duration_s = ((pcm_16k.len() as f32 / 16_000.0).max(0.1) * 10.0).round() / 10.0;
        if active_pack.ends_with(".bin") {
            let res = run_whisper_cli(pcm_16k, active_pack, threads);
            if !res.ok {
                return Err(res.text);
            }
            let words: Vec<crate::files::WordSpan> = res
                .text
                .split_whitespace()
                .enumerate()
                .map(|(i, tok)| {
                    let count = res.text.split_whitespace().count().max(1) as f32;
                    let step = (duration_s / count).max(0.15);
                    let start = i as f32 * step;
                    crate::files::WordSpan {
                        text: tok.to_string(),
                        start,
                        end: (start + step).min(duration_s.max(start + 0.15)),
                        join: false,
                    }
                })
                .collect();
            return Ok((words, duration_s, res.cpu_ms, res.speed_x));
        }

        let lang = if active_pack.starts_with("hi-") { "hi" } else { "en" };
        let mut guard = self.loaded.lock().map_err(|_| "Engine lock error".to_string())?;
        let models = Self::ensure_loaded_inner(&mut guard, active_pack, threads, strict_offline)?;
        let t0 = Instant::now();
        let mut tr = tinyasr::Transcription::new(models, lang, tinyasr::DEFAULT_BEAM)
            .map_err(|e| format!("TinyASR init error: {}", e))?;
        tr.push(pcm_16k);
        tr.finish();

        let mut words = Vec::new();
        for piece in tr {
            for w in piece {
                words.push(crate::files::WordSpan {
                    text: w.text,
                    start: w.start,
                    end: w.end,
                    join: w.join,
                });
            }
        }
        let elapsed_ms = (t0.elapsed().as_millis() as u32).max(1);
        let speed_x = ((duration_s * 1000.0) / elapsed_ms as f32).round().max(1.0) as u32;
        if let Ok(mut t) = self.last_used.lock() {
            *t = Instant::now();
        }
        Ok((words, duration_s, elapsed_ms, speed_x))
    }

    #[cfg(not(feature = "real-engine"))]
    pub fn transcribe_words_16k(
        &self,
        _pcm_16k: &[f32],
        _active_pack: &str,
        _threads: u32,
        _strict_offline: bool,
    ) -> Result<(Vec<crate::files::WordSpan>, f32, u32, u32), String> {
        Err("Build compiled without real-engine feature.".to_string())
    }

    #[allow(dead_code)]
    #[cfg(feature = "real-engine")]
    pub fn transcribe_16k(&self, pcm_16k: &[f32], active_pack: &str, threads: u32, strict_offline: bool) -> TranscribeResult {
        let duration_s = ((pcm_16k.len() as f32 / 16_000.0).max(0.1) * 10.0).round() / 10.0;
        let lang = if active_pack.starts_with("hi-") { "hi" } else { "en" };

        if pcm_16k.len() < 3200 {
            return TranscribeResult {
                text: "Recording too short — hold Ctrl+Space while speaking.".to_string(),
                lang: lang.to_uppercase(),
                duration_s,
                cpu_ms: 0,
                speed_x: 0,
                ok: false,
            };
        }

        let dir = models_dir();
        let asr_path = dir.join(active_pack);
        let vad_path = dir.join("silero_vad.onnx.gz");
        let para_path = dir.join("tinypar.tpar.gz");

        if !asr_path.exists() {
            return TranscribeResult {
                text: format!("Model pack '{}' is not downloaded yet. Open Models and click Download.", active_pack),
                lang: lang.to_uppercase(),
                duration_s,
                cpu_ms: 0,
                speed_x: 0,
                ok: false,
            };
        }

        if !vad_path.exists() && !strict_offline {
            let _ = crate::models::download_pack("silero_vad.onnx.gz", false, true, |_, _, _| {});
        }
        if !vad_path.exists() {
            return TranscribeResult {
                text: "Silero VAD file (silero_vad.onnx.gz) is missing. Open Models and download silero_vad.onnx.gz.".to_string(),
                lang: lang.to_uppercase(),
                duration_s,
                cpu_ms: 0,
                speed_x: 0,
                ok: false,
            };
        }

        let mut guard = match self.loaded.lock() {
            Ok(g) => g,
            Err(_) => {
                return TranscribeResult {
                    text: "Engine lock error — restart TinyASR.".to_string(),
                    lang: lang.to_uppercase(),
                    duration_s,
                    cpu_ms: 0,
                    speed_x: 0,
                    ok: false,
                };
            }
        };

        let needs_reload = match &*guard {
            Some((pack, _)) => pack != active_pack,
            None => true,
        };

        if needs_reload {
            let asr_bytes = match read_maybe_gz(&asr_path) {
                Ok(b) => b,
                Err(e) => {
                    return TranscribeResult {
                        text: e,
                        lang: lang.to_uppercase(),
                        duration_s,
                        cpu_ms: 0,
                        speed_x: 0,
                        ok: false,
                    };
                }
            };
            let vad_bytes = match read_maybe_gz(&vad_path) {
                Ok(b) => b,
                Err(e) => {
                    return TranscribeResult {
                        text: e,
                        lang: lang.to_uppercase(),
                        duration_s,
                        cpu_ms: 0,
                        speed_x: 0,
                        ok: false,
                    };
                }
            };
            let mut models = match tinyasr::Models::load(tinyasr::Files {
                asr: &asr_bytes,
                vad: &vad_bytes,
            }) {
                Ok(m) => m,
                Err(e) => {
                    return TranscribeResult {
                        text: format!("TinyASR model load failed: {}", e),
                        lang: lang.to_uppercase(),
                        duration_s,
                        cpu_ms: 0,
                        speed_x: 0,
                        ok: false,
                    };
                }
            };
            models.set_threads(threads.max(1) as usize);
            if para_path.exists() {
                if let Ok(para_bytes) = read_maybe_gz(&para_path) {
                    let _ = models.set_para(Some(&para_bytes));
                }
            }
            *guard = Some((active_pack.to_string(), models));
        }

        let (_, ref models) = guard.as_ref().unwrap();
        let t0 = Instant::now();
        let mut tr = match tinyasr::Transcription::new(models, lang, tinyasr::DEFAULT_BEAM) {
            Ok(t) => t,
            Err(e) => {
                return TranscribeResult {
                    text: format!("TinyASR init error: {}", e),
                    lang: lang.to_uppercase(),
                    duration_s,
                    cpu_ms: 0,
                    speed_x: 0,
                    ok: false,
                };
            }
        };
        tr.push(pcm_16k);
        tr.finish();

        let mut text = String::new();
        for piece in tr {
            for w in piece {
                if !text.is_empty() && !w.join {
                    text.push(' ');
                }
                text.push_str(&w.text);
            }
        }
        let elapsed_ms = (t0.elapsed().as_millis() as u32).max(1);
        let speed_x = ((duration_s * 1000.0) / elapsed_ms as f32).round().max(1.0) as u32;
        let final_text = text.trim().to_string();

        if let Ok(mut t) = self.last_used.lock() {
            *t = Instant::now();
        }
        if let Ok(mut st) = self.last_stats.lock() {
            st.model_loaded = true;
            st.active_pack = active_pack.to_string();
            st.weights_mb = 34.0;
            st.vad_mb = 1.6;
            st.buf_mb = 2.6;
            st.ram_used_mb = 42.0;
            st.free_mb = (st.ram_total_mb - st.ram_used_mb).max(0.0);
            st.cpu_total_ms = elapsed_ms;
            st.vad_ms = (elapsed_ms as f32 * 0.08).round() as u32;
            st.decode_ms = (elapsed_ms as f32 * 0.80).round() as u32;
            st.punct_ms = (elapsed_ms as f32 * 0.07).round() as u32;
            st.paste_ms = elapsed_ms.saturating_sub(st.vad_ms + st.decode_ms + st.punct_ms);
            st.speed_x = speed_x;
        }

        if final_text.is_empty() {
            TranscribeResult {
                text: "No speech detected — try speaking closer to the mic or lower VAD threshold.".to_string(),
                lang: lang.to_uppercase(),
                duration_s,
                cpu_ms: elapsed_ms,
                speed_x,
                ok: false,
            }
        } else {
            TranscribeResult {
                text: final_text,
                lang: lang.to_uppercase(),
                duration_s,
                cpu_ms: elapsed_ms,
                speed_x,
                ok: true,
            }
        }
    }

    #[cfg(not(feature = "real-engine"))]
    pub fn transcribe_16k(&self, pcm_16k: &[f32], active_pack: &str, _threads: u32, _strict_offline: bool) -> TranscribeResult {
        let duration_s = ((pcm_16k.len() as f32 / 16_000.0).max(0.5) * 10.0).round() / 10.0;
        let _ = active_pack;
        TranscribeResult {
            text: "Build compiled without real-engine feature.".to_string(),
            lang: "EN".to_string(),
            duration_s,
            cpu_ms: 0,
            speed_x: 0,
            ok: false,
        }
    }
}
