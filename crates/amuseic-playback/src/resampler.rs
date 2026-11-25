use std::f64::consts::PI;

pub const HALF_TAPS: usize = 16;
pub const TAPS: usize = HALF_TAPS * 2;
const PHASES: usize = 256;

struct PolyphaseTable {
    weights: Vec<[f32; TAPS]>,
}

impl PolyphaseTable {
    fn build(src_rate: u32, dst_rate: u32) -> Self {
        let ratio = (dst_rate.max(1) as f64) / (src_rate.max(1) as f64);
        let cutoff = if ratio < 1.0 { 0.95 * ratio } else { 0.96 };
        let mut weights = Vec::with_capacity(PHASES + 1);

        for p in 0..=PHASES {
            let frac = (p as f64) / (PHASES as f64);
            let mut raw = [0.0f64; TAPS];
            let mut sum = 0.0f64;

            for (k, slot) in raw.iter_mut().enumerate() {
                let rel = (k as i32) - (HALF_TAPS as i32) + 1;
                let x = (rel as f64) - frac;
                let u = (x + HALF_TAPS as f64) / (TAPS as f64);
                let win = if u <= 0.0 || u >= 1.0 {
                    0.0
                } else {
                    let a = 2.0 * PI * u;
                    0.35875 - 0.48829 * a.cos() + 0.14128 * (2.0 * a).cos()
                        - 0.01168 * (3.0 * a).cos()
                };
                let t = x * cutoff;
                let sinc = if t.abs() < 1e-12 {
                    1.0
                } else {
                    let pt = PI * t;
                    pt.sin() / pt
                };
                let val = sinc * win;
                *slot = val;
                sum += val;
            }

            let inv_sum = if sum.abs() > 1e-12 { 1.0 / sum } else { 1.0 };
            let mut row = [0.0f32; TAPS];
            for k in 0..TAPS {
                row[k] = (raw[k] * inv_sum) as f32;
            }
            weights.push(row);
        }

        Self { weights }
    }
}

#[inline]
pub fn downmix_frame_to_stereo(frame: &[f32]) -> (f32, f32) {
    match frame.len() {
        0 => (0.0, 0.0),
        1 => (frame[0], frame[0]),
        2 => (frame[0], frame[1]),
        6 => {
            // ITU-R BS.775 5.1 (FL, FR, FC, LFE, BL, BR) with headroom scaling.
            const C: f32 = std::f32::consts::FRAC_1_SQRT_2;
            const SCALE: f32 = 0.585_786_46;
            let l = (frame[0] + C * frame[2] + C * frame[4]) * SCALE;
            let r = (frame[1] + C * frame[2] + C * frame[5]) * SCALE;
            (l, r)
        }
        _ => (frame[0], frame[1]),
    }
}

pub struct StereoResampler {
    src_rate: u32,
    dst_rate: u32,
    table: Option<PolyphaseTable>,
    buf: Vec<f32>,
    pos: f64,
    primed: bool,
}

impl Default for StereoResampler {
    fn default() -> Self {
        Self::new()
    }
}

impl StereoResampler {
    pub fn new() -> Self {
        Self {
            src_rate: 0,
            dst_rate: 0,
            table: None,
            buf: Vec::new(),
            pos: 0.0,
            primed: false,
        }
    }

    pub fn reset(&mut self) {
        self.buf.clear();
        self.pos = 0.0;
        self.primed = false;
    }

    pub fn process_interleaved(
        &mut self,
        raw: &[f32],
        ch: usize,
        src_rate: u32,
        dst_rate: u32,
        out: &mut Vec<f32>,
    ) {
        out.clear();
        let ch = ch.max(1);
        let src_rate = src_rate.max(1);
        let dst_rate = dst_rate.max(1);
        let frames = raw.len() / ch;
        if frames == 0 {
            return;
        }

        if src_rate == dst_rate {
            if self.primed {
                self.reset();
            }
            if ch == 2 {
                out.extend_from_slice(&raw[..frames * 2]);
            } else {
                out.reserve(frames * 2);
                for frame in raw[..frames * ch].chunks_exact(ch) {
                    let (l, r) = downmix_frame_to_stereo(frame);
                    out.push(l);
                    out.push(r);
                }
            }
            return;
        }

        if self.src_rate != src_rate || self.dst_rate != dst_rate || self.table.is_none() {
            self.table = Some(PolyphaseTable::build(src_rate, dst_rate));
            self.src_rate = src_rate;
            self.dst_rate = dst_rate;
            self.reset();
        }

        if !self.primed {
            self.buf.clear();
            self.buf.resize(HALF_TAPS * 2, 0.0);
            self.pos = HALF_TAPS as f64;
            self.primed = true;
        }

        if ch == 2 {
            self.buf.extend_from_slice(&raw[..frames * 2]);
        } else {
            self.buf.reserve(frames * 2);
            for frame in raw[..frames * ch].chunks_exact(ch) {
                let (l, r) = downmix_frame_to_stereo(frame);
                self.buf.push(l);
                self.buf.push(r);
            }
        }

        self.convolve_available(out);
    }

