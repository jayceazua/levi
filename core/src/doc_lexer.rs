//! Deterministic zero-regex document lexer and structured key-value row parser.
//!
//! Shared across [`crate::first_pass`], [`crate::transcript`], and [`crate::pdf_intake`]
//! to classify tax documents, extract exact [`Decimal`] box values, and detect tax years
//! in linear `O(n)` time without regular expressions.

use rust_decimal::Decimal;

/// A normalized line from an extracted document split into label tokens and value text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyValueRow {
    /// Original 1-based line number in the input text.
    pub line_number: usize,
    /// Trimmed raw line text.
    pub raw_line: String,
    /// ASCII-lowercased alphanumeric label tokens preceding the separator or trailing amount.
    pub label_tokens: Vec<String>,
    /// Trimmed right-hand value text (after `:` / `=` or trailing amount slot).
    pub value_text: String,
    /// Exact signed [`Decimal`] parsed from the value slot when present.
    pub signed_amount: Option<Decimal>,
}

/// Splits text into ASCII-lowercased alphanumeric tokens (`a-z`, `0-9`).
#[must_use]
pub fn tokenize_words(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            current.push(ch.to_ascii_lowercase());
        } else if !current.is_empty() {
            tokens.push(std::mem::take(&mut current));
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

/// Returns `true` if `tokens` contains the exact contiguous word-boundary `phrase`.
#[must_use]
pub fn contains_phrase(tokens: &[String], phrase: &[&str]) -> bool {
    if phrase.is_empty() || phrase.len() > tokens.len() {
        return false;
    }
    tokens.windows(phrase.len()).any(|window| {
        window
            .iter()
            .zip(phrase.iter())
            .all(|(actual, expected)| actual == expected)
    })
}

/// Extracts all 4-digit years within `min_year..=max_year` bounded by non-ASCII-digits.
#[must_use]
pub fn extract_years_in_range(text: &str, min_year: i32, max_year: i32) -> Vec<i32> {
    let bytes = text.as_bytes();
    let mut years = Vec::new();
    let mut idx = 0;
    while idx < bytes.len() {
        if bytes[idx].is_ascii_digit() {
            let start = idx;
            while idx < bytes.len() && bytes[idx].is_ascii_digit() {
                idx += 1;
            }
            if idx - start == 4
                && let Ok(slice) = std::str::from_utf8(&bytes[start..idx])
                && let Ok(year) = slice.parse::<i32>()
                && (min_year..=max_year).contains(&year)
            {
                years.push(year);
            }
        } else {
            idx += 1;
        }
    }
    years
}

/// Parses an exact signed currency token such as `$1,250.00`, `-450.50`, or `($1,250.00)`.
///
/// Rejects arbitrary strings containing letters or malformed separators.
#[must_use]
pub fn parse_currency_token(raw: &str) -> Option<Decimal> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (is_paren_negative, inner) =
        if trimmed.starts_with('(') && trimmed.ends_with(')') && trimmed.len() >= 3 {
            (true, trimmed[1..trimmed.len() - 1].trim())
        } else {
            (false, trimmed)
        };

    let mut is_negative = is_paren_negative;
    let mut rest = inner;
    if let Some(after_minus) = rest.strip_prefix('-') {
        is_negative = true;
        rest = after_minus.trim_start();
    }
    if let Some(after_dollar) = rest.strip_prefix('$') {
        rest = after_dollar.trim_start();
    }
    if let Some(after_minus) = rest.strip_prefix('-') {
        is_negative = true;
        rest = after_minus.trim_start();
    }

    if rest.is_empty() {
        return None;
    }
    let mut cleaned = String::with_capacity(rest.len());
    let mut seen_digit = false;
    let mut seen_dot = false;
    for ch in rest.chars() {
        match ch {
            '0'..='9' => {
                seen_digit = true;
                cleaned.push(ch);
            }
            ',' if seen_digit && !seen_dot => {}
            '.' if !seen_dot => {
                seen_dot = true;
                cleaned.push('.');
            }
            _ => return None,
        }
    }
    if !seen_digit {
        return None;
    }
    let parsed = cleaned.parse::<Decimal>().ok()?;
    let signed = if is_negative {
        -parsed.abs()
    } else {
        parsed.abs()
    };
    Some(signed.round_dp(2))
}

/// Scans a value string and returns the first valid currency token (handling `$` / `,` / parens).
#[must_use]
pub fn extract_currency_from_slice(slice: &str) -> Option<Decimal> {
    let trimmed = slice.trim();
    if let Some(direct) = parse_currency_token(trimmed) {
        return Some(direct);
    }
    for word in trimmed.split_whitespace() {
        let stripped = word.trim_matches(|ch: char| ch == ';' || ch == ':' || ch == '.');
        let has_money_marker = stripped.contains('$')
            || stripped.contains('.')
            || stripped.contains(',')
            || (stripped.starts_with('(') && stripped.ends_with(')'));
        if has_money_marker && let Some(amount) = parse_currency_token(stripped) {
            return Some(amount);
        }
    }
    None
}

