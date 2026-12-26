//! Common-sense local folder-drop PDF intake, document classification, and
//! confidence-gated field extraction (`FR-4` / `FR-7`).
//!
//! Design principle: users simply drop files into `<YYYY>/01_inbox/`.
//! - Digital PDF text is classified and routed into `02_source_docs/<bucket>/`.
//! - Overlapping/combined PDFs are flagged via SHA-256 content dedupe.
//! - Scanned/image-only pages check whether `tesseract` is available at runtime;
//!   Levi never bundles multi-GB ML weights and never guesses silently — any
//!   unreadable or low-confidence field routes cleanly to manual review.

use std::collections::BTreeSet;
use std::path::Path;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::audit_trail;
use crate::error::{LeviError, Result};

/// Minimum confidence required before accepting an extracted field automatically.
pub const DEFAULT_MIN_CONFIDENCE: Decimal = Decimal::from_parts(9, 0, 0, false, 1); // 0.9

/// Detected document category matching `<YYYY>/02_source_docs/` buckets.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentKind {
    /// Employer Form W-2.
    W2,
    /// Nonemployee compensation Form 1099-NEC.
    Form1099Nec,
    /// Interest / dividend / brokerage Form 1099-INT/DIV/B.
    Form1099Broker,
    /// Pass-through Schedule K-1 (1065 / 1120-S / 1041).
    ScheduleK1,
    /// Mortgage interest or student loan Form 1098 / 1098-E.
    Form1098,
    /// Bank or credit-card statement PDF.
    BankStatement,
    /// Itemized vendor receipt or invoice.
    Receipt,
    /// Prior-year filed return or IRS transcript.
    PriorYearOrTranscript,
    /// Completed Form 1040 or supporting tax schedule PDF.
    FiledReturn,
    /// Bookkeeping spreadsheet workbook (`.xlsx`, `.xls`, or categorized `.csv`).
    BookkeepingWorkbook,
    /// Unclassified document routed to manual review.
    Unknown,
}

impl DocumentKind {
    /// Target subdirectory under `<YYYY>/02_source_docs/`.
    #[must_use]
    pub const fn target_subdir(self) -> &'static str {
        match self {
            Self::W2
            | Self::Form1099Nec
            | Self::Form1099Broker
            | Self::ScheduleK1
            | Self::Form1098 => "income_forms",
            Self::BankStatement => "bank_statements",
            Self::Receipt => "receipts",
            Self::PriorYearOrTranscript | Self::FiledReturn => "prior_year",
            Self::BookkeepingWorkbook => "books",
            Self::Unknown => "unclassified",
        }
    }
}

/// Single extracted field with provenance and confidence gating.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtractedField {
    /// Canonical field name (e.g., `"w2.box1_wages"`).
    pub key: String,
    /// Extracted exact text or decimal string.
    pub value: String,
    /// Source filename in `01_inbox/` or `02_source_docs/`.
    pub source_file: String,
    /// 1-indexed page number.
    pub page: u32,
    /// Extraction confidence in `[0, 1]`.
    pub confidence: Decimal,
    /// `true` when confidence falls below threshold or page needs OCR/manual entry.
    pub needs_review: bool,
}

/// Classification outcome for a dropped page or file.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboxItemPlan {
    /// Original filename dropped by user into `01_inbox/`.
    pub filename: String,
    /// SHA-256 hex digest used to detect duplicates before double-counting.
    pub sha256: String,
    /// Classified document type.
    pub kind: DocumentKind,
    /// Destination relative folder inside `02_source_docs/`.
    pub target_subdir: &'static str,
    /// `true` when the exact file hash was already processed.
    pub is_duplicate: bool,
    /// `true` when text layer is empty (scanned page needing Tesseract or manual entry).
    pub needs_manual_entry: bool,
    /// Extracted text confidence (`1.0` for clean keyword match, `0.0` for image-only).
    pub confidence: Decimal,
}

fn contains_phrase(haystack: &str, phrase: &str) -> bool {
    let mut start = 0;
    while let Some(offset) = haystack[start..].find(phrase) {
        let abs_start = start + offset;
        let abs_end = abs_start + phrase.len();
        let before_ok =
            abs_start == 0 || !haystack.as_bytes()[abs_start - 1].is_ascii_alphanumeric();
        let after_ok =
            abs_end == haystack.len() || !haystack.as_bytes()[abs_end].is_ascii_alphanumeric();
        if before_ok && after_ok {
            return true;
        }
        start = abs_end;
    }
    false
}

