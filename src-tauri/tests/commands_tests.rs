//! Integration tests for Tauri IPC command handlers (`src-tauri`).

use std::collections::BTreeSet;

use levi_core::profile::{FilingStatus, LifestyleItem, UserProfile};
use levi_desktop_lib::commands::{self, StatementInput};

#[test]
fn init_and_load_workspace_roundtrip() {
    let temporary_directory = std::env::temp_dir().join(format!(
        "levi_tauri_cmd_test_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    let mut items = BTreeSet::new();
    items.insert(LifestyleItem::W2);
    items.insert(LifestyleItem::ScheduleC);

    let profile = UserProfile {
        schema_version: 1,
        filing_status: FilingStatus::Single,
        has_dependents: false,
        lifestyle_items: items,
        mailing_address: None,
        vehicle_standard_mileage: true,
        ..UserProfile::default()
    };

    let init = commands::init_workspace(
        temporary_directory.to_string_lossy().into_owned(),
        2024,
        profile,
    )
    .expect("init workspace");
    assert!(init.active_forms.contains(&"Schedule C"));
    assert!(std::path::Path::new(&init.profile_path).is_file());
    assert!(std::path::Path::new(&init.classifier_memory_path).is_file());

    let loaded =
        commands::load_workspace_profile(temporary_directory.to_string_lossy().into_owned())
            .expect("load profile");
    assert_eq!(loaded.filing_status, FilingStatus::Single);
    assert!(loaded.vehicle_standard_mileage);

    let _ = std::fs::remove_dir_all(&temporary_directory);
}

#[test]
fn ingest_statements_reconciles_and_rejects_empty_files() {
    let empty_err = commands::ingest_statements("0.00".into(), "0.00".into(), Vec::new());
    assert!(empty_err.is_err());

    let report = commands::ingest_statements(
        "100.00".into(),
        "150.00".into(),
        vec![
            StatementInput {
                source_file: "a.csv".into(),
                content: "Date,Description,Amount\n2024-01-01,DEPOSIT,50.00\n".into(),
            },
            StatementInput {
                source_file: "b.csv".into(),
                content: "Date,Description,Amount\n2024-01-01,DEPOSIT,50.00\n".into(),
            },
        ],
    )
    .expect("ingest statements");
    assert_eq!(report.transactions.len(), 1);
    assert_eq!(report.duplicates_removed, 1);
    assert!(report.reconciliation.is_reconciled());
}

#[test]
fn ingest_statements_parses_qif_and_misnamed_statements() {
    let qif = "!Type:Bank\nD01/15/2024\nT-45.50\nPAcme Hosting\n^\n";
    let report = commands::ingest_statements(
        "500.00".into(),
        "454.50".into(),
        vec![StatementInput {
            source_file: "bank_export.txt".into(),
            content: qif.into(),
        }],
    )
    .expect("ingest misnamed QIF statement");
    assert_eq!(report.transactions.len(), 1);
    assert!(report.reconciliation.is_reconciled());
}

#[test]
fn compute_ledger_report_balances_schedule_l() {
    use levi_core::ledger::{AccountKind, JournalEntryInput, JournalLineInput, LedgerAccountDef};
    use rust_decimal::Decimal;
    use std::str::FromStr;

    let dec = |s: &str| Decimal::from_str(s).expect("decimal");
    let accounts = vec![
        LedgerAccountDef {
            id: "1010_cash".into(),
            name: "Checking".into(),
            kind: AccountKind::Asset,
        },
        LedgerAccountDef {
            id: "4010_rev".into(),
            name: "Revenue".into(),
            kind: AccountKind::Income,
        },
    ];
    let entries = vec![JournalEntryInput {
        id: "je_1".into(),
        date: "2024-05-01".into(),
        description: "Invoice paid".into(),
        lines: vec![
            JournalLineInput {
                account_id: "1010_cash".into(),
                debit: Some(dec("100.00")),
                credit: None,
                memo: None,
            },
            JournalLineInput {
                account_id: "4010_rev".into(),
                debit: None,
                credit: Some(dec("100.00")),
                memo: None,
            },
        ],
    }];

    let report = commands::compute_ledger_report(
        "2024-01-01".into(),
        "2024-12-31".into(),
        accounts,
        entries,
    )
    .expect("compute ledger report");
    assert!(report.trial_balanced);
    assert!(report.schedule_l.is_balanced);
    assert_eq!(report.schedule_l.total_assets, dec("100.00"));
    assert_eq!(report.schedule_l.total_equity, dec("100.00"));
}

#[test]
fn evaluate_evidence_packet_approves_valid_and_rejects_trap() {
    use levi_core::decision::{
        AuthorityKind, ChainOfEvidence, DecisionScore, LawStatus, PeerReviewCritique,
        PrimaryAuthority, RoutingOutcome, VerificationStatus,
    };

    let valid = ChainOfEvidence {
        schema_version: "1.0".into(),
        claim_id: "clm-valid".into(),
        tax_year: 2026,
        law_status: LawStatus::Enacted,
        claim: "Separate apt_unit checked against Form 8822 guidance.".into(),
        fact_refs: vec!["profile:mailing_address".into()],
        pdf_spans: Vec::new(),
        primary_authority: vec![PrimaryAuthority {
            kind: AuthorityKind::Statute,
            jurisdiction: "FED".into(),
            citation: "IRC §6212(b)".into(),
            effective_window: "2026-01-01..2026-12-31".into(),
            source_lock_key: None,
            verbatim_excerpt: "Notice mailed to last known address.".into(),
        }],
        contrary_or_exceptions: Vec::new(),
        decision_scores: DecisionScore {
            model_id: "gemini-decision-2".into(),
            entailment_yes_prob: 0.94,
            threshold_version: "evals-v1".into(),
        },
        status: VerificationStatus::PendingPeerReview,
    };

    let ok_report = commands::evaluate_evidence_packet(valid.clone(), true, None, None)
        .expect("valid packet should evaluate");
    assert_eq!(ok_report.status, VerificationStatus::EvidenceChecked);
    assert_eq!(ok_report.routing, RoutingOutcome::AutoTag);

    let demoted = commands::evaluate_evidence_packet(
        valid,
        true,
        None,
        Some(PeerReviewCritique {
            reviewer_model_id: "critic-cross-family".into(),
            blocking_objections: vec!["Missing unit proof.".into()],
        }),
    )
    .expect("peer review critique should evaluate");
    assert_eq!(demoted.status, VerificationStatus::NeedsReview);
}

#[test]
fn workspace_commands_load_rules_diff_and_evaluate_forms() {
    use std::collections::BTreeMap;
    use std::str::FromStr;

    use levi_desktop_lib::workspace_commands;
    use rust_decimal::Decimal;

    let rules_directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../rules")
        .to_string_lossy()
        .into_owned();
    let bundle_2026 =
        workspace_commands::load_rule_pack_bundle(2026, Some(rules_directory.clone()))
            .expect("load 2026 rule bundle");
    assert_eq!(
        bundle_2026.extends.as_deref(),
        Some("common/federal_baseline")
    );
    assert_ne!(bundle_2026.irc_provisions.len(), 0);

    let diff_2025_2026 =
        workspace_commands::diff_rule_packs(2025, 2026, Some(rules_directory.clone()))
            .expect("diff rules");
    assert_ne!(diff_2025_2026.changes.len(), 0);

    let form_inputs = BTreeMap::from([
        ("w2.box1".to_owned(), "100000".to_owned()),
        ("schc.net".to_owned(), "15000".to_owned()),
        ("k1.passive_nonpassive".to_owned(), "5000".to_owned()),
    ]);
    let form_result = workspace_commands::evaluate_form_pack(
        "1040_core.json".into(),
        form_inputs,
        Some(rules_directory),
    )
    .expect("evaluate 1040_core form pack");
    assert_eq!(
        form_result.values.get("f1040.total_income").copied(),
        Some(Decimal::from_str("120000").expect("decimal"))
    );
}

#[test]
fn workspace_commands_persist_audit_carryforward_memory_and_xfdf() {
    use std::collections::BTreeMap;
    use std::str::FromStr;

    use levi_core::audit_trail::{AuditEvent, ReturnStatus, SignOffRole};
    use levi_core::carryforward::CarryforwardLedger;
    use levi_desktop_lib::workspace_commands::{self, PdfInboxItemInput, XfdfFieldInput};
    use rust_decimal::Decimal;

    let temp_directory = std::env::temp_dir().join(format!(
        "levi_ws_cmd_test_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    let root_string = temp_directory.to_string_lossy().into_owned();
    let mut items = BTreeSet::new();
    items.insert(LifestyleItem::ScheduleC);
    commands::init_workspace(
        root_string.clone(),
        2026,
        UserProfile {
            schema_version: 1,
            filing_status: FilingStatus::MarriedFilingJointly,
            has_dependents: false,
            lifestyle_items: items,
            mailing_address: None,
            vehicle_standard_mileage: true,
            ..UserProfile::default()
        },
    )
    .expect("init workspace");

    let input_digest = workspace_commands::compute_sha256_hex("binder-v1".into());
    let reviewed = workspace_commands::record_audit_sign_off(
        root_string.clone(),
        AuditEvent {
            timestamp: "2026-12-22T00:00:00Z".into(),
            tax_year: 2026,
            actor: "Taxpayer".into(),
            role: SignOffRole::TaxpayerSelf,
            status: ReturnStatus::Reviewed,
            input_sha256: input_digest.clone(),
            note: None,
        },
    )
    .expect("record reviewed");
    assert_eq!(reviewed.effective_status, ReturnStatus::Reviewed);
    let reloaded_audit =
        workspace_commands::load_audit_sign_offs(root_string.clone(), 2026, input_digest)
            .expect("load audit log");
    assert_eq!(reloaded_audit.effective_status, ReturnStatus::Reviewed);

    let ledger = CarryforwardLedger {
        schema_version: 1,
        through_tax_year: 2025,
        balances: BTreeMap::from([(
            "qbi_loss".to_owned(),
            Decimal::from_str("-500.00").expect("dec"),
        )]),
        shareholder_basis: Vec::new(),
        fixed_assets: Vec::new(),
    };
    workspace_commands::save_carryforward_ledger(root_string.clone(), ledger.clone())
        .expect("save carryforwards");
    let loaded_ledger = workspace_commands::load_carryforward_ledger(root_string.clone())
        .expect("load carryforwards");
    assert_eq!(loaded_ledger, ledger);

    let policies = workspace_commands::load_classifier_policies(root_string.clone())
        .expect("load classifier policies");
    assert_ne!(policies.len(), 0);

    let routed = workspace_commands::plan_pdf_inbox(
        vec![PdfInboxItemInput {
            filename: "w2_demo.pdf".into(),
            extracted_text: "Form W-2 Wage and Tax Statement".into(),
        }],
        Vec::new(),
    );
    assert_eq!(routed.len(), 1);
    assert!(!routed[0].is_duplicate);

    let xfdf_path = workspace_commands::export_xfdf_binder_prefill(
        root_string,
        2026,
        "Form_1040_2026_prefill.xfdf".into(),
        "f1040_2026.pdf".into(),
        vec![XfdfFieldInput {
            name: "f1_04[0]".into(),
            value: "123 Demo Way".into(),
        }],
    )
    .expect("export xfdf");
    assert!(std::path::Path::new(&xfdf_path).is_file());

    let _ = std::fs::remove_dir_all(&temp_directory);
}

#[test]
fn storage_commands_persist_netlog_cache_vault_transcript_and_xlsx() {
    use std::collections::BTreeMap;
    use std::str::FromStr;

    use levi_core::ingest::ingest_and_reconcile;
    use levi_core::merchant_cache::CachedMerchantEntry;
    use levi_core::models::Transaction;
    use levi_core::pii_vault::PiiVaultData;
    use levi_desktop_lib::storage_commands;
    use rust_decimal::Decimal;

    let temp_directory = std::env::temp_dir().join(format!(
        "levi_storage_cmd_test_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    let root_string = temp_directory.to_string_lossy().into_owned();

    let network_summary = storage_commands::get_network_audit_summary(root_string.clone())
        .expect("empty network summary");
    assert_eq!(network_summary.total_bytes_sent, 0);

    storage_commands::upsert_merchant_cache(
        root_string.clone(),
        CachedMerchantEntry {
            normalized_merchant: "Acme Hosting".into(),
            mcc: Some("7372".into()),
            category: "Line 27a".into(),
            audit_tier: "conservative_tier_a".into(),
            source_layer: "user_override".into(),
            updated_at: "2026-12-22T00:00:00Z".into(),
        },
    )
    .expect("upsert merchant");
    let cached =
        storage_commands::lookup_merchant_cache(root_string.clone(), "ACME HOSTING".into())
            .expect("lookup merchant")
            .expect("merchant exists");
    assert_eq!(cached.mcc.as_deref(), Some("7372"));

    let vault_data = PiiVaultData {
        legal_name: Some("Demo Filer".into()),
        ssn_or_itin: Some("123-45-6789".into()),
        ein: None,
        street_address: Some("100 Example Rd".into()),
        apt_unit: None,
        city_state_zip: Some("Austin, TX 78701".into()),
        routing_number: None,
        account_number: None,
    };
    storage_commands::save_pii_vault(root_string.clone(), vault_data.clone(), "demo-pass".into())
        .expect("save vault");
    let unlocked = storage_commands::load_pii_vault(root_string.clone(), "demo-pass".into())
        .expect("load vault");
    assert_eq!(unlocked, vault_data);

    let transcript = storage_commands::parse_irs_transcript(
        "Tax Period Ending: Dec. 31, 2024\nAdjusted Gross Income: $100,000.00\n".into(),
    )
    .expect("parse transcript");
    assert_eq!(transcript.tax_year, 2024);

    let report = ingest_and_reconcile(
        Decimal::from_str("0.00").expect("dec"),
        Decimal::from_str("-25.00").expect("dec"),
        vec![Transaction {
            posted_date: "2024-02-01".into(),
            raw_description: "ACME HOSTING".into(),
            amount: Decimal::from_str("-25.00").expect("dec"),
            source_file: "feb.csv".into(),
            source_page: None,
            source_line: Some(2),
            mcc: Some("7372".into()),
        }],
    );
    let xlsx_path = storage_commands::export_audit_workbook(
        root_string,
        2024,
        report,
        BTreeMap::from([("Line 27a".to_owned(), "25.00".to_owned())]),
        "verified_ledger".into(),
    )
    .expect("export workbook");
    assert!(std::path::Path::new(&xlsx_path).is_file());

    let _ = std::fs::remove_dir_all(&temp_directory);
}

#[test]
fn storage_commands_backfill_and_xlsx_roundtrip() {
    use std::collections::BTreeMap;
    use std::str::FromStr;

    use levi_core::backfill::ConfirmedBackfillItem;
    use levi_core::ingest::ingest_and_reconcile;
    use levi_core::models::Transaction;
    use levi_core::workbook_export::write_audit_workbook;
    use levi_desktop_lib::storage_commands;
    use rust_decimal::Decimal;

    let temp_directory = std::env::temp_dir().join(format!(
        "levi_backfill_cmd_test_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    let vault_root = temp_directory.join("vault");
    let drop_dir = temp_directory.join("drop");
    std::fs::create_dir_all(&vault_root).expect("create vault");
    std::fs::create_dir_all(&drop_dir).expect("create drop");
    let root_string = vault_root.to_string_lossy().into_owned();

    // Clean-slate vault starts with zero years.
    let initial_years =
        storage_commands::scan_vault_years(root_string.clone()).expect("scan clean vault");
    assert_eq!(initial_years.len(), 0);

    // Manually creating 2025 creates only 2025.
    storage_commands::create_tax_year_folder(root_string.clone(), 2025).expect("create 2025");
    let after_create =
        storage_commands::scan_vault_years(root_string.clone()).expect("scan after create");
    assert_eq!(after_create.len(), 1);
    assert_eq!(after_create[0].year, 2025);

    // Drop a 2023 transcript + 2023 Excel bookkeeping workbook.
    let transcript_path = drop_dir.join("2023_IRS_Transcript.txt");
    std::fs::write(
        &transcript_path,
        "IRS Account Transcript\nTax Period Ending: Dec. 31, 2023\nAdjusted Gross Income: $112,500.00\n",
    )
    .expect("write transcript");

    let books_path = drop_dir.join("2023_Books.xlsx");
    let report = ingest_and_reconcile(
        Decimal::from_str("0.00").expect("dec"),
        Decimal::from_str("-89.50").expect("dec"),
        vec![Transaction {
            posted_date: "2023-07-10".into(),
            raw_description: "CLOUD HOSTING".into(),
            amount: Decimal::from_str("-89.50").expect("dec"),
            source_file: "jul.csv".into(),
            source_page: None,
            source_line: Some(1),
            mcc: None,
        }],
    );
    write_audit_workbook(&books_path, 2023, &report, &BTreeMap::new()).expect("write xlsx");

    let parsed_rows =
        storage_commands::parse_xlsx_bookkeeping_file(books_path.to_string_lossy().into_owned())
            .expect("parse xlsx via ipc");
    assert_eq!(parsed_rows.len(), 1);
    assert_eq!(
        parsed_rows[0].amount,
        Decimal::from_str("-89.50").expect("dec")
    );

    let plan = storage_commands::plan_backfill_import(
        root_string.clone(),
        vec![drop_dir.to_string_lossy().into_owned()],
    )
    .expect("plan backfill");
    assert_eq!(plan.len(), 2);

    let confirmed: Vec<ConfirmedBackfillItem> = plan
        .iter()
        .map(|item| ConfirmedBackfillItem {
            source_path: item.source_path.clone(),
            tax_year: item.detected_tax_year.unwrap_or(2023),
            kind: item.kind,
        })
        .collect();
    let summary = storage_commands::commit_backfill_import(root_string.clone(), confirmed)
        .expect("commit backfill");
    assert_eq!(summary.files_copied, 2);
    assert_eq!(summary.transcripts_parsed, 1);
    assert!(summary.years_touched.contains(&2023));

    let final_years = storage_commands::scan_vault_years(root_string).expect("scan final vault");
    assert_eq!(final_years.len(), 2);
    assert!(final_years.iter().any(|record| record.year == 2023));
    assert!(final_years.iter().any(|record| record.year == 2025));

    let _ = std::fs::remove_dir_all(&temp_directory);
}

#[test]
fn workspace_commands_run_load_and_rollback_rsi_cycle() {
    use std::collections::BTreeMap;

    use levi_core::rsi::{
        EvalCase, LabeledSample, LearnerKind, OverrideObservation, ProposalStatus, RsiCycleRequest,
    };
    use levi_desktop_lib::workspace_commands;

    let temp_directory = std::env::temp_dir().join(format!(
        "levi_rsi_cmd_test_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    let root_string = temp_directory.to_string_lossy().into_owned();
    commands::init_workspace(root_string.clone(), 2025, UserProfile::default())
        .expect("init workspace");

    assert!(
        workspace_commands::load_rsi_state(root_string.clone())
            .expect("initial load_rsi_state")
            .is_none()
    );

    let make_sample = |id: &str, deductible: bool, kg: f64, mcc: f64, llm: f64| LabeledSample {
        sample_id: id.into(),
        is_deductible: deductible,
        learner_scores: BTreeMap::from([
            (LearnerKind::KnowledgeGraphTier0, kg),
            (LearnerKind::MccRulePrior, mcc),
            (LearnerKind::LocalLlm, llm),
        ]),
    };

    let request = RsiCycleRequest {
        tax_year: 2025,
        labeled_samples: vec![
            make_sample("t1", true, 0.95, 0.68, 0.50),
            make_sample("t2", false, 0.50, 0.32, 0.05),
            make_sample("t3", true, 0.50, 0.68, 0.95),
            make_sample("t4", false, 0.05, 0.32, 0.50),
        ],
        observations: vec![
            OverrideObservation {
                merchant_raw: "VERCEL *PRO".into(),
                predicted_category: Some("Needs Review".into()),
                confirmed_category: "Sch C · Hosting".into(),
                citation: "IRC §162(a)".into(),
                from_peer_review: false,
            },
            OverrideObservation {
                merchant_raw: "VERCEL INC".into(),
                predicted_category: Some("Needs Review".into()),
                confirmed_category: "Sch C · Hosting".into(),
                citation: "IRC §162(a)".into(),
                from_peer_review: false,
            },
        ],
        held_out_evals: vec![EvalCase {
            case_id: "eval-v1".into(),
            merchant_root: "vercel".into(),
            expected_category: "Sch C · Hosting".into(),
            baseline_predicted_category: Some("Needs Review".into()),
            requires_itemized_receipt: false,
        }],
        min_support: 2,
        min_precision: 0.90,
        apply_promotions: true,
    };

    let report = workspace_commands::run_rsi_cycle(root_string.clone(), request)
        .expect("run_rsi_cycle via ipc");
    assert!(report.super_learner.is_some());
    assert!(
        report
            .proposals
            .iter()
            .any(|prop| prop.status == ProposalStatus::Promoted)
    );

    let persisted = workspace_commands::load_rsi_state(root_string.clone())
        .expect("reload rsi state")
        .expect("state persisted");
    assert_eq!(persisted.total_cycles, 1);

    let removed = workspace_commands::rollback_rsi_cycle(root_string, report.cycle_id)
        .expect("rollback rsi cycle via ipc");
    assert_eq!(removed, 1);

    let _ = std::fs::remove_dir_all(&temp_directory);
}

#[test]
fn workspace_commands_run_tax_research_returns_verified_citations() {
    use levi_core::profile::FilingStatus;
    use levi_core::research::TaxResearchRequest;
    use levi_desktop_lib::workspace_commands;
    use rust_decimal::Decimal;

    let temp_directory = std::env::temp_dir().join(format!(
        "levi_research_cmd_test_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    std::fs::create_dir_all(&temp_directory).expect("create temp workspace");
    let root_string = temp_directory.to_string_lossy().into_owned();
    let rules_directory = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("repo root")
        .join("rules")
        .to_string_lossy()
        .into_owned();

    let request = TaxResearchRequest {
        tax_year: 2024,
        question: "How does IRC §199A QBI apply to my Schedule C net profit?".into(),
        filing_status: FilingStatus::Single,
        schedule_c_net_profit: Some(Decimal::from(80_000)),
        w2_wages: Some(Decimal::ZERO),
        domicile_state: Some("TX".into()),
        prior_year_residence_state: Some("TX".into()),
        save_to_knowledge_vault: true,
    };

    let answer =
        workspace_commands::run_tax_research(Some(root_string), Some(rules_directory), request)
            .expect("run_tax_research via ipc");
    assert!(answer.verified);
    assert_eq!(answer.outbound_bytes, 0);
    assert!(
        answer
            .citations
            .iter()
            .any(|authority| authority.citation == "IRC §199A")
    );
    assert!(answer.saved_note_path.is_some());

    let _ = std::fs::remove_dir_all(&temp_directory);
}

#[test]
fn storage_commands_prepare_first_pass_return_organizes_and_extracts() {
    use levi_desktop_lib::storage_commands;
    use rust_decimal::Decimal;

    let temp_directory = std::env::temp_dir().join(format!(
        "levi_first_pass_cmd_test_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    let drop_dir = temp_directory.join("drop");
    let vault_dir = temp_directory.join("vault");
    std::fs::create_dir_all(&drop_dir).expect("create drop dir");

    let w2 = drop_dir.join("w2_northwind.txt");
    std::fs::write(
        &w2,
        "Form W-2 2025\nEmployer: Northwind Co.\nBox 1 Wages: $84,200.00",
    )
    .expect("write w2");
    let int_doc = drop_dir.join("1099_int.txt");
    std::fs::write(
        &int_doc,
        "Form 1099-INT 2025\nPayer: First Bank\nBox 1 Taxable interest: $1,180.00",
    )
    .expect("write 1099-int");

    let summary = storage_commands::prepare_first_pass_return(
        vault_dir.to_string_lossy().into_owned(),
        vec![
            w2.to_string_lossy().into_owned(),
            int_doc.to_string_lossy().into_owned(),
        ],
        2025,
        "30000".into(),
        true,
    )
    .expect("prepare_first_pass_return via ipc");

    assert_eq!(summary.unique_files, 2);
    assert_eq!(summary.wages_total, Decimal::from(84_200));
    assert_eq!(summary.interest_total, Decimal::from(1_180));
    assert_eq!(summary.total_income, Decimal::from(85_380));
    assert!(
        vault_dir
            .join("2025/02_source_docs/income_forms/w2_northwind.txt")
            .exists()
    );

    let _ = std::fs::remove_dir_all(&temp_directory);
}

#[test]
fn storage_commands_evaluate_form_1120s_and_1065() {
    use levi_core::passthrough::{
        Form1065Input, Form1120SInput, PartnershipPartnerInput, SCorpShareholderInput,
    };
    use levi_desktop_lib::storage_commands;
    use rust_decimal::Decimal;

    let scorp = storage_commands::evaluate_form_1120s(Form1120SInput {
        tax_year: 2025,
        entity_name: "Northwind S-Corp".into(),
        gross_receipts: Decimal::from(200_000),
        cost_of_goods_sold: Decimal::ZERO,
        officer_compensation: Decimal::from(70_000),
        other_deductions: Decimal::from(30_000),
        nondeductible_expenses: Decimal::ZERO,
        total_distributions: Decimal::from(40_000),
        beginning_aaa: Decimal::from(10_000),
        shareholders: vec![SCorpShareholderInput {
            name: "Owner".into(),
            ownership_pct: Decimal::from(100),
            beginning_stock_basis: Decimal::from(15_000),
            stock_contributions: Decimal::ZERO,
            beginning_debt_basis: Decimal::ZERO,
        }],
    })
    .expect("evaluate 1120-S via ipc");
    assert_eq!(scorp.ordinary_business_income, Decimal::from(100_000));
    assert_eq!(
        scorp.shareholder_k1s[0].ending_stock_basis,
        Decimal::from(75_000)
    );

    let partnership = storage_commands::evaluate_form_1065(Form1065Input {
        tax_year: 2025,
        entity_name: "Ridge Partners LLC".into(),
        gross_receipts: Decimal::from(180_000),
        cost_of_goods_sold: Decimal::ZERO,
        other_deductions: Decimal::from(50_000),
        partners: vec![
            PartnershipPartnerInput {
                name: "Partner A".into(),
                profit_pct: Decimal::from(50),
                guaranteed_payment: Decimal::from(30_000),
                is_general_partner: true,
                beginning_capital: Decimal::from(25_000),
                capital_contributed: Decimal::ZERO,
                distributions: Decimal::from(10_000),
            },
            PartnershipPartnerInput {
                name: "Partner B".into(),
                profit_pct: Decimal::from(50),
                guaranteed_payment: Decimal::ZERO,
                is_general_partner: false,
                beginning_capital: Decimal::from(25_000),
                capital_contributed: Decimal::ZERO,
                distributions: Decimal::from(10_000),
            },
        ],
    })
    .expect("evaluate 1065 via ipc");
    assert_eq!(partnership.ordinary_business_income, Decimal::from(100_000));
    assert_eq!(
        partnership.partner_k1s[0].box1_ordinary_income,
        Decimal::from(50_000)
    );
    assert_eq!(
        partnership.partner_k1s[0].box14a_self_employment_earnings,
        Decimal::from(80_000)
    );
}

#[test]
fn desktop_tilde_first_pass_reload_and_vault_diff() {
    use levi_desktop_lib::storage_commands;
    use std::fs;

    let expanded = commands::expand_tilde("~/Taxes");
    assert!(
        !expanded.to_string_lossy().starts_with('~'),
        "tilde should expand to home directory"
    );

    let temp_root = std::env::temp_dir().join(format!(
        "levi_vault_diff_test_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("clock")
            .as_nanos()
    ));
    let root_str = temp_root.to_string_lossy().into_owned();
    let w2_src = temp_root.join("w2_2024.txt");
    fs::create_dir_all(&temp_root).expect("mkdir");
    fs::write(
        &w2_src,
        "Form W-2 Wage and Tax Statement 2024\nBox 1 Wages: $75,000.00\nBox 2 Federal income tax withheld: $11,000.00\n",
    )
    .expect("write w2");

    let prepared = storage_commands::prepare_first_pass_return(
        root_str.clone(),
        vec![w2_src.to_string_lossy().into_owned()],
        2024,
        "14600.00".into(),
        false,
    )
    .expect("prepare first pass");
    let reloaded = storage_commands::load_first_pass_return(root_str.clone(), 2024)
        .expect("load saved first pass")
        .expect("saved first pass exists");
    assert_eq!(reloaded.wages_total, prepared.wages_total);

    let _ = storage_commands::create_tax_year_folder(root_str.clone(), 2025).expect("create 2025");
    let diff = storage_commands::compare_vault_years(root_str, 2024, 2025)
        .expect("compare real vault years");
    assert!(
        diff.findings
            .iter()
            .any(|f| f.key.to_lowercase().contains("w2_2024")),
        "missing 2024 W-2 in 2025 should surface as a prior-year drift finding"
    );

    let _ = fs::remove_dir_all(&temp_root);
}
