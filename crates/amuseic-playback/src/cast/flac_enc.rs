//! Minimal, zero-dependency pure-Rust streaming FLAC encoder (RFC 9639).
//! Used as an automatic lossless compressed fallback (~45-55% smaller than WAV)
//! when `ffmpeg` is not available for MP3 streaming.

pub const FLAC_BLOCK_FRAMES: usize = 1152;

/// Bitstream writer (MSB-first) used to pack FLAC frames.
struct BitWriter {
    buf: Vec<u8>,
    acc: u64,
    bits: u32,
}

impl BitWriter {
    fn with_capacity(cap: usize) -> Self {
        Self {
            buf: Vec::with_capacity(cap),
            acc: 0,
            bits: 0,
        }
    }

    #[inline]
    fn write_bits(&mut self, val: u64, count: u32) {
        if count == 0 {
            return;
        }
        let mask = if count == 64 {
            u64::MAX
        } else {
            (1u64 << count) - 1
        };
        self.acc = (self.acc << count) | (val & mask);
        self.bits += count;
        while self.bits >= 8 {
            self.bits -= 8;
            self.buf.push((self.acc >> self.bits) as u8);
        }
    }

    #[inline]
    fn write_signed(&mut self, val: i32, count: u32) {
        self.write_bits(val as i64 as u64, count);
    }

    #[inline]
    fn write_unary(&mut self, zeros: u32) {
        let mut rem = zeros;
        while rem >= 32 {
            self.write_bits(0, 32);
            rem -= 32;
        }
        if rem > 0 {
            self.write_bits(0, rem);
        }
        self.write_bits(1, 1);
    }

    fn align_to_byte(&mut self) {
        let rem = self.bits & 7;
        if rem != 0 {
            self.write_bits(0, 8 - rem);
        }
    }

    fn as_slice(&self) -> &[u8] {
        &self.buf
    }

    fn into_vec(mut self) -> Vec<u8> {
        self.align_to_byte();
        self.buf
    }
}

