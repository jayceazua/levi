//! Deterministic linear-time `O(n)` zero-regex PII lexical scanner for Levi's privacy firewall.
//!
//! Guarantees zero catastrophic backtracking (no `ReDoS`) and byte-auditable detection of
//! SSNs, EINs, emails, U.S. phone numbers, labeled bank/routing numbers, long numeric
//! account/card runs, P.O. Boxes, and U.S. street addresses.

const LABELED_ACCOUNT_PREFIXES: &[&str] = &["acct", "account", "routing", "aba", "bank"];

const STREET_SUFFIXES: &[&str] = &[
    "st",
    "street",
    "ave",
    "avenue",
    "rd",
    "road",
    "blvd",
    "boulevard",
    "dr",
    "drive",
    "ln",
    "lane",
    "way",
    "ct",
    "court",
    "pl",
    "place",
    "terrace",
    "ter",
    "circle",
    "cir",
    "loop",
    "trail",
    "trl",
    "parkway",
    "pkwy",
    "highway",
    "hwy",
];

const UNIT_DESIGNATORS: &[&str] = &["apt", "unit", "ste", "suite", "#"];

const DIRECTIONALS: &[&str] = &["n", "s", "e", "w", "n.", "s.", "e.", "w."];

fn is_word_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

fn boundary_before(bytes: &[u8], idx: usize) -> bool {
    idx == 0 || !is_word_byte(bytes[idx - 1])
}

fn boundary_after(bytes: &[u8], end: usize) -> bool {
    end >= bytes.len() || !is_word_byte(bytes[end])
}

fn match_digits(bytes: &[u8], pos: usize, count: usize) -> Option<usize> {
    let end = pos.checked_add(count)?;
    if end <= bytes.len() && bytes[pos..end].iter().all(u8::is_ascii_digit) {
        Some(end)
    } else {
        None
    }
}

fn consume_id_sep(bytes: &[u8], pos: usize, allow_space_only: bool) -> Option<usize> {
    let mut cur = pos;
    let mut saw_space = false;
    while cur < bytes.len() && bytes[cur] == b' ' {
        saw_space = true;
        cur += 1;
    }
    if cur < bytes.len() && bytes[cur] == b'-' {
        cur += 1;
        while cur < bytes.len() && bytes[cur] == b' ' {
            cur += 1;
        }
        return Some(cur);
    }
    (allow_space_only && saw_space).then_some(cur)
}

fn match_ssn_or_ein(bytes: &[u8], pos: usize) -> Option<(usize, &'static str)> {
    if !boundary_before(bytes, pos) {
        return None;
    }
    // SSN: DDD[- ]DD[- ]DDDD (including hyphen-wrapped line breaks)
    if let Some(p1) = match_digits(bytes, pos, 3)
        && let Some(s1) = consume_id_sep(bytes, p1, true)
        && let Some(p2) = match_digits(bytes, s1, 2)
        && let Some(s2) = consume_id_sep(bytes, p2, true)
        && let Some(p3) = match_digits(bytes, s2, 4)
        && boundary_after(bytes, p3)
    {
        return Some((p3, "[REDACTED_ID]"));
    }
    // EIN: DD-DDDDDDD (including hyphen-wrapped line breaks)
    if let Some(p1) = match_digits(bytes, pos, 2)
        && let Some(s1) = consume_id_sep(bytes, p1, false)
        && let Some(p2) = match_digits(bytes, s1, 7)
        && boundary_after(bytes, p2)
    {
        return Some((p2, "[REDACTED_ID]"));
    }
    None
}

fn is_email_local_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'%' | b'+' | b'-')
}

fn is_email_domain_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-')
}

fn match_email(bytes: &[u8], pos: usize) -> Option<(usize, &'static str)> {
    if !boundary_before(bytes, pos) || !is_email_local_byte(bytes[pos]) {
        return None;
    }
    let mut cur = pos;
    while cur < bytes.len() && is_email_local_byte(bytes[cur]) {
        cur += 1;
    }
    if cur == pos || cur >= bytes.len() || bytes[cur] != b'@' {
        return None;
    }
    cur += 1;
    let domain_start = cur;
    while cur < bytes.len() && is_email_domain_byte(bytes[cur]) {
        cur += 1;
    }
    let domain = &bytes[domain_start..cur];
    let dot_pos = domain.iter().rposition(|&b| b == b'.')?;
    let tld = &domain[dot_pos + 1..];
    if dot_pos == 0 || tld.len() < 2 || !tld.iter().all(u8::is_ascii_alphabetic) {
        return None;
    }
    if !boundary_after(bytes, cur) {
        return None;
    }
    Some((cur, "[REDACTED_EMAIL]"))
}

fn is_phone_sep(byte: u8) -> bool {
    matches!(byte, b'-' | b'.' | b' ')
}

