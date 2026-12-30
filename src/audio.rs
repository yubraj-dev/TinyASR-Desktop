use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use serde::Serialize;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};

#[derive(Debug, Clone, Serialize)]
pub struct AudioLevelSnapshot {
    pub rms_db: f32,
    pub peak_db: f32,
    pub level_01: f32,
    pub device_name: String,
    pub sample_rate: u32,
    pub channels: u16,
    pub mic_available: bool,
}

#[derive(Clone)]
pub struct AudioMonitor {
    state: Arc<Mutex<AudioLevelSnapshot>>,
    recording: Arc<AtomicBool>,
    captured_mono: Arc<Mutex<Vec<f32>>>,
    native_rate: u32,
    _keep_alive: Arc<Mutex<Option<StreamHolder>>>,
}

struct StreamHolder {
    _stream: cpal::Stream,
}

unsafe impl Send for StreamHolder {}

impl AudioMonitor {
    pub fn start() -> Self {
        let host = cpal::default_host();
        let default_device = host.default_input_device();
        let device_name = default_device
            .as_ref()
            .and_then(|d| d.name().ok())
            .unwrap_or_else(|| "No microphone detected".to_string());
        let mic_available = default_device.is_some();

        let mut native_rate = 16_000u32;
        let mut native_channels = 1u16;

        let state = Arc::new(Mutex::new(AudioLevelSnapshot {
            rms_db: -60.0,
            peak_db: -60.0,
            level_01: 0.0,
            device_name,
            sample_rate: native_rate,
            channels: native_channels,
            mic_available,
        }));
        let recording = Arc::new(AtomicBool::new(false));
        let captured_mono = Arc::new(Mutex::new(Vec::<f32>::new()));
        let keep_alive = Arc::new(Mutex::new(None));

        if let Some(device) = default_device {
            if let Ok(supported) = device.default_input_config() {
                let sample_fmt = supported.sample_format();
                let config: cpal::StreamConfig = supported.into();
                native_rate = config.sample_rate.0;
                native_channels = config.channels;

                if let Ok(mut s) = state.lock() {
                    s.sample_rate = native_rate;
                    s.channels = native_channels;
                }

                let st_clone = state.clone();
                let rec_clone = recording.clone();
                let pcm_clone = captured_mono.clone();
                let err_st = state.clone();
                let ch = native_channels.max(1) as usize;

                let stream_res = match sample_fmt {
                    cpal::SampleFormat::F32 => device.build_input_stream(
                        &config,
                        move |data: &[f32], _| {
                            process_interleaved(data, ch, &st_clone, &rec_clone, &pcm_clone);
                        },
                        move |_| {
                            if let Ok(mut s) = err_st.lock() {
                                s.mic_available = false;
                            }
                        },
                        None,
                    ),
                    cpal::SampleFormat::I16 => device.build_input_stream(
                        &config,
                        move |data: &[i16], _| {
                            let f: Vec<f32> = data.iter().map(|&s| s as f32 / 32768.0).collect();
                            process_interleaved(&f, ch, &st_clone, &rec_clone, &pcm_clone);
                        },
                        move |_| {
                            if let Ok(mut s) = err_st.lock() {
                                s.mic_available = false;
                            }
                        },
                        None,
                    ),
                    _ => Err(cpal::BuildStreamError::StreamConfigNotSupported),
                };

                if let Ok(stream) = stream_res {
                    let _ = stream.play();
                    if let Ok(mut ka) = keep_alive.lock() {
                        *ka = Some(StreamHolder { _stream: stream });
                    }
                }
            }
        }

        Self {
            state,
            recording,
            captured_mono,
            native_rate,
            _keep_alive: keep_alive,
        }
    }

    pub fn list_devices() -> Vec<String> {
        let host = cpal::default_host();
        let mut names = Vec::new();
        if let Ok(devices) = host.input_devices() {
            for d in devices {
                if let Ok(name) = d.name() {
                    names.push(name);
                }
            }
        }
        if names.is_empty() {
            names.push("No microphone detected".to_string());
        }
        names
    }

    pub fn snapshot(&self) -> AudioLevelSnapshot {
        self.state
            .lock()
            .map(|s| s.clone())
            .unwrap_or(AudioLevelSnapshot {
                rms_db: -60.0,
                peak_db: -60.0,
                level_01: 0.0,
                device_name: "Unknown".to_string(),
                sample_rate: 16_000,
                channels: 1,
                mic_available: false,
            })
    }

    pub fn begin_capture(&self) {
        if let Ok(mut buf) = self.captured_mono.lock() {
            buf.clear();
        }
        self.recording.store(true, Ordering::SeqCst);
    }

    pub fn end_capture_16k(&self) -> Vec<f32> {
        self.recording.store(false, Ordering::SeqCst);
        let raw_mono = self
            .captured_mono
            .lock()
            .map(|mut buf| std::mem::take(&mut *buf))
            .unwrap_or_default();
        resample_linear(&raw_mono, self.native_rate, 16_000)
    }
}

fn process_interleaved(
    samples: &[f32],
    channels: usize,
    state: &Arc<Mutex<AudioLevelSnapshot>>,
    recording: &Arc<AtomicBool>,
    pcm_mono: &Arc<Mutex<Vec<f32>>>,
) {
    if samples.is_empty() {
        return;
    }
    let mut sum_sq = 0.0f32;
    let mut peak = 0.0f32;
    let is_rec = recording.load(Ordering::Relaxed);
    let mut mono_chunk = if is_rec {
        Vec::with_capacity(samples.len() / channels + 1)
    } else {
        Vec::new()
    };

    for frame in samples.chunks(channels) {
        let mut acc = 0.0f32;
        for &v in frame {
            acc += v;
        }
        let m = (acc / frame.len() as f32).clamp(-1.0, 1.0);
        let a = m.abs();
        if a > peak {
            peak = a;
        }
        sum_sq += m * m;
        if is_rec {
            mono_chunk.push(m);
        }
    }

    let n = (samples.len() / channels).max(1) as f32;
    let rms = (sum_sq / n).sqrt();
    let rms_db = if rms > 1e-6 { 20.0 * rms.log10() } else { -60.0 };
    let peak_db = if peak > 1e-6 { 20.0 * peak.log10() } else { -60.0 };
    let level_01 = ((rms_db + 55.0) / 55.0).clamp(0.0, 1.0);

    if let Ok(mut s) = state.lock() {
        s.rms_db = rms_db;
        s.peak_db = peak_db.max(s.peak_db - 0.35);
        s.level_01 = level_01;
        s.mic_available = true;
    }

    if is_rec && !mono_chunk.is_empty() {
        if let Ok(mut buf) = pcm_mono.lock() {
            if buf.len() < 96_000 * 120 {
                buf.extend_from_slice(&mono_chunk);
            }
        }
    }
}

pub fn resample_linear(input: &[f32], src_rate: u32, dst_rate: u32) -> Vec<f32> {
    if input.is_empty() || src_rate == 0 || src_rate == dst_rate {
        return input.to_vec();
    }
    let ratio = src_rate as f64 / dst_rate as f64;
    let out_len = ((input.len() as f64) / ratio).floor() as usize;
    let mut out = Vec::with_capacity(out_len);
    for i in 0..out_len {
        let pos = i as f64 * ratio;
        let idx = pos.floor() as usize;
        let frac = (pos - idx as f64) as f32;
        let s0 = input[idx];
        let s1 = input.get(idx + 1).copied().unwrap_or(s0);
        out.push(s0 + (s1 - s0) * frac);
    }
    out
}
