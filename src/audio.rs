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
    pub mic_available: bool,
}

#[derive(Clone)]
pub struct AudioMonitor {
    state: Arc<Mutex<AudioLevelSnapshot>>,
    recording: Arc<AtomicBool>,
    captured_pcm: Arc<Mutex<Vec<f32>>>,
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

        let state = Arc::new(Mutex::new(AudioLevelSnapshot {
            rms_db: -60.0,
            peak_db: -60.0,
            level_01: 0.0,
            device_name,
            mic_available,
        }));
        let recording = Arc::new(AtomicBool::new(false));
        let captured_pcm = Arc::new(Mutex::new(Vec::<f32>::new()));
        let keep_alive = Arc::new(Mutex::new(None));

        if let Some(device) = default_device {
            if let Ok(supported) = device.default_input_config() {
                let sample_fmt = supported.sample_format();
                let config: cpal::StreamConfig = supported.into();
                let st_clone = state.clone();
                let rec_clone = recording.clone();
                let pcm_clone = captured_pcm.clone();
                let err_st = state.clone();

                let stream_res = match sample_fmt {
                    cpal::SampleFormat::F32 => device.build_input_stream(
                        &config,
                        move |data: &[f32], _| {
                            process_samples(data, &st_clone, &rec_clone, &pcm_clone);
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
                            process_samples(&f, &st_clone, &rec_clone, &pcm_clone);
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
            captured_pcm,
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
                mic_available: false,
            })
    }

    pub fn begin_capture(&self) {
        if let Ok(mut buf) = self.captured_pcm.lock() {
            buf.clear();
        }
        self.recording.store(true, Ordering::SeqCst);
    }

    pub fn end_capture(&self) -> Vec<f32> {
        self.recording.store(false, Ordering::SeqCst);
        self.captured_pcm
            .lock()
            .map(|mut buf| std::mem::take(&mut *buf))
            .unwrap_or_default()
    }
}

fn process_samples(
    samples: &[f32],
    state: &Arc<Mutex<AudioLevelSnapshot>>,
    recording: &Arc<AtomicBool>,
    pcm: &Arc<Mutex<Vec<f32>>>,
) {
    if samples.is_empty() {
        return;
    }
    let mut sum_sq = 0.0f32;
    let mut peak = 0.0f32;
    for &s in samples {
        let a = s.abs();
        if a > peak {
            peak = a;
        }
        sum_sq += s * s;
    }
    let rms = (sum_sq / samples.len() as f32).sqrt();
    let rms_db = if rms > 1e-6 {
        20.0 * rms.log10()
    } else {
        -60.0
    };
    let peak_db = if peak > 1e-6 {
        20.0 * peak.log10()
    } else {
        -60.0
    };
    let level_01 = ((rms_db + 55.0) / 55.0).clamp(0.0, 1.0);

    if let Ok(mut s) = state.lock() {
        s.rms_db = rms_db;
        s.peak_db = peak_db.max(s.peak_db - 0.35);
        s.level_01 = level_01;
        s.mic_available = true;
    }

    if recording.load(Ordering::Relaxed) {
        if let Ok(mut buf) = pcm.lock() {
            if buf.len() < 16_000 * 120 {
                buf.extend_from_slice(samples);
            }
        }
    }
}
