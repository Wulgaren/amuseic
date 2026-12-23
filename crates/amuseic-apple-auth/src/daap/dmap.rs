pub(crate) fn push_atom(out: &mut Vec<u8>, tag: &[u8; 4], payload: &[u8]) {
    out.extend_from_slice(tag);
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(payload);
}

pub(crate) fn is_container(tag: [u8; 4]) -> bool {
    matches!(
        &tag,
        b"mlog"
            | b"mupd"
            | b"avdb"
            | b"aply"
            | b"mlcl"
            | b"mlit"
            | b"adbs"
            | b"adsr"
            | b"apso"
            | b"msrv"
            | b"mebs"
            | b"mebp"
            | b"merr"
            | b"mlck"
            | b"mudl"
            | b"ajPe"
            | b"ajpe"
            | b"ajcs"
            | b"ajce"
            | b"ajPj"
            | b"ajPL"
            | b"ajPA"
            | b"ajPr"
            | b"mbcl"
            | b"ajCa"
            | b"ajCr"
            | b"ajCm"
            | b"ajMU"
            | b"ajpr"
            | b"ajcr"
            | b"ajlr"
            | b"ajar"
            | b"ajrr"
            | b"ajCS"
            | b"ajCE"
            | b"ajPJ"
            | b"ajPR"
            | b"ajCA"
            | b"ajca"
            | b"ajAf"
            | b"ajaf"
            | b"mebr"
            | b"meba"
            | b"mida"
            | b"ajsR"
            | b"ajsC"
            | b"apsn"
            | b"aplx"
            | b"aeGS"
            | b"agal"
            | b"agar"
            | b"agak"
            | b"ajAk"
            | b"ajAl"
            | b"ajPl"
            | b"mudk"
            | b"aeBA"
            | b"aeBR"
            | b"ajng"
            | b"ajnr"
            | b"mdcl"
            | b"mebo"
            | b"spli"
            | b"spro"
            | b"ajcR"
            | b"ajcQ"
            | b"ajne"
            | b"ajna"
            | b"ajnd"
            | b"ajnm"
            | b"ajpn"
            | b"ajRs"
            | b"ajRu"
    )
}

pub(crate) fn iter_atoms(mut buf: &[u8]) -> impl Iterator<Item = ([u8; 4], &[u8])> {
    std::iter::from_fn(move || {
        if buf.len() < 8 {
            return None;
        }
        let tag: [u8; 4] = buf[0..4].try_into().ok()?;
        let len = u32::from_be_bytes(buf[4..8].try_into().ok()?) as usize;
        let payload_end = 8usize.checked_add(len)?;
        if payload_end > buf.len() {
            buf = &[];
            return None;
        }
        let payload = &buf[8..payload_end];
        buf = &buf[payload_end..];
        Some((tag, payload))
    })
}

pub(crate) fn parse_u32_recursive(data: &[u8], target_tag: [u8; 4]) -> Option<u32> {
    for (tag, payload) in iter_atoms(data) {
        if tag == target_tag && payload.len() == 4 {
            return Some(u32::from_be_bytes(payload.try_into().ok()?));
        }
        if is_container(tag)
            && let Some(found) = parse_u32_recursive(payload, target_tag)
        {
            return Some(found);
        }
    }
    None
}

pub(crate) fn parse_str_recursive(data: &[u8], target_tag: [u8; 4]) -> Option<String> {
    for (tag, payload) in iter_atoms(data) {
        if tag == target_tag
            && let Some(s) = decode_str(payload)
        {
            return Some(s);
        }
        if is_container(tag)
            && let Some(found) = parse_str_recursive(payload, target_tag)
        {
            return Some(found);
        }
    }
    None
}

pub(crate) fn decode_uint(val: &[u8]) -> Option<u64> {
    match val.len() {
        1 => Some(u64::from(val[0])),
        2 => Some(u64::from(u16::from_be_bytes(val.try_into().ok()?))),
        4 => Some(u64::from(u32::from_be_bytes(val.try_into().ok()?))),
        8 => Some(u64::from_be_bytes(val.try_into().ok()?)),
        _ => None,
    }
}

pub(crate) fn decode_str(val: &[u8]) -> Option<String> {
    std::str::from_utf8(val)
        .ok()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty())
}

pub(crate) fn format_body_snippet(body: &[u8]) -> String {
    if body.is_empty() {
        return String::new();
    }
    let text: String = body
        .iter()
        .take(240)
        .map(|&b| {
            if b.is_ascii_graphic() || b == b' ' {
                b as char
            } else {
                '.'
            }
        })
        .collect();
    format!(" (body: {text})")
}
