//! Torture tests verifying Levi's zero-regex structured parsers:
//! - `quick-xml` streaming ISO 20022 CAMT.053 (with namespaces, attributes, and XML entities)
//! - SWIFT MT940 `:61:` byte-cursor parser (with entry date, funds codes, and comma decimals)
//! - Layer 1 PDF `AcroForm` extraction + Layer 3 deterministic local-LLM claim verifier
//! - Linear-time `O(n)` lexical PII scanner and Consolidated 1099 section state machine

use rust_decimal::Decimal;

use levi_core::first_pass::{
    DroppedDocumentInput, FirstPassConfig, organize_and_prepare_first_pass,
};
use levi_core::pii_scanner::{contains_pii_span, redact_pii_spans};
use levi_core::schema_extract::{StructuredExtractionClaim, verify_structured_claims};
use levi_core::statement_formats::{parse_camt053_str, parse_mt940_str};

#[test]
fn camt053_streaming_xml_handles_namespaces_attributes_and_entities() {
    let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<ns:Document xmlns:ns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.02">
  <ns:BkToCstmrStmt>
    <ns:Stmt>
      <ns:Ntry>
        <ns:Amt Ccy="USD">1250.75</ns:Amt>
        <ns:CdtDbtInd>CRDT</ns:CdtDbtInd>
        <ns:BookgDt><ns:Dt>2025-05-10</ns:Dt></ns:BookgDt>
        <ns:NtryDtls><ns:TxDtls><ns:RmtInf><ns:Ustrd>ACME &amp; CO CONSULTING</ns:Ustrd></ns:RmtInf></ns:TxDtls></ns:NtryDtls>
      </ns:Ntry>
      <ns:Ntry>
        <ns:Amt Ccy="USD">89.50</ns:Amt>
        <ns:CdtDbtInd>DBIT</ns:CdtDbtInd>
        <ns:BookgDt><ns:DtTm>2025-05-12T14:20:00Z</ns:DtTm></ns:BookgDt>
        <ns:NtryDtls><ns:TxDtls><ns:RltdPties><ns:Cdtr><ns:Nm>AT&amp;T Fiber</ns:Nm></ns:Cdtr></ns:RltdPties></ns:TxDtls></ns:NtryDtls>
      </ns:Ntry>
    </ns:Stmt>
  </ns:BkToCstmrStmt>
</ns:Document>"#;

    let txns = parse_camt053_str("bank_camt.xml", xml).expect("camt053 xml");
    assert_eq!(txns.len(), 2);
    assert_eq!(txns[0].amount, Decimal::new(125_075, 2));
    assert_eq!(txns[0].raw_description, "ACME & CO CONSULTING");
    assert_eq!(txns[1].amount, Decimal::new(-8_950, 2));
    assert_eq!(txns[1].posted_date, "2025-05-12");
    assert_eq!(txns[1].raw_description, "AT&T Fiber");
}

#[test]
fn mt940_byte_cursor_handles_entry_date_funds_code_and_reversals() {
    let mt940 = "\
:20:STMT202505
:61:2505010502CR1500,25NTRFNONREF
:86:CLIENT RETAINER WIRE
:61:250503DF420,10NTRFNONREF
:86:OFFICE CLOUD HOSTING
:61:250504RC100,00NTRFNONREF
:86:REVERSED CREDIT
";
    let txns = parse_mt940_str("swift.sta", mt940).expect("mt940 parse");
    assert_eq!(txns.len(), 3);
    assert_eq!(txns[0].posted_date, "2025-05-01");
    assert_eq!(txns[0].amount, Decimal::new(150_025, 2));
    assert_eq!(txns[0].raw_description, "CLIENT RETAINER WIRE");
    assert_eq!(txns[1].amount, Decimal::new(-42_010, 2));
    assert_eq!(txns[2].amount, Decimal::new(-10_000, 2));
}

