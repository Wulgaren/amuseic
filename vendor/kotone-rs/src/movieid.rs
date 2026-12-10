//! KDGenMovieId PRNG: the movieId generator used by the client key engine.
//!
//! 1. MT19937 variant (N=624, M=397, INIT_MULT=0x6c078965, MATRIX_A=0x9908b0df,
//!    standard tempering) that performs a FULL 624-word twist BEFORE EVERY 32-bit
//!    word extraction.
//! 2. Each extracted 32-bit word is split LSB->MSB into 4 bytes and XORed with 0x47.
//! 3. Non-zero rejection sampling: if (byte ^ 0x47) == 0x00, discard and continue.
//! 4. Accepted bytes are written in reverse order out[7..0] and returned as a
//!    big-endian u64. Consequently, no valid movieId contains a 0x00 byte.

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::error::{KotoneError, Result};

pub const MT_N: usize = 624;
pub const MT_M: usize = 397;
pub const MT_MATRIX_A: u32 = 0x9908_B0DF;
pub const MT_UPPER_MASK: u32 = 0x8000_0000;
pub const MT_LOWER_MASK: u32 = 0x7FFF_FFFF;
pub const MT_INIT_MULT: u32 = 0x6C07_8965;
pub const MOVIE_ID_XOR: u8 = 0x47;

/// Initialize a 624-word MT19937 state array from a 32-bit seed.
pub fn mt_init_state(seed: u32) -> [u32; MT_N] {
    let mut mt = [0u32; MT_N];
    mt[0] = seed;
    for i in 1..MT_N {
        let prev = mt[i - 1];
        mt[i] = MT_INIT_MULT
            .wrapping_mul(prev ^ (prev >> 30))
            .wrapping_add(i as u32);
    }
    mt
}

/// In-place standard 624-word MT19937 state twist.
pub fn mt_twist(mt: &mut [u32; MT_N]) {
    for kk in 0..(MT_N - MT_M) {
        let y = (mt[kk] & MT_UPPER_MASK) | (mt[kk + 1] & MT_LOWER_MASK);
        mt[kk] = mt[kk + MT_M] ^ (y >> 1) ^ if (y & 1) != 0 { MT_MATRIX_A } else { 0 };
    }
    for kk in (MT_N - MT_M)..(MT_N - 1) {
        let y = (mt[kk] & MT_UPPER_MASK) | (mt[kk + 1] & MT_LOWER_MASK);
        mt[kk] = mt[kk - (MT_N - MT_M)] ^ (y >> 1) ^ if (y & 1) != 0 { MT_MATRIX_A } else { 0 };
    }
    let y = (mt[MT_N - 1] & MT_UPPER_MASK) | (mt[0] & MT_LOWER_MASK);
    mt[MT_N - 1] = mt[MT_M - 1] ^ (y >> 1) ^ if (y & 1) != 0 { MT_MATRIX_A } else { 0 };
}

/// Standard MT19937 32-bit tempering transform.
pub fn mt_temper(mut y: u32) -> u32 {
    y ^= y >> 11;
    y ^= (y << 7) & 0x9D2C_5680;
    y ^= (y << 15) & 0xEFC6_0000;
    y ^= y >> 18;
    y
}

/// Mix (arc4random x3 + gettimeofday x2) entropy tuples into a 32-bit seed.
pub fn mix_entropy_seed(arc4_words: &[u32; 3], gtod_pairs: &[(u64, u32); 2]) -> u32 {
    let mut acc: u32 = 0x811C_9DC5;
    let mut words = Vec::with_capacity(9);
    words.extend_from_slice(arc4_words);
    for &(sec, usec) in gtod_pairs {
        words.push((sec & 0xFFFF_FFFF) as u32);
        words.push(((sec >> 32) & 0xFFFF_FFFF) as u32);
        words.push(usec);
    }
    for (idx, &w) in words.iter().enumerate() {
        acc ^= w.wrapping_add((idx as u32).wrapping_mul(0x9E37_79B9));
        acc = acc.wrapping_mul(MT_INIT_MULT).wrapping_add(1);
    }
    acc
}