fn split_label_and_value(line: &str) -> (&str, &str, bool) {
    if let Some((left, right)) = line.split_once(':') {
        return (left.trim(), right.trim(), true);
    }
    if let Some((left, right)) = line.split_once('=') {
        return (left.trim(), right.trim(), true);
    }
    if let Some((left, right)) = line.rsplit_once('\t') {
        return (left.trim(), right.trim(), true);
    }
    // Multi-column form/summary lines (e.g., side-by-side W-2 boxes + ADP summary)
    // must be resolved by the column-aware box extractor, not by grabbing the last token.
    if extract_monetary_tokens_with_cols(line).len() >= 2 {
        return (line.trim(), "", false);
    }
    if let Some((left, right)) = line.rsplit_once(char::is_whitespace) {
        let candidate = right.trim();
        let looks_monetary = candidate.contains('$')
            || candidate.contains('.')
            || candidate.contains(',')
            || (candidate.starts_with('(') && candidate.ends_with(')'));
        if looks_monetary && parse_currency_token(candidate).is_some() {
            return (left.trim(), candidate, false);
        }
    }
    (line.trim(), "", false)
}

/// Parses every non-empty line of `text` into a structured [`KeyValueRow`].
#[must_use]
pub fn parse_key_value_rows(text: &str) -> Vec<KeyValueRow> {
    let mut rows = Vec::new();
    for (idx, raw) in text.lines().enumerate() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        let (label_part, value_part, explicit_sep) = split_label_and_value(trimmed);
        let signed_amount = if value_part.is_empty() {
            None
        } else if explicit_sep {
            extract_currency_from_slice(value_part)
        } else {
            parse_currency_token(value_part)
        };
        rows.push(KeyValueRow {
            line_number: idx + 1,
            raw_line: trimmed.to_owned(),
            label_tokens: tokenize_words(label_part),
            value_text: value_part.to_owned(),
            signed_amount,
        });
    }
    rows
}

struct WordSpan {
    start_col: usize,
    end_col: usize,
    lower: String,
}

fn scan_word_spans(line: &str) -> Vec<WordSpan> {
    let mut spans = Vec::new();
    let mut start_col: Option<usize> = None;
    let mut current = String::new();
    for (col, ch) in line.chars().enumerate() {
        if ch.is_ascii_alphanumeric() {
            if start_col.is_none() {
                start_col = Some(col);
            }
            current.push(ch.to_ascii_lowercase());
        } else if let Some(start) = start_col.take() {
            spans.push(WordSpan {
                start_col: start,
                end_col: col,
                lower: std::mem::take(&mut current),
            });
        }
    }
    if let Some(start) = start_col {
        spans.push(WordSpan {
            start_col: start,
            end_col: line.chars().count(),
            lower: current,
        });
    }
    spans
}

fn find_phrase_col_span(line: &str, phrase: &[&str]) -> Option<(usize, usize)> {
    if phrase.is_empty() {
        return None;
    }
    let spans = scan_word_spans(line);
    if phrase.len() > spans.len() {
        return None;
    }
    for window in spans.windows(phrase.len()) {
        if window
            .iter()
            .zip(phrase.iter())
            .all(|(actual, expected)| actual.lower == *expected)
        {
            let first = window.first()?;
            let last = window.last()?;
            return Some((first.start_col, last.end_col));
        }
    }
    None
}

fn is_strict_monetary_token(token: &str) -> bool {
    let trimmed = token.trim();
    if trimmed.contains('$') {
        return true;
    }
    if let Some((_, frac)) = trimmed.split_once('.') {
        let digits = frac.trim_end_matches(')');
        return digits.len() == 2 && digits.bytes().all(|byte| byte.is_ascii_digit());
    }
    false
}

fn extract_monetary_tokens_with_cols(line: &str) -> Vec<(usize, Decimal)> {
    let mut results = Vec::new();
    let chars: Vec<char> = line.chars().collect();
    let mut idx = 0;
    while idx < chars.len() {
        while idx < chars.len() && chars[idx].is_whitespace() {
            idx += 1;
        }
        if idx >= chars.len() {
            break;
        }
        let start_col = idx;
        while idx < chars.len() && !chars[idx].is_whitespace() {
            idx += 1;
        }
        let token: String = chars[start_col..idx].iter().collect();
        let stripped = token.trim_matches(|ch: char| ch == ';' || ch == ':');
        if is_strict_monetary_token(stripped)
            && let Some(amount) = parse_currency_token(stripped)
        {
            results.push((start_col, amount));
        }
    }
    results
}

fn is_box_code_token(token: &str) -> bool {
    let bytes = token.as_bytes();
    match bytes.len() {
        1 => bytes[0].is_ascii_digit(),
        2 => {
            bytes[0].is_ascii_digit()
                && (bytes[1].is_ascii_digit() || bytes[1].is_ascii_lowercase())
        }
        3 => {
            bytes[0].is_ascii_digit() && bytes[1].is_ascii_digit() && bytes[2].is_ascii_lowercase()
        }
        _ => false,
    }
}

