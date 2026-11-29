use serde::Deserialize;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};
use thiserror::Error;

const EN_GB_JSON: &str = include_str!("../../../assets/locales/en-GB.json");

macro_rules! locale_table {
    ($(($code:expr, $label:expr, $file:expr)),* $(,)?) => {
        pub const AVAILABLE_LOCALES: &[(&str, &str)] = &[
            ("en-GB", "English (UK)"),
            $(($code, $label),)*
        ];

        fn bundled_locale_json(normalized: &str) -> Option<&'static str> {
            match normalized {
                "en-GB" => Some(EN_GB_JSON),
                $($code => Some(include_str!(concat!("../../../assets/locales/", $file))),)*
                _ => None,
            }
        }
    };
}

locale_table!(
    ("en-US", "English (US)", "en-US.json"),
    ("en-AU", "English (Australia)", "en-AU.json"),
    ("ar", "العربية", "ar.json"),
    ("ca", "Català", "ca.json"),
    ("cs", "Čeština", "cs.json"),
    ("da", "Dansk", "da.json"),
    ("de", "Deutsch", "de.json"),
    ("el", "Ελληνικά", "el.json"),
    ("es", "Español (Latinoamérica)", "es.json"),
    ("es-ES", "Español (España)", "es-ES.json"),
    ("fi", "Suomi", "fi.json"),
    ("fr", "Français", "fr.json"),
    ("fr-CA", "Français (Canada)", "fr-CA.json"),
    ("he", "עברית", "he.json"),
    ("hi", "हिन्दी", "hi.json"),
    ("hr", "Hrvatski", "hr.json"),
    ("hu", "Magyar", "hu.json"),
    ("id", "Bahasa Indonesia", "id.json"),
    ("it", "Italiano", "it.json"),
    ("ja", "日本語", "ja.json"),
    ("ko", "한국어", "ko.json"),
    ("ms", "Bahasa Melayu", "ms.json"),
    ("nb", "Norsk Bokmål", "nb.json"),
    ("nl", "Nederlands", "nl.json"),
    ("pl", "Polski", "pl.json"),
    ("pt-BR", "Português (Brasil)", "pt-BR.json"),
    ("pt-PT", "Português (Portugal)", "pt-PT.json"),
    ("ro", "Română", "ro.json"),
    ("ru", "Русский", "ru.json"),
    ("sk", "Slovenčina", "sk.json"),
    ("sl", "Slovenščina", "sl.json"),
    ("sv", "Svenska", "sv.json"),
    ("th", "ไทย", "th.json"),
    ("tr", "Türkçe", "tr.json"),
    ("uk", "Українська", "uk.json"),
    ("vi", "Tiếng Việt", "vi.json"),
    ("zh-Hans-CN", "简体中文", "zh-Hans-CN.json"),
    ("zh-Hant-HK", "繁體中文（香港）", "zh-Hant-HK.json"),
    ("zh-Hant-TW", "繁體中文（台灣）", "zh-Hant-TW.json"),
);

#[derive(Debug, Error)]
pub enum I18nError {
    #[error("failed to parse localization JSON: {0}")]
    Parse(#[from] serde_json::Error),
}

#[derive(Debug, Clone)]
pub struct I18nCatalog {
    strings: Arc<HashMap<String, String>>,
    fallback: Arc<HashMap<String, String>>,
    locale: String,
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
enum LocaleEntry {
    Plain(String),
    Structured {
        value: String,
        #[serde(default)]
        #[allow(dead_code)]
        description: Option<String>,
    },
}

fn parse_catalog_map(json: &str) -> Result<HashMap<String, String>, I18nError> {
    let raw: HashMap<String, LocaleEntry> = serde_json::from_str(json)?;
    Ok(raw
        .into_iter()
        .filter_map(|(k, entry)| {
            let v = match entry {
                LocaleEntry::Plain(s) => s,
                LocaleEntry::Structured { value, .. } => value,
            };
            if v.is_empty() { None } else { Some((k, v)) }
        })
        .collect())
}

fn en_gb_shared() -> Result<Arc<HashMap<String, String>>, I18nError> {
    static CACHE: OnceLock<Arc<HashMap<String, String>>> = OnceLock::new();
    if let Some(cached) = CACHE.get() {
        return Ok(Arc::clone(cached));
    }
    let parsed = Arc::new(parse_catalog_map(EN_GB_JSON)?);
    let _ = CACHE.set(Arc::clone(&parsed));
    Ok(parsed)
}

fn empty_fallback_shared() -> Arc<HashMap<String, String>> {
    static EMPTY: OnceLock<Arc<HashMap<String, String>>> = OnceLock::new();
    Arc::clone(EMPTY.get_or_init(|| Arc::new(HashMap::new())))
}

impl I18nCatalog {
    pub fn available_locales() -> &'static [(&'static str, &'static str)] {
        AVAILABLE_LOCALES
    }

