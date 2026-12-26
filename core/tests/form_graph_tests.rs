//! Integration tests for the declarative cross-form DAG (`petgraph` + `zen-expression`).

mod common;

use std::collections::BTreeMap;

use levi_core::error::LeviError;
use levi_core::form_graph::{self, FormCitation, FormNode, FormPack};

fn passthrough_poc_pack() -> FormPack {
    FormPack {
        schema_version: 1,
        tax_year: 2024,
        id: "us_federal_k1_to_1040_poc".into(),
        nodes: vec![
            FormNode {
                id: "f1065.k1.box1".into(),
                description: "Partnership K-1 Box 1 ordinary business income (loss)".into(),
                depends_on: Vec::new(),
                formula: None,
                round_scale: None,
                citation: Some(FormCitation {
                    source: "IRS Schedule K-1 (Form 1065)".into(),
                    line_ref: "Box 1".into(),
                    authority: Some("IRC §702(a)".into()),
                }),
            },
            FormNode {
                id: "f1120s.k1.box1".into(),
                description: "S-Corp K-1 Box 1 ordinary business income (loss)".into(),
                depends_on: Vec::new(),
                formula: None,
                round_scale: None,
                citation: Some(FormCitation {
                    source: "IRS Schedule K-1 (Form 1120-S)".into(),
                    line_ref: "Box 1".into(),
                    authority: Some("IRC §1366(a)".into()),
                }),
            },
            FormNode {
                id: "f1040.sch_c.line31".into(),
                description: "Sole proprietorship net profit or (loss)".into(),
                depends_on: Vec::new(),
                formula: None,
                round_scale: None,
                citation: Some(FormCitation {
                    source: "IRS Schedule C (Form 1040)".into(),
                    line_ref: "Line 31".into(),
                    authority: None,
                }),
            },
            FormNode {
                id: "f1040.sch_e.line32".into(),
                description: "Total partnership and S corporation income or (loss)".into(),
                depends_on: vec!["f1065.k1.box1".into(), "f1120s.k1.box1".into()],
                formula: Some("f1065.k1.box1 + f1120s.k1.box1".into()),
                round_scale: Some(2),
                citation: Some(FormCitation {
                    source: "IRS Schedule E (Form 1040)".into(),
                    line_ref: "Part II, Line 32".into(),
                    authority: None,
                }),
            },
            FormNode {
                id: "f1040.line8".into(),
                description: "Additional income from Schedule 1 (Schedule C + Schedule E)".into(),
                depends_on: vec!["f1040.sch_c.line31".into(), "f1040.sch_e.line32".into()],
                formula: Some("f1040.sch_c.line31 + f1040.sch_e.line32".into()),
                round_scale: Some(2),
                citation: Some(FormCitation {
                    source: "IRS Form 1040".into(),
                    line_ref: "Line 8 / Schedule 1, Line 10".into(),
                    authority: None,
                }),
            },
        ],
    }
}

#[test]
fn evaluates_k1_1065_and_1120s_into_1040_line8_with_exact_decimals() {
    let pack = passthrough_poc_pack();
    let mut inputs = BTreeMap::new();
    // Include classic binary-float trap values (0.10 + 0.20 + 0.30 == 0.60 exact).
    inputs.insert("f1065.k1.box1".into(), common::dec("1000.10"));
    inputs.insert("f1120s.k1.box1".into(), common::dec("250.20"));
    inputs.insert("f1040.sch_c.line31".into(), common::dec("49.30"));

    let result = form_graph::evaluate_form_pack(&pack, &inputs).expect("evaluate pack");
    assert_eq!(
        result.values.get("f1040.sch_e.line32"),
        Some(&common::dec("1250.30"))
    );
    assert_eq!(
        result.values.get("f1040.line8"),
        Some(&common::dec("1299.60"))
    );
    assert_eq!(result.citations.len(), 5);

    let pos_1065 = result
        .evaluation_order
        .iter()
        .position(|id| id == "f1065.k1.box1")
        .expect("1065 pos");
    let pos_sch_e = result
        .evaluation_order
        .iter()
        .position(|id| id == "f1040.sch_e.line32")
        .expect("sch_e pos");
    let pos_line8 = result
        .evaluation_order
        .iter()
        .position(|id| id == "f1040.line8")
        .expect("line8 pos");
    assert!(pos_1065 < pos_sch_e && pos_sch_e < pos_line8);
}

