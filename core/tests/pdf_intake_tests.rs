//! Integration tests for `core/src/pdf_intake.rs`.

mod common;

use std::collections::BTreeSet;

use levi_core::error::LeviError;
use levi_core::pdf_intake::{self, DocumentKind};

#[test]
fn routes_digital_docs_dedupes_hashes_and_flags_image_only_scans() {
    let items: Vec<(&str, &[u8], &str)> = vec![
        ("acme.pdf", b"w2-bytes", "Form W-2 Wage and Tax Statement"),
        (
            "acme_copy.pdf",
            b"w2-bytes",
            "Form W-2 Wage and Tax Statement",
        ),
        ("scan_001.pdf", b"scan-bytes", "   "),
        (
            "jan_apr.pdf",
            b"stmt-bytes",
            "Statement Period Beginning Balance Ending Balance",
        ),
    ];
    let plans = pdf_intake::plan_inbox_routing(&items, &BTreeSet::new());
    assert_eq!(plans[0].kind, DocumentKind::W2);
    assert_eq!(plans[0].target_subdir, "income_forms");
    assert!(!plans[0].is_duplicate);

    assert!(plans[1].is_duplicate);

    assert_eq!(plans[2].kind, DocumentKind::Unknown);
    assert!(plans[2].needs_manual_entry);

    assert_eq!(plans[3].kind, DocumentKind::BankStatement);
    assert_eq!(plans[3].target_subdir, "bank_statements");
}

#[test]
fn validates_confidence_bounds_and_writes_prefill_manifest() {
    let flagged = pdf_intake::build_extracted_field(
        "w2.box1",
        "85000.00",
        "acme.pdf",
        1,
        common::dec("0.72"),
        pdf_intake::DEFAULT_MIN_CONFIDENCE,
    )
    .expect("field");
    assert!(flagged.needs_review);

    assert!(matches!(
        pdf_intake::build_extracted_field(
            "w2.box1",
            "85000.00",
            "acme.pdf",
            1,
            common::dec("1.5"),
            pdf_intake::DEFAULT_MIN_CONFIDENCE,
        ),
        Err(LeviError::Pdf(_))
    ));

    let temp_directory = tempfile::tempdir().expect("tempdir");
    let manifest_path = temp_directory.path().join("Form_1040_prefill.json");
    pdf_intake::write_prefill_manifest(
        &manifest_path,
        2024,
        "1040",
        &[
            ("street".into(), "742 Evergreen Terrace".into()),
            ("apt_unit".into(), "4B".into()),
        ],
    )
    .expect("write manifest");
    assert!(manifest_path.is_file());
}

#[test]
fn classify_document_text_respects_word_boundaries() {
    let (non_w2_kind, _) = pdf_intake::classify_document_text("view2.pdf", "quarterly summary");
    assert_eq!(non_w2_kind, DocumentKind::Unknown);

    let (k1_kind, _) = pdf_intake::classify_document_text("partner.pdf", "Attached K1\nBox 1");
    assert_eq!(k1_kind, DocumentKind::ScheduleK1);
}

#[test]
fn writes_escaped_xfdf_prefill_and_rejects_empty_href() {
    let temp_directory = tempfile::tempdir().expect("tempdir");
    let xfdf_path = temp_directory.path().join("f1040_2025.xfdf");

    pdf_intake::write_xfdf_prefill(
        &xfdf_path,
        "f1040--2025.pdf?rev=1&lang=en",
        &[
            (
                "topmostSubform[0].Page1[0].f1_01[0]".into(),
                "A & B <Co>".into(),
            ),
            ("apt_unit".into(), "\"4'B\"".into()),
        ],
    )
    .expect("write xfdf");

    let xml = std::fs::read_to_string(&xfdf_path).expect("read xfdf");
    assert!(xml.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(xml.contains("<f href=\"f1040--2025.pdf?rev=1&amp;lang=en\"/>"));
    assert!(xml.contains("<field name=\"topmostSubform[0].Page1[0].f1_01[0]\">"));
    assert!(xml.contains("<value>A &amp; B &lt;Co&gt;</value>"));
    assert!(xml.contains("<value>&quot;4&apos;B&quot;</value>"));
    assert!(xml.contains("</xfdf>"));

    assert!(matches!(
        pdf_intake::write_xfdf_prefill(&xfdf_path, "   ", &[]),
        Err(LeviError::Pdf(_))
    ));
}
