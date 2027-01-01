/// Target sample rate required by TinyASR (16 kHz mono f32 in [-1.0, 1.0]).
pub const TARGET_SAMPLE_RATE: u32 = 16_000;

/// Streaming linear resampler that downmixes multi-channel interleaved PCM to 16 kHz mono f32.
pub struct Resampler {
    in_rate: u32,
    channels: usize,
    phase: f64,
    last_sample: f32,
    has_last: bool,
}

impl Resampler {
    pub fn new(in_rate: u32, channels: u16) -> Self {
        Self {
            in_rate: in_rate.max(1),
            channels: (channels as usize).max(1),
            phase: 0.0,
            last_sample: 0.0,
            has_last: false,
        }
    }

    /// Push interleaved f32 samples and append resampled 16 kHz mono samples into `out`.
    pub fn process(&mut self, interleaved: &[f32], out: &mut Vec<f32>) {
        if interleaved.is_empty() {
            return;
        }
        let frames = interleaved.len() / self.channels;
        if frames == 0 {
            return;
        }

        // Fast path: already 16 kHz mono
        if self.in_rate == TARGET_SAMPLE_RATE && self.channels == 1 {
            out.extend_from_slice(interleaved);
            return;
        }

        // Mix down to mono first
        let mut mono = Vec::with_capacity(frames);
        let inv_ch = 1.0 / (self.channels as f32);
        for f in 0..frames {
            let base = f * self.channels;
            let mut sum = 0.0f32;
            for c in 0..self.channels {
                sum += interleaved[base + c];
            }
            mono.push((sum * inv_ch).clamp(-1.0, 1.0));
        }

        if self.in_rate == TARGET_SAMPLE_RATE {
            out.extend_from_slice(&mono);
            return;
        }

        let step = (self.in_rate as f64) / (TARGET_SAMPLE_RATE as f64);
        let mut pos = self.phase;

        while pos < (mono.len() as f64) {
            let idx = pos.floor() as isize;
            let frac = (pos - (idx as f64)) as f32;
            let s0 = if idx < 0 {
                if self.has_last { self.last_sample } else { mono[0] }
            } else {
                mono[idx as usize]
            };
            let s1 = if (idx + 1) as usize >= mono.len() {
                mono[mono.len() - 1]
            } else if idx + 1 < 0 {
                mono[0]
            } else {
                mono[(idx + 1) as usize]
            };
            out.push(s0 + (s1 - s0) * frac);
            pos += step;
        }

        self.phase = pos - (mono.len() as f64);
        self.last_sample = *mono.last().unwrap_or(&0.0);
        self.has_last = true;
    }
}

/// Computes normalized RMS audio level in [0.0, 1.0] for UI meters.
pub fn rms_level(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let sum_sq: f32 = samples.iter().map(|s| s * s).sum();
    let rms = (sum_sq / (samples.len() as f32)).sqrt();
    // Boost speech-range RMS (~0.01..0.25) smoothly into 0.0..1.0
    (rms * 5.5).clamp(0.0, 1.0)
}

/// Computes `bars` visual waveform levels in [0.0, 1.0] from a chunk of audio.
pub fn waveform_bars(samples: &[f32], bars: usize) -> Vec<f32> {
    if bars == 0 {
        return Vec::new();
    }
    if samples.is_empty() {
        return vec![0.0; bars];
    }
    let chunk_len = (samples.len() / bars).max(1);
    let mut out = Vec::with_capacity(bars);
    for i in 0..bars {
        let start = (i * chunk_len).min(samples.len());
        let end = ((i + 1) * chunk_len).min(samples.len());
        if start >= end {
            out.push(0.0);
        } else {
            out.push(rms_level(&samples[start..end]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resamples_48k_stereo_to_16k_mono() {
        let mut r = Resampler::new(48_000, 2);
        // 4800 frames = 0.1s at 48 kHz -> should yield ~1600 samples at 16 kHz
        let mut input = Vec::with_capacity(4800 * 2);
        for _ in 0..4800 {
            input.push(0.5);
            input.push(0.5);
        }
        let mut out = Vec::new();
        r.process(&input, &mut out);
        assert!((out.len() as isize - 1600).abs() <= 2, "got {}", out.len());
        assert!((out[100] - 0.5).abs() < 1e-4);
    }

    #[test]
    fn computes_rms_and_bars() {
        let silence = vec![0.0f32; 1600];
        assert_eq!(rms_level(&silence), 0.0);
        let speech = vec![0.1f32; 1600];
        assert!(rms_level(&speech) > 0.4);
        let bars = waveform_bars(&speech, 12);
        assert_eq!(bars.len(), 12);
        assert!(bars.iter().all(|&b| b > 0.4));
    }
}