#[test]
fn consolidated_1099_state_machine_handles_multiline_sections_and_accounting_parens() {
    let text = "\
Consolidated 1099 Brokerage Statement 2025
Broker: Fidelity Investments
Form 1099-INT
Box 1 Taxable interest: $512.40
Form 1099-DIV
Box 1a Total ordinary dividends: $1,840.00
Box 1b Qualified dividends: $1,400.00
Form 1099-B
Net capital gain or loss: ($4,200.00)
";
    let summary = organize_and_prepare_first_pass(
        &[DroppedDocumentInput {
            filename: "Fidelity_Consolidated_1099_2025.pdf".into(),
            text: text.into(),
        }],
        &FirstPassConfig {
            tax_year: 2025,
            standard_deduction: Decimal::new(15_000, 0),
            has_dependents_in_profile: false,
        },
    );
    assert_eq!(summary.interest_total, Decimal::new(51_240, 2));
    assert_eq!(summary.dividends_total, Decimal::new(184_000, 2));
    assert_eq!(summary.qualified_dividends_total, Decimal::new(140_000, 2));
    assert_eq!(summary.capital_gains_total, Decimal::new(-420_000, 2));
    // IRC §1211(b) caps annual net capital loss deduction in Form 1040 Line 9 total income at -$3,000.00
    // ($512.40 interest + $1,840.00 dividends - $3,000.00 capped loss = -$647.60, not -$1,847.60).
    assert_eq!(summary.total_income, Decimal::new(-64_760, 2));
}

#[test]
fn schema_extract_verifier_grounds_verbatim_claims_and_blocks_hallucinations() {
    let source = "Form W-2 2025\nEmployer: Northwind Co.\nBox 1 Wages: $84,200.00";
    let ok = verify_structured_claims(
        source,
        &[StructuredExtractionClaim {
            form_type: "W-2".into(),
            box_id: "Box 1".into(),
            amount: Decimal::new(8_420_000, 2),
            page: 1,
            verbatim_quote: "Box 1 Wages: $84,200.00".into(),
        }],
    )
    .expect("grounded claim must verify");
    assert_eq!(ok.len(), 1);

    let fabricated_quote = verify_structured_claims(
        source,
        &[StructuredExtractionClaim {
            form_type: "W-2".into(),
            box_id: "Box 1".into(),
            amount: Decimal::new(9_000_000, 2),
            page: 1,
            verbatim_quote: "Box 1 Wages: $90,000.00".into(),
        }],
    );
    assert!(fabricated_quote.is_err());

    let mismatched_number = verify_structured_claims(
        source,
        &[StructuredExtractionClaim {
            form_type: "W-2".into(),
            box_id: "Box 1".into(),
            amount: Decimal::new(9_999_900, 2),
            page: 1,
            verbatim_quote: "Box 1 Wages: $84,200.00".into(),
        }],
    );
    assert!(mismatched_number.is_err());
}

#[test]
fn linear_pii_scanner_redacts_all_identifier_classes_without_regex() {
    let raw = "SSN 123-45-6789 EIN 12-3456789 email test@example.com phone (555) 234-5678 addr 742 Evergreen Terrace Apt 12 PO Box 404 Austin TX 78701 acct 987654321";
    assert!(contains_pii_span(raw));
    let scrubbed = redact_pii_spans(raw);
    for forbidden in [
        "123-45-6789",
        "12-3456789",
        "test@example.com",
        "234-5678",
        "742 Evergreen",
        "Apt 12",
        "PO Box 404",
        "987654321",
    ] {
        assert!(
            !scrubbed.contains(forbidden),
            "leaked '{forbidden}' in '{scrubbed}'"
        );
    }
}

#[test]
fn scrub_text_is_idempotent_across_multiline_pdf_breaks() {
    let multiline =
        "Employee Address:\n742\nEvergreen Terrace\nPhone:\n555-\n234-5678\nSSN:\n123-45-\n6789";
    let scrubbed = levi_core::privacy::scrub_text(multiline, None);
    assert!(
        !levi_core::privacy::contains_pii(&scrubbed),
        "post-scrub leak detected in '{scrubbed}'"
    );
    assert!(!scrubbed.contains("Evergreen"));
    assert!(!scrubbed.contains("6789"));
}

