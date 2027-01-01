use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use murmur_core::asr::AsrEngine;
use murmur_core::audio::{waveform_bars, Resampler};
use serde::Serialize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DictationTarget {
    Global,
    Notes,
    Welcome,
}

#[derive(Debug, Clone, Serialize)]
pub struct OverlayPayload {
    pub state: String, // "idle" | "listening" | "hands_free" | "processing" | "inserted" | "cancelled" | "error"
    pub text: String,
    pub bars: Vec<f32>,
    pub hint: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct NotesLivePayload {
    pub active: bool,
    pub phase: String, // "idle" | "listening" | "processing"
    pub live_text: String,
    pub committed_delta: Option<String>,
    pub final_text: Option<String>,
    pub bars: Vec<f32>,
    pub error: Option<String>,
}

pub fn list_input_devices() -> Vec<String> {
    let host = cpal::default_host();
    let mut names = Vec::new();
    if let Ok(devices) = host.input_devices() {
        for dev in devices {
            if let Ok(name) = dev.name() {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
    }
    names
}

fn find_input_device(preferred: Option<&str>) -> Result<cpal::Device, String> {
    let host = cpal::default_host();
    if let Some(pref) = preferred {
        if !pref.trim().is_empty() {
            if let Ok(devices) = host.input_devices() {
                for dev in devices {
                    if dev.name().ok().as_deref() == Some(pref) {
                        return Ok(dev);
                    }
                }
            }
        }
    }
    host.default_input_device()
        .ok_or_else(|| "No microphone detected".to_string())
}

pub struct MicTestHandle {
    running: Arc<AtomicBool>,
}

impl MicTestHandle {
    pub fn stop(&self) {
        self.running.store(false, Ordering::SeqCst);
    }
}

impl Drop for MicTestHandle {
    fn drop(&mut self) {
        self.running.store(false, Ordering::SeqCst);
    }
}

/// Lightweight live microphone level meter for Settings and Welcome Step 1.
/// Emits normalized 0.0..=1.0 RMS values roughly every 55 ms.
pub fn start_mic_test(
    mic_name: Option<String>,
    on_level: impl Fn(f32) + Send + 'static,
) -> Result<MicTestHandle, String> {
    let device = find_input_device(mic_name.as_deref())?;
    let supported_cfg = device
        .default_input_config()
        .map_err(|e| format!("Failed to read microphone config: {e}"))?;
    let sample_format = supported_cfg.sample_format();
    let stream_cfg: cpal::StreamConfig = supported_cfg.into();

    let running = Arc::new(AtomicBool::new(true));
    let running_thread = running.clone();

    thread::spawn(move || {
        let (tx, rx): (Sender<Vec<f32>>, Receiver<Vec<f32>>) = mpsc::channel();
        let running_cb = running_thread.clone();
        let err_fn = |err| eprintln!("mic test stream error: {err}");

        let stream_res = match sample_format {
            cpal::SampleFormat::F32 => {
                let tx = tx.clone();
                device.build_input_stream(
                    &stream_cfg,
                    move |data: &[f32], _| {
                        if running_cb.load(Ordering::Relaxed) {
                            let _ = tx.send(data.to_vec());
                        }
                    },
                    err_fn,
                    None,
                )
            }
            cpal::SampleFormat::I16 => {
                let tx = tx.clone();
                device.build_input_stream(
                    &stream_cfg,
                    move |data: &[i16], _| {
                        if running_cb.load(Ordering::Relaxed) {
                            let v: Vec<f32> = data.iter().map(|&s| s as f32 / 32768.0).collect();
                            let _ = tx.send(v);
                        }
                    },
                    err_fn,
                    None,
                )
            }
            cpal::SampleFormat::U16 => {
                let tx = tx.clone();
                device.build_input_stream(
                    &stream_cfg,
                    move |data: &[u16], _| {
                        if running_cb.load(Ordering::Relaxed) {
                            let v: Vec<f32> =
                                data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0).collect();
                            let _ = tx.send(v);
                        }
                    },
                    err_fn,
                    None,
                )
            }
            _ => return,
        };

        let Ok(stream) = stream_res else {
            return;
        };
        if stream.play().is_err() {
            return;
        }

        let mut last_emit = Instant::now();
        let mut peak_rms: f32 = 0.0;

        while running_thread.load(Ordering::Relaxed) {
            let mut got = false;
            while let Ok(chunk) = rx.try_recv() {
                got = true;
                if !chunk.is_empty() {
                    let sum_sq: f32 = chunk.iter().map(|&s| s * s).sum();
                    let rms = (sum_sq / chunk.len() as f32).sqrt();
                    if rms > peak_rms {
                        peak_rms = rms;
                    }
                }
            }
            if last_emit.elapsed() >= Duration::from_millis(55) {
                // Boost normal speech RMS (~0.02-0.18) nicely into 0.0..=1.0
                let normalized = (peak_rms * 5.2).powf(0.75).clamp(0.0, 1.0);
                on_level(normalized);
                peak_rms = 0.0;
                last_emit = Instant::now();
            }
            if !got {
                thread::sleep(Duration::from_millis(18));
            }
        }
        drop(stream);
        on_level(0.0);
    });

    Ok(MicTestHandle { running })
}

enum ControlMsg {
    Finish,
    Cancel,
}

pub struct ActiveSession {
    ctrl_tx: Sender<ControlMsg>,
    pub target: DictationTarget,
    pub hands_free: bool,
}

impl ActiveSession {
    pub fn finish(&self) {
        let _ = self.ctrl_tx.send(ControlMsg::Finish);
    }
    pub fn cancel(&self) {
        let _ = self.ctrl_tx.send(ControlMsg::Cancel);
    }
}

pub struct DictationCallbacks {
    pub on_overlay: Box<dyn Fn(OverlayPayload) + Send + 'static>,
    pub on_notes_live: Box<dyn Fn(NotesLivePayload) + Send + 'static>,
    pub on_complete: Box<dyn Fn(DictationTarget, String, u64) + Send + 'static>,
    pub on_cancelled: Box<dyn Fn(DictationTarget) + Send + 'static>,
    pub on_error: Box<dyn Fn(DictationTarget, String) + Send + 'static>,
}

/// Starts a background mic capture + streaming TinyASR session.
pub fn start_session(
    engine: Arc<AsrEngine>,
    mic_name: Option<String>,
    custom_names: Vec<String>,
    target: DictationTarget,
    hands_free: bool,
    callbacks: DictationCallbacks,
) -> Result<ActiveSession, String> {
    let device = find_input_device(mic_name.as_deref())?;
    let supported_cfg = device
        .default_input_config()
        .map_err(|e| format!("Failed to read microphone config: {e}"))?;
    let sample_rate = supported_cfg.sample_rate().0;
    let channels = supported_cfg.channels();
    let sample_format = supported_cfg.sample_format();
    let stream_cfg: cpal::StreamConfig = supported_cfg.into();

    let (audio_tx, audio_rx): (Sender<Vec<f32>>, Receiver<Vec<f32>>) = mpsc::channel();
    let (ctrl_tx, ctrl_rx): (Sender<ControlMsg>, Receiver<ControlMsg>) = mpsc::channel();
    let running = Arc::new(AtomicBool::new(true));
    let running_clone = running.clone();

    thread::spawn(move || {
        let started_at = Instant::now();
        let preserve_paragraphs = matches!(target, DictationTarget::Notes | DictationTarget::Welcome);

        let mut live_session = match engine.new_session(&custom_names, preserve_paragraphs) {
            Ok(s) => s,
            Err(e) => {
                (callbacks.on_error)(target, e);
                return;
            }
        };

        let err_fn = |err| eprintln!("cpal input stream error: {err}");
        let stream_res = match sample_format {
            cpal::SampleFormat::F32 => {
                let tx = audio_tx.clone();
                let run = running_clone.clone();
                device.build_input_stream(
                    &stream_cfg,
                    move |data: &[f32], _| {
                        if run.load(Ordering::Relaxed) {
                            let _ = tx.send(data.to_vec());
                        }
                    },
                    err_fn,
                    None,
                )
            }
            cpal::SampleFormat::I16 => {
                let tx = audio_tx.clone();
                let run = running_clone.clone();
                device.build_input_stream(
                    &stream_cfg,
                    move |data: &[i16], _| {
                        if run.load(Ordering::Relaxed) {
                            let v: Vec<f32> = data.iter().map(|&s| s as f32 / 32768.0).collect();
                            let _ = tx.send(v);
                        }
                    },
                    err_fn,
                    None,
                )
            }
            cpal::SampleFormat::U16 => {
                let tx = audio_tx.clone();
                let run = running_clone.clone();
                device.build_input_stream(
                    &stream_cfg,
                    move |data: &[u16], _| {
                        if run.load(Ordering::Relaxed) {
                            let v: Vec<f32> =
                                data.iter().map(|&s| (s as f32 - 32768.0) / 32768.0).collect();
                            let _ = tx.send(v);
                        }
                    },
                    err_fn,
                    None,
                )
            }
            other => {
                (callbacks.on_error)(target, format!("Unsupported audio sample format: {other:?}"));
                return;
            }
        };

        let stream = match stream_res {
            Ok(s) => s,
            Err(e) => {
                (callbacks.on_error)(target, format!("Could not open microphone: {e}"));
                return;
            }
        };
        if let Err(e) = stream.play() {
            (callbacks.on_error)(target, format!("Could not start microphone: {e}"));
            return;
        }

        let state_label = if hands_free { "hands_free" } else { "listening" };
        let hint = if hands_free {
            "Tap key or Stop to finish · Esc to cancel"
        } else {
            "Release to type · Esc to cancel"
        };

        if target == DictationTarget::Global {
            (callbacks.on_overlay)(OverlayPayload {
                state: state_label.to_string(),
                text: String::new(),
                bars: vec![0.12; 8],
                hint: hint.to_string(),
            });
        } else {
            (callbacks.on_notes_live)(NotesLivePayload {
                active: true,
                phase: "listening".to_string(),
                live_text: String::new(),
                committed_delta: None,
                final_text: None,
                bars: vec![0.12; 8],
                error: None,
            });
        }

        let mut resampler = Resampler::new(sample_rate, channels);
        let mut pcm_16k: Vec<f32> = Vec::with_capacity(4096);
        let mut latest_text = String::new();
        let mut cancelled = false;
        let mut last_ui_emit = Instant::now();

        loop {
            match ctrl_rx.try_recv() {
                Ok(ControlMsg::Finish) => break,
                Ok(ControlMsg::Cancel) => {
                    cancelled = true;
                    break;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    cancelled = true;
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }

            let mut received_any = false;
            while let Ok(chunk) = audio_rx.try_recv() {
                resampler.process(&chunk, &mut pcm_16k);
                received_any = true;
            }

            if !pcm_16k.is_empty() {
                let bars = waveform_bars(&pcm_16k, 8);
                let update = live_session.push(&pcm_16k);
                pcm_16k.clear();

                let mut committed_delta = None;
                if let Some(u) = update {
                    latest_text = u.live_text;
                    committed_delta = u.committed_delta;
                }

                if last_ui_emit.elapsed() >= Duration::from_millis(35) || committed_delta.is_some() {
                    last_ui_emit = Instant::now();
                    if target == DictationTarget::Global {
                        (callbacks.on_overlay)(OverlayPayload {
                            state: state_label.to_string(),
                            text: latest_text.clone(),
                            bars,
                            hint: hint.to_string(),
                        });
                    } else {
                        (callbacks.on_notes_live)(NotesLivePayload {
                            active: true,
                            phase: "listening".to_string(),
                            live_text: latest_text.clone(),
                            committed_delta,
                            final_text: None,
                            bars,
                            error: None,
                        });
                    }
                }
            } else if !received_any {
                thread::sleep(Duration::from_millis(15));
            }
        }

        // Stop mic capture immediately
        running.store(false, Ordering::SeqCst);
        drop(stream);

        if cancelled {
            if matches!(target, DictationTarget::Notes | DictationTarget::Welcome) {
                (callbacks.on_notes_live)(NotesLivePayload {
                    active: false,
                    phase: "idle".to_string(),
                    live_text: String::new(),
                    committed_delta: None,
                    final_text: None,
                    bars: vec![0.0; 8],
                    error: None,
                });
            }
            (callbacks.on_cancelled)(target);
            return;
        }

        // Drain any trailing audio already queued
        while let Ok(chunk) = audio_rx.try_recv() {
            resampler.process(&chunk, &mut pcm_16k);
        }
        if !pcm_16k.is_empty() {
            let _ = live_session.push(&pcm_16k);
            pcm_16k.clear();
        }

        if target == DictationTarget::Global {
            (callbacks.on_overlay)(OverlayPayload {
                state: "processing".to_string(),
                text: "Transcribing…".to_string(),
                bars: vec![0.0; 8],
                hint: "Adding punctuation · Esc to cancel".to_string(),
            });
        } else {
            (callbacks.on_notes_live)(NotesLivePayload {
                active: true,
                phase: "processing".to_string(),
                live_text: latest_text.clone(),
                committed_delta: None,
                final_text: None,
                bars: vec![0.0; 8],
                error: None,
            });
        }

        let final_text = live_session.finish();
        let duration_ms = started_at.elapsed().as_millis() as u64;

        if matches!(target, DictationTarget::Notes | DictationTarget::Welcome) {
            (callbacks.on_notes_live)(NotesLivePayload {
                active: false,
                phase: "idle".to_string(),
                live_text: String::new(),
                committed_delta: None,
                final_text: Some(final_text.clone()),
                bars: vec![0.0; 8],
                error: None,
            });
        }

        (callbacks.on_complete)(target, final_text, duration_ms);
    });

    Ok(ActiveSession {
        ctrl_tx,
        target,
        hands_free,
    })
}