#[test]
fn rejects_cycle_via_petgraph_toposort() {
    let pack = FormPack {
        schema_version: 1,
        tax_year: 2024,
        id: "cyclic_pack".into(),
        nodes: vec![
            FormNode {
                id: "a".into(),
                description: "Node A".into(),
                depends_on: vec!["b".into()],
                formula: Some("b + 1".into()),
                round_scale: None,
                citation: None,
            },
            FormNode {
                id: "b".into(),
                description: "Node B".into(),
                depends_on: vec!["a".into()],
                formula: Some("a + 1".into()),
                round_scale: None,
                citation: None,
            },
        ],
    };

    let err = form_graph::evaluate_form_pack(&pack, &BTreeMap::new());
    assert!(matches!(err, Err(LeviError::FormGraph(msg)) if msg.contains("cycle")));
}

#[test]
fn rejects_missing_inputs_unknown_deps_and_bad_formulas() {
    let pack = passthrough_poc_pack();
    let missing_err = form_graph::evaluate_form_pack(&pack, &BTreeMap::new());
    assert!(matches!(missing_err, Err(LeviError::FormGraph(msg)) if msg.contains("missing")));

    let unknown_dep = FormPack {
        schema_version: 1,
        tax_year: 2024,
        id: "unknown_dep".into(),
        nodes: vec![FormNode {
            id: "x".into(),
            description: "Bad dep".into(),
            depends_on: vec!["ghost".into()],
            formula: Some("ghost".into()),
            round_scale: None,
            citation: None,
        }],
    };
    assert!(matches!(
        form_graph::evaluate_form_pack(&unknown_dep, &BTreeMap::new()),
        Err(LeviError::FormGraph(msg)) if msg.contains("unknown")
    ));

    let bad_formula = FormPack {
        schema_version: 1,
        tax_year: 2024,
        id: "bad_formula".into(),
        nodes: vec![FormNode {
            id: "x".into(),
            description: "Non-numeric".into(),
            depends_on: Vec::new(),
            formula: Some("'hello'".into()),
            round_scale: None,
            citation: None,
        }],
    };
    assert!(matches!(
        form_graph::evaluate_form_pack(&bad_formula, &BTreeMap::new()),
        Err(LeviError::FormGraph(msg)) if msg.contains("number")
    ));
}

#[test]
fn all_six_declarative_form_packs_evaluate_cleanly() {
    type PackCase<'a> = (&'a str, &'a [(&'a str, &'a str)], &'a str, &'a str);
    let forms_directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../rules/forms");
    let cases: [PackCase<'_>; 6] = [
        (
            "1040_core.json",
            &[
                ("w2.box1", "100000"),
                ("schc.net", "15000"),
                ("k1.passive_nonpassive", "5000"),
            ],
            "f1040.total_income",
            "120000",
        ),
        (
            "1065_partnership.json",
            &[
                ("f1065.gross_receipts", "90000"),
                ("f1065.deductions", "30000"),
                ("f1065.guaranteed_pmts", "10000"),
            ],
            "f1065.ordinary_income",
            "50000",
        ),
        (
            "1120_ccorp.json",
            &[
                ("f1120.book_income", "80000"),
                ("f1120.m1_addbacks", "5000"),
            ],
            "f1120.taxable_income",
            "85000",
        ),
        (
            "1120s_scorp.json",
            &[
                ("f1120s.gross_receipts", "150000"),
                ("f1120s.officer_comp", "60000"),
                ("f1120s.other_deductions", "20000"),
            ],
            "f1120s.ordinary_income",
            "70000",
        ),
        (
            "1041_fiduciary.json",
            &[
                ("f1041.total_income", "40000"),
                ("f1041.dni_deduction", "15000"),
            ],
            "f1041.taxable_income",
            "25000",
        ),
        (
            "990_exempt_stub.json",
            &[
                ("f990.program_services", "70000"),
                ("f990.mgmt_general", "20000"),
                ("f990.fundraising", "10000"),
            ],
            "f990.total_functional_expenses",
            "100000",
        ),
    ];

    for (file, raw_inputs, target_node, expected) in cases {
        let raw =
            levi_core::validation::read_text(&forms_directory.join(file)).expect("read form pack");
        let pack: FormPack = serde_json::from_str(&raw).expect("parse form pack");
        let inputs: BTreeMap<String, rust_decimal::Decimal> = raw_inputs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), common::dec(value)))
            .collect();
        let evaluation_result =
            form_graph::evaluate_form_pack(&pack, &inputs).expect("eval form pack");
        assert_eq!(
            evaluation_result.values.get(target_node).copied(),
            Some(common::dec(expected))
        );
    }
}
