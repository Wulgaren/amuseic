pub fn is_hebrew_char(c: char) -> bool {
    (0x0590..=0x05FF).contains(&(c as u32))
}

fn hebrew_consonant(c: char) -> Option<&'static str> {
    match c {
        'א' | 'ע' => Some(""),
        'ב' => Some("v"),
        'ג' => Some("g"),
        'ד' => Some("d"),
        'ה' => Some("h"),
        'ו' => Some("v"),
        'ז' => Some("z"),
        'ח' => Some("ch"),
        'ט' => Some("t"),
        'י' => Some("y"),
        'ך' | 'כ' => Some("kh"),
        'ל' => Some("l"),
        'ם' | 'מ' => Some("m"),
        'ן' | 'נ' => Some("n"),
        'ס' => Some("s"),
        'ף' | 'פ' => Some("f"),
        'ץ' | 'צ' => Some("tz"),
        'ק' => Some("k"),
        'ר' => Some("r"),
        'ש' => Some("sh"),
        'ת' => Some("t"),
        _ => None,
    }
}

fn hebrew_vowel(c: char) -> Option<&'static str> {
    match c {
        '\u{05B0}' => Some("e"),
        '\u{05B1}' => Some("e"),
        '\u{05B2}' => Some("a"),
        '\u{05B3}' => Some("o"),
        '\u{05B4}' => Some("i"),
        '\u{05B5}' => Some("e"),
        '\u{05B6}' => Some("e"),
        '\u{05B7}' => Some("a"),
        '\u{05B8}' => Some("a"),
        '\u{05B9}' | '\u{05BA}' => Some("o"),
        '\u{05BB}' => Some("u"),
        '\u{05C7}' => Some("o"),
        _ => None,
    }
}

pub fn romanize_hebrew_word(chars: &[char]) -> String {
    let has_niqqud = chars
        .iter()
        .any(|&c| (0x05B0..=0x05C7).contains(&(c as u32)));
    let len = chars.len();
    if has_niqqud {
        let mut res = String::with_capacity(len * 2);
        let mut i = 0usize;
        while i < len {
            let c = chars[i];
            if (0x0591..=0x05AF).contains(&(c as u32)) || hebrew_vowel(c).is_some() {
                i += 1;
                continue;
            }
            let Some(mut base) = hebrew_consonant(c).map(str::to_string) else {
                res.push(c);
                i += 1;
                continue;
            };
            let mut has_dagesh = false;
            let mut is_shin = true;
            let mut vowel = "";
            let mut j = i + 1;
            while j < len {
                let m = chars[j];
                if (0x0591..=0x05AF).contains(&(m as u32)) {
                    j += 1;
                } else if m == '\u{05BC}' {
                    has_dagesh = true;
                    j += 1;
                } else if m == '\u{05C1}' {
                    is_shin = true;
                    j += 1;
                } else if m == '\u{05C2}' {
                    is_shin = false;
                    j += 1;
                } else if let Some(v) = hebrew_vowel(m) {
                    vowel = v;
                    j += 1;
                } else {
                    break;
                }
            }
            if c == 'ש' {
                base = if is_shin { "sh" } else { "s" }.to_string();
            }
            if has_dagesh {
                match c {
                    'ב' => base = "b".to_string(),
                    'כ' | 'ך' => base = "k".to_string(),
                    'פ' | 'ף' => base = "p".to_string(),
                    'ו' => {
                        base = "u".to_string();
                        vowel = "";
                    }
                    _ => {}
                }
            }
            if c == 'ו'
                && !has_dagesh
                && (vowel == "o"
                    || (vowel.is_empty() && (res.ends_with('o') || res.ends_with('u'))))
            {
                base.clear();
            }
            if c == 'י' && vowel.is_empty() && (res.ends_with('i') || res.ends_with('e')) {
                base.clear();
            }
            if vowel == "e" && j >= len {
                vowel = "";
            }
            res.push_str(&base);
            res.push_str(vowel);
            i = j;
        }
        return res;
    }

    let word: String = chars.iter().collect();
    let dict_match = match word.as_str() {
        "שלום" => Some("shalom"),
        "תודה" => Some("toda"),
        "אהבה" => Some("ahava"),
        "אתה" => Some("ata"),
        "את" => Some("at"),
        "אני" => Some("ani"),
        "אנחנו" => Some("anachnu"),
        "הוא" => Some("hu"),
        "היא" => Some("hi"),
        "לא" => Some("lo"),
        "כן" => Some("ken"),
        "יום" => Some("yom"),
        "לילה" => Some("layla"),
        "שיר" => Some("shir"),
        "לב" => Some("lev"),
        "עולם" => Some("olam"),
        "תמיד" => Some("tamid"),
        "עכשיו" => Some("akhshav"),
        "חיים" => Some("chayim"),
        "שמש" => Some("shemesh"),
        "אור" => Some("or"),
        "זמן" => Some("zman"),
        _ => None,
    };
    if let Some(m) = dict_match {
        return m.to_string();
    }

    let mut res = String::with_capacity(len * 2);
    for (i, &c) in chars.iter().enumerate() {
        let base = match c {
            'ו' => {
                if i == 0 {
                    "v"
                } else {
                    "o"
                }
            }
            'י' => {
                if i == 0 {
                    "y"
                } else {
                    "i"
                }
            }
            'א' if i == 0 => "a",
            'ה' if i + 1 == len => "a",
            _ => hebrew_consonant(c).unwrap_or(""),
        };
        if !base.is_empty() || hebrew_consonant(c).is_some() {
            res.push_str(base);
        } else {
            res.push(c);
        }
    }
    res
}
