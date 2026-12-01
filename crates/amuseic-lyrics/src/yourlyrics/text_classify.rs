use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YourLyricWord {
    pub time: f64,
    pub end: f64,
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct YourLyricLine {
    pub time: f64,
    pub end: Option<f64>,
    pub lead_end: Option<f64>,
    pub text: String,
    pub words: Vec<YourLyricWord>,
    pub voice: Option<String>,
    #[serde(default)]
    pub opposite_aligned: Option<bool>,
    pub is_background: bool,
    pub background_text: Option<String>,
    pub background_words: Vec<YourLyricWord>,
    pub background_before: bool,
    pub is_credit: bool,
    pub credit_label: Option<String>,
    pub credit_url: Option<String>,
    pub translation: Option<String>,
    pub pronunciation: Option<String>,
    #[serde(default)]
    pub pronunciation_words: Vec<YourLyricWord>,
    pub word_pronunciations: Vec<String>,
    #[serde(default)]
    pub bg_translation: Option<String>,
    #[serde(default)]
    pub bg_pronunciation: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharMotionMode {
    None,
    Rise,
}

#[inline]
fn is_cjk_char(c: char) -> bool {
    let u = c as u32;
    (0x3400..=0x4DBF).contains(&u)
        || (0x4E00..=0x9FFF).contains(&u)
        || (0x3040..=0x30FF).contains(&u)
        || (0xAC00..=0xD7AF).contains(&u)
}

#[inline]
fn is_han_kana_char(c: char) -> bool {
    let u = c as u32;
    (0x3400..=0x4DBF).contains(&u)
        || (0x4E00..=0x9FFF).contains(&u)
        || (0x3040..=0x30FF).contains(&u)
}

#[inline]
fn is_rtl_script_char(c: char) -> bool {
    let u = c as u32;
    (0x0590..=0x08FF).contains(&u)
        || (0xFB1D..=0xFDFF).contains(&u)
        || (0xFE70..=0xFEFC).contains(&u)
}

#[inline]
fn is_rtl_letter_char(c: char) -> bool {
    let u = c as u32;
    (0x0590..=0x08FF).contains(&u)
}

#[inline]
fn is_latin_letter_char(c: char) -> bool {
    let u = c as u32;
    (b'A' as u32..=b'Z' as u32).contains(&u)
        || (b'a' as u32..=b'z' as u32).contains(&u)
        || (0x00C0..=0x024F).contains(&u)
}

#[inline]
fn is_arabic_script_char(c: char) -> bool {
    let u = c as u32;
    (0x0600..=0x06FF).contains(&u)
        || (0x0750..=0x077F).contains(&u)
        || (0x08A0..=0x08FF).contains(&u)
        || (0xFB50..=0xFDFF).contains(&u)
        || (0xFE70..=0xFEFC).contains(&u)
}

pub fn has_cjk(text: &str) -> bool {
    text.chars().any(is_cjk_char)
}

pub fn has_han_kana(text: &str) -> bool {
    text.chars().any(is_han_kana_char)
}

pub fn has_rtl_script(text: &str) -> bool {
    text.chars().any(is_rtl_script_char)
}

pub fn has_arabic_script(text: &str) -> bool {
    text.chars().any(is_arabic_script_char)
}

pub fn lyric_is_rtl(text: &str) -> bool {
    let rtl = text.chars().filter(|&c| is_rtl_letter_char(c)).count();
    if rtl == 0 {
        return false;
    }
    let latin = text.chars().filter(|&c| is_latin_letter_char(c)).count();
    rtl >= latin
}

pub fn character_motion_mode(text: &str) -> CharMotionMode {
    if has_rtl_script(text) {
        return CharMotionMode::None;
    }
    let count = text.trim().chars().count();
    if count == 0 {
        return CharMotionMode::None;
    }
    if has_cjk(text) {
        return if count > 1 {
            CharMotionMode::Rise
        } else {
            CharMotionMode::None
        };
    }
    CharMotionMode::None
}

pub fn word_allows_break(text: &str) -> bool {
    if has_rtl_script(text) {
        return false;
    }
    text.trim().encode_utf16().count() >= 16 || has_cjk(text)
}

pub fn chunk_lyric_words(words: &[YourLyricWord]) -> Vec<Vec<usize>> {
    let mut chunks: Vec<Vec<usize>> = Vec::new();
    let mut group: Vec<usize> = Vec::new();

    let flush = |chunks: &mut Vec<Vec<usize>>, group: &mut Vec<usize>| {
        if !group.is_empty() {
            chunks.push(std::mem::take(group));
        }
    };

    for (idx, word) in words.iter().enumerate() {
        let text = word.text.as_str();
        let blank = text.trim().is_empty();
        let cjk = has_han_kana(text);
        let leading_ws = text.chars().next().is_some_and(|c| c.is_whitespace());

        if blank || cjk || leading_ws {
            flush(&mut chunks, &mut group);
        }
        if blank || cjk {
            chunks.push(vec![idx]);
            continue;
        }

        group.push(idx);
        let trailing_ws = text.chars().last().is_some_and(|c| c.is_whitespace());
        if trailing_ws {
            flush(&mut chunks, &mut group);
        }
    }
    flush(&mut chunks, &mut group);
    chunks
}

pub fn merge_chunk(words: &[YourLyricWord], indices: &[usize]) -> YourLyricWord {
    let mut time = f64::INFINITY;
    let mut end = f64::NEG_INFINITY;
    let mut text = String::new();
    for &idx in indices {
        let w = &words[idx];
        time = time.min(w.time);
        end = end.max(w.end);
        text.push_str(&w.text);
    }
    YourLyricWord { time, end, text }
}

pub fn should_emphasize(word: &YourLyricWord) -> bool {
    let trimmed = word.text.trim();
    let utf16_len = trimmed.encode_utf16().count();
    let duration_ms = (word.end - word.time) * 1000.0;
    if utf16_len == 0 || utf16_len > 7 || duration_ms < 1000.0 {
        return false;
    }
    duration_ms >= 1000.0 || utf16_len < 5
}

pub fn group_background_lines(lines: Vec<YourLyricLine>) -> Vec<YourLyricLine> {
    let mut grouped: Vec<YourLyricLine> = Vec::with_capacity(lines.len());
    let mut has_prev_main = false;
    let mut attached = false;

    for line in lines {
        if !line.is_background {
            let mut main = line;
            if main.lead_end.is_none() {
                main.lead_end = main.end;
            }
            grouped.push(main);
            has_prev_main = true;
            attached = false;
            continue;
        }

        if has_prev_main && !attached {
            if let Some(prev) = grouped.last_mut() {
                let raw_bg = line
                    .background_text
                    .as_deref()
                    .unwrap_or(line.text.as_str());
                let collapsed: String = raw_bg.split_whitespace().collect::<Vec<_>>().join(" ");
                let words = line.background_words;
                if !collapsed.is_empty() {
                    match &mut prev.background_text {
                        Some(existing) if !existing.is_empty() => {
                            existing.push(' ');
                            existing.push_str(&collapsed);
                        }
                        slot => *slot = Some(collapsed),
                    }
                }
                let first_main = prev.words.first().map(|w| w.time).unwrap_or(prev.time);
                let first_bg = words.first().map(|w| w.time).unwrap_or(line.time);
                if first_bg < first_main - 0.001 {
                    prev.background_before = true;
                }

                let mut bg_start = line.time;
                for w in &words {
                    bg_start = bg_start.min(w.time);
                }
                if bg_start < prev.time {
                    prev.time = bg_start;
                }

                let main_end = prev.end.unwrap_or(prev.time);
                let mut bg_end = line.end.unwrap_or(line.time);
                for w in &words {
                    bg_end = bg_end.max(w.end);
                }
                if bg_end > main_end {
                    prev.end = Some(bg_end);
                }

                if !words.is_empty() {
                    prev.background_words.extend(words);
                }
                attached = true;
                continue;
            }
        }

        // Promote lone or second consecutive background line to a normal lyric.
        let mut promoted = line;
        promoted.is_background = false;
        promoted.background_text = None;
        if promoted.words.is_empty() && !promoted.background_words.is_empty() {
            promoted.words = std::mem::take(&mut promoted.background_words);
        } else {
            promoted.background_words.clear();
        }
        grouped.push(promoted);
        has_prev_main = true;
        attached = false;
    }

    grouped
}
