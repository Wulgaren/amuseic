#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArtworkFormat {
    Webp,
    Jpeg,
    Png,
}

impl ArtworkFormat {
    pub fn ext(self) -> &'static str {
        match self {
            Self::Webp => "webp",
            Self::Jpeg => "jpg",
            Self::Png => "png",
        }
    }
}

pub fn format_artwork_url(
    url: &str,
    width: u32,
    height: u32,
    crop: Option<&str>,
    quality: Option<u8>,
    format: ArtworkFormat,
    dpr: f32,
) -> String {
    if url.is_empty() {
        return String::new();
    }

    let scale = if dpr >= 1.5 { 2 } else { 1 };
    let w = width.max(1) * scale;
    let h = height.max(1) * scale;

    let (base, query) = match url.split_once('?') {
        Some((b, q)) => (b, Some(q)),
        None => (url, None),
    };

    let has_template = base.contains("{w}") || base.contains("{h}");

    // Signed generated covers (`/image/thumb/gen/...?signature=...`) and presigned
    // blobstore URLs (`X-Amz-Signature=...`) reject path/extension rewrites with 404/403.
    if !has_template
        && (base.contains("/image/thumb/gen/")
            || query.is_some_and(|q| q.contains("signature=") || q.contains("X-Amz-Signature=")))
    {
        return url.to_owned();
    }

    let formatted_base = if has_template {
        let mut out = base
            .replace("{w}", &w.to_string())
            .replace("{h}", &h.to_string())
            .replace("{f}", format.ext());
        if let Some(c) = crop {
            out = out.replace("{c}", c);
        } else {
            out = out.replace("{c}", "bb");
        }
        if (!base.contains("{c}") && crop.is_some()) || !base.contains("{f}") {
            if let Some((prefix, last_seg)) = out.rsplit_once('/') {
                if let Some(rewritten) =
                    rewrite_concrete_segment(last_seg, w, h, crop, quality, format)
                {
                    out = format!("{prefix}/{rewritten}");
                }
            }
        }
        apply_quality(&out, quality)
    } else if let Some((prefix, last_seg)) = base.rsplit_once('/') {
        if let Some(rewritten) = rewrite_concrete_segment(last_seg, w, h, crop, quality, format) {
            format!("{prefix}/{rewritten}")
        } else {
            base.to_owned()
        }
    } else {
        base.to_owned()
    };

    match query {
        Some(q) => format!("{formatted_base}?{q}"),
        None => formatted_base,
    }
}

fn rewrite_concrete_segment(
    seg: &str,
    w: u32,
    h: u32,
    crop_override: Option<&str>,
    quality: Option<u8>,
    format: ArtworkFormat,
) -> Option<String> {
    let (stem, _ext) = seg.rsplit_once('.')?;
    let x_pos = stem.find('x')?;
    let after_x = &stem[x_pos + 1..];
    let digits_end = after_x
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(after_x.len());
    if x_pos == 0 || digits_end == 0 || !stem[..x_pos].chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let existing_crop = &after_x[digits_end..];
    let existing_base_crop = existing_crop.split('-').next().filter(|s| !s.is_empty());
    let is_composite_crop = existing_base_crop.is_some_and(|c| c.contains('.'));
    let crop = if is_composite_crop {
        existing_base_crop.unwrap()
    } else {
        crop_override.or(existing_base_crop).unwrap_or("bb")
    };
    let qual_suffix = quality.map(|q| format!("-{q}")).unwrap_or_default();
    Some(format!("{w}x{h}{crop}{qual_suffix}.{}", format.ext()))
}

fn apply_quality(url: &str, quality: Option<u8>) -> String {
    let Some(q) = quality else {
        return url.to_owned();
    };
    let Some((prefix, last)) = url.rsplit_once('/') else {
        return url.to_owned();
    };
    let Some((stem, ext)) = last.rsplit_once('.') else {
        return url.to_owned();
    };
    let base_stem = stem.split('-').next().unwrap_or(stem);
    format!("{prefix}/{base_stem}-{q}.{ext}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_template_urls_with_dpr_and_quality() {
        let tpl = "https://is1-ssl.mzstatic.com/image/thumb/Music126/v4/cover.jpg/{w}x{h}{c}.{f}";
        assert_eq!(
            format_artwork_url(
                tpl,
                300,
                300,
                Some("bb"),
                Some(60),
                ArtworkFormat::Webp,
                2.0
            ),
            "https://is1-ssl.mzstatic.com/image/thumb/Music126/v4/cover.jpg/600x600bb-60.webp"
        );
        assert_eq!(
            format_artwork_url(tpl, 80, 80, None, None, ArtworkFormat::Jpeg, 1.0),
            "https://is1-ssl.mzstatic.com/image/thumb/Music126/v4/cover.jpg/80x80bb.jpg"
        );
    }

    #[test]
    fn rewrites_concrete_mzstatic_urls_and_preserves_query() {
        let concrete = "https://is1-ssl.mzstatic.com/image/thumb/Features126/mzl.jpg/632x632bb.webp?imgLeft=a&imgRight=b";
        assert_eq!(
            format_artwork_url(
                concrete,
                200,
                200,
                Some("cc"),
                None,
                ArtworkFormat::Webp,
                1.0
            ),
            "https://is1-ssl.mzstatic.com/image/thumb/Features126/mzl.jpg/200x200cc.webp?imgLeft=a&imgRight=b"
        );
    }

    #[test]
    fn preserves_signed_generated_artwork_urls() {
        let gen_url = "https://is1-ssl.mzstatic.com/image/thumb/gen/1200x1200AM.PDCXS11.jpg?c1=EEEEEE&signature=deadbeef&vkey=1";
        let out = format_artwork_url(
            gen_url,
            220,
            220,
            Some("bb"),
            None,
            ArtworkFormat::Jpeg,
            2.0,
        );
        assert_eq!(out, gen_url);
    }

    #[test]
    fn preserves_composite_editorial_crop_codes() {
        let concrete = "https://is1-ssl.mzstatic.com/image/thumb/Features126/mzl.jpg/632x632AM.RSMA04.webp?imgLeft=a&imgRight=b";
        assert_eq!(
            format_artwork_url(
                concrete,
                200,
                200,
                Some("cc"),
                None,
                ArtworkFormat::Webp,
                1.0
            ),
            "https://is1-ssl.mzstatic.com/image/thumb/Features126/mzl.jpg/200x200AM.RSMA04.webp?imgLeft=a&imgRight=b"
        );
    }
}
