pub fn is_arabic_char(c: char) -> bool {
    let u = c as u32;
    (0x0600..=0x06FF).contains(&u)
        || (0x0750..=0x077F).contains(&u)
        || (0x08A0..=0x08FF).contains(&u)
}

fn is_arabic_haraka(c: char) -> bool {
    matches!(
        c,
        '\u{064B}'
            | '\u{064C}'
            | '\u{064D}'
            | '\u{064E}'
            | '\u{064F}'
            | '\u{0650}'
            | '\u{0651}'
            | '\u{0652}'
            | '\u{0670}'
    )
}

fn arabic_sun_letter(c: char) -> Option<&'static str> {
    match c {
        'ت' => Some("t"),
        'ث' => Some("th"),
        'د' => Some("d"),
        'ذ' => Some("dh"),
        'ر' => Some("r"),
        'ز' => Some("z"),
        'س' => Some("s"),
        'ش' => Some("sh"),
        'ص' => Some("s"),
        'ض' => Some("d"),
        'ط' => Some("t"),
        'ظ' => Some("z"),
        'ل' => Some("l"),
        'ن' => Some("n"),
        _ => None,
    }
}

fn arabic_char_map(c: char) -> Option<&'static str> {
    match c {
        'ء' | 'ؤ' | 'ئ' | 'ع' => Some("'"),
        'آ' => Some("aa"),
        'أ' | 'ا' | 'ٱ' | 'ى' => Some("a"),
        'إ' => Some("i"),
        '\u{0670}' => Some("aa"),
        'ب' => Some("b"),
        'ة' => Some("a"),
        'ت' => Some("t"),
        'ث' => Some("th"),
        'ج' => Some("j"),
        'ح' => Some("h"),
        'خ' => Some("kh"),
        'د' => Some("d"),
        'ذ' => Some("dh"),
        'ر' => Some("r"),
        'ز' => Some("z"),
        'س' => Some("s"),
        'ش' => Some("sh"),
        'ص' => Some("s"),
        'ض' => Some("d"),
        'ط' => Some("t"),
        'ظ' => Some("z"),
        'غ' => Some("gh"),
        'ـ' => Some(""),
        'ف' => Some("f"),
        'ق' => Some("q"),
        'ك' => Some("k"),
        'ل' => Some("l"),
        'م' => Some("m"),
        'ن' => Some("n"),
        'ه' => Some("h"),
        'و' => Some("w"),
        'ي' => Some("y"),
        '٠' => Some("0"),
        '١' => Some("1"),
        '٢' => Some("2"),
        '٣' => Some("3"),
        '٤' => Some("4"),
        '٥' => Some("5"),
        '٦' => Some("6"),
        '٧' => Some("7"),
        '٨' => Some("8"),
        '٩' => Some("9"),
        '،' => Some(","),
        '؛' => Some(";"),
        '؟' => Some("?"),
        _ => None,
    }
}

pub fn romanize_arabic_word(chars: &[char]) -> String {
    let bare: String = chars
        .iter()
        .copied()
        .filter(|&c| !is_arabic_haraka(c) && c != 'ـ')
        .collect();
    if bare == "الله" {
        return "Allah".to_string();
    }

    let len = chars.len();
    let mut res = String::with_capacity(len * 2);
    let mut i = 0usize;
    let mut has_sun_prefix = false;

    if len >= 3 && (chars[0] == 'ا' || chars[0] == 'ٱ') {
        let mut k = 1;
        while k < len && is_arabic_haraka(chars[k]) {
            k += 1;
        }
        if k < len && chars[k] == 'ل' {
            k += 1;
            while k < len && chars[k] == '\u{0652}' {
                k += 1;
            }
            if k < len && !is_arabic_haraka(chars[k]) {
                if let Some(sun) = arabic_sun_letter(chars[k]) {
                    res.push('a');
                    res.push_str(sun);
                    res.push('-');
                    has_sun_prefix = true;
                } else {
                    res.push_str("al-");
                }
                i = k;
            }
        }
    }

    let has_tashkeel = chars.iter().any(|&c| is_arabic_haraka(c));
    while i < len {
        let c = chars[i];
        if is_arabic_haraka(c) {
            i += 1;
            continue;
        }
        let mut base = arabic_char_map(c).unwrap_or("").to_string();
        if base.is_empty() && arabic_char_map(c).is_none() {
            res.push(c);
            i += 1;
            continue;
        }

        let mut vowel = String::new();
        let mut has_shaddah = false;
        let mut explicit_sukun = false;
        let mut j = i + 1;
        while j < len && is_arabic_haraka(chars[j]) {
            match chars[j] {
                '\u{0651}' => has_shaddah = true,
                '\u{0652}' => {
                    explicit_sukun = true;
                    vowel.clear();
                }
                '\u{064B}' => vowel = "an".to_string(),
                '\u{064C}' => vowel = "un".to_string(),
                '\u{064D}' => vowel = "in".to_string(),
                '\u{064E}' => vowel = "a".to_string(),
                '\u{064F}' => vowel = "u".to_string(),
                '\u{0650}' => vowel = "i".to_string(),
                '\u{0670}' => vowel = "aa".to_string(),
                _ => {}
            }
            j += 1;
        }

        if has_sun_prefix {
            has_shaddah = false;
            has_sun_prefix = false;
        }

        if has_shaddah && !base.is_empty() {
            base = format!("{base}{base}");
        }

        if !has_tashkeel && vowel.is_empty() && !explicit_sukun && j < len {
            let next_c = chars[j];
            if !matches!(c, 'ا' | 'و' | 'ي' | 'ى' | 'ء')
                && !matches!(next_c, 'ا' | 'و' | 'ي' | 'ى' | 'ة')
            {
                vowel = "a".to_string();
            }
        }

        if j < len {
            let next_c = chars[j];
            let glide_bare =
                !(j + 1 < len && is_arabic_haraka(chars[j + 1]) && chars[j + 1] != '\u{0652}');
            if vowel == "a" && (next_c == 'ا' || next_c == 'ى') {
                vowel = if next_c == 'ا' { "aa" } else { "a" }.to_string();
                j += 1;
            } else if vowel == "i" && next_c == 'ي' && glide_bare {
                vowel = "ii".to_string();
                j += 1;
            } else if vowel == "u" && next_c == 'و' && glide_bare {
                vowel = "uu".to_string();
                j += 1;
            } else if vowel == "an" && (next_c == 'ا' || next_c == 'ى') {
                j += 1;
            }
        }

        if (c == 'ا' || c == 'ٱ') && matches!(vowel.as_str(), "a" | "i" | "u") {
            base.clear();
        } else if c == 'ع' && !vowel.is_empty() {
            base = format!("'{vowel}");
            vowel.clear();
        } else if c == 'ة' && vowel.is_empty() {
            if res.ends_with('a') {
                base.clear();
            } else {
                base = "a".to_string();
            }
        } else if c == 'ى' {
            base = if res.ends_with('a') {
                String::new()
            } else {
                "a".to_string()
            };
            vowel.clear();
        }

        res.push_str(&base);
        res.push_str(&vowel);
        i = j;
    }
    res
}
