use serde::{Deserialize, Serialize};
use std::f64::consts::PI;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

pub const EQ_BAND_COUNT: usize = 10;
pub const EQ_BAND_FREQS: [f32; EQ_BAND_COUNT] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MuseicEqConfig {
    pub enabled: bool,
    pub preset: String,
    pub bands_db: [f32; EQ_BAND_COUNT],
    pub preamp_db: f32,
    pub spatializer: f32,
    pub bass_boost: f32,
    pub clarity: f32,
}

impl Default for MuseicEqConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: "Flat".to_string(),
            bands_db: [0.0; EQ_BAND_COUNT],
            preamp_db: 0.0,
            spatializer: 0.0,
            bass_boost: 0.0,
            clarity: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct BiquadCoeffs {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
}

impl BiquadCoeffs {
    fn bypass() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
        }
    }

    fn peaking(freq: f64, sample_rate: f64, q: f64, gain_db: f64) -> Self {
        if gain_db.abs() < 0.05 || freq >= sample_rate * 0.48 {
            return Self::bypass();
        }
        let a = 10.0f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    fn low_shelf(freq: f64, sample_rate: f64, gain_db: f64) -> Self {
        if gain_db.abs() < 0.05 || freq >= sample_rate * 0.48 {
            return Self::bypass();
        }
        let a = 10.0f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sample_rate;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / 2.0 * ((a + 1.0 / a) * (1.0 / 0.9 - 1.0) + 2.0).max(0.01).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let b0 = a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = 2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = -2.0 * ((a - 1.0) + (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    fn high_shelf(freq: f64, sample_rate: f64, gain_db: f64) -> Self {
        if gain_db.abs() < 0.05 || freq >= sample_rate * 0.48 {
            return Self::bypass();
        }
        let a = 10.0f64.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sample_rate;
        let cos_w0 = w0.cos();
        let sin_w0 = w0.sin();
        let alpha = sin_w0 / 2.0 * ((a + 1.0 / a) * (1.0 / 0.9 - 1.0) + 2.0).max(0.01).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let b0 = a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha);
        let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0);
        let b2 = a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha);
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cos_w0);
        let a2 = (a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }

    fn high_pass(freq: f64, sample_rate: f64, q: f64) -> Self {
        let w0 = 2.0 * PI * freq / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let b0 = (1.0 + cos_w0) / 2.0;
        let b1 = -(1.0 + cos_w0);
        let b2 = (1.0 + cos_w0) / 2.0;
        let a0 = 1.0 + alpha;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha;
        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct BiquadState {
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl BiquadState {
    #[inline]
    fn process(&mut self, c: &BiquadCoeffs, x: f64) -> f64 {
        let y = c.b0 * x + c.b1 * self.x1 + c.b2 * self.x2 - c.a1 * self.y1 - c.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = if y.is_finite() && y.abs() >= 1e-18 {
            y
        } else {
            0.0
        };
        self.y1
    }
}

pub struct EqAudioProcessor {
    last_revision: u64,
    last_sample_rate: u32,
    config: MuseicEqConfig,
    preamp_gain: f64,
    band_coeffs: [BiquadCoeffs; EQ_BAND_COUNT],
    band_active: [bool; EQ_BAND_COUNT],
    bass_shelf: BiquadCoeffs,
    clarity_shelf: BiquadCoeffs,
    side_hpf: BiquadCoeffs,
    states_l: [BiquadState; EQ_BAND_COUNT + 2],
    states_r: [BiquadState; EQ_BAND_COUNT + 2],
    side_hpf_state: BiquadState,
}

impl EqAudioProcessor {
    pub fn new() -> Self {
        Self {
            last_revision: 0,
            last_sample_rate: 0,
            config: MuseicEqConfig::default(),
            preamp_gain: 1.0,
            band_coeffs: [BiquadCoeffs::bypass(); EQ_BAND_COUNT],
            band_active: [false; EQ_BAND_COUNT],
            bass_shelf: BiquadCoeffs::bypass(),
            clarity_shelf: BiquadCoeffs::bypass(),
            side_hpf: BiquadCoeffs::bypass(),
            states_l: [BiquadState::default(); EQ_BAND_COUNT + 2],
            states_r: [BiquadState::default(); EQ_BAND_COUNT + 2],
            side_hpf_state: BiquadState::default(),
        }
    }

    pub fn reset(&mut self) {
        self.states_l = [BiquadState::default(); EQ_BAND_COUNT + 2];
        self.states_r = [BiquadState::default(); EQ_BAND_COUNT + 2];
        self.side_hpf_state = BiquadState::default();
    }

    fn rebuild_filters(&mut self, sample_rate: u32) {
        let sr = f64::from(sample_rate.max(8000));
        self.last_sample_rate = sample_rate;
        self.preamp_gain = 10.0f64.powf(f64::from(self.config.preamp_db.clamp(-12.0, 6.0)) / 20.0);

        for i in 0..EQ_BAND_COUNT {
            let g = f64::from(self.config.bands_db[i].clamp(-12.0, 12.0));
            let freq = f64::from(EQ_BAND_FREQS[i]);
            let active = g.abs() >= 0.05 && freq < sr * 0.48;
            if !active && self.band_active[i] {
                self.states_l[i] = BiquadState::default();
                self.states_r[i] = BiquadState::default();
            }
            self.band_active[i] = active;
            self.band_coeffs[i] = match i {
                0 => BiquadCoeffs::low_shelf(freq, sr, g),
                9 => BiquadCoeffs::high_shelf(freq, sr, g),
                _ => BiquadCoeffs::peaking(freq, sr, 1.41, g),
            };
        }

        let bass_db = f64::from(self.config.bass_boost.clamp(0.0, 1.0)) * 6.0;
        self.bass_shelf = BiquadCoeffs::low_shelf(85.0, sr, bass_db);

        let clarity_db = f64::from(self.config.clarity.clamp(0.0, 1.0)) * 4.5;
        self.clarity_shelf = BiquadCoeffs::high_shelf(3500.0, sr, clarity_db);

        self.side_hpf = BiquadCoeffs::high_pass(120.0, sr, 0.707);
    }

    #[inline]
    pub fn process_stereo(
        &mut self,
        engine: &SharedEqEngine,
        sample_rate: u32,
        in_l: f32,
        in_r: f32,
    ) -> (f32, f32) {
        if !engine.enabled.load(Ordering::Relaxed) {
            return (in_l, in_r);
        }

        let rev = engine.revision.load(Ordering::Relaxed);
        if rev != self.last_revision || sample_rate != self.last_sample_rate {
            if let Ok(cfg) = engine.config.try_lock() {
                self.config = cfg.clone();
                self.last_revision = rev;
                self.rebuild_filters(sample_rate);
            } else if self.last_sample_rate == 0 {
                self.rebuild_filters(sample_rate);
            }
        }

        let mut l = f64::from(in_l) * self.preamp_gain;
        let mut r = f64::from(in_r) * self.preamp_gain;

        for i in 0..EQ_BAND_COUNT {
            if !self.band_active[i] {
                continue;
            }
            let c = &self.band_coeffs[i];
            l = self.states_l[i].process(c, l);
            r = self.states_r[i].process(c, r);
        }

        if self.config.bass_boost > 0.01 {
            l = self.states_l[EQ_BAND_COUNT].process(&self.bass_shelf, l);
            r = self.states_r[EQ_BAND_COUNT].process(&self.bass_shelf, r);
        }

        if self.config.clarity > 0.01 {
            l = self.states_l[EQ_BAND_COUNT + 1].process(&self.clarity_shelf, l);
            r = self.states_r[EQ_BAND_COUNT + 1].process(&self.clarity_shelf, r);
        }

        let spat = f64::from(self.config.spatializer.clamp(0.0, 1.0));
        if spat > 0.01 {
            let mid = 0.5 * (l + r);
            let side = 0.5 * (l - r);
            let side_hp = self.side_hpf_state.process(&self.side_hpf, side);
            let side_low = side - side_hp;
            let width = 1.0 + spat * 0.85;
            let wide_side = side_low + side_hp * width;
            l = mid + wide_side;
            r = mid - wide_side;
        }

        (soft_limit(l as f32), soft_limit(r as f32))
    }
}

#[inline]
fn soft_limit(x: f32) -> f32 {
    let ax = x.abs();
    if ax <= 0.985 {
        x
    } else {
        let excess = ax - 0.985;
        let limited = 0.985 + 0.015 * (excess / 0.015).tanh();
        x.signum() * limited
    }
}

pub struct SharedEqEngine {
    enabled: AtomicBool,
    revision: AtomicU64,
    config: Mutex<MuseicEqConfig>,
}

impl SharedEqEngine {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            enabled: AtomicBool::new(false),
            revision: AtomicU64::new(1),
            config: Mutex::new(MuseicEqConfig::default()),
        })
    }

    pub fn set_config(&self, cfg: MuseicEqConfig) {
        self.enabled.store(cfg.enabled, Ordering::SeqCst);
        if let Ok(mut guard) = self.config.lock() {
            *guard = cfg;
        }
        self.revision.fetch_add(1, Ordering::SeqCst);
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    pub fn config(&self) -> MuseicEqConfig {
        self.config.lock().map(|g| g.clone()).unwrap_or_default()
    }
}