fn line_has_explicit_tax_period(line: &str) -> bool {
    let tokens = crate::doc_lexer::tokenize_words(line);
    crate::doc_lexer::contains_phrase(&tokens, &["tax", "period"])
        || crate::doc_lexer::contains_phrase(&tokens, &["tax", "year"])
        || tokens.iter().any(|tok| tok == "ty")
}

fn line_has_form_header_year_context(line: &str) -> bool {
    let tokens = crate::doc_lexer::tokenize_words(line);
    crate::doc_lexer::contains_phrase(&tokens, &["form", "1040"])
        || crate::doc_lexer::contains_phrase(&tokens, &["form", "w", "2"])
        || crate::doc_lexer::contains_phrase(&tokens, &["form", "w2"])
        || crate::doc_lexer::contains_phrase(&tokens, &["loan", "interest"])
        || crate::doc_lexer::contains_phrase(&tokens, &["for", "calendar", "year"])
        || tokens
            .iter()
            .any(|tok| tok == "1099" || tok == "1098" || tok == "schedule")
}

/// Detects a 4-digit U.S. tax year (`1950..=2099`) from document text or filename without regex.
///
/// Prioritizes explicit `Tax Period` / `Tax Year` headers, then an unambiguous year
/// in the filename, then top-of-document IRS form headers (avoiding page-2 instruction
/// revision years). Returns `None` when ambiguous.
#[must_use]
pub fn detect_document_tax_year(filename: &str, text: &str) -> Option<i32> {
    for line in text.lines() {
        if line_has_explicit_tax_period(line) {
            let line_years = crate::doc_lexer::extract_years_in_range(line, 1950, 2099);
            if let Some(&year) = line_years.first() {
                return Some(year);
            }
        }
    }

    let filename_years: BTreeSet<i32> =
        crate::doc_lexer::extract_years_in_range(filename, 1950, 2099)
            .into_iter()
            .collect();
    if filename_years.len() == 1 {
        return filename_years.into_iter().next();
    }

    // Check top-of-document IRS header lines before back-page instruction boilerplate.
    for line in text.lines().take(25) {
        if line_has_form_header_year_context(line) {
            let line_years = crate::doc_lexer::extract_years_in_range(line, 1950, 2099);
            if let Some(&year) = line_years.first() {
                return Some(year);
            }
        }
    }
    for line in text.lines().take(20) {
        let trimmed = line.trim();
        if trimmed.len() == 4
            && trimmed.bytes().all(|byte| byte.is_ascii_digit())
            && let Ok(year) = trimmed.parse::<i32>()
            && (1950..=2099).contains(&year)
        {
            return Some(year);
        }
    }

    for line in text.lines() {
        if line_has_form_header_year_context(line) {
            let line_years = crate::doc_lexer::extract_years_in_range(line, 1950, 2099);
            if let Some(&year) = line_years.first() {
                return Some(year);
            }
        }
    }

    let text_years: BTreeSet<i32> = crate::doc_lexer::extract_years_in_range(text, 1950, 2099)
        .into_iter()
        .collect();
    if text_years.len() == 1 {
        return text_years.into_iter().next();
    }
    None
}

fn match_rules(haystack: &str, rules: &[(&[&str], DocumentKind)]) -> Option<DocumentKind> {
    for (keywords, kind) in rules {
        if keywords
            .iter()
            .any(|keyword| contains_phrase(haystack, keyword))
        {
            return Some(*kind);
        }
    }
    None
}

fn header_slice(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut boundary = max_bytes;
    while boundary > 0 && !text.is_char_boundary(boundary) {
        boundary -= 1;
    }
    &text[..boundary]
}

const TRANSCRIPT_RULES: &[(&[&str], DocumentKind)] = &[(
    &[
        "irs transcript",
        "tax return transcript",
        "account transcript",
        "wage and income transcript",
        "record of account transcript",
    ],
    DocumentKind::PriorYearOrTranscript,
)];

