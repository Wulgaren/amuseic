//! IEC 61937 data-burst packing for AC-3 / E-AC-3 HDMI/S-PDIF passthrough.
//!
//! The packed output is 16-bit stereo PCM that a receiver recognises by the
//! `0xF872 0x4E1F` preamble. It must reach the device bit-exact.

const PA: u16 = 0xF872;
const PB: u16 = 0x4E1F;
const DT_AC3: u16 = 1;
const DT_EAC3: u16 = 21;

/// How a packed stream is transported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BurstLayout {
    /// PCM sample rate the device must run at.
    pub pcm_rate: u32,
    /// Stereo frames covered by one burst.
    pub frames_per_burst: usize,
}

/// Returns `None` if `frame` is not an AC-3/E-AC-3 syncframe.
pub fn layout_for(frame: &[u8]) -> Option<BurstLayout> {
    if frame.len() < 7 || frame[0] != 0x0B || frame[1] != 0x77 {
        return None;
    }
    let bsid = (frame[5] >> 3) & 0x1F;
    let fscod = (frame[4] >> 6) & 0x03;
    if bsid <= 10 {
        let rate = *[48_000u32, 44_100, 32_000].get(fscod as usize)?;
        return Some(BurstLayout {
            pcm_rate: rate,
            frames_per_burst: 1536,
        });
    }
    if bsid > 16 {
        return None;
    }
    let (rate, blocks) = if fscod == 3 {
        // Half-rate E-AC-3: fscod2 selects the rate, always 6 blocks.
        let r = *[48_000u32, 44_100, 32_000].get(((frame[4] >> 4) & 0x03) as usize)? / 2;
        (r, 6usize)
    } else {
        let r = *[48_000u32, 44_100, 32_000].get(fscod as usize)?;
        let blocks = match (frame[4] >> 4) & 0x03 {
            0 => 1,
            1 => 2,
            2 => 3,
            _ => 6,
        };
        (r, blocks)
    };
    // E-AC-3 travels at 4x the sample rate.
    Some(BurstLayout {
        pcm_rate: rate * 4,
        frames_per_burst: blocks * 256 * 4,
    })
}

/// Packs one access unit (all syncframes of one MP4 sample) into a burst of
/// interleaved stereo `i16` samples. Returns `None` if it does not fit.
pub fn pack_burst(access_unit: &[u8]) -> Option<(BurstLayout, Vec<i16>)> {
    let layout = layout_for(access_unit)?;
    let bsid = (access_unit[5] >> 3) & 0x1F;
    let is_eac3 = bsid > 10;

    let burst_words = layout.frames_per_burst * 2;
    let payload_words = access_unit.len().div_ceil(2);
    if 4 + payload_words > burst_words {
        return None;
    }

    let (data_type, pd) = if is_eac3 {
        (DT_EAC3, access_unit.len() as u16)
    } else {
        // AC-3 reports its length in bits and carries bsmod in Pc bits 8-10.
        let bsmod = u16::from(access_unit.get(5).copied().unwrap_or(0) & 0x07);
        (DT_AC3 | (bsmod << 8), (access_unit.len() * 8) as u16)
    };

    let mut out = vec![0i16; burst_words];
    out[0] = PA as i16;
    out[1] = PB as i16;
    out[2] = data_type as i16;
    out[3] = pd as i16;
    for (i, pair) in access_unit.chunks(2).enumerate() {
        let hi = pair[0] as u16;
        let lo = pair.get(1).copied().unwrap_or(0) as u16;
        out[4 + i] = ((hi << 8) | lo) as i16;
    }
    Some((layout, out))
}

/// Converts packed `i16` words to the `f32` form used by the output ring.
/// Dividing by 32768 is exact, so the device can recover the original words.
pub fn to_f32(words: &[i16]) -> Vec<f32> {
    words.iter().map(|&w| f32::from(w) / 32768.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eac3_frame(len: usize) -> Vec<u8> {
        let mut f = vec![0u8; len];
        f[0] = 0x0B;
        f[1] = 0x77;
        f[4] = 0x30; // fscod=0 (48k), numblkscod=3 (6 blocks)
        f[5] = 16 << 3; // bsid 16
        f
    }

    #[test]
    fn eac3_burst_is_24576_bytes_with_preamble() {
        let (layout, burst) = pack_burst(&eac3_frame(1000)).unwrap();
        assert_eq!(layout.pcm_rate, 192_000);
        assert_eq!(burst.len() * 2, 24_576);
        assert_eq!(burst[0] as u16, 0xF872);
        assert_eq!(burst[1] as u16, 0x4E1F);
        assert_eq!(burst[2] as u16, 21);
        assert_eq!(burst[3] as u16, 1000);
        assert_eq!(burst[4] as u16, 0x0B77);
    }

    #[test]
    fn oversized_unit_is_rejected() {
        assert!(pack_burst(&eac3_frame(30_000)).is_none());
    }

    #[test]
    fn f32_conversion_round_trips() {
        for w in [-32768i16, -1, 0, 1, 0x4E1F, 32767] {
            let f = to_f32(&[w])[0];
            assert_eq!((f * 32768.0) as i32, i32::from(w));
        }
    }
}