    pub fn flush(&mut self, out: &mut Vec<f32>) {
        out.clear();
        if !self.primed || self.table.is_none() || self.src_rate == self.dst_rate {
            self.reset();
            return;
        }
        self.buf.resize(self.buf.len() + HALF_TAPS * 2, 0.0);
        self.convolve_available(out);
        self.reset();
    }

    fn convolve_available(&mut self, out: &mut Vec<f32>) {
        let Some(table) = self.table.as_ref() else {
            return;
        };
        let buf_frames = self.buf.len() / 2;
        let step = (self.src_rate as f64) / (self.dst_rate as f64);
        let est_out = ((buf_frames as f64) / step).ceil() as usize + 8;
        out.reserve(est_out * 2);

        while (self.pos.floor() as usize) + HALF_TAPS < buf_frames {
            let center = self.pos.floor() as usize;
            let frac = self.pos - (center as f64);
            let p_f = frac * (PHASES as f64);
            let p0 = (p_f as usize).min(PHASES - 1);
            let pf = (p_f - (p0 as f64)) as f32;
            let w0 = &table.weights[p0];
            let w1 = &table.weights[p0 + 1];

            let base_frame = center - (HALF_TAPS - 1);
            let mut l0 = 0.0f32;
            let mut r0 = 0.0f32;
            let mut l1 = 0.0f32;
            let mut r1 = 0.0f32;

            for k in 0..TAPS {
                let idx = (base_frame + k) * 2;
                let sl = self.buf[idx];
                let sr = self.buf[idx + 1];
                l0 += sl * w0[k];
                r0 += sr * w0[k];
                l1 += sl * w1[k];
                r1 += sr * w1[k];
            }

            out.push(l0 + (l1 - l0) * pf);
            out.push(r0 + (r1 - r0) * pf);
            self.pos += step;
        }

        let keep_from = (self.pos.floor() as usize).saturating_sub(HALF_TAPS - 1);
        if keep_from > 0 {
            self.buf.drain(..keep_from * 2);
            self.pos -= keep_from as f64;
        }
    }
}

pub fn resample_stereo_windowed_sinc(src: &[f32], src_rate: u32, dst_rate: u32) -> Vec<f32> {
    if src_rate == dst_rate || src.len() < 2 {
        return src.to_vec();
    }
    let src_frames = src.len() / 2;
    let dst_frames = ((src_frames as u64).saturating_mul(u64::from(dst_rate))
        / u64::from(src_rate.max(1))) as usize;
    if dst_frames == 0 {
        return Vec::new();
    }

    let table = PolyphaseTable::build(src_rate, dst_rate);
    let step = (src_rate as f64) / (dst_rate as f64);
    let max_idx = (src_frames - 1) as isize;
    let mut out = Vec::with_capacity(dst_frames * 2);
    let mut pos = 0.0f64;

    for _ in 0..dst_frames {
        let center = pos.floor() as isize;
        let frac = pos - (center as f64);
        let p_f = frac * (PHASES as f64);
        let p0 = (p_f as usize).min(PHASES - 1);
        let pf = (p_f - (p0 as f64)) as f32;
        let w0 = &table.weights[p0];
        let w1 = &table.weights[p0 + 1];

        let mut l0 = 0.0f32;
        let mut r0 = 0.0f32;
        let mut l1 = 0.0f32;
        let mut r1 = 0.0f32;

        for k in 0..TAPS {
            let rel = (k as isize) - (HALF_TAPS as isize) + 1;
            let frame_idx = (center + rel).clamp(0, max_idx) as usize;
            let idx = frame_idx * 2;
            let sl = src[idx];
            let sr = src[idx + 1];
            l0 += sl * w0[k];
            r0 += sr * w0[k];
            l1 += sl * w1[k];
            r1 += sr * w1[k];
        }

        out.push(l0 + (l1 - l0) * pf);
        out.push(r0 + (r1 - r0) * pf);
        pos += step;
    }

    out
}