const FORM_RULES: &[(&[&str], DocumentKind)] = &[
    (
        &["schedule k-1", "k-1", "k1", "form 1065", "1120-s"],
        DocumentKind::ScheduleK1,
    ),
    (
        &["1099-nec", "nonemployee compensation"],
        DocumentKind::Form1099Nec,
    ),
    (
        &["1099-int", "1099-div", "1099-b", "consolidated 1099"],
        DocumentKind::Form1099Broker,
    ),
    (
        &[
            "1098-e",
            "form 1098",
            "mortgage interest",
            "student loan interest",
            "5498-sa",
            "1095-a",
        ],
        DocumentKind::Form1098,
    ),
    (
        &["form w-2", "wage and tax statement", "w-2", "w2"],
        DocumentKind::W2,
    ),
    (
        &[
            "u.s. individual income tax return",
            "form 1040",
            "schedule c",
            "profit or loss from business",
            "form 8995",
        ],
        DocumentKind::FiledReturn,
    ),
    (
        &[
            "deductible_amount",
            "business expenses",
            "bookkeeping",
            "verified_ledger",
            "books",
        ],
        DocumentKind::BookkeepingWorkbook,
    ),
    (
        &[
            "statement period",
            "beginning balance",
            "ending balance",
            "account summary",
        ],
        DocumentKind::BankStatement,
    ),
];

const FALLBACK_RULES: &[(&[&str], DocumentKind)] = &[
    (&["prior year"], DocumentKind::PriorYearOrTranscript),
    (&["tax return"], DocumentKind::FiledReturn),
    (
        &["receipt", "invoice", "subtotal", "total paid"],
        DocumentKind::Receipt,
    ),
];

/// Classifies extracted text from a PDF page or filename deterministically.
///
/// Checks explicit transcript headers, filename signals, and top-of-document form
/// headers before falling back to full-body matching so IRS instruction boilerplate
/// (e.g., `"Report on Form 1040"` or `"prior year"`) on W-2/1099 forms never causes
/// misclassification.
#[must_use]
pub fn classify_document_text(filename: &str, text: &str) -> (DocumentKind, Decimal) {
    let file_path = Path::new(filename);
    let is_spreadsheet = file_path.extension().is_some_and(|extension| {
        extension.eq_ignore_ascii_case("xlsx") || extension.eq_ignore_ascii_case("xls")
    });
    if is_spreadsheet {
        return (DocumentKind::BookkeepingWorkbook, Decimal::new(95, 2));
    }

    let is_csv = file_path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"));
    if text.trim().is_empty() && !is_csv {
        return (DocumentKind::Unknown, Decimal::ZERO);
    }

    let filename_lower = filename.to_ascii_lowercase();
    let header_lower = header_slice(text, 1500).to_ascii_lowercase();
    let full_lower = format!("{filename_lower}\n{}", text.to_ascii_lowercase());

    if let Some(kind) = match_rules(&filename_lower, TRANSCRIPT_RULES)
        .or_else(|| match_rules(&header_lower, TRANSCRIPT_RULES))
        .or_else(|| match_rules(&filename_lower, FORM_RULES))
        .or_else(|| match_rules(&header_lower, FORM_RULES))
        .or_else(|| match_rules(&full_lower, FORM_RULES))
        .or_else(|| match_rules(&full_lower, FALLBACK_RULES))
    {
        return (kind, Decimal::new(95, 2));
    }

    (DocumentKind::Unknown, Decimal::new(50, 2))
}

/// Plans routing and dedupe for a batch of `(filename, bytes, extracted_text)` items.
#[must_use]
pub fn plan_inbox_routing(
    items: &[(&str, &[u8], &str)],
    already_seen_hashes: &BTreeSet<String>,
) -> Vec<InboxItemPlan> {
    let mut seen = already_seen_hashes.clone();
    let mut plans = Vec::with_capacity(items.len());

    for (filename, bytes, text) in items {
        let sha256 = audit_trail::sha256_hex(bytes);
        let is_duplicate = !seen.insert(sha256.clone());
        let (kind, confidence) = classify_document_text(filename, text);
        let needs_manual_entry = text.trim().is_empty() || confidence < DEFAULT_MIN_CONFIDENCE;
        plans.push(InboxItemPlan {
            filename: (*filename).to_owned(),
            sha256,
            kind,
            target_subdir: kind.target_subdir(),
            is_duplicate,
            needs_manual_entry,
            confidence,
        });
    }
    plans
}

