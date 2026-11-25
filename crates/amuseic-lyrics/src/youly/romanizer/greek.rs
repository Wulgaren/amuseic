pub fn is_greek_char(c: char) -> bool {
    let u = c as u32;
    (0x0370..=0x03FF).contains(&u) || (0x1F00..=0x1FFF).contains(&u)
}

fn normalize_polytonic_greek(c: char) -> char {
    match c {
        'ἀ'..='ἇ' | 'ὰ' | 'ά' | 'ᾀ'..='ᾇ' | 'ᾰ' | 'ᾱ' | 'ᾲ' | 'ᾳ' | 'ᾴ' | 'ᾶ' | 'ᾷ' => {
            'α'
        }
        'Ἀ'..='Ἇ' | 'ᾈ'..='ᾏ' | 'Ᾰ'..='Ά' | 'ᾼ' => 'Α',
        'ἐ'..='ἕ' | 'ὲ' | 'έ' => 'ε',
        'Ἐ'..='Ἕ' | 'Ὲ' | 'Έ' => 'Ε',
        'ἠ'..='ἧ' | 'ὴ' | 'ή' | 'ᾐ'..='ᾗ' | 'ῂ' | 'ῃ' | 'ῄ' | 'ῆ' | 'ῇ' => 'η',
        'Ἠ'..='Ἧ' | 'ᾘ'..='ᾟ' | 'Ὴ' | 'Ή' | 'ῌ' => 'Η',
        'ἰ'..='ἷ' | 'ὶ' | 'ί' | 'ῐ' | 'ῑ' | 'ῒ' | 'ΐ' | 'ῖ' | 'ῗ' => 'ι',
        'Ἰ'..='Ἷ' | 'Ῐ'..='Ί' => 'Ι',
        'ὀ'..='ὅ' | 'ὸ' | 'ό' => 'ο',
        'Ὀ'..='Ὅ' | 'Ὸ' | 'Ό' => 'Ο',
        'ὐ'..='ὗ' | 'ὺ' | 'ύ' | 'ῠ' | 'ῡ' | 'ῢ' | 'ΰ' | 'ῦ' | 'ῧ' => 'υ',
        'Ὑ' | 'Ὓ' | 'Ὕ' | 'Ὗ' | 'Ῠ'..='Ύ' => 'Υ',
        'ὠ'..='ὧ' | 'ὼ' | 'ώ' | 'ᾠ'..='ᾧ' | 'ῲ' | 'ῳ' | 'ῴ' | 'ῶ' | 'ῷ' => 'ω',
        'Ὠ'..='Ὧ' | 'ᾨ'..='ᾯ' | 'Ὼ' | 'Ώ' | 'ῼ' => 'Ω',
        'ῤ' | 'ῥ' => 'ρ',
        'Ῥ' => 'Ρ',
        _ => c,
    }
}

fn strip_greek_accent(c: char) -> (char, bool) {
    match normalize_polytonic_greek(c) {
        'Α' | 'Ά' => ('α', true),
        'α' | 'ά' => ('α', false),
        'Ε' | 'Έ' => ('ε', true),
        'ε' | 'έ' => ('ε', false),
        'Η' | 'Ή' => ('η', true),
        'η' | 'ή' => ('η', false),
        'Ι' | 'Ί' | 'Ϊ' => ('ι', true),
        'ι' | 'ί' | 'ϊ' | 'ΐ' => ('ι', false),
        'Ο' | 'Ό' => ('ο', true),
        'ο' | 'ό' => ('ο', false),
        'Υ' | 'Ύ' | 'Ϋ' => ('υ', true),
        'υ' | 'ύ' | 'ϋ' | 'ΰ' => ('υ', false),
        'Ω' | 'Ώ' => ('ω', true),
        'ω' | 'ώ' => ('ω', false),
        'Β' => ('β', true),
        'β' => ('β', false),
        'Γ' => ('γ', true),
        'γ' => ('γ', false),
        'Δ' => ('δ', true),
        'δ' => ('δ', false),
        'Ζ' => ('ζ', true),
        'ζ' => ('ζ', false),
        'Θ' => ('θ', true),
        'θ' => ('θ', false),
        'Κ' => ('κ', true),
        'κ' => ('κ', false),
        'Λ' => ('λ', true),
        'λ' => ('λ', false),
        'Μ' => ('μ', true),
        'μ' => ('μ', false),
        'Ν' => ('ν', true),
        'ν' => ('ν', false),
        'Ξ' => ('ξ', true),
        'ξ' => ('ξ', false),
        'Π' => ('π', true),
        'π' => ('π', false),
        'Ρ' => ('ρ', true),
        'ρ' => ('ρ', false),
        'Σ' => ('σ', true),
        'σ' | 'ς' => ('σ', false),
        'Τ' => ('τ', true),
        'τ' => ('τ', false),
        'Φ' => ('φ', true),
        'φ' => ('φ', false),
        'Χ' => ('χ', true),
        'χ' => ('χ', false),
        'Ψ' => ('ψ', true),
        'ψ' => ('ψ', false),
        other => (other, false),
    }
}

fn is_greek_voiced(c: char) -> bool {
    let (base, _) = strip_greek_accent(c);
    matches!(
        base,
        'α' | 'ε' | 'η' | 'ι' | 'ο' | 'υ' | 'ω' | 'β' | 'γ' | 'δ' | 'ζ' | 'λ' | 'μ' | 'ν' | 'ρ'
    )
}