    pub fn en_gb() -> Result<Self, I18nError> {
        let strings = en_gb_shared()?;
        Ok(Self {
            strings,
            fallback: empty_fallback_shared(),
            locale: "en-GB".to_owned(),
        })
    }

    pub fn for_locale(locale: &str) -> Result<Self, I18nError> {
        let normalized = normalize_locale_code(locale);
        let fallback = en_gb_shared()?;
        if normalized == "en-GB" {
            return Ok(Self {
                strings: fallback,
                fallback: empty_fallback_shared(),
                locale: "en-GB".to_owned(),
            });
        }
        let json = bundled_locale_json(normalized).unwrap_or(EN_GB_JSON);
        let strings = Arc::new(parse_catalog_map(json)?);
        Ok(Self {
            strings,
            fallback,
            locale: normalized.to_owned(),
        })
    }

    pub fn from_json(json: &str) -> Result<Self, I18nError> {
        let strings = Arc::new(parse_catalog_map(json)?);
        Ok(Self {
            strings,
            fallback: empty_fallback_shared(),
            locale: "custom".to_owned(),
        })
    }

    pub fn locale(&self) -> &str {
        &self.locale
    }

    pub fn len(&self) -> usize {
        self.strings.len()
    }

    pub fn is_empty(&self) -> bool {
        self.strings.is_empty()
    }

    pub fn t(&self, key: &str, vars: &[(&str, &str)]) -> String {
        let raw = self
            .strings
            .get(key)
            .or_else(|| self.fallback.get(key))
            .map(String::as_str)
            .unwrap_or(key);
        interpolate(raw, vars)
    }

    pub fn plural(&self, base_key: &str, count: usize, vars: &[(&str, &str)]) -> String {
        let suffix = match count {
            1 => "one",
            2 => {
                let two_key = format!("{base_key}.two");
                if self.strings.contains_key(&two_key) || self.fallback.contains_key(&two_key) {
                    "two"
                } else {
                    "other"
                }
            }
            _ => "other",
        };
        let full_key = format!("{base_key}.{suffix}");
        let raw = self
            .strings
            .get(&full_key)
            .or_else(|| self.strings.get(base_key))
            .or_else(|| self.fallback.get(&full_key))
            .or_else(|| self.fallback.get(base_key))
            .map(String::as_str)
            .unwrap_or(&full_key);

        let count_str = count.to_string();
        let mut all_vars = Vec::with_capacity(vars.len() + 2);
        all_vars.push(("count", count_str.as_str()));
        all_vars.push(("num", count_str.as_str()));
        all_vars.extend_from_slice(vars);
        interpolate(raw, &all_vars)
    }
}

fn normalize_locale_code(locale: &str) -> &'static str {
    let lower = locale.trim().to_ascii_lowercase().replace('_', "-");
    if lower == "en-us" {
        "en-US"
    } else if lower == "en-au" {
        "en-AU"
    } else if lower.starts_with("en") {
        "en-GB"
    } else if lower == "ar" || lower.starts_with("ar-") {
        "ar"
    } else if lower == "ca" || lower.starts_with("ca-") {
        "ca"
    } else if lower == "cs" || lower.starts_with("cs-") {
        "cs"
    } else if lower == "da" || lower.starts_with("da-") {
        "da"
    } else if lower == "de" || lower.starts_with("de-") {
        "de"
    } else if lower == "el" || lower.starts_with("el-") {
        "el"
    } else if lower == "es-es" {
        "es-ES"
    } else if lower == "es" || lower.starts_with("es-") {
        "es"
    } else if lower == "fi" || lower.starts_with("fi-") {
        "fi"
    } else if lower == "fr-ca" {
        "fr-CA"
    } else if lower == "fr" || lower.starts_with("fr-") {
        "fr"
    } else if lower == "he" || lower.starts_with("he-") || lower == "iw" || lower.starts_with("iw-")
    {
        "he"
    } else if lower == "hi" || lower.starts_with("hi-") {
        "hi"
    } else if lower == "hr" || lower.starts_with("hr-") {
        "hr"
    } else if lower == "hu" || lower.starts_with("hu-") {
        "hu"
    } else if lower == "id" || lower.starts_with("id-") || lower == "in" || lower.starts_with("in-")
    {
        "id"
    } else if lower == "it" || lower.starts_with("it-") {
        "it"
    } else if lower == "ja" || lower.starts_with("ja-") || lower == "jp" {
        "ja"
    } else if lower == "ko" || lower.starts_with("ko-") {
        "ko"
    } else if lower == "ms" || lower.starts_with("ms-") {
        "ms"
    } else if lower == "nb" || lower.starts_with("nb-") || lower == "no" {
        "nb"
    } else if lower == "nl" || lower.starts_with("nl-") {
        "nl"
    } else if lower == "pl" || lower.starts_with("pl-") {
        "pl"
    } else if lower == "pt-br" {
        "pt-BR"
    } else if lower == "pt" || lower.starts_with("pt-") {
        "pt-PT"
    } else if lower == "ro" || lower.starts_with("ro-") {
        "ro"
    } else if lower == "ru" || lower.starts_with("ru-") {
        "ru"
    } else if lower == "sk" || lower.starts_with("sk-") {
        "sk"
    } else if lower == "sl" || lower.starts_with("sl-") {
        "sl"
    } else if lower == "sv" || lower.starts_with("sv-") {
        "sv"
    } else if lower == "th" || lower.starts_with("th-") {
        "th"
    } else if lower == "tr" || lower.starts_with("tr-") {
        "tr"
    } else if lower == "uk" || lower.starts_with("uk-") {
        "uk"
    } else if lower == "vi" || lower.starts_with("vi-") {
        "vi"
    } else if lower == "zh-hant-hk" || lower == "zh-hk" {
        "zh-Hant-HK"
    } else if lower == "zh-hant-tw" || lower == "zh-tw" || lower == "zh-hant" {
        "zh-Hant-TW"
    } else if lower.starts_with("zh") {
        "zh-Hans-CN"
    } else {
        "en-GB"
    }
}