fn find_next_box_header_col(line: &str, after_col: usize) -> Option<usize> {
    let spans = scan_word_spans(line);
    for pair in spans.windows(2) {
        let Some(code_span) = pair.first() else {
            continue;
        };
        let Some(word_span) = pair.get(1) else {
            continue;
        };
        if code_span.start_col > after_col + 1
            && is_box_code_token(&code_span.lower)
            && word_span.start_col <= code_span.end_col + 2
            && word_span
                .lower
                .bytes()
                .all(|byte| byte.is_ascii_alphabetic())
            && word_span.lower.len() >= 3
        {
            return Some(code_span.start_col);
        }
    }
    None
}

fn looks_like_instruction_prose(line: &str) -> bool {
    let lower = line.to_ascii_lowercase();
    lower.contains("see instructions")
        || lower.contains("report this amount")
        || lower.contains("for box 12")
        || lower.contains("of form 1040")
}

fn pick_column_aligned_amount(
    candidates: &[(usize, Decimal)],
    label_col: usize,
    next_box_col: Option<usize>,
    allow_negative: bool,
) -> Option<Decimal> {
    let min_col = label_col.saturating_sub(14);
    let max_col = next_box_col.unwrap_or(usize::MAX);
    let mut best: Option<(usize, Decimal)> = None;
    for &(tok_col, amount) in candidates {
        if !allow_negative && amount.is_sign_negative() {
            continue;
        }
        if tok_col < min_col || tok_col >= max_col {
            continue;
        }
        let dist = tok_col.abs_diff(label_col);
        if next_box_col.is_none() && dist > 32 {
            continue;
        }
        if best.is_none_or(|(best_dist, _)| dist < best_dist) {
            best = Some((dist, amount));
        }
    }
    best.map(|(_, amount)| amount)
}

fn count_prior_box_headers(line: &str, before_col: usize) -> usize {
    let spans = scan_word_spans(line);
    let mut count = 0usize;
    for pair in spans.windows(2) {
        let Some(code_span) = pair.first() else {
            continue;
        };
        let Some(word_span) = pair.get(1) else {
            continue;
        };
        if code_span.start_col < before_col
            && is_box_code_token(&code_span.lower)
            && word_span.start_col <= code_span.end_col + 4
            && word_span
                .lower
                .bytes()
                .all(|byte| byte.is_ascii_alphabetic())
            && word_span.lower.len() >= 3
        {
            count += 1;
        }
    }
    count
}

/// Extracts an exact [`Decimal`] from a columnar multi-line IRS PDF layout without regex.
///
/// Matches box header phrases (e.g., `["wages", "tips"]` or `["total", "ordinary", "dividends"]`)
/// and locates the column-aligned monetary figure on the same line or within the next 3 lines
/// while respecting side-by-side IRS box boundaries (such as W-2 Box 1 beside Box 2),
/// including compact non-padded `lopdf` text layouts.
#[must_use]
pub fn find_columnar_box_amount(
    text: &str,
    phrases: &[&[&str]],
    allow_negative: bool,
) -> Option<Decimal> {
    let lines: Vec<&str> = text.lines().collect();
    for phrase in phrases {
        for (line_idx, &line) in lines.iter().enumerate() {
            if looks_like_instruction_prose(line) {
                continue;
            }
            let Some((label_col, phrase_end_col)) = find_phrase_col_span(line, phrase) else {
                continue;
            };
            let next_box_col = find_next_box_header_col(line, phrase_end_col);

            // 1. Check for a column-bounded monetary token on the same line right of the phrase.
            let same_line_tokens: Vec<(usize, Decimal)> = extract_monetary_tokens_with_cols(line)
                .into_iter()
                .filter(|(col, _)| *col >= phrase_end_col)
                .collect();
            if let Some(found) = pick_column_aligned_amount(
                &same_line_tokens,
                label_col,
                next_box_col,
                allow_negative,
            ) {
                return Some(found);
            }

            // 2. Scan up to 3 lines below for the closest column-aligned monetary token.
            let header_slot = count_prior_box_headers(line, label_col);
            let max_next = (line_idx + 3).min(lines.len().saturating_sub(1));
            for &below in &lines[line_idx + 1..=max_next] {
                let below_tokens = extract_monetary_tokens_with_cols(below);
                if let Some(found) = pick_column_aligned_amount(
                    &below_tokens,
                    label_col,
                    next_box_col,
                    allow_negative,
                ) {
                    return Some(found);
                }
                if header_slot > 0
                    && let Some(&(_, amount)) = below_tokens.get(header_slot)
                    && (allow_negative || !amount.is_sign_negative())
                {
                    return Some(amount);
                }
            }
        }
    }
    None
}