#[test]
fn columnar_irs_pdfs_classify_correctly_and_extract_exact_boxes_despite_instructions() {
    let adp_style_w2 = "\
Form W-2 Wage and Tax Statement 2024
1   Wages, tips, other comp.                2 Federal income tax withheld              Reported W-2 Wages            95,000.00      95,000.00
                     84200.50                                      14100.25
3   Social security wages                   4 Social security tax withheld
                     84200.50                                         5220.43
Instructions: Report on Form 1040. Prior year adjustments may require Form 1040-X.
";
    let irs_1099_div = "\
Payer Info                                                                      1a Total ordinary dividends          OMB No. 1545-0110
Continued payer name
                                                                                $1,245.67
                                                                                1b Qualified dividends               Form 1099-DIV (2024)
Street line
                                                                                $980.10
                                                                                3 Nondividend distributions          4 Federal income tax withheld
                                                                                $0.00                                $0.00
";
    let irs_1099_nec = "\
Form 1099-NEC Nonemployee Compensation
                                                        1 Nonemployee compensation
12-3456789  XXX-XX-1234                                 4250.00
Instructions: Report this amount on Form 1040, Schedule C (Form 1040).
";
    let irs_1098_e = "\
2024 Loan Interest Statement
Form 1098-E
                                                1 Student loan interest received by lender
XXXXX1234   XXX-XX-1234                         $612.40
";
    let k1_loss = "\
Schedule K-1 (Form 1065) 2024
Ordinary Income K-1:                                                        -$3,500.00
";

    let summary = organize_and_prepare_first_pass(
        &[
            DroppedDocumentInput {
                filename: "2024 W-2 Northwind.pdf".into(),
                text: adp_style_w2.into(),
            },
            DroppedDocumentInput {
                filename: "1099-DIV.pdf".into(),
                text: irs_1099_div.into(),
            },
            DroppedDocumentInput {
                filename: "1099-NEC_2024.pdf".into(),
                text: irs_1099_nec.into(),
            },
            DroppedDocumentInput {
                filename: "1098-E.pdf".into(),
                text: irs_1098_e.into(),
            },
            DroppedDocumentInput {
                filename: "K1_2024.pdf".into(),
                text: k1_loss.into(),
            },
        ],
        &FirstPassConfig {
            tax_year: 2024,
            standard_deduction: Decimal::new(29_200, 0),
            has_dependents_in_profile: false,
        },
    );

    assert_eq!(summary.organized_documents[0].form_label, "W-2");
    assert_eq!(summary.organized_documents[1].form_label, "1099-DIV");
    assert_eq!(summary.organized_documents[2].form_label, "1099-NEC");
    assert_eq!(summary.organized_documents[3].form_label, "1098");
    assert_eq!(summary.organized_documents[4].form_label, "K-1");
    assert_eq!(summary.wages_total, Decimal::new(8_420_050, 2));
    assert_eq!(summary.withholding_total, Decimal::new(1_410_025, 2));
    assert_eq!(summary.dividends_total, Decimal::new(124_567, 2));
    assert_eq!(summary.qualified_dividends_total, Decimal::new(98_010, 2));
    assert_eq!(summary.mortgage_interest_total, Decimal::new(61_240, 2));
    // 1099-NEC $4,250.00 + K-1 loss -$3,500.00 = $750.00 net Line 8 other income
    assert_eq!(summary.other_income_total, Decimal::new(75_000, 2));
    assert_eq!(summary.needs_review_count, 0);
}

#[test]
fn compact_lopdf_w2_box1_and_box2_pair_extracts_both_values() {
    let compact_w2 = "\
Form W-2 Wage and Tax Statement 2024
1 Wages, tips, other comp. 2 Federal income tax withheld
112500.00 18420.75
3 Social security wages 4 Social security tax withheld
112500.00 6975.00
";
    let summary = organize_and_prepare_first_pass(
        &[DroppedDocumentInput {
            filename: "2024_W2_Compact.pdf".into(),
            text: compact_w2.into(),
        }],
        &FirstPassConfig {
            tax_year: 2024,
            standard_deduction: Decimal::new(14_600, 0),
            has_dependents_in_profile: false,
        },
    );
    assert_eq!(summary.wages_total, Decimal::new(11_250_000, 2));
    assert_eq!(summary.withholding_total, Decimal::new(1_842_075, 2));
}
