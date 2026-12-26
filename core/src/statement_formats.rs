//! Deterministic exact-`Decimal` parsers for additional bank statement formats:
//! **QIF** (Quicken Interchange Format), **MT940** (SWIFT), and **CAMT.053**
//! (ISO 20022 XML), plus a magic-byte auto-dispatch wrapper over all statement
//! formats (`CSV`, `OFX/QFX`, `QIF`, `MT940`, `CAMT.053`).

use std::str::FromStr;

use chrono::NaiveDate;
use quick_xml::Reader;
use quick_xml::events::Event;
use rust_decimal::Decimal;

use crate::error::{LeviError, Result};
use crate::file_sniff::{SniffedFormat, sniff_file_format};
use crate::ingest;
use crate::models::Transaction;

fn parse_flexible_date(raw: &str) -> Result<String> {
    let trimmed = raw.trim().replace('\'', "/");
    for format in ["%Y-%m-%d", "%m/%d/%Y", "%m/%d/%y", "%Y%m%d", "%y%m%d"] {
        if let Ok(date) = NaiveDate::parse_from_str(&trimmed, format) {
            return Ok(date.format("%Y-%m-%d").to_string());
        }
    }
    Err(LeviError::Ingest(format!(
        "unrecognized statement date '{raw}'"
    )))
}

fn parse_signed_decimal(raw: &str) -> Result<Decimal> {
    let cleaned = raw.trim().replace([',', '$', ' '], "");
    Decimal::from_str(&cleaned)
        .map(|val| val.round_dp(2))
        .map_err(|err| LeviError::Ingest(format!("invalid decimal amount '{raw}': {err}")))
}

/// Parses a **QIF** (`!Type:Bank` / `!Type:CCard`) statement into exact-`Decimal` transactions.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if a transaction record is missing a valid date or amount.
pub fn parse_qif_str(source_file: &str, body: &str) -> Result<Vec<Transaction>> {
    let mut transactions = Vec::new();
    let mut date_str: Option<String> = None;
    let mut amount_str: Option<String> = None;
    let mut payee = String::new();
    let mut memo = String::new();
    let mut record_line = 1usize;

    for (idx, raw_line) in body.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with("!Type:") {
            continue;
        }
        if line == "^" {
            if let (Some(date_raw), Some(amount_raw)) = (date_str.take(), amount_str.take()) {
                let raw_description = if payee.is_empty() {
                    if memo.is_empty() {
                        String::from("QIF Transaction")
                    } else {
                        memo.clone()
                    }
                } else {
                    payee.clone()
                };
                transactions.push(Transaction {
                    posted_date: parse_flexible_date(&date_raw)?,
                    raw_description,
                    amount: parse_signed_decimal(&amount_raw)?,
                    mcc: None,
                    source_file: source_file.to_string(),
                    source_page: None,
                    source_line: u32::try_from(record_line).ok(),
                });
            }
            payee.clear();
            memo.clear();
            record_line = idx + 2;
            continue;
        }
        let mut chars = line.chars();
        let Some(prefix) = chars.next() else {
            continue;
        };
        let rest = chars.as_str().trim();
        match prefix {
            'D' => {
                if date_str.is_none() {
                    record_line = idx + 1;
                }
                date_str = Some(rest.to_string());
            }
            'T' | 'U' => amount_str = Some(rest.to_string()),
            'P' => payee = rest.to_string(),
            'M' => memo = rest.to_string(),
            _ => {}
        }
    }
    Ok(transactions)
}