fn crc8(data: &[u8]) -> u8 {
    let mut crc = 0u8;
    for &b in data {
        crc ^= b;
        for _ in 0..8 {
            if (crc & 0x80) != 0 {
                crc = (crc << 1) ^ 0x07;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

fn crc16(data: &[u8]) -> u16 {
    let mut crc = 0u16;
    for &b in data {
        crc ^= u16::from(b) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x8005;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

fn write_utf8_frame_num(w: &mut BitWriter, v: u64) {
    if v < 0x80 {
        w.write_bits(v, 8);
    } else if v < 0x800 {
        w.write_bits(0xC0 | (v >> 6), 8);
        w.write_bits(0x80 | (v & 0x3F), 8);
    } else if v < 0x1_0000 {
        w.write_bits(0xE0 | (v >> 12), 8);
        w.write_bits(0x80 | ((v >> 6) & 0x3F), 8);
        w.write_bits(0x80 | (v & 0x3F), 8);
    } else if v < 0x20_0000 {
        w.write_bits(0xF0 | (v >> 18), 8);
        w.write_bits(0x80 | ((v >> 12) & 0x3F), 8);
        w.write_bits(0x80 | ((v >> 6) & 0x3F), 8);
        w.write_bits(0x80 | (v & 0x3F), 8);
    } else if v < 0x400_0000 {
        w.write_bits(0xF8 | (v >> 24), 8);
        w.write_bits(0x80 | ((v >> 18) & 0x3F), 8);
        w.write_bits(0x80 | ((v >> 12) & 0x3F), 8);
        w.write_bits(0x80 | ((v >> 6) & 0x3F), 8);
        w.write_bits(0x80 | (v & 0x3F), 8);
    } else {
        w.write_bits(0xFC | ((v >> 30) & 0x01), 8);
        w.write_bits(0x80 | ((v >> 24) & 0x3F), 8);
        w.write_bits(0x80 | ((v >> 18) & 0x3F), 8);
        w.write_bits(0x80 | ((v >> 12) & 0x3F), 8);
        w.write_bits(0x80 | ((v >> 6) & 0x3F), 8);
        w.write_bits(0x80 | (v & 0x3F), 8);
    }
}

/// Builds a 42-byte FLAC `fLaC` + `STREAMINFO` header for a live 16-bit stereo stream.
pub fn build_flac_header(sample_rate: u32) -> [u8; 42] {
    let mut out = [0u8; 42];
    out[0..4].copy_from_slice(b"fLaC");
    // Last metadata block (0x80) | STREAMINFO (0x00), length = 34 bytes
    out[4] = 0x80;
    out[5] = 0x00;
    out[6] = 0x00;
    out[7] = 34;
    let bs = (FLAC_BLOCK_FRAMES as u16).to_be_bytes();
    out[8..10].copy_from_slice(&bs); // min blocksize
    out[10..12].copy_from_slice(&bs); // max blocksize
    // min/max framesize = 0 (bytes 12..18)
    // 20-bit sample_rate | 3-bit (channels-1=1) | 5-bit (bps-1=15) | 36-bit total_samples=0
    let sr = sample_rate & 0xF_FFFF;
    out[18] = (sr >> 12) as u8;
    out[19] = (sr >> 4) as u8;
    out[20] = (((sr & 0x0F) as u8) << 4) | (1 << 1) | 0; // channels-1=1, top bit of bps-1 (15=01111) is 0
    out[21] = (15u8 & 0x0F) << 4; // lower 4 bits of bps-1 = 1111, top 4 bits of total_samples = 0
    // bytes 22..42 stay 0 (total_samples=0, MD5=0)
    out
}

fn compute_fixed_residuals(samples: &[i32], order: usize, out: &mut Vec<i32>) {
    out.clear();
    let n = samples.len();
    match order {
        0 => out.extend_from_slice(samples),
        1 => {
            for i in 1..n {
                out.push(samples[i] - samples[i - 1]);
            }
        }
        2 => {
            for i in 2..n {
                out.push(samples[i] - 2 * samples[i - 1] + samples[i - 2]);
            }
        }
        _ => {
            for i in 3..n {
                out.push(samples[i] - 3 * samples[i - 1] + 3 * samples[i - 2] - samples[i - 3]);
            }
        }
    }
}

fn encode_subframe(w: &mut BitWriter, samples: &[i32], bps: u32) {
    let first = samples[0];
    if samples.iter().all(|&s| s == first) {
        // CONSTANT subframe: pad(0) | type(000000) | wasted(0)
        w.write_bits(0, 8);
        w.write_signed(first, bps);
        return;
    }

    // Evaluate FIXED predictor orders 0..=3 and choose the lowest total residual magnitude.
    let mut best_order = 0usize;
    let mut best_sum = u64::MAX;
    let mut res_buf = Vec::with_capacity(samples.len());
    let mut best_res = Vec::with_capacity(samples.len());

    for order in 0..=3 {
        compute_fixed_residuals(samples, order, &mut res_buf);
        let sum: u64 = res_buf.iter().map(|&r| r.unsigned_abs() as u64).sum();
        if sum < best_sum {
            best_sum = sum;
            best_order = order;
            std::mem::swap(&mut best_res, &mut res_buf);
        }
    }

    // Choose optimal Golomb-Rice parameter k (0..=30 for RICE2)
    let count = best_res.len().max(1) as u64;
    let mean = best_sum / count;
    let mut k = 0u32;
    while k < 14 && (1u64 << k) < mean {
        k += 1;
    }

    // Estimate Rice-coded bit cost vs VERBATIM to guarantee we never expand random noise.
    let mut rice_bits: u64 = (best_order as u64) * u64::from(bps) + 2 + 4 + 5;
    for &r in &best_res {
        let u = if r >= 0 {
            (r as u32) << 1
        } else {
            ((-r) as u32) * 2 - 1
        };
        rice_bits += u64::from(u >> k) + 1 + u64::from(k);
    }
    let verbatim_bits = (samples.len() as u64) * u64::from(bps);

    if rice_bits >= verbatim_bits {
        // VERBATIM subframe: pad(0) | type(000001) | wasted(0) => 0x02
        w.write_bits(0x02, 8);
        for &s in samples {
            w.write_signed(s, bps);
        }
        return;
    }

    // FIXED subframe: pad(0) | type(8 + best_order) | wasted(0)
    let hdr = ((8 + best_order) as u64) << 1;
    w.write_bits(hdr, 8);
    for &s in &samples[..best_order] {
        w.write_signed(s, bps);
    }
    // Residual coding method = RICE2 (01, 5-bit param), partition order = 0
    w.write_bits(0b01, 2);
    w.write_bits(0, 4);
    w.write_bits(u64::from(k), 5);

    let low_mask = if k == 0 { 0 } else { (1u32 << k) - 1 };
    for &r in &best_res {
        let u = if r >= 0 {
            (r as u32) << 1
        } else {
            ((-r) as u32) * 2 - 1
        };
        let q = u >> k;
        w.write_unary(q);
        if k > 0 {
            w.write_bits(u64::from(u & low_mask), k);
        }
    }
}

pub struct StreamingFlacEncoder {
    sample_rate: u32,
    frame_number: u64,
    mid: Vec<i32>,
    side: Vec<i32>,
}

impl StreamingFlacEncoder {
    pub fn new(sample_rate: u32) -> Self {
        Self {
            sample_rate,
            frame_number: 0,
            mid: Vec::with_capacity(FLAC_BLOCK_FRAMES),
            side: Vec::with_capacity(FLAC_BLOCK_FRAMES),
        }
    }

    /// Encodes exactly `FLAC_BLOCK_FRAMES` interleaved stereo `i16` samples
    /// (`FLAC_BLOCK_FRAMES * 2` `i16` values) into a complete FLAC frame.
    pub fn encode_block(&mut self, stereo_i16: &[i16]) -> Vec<u8> {
        debug_assert_eq!(stereo_i16.len(), FLAC_BLOCK_FRAMES * 2);
        self.mid.clear();
        self.side.clear();
        for pair in stereo_i16.chunks_exact(2) {
            let l = i32::from(pair[0]);
            let r = i32::from(pair[1]);
            self.mid.push((l + r) >> 1);
            self.side.push(l - r);
        }

        let mut w = BitWriter::with_capacity(FLAC_BLOCK_FRAMES * 3);
        // Sync code (14b) + reserved(0) + fixed blocking(0) => 0xFFF8
        w.write_bits(0xFFF8, 16);
        // Block size code 0011 = 1152 samples
        let sr_code: u64 = match self.sample_rate {
            16_000 => 0b0101,
            22_050 => 0b0110,
            32_000 => 0b0111,
            44_100 => 0b1001,
            48_000 => 0b1010,
            96_000 => 0b1011,
            _ => 0b1101, // 16-bit Hz at end of header
        };
        w.write_bits(0b0011, 4);
        w.write_bits(sr_code, 4);
        // Channel assignment: 1011 = mid-side stereo; sample size: 100 = 16-bit; reserved: 0
        w.write_bits(0b1011, 4);
        w.write_bits(0b100, 3);
        w.write_bits(0, 1);

        write_utf8_frame_num(&mut w, self.frame_number);
        self.frame_number = self.frame_number.wrapping_add(1);

        if sr_code == 0b1101 {
            w.write_bits(u64::from(self.sample_rate & 0xFFFF), 16);
        }

        let header_crc = crc8(w.as_slice());
        w.write_bits(u64::from(header_crc), 8);

        // Mid channel is 16-bit, Side channel is 17-bit per FLAC spec
        encode_subframe(&mut w, &self.mid, 16);
        encode_subframe(&mut w, &self.side, 17);

        w.align_to_byte();
        let frame_crc = crc16(w.as_slice());
        w.write_bits(u64::from(frame_crc), 16);
        w.into_vec()
    }
}
