use std::collections::HashMap;

use super::constants::*;
use super::text_classify::YourLyricLine;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InterludeGap {
    pub before: usize,
    pub start: f64,
    pub end: f64,
}

pub fn find_interlude_gaps(lines: &[YourLyricLine]) -> Vec<InterludeGap> {
    let mut gaps = Vec::new();
    let mut max_end = 0.0_f64;

    for (index, line) in lines.iter().enumerate() {
        if line.is_credit {
            continue;
        }
        if (index == 0 || max_end > 0.0) && (line.time - max_end >= MIN_INTERLUDE_GAP) {
            gaps.push(InterludeGap {
                before: index,
                start: max_end,
                end: line.time - INTERLUDE_TAIL,
            });
        }
        if let Some(end) = line.end {
            if end.is_finite() && end > line.time {
                max_end = max_end.max(end);
            }
        }
    }

    gaps
}

pub fn line_fill_done(line: &YourLyricLine, fallback: f64) -> f64 {
    let mut done = f64::NEG_INFINITY;
    for w in &line.words {
        if w.end.is_finite() {
            done = done.max(w.end);
        }
    }
    if done.is_finite() {
        done.max(line.time)
    } else {
        fallback
    }
}

pub fn line_end_time(line: Option<&YourLyricLine>, fallback: f64) -> f64 {
    let Some(line) = line else {
        return fallback;
    };
    if let Some(end) = line.end {
        if end.is_finite() && end > line.time {
            return end;
        }
    }
    if let Some(last) = line.words.last() {
        return last.end;
    }
    fallback
}

pub fn effective_start_at(lines: &[YourLyricLine], index: usize, headstart: f64) -> f64 {
    let line = &lines[index];
    if line.is_credit || index == 0 {
        return line.time;
    }
    let previous = &lines[index - 1];
    let Some(prev_end) = previous.end else {
        return line.time;
    };
    if !prev_end.is_finite() || prev_end <= previous.time {
        return line.time;
    }
    let gap = line.time - prev_end;
    if gap >= 1.0 {
        return line.time - 1.0;
    }
    if gap > 0.0 {
        let lead = headstart.min((prev_end - previous.time) / 2.0);
        return (line.time - 1.0).max((prev_end - lead).min(line_fill_done(previous, prev_end)));
    }
    line.time
}

pub fn effective_starts_for(lines: &[YourLyricLine], headstart: f64) -> Vec<f64> {
    (0..lines.len())
        .map(|i| effective_start_at(lines, i, headstart))
        .collect()
}

pub fn boundary_ends_for(lines: &[YourLyricLine]) -> Vec<f64> {
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            if let Some(end) = line.end {
                if end.is_finite() && end > line.time {
                    return end;
                }
            }
            if let Some(next) = lines.get(index + 1) {
                next.time.max(line.time)
            } else {
                f64::INFINITY
            }
        })
        .collect()
}

pub fn sung_ends_for(lines: &[YourLyricLine], boundaries: &[f64]) -> Vec<f64> {
    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let boundary = boundaries[index];
            if let Some(end) = line.end {
                if end.is_finite() && end > line.time {
                    return end;
                }
            }
            if !line.words.is_empty() {
                return boundary;
            }
            boundary.min(line.time + MAX_END_TIME_OFFSET)
        })
        .collect()
}

pub fn focus_ends_for(
    lines: &[YourLyricLine],
    boundary_ends: &[f64],
    starts: &[f64],
) -> Vec<f64> {
    (0..lines.len())
        .map(|index| {
            if let (Some(next), Some(&move_at)) = (lines.get(index + 1), starts.get(index + 1)) {
                if move_at.is_finite() && move_at < next.time {
                    return boundary_ends[index].min(move_at);
                }
            }
            boundary_ends[index]
        })
        .collect()
}

pub fn active_index_at(starts: &[f64], position: f64) -> isize {
    if starts.is_empty() {
        return -1;
    }
    let mut low: isize = 0;
    let mut high: isize = (starts.len() as isize) - 1;
    let mut active: isize = -1;

    while low <= high {
        let middle = (low + high) >> 1;
        if starts[middle as usize] <= position {
            active = middle;
            low = middle + 1;
        } else {
            high = middle - 1;
        }
    }
    active
}

pub fn active_indices_at(starts: &[f64], ends: &[f64], position: f64) -> Vec<usize> {
    let last = active_index_at(starts, position);
    if last < 0 {
        return Vec::new();
    }
    let last_u = last as usize;
    let mut indices = vec![last_u];
    let mut index = last - 1;
    while index >= 0 && indices.len() < 2 {
        let u = index as usize;
        if ends[u] > position {
            indices.insert(0, u);
        }
        index -= 1;
    }
    indices
}

pub fn primary_lyric_index(lines: &[YourLyricLine], indices: &[usize], position: f64) -> isize {
    let mut latest_lead: isize = indices.last().copied().map(|i| i as isize).unwrap_or(-1);
    for &index in indices {
        let Some(line) = lines.get(index) else {
            continue;
        };
        if line.is_background {
            continue;
        }
        latest_lead = index as isize;
        let mut word_end = f64::NEG_INFINITY;
        for w in &line.words {
            if w.end.is_finite() {
                word_end = word_end.max(w.end);
            }
        }
        let lead_end = if word_end.is_finite() {
            Some(word_end)
        } else {
            line.lead_end.or(line.end)
        };
        match lead_end {
            None => return index as isize,
            Some(le) if !le.is_finite() || position < le => return index as isize,
            _ => {}
        }
    }
    latest_lead
}

pub fn compute_duet_flags(lines: &[YourLyricLine], boundary_ends: &[f64]) -> Vec<bool> {
    let mut sides: HashMap<&str, usize> = HashMap::new();
    for line in lines {
        if let Some(voice) = line.voice.as_deref() {
            if !voice.is_empty() && !sides.contains_key(voice) {
                let next_side = sides.len();
                sides.insert(voice, next_side);
            }
        }
    }

    lines
        .iter()
        .enumerate()
        .map(|(index, line)| {
            let side = if let Some(opp) = line.opposite_aligned {
                usize::from(opp)
            } else if let Some(voice) = line.voice.as_deref() {
                if let Some(&s) = sides.get(voice) {
                    s
                } else {
                    0
                }
            } else if sides.is_empty() && index > 0 && line.time < boundary_ends[index - 1] {
                1
            } else {
                0
            };
            !line.is_credit && (side % 2 == 1)
        })
        .collect()
}