fn match_phone(bytes: &[u8], pos: usize) -> Option<(usize, &'static str)> {
    if pos > 0 && is_word_byte(bytes[pos - 1]) {
        return None;
    }
    let mut cur = pos;
    if bytes.get(cur) == Some(&b'+') {
        cur += 1;
        if bytes.get(cur) != Some(&b'1') {
            return None;
        }
        cur += 1;
        if cur < bytes.len() && is_phone_sep(bytes[cur]) {
            cur += 1;
        }
    } else if bytes.get(cur) == Some(&b'1') && cur + 1 < bytes.len() && is_phone_sep(bytes[cur + 1])
    {
        cur += 2;
    }

    let has_open_paren = bytes.get(cur) == Some(&b'(');
    if has_open_paren {
        cur += 1;
    }
    cur = match_digits(bytes, cur, 3)?;
    if has_open_paren {
        if bytes.get(cur) != Some(&b')') {
            return None;
        }
        cur += 1;
    }
    if cur >= bytes.len() || !is_phone_sep(bytes[cur]) {
        return None;
    }
    cur += 1;
    cur = match_digits(bytes, cur, 3)?;
    if cur >= bytes.len() || !is_phone_sep(bytes[cur]) {
        return None;
    }
    cur += 1;
    cur = match_digits(bytes, cur, 4)?;
    if !boundary_after(bytes, cur) {
        return None;
    }
    Some((cur, "[REDACTED_PHONE]"))
}

fn match_labeled_account(bytes: &[u8], pos: usize) -> Option<(usize, &'static str)> {
    if !boundary_before(bytes, pos) {
        return None;
    }
    let mut word_end = pos;
    while word_end < bytes.len() && bytes[word_end].is_ascii_alphabetic() {
        word_end += 1;
    }
    let word = std::str::from_utf8(&bytes[pos..word_end])
        .ok()?
        .to_ascii_lowercase();
    if !LABELED_ACCOUNT_PREFIXES.contains(&word.as_str()) {
        return None;
    }
    let mut cur = word_end;
    while cur < bytes.len() && bytes[cur].is_ascii_whitespace() {
        cur += 1;
    }
    if cur < bytes.len() && matches!(bytes[cur], b':' | b'#' | b'-') {
        cur += 1;
        while cur < bytes.len() && bytes[cur].is_ascii_whitespace() {
            cur += 1;
        }
    }
    let digits_start = cur;
    while cur < bytes.len() && bytes[cur].is_ascii_digit() {
        cur += 1;
    }
    let digit_count = cur - digits_start;
    if (6..=19).contains(&digit_count) && boundary_after(bytes, cur) {
        Some((cur, "[REDACTED_NUM]"))
    } else {
        None
    }
}

fn match_long_digit_run(bytes: &[u8], pos: usize) -> Option<(usize, &'static str)> {
    if !boundary_before(bytes, pos) || !bytes[pos].is_ascii_digit() {
        return None;
    }
    let mut cur = pos;
    let mut digits = 0usize;
    let mut last_digit_end = pos;
    while cur < bytes.len() && digits < 19 {
        if bytes[cur].is_ascii_digit() {
            digits += 1;
            cur += 1;
            last_digit_end = cur;
        } else if (bytes[cur] == b' ' || bytes[cur] == b'-')
            && cur + 1 < bytes.len()
            && bytes[cur + 1].is_ascii_digit()
        {
            cur += 1;
        } else {
            break;
        }
    }
    if (9..=19).contains(&digits) && boundary_after(bytes, last_digit_end) {
        Some((last_digit_end, "[REDACTED_NUM]"))
    } else {
        None
    }
}

fn next_word_span(bytes: &[u8], mut pos: usize) -> Option<(usize, usize)> {
    while pos < bytes.len() && matches!(bytes[pos], b' ' | b'\t' | b',') {
        pos += 1;
    }
    let start = pos;
    while pos < bytes.len() && !bytes[pos].is_ascii_whitespace() && bytes[pos] != b',' {
        pos += 1;
    }
    if pos > start {
        Some((start, pos))
    } else {
        None
    }
}

