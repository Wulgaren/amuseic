use serde::Deserialize;

use super::constants::*;
use super::spring::{clamp01, line_spring_settle_time};
use super::text_classify::{YourLyricLine, YourLyricWord};
use super::timeline::line_end_time;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeasuredRun {
    pub center: f64,
    pub height: f64,
    pub start: f64,
    pub total: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordRunPos {
    pub run_index: usize,
    pub offset: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WordFragment {
    pub run_index: usize,
    pub offset: f64,
    pub width: f64,
}

#[derive(Debug, Clone)]
pub struct FillSegment {
    pub time: f64,
    pub from: f64,
    pub to: f64,
    pub duration: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FillAccelWindow {
    pub start: f64,
    pub end: f64,
}

#[derive(Debug, Clone)]
pub struct RunGeometry {
    pub total: f64,
    pub fade_width: f64,
    pub prefix: Vec<f64>,
    pub widths: Vec<f64>,
    pub words: Vec<YourLyricWord>,
    pub fill_segments: Option<Vec<FillSegment>>,
    pub fill_end: f64,
}

#[derive(Debug, Clone)]
pub struct FillGeometry {
    pub metrics_gen: u64,
    pub count: usize,
    pub widths: Vec<f64>,
    pub prefix: Vec<f64>,
    pub total: f64,
    pub fade_width: f64,
    pub char_widths: Vec<Option<Vec<f64>>>,
    pub runs: Vec<MeasuredRun>,
    pub word_runs: Vec<WordRunPos>,
    pub word_fragments: Vec<Vec<WordFragment>>,
    pub char_runs: Vec<Option<Vec<WordRunPos>>>,
    pub fill_segments: Option<Vec<FillSegment>>,
    pub run_geometries: Option<Vec<RunGeometry>>,
    pub fill_end: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeasuredFillGeoInput {
    pub widths: Vec<f64>,
    pub prefix: Vec<f64>,
    pub total: f64,
    pub fade_width: f64,
    #[serde(default)]
    pub char_widths: Vec<Option<Vec<f64>>>,
    #[serde(default)]
    pub runs: Vec<MeasuredRun>,
    #[serde(default)]
    pub word_runs: Vec<WordRunPos>,
    #[serde(default)]
    pub word_fragments: Vec<Vec<WordFragment>>,
    #[serde(default)]
    pub char_runs: Vec<Option<Vec<WordRunPos>>>,
}

impl FillGeometry {
    pub fn from_input(metrics_gen: u64, count: usize, input: MeasuredFillGeoInput) -> Self {
        Self {
            metrics_gen,
            count,
            widths: input.widths,
            prefix: input.prefix,
            total: input.total,
            fade_width: input.fade_width.max(1.0),
            char_widths: input.char_widths,
            runs: input.runs,
            word_runs: input.word_runs,
            word_fragments: input.word_fragments,
            char_runs: input.char_runs,
            fill_segments: None,
            run_geometries: None,
            fill_end: 0.0,
        }
    }
}

pub fn compute_line_fill_frontier(
    prefix: &[f64],
    widths: &[f64],
    fade_width: f64,
    words: &[YourLyricWord],
    position: f64,
) -> f64 {
    let mut frontier = 0.0_f64;
    let last_idx = words.len().saturating_sub(1);
    for (i, word) in words.iter().enumerate() {
        let p = prefix.get(i).copied().unwrap_or(0.0);
        let w = widths.get(i).copied().unwrap_or(0.0);
        if position >= word.end {
            frontier = if i == last_idx {
                p + w + fade_width
            } else {
                p + w
            };
            continue;
        }
        if position >= word.time {
            let duration = word.end - word.time;
            let progress = if duration > 0.0 {
                ((position - word.time) / duration).clamp(0.0, 1.0)
            } else {
                1.0
            };
            let span = if i == last_idx { w + fade_width } else { w };
            frontier = p + span * progress;
        }
        break;
    }
    frontier
}

struct Checkpoint {
    time: f64,
    end: f64,
    endpoint: f64,
    letters: usize,
    word_length: usize,
}

pub fn build_accelerated_fill_segments(
    prefix: &[f64],
    widths: &[f64],
    fade_width: f64,
    words: &[YourLyricWord],
) -> Vec<FillSegment> {
    // Group adjacent syllables not separated by whitespace to compute each
    // syllable's containing word length (Lyrics.Syllable.wordLength).
    let mut word_lengths = vec![0usize; words.len()];
    let mut group_start = 0usize;
    while group_start < words.len() {
        let mut group_end = group_start;
        let mut group_letters = 0usize;
        while group_end < words.len() {
            let raw = words[group_end].text.as_str();
            group_letters += raw.chars().filter(|c| !c.is_whitespace()).count();
            let ends_word = raw.chars().last().is_some_and(|c| c.is_whitespace())
                || group_end + 1 == words.len();
            group_end += 1;
            if ends_word {
                break;
            }
        }
        for slot in &mut word_lengths[group_start..group_end] {
            *slot = group_letters;
        }
        group_start = group_end;
    }

    let mut checkpoints: Vec<Checkpoint> = Vec::with_capacity(words.len());
    for (index, word) in words.iter().enumerate() {
        let endpoint = prefix.get(index).copied().unwrap_or(0.0)
            + widths.get(index).copied().unwrap_or(0.0);
        let letters = word.text.chars().filter(|c| !c.is_whitespace()).count();
        let word_length = word_lengths[index];
        if let Some(prev) = checkpoints.last_mut() {
            if prev.time == word.time && prev.end == word.end {
                prev.endpoint = endpoint;
                prev.letters += letters;
                prev.word_length = prev.word_length.max(word_length);
                continue;
            }
        }
        checkpoints.push(Checkpoint {
            time: word.time,
            end: word.end,
            endpoint,
            letters,
            word_length,
        });
    }

    let mut segments: Vec<FillSegment> = Vec::with_capacity(checkpoints.len());
    let cp_len = checkpoints.len();
    for (index, cp) in checkpoints.iter().enumerate() {
        let from = if let Some(prev) = segments.last() {
            if prev.duration > 0.0 {
                prev.from + (prev.to - prev.from) * clamp01((cp.time - prev.time) / prev.duration)
            } else {
                prev.to
            }
        } else {
            0.0
        };
        let is_final = index + 1 == cp_len;
        // Apple Music Line.updateProgress feather-band lead:
        //   1.0  for the last syllable of the visual line
        //   0.5  when the containing word has 1-2 characters (0 < wordLength < 3)
        //   0.25 when the syllable has < 3 characters before a following word/syllable
        //   0.12 otherwise
        let extra_factor = if is_final {
            1.0
        } else if cp.word_length > 0 && cp.word_length < 3 {
            0.5
        } else if cp.letters < 3 {
            0.25
        } else {
            0.12
        };
        let extra = fade_width * extra_factor;
        let to = from.max(cp.endpoint + extra);
        // Every syllable sweeps linearly over its exact vocal duration.
        let duration = cp.end - cp.time;
        segments.push(FillSegment {
            time: cp.time,
            from,
            to,
            duration: if duration > 0.0 { duration } else { 0.0 },
        });
    }

    segments
}

pub fn eval_word_fill_frontier(segments: &[FillSegment], position: f64) -> (f64, f64) {
    let fill_end = segments.last().map(|s| s.time + s.duration).unwrap_or(0.0);
    for segment in segments.iter().rev() {
        if position < segment.time {
            continue;
        }
        let val = if segment.duration > 0.0 {
            segment.from
                + (segment.to - segment.from) * clamp01((position - segment.time) / segment.duration)
        } else {
            segment.to
        };
        return (val, fill_end);
    }
    (0.0, fill_end)
}

pub fn fill_acceleration_window_for(
    lines: &[YourLyricLine],
    sung_ends: &[f64],
    index: usize,
    words: &[YourLyricWord],
) -> Option<FillAccelWindow> {
    let line = lines.get(index)?;
    let next = lines.get(index + 1)?;
    if next.is_credit || words.is_empty() {
        return None;
    }
    let mut vocal_end = f64::NEG_INFINITY;
    for w in words {
        vocal_end = vocal_end.max(w.end);
    }
    let sung_fallback = sung_ends.get(index).copied().unwrap_or(line.time);
    let end = vocal_end.max(line_end_time(Some(line), sung_fallback));
    let settle_time = line_spring_settle_time((next.time - end) * 1000.0);
    let end_anchor = end.min(vocal_end);
    let start = line
        .time
        .max(next.time - settle_time - FILL_ACCELERATION_DURATION)
        .max(end_anchor - MAX_END_TIME_OFFSET - FILL_ACCELERATION_DURATION);
    let finish_end = start + FILL_ACCELERATION_DURATION;
    if finish_end >= next.time {
        return None;
    }
    Some(FillAccelWindow {
        start,
        end: finish_end,
    })
}

/// Evaluate a single linear/accelerated frontier for either a whole line or a single visual run.
#[allow(clippy::too_many_arguments)]
fn eval_single_frontier(
    prefix: &[f64],
    widths: &[f64],
    total: f64,
    fade_width: f64,
    segments: &mut Option<Vec<FillSegment>>,
    fill_end_out: &mut f64,
    words: &[YourLyricWord],
    position: f64,
    accelerate_fill: bool,
    reduce_motion: bool,
    window: Option<FillAccelWindow>,
) -> f64 {
    if !accelerate_fill || reduce_motion {
        *fill_end_out = words.last().map(|w| w.end).unwrap_or(0.0);
        return compute_line_fill_frontier(prefix, widths, fade_width, words, position);
    }
    let segs = segments
        .get_or_insert_with(|| build_accelerated_fill_segments(prefix, widths, fade_width, words));
    let progress = position + ANIMATION_HEADSTART;
    let (natural, natural_end) = eval_word_fill_frontier(segs, progress);
    *fill_end_out = if natural_end > 0.0 {
        (natural_end - ANIMATION_HEADSTART).max(0.0)
    } else {
        0.0
    };
    let Some(win) = window else {
        return natural;
    };
    let (from, _) = eval_word_fill_frontier(segs, win.start + ANIMATION_HEADSTART);
    let full = total + fade_width;
    if from >= full {
        return natural;
    }
    *fill_end_out = win.end;
    if position < win.start {
        return natural;
    }
    from + (full - from) * clamp01((position - win.start) / FILL_ACCELERATION_DURATION)
}

pub fn line_fill_frontiers_for(
    lines: &[YourLyricLine],
    sung_ends: &[f64],
    index: usize,
    geo: &mut FillGeometry,
    words: &[YourLyricWord],
    position: f64,
    accelerate_fill: bool,
    reduce_motion: bool,
) -> Vec<f64> {
    let window = fill_acceleration_window_for(lines, sung_ends, index, words);
    if geo.runs.len() < 2 || !accelerate_fill || reduce_motion {
        let mut fill_end = geo.fill_end;
        let frontier = eval_single_frontier(
            &geo.prefix,
            &geo.widths,
            geo.total,
            geo.fade_width,
            &mut geo.fill_segments,
            &mut fill_end,
            words,
            position,
            accelerate_fill,
            reduce_motion,
            window,
        );
        geo.fill_end = fill_end;
        if geo.runs.is_empty() {
            return vec![frontier];
        }
        return geo.runs.iter().map(|run| frontier - run.start).collect();
    }

    if geo.run_geometries.is_none() {
        let mut run_geos: Vec<RunGeometry> = geo
            .runs
            .iter()
            .map(|run| RunGeometry {
                total: run.total,
                fade_width: geo.fade_width,
                prefix: Vec::new(),
                widths: Vec::new(),
                words: Vec::new(),
                fill_segments: None,
                fill_end: 0.0,
            })
            .collect();
        for (i, word) in words.iter().enumerate() {
            if let Some(frags) = geo.word_fragments.get(i) {
                for frag in frags {
                    if let Some(rg) = run_geos.get_mut(frag.run_index) {
                        rg.prefix.push(frag.offset);
                        rg.widths.push(frag.width);
                        rg.words.push(word.clone());
                    }
                }
            }
        }
        geo.run_geometries = Some(run_geos);
    }

    let mut max_fill_end = 0.0_f64;
    let mut frontiers = Vec::new();
    if let Some(run_geos) = geo.run_geometries.as_mut() {
        frontiers.reserve(run_geos.len());
        for rg in run_geos.iter_mut() {
            let mut fe = rg.fill_end;
            let f = eval_single_frontier(
                &rg.prefix,
                &rg.widths,
                rg.total,
                rg.fade_width,
                &mut rg.fill_segments,
                &mut fe,
                &rg.words,
                position,
                accelerate_fill,
                reduce_motion,
                window,
            );
            rg.fill_end = fe;
            max_fill_end = max_fill_end.max(fe);
            frontiers.push(f);
        }
    }
    geo.fill_end = max_fill_end;
    frontiers
}