/// Collect 3x 32-bit random words and 2x (tv_sec, tv_usec) timestamps.
pub fn collect_system_entropy() -> Result<([u32; 3], [(u64, u32); 2])> {
    let mut buf = [0u8; 12];
    getrandom::getrandom(&mut buf)
        .map_err(|e| KotoneError::Crypto(format!("getrandom failed: {e}")))?;
    let r0 = u32::from_le_bytes(buf[0..4].try_into().unwrap());
    let r1 = u32::from_le_bytes(buf[4..8].try_into().unwrap());
    let r2 = u32::from_le_bytes(buf[8..12].try_into().unwrap());

    let now0 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let now1 = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let p0 = (now0.as_secs(), now0.subsec_micros());
    let p1 = (now1.as_secs(), now1.subsec_micros());
    Ok(([r0, r1, r2], [p0, p1]))
}

/// Return true iff movie_id is a u64 whose 8 big-endian bytes contain no 0x00.
pub fn is_valid_movie_id(movie_id: u64) -> bool {
    !movie_id.to_be_bytes().contains(&0)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovieIdTrace {
    pub movie_id: u64,
    pub movie_id_hex: String,
    pub twists: usize,
    pub words: usize,
    pub rejected_zero_bytes: usize,
    pub mti_after: usize,
}

/// Stateful generator implementing the per-word-twist MT19937 movieId PRNG.
#[derive(Debug, Clone)]
pub struct MovieIdGenerator {
    pub mt: [u32; MT_N],
    pub mti: usize,
    pub initial_seed: Option<u32>,
}

impl MovieIdGenerator {
    pub fn from_seed(seed: u32) -> Self {
        Self {
            mt: mt_init_state(seed),
            mti: 0,
            initial_seed: Some(seed),
        }
    }

    pub fn from_state(mt_state: [u32; MT_N], mti: usize) -> Self {
        Self {
            mt: mt_state,
            mti,
            initial_seed: None,
        }
    }

    pub fn from_entropy(
        arc4_words: Option<[u32; 3]>,
        gtod_pairs: Option<[(u64, u32); 2]>,
    ) -> Result<Self> {
        let (sys_a, sys_g) = if arc4_words.is_none() || gtod_pairs.is_none() {
            collect_system_entropy()?
        } else {
            ([0; 3], [(0, 0); 2])
        };
        let a = arc4_words.unwrap_or(sys_a);
        let g = gtod_pairs.unwrap_or(sys_g);
        let seed = mix_entropy_seed(&a, &g);
        Ok(Self::from_seed(seed))
    }

    pub fn new_random() -> Result<Self> {
        Self::from_entropy(None, None)
    }

    /// Generate the next 64-bit movieId and return step-level execution telemetry.
    pub fn next_movie_id_with_trace(&mut self) -> MovieIdTrace {
        let mut out = [0u8; 8];
        let mut pos: isize = 7;
        let mut twists = 0usize;
        let mut words = 0usize;
        let mut rejected = 0usize;

        while pos >= 0 {
            mt_twist(&mut self.mt);
            twists += 1;
            if self.mti >= MT_N {
                self.mti = 0;
            }
            let w = mt_temper(self.mt[self.mti]);
            self.mti += 1;
            words += 1;
            for shift in [0u32, 8, 16, 24] {
                let b = (((w >> shift) & 0xFF) as u8) ^ MOVIE_ID_XOR;
                if b == 0 {
                    rejected += 1;
                    continue;
                }
                out[pos as usize] = b;
                pos -= 1;
                if pos < 0 {
                    break;
                }
            }
        }

        let movie_id = u64::from_be_bytes(out);
        MovieIdTrace {
            movie_id,
            movie_id_hex: format!("0x{movie_id:016x}"),
            twists,
            words,
            rejected_zero_bytes: rejected,
            mti_after: self.mti,
        }
    }

    /// Generate the next 64-bit movieId (8 big-endian non-zero bytes).
    pub fn next_movie_id(&mut self) -> u64 {
        self.next_movie_id_with_trace().movie_id
    }
}

/// Convenience one-shot movieId generator with optional deterministic seed injection.
pub fn generate_movie_id(seed: Option<u32>) -> Result<u64> {
    let mut gen = match seed {
        Some(s) => MovieIdGenerator::from_seed(s),
        None => MovieIdGenerator::new_random()?,
    };
    Ok(gen.next_movie_id())
}