pub fn romanize_greek_word(chars: &[char]) -> String {
    let mut res = String::with_capacity(chars.len() * 2);
    let len = chars.len();
    let mut i = 0usize;
    while i < len {
        let (lc, is_upper) = strip_greek_accent(chars[i]);
        let next = chars.get(i + 1).map(|&nc| strip_greek_accent(nc).0);

        match (lc, next) {
            ('α', Some('ι')) => {
                res.push_str(if is_upper { "E" } else { "e" });
                i += 2;
                continue;
            }
            ('ε' | 'ο' | 'υ', Some('ι')) => {
                res.push_str(if is_upper { "I" } else { "i" });
                i += 2;
                continue;
            }
            ('α', Some('υ')) => {
                let v = chars.get(i + 2).copied().is_some_and(is_greek_voiced);
                res.push_str(match (is_upper, v) {
                    (true, true) => "Av",
                    (true, false) => "Af",
                    (false, true) => "av",
                    (false, false) => "af",
                });
                i += 2;
                continue;
            }
            ('ε', Some('υ')) => {
                let v = chars.get(i + 2).copied().is_some_and(is_greek_voiced);
                res.push_str(match (is_upper, v) {
                    (true, true) => "Ev",
                    (true, false) => "Ef",
                    (false, true) => "ev",
                    (false, false) => "ef",
                });
                i += 2;
                continue;
            }
            ('η', Some('υ')) => {
                let v = chars.get(i + 2).copied().is_some_and(is_greek_voiced);
                res.push_str(match (is_upper, v) {
                    (true, true) => "Iv",
                    (true, false) => "If",
                    (false, true) => "iv",
                    (false, false) => "if",
                });
                i += 2;
                continue;
            }
            ('ο', Some('υ')) => {
                res.push_str(if is_upper { "Ou" } else { "ou" });
                i += 2;
                continue;
            }
            ('μ', Some('π')) => {
                res.push_str(match (i == 0, is_upper) {
                    (true, true) => "B",
                    (true, false) => "b",
                    (false, true) => "Mb",
                    (false, false) => "mb",
                });
                i += 2;
                continue;
            }
            ('ν', Some('τ')) => {
                res.push_str(match (i == 0, is_upper) {
                    (true, true) => "D",
                    (true, false) => "d",
                    (false, true) => "Nd",
                    (false, false) => "nd",
                });
                i += 2;
                continue;
            }
            ('γ', Some('γ')) => {
                res.push_str(if is_upper { "Ng" } else { "ng" });
                i += 2;
                continue;
            }
            ('γ', Some('κ')) => {
                res.push_str(match (i == 0, is_upper) {
                    (true, true) => "G",
                    (true, false) => "g",
                    (false, true) => "Ng",
                    (false, false) => "ng",
                });
                i += 2;
                continue;
            }
            ('γ', Some('χ')) => {
                res.push_str(if is_upper { "Nch" } else { "nch" });
                i += 2;
                continue;
            }
            ('γ', Some('ξ')) => {
                res.push_str(if is_upper { "Nks" } else { "nks" });
                i += 2;
                continue;
            }
            ('τ', Some('σ')) => {
                res.push_str(if is_upper { "Ts" } else { "ts" });
                i += 2;
                continue;
            }
            ('τ', Some('ζ')) => {
                res.push_str(if is_upper { "Tz" } else { "tz" });
                i += 2;
                continue;
            }
            _ => {}
        }

        let single = match (lc, is_upper) {
            ('α', true) => "A",
            ('α', false) => "a",
            ('β', true) => "V",
            ('β', false) => "v",
            ('γ', true) => "G",
            ('γ', false) => "g",
            ('δ', true) => "D",
            ('δ', false) => "d",
            ('ε', true) => "E",
            ('ε', false) => "e",
            ('ζ', true) => "Z",
            ('ζ', false) => "z",
            ('η', true) => "I",
            ('η', false) => "i",
            ('θ', true) => "Th",
            ('θ', false) => "th",
            ('ι', true) => "I",
            ('ι', false) => "i",
            ('κ', true) => "K",
            ('κ', false) => "k",
            ('λ', true) => "L",
            ('λ', false) => "l",
            ('μ', true) => "M",
            ('μ', false) => "m",
            ('ν', true) => "N",
            ('ν', false) => "n",
            ('ξ', true) => "Ks",
            ('ξ', false) => "ks",
            ('ο', true) => "O",
            ('ο', false) => "o",
            ('π', true) => "P",
            ('π', false) => "p",
            ('ρ', true) => "R",
            ('ρ', false) => "r",
            ('σ', true) => "S",
            ('σ', false) => "s",
            ('τ', true) => "T",
            ('τ', false) => "t",
            ('υ', true) => "Y",
            ('υ', false) => "y",
            ('φ', true) => "F",
            ('φ', false) => "f",
            ('χ', true) => "Ch",
            ('χ', false) => "ch",
            ('ψ', true) => "Ps",
            ('ψ', false) => "ps",
            ('ω', true) => "O",
            ('ω', false) => "o",
            _ => "",
        };
        res.push_str(single);
        i += 1;
    }
    res
}