fn match_po_box(bytes: &[u8], pos: usize) -> Option<(usize, &'static str)> {
    if !boundary_before(bytes, pos) {
        return None;
    }
    let (w1_s, w1_e) = next_word_span(bytes, pos)?;
    if w1_s != pos {
        return None;
    }
    let w1 = std::str::from_utf8(&bytes[w1_s..w1_e])
        .ok()?
        .to_ascii_lowercase();
    let mut cur = w1_e;
    if w1 == "p." || w1 == "p" {
        let (w2_s, w2_e) = next_word_span(bytes, cur)?;
        let w2 = std::str::from_utf8(&bytes[w2_s..w2_e])
            .ok()?
            .to_ascii_lowercase();
        if w2 != "o." && w2 != "o" {
            return None;
        }
        cur = w2_e;
    } else if w1 != "po" && w1 != "p.o." && w1 != "p.o" {
        return None;
    }

    let (box_s, box_e) = next_word_span(bytes, cur)?;
    let box_word = std::str::from_utf8(&bytes[box_s..box_e])
        .ok()?
        .to_ascii_lowercase();
    if box_word != "box" {
        return None;
    }
    let (num_s, num_e) = next_word_span(bytes, box_e)?;
    if !bytes[num_s..num_e].iter().all(u8::is_ascii_digit) {
        return None;
    }
    let mut end = num_e;

    // Optionally consume trailing city, 2-letter uppercase state, and 5-digit ZIP.
    let mut look = end;
    for _ in 0..4 {
        let Some((ws, we)) = next_word_span(bytes, look) else {
            break;
        };
        let slice = &bytes[ws..we];
        if slice.len() == 2 && slice.iter().all(u8::is_ascii_uppercase) {
            end = we;
            if let Some((zs, ze)) = next_word_span(bytes, we) {
                let z = &bytes[zs..ze];
                let is_zip = (z.len() == 5 && z.iter().all(u8::is_ascii_digit))
                    || (z.len() == 10
                        && z[5] == b'-'
                        && z[..5].iter().all(u8::is_ascii_digit)
                        && z[6..].iter().all(u8::is_ascii_digit));
                if is_zip {
                    end = ze;
                }
            }
            break;
        }
        if slice.iter().all(|b| b.is_ascii_alphabetic() || *b == b'.') {
            look = we;
        } else {
            break;
        }
    }
    Some((end, "[REDACTED_ADDR]"))
}

fn match_street_address(bytes: &[u8], pos: usize) -> Option<(usize, &'static str)> {
    if !boundary_before(bytes, pos) || !bytes[pos].is_ascii_digit() {
        return None;
    }
    let mut num_end = pos;
    while num_end < bytes.len() && bytes[num_end].is_ascii_digit() {
        num_end += 1;
    }
    let num_len = num_end - pos;
    if !(1..=5).contains(&num_len) || num_end >= bytes.len() || bytes[num_end] != b' ' {
        return None;
    }

    let mut cur = num_end;
    let mut words_seen = 0usize;
    let mut matched_end: Option<usize> = None;

    for step in 0..6 {
        let Some((ws, we)) = next_word_span(bytes, cur) else {
            break;
        };
        let raw = std::str::from_utf8(&bytes[ws..we]).ok()?;
        let lower = raw.to_ascii_lowercase();
        let trimmed = lower.trim_end_matches('.');
        if step == 0 && DIRECTIONALS.contains(&lower.as_str()) {
            cur = we;
            continue;
        }
        if words_seen >= 1 && STREET_SUFFIXES.contains(&trimmed) {
            matched_end = Some(we);
            cur = we;
            break;
        }
        if raw.bytes().all(|b| b.is_ascii_alphanumeric()) && words_seen < 4 {
            words_seen += 1;
            cur = we;
        } else {
            break;
        }
    }

    let mut end = matched_end?;
    // Optionally consume trailing unit designator (Apt 12, Unit 4B, Suite 200, #5).
    if let Some((us, ue)) = next_word_span(bytes, cur)
        && let Ok(unit_raw) = std::str::from_utf8(&bytes[us..ue])
    {
        let unit_lower = unit_raw.to_ascii_lowercase();
        if unit_lower.starts_with('#') && unit_lower.len() > 1 {
            end = ue;
        } else if UNIT_DESIGNATORS.contains(&unit_lower.trim_end_matches('.'))
            && let Some((id_s, id_e)) = next_word_span(bytes, ue)
            && bytes[id_s..id_e]
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || *b == b'-')
        {
            end = id_e;
        }
    }
    Some((end, "[REDACTED_ADDR]"))
}

fn match_pii_at(bytes: &[u8], pos: usize) -> Option<(usize, &'static str)> {
    match_ssn_or_ein(bytes, pos)
        .or_else(|| match_email(bytes, pos))
        .or_else(|| match_phone(bytes, pos))
        .or_else(|| match_labeled_account(bytes, pos))
        .or_else(|| match_long_digit_run(bytes, pos))
        .or_else(|| match_po_box(bytes, pos))
        .or_else(|| match_street_address(bytes, pos))
}

/// Returns `true` if `text` contains any PII span recognized by Levi's zero-regex firewall.
#[must_use]
pub fn contains_pii_span(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut idx = 0;
    while idx < bytes.len() {
        if match_pii_at(bytes, idx).is_some() {
            return true;
        }
        idx += 1;
    }
    false
}

/// Redacts all PII spans in `text` in a single deterministic linear pass.
#[must_use]
pub fn redact_pii_spans(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut idx = 0;
    while idx < bytes.len() {
        if let Some((end, replacement)) = match_pii_at(bytes, idx) {
            out.push_str(replacement);
            idx = end;
        } else if let Some(ch) = text[idx..].chars().next() {
            out.push(ch);
            idx += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}
