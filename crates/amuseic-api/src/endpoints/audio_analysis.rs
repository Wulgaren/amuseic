use crate::client::{AmpClient, ApiError};
use crate::query::AmpQuery;
use amuseic_core::resource_map::ResourceMapper;
use serde_json::Value;

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SectionMetric {
    pub beginning: Option<f64>,
    pub ending: Option<f64>,
    pub main: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LoudnessSection {
    pub value: Option<f64>,
    pub peak: Option<f64>,
    pub range: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AudioLoudness {
    pub beginning: LoudnessSection,
    pub ending: LoudnessSection,
    pub main: LoudnessSection,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MusicalKey {
    pub tonic: String,
    pub mode: String,
}

impl MusicalKey {
    pub fn camelot(&self) -> Option<(u8, bool)> {
        let is_major = match self.mode.trim().to_ascii_lowercase().as_str() {
            "major" | "maj" => true,
            "minor" | "min" => false,
            _ => return None,
        };
        let norm = self
            .tonic
            .trim()
            .replace('♯', "#")
            .replace('♭', "b")
            .to_ascii_uppercase();
        let num = if is_major {
            match norm.as_str() {
                "B" | "CB" => 1,
                "F#" | "GB" => 2,
                "C#" | "DB" => 3,
                "G#" | "AB" => 4,
                "D#" | "EB" => 5,
                "A#" | "BB" => 6,
                "F" | "E#" => 7,
                "C" | "B#" => 8,
                "G" => 9,
                "D" => 10,
                "A" => 11,
                "E" | "FB" => 12,
                _ => return None,
            }
        } else {
            match norm.as_str() {
                "G#" | "AB" => 1,
                "D#" | "EB" => 2,
                "A#" | "BB" => 3,
                "F" | "E#" => 4,
                "C" | "B#" => 5,
                "G" => 6,
                "D" => 7,
                "A" => 8,
                "E" | "FB" => 9,
                "B" | "CB" => 10,
                "F#" | "GB" => 11,
                "C#" | "DB" => 12,
                _ => return None,
            }
        };
        Some((num, is_major))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudioKey {
    pub beginning: Option<MusicalKey>,
    pub ending: Option<MusicalKey>,
    pub main: Option<MusicalKey>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AudioBpm {
    pub beginning: Option<f64>,
    pub ending: Option<f64>,
    pub main: Option<f64>,
    pub percent_deviation: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudioBeats {
    pub bars_ms: Vec<u64>,
    pub beats_ms: Vec<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum VocalStrength {
    #[default]
    VeryLow,
    Low,
    Medium,
    High,
    VeryHigh,
}

impl VocalStrength {
    fn from_api_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "very-high" | "very_high" | "veryhigh" => Self::VeryHigh,
            "high" => Self::High,
            "medium" | "moderate" => Self::Medium,
            "low" => Self::Low,
            _ => Self::VeryLow,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VocalActivitySpan {
    pub start_ms: u64,
    pub end_ms: u64,
    pub strength: VocalStrength,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CrossfadeCurveHint {
    #[default]
    EqualPower,
    SmoothDip,
    SoftIntro,
    NaturalOutro,
    NaturalOverlap,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutomaticCrossfadePlan {
    pub duration_ms: u64,
    pub start_at_ms: Option<u64>,
    pub next_entry_offset_ms: u64,
    pub curve: CrossfadeCurveHint,
    pub out_curve_exp: f32,
    pub in_curve_exp: f32,
    pub in_fade_ratio: f32,
    pub bass_swap: f32,
    pub next_rel_gain: f32,
}

impl Default for AutomaticCrossfadePlan {
    fn default() -> Self {
        Self {
            duration_ms: 0,
            start_at_ms: None,
            next_entry_offset_ms: 0,
            curve: CrossfadeCurveHint::EqualPower,
            out_curve_exp: 1.0,
            in_curve_exp: 1.0,
            in_fade_ratio: 0.0,
            bass_swap: 0.75,
            next_rel_gain: 1.0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AudioAnalysisPayload {
    pub song_id: String,
    pub acousticness: SectionMetric,
    pub danceability: SectionMetric,
    pub energy: SectionMetric,
    pub melodicness: SectionMetric,
    pub valence: SectionMetric,
    pub bpm: AudioBpm,
    pub key: AudioKey,
    pub loudness: AudioLoudness,
    pub beats: AudioBeats,
    pub vocal_activity: Vec<VocalActivitySpan>,
    pub loudness_db: Option<f64>,
    pub tempo_bpm: Option<f64>,
}

impl AudioAnalysisPayload {
    pub fn ending_bar_ms(&self) -> u64 {
        if self.beats.bars_ms.len() >= 2 {
            let mut intervals: Vec<u64> = self
                .beats
                .bars_ms
                .windows(2)
                .rev()
                .take(6)
                .filter_map(|w| {
                    let d = w[1].saturating_sub(w[0]);
                    (800..=5000).contains(&d).then_some(d)
                })
                .collect();
            if !intervals.is_empty() {
                intervals.sort_unstable();
                return intervals[intervals.len() / 2];
            }
        }
        let bpm = self
            .bpm
            .ending
            .or(self.bpm.main)
            .filter(|v| v.is_finite() && *v >= 40.0 && *v <= 240.0)
            .unwrap_or(110.0);
        ((240_000.0 / bpm).round() as u64).clamp(1200, 4000)
    }

    pub fn last_prominent_vocal_end_ms(&self, effective_end_ms: u64) -> Option<u64> {
        let mut last_strong_end: Option<u64> = None;
        for span in &self.vocal_activity {
            if span.end_ms > effective_end_ms.saturating_add(1500) {
                continue;
            }
            let is_prominent = span.strength >= VocalStrength::High
                || (span.strength == VocalStrength::Medium
                    && effective_end_ms.saturating_sub(span.end_ms) <= 18_000);
            if is_prominent {
                last_strong_end = Some(last_strong_end.map_or(span.end_ms, |prev| prev.max(span.end_ms)));
            }
        }
        let mut vocal_end = last_strong_end?;
        for span in &self.vocal_activity {
            if span.strength == VocalStrength::Low
                && span.start_ms >= vocal_end.saturating_sub(250)
                && span.start_ms <= vocal_end.saturating_add(600)
                && span.end_ms > vocal_end
            {
                vocal_end = span.end_ms;
            }
        }
        Some(vocal_end.min(effective_end_ms))
    }

    pub fn first_prominent_vocal_start_ms(&self) -> Option<u64> {
        self.vocal_activity
            .iter()
            .filter(|s| {
                s.strength >= VocalStrength::High
                    || (s.strength == VocalStrength::Medium && s.start_ms <= 15_000)
            })
            .map(|s| s.start_ms)
            .min()
    }

    pub fn compute_automatic_crossfade_plan(
        &self,
        track_duration_ms: u64,
        next: Option<&AudioAnalysisPayload>,
    ) -> AutomaticCrossfadePlan {
        let bar_ms = self.ending_bar_ms();
        let last_bar_end = self
            .beats
            .bars_ms
            .last()
            .copied()
            .map(|b| b.saturating_add(bar_ms))
            .unwrap_or(0);
        let effective_end_ms = if track_duration_ms > 0 {
            track_duration_ms
        } else {
            last_bar_end
        };

        if effective_end_ms < 20_000 {
            return AutomaticCrossfadePlan::default();
        }

        let outro_vocal_end_ms = self.last_prominent_vocal_end_ms(effective_end_ms);
        let outro_instrumental_ms = outro_vocal_end_ms
            .map(|ve| effective_end_ms.saturating_sub(ve))
            .unwrap_or(effective_end_ms.min(8_000));

        if outro_instrumental_ms < 1800 {
            return AutomaticCrossfadePlan::default();
        }

        let next_vocal_start_ms = next.and_then(|n| n.first_prominent_vocal_start_ms());
        let next_immediate_vocals = next_vocal_start_ms.is_some_and(|s| s < 2000);

        let main_db_a = self.loudness.main.value.or(self.loudness_db);
        let end_db_a = self.loudness.ending.value.or(main_db_a);
        let end_range_a = self.loudness.ending.range.unwrap_or(0.0);
        let energy_a = self.energy.ending.or(self.energy.main).unwrap_or(0.5);
        let outro_db_drop = match (main_db_a, end_db_a) {
            (Some(m), Some(e)) => m - e,
            _ => 0.0,
        };
        let outro_fades_naturally =
            (outro_db_drop >= 1.8 || end_range_a >= 5.5) && energy_a <= 0.65;
        let outro_is_cold_ending = !outro_fades_naturally
            && outro_db_drop <= 1.5
            && energy_a >= 0.55
            && end_range_a < 5.0
            && outro_instrumental_ms < 2800;

        if outro_is_cold_ending {
            return AutomaticCrossfadePlan::default();
        }

        let (intro_is_soft, loudness_jump_db, energy_b, acoustic_b, dance_b) =
            if let Some(n) = next {
                let main_db_b = n.loudness.main.value.or(n.loudness_db);
                let beg_db_b = n.loudness.beginning.value.or(main_db_b);
                let beg_energy_b = n.energy.beginning.or(n.energy.main).unwrap_or(0.5);
                let db_drop_b = match (main_db_b, beg_db_b) {
                    (Some(m), Some(b)) => m - b,
                    _ => 0.0,
                };
                let soft = !next_immediate_vocals
                    && (db_drop_b >= 3.0 || beg_energy_b < 0.42);
                let jump = match (end_db_a, beg_db_b) {
                    (Some(ea), Some(bb)) => (ea - bb).abs(),
                    _ => 0.0,
                };
                (
                    soft,
                    jump,
                    beg_energy_b,
                    n.acousticness.beginning.or(n.acousticness.main).unwrap_or(0.0),
                    n.danceability.beginning.or(n.danceability.main).unwrap_or(0.5),
                )
            } else {
                (false, 0.0, 0.5, 0.0, 0.5)
            };

        let acoustic_a = self.acousticness.ending.or(self.acousticness.main).unwrap_or(0.0);
        let dance_a = self.danceability.ending.or(self.danceability.main).unwrap_or(0.5);
        let energy_diff = (energy_a - energy_b).abs();

        let bpm_a = self.bpm.ending.or(self.bpm.main);
        let bpm_b = next.and_then(|n| n.bpm.beginning.or(n.bpm.main));
        let mut bpm_tight = false;
        let mut bpm_compatible = false;
        let mut tempo_clash = false;
        if let (Some(t1), Some(t2)) = (bpm_a, bpm_b) {
            if t1 > 30.0 && t2 > 30.0 {
                let ratio = (t1 / t2).max(t2 / t1);
                let half_or_double = (ratio - 2.0).abs() <= 0.10;
                if ratio <= 1.06 || (ratio - 2.0).abs() <= 0.06 {
                    bpm_tight = true;
                    bpm_compatible = true;
                } else if ratio <= 1.12 || half_or_double {
                    bpm_compatible = true;
                } else if ratio > 1.28 {
                    tempo_clash = true;
                }
            }
        }
        let steady_tempo = self.bpm.percent_deviation.unwrap_or(0.0) <= 4.0
            && next.and_then(|n| n.bpm.percent_deviation).unwrap_or(0.0) <= 4.0;

        let key_a = self.key.ending.as_ref().or(self.key.main.as_ref());
        let key_b = next.and_then(|n| n.key.beginning.as_ref().or(n.key.main.as_ref()));
        let mut harmonic_match = false;
        let mut harmonic_clash = false;
        if let (Some(ka), Some(kb)) = (
            key_a.and_then(MusicalKey::camelot),
            key_b.and_then(MusicalKey::camelot),
        ) {
            let diff = ka.0.abs_diff(kb.0);
            let dist = diff.min(12 - diff);
            if (dist == 0) || (dist == 1 && ka.1 == kb.1) {
                harmonic_match = true;
            } else if dist >= 5 {
                harmonic_clash = true;
            }
        }

        if !outro_fades_naturally {
            if tempo_clash || harmonic_clash || energy_diff > 0.38 || loudness_jump_db > 7.0 {
                return AutomaticCrossfadePlan::default();
            }
            if (acoustic_a >= 0.85 || acoustic_b >= 0.85) && energy_diff > 0.28 {
                return AutomaticCrossfadePlan::default();
            }
        }

        let dj_blend_ready = !outro_fades_naturally
            && bpm_tight
            && harmonic_match
            && steady_tempo
            && !next_immediate_vocals
            && outro_instrumental_ms >= 5000
            && next_vocal_start_ms.map_or(true, |s| s >= 5000)
            && dance_a >= 0.55
            && dance_b >= 0.55;

        let use_natural_overlap = outro_fades_naturally
            || (energy_a < 0.50 && outro_instrumental_ms >= 2200 && !dj_blend_ready);

        let mut target_ms = if dj_blend_ready {
            (bar_ms * 3).clamp(4500, 8000)
        } else if use_natural_overlap {
            if next_immediate_vocals {
                bar_ms.clamp(1800, 2800)
            } else {
                (bar_ms * 2).clamp(2400, 4200)
            }
        } else if bpm_compatible && !next_immediate_vocals {
            (bar_ms * 2).clamp(2400, 4500)
        } else {
            bar_ms.clamp(1800, 3000)
        };

        if let Some(intro_voc_ms) = next_vocal_start_ms {
            if !next_immediate_vocals {
                target_ms = target_ms.min(intro_voc_ms.saturating_add(400).max(1800));
            }
        }
        target_ms = target_ms.min(outro_instrumental_ms).clamp(1500, 8500);

        let safe_end_ms = effective_end_ms.saturating_sub(250);
        let vocal_safe_floor = outro_vocal_end_ms.unwrap_or(0);
        let end_aligned_start = safe_end_ms.saturating_sub(target_ms).max(vocal_safe_floor);

        let mut start_at_ms = if !self.beats.bars_ms.is_empty() && !use_natural_overlap {
            let max_snap = bar_ms / 2;
            self.beats
                .bars_ms
                .iter()
                .copied()
                .filter(|&b| b >= vocal_safe_floor && b.saturating_add(1500) <= safe_end_ms)
                .min_by_key(|&b| b.abs_diff(end_aligned_start))
                .filter(|&b| b.abs_diff(end_aligned_start) <= max_snap)
                .unwrap_or(end_aligned_start)
        } else {
            end_aligned_start
        };

        if dj_blend_ready {
            if let Some(n) = next {
                if let Some(&b0) = n.beats.bars_ms.first().or_else(|| n.beats.beats_ms.first()) {
                    if b0 > 60 && b0 <= 2200 {
                        let aligned = start_at_ms.saturating_sub(b0);
                        if aligned >= vocal_safe_floor {
                            start_at_ms = aligned;
                        }
                    }
                }
            }
        }

        let final_duration_ms = safe_end_ms.saturating_sub(start_at_ms).clamp(1200, 8500);

        let curve = if use_natural_overlap {
            CrossfadeCurveHint::NaturalOverlap
        } else if intro_is_soft {
            CrossfadeCurveHint::SoftIntro
        } else {
            CrossfadeCurveHint::EqualPower
        };

        let out_curve_exp: f32 = if use_natural_overlap {
            1.0
        } else if next_immediate_vocals || energy_a >= 0.65 {
            1.25
        } else {
            1.0
        };

        let in_fade_ratio: f32 = if use_natural_overlap || next_immediate_vocals || intro_is_soft {
            0.0
        } else if dj_blend_ready {
            0.55
        } else if energy_a >= 0.62 && energy_b >= 0.62 {
            0.40
        } else if bpm_compatible && harmonic_match {
            0.35
        } else {
            0.0
        };

        let bass_swap: f32 = if use_natural_overlap {
            0.0
        } else if dj_blend_ready {
            0.85
        } else if in_fade_ratio > 0.01 {
            0.60
        } else {
            0.0
        };

        AutomaticCrossfadePlan {
            duration_ms: final_duration_ms,
            start_at_ms: Some(start_at_ms),
            next_entry_offset_ms: 0,
            curve,
            out_curve_exp,
            in_curve_exp: 1.0,
            in_fade_ratio,
            bass_swap,
            next_rel_gain: 1.0,
        }
    }

    pub fn compute_automatic_crossfade_ms(
        &self,
        track_duration_ms: u64,
        next: Option<&AudioAnalysisPayload>,
    ) -> u64 {
        self.compute_automatic_crossfade_plan(track_duration_ms, next)
            .duration_ms
    }
}

fn parse_section_metric(attrs: &Value, key: &str) -> SectionMetric {
    let Some(obj) = attrs.get(key) else {
        return SectionMetric::default();
    };
    if let Some(flat) = obj.as_f64().filter(|v| v.is_finite()) {
        return SectionMetric {
            beginning: Some(flat),
            ending: Some(flat),
            main: Some(flat),
        };
    }
    SectionMetric {
        beginning: obj.get("beginning").and_then(Value::as_f64).filter(|v| v.is_finite()),
        ending: obj.get("ending").and_then(Value::as_f64).filter(|v| v.is_finite()),
        main: obj.get("main").and_then(Value::as_f64).filter(|v| v.is_finite()),
    }
}

fn parse_loudness_section(v: Option<&Value>) -> LoudnessSection {
    let Some(obj) = v else {
        return LoudnessSection::default();
    };
    if let Some(flat) = obj.as_f64().filter(|x| x.is_finite()) {
        return LoudnessSection {
            value: Some(flat),
            peak: None,
            range: None,
        };
    }
    LoudnessSection {
        value: obj.get("value").and_then(Value::as_f64).filter(|x| x.is_finite()),
        peak: obj.get("peak").and_then(Value::as_f64).filter(|x| x.is_finite()),
        range: obj.get("range").and_then(Value::as_f64).filter(|x| x.is_finite()),
    }
}

fn parse_musical_key(v: Option<&Value>) -> Option<MusicalKey> {
    let obj = v?.as_object()?;
    let tonic = obj.get("tonic").and_then(Value::as_str)?.trim().to_owned();
    let mode = obj.get("mode").and_then(Value::as_str)?.trim().to_owned();
    if tonic.is_empty() || mode.is_empty() {
        return None;
    }
    Some(MusicalKey { tonic, mode })
}

fn parse_u64_ms_array(v: Option<&Value>) -> Vec<u64> {
    let Some(arr) = v.and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|item| {
            item.as_u64()
                .or_else(|| item.as_f64().filter(|x| x.is_finite() && *x >= 0.0).map(|x| x.round() as u64))
        })
        .collect()
}

pub fn parse_audio_analysis_response(body: &Value, song_id: &str) -> AudioAnalysisPayload {
    let attrs = body
        .pointer("/data/0/attributes")
        .or_else(|| body.pointer("/results/data/0/attributes"))
        .unwrap_or(&Value::Null);

    let acousticness = parse_section_metric(attrs, "acousticness");
    let danceability = parse_section_metric(attrs, "danceability");
    let energy = parse_section_metric(attrs, "energy");
    let melodicness = parse_section_metric(attrs, "melodicness");
    let valence = parse_section_metric(attrs, "valence");

    let bpm_obj = attrs.get("bpm");
    let bpm = if let Some(flat) = bpm_obj.and_then(Value::as_f64).filter(|v| v.is_finite()) {
        AudioBpm {
            beginning: Some(flat),
            ending: Some(flat),
            main: Some(flat),
            percent_deviation: None,
        }
    } else if let Some(obj) = bpm_obj {
        AudioBpm {
            beginning: obj.get("beginning").and_then(Value::as_f64).filter(|v| v.is_finite()),
            ending: obj.get("ending").and_then(Value::as_f64).filter(|v| v.is_finite()),
            main: obj.get("main").and_then(Value::as_f64).filter(|v| v.is_finite()),
            percent_deviation: obj
                .get("percentDeviation")
                .and_then(Value::as_f64)
                .filter(|v| v.is_finite()),
        }
    } else {
        let flat = attrs.get("tempo").and_then(Value::as_f64).filter(|v| v.is_finite());
        AudioBpm {
            beginning: flat,
            ending: flat,
            main: flat,
            percent_deviation: None,
        }
    };

    let key_obj = attrs.get("key");
    let key = AudioKey {
        beginning: parse_musical_key(key_obj.and_then(|o| o.get("beginning"))),
        ending: parse_musical_key(key_obj.and_then(|o| o.get("ending"))),
        main: parse_musical_key(key_obj.and_then(|o| o.get("main"))),
    };

    let loud_obj = attrs.get("loudness");
    let loudness = if let Some(flat) = loud_obj.and_then(Value::as_f64).filter(|v| v.is_finite()) {
        let sec = LoudnessSection {
            value: Some(flat),
            peak: None,
            range: None,
        };
        AudioLoudness {
            beginning: sec,
            ending: sec,
            main: sec,
        }
    } else if let Some(obj) = loud_obj {
        AudioLoudness {
            beginning: parse_loudness_section(obj.get("beginning")),
            ending: parse_loudness_section(obj.get("ending")),
            main: parse_loudness_section(obj.get("main")),
        }
    } else {
        let flat = attrs
            .get("integratedLoudness")
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite());
        let sec = LoudnessSection {
            value: flat,
            peak: None,
            range: None,
        };
        AudioLoudness {
            beginning: sec,
            ending: sec,
            main: sec,
        }
    };

    let beats_obj = attrs.get("beats");
    let beats = AudioBeats {
        bars_ms: parse_u64_ms_array(beats_obj.and_then(|o| o.get("barsInMilliseconds"))),
        beats_ms: parse_u64_ms_array(beats_obj.and_then(|o| o.get("beatsInMilliseconds"))),
    };

    let vocal_activity = attrs
        .get("vocalActivity")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let start_ms = item.get("startInMilliseconds").and_then(Value::as_u64)?;
                    let end_ms = item.get("endInMilliseconds").and_then(Value::as_u64)?;
                    let strength = item
                        .get("strength")
                        .and_then(Value::as_str)
                        .map(VocalStrength::from_api_str)
                        .unwrap_or_default();
                    Some(VocalActivitySpan {
                        start_ms,
                        end_ms,
                        strength,
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    let loudness_db = loudness
        .main
        .value
        .or(loudness.ending.value)
        .or(loudness.beginning.value);
    let tempo_bpm = bpm.main.or(bpm.ending).or(bpm.beginning);

    AudioAnalysisPayload {
        song_id: song_id.to_owned(),
        acousticness,
        danceability,
        energy,
        melodicness,
        valence,
        bpm,
        key,
        loudness,
        beats,
        vocal_activity,
        loudness_db,
        tempo_bpm,
    }
}

pub async fn fetch_song_audio_analysis(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    song_id: &str,
) -> Result<AudioAnalysisPayload, ApiError> {
    let mut catalog_id = song_id.trim().to_owned();
    if catalog_id.starts_with("i.") {
        let q = AmpQuery::new(lang).param("include", "catalog");
        if let Ok(lib_body) = client
            .get_json(&format!("/v1/me/library/songs/{catalog_id}"), &q)
            .await
        {
            if let Some(cid) = lib_body
                .pointer("/data/0/relationships/catalog/data/0/id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or_else(|| {
                    ResourceMapper::from_response(&lib_body)
                        .resources_for_type("songs")
                        .first()
                        .and_then(|s| s.get("id").and_then(Value::as_str))
                        .map(str::to_owned)
                })
            {
                catalog_id = cid;
            }
        }
    }

    let q = AmpQuery::new(lang).without_format_map().without_art_url();
    let body = client
        .get_json(
            &format!("/v1/catalog/{sf}/audio-analysis/{catalog_id}"),
            &q,
        )
        .await?;

    Ok(parse_audio_analysis_response(&body, &catalog_id))
}


#[cfg(test)]
mod audio_analysis_tests {
    use super::*;
    use serde_json::json;

    fn sample_apple_analysis_json() -> Value {
        json!({
            "data": [{
                "id": "1868294171",
                "type": "audio-analysis",
                "href": "/v1/catalog/id/audio-analysis/1868294171",
                "attributes": {
                    "acousticness": { "beginning": 0.95, "ending": 0.86, "main": 0.98 },
                    "beats": {
                        "barsInMilliseconds": [
                            688, 2918, 5137, 240697, 242919, 245166, 247438, 249695
                        ],
                        "beatsInMilliseconds": [140, 688, 1236, 249141, 249695]
                    },
                    "bpm": { "beginning": 108, "ending": 107, "main": 107, "percentDeviation": 0 },
                    "danceability": { "beginning": 0.71, "ending": 0.46, "main": 0.45 },
                    "energy": { "beginning": 0.48, "ending": 0.57, "main": 0.41 },
                    "key": {
                        "beginning": { "mode": "minor", "tonic": "C#" },
                        "ending": { "mode": "major", "tonic": "G" },
                        "main": { "mode": "major", "tonic": "G" }
                    },
                    "loudness": {
                        "beginning": { "peak": 0.0319, "range": 1.629, "value": -8.8027 },
                        "ending": { "peak": 0.0818, "range": 5.180, "value": -5.9052 },
                        "main": { "peak": 0.0991, "range": 4.355, "value": -7.1161 }
                    },
                    "melodicness": { "beginning": 0.91, "ending": 0.77, "main": 0.94 },
                    "valence": { "beginning": 0.84, "ending": 0.72, "main": 0.83 },
                    "vocalActivity": [
                        { "startInMilliseconds": 0, "endInMilliseconds": 4300, "strength": "very-high" },
                        { "startInMilliseconds": 235600, "endInMilliseconds": 240400, "strength": "very-high" },
                        { "startInMilliseconds": 240600, "endInMilliseconds": 241800, "strength": "low" },
                        { "startInMilliseconds": 242000, "endInMilliseconds": 242700, "strength": "very-low" }
                    ]
                }
            }]
        })
    }

    #[test]
    fn parses_real_apple_audio_analysis_schema() {
        let parsed = parse_audio_analysis_response(&sample_apple_analysis_json(), "1868294171");
        assert_eq!(parsed.song_id, "1868294171");
        assert_eq!(parsed.bpm.beginning, Some(108.0));
        assert_eq!(parsed.bpm.ending, Some(107.0));
        assert_eq!(parsed.tempo_bpm, Some(107.0));
        assert!((parsed.loudness_db.unwrap() - (-7.1161)).abs() < 1e-4);
        assert_eq!(parsed.key.ending.as_ref().unwrap().tonic, "G");
        assert_eq!(parsed.key.ending.as_ref().unwrap().mode, "major");
        assert_eq!(parsed.beats.bars_ms.last(), Some(&249695));
        assert_eq!(parsed.vocal_activity.len(), 4);
        assert_eq!(parsed.last_prominent_vocal_end_ms(252_000), Some(241_800));
        assert_eq!(parsed.first_prominent_vocal_start_ms(), Some(0));
    }

    #[test]
    fn bar_aligned_compatible_transition_avoids_vocals() {
        let cur = parse_audio_analysis_response(&sample_apple_analysis_json(), "1868294171");
        let next = AudioAnalysisPayload {
            song_id: "next_ok".into(),
            bpm: AudioBpm {
                beginning: Some(108.0),
                ending: Some(108.0),
                main: Some(108.0),
                percent_deviation: Some(0.0),
            },
            key: AudioKey {
                beginning: Some(MusicalKey {
                    tonic: "D".into(),
                    mode: "major".into(),
                }),
                ending: None,
                main: None,
            },
            energy: SectionMetric {
                beginning: Some(0.55),
                ending: Some(0.55),
                main: Some(0.55),
            },
            loudness: AudioLoudness {
                beginning: LoudnessSection {
                    value: Some(-6.5),
                    peak: Some(0.08),
                    range: Some(3.0),
                },
                ending: LoudnessSection::default(),
                main: LoudnessSection {
                    value: Some(-6.5),
                    peak: Some(0.09),
                    range: Some(3.0),
                },
            },
            vocal_activity: vec![VocalActivitySpan {
                start_ms: 9000,
                end_ms: 25000,
                strength: VocalStrength::VeryHigh,
            }],
            ..Default::default()
        };

        let plan = cur.compute_automatic_crossfade_plan(252_000, Some(&next));
        assert!(plan.duration_ms >= 2000 && plan.duration_ms <= 8500);
        let start = plan.start_at_ms.expect("should compute start_at_ms");
        assert!(start >= 241_800, "must not clash with outgoing vocals (got {start})");
        assert_eq!(plan.curve, CrossfadeCurveHint::EqualPower);
        assert!(plan.out_curve_exp >= 0.65 && plan.out_curve_exp <= 1.75);
        assert!(plan.in_curve_exp >= 0.62 && plan.in_curve_exp <= 1.70);
        assert!(plan.in_fade_ratio > 0.0 && plan.in_fade_ratio <= 1.0);
        assert!(plan.bass_swap > 0.0 && plan.bass_swap <= 1.0);
    }

    #[test]
    fn clashing_key_tempo_and_immediate_vocals_uses_short_smooth_dip() {
        let cur = parse_audio_analysis_response(&sample_apple_analysis_json(), "1868294171");
        let next = AudioAnalysisPayload {
            song_id: "next_clash".into(),
            bpm: AudioBpm {
                beginning: Some(148.0),
                ending: Some(148.0),
                main: Some(148.0),
                percent_deviation: Some(0.0),
            },
            key: AudioKey {
                beginning: Some(MusicalKey {
                    tonic: "G#".into(),
                    mode: "major".into(),
                }),
                ending: None,
                main: None,
            },
            energy: SectionMetric {
                beginning: Some(0.92),
                ending: Some(0.92),
                main: Some(0.92),
            },
            loudness: AudioLoudness {
                beginning: LoudnessSection {
                    value: Some(-5.5),
                    peak: Some(0.09),
                    range: Some(2.0),
                },
                ending: LoudnessSection::default(),
                main: LoudnessSection {
                    value: Some(-5.5),
                    peak: Some(0.09),
                    range: Some(2.0),
                },
            },
            vocal_activity: vec![VocalActivitySpan {
                start_ms: 0,
                end_ms: 5000,
                strength: VocalStrength::VeryHigh,
            }],
            ..Default::default()
        };

        let plan = cur.compute_automatic_crossfade_plan(252_000, Some(&next));
        assert_eq!(plan.duration_ms, 0);
    }
}
