pub mod arabic;
pub mod cyrillic;
pub mod devanagari;
pub mod greek;
pub mod hebrew;
pub mod japanese;
pub mod korean;
pub mod thai;

use crate::parser::{LyricLine, LyricVerse, LyricWord};

pub fn needs_romanization(s: &str) -> bool {
    s.chars().any(|c| {
        korean::is_hangul_syllable(c)
            || korean::is_hangul_jamo(c)
            || japanese::is_kana_char(c)
            || cyrillic::is_cyrillic_char(c)
            || greek::is_greek_char(c)
            || arabic::is_arabic_char(c)
            || hebrew::is_hebrew_char(c)
            || devanagari::is_devanagari_char(c)
            || thai::is_thai_char(c)
    })
}

pub fn romanize_text(input: &str) -> String {
    if input.is_empty() {
        return String::new();
    }
    let chars: Vec<char> = input.chars().collect();
    let mut out = String::with_capacity(input.len() * 2);
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];

        if korean::is_hangul_syllable(c) {
            out.push_str(&korean::romanize_hangul_syllable(
                c,
                chars.get(i + 1).copied(),
            ));
            i += 1;
            continue;
        }

        if korean::is_hangul_jamo(c) {
            out.push_str(korean::romanize_hangul_jamo(c));
            i += 1;
            continue;
        }

        if let Some(hira) = japanese::to_hiragana(c) {
            if hira == 'っ' {
                if let Some(&next_c) = chars.get(i + 1) {
                    if let Some(next_hira) = japanese::to_hiragana(next_c) {
                        let next_rom = japanese::kana_digraph_or_single(
                            next_hira,
                            chars.get(i + 2).and_then(|&x| japanese::to_hiragana(x)),
                        )
                        .0;
                        if let Some(first_ch) = next_rom.chars().next() {
                            if first_ch.is_ascii_alphabetic() {
                                if next_rom.starts_with("ch") {
                                    out.push('t');
                                } else {
                                    out.push(first_ch);
                                }
                                i += 1;
                                continue;
                            }
                        }
                    }
                }
                out.push(c);
                i += 1;
                continue;
            }
            let next_hira = chars.get(i + 1).and_then(|&x| japanese::to_hiragana(x));
            let (rom, consumed) = japanese::kana_digraph_or_single(hira, next_hira);
            if !rom.is_empty() {
                out.push_str(rom);
                i += consumed;
                continue;
            }
        }

        if c == 'ー' {
            if let Some(last) = out.chars().last() {
                let lc = last.to_ascii_lowercase();
                if matches!(lc, 'a' | 'i' | 'u' | 'e' | 'o') {
                    out.push(lc);
                } else {
                    out.push('-');
                }
            } else {
                out.push('-');
            }
            i += 1;
            continue;
        }

        if cyrillic::is_cyrillic_char(c) {
            out.push_str(cyrillic::romanize_cyrillic(c));
            i += 1;
            continue;
        }

        if greek::is_greek_char(c) {
            let start = i;
            while i < chars.len() && greek::is_greek_char(chars[i]) {
                i += 1;
            }
            out.push_str(&greek::romanize_greek_word(&chars[start..i]));
            continue;
        }

        if arabic::is_arabic_char(c) {
            let start = i;
            while i < chars.len() && arabic::is_arabic_char(chars[i]) {
                i += 1;
            }
            out.push_str(&arabic::romanize_arabic_word(&chars[start..i]));
            continue;
        }

        if hebrew::is_hebrew_char(c) {
            let start = i;
            while i < chars.len() && hebrew::is_hebrew_char(chars[i]) {
                i += 1;
            }
            out.push_str(&hebrew::romanize_hebrew_word(&chars[start..i]));
            continue;
        }

        if devanagari::is_devanagari_char(c) {
            let start = i;
            while i < chars.len() && devanagari::is_devanagari_char(chars[i]) {
                i += 1;
            }
            out.push_str(&devanagari::romanize_devanagari_word(&chars[start..i]));
            continue;
        }

        if thai::is_thai_char(c) {
            let start = i;
            while i < chars.len() && thai::is_thai_char(chars[i]) {
                i += 1;
            }
            out.push_str(&thai::romanize_thai_segment(&chars[start..i]));
            continue;
        }

        out.push(c);
        i += 1;
    }
    out
}

fn romanize_words(words: &[LyricWord]) -> (Vec<LyricWord>, Option<String>) {
    let mut out_words = Vec::with_capacity(words.len());
    let mut joined = String::new();
    for (i, w) in words.iter().enumerate() {
        let rom = romanize_text(&w.content);
        joined.push_str(&rom);
        if w.has_trailing_whitespace && i + 1 < words.len() {
            joined.push(' ');
        }
        out_words.push(LyricWord {
            begin_ms: w.begin_ms,
            end_ms: w.end_ms,
            part_type: w.part_type.clone(),
            content: rom,
            has_trailing_whitespace: w.has_trailing_whitespace,
        });
    }
    let trimmed = joined.trim().to_owned();
    (out_words, (!trimmed.is_empty()).then_some(trimmed))
}

fn romanize_line(line: &mut LyricLine) -> bool {
    let mut any = false;
    if line.transliteration.is_empty()
        && line.transliteration_text.is_none()
        && needs_romanization(&line.content)
    {
        if !line.words.is_empty() {
            let (rw, rt) = romanize_words(&line.words);
            line.transliteration = rw;
            line.transliteration_text = rt;
            any = true;
        } else {
            let rom = romanize_text(&line.content);
            if !rom.trim().is_empty() && rom != line.content {
                line.transliteration_text = Some(rom.trim().to_owned());
                any = true;
            }
        }
    }
    if let Some(ref mut bg) = line.bg {
        if bg.transliteration.is_empty()
            && bg.transliteration_text.is_none()
            && needs_romanization(&bg.content)
        {
            if !bg.words.is_empty() {
                let (rw, rt) = romanize_words(&bg.words);
                bg.transliteration = rw;
                bg.transliteration_text = rt;
                any = true;
            } else {
                let rom = romanize_text(&bg.content);
                if !rom.trim().is_empty() && rom != bg.content {
                    bg.transliteration_text = Some(rom.trim().to_owned());
                    any = true;
                }
            }
        }
    }
    any
}

pub fn apply_offline_romanization(lines: &mut [LyricLine], verses: &mut [LyricVerse]) -> bool {
    let mut any = false;
    for l in lines.iter_mut() {
        if romanize_line(l) {
            any = true;
        }
    }
    for v in verses.iter_mut() {
        for l in v.lines.iter_mut() {
            romanize_line(l);
        }
    }
    any
}