fn parse_mt940_61_line(line: &str) -> Result<Option<(String, Decimal)>> {
    let Some(rest) = line.strip_prefix(":61:") else {
        return Ok(None);
    };
    let bytes = rest.as_bytes();
    if bytes.len() < 8 || !bytes[..6].iter().all(u8::is_ascii_digit) {
        return Err(LeviError::Ingest(format!(
            "malformed MT940 :61: date in '{line}'"
        )));
    }
    let date_raw = &rest[..6];
    let mut cur = 6usize;

    // Optional 4-digit entry date (MMDD).
    if cur + 4 <= bytes.len() && bytes[cur..cur + 4].iter().all(u8::is_ascii_digit) {
        cur += 4;
    }

    // Credit/Debit mark: RC, RD, C, or D.
    let (is_debit, mark_len) = if rest[cur..].starts_with("RC") {
        (true, 2)
    } else if rest[cur..].starts_with("RD") {
        (false, 2)
    } else if rest[cur..].starts_with('D') {
        (true, 1)
    } else if rest[cur..].starts_with('C') {
        (false, 1)
    } else {
        return Err(LeviError::Ingest(format!(
            "malformed MT940 :61: credit/debit mark in '{line}'"
        )));
    };
    cur += mark_len;

    // Optional 1-letter SWIFT funds code before the amount digits.
    if cur < bytes.len() && bytes[cur].is_ascii_alphabetic() {
        cur += 1;
    }

    let amt_start = cur;
    while cur < bytes.len() && (bytes[cur].is_ascii_digit() || matches!(bytes[cur], b',' | b'.')) {
        cur += 1;
    }
    if cur == amt_start {
        return Err(LeviError::Ingest(format!(
            "malformed MT940 :61: amount in '{line}'"
        )));
    }
    let amt_raw = rest[amt_start..cur].replace(',', ".");
    let parsed = parse_signed_decimal(&amt_raw)?;
    let signed = if is_debit {
        -parsed.abs()
    } else {
        parsed.abs()
    };
    Ok(Some((parse_flexible_date(date_raw)?, signed)))
}

/// Parses a **SWIFT MT940** statement (`:61:` entries + `:86:` narratives) into exact transactions.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if an MT940 `:61:` amount or date is malformed.
pub fn parse_mt940_str(source_file: &str, body: &str) -> Result<Vec<Transaction>> {
    let mut transactions: Vec<Transaction> = Vec::new();

    for (idx, raw_line) in body.lines().enumerate() {
        let line = raw_line.trim();
        if let Some((posted_date, amount)) = parse_mt940_61_line(line)? {
            transactions.push(Transaction {
                posted_date,
                raw_description: String::from("MT940 Entry"),
                amount,
                mcc: None,
                source_file: source_file.to_string(),
                source_page: None,
                source_line: u32::try_from(idx + 1).ok(),
            });
        } else if let Some(narrative) = line.strip_prefix(":86:")
            && let Some(last) = transactions.last_mut()
        {
            let trimmed = narrative.trim();
            if !trimmed.is_empty() {
                last.raw_description = trimmed.to_string();
            }
        }
    }
    Ok(transactions)
}

#[derive(Default)]
struct CamtEntryBuilder {
    amount: Option<String>,
    indicator: Option<String>,
    date: Option<String>,
    description: Option<String>,
}

fn push_camt_entry(
    source_file: &str,
    entry_index: usize,
    current: &mut CamtEntryBuilder,
    transactions: &mut Vec<Transaction>,
) -> Result<()> {
    let Some(amt_raw) = current.amount.take() else {
        return Ok(());
    };
    let mut amount = parse_signed_decimal(&amt_raw)?;
    let indicator = current.indicator.take().unwrap_or_default();
    if indicator.eq_ignore_ascii_case("DBIT") {
        amount = -amount.abs();
    } else {
        amount = amount.abs();
    }
    let date_raw = current
        .date
        .take()
        .ok_or_else(|| LeviError::Ingest("CAMT.053 <Ntry> missing booking date".into()))?;
    let raw_description = current
        .description
        .take()
        .map(|desc| desc.trim().to_owned())
        .filter(|desc| !desc.is_empty())
        .unwrap_or_else(|| String::from("CAMT.053 Entry"));
    transactions.push(Transaction {
        posted_date: parse_flexible_date(&date_raw)?,
        raw_description,
        amount,
        mcc: None,
        source_file: source_file.to_string(),
        source_page: None,
        source_line: u32::try_from(entry_index).ok(),
    });
    Ok(())
}