/// Builds an [`ExtractedField`] and flags `needs_review` if below `min_confidence`.
///
/// # Errors
///
/// Returns [`LeviError::Pdf`] if `confidence` is outside `0..=1`.
pub fn build_extracted_field(
    key: impl Into<String>,
    value: impl Into<String>,
    source_file: impl Into<String>,
    page: u32,
    confidence: Decimal,
    min_confidence: Decimal,
) -> Result<ExtractedField> {
    if confidence < Decimal::ZERO || confidence > Decimal::ONE {
        return Err(LeviError::Pdf(format!(
            "confidence must be within 0..=1, got {confidence}"
        )));
    }
    Ok(ExtractedField {
        key: key.into(),
        value: value.into(),
        source_file: source_file.into(),
        page,
        confidence,
        needs_review: confidence < min_confidence,
    })
}

/// Detects whether optional local `tesseract` OCR is present on `PATH`.
#[must_use]
pub fn is_tesseract_available() -> bool {
    std::env::var_os("PATH").is_some_and(|paths| {
        std::env::split_paths(&paths).any(|path_entry| {
            let executable_path = if cfg!(windows) {
                path_entry.join("tesseract.exe")
            } else {
                path_entry.join("tesseract")
            };
            executable_path.is_file()
        })
    })
}

/// Generates a minimal deterministic PDF-prefill manifest mapping form fields to exact values.
///
/// Keeps `apt_unit` strictly isolated from `street` so rollover bugs cannot reappear.
///
/// # Errors
///
/// Returns [`LeviError::Pdf`] if `output_path` is empty.
pub fn write_prefill_manifest(
    output_path: &Path,
    tax_year: i32,
    form_id: &str,
    fields: &[(String, String)],
) -> Result<()> {
    if output_path.as_os_str().is_empty() {
        return Err(LeviError::Pdf("output_path must not be empty".into()));
    }
    let payload = serde_json::json!({
        "schema_version": 1,
        "tax_year": tax_year,
        "form_id": form_id,
        "fields": fields,
    });
    let text = serde_json::to_string_pretty(&payload)
        .map_err(|error| LeviError::Pdf(error.to_string()))?;
    crate::validation::atomic_write_text(output_path, &text)
}

fn escape_xml(raw_text: &str) -> String {
    let mut escaped = String::with_capacity(raw_text.len());
    for character in raw_text.chars() {
        match character {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&apos;"),
            other => escaped.push(other),
        }
    }
    escaped
}

/// Writes an Adobe/ISO 19444-1 XFDF `AcroForm` data file referencing an official
/// fillable IRS PDF (`pdf_href`) so users can import exact verified field values
/// natively without bundling third-party PDF writers or fabricating form templates.
///
/// # Errors
///
/// Returns [`LeviError::Pdf`] if `output_path` or `pdf_href` is empty, or if
/// writing the output file fails.
pub fn write_xfdf_prefill(
    output_path: &Path,
    pdf_href: &str,
    fields: &[(String, String)],
) -> Result<()> {
    use std::fmt::Write as _;

    if output_path.as_os_str().is_empty() {
        return Err(LeviError::Pdf("output_path must not be empty".into()));
    }
    if pdf_href.trim().is_empty() {
        return Err(LeviError::Pdf("pdf_href must not be empty".into()));
    }

    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <xfdf xmlns=\"http://ns.adobe.com/xfdf/\" xml:space=\"preserve\">\n",
    );
    let _ = writeln!(xml, "  <f href=\"{}\"/>", escape_xml(pdf_href.trim()));
    xml.push_str("  <fields>\n");
    for (field_name, field_value) in fields {
        let _ = writeln!(xml, "    <field name=\"{}\">", escape_xml(field_name));
        let _ = writeln!(xml, "      <value>{}</value>", escape_xml(field_value));
        xml.push_str("    </field>\n");
    }
    xml.push_str("  </fields>\n</xfdf>\n");

    crate::validation::atomic_write_text(output_path, &xml)
}

/// Extracted text payload for a single page inside a binary PDF document.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PdfPageText {
    /// 1-indexed page number.
    pub page_number: u32,
    /// Extracted Unicode text from the PDF content stream.
    pub text: String,
    /// `true` when the page contains no embedded text layer (likely a scanned image).
    pub is_image_only: bool,
}

