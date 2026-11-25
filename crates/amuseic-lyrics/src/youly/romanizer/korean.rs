pub fn is_hangul_syllable(c: char) -> bool {
    (0xAC00..=0xD7A3).contains(&(c as u32))
}

pub fn is_hangul_jamo(c: char) -> bool {
    (0x3131..=0x318E).contains(&(c as u32))
}

pub fn romanize_hangul_syllable(c: char, next_char: Option<char>) -> String {
    let s_idx = (c as u32 - 0xAC00) as usize;
    let cho = s_idx / 588;
    let jung = (s_idx % 588) / 28;
    let jong = s_idx % 28;
    const CHO: [&str; 19] = [
        "g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t",
        "p", "h",
    ];
    const JUNG: [&str; 21] = [
        "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo",
        "we", "wi", "yu", "eu", "ui", "i",
    ];
    const JONG: [&str; 28] = [
        "", "k", "k", "ks", "n", "nj", "nh", "t", "l", "lk", "lm", "lb", "ls", "lt", "lp", "lh",
        "m", "p", "ps", "t", "t", "ng", "t", "t", "k", "t", "p", "t",
    ];
    const JONG_LIAISON: [&str; 28] = [
        "", "g", "kk", "ks", "n", "nj", "nh", "d", "r", "lg", "lm", "lb", "ls", "lt", "lp", "lh",
        "m", "b", "ps", "s", "ss", "ng", "j", "ch", "k", "t", "p", "h",
    ];

    let mut res = String::with_capacity(6);
    res.push_str(CHO[cho]);
    res.push_str(JUNG[jung]);
    if jong > 0 {
        let use_liaison = next_char
            .is_some_and(|nc| is_hangul_syllable(nc) && ((nc as u32 - 0xAC00) / 588) == 11);
        res.push_str(if use_liaison {
            JONG_LIAISON[jong]
        } else {
            JONG[jong]
        });
    }
    res
}

pub fn romanize_hangul_jamo(c: char) -> &'static str {
    match c {
        'ㄱ' => "g",
        'ㄲ' => "kk",
        'ㄴ' => "n",
        'ㄷ' => "d",
        'ㄸ' => "tt",
        'ㄹ' => "r",
        'ㅁ' => "m",
        'ㅂ' => "b",
        'ㅃ' => "pp",
        'ㅅ' => "s",
        'ㅆ' => "ss",
        'ㅇ' => "",
        'ㅈ' => "j",
        'ㅉ' => "jj",
        'ㅊ' => "ch",
        'ㅋ' => "k",
        'ㅌ' => "t",
        'ㅍ' => "p",
        'ㅎ' => "h",
        'ㅏ' => "a",
        'ㅐ' => "ae",
        'ㅑ' => "ya",
        'ㅒ' => "yae",
        'ㅓ' => "eo",
        'ㅔ' => "e",
        'ㅕ' => "yeo",
        'ㅖ' => "ye",
        'ㅗ' => "o",
        'ㅘ' => "wa",
        'ㅙ' => "wae",
        'ㅚ' => "oe",
        'ㅛ' => "yo",
        'ㅜ' => "u",
        'ㅝ' => "wo",
        'ㅞ' => "we",
        'ㅟ' => "wi",
        'ㅠ' => "yu",
        'ㅡ' => "eu",
        'ㅢ' => "ui",
        'ㅣ' => "i",
        _ => "",
    }
}