fn append_camt_field(current: &mut CamtEntryBuilder, tag: &str, chunk: &str) {
    let trimmed = chunk.trim();
    match tag {
        "Amt" if !trimmed.is_empty() && current.amount.is_none() => {
            current.amount = Some(trimmed.to_owned());
        }
        "CdtDbtInd" if !trimmed.is_empty() && current.indicator.is_none() => {
            current.indicator = Some(trimmed.to_owned());
        }
        "Dt" if !trimmed.is_empty() && current.date.is_none() => {
            current.date = Some(trimmed.to_owned());
        }
        "DtTm" if !trimmed.is_empty() && current.date.is_none() => {
            current.date = Some(trimmed.chars().take(10).collect());
        }
        "Ustrd" | "Nm" => match current.description.as_mut() {
            Some(existing) => existing.push_str(chunk),
            None => {
                if !trimmed.is_empty() {
                    current.description = Some(chunk.to_owned());
                }
            }
        },
        _ => {}
    }
}

/// Parses an **ISO 20022 CAMT.053** XML bank statement (`<Ntry>` blocks) via streaming XML.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if the XML is malformed or any `<Ntry>` block has an invalid date or amount.
pub fn parse_camt053_str(source_file: &str, body: &str) -> Result<Vec<Transaction>> {
    let mut reader = Reader::from_str(body);

    let mut transactions = Vec::new();
    let mut in_entry = false;
    let mut current = CamtEntryBuilder::default();
    let mut active_tag: Option<String> = None;
    let mut entry_index: usize = 0;

    loop {
        match reader.read_event() {
            Ok(Event::Start(ref start)) => {
                let name = start.local_name().as_ref().to_owned();
                if name == "Ntry" {
                    in_entry = true;
                    current = CamtEntryBuilder::default();
                    entry_index += 1;
                } else if in_entry {
                    active_tag = Some(name);
                }
            }
            Ok(Event::Text(ref text)) => {
                if in_entry && let Some(ref tag) = active_tag {
                    let raw: &str = text.as_ref();
                    let unescaped = quick_xml::escape::unescape(raw)
                        .map_or_else(|_| raw.to_owned(), std::borrow::Cow::into_owned);
                    append_camt_field(&mut current, tag, &unescaped);
                }
            }
            Ok(Event::GeneralRef(ref entity)) => {
                if in_entry && let Some(ref tag) = active_tag {
                    let resolved = entity.resolve_char_ref().ok().flatten().map_or_else(
                        || {
                            let name: &str = entity.as_ref();
                            quick_xml::escape::resolve_xml_entity(name)
                                .unwrap_or("")
                                .to_owned()
                        },
                        |ch| ch.to_string(),
                    );
                    if !resolved.is_empty() {
                        append_camt_field(&mut current, tag, &resolved);
                    }
                }
            }
            Ok(Event::End(ref end)) => {
                let name = end.local_name().as_ref().to_owned();
                if name == "Ntry" && in_entry {
                    in_entry = false;
                    active_tag = None;
                    push_camt_entry(source_file, entry_index, &mut current, &mut transactions)?;
                } else {
                    active_tag = None;
                }
            }
            Ok(Event::Eof) => break,
            Err(err) => {
                return Err(LeviError::Ingest(format!(
                    "CAMT.053 XML parse error: {err}"
                )));
            }
            _ => {}
        }
    }
    Ok(transactions)
}

/// Auto-detects format via magic bytes/headers and normalizes any supported statement
/// (`CSV`, `OFX`/`QFX`, `QIF`, `MT940`, `CAMT.053`) into exact-`Decimal` transactions.
///
/// # Errors
///
/// Returns [`LeviError::Ingest`] if the bytes are not a supported statement format or fail parsing.
pub fn parse_any_statement_bytes(source_file: &str, bytes: &[u8]) -> Result<Vec<Transaction>> {
    let format = sniff_file_format(source_file, bytes);
    let text = std::str::from_utf8(bytes)
        .map_err(|err| LeviError::Ingest(format!("statement is not valid UTF-8 text: {err}")))?;
    match format {
        SniffedFormat::Csv => ingest::parse_csv_str(text, source_file, None),
        SniffedFormat::Ofx => Ok(ingest::parse_ofx_str(text, source_file)?.transactions),
        SniffedFormat::Qif => parse_qif_str(source_file, text),
        SniffedFormat::Mt940 => parse_mt940_str(source_file, text),
        SniffedFormat::Camt053Xml => parse_camt053_str(source_file, text),
        other => Err(LeviError::Ingest(format!(
            "unsupported statement format '{other:?}' for '{source_file}'"
        ))),
    }
}