fn interpolate(template: &str, vars: &[(&str, &str)]) -> String {
    let mut out = template.to_owned();
    for (k, v) in vars {
        let token = format!("@@{k}@@");
        if out.contains(&token) {
            out = out.replace(&token, v);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn extract_placeholders(s: &str) -> BTreeSet<&str> {
        let mut out = BTreeSet::new();
        let mut rest = s;
        while let Some(start) = rest.find("@@") {
            let after = &rest[start + 2..];
            if let Some(end) = after.find("@@") {
                let token = &after[..end];
                if !token.is_empty()
                    && token.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    out.insert(token);
                }
                rest = &after[end + 2..];
            } else {
                break;
            }
        }
        out
    }

    #[test]
    fn loads_all_en_gb_keys() {
        let cat = I18nCatalog::en_gb().expect("en-GB.json must parse");
        assert_eq!(cat.len(), 1246);
        assert_eq!(cat.t("ASE.Web.Music.Home.Pageheader", &[]), "Home");
        assert_eq!(cat.t("ASE.Web.Music.New.Pageheader", &[]), "New");
        assert_eq!(cat.t("ASE.Web.Music.Radio.Pageheader", &[]), "Radio");
        assert_eq!(cat.t("ASE.Web.Music.Search.Pageheader", &[]), "Search");
    }

    #[test]
    fn interpolates_placeholders_and_plurals() {
        let cat = I18nCatalog::en_gb().unwrap();
        assert_eq!(
            cat.t(
                "ASE.Web.Music.MediaComponents.MoreByArtist.Header",
                &[("artistName", "Daft Punk")]
            ),
            "More By Daft Punk"
        );
        assert_eq!(cat.plural("ASE.Web.Music.NoOfSongs", 1, &[]), "1 Song");
        assert_eq!(cat.plural("ASE.Web.Music.NoOfSongs", 12, &[]), "12 Songs");
        assert_eq!(
            cat.plural(
                "ASE.Web.Music.Library.PlaylistCollaborators.Collaborators",
                2,
                &[]
            ),
            "2 contributors"
        );
    }

    #[test]
    fn loads_indonesian_and_japanese_with_fallback() {
        let id_cat = I18nCatalog::for_locale("id").expect("id.json must parse");
        assert_eq!(id_cat.locale(), "id");
        assert_eq!(id_cat.t("Amuseic.Settings.Nav.General", &[]), "Umum");
        assert_eq!(id_cat.t("ASE.Web.Music.OK", &[]), "OKE");
        assert_eq!(
            id_cat.t("Amuseic.Lyrics.TimingOffset", &[("offset", "50")]),
            "Offset lirik: 50 ms"
        );
        assert_eq!(
            id_cat.t("ASE.Web.Music.Error.NotSupportedPlaybackOnBrowser.Web", &[]),
            "Not available on the web"
        );

        let ja_cat = I18nCatalog::for_locale("ja").expect("ja.json must parse");
        assert_eq!(ja_cat.locale(), "ja");
        assert_eq!(ja_cat.t("Amuseic.Settings.Nav.General", &[]), "一般");

        for (code, _label) in I18nCatalog::available_locales() {
            let c = I18nCatalog::for_locale(code).expect("bundled locale must parse");
            assert!(!c.is_empty());
        }
    }

    #[test]
    fn all_locales_have_clean_descriptions_and_values() {
        let disallowed_desc_fragments = [
            "i Pod",
            "i Tunes",
            "En Gb",
            "Onnx Cpu",
            "Onnx Gpu",
            "Backend Ane",
            "Footnote Aac",
            "Load Wvd",
            "Seperator",
            "Pageheader",
            "Findand",
            "(Meta)",
            "(Eq)",
            "(Nav)",
            "(Auc)",
            "ResetToDefaults",
            "Shared platform UI — Shared /",
            "Aria Label",
            "ARIALabel",
            "No Of ",
        ];

        let en_gb_raw: HashMap<String, LocaleEntry> =
            serde_json::from_str(EN_GB_JSON).expect("en-GB.json must parse");
        assert_eq!(en_gb_raw.len(), 1246);

        let mut en_gb_info: HashMap<String, (String, String)> = HashMap::new();
        for (key, entry) in en_gb_raw {
            let (value, desc) = match entry {
                LocaleEntry::Structured {
                    value,
                    description: Some(desc),
                } => (value, desc),
                other => panic!("en-GB key '{key}' must be structured with description: {other:?}"),
            };
            assert!(!value.is_empty(), "en-GB key '{key}' has empty value");
            assert!(!desc.trim().is_empty(), "en-GB key '{key}' has empty description");

            for bad in disallowed_desc_fragments {
                assert!(
                    !desc.contains(bad),
                    "en-GB key '{key}' has malformed description '{desc}' (contains '{bad}')"
                );
            }

            let val_placeholders = extract_placeholders(&value);
            let desc_placeholders = extract_placeholders(&desc);
            assert_eq!(
                val_placeholders, desc_placeholders,
                "en-GB key '{key}' placeholder mismatch between value and description"
            );

            en_gb_info.insert(key, (value, desc));
        }

        for (code, _label) in I18nCatalog::available_locales() {
            let json = bundled_locale_json(code).expect("bundled locale JSON must exist");
            let raw: HashMap<String, LocaleEntry> =
                serde_json::from_str(json).expect("bundled locale JSON must parse");
            assert_eq!(
                raw.len(),
                en_gb_info.len(),
                "locale '{code}' key count mismatch"
            );

            for (key, entry) in &raw {
                let (en_val, en_desc) = en_gb_info
                    .get(key)
                    .unwrap_or_else(|| panic!("locale '{code}' has unknown key '{key}'"));
                let (val, desc) = match entry {
                    LocaleEntry::Structured {
                        value,
                        description: Some(desc),
                    } => (value, desc),
                    other => panic!("locale '{code}' key '{key}' must be structured: {other:?}"),
                };

                assert_eq!(
                    desc, en_desc,
                    "locale '{code}' key '{key}' description diverged from en-GB"
                );

                if !val.is_empty() {
                    if en_val.chars().any(|c| c.is_ascii_alphabetic()) {
                        assert!(
                            val.chars().any(|c| c.is_alphanumeric()),
                            "locale '{code}' key '{key}' has corrupted punctuation-only value '{val}'"
                        );
                    }
                    assert_eq!(
                        extract_placeholders(val),
                        extract_placeholders(en_val),
                        "locale '{code}' key '{key}' placeholder mismatch"
                    );
                }
            }

            let cat = I18nCatalog::for_locale(code).expect("bundled locale must load");
            assert_eq!(
                cat.t("FUSE.OC.Languages.hasAD", &[]),
                "AD",
                "locale '{code}' must keep Audio Description badge as 'AD'"
            );
            assert_eq!(
                cat.t("ASE.Web.Music.IXDisplayableKind.iTunesBrand.one", &[]),
                "Apple Music",
                "locale '{code}' must keep Apple Music brand name"
            );
            assert!(
                cat.t("FUSE.Social.Profile.Meta.PageKeywords", &[]).contains(','),
                "locale '{code}' must have comma-separated profile SEO keywords"
            );
        }
    }
}