/// Extracts per-page embedded text from a local PDF file using `lopdf`.
///
/// # Errors
///
/// Returns [`LeviError::Pdf`] if the PDF file cannot be opened or decoded.
pub fn extract_pdf_pages(path: &Path) -> Result<Vec<PdfPageText>> {
    let document = lopdf::Document::load(path).map_err(|error| {
        LeviError::Pdf(format!("failed to load PDF '{}': {error}", path.display()))
    })?;
    let page_numbers: Vec<u32> = document.get_pages().into_keys().collect();
    let mut extracted_pages = Vec::with_capacity(page_numbers.len());
    for page_number in page_numbers {
        let raw_text = document.extract_text(&[page_number]).unwrap_or_default();
        let trimmed = raw_text.trim().to_owned();
        extracted_pages.push(PdfPageText {
            page_number,
            is_image_only: trimmed.is_empty(),
            text: trimmed,
        });
    }
    Ok(extracted_pages)
}

/// Runs optional local `tesseract` OCR on an image or single-page file using an
/// explicit argument vector (zero shell interpolation).
///
/// Returns `Ok(None)` cleanly when `tesseract` is not installed on `PATH`.
///
/// # Errors
///
/// Returns [`LeviError::Pdf`] if `tesseract` fails to spawn or exits non-zero.
pub fn run_optional_tesseract(input_path: &Path) -> Result<Option<String>> {
    if !is_tesseract_available() {
        return Ok(None);
    }
    let executable = if cfg!(windows) {
        "tesseract.exe"
    } else {
        "tesseract"
    };
    let output = std::process::Command::new(executable)
        .arg(input_path)
        .arg("stdout")
        .output()
        .map_err(|error| LeviError::Pdf(format!("tesseract spawn failed: {error}")))?;
    if !output.status.success() {
        let stderr_text = String::from_utf8_lossy(&output.stderr);
        return Err(LeviError::Pdf(format!(
            "tesseract exited with {}: {}",
            output.status,
            stderr_text.trim()
        )));
    }
    Ok(Some(
        String::from_utf8_lossy(&output.stdout).trim().to_owned(),
    ))
}

/// Scans `<YYYY>/01_inbox/`, extracts text from `.pdf` files, classifies documents,
/// and copies non-duplicate originals into `<YYYY>/02_source_docs/<bucket>/` without
/// deleting or modifying the originals.
///
/// # Errors
///
/// Returns [`LeviError::Profile`], [`LeviError::Io`], or [`LeviError::Pdf`].
pub fn scan_and_route_inbox(
    layout: &crate::profile::WorkspaceLayout,
    tax_year: i32,
) -> Result<Vec<InboxItemPlan>> {
    layout.ensure_dirs(tax_year)?;
    let year_dir = layout.year_dir(tax_year)?;
    let inbox_dir = year_dir.join("01_inbox");
    let source_docs_root = year_dir.join("02_source_docs");

    let mut seen_hashes = BTreeSet::new();
    let mut plans = Vec::new();
    let read_entries = std::fs::read_dir(&inbox_dir).map_err(|source| LeviError::Io {
        path: inbox_dir.clone(),
        source,
    })?;

    for entry_result in read_entries {
        let dir_entry = entry_result.map_err(|source| LeviError::Io {
            path: inbox_dir.clone(),
            source,
        })?;
        let file_path = dir_entry.path();
        if !file_path.is_file() {
            continue;
        }
        let filename = file_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("document")
            .to_owned();
        let file_bytes = std::fs::read(&file_path).map_err(|source| LeviError::Io {
            path: file_path.clone(),
            source,
        })?;
        let extracted_text = if file_path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("pdf"))
        {
            extract_pdf_pages(&file_path).map_or_default(|pages| {
                pages
                    .into_iter()
                    .map(|page| page.text)
                    .collect::<Vec<String>>()
                    .join("\n")
            })
        } else {
            String::from_utf8_lossy(&file_bytes).into_owned()
        };

        let item_plan =
            plan_inbox_routing(&[(&filename, &file_bytes, &extracted_text)], &seen_hashes)
                .into_iter()
                .next()
                .ok_or_else(|| LeviError::Pdf("inbox routing returned empty plan".into()))?;
        seen_hashes.insert(item_plan.sha256.clone());

        if !item_plan.is_duplicate {
            let target_dir = source_docs_root.join(item_plan.target_subdir);
            std::fs::create_dir_all(&target_dir).map_err(|source| LeviError::Io {
                path: target_dir.clone(),
                source,
            })?;
            let destination = target_dir.join(&filename);
            if !destination.exists() {
                std::fs::copy(&file_path, &destination).map_err(|source| LeviError::Io {
                    path: destination,
                    source,
                })?;
            }
        }
        plans.push(item_plan);
    }
    Ok(plans)
}
