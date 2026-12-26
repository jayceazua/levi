//! Integration tests for the local Markdown knowledge graph (`petgraph`).

use std::collections::BTreeSet;

use levi_core::error::LeviError;
use levi_core::knowledge_graph::{
    self, KnowledgeNode, KnowledgeNodeKind, WarningKind, extract_wikilinks,
};
use levi_core::privacy::PrivacyMode;
use levi_core::profile::{FilingStatus, LifestyleItem, UserProfile};

fn sample_profile() -> UserProfile {
    let mut lifestyle_items = BTreeSet::new();
    lifestyle_items.insert(LifestyleItem::W2);
    lifestyle_items.insert(LifestyleItem::ScheduleC);
    lifestyle_items.insert(LifestyleItem::Crypto);
    UserProfile {
        schema_version: 1,
        filing_status: FilingStatus::Single,
        has_dependents: false,
        lifestyle_items,
        mailing_address: None,
        vehicle_standard_mileage: true,
        ..UserProfile::default()
    }
}

#[test]
fn ensure_vault_creates_structure_and_preserves_user_edits() {
    let temp_directory = tempfile::tempdir().expect("tempdir");
    let knowledge_dir = temp_directory.path().join("_levi").join("knowledge");
    let profile = sample_profile();

    knowledge_graph::ensure_knowledge_vault(&knowledge_dir, &profile).expect("init vault");
    assert!(knowledge_dir.join("index.md").is_file());
    assert!(knowledge_dir.join("policies/standard-mileage.md").is_file());
    assert!(knowledge_dir.join("policies/crypto-transfers.md").is_file());
    assert!(knowledge_dir.join("merchants").is_dir());

    let custom_path = knowledge_dir.join("policies/conservative-tier-a.md");
    let custom = "---\nid: policy:conservative-tier-a\nkind: policy\ntitle: Custom User Policy\ntimeless: true\n---\n\nAlways require receipts over $25.\n";
    std::fs::write(&custom_path, custom).expect("write custom edit");

    knowledge_graph::ensure_knowledge_vault(&knowledge_dir, &profile).expect("re-run init");
    let after = std::fs::read_to_string(&custom_path).expect("read back");
    assert!(after.contains("Custom User Policy"));
}

#[test]
fn extracts_wikilinks_with_and_without_relation() {
    let links = extract_wikilinks(
        "Classified under [[cat:sch-c-hosting|categorized_as]] and [[policy:tier-a]].",
    );
    assert_eq!(links.len(), 2);
    assert_eq!(links[0].target_id, "cat:sch-c-hosting");
    assert_eq!(links[0].relation, "categorized_as");
    assert_eq!(links[1].target_id, "policy:tier-a");
    assert_eq!(links[1].relation, "references");
}

#[test]
fn detects_dangling_links_and_year_rule_mismatches() {
    let temp_directory = tempfile::tempdir().expect("tempdir");
    let knowledge_directory = temp_directory.path().join("knowledge");
    knowledge_graph::ensure_knowledge_vault(&knowledge_directory, &sample_profile()).expect("init");

    let old_rule = KnowledgeNode {
        id: "year:2021-meals-100".into(),
        kind: KnowledgeNodeKind::YearRule,
        title: "TY 2021 100% Restaurant Meals".into(),
        tax_year: Some(2021),
        timeless: false,
        category: Some("Schedule C Line 24b".into()),
        source_ref: Some("IRC §274(n)(2)(D)".into()),
        body: "Temporary 100% deduction applies to TY 2021 only.".into(),
        relative_path: String::new(),
        links: Vec::new(),
    };
    knowledge_graph::record_correction(&knowledge_directory, &old_rule).expect("save old rule");

    let merchant = KnowledgeNode {
        id: "merchant:bistro-demo".into(),
        kind: KnowledgeNodeKind::Merchant,
        title: "Bistro Demo Cafe".into(),
        tax_year: None,
        timeless: true,
        category: Some("Meals".into()),
        source_ref: None,
        body: "Uses [[year:2021-meals-100|cited_rule]] and [[missing:node-xyz|broken]].".into(),
        relative_path: String::new(),
        links: Vec::new(),
    };
    knowledge_graph::record_correction(&knowledge_directory, &merchant).expect("save merchant");

    let graph = knowledge_graph::load_knowledge_graph(&knowledge_directory, Some(2024))
        .expect("load graph");
    assert!(
        graph
            .warnings()
            .iter()
            .any(|warning| warning.kind == WarningKind::YearMismatch
                && warning.target_id == "year:2021-meals-100")
    );
    assert!(
        graph
            .warnings()
            .iter()
            .any(|warning| warning.kind == WarningKind::DanglingLink
                && warning.target_id == "missing:node-xyz")
    );
}

#[test]
fn query_context_scopes_to_neighbors_filters_stale_years_and_scrubs_pii() {
    let temp_directory = tempfile::tempdir().expect("tempdir");
    let knowledge_directory = temp_directory.path().join("knowledge");
    knowledge_graph::ensure_knowledge_vault(&knowledge_directory, &sample_profile()).expect("init");

    let stale_rule = KnowledgeNode {
        id: "year:2021-meals-100".into(),
        kind: KnowledgeNodeKind::YearRule,
        title: "TY 2021 Temporary 100% Meals".into(),
        tax_year: Some(2021),
        timeless: false,
        category: Some("Meals".into()),
        source_ref: None,
        body: "Expired pandemic meal rule.".into(),
        relative_path: String::new(),
        links: Vec::new(),
    };
    let current_rule = KnowledgeNode {
        id: "year:2024-meals-50".into(),
        kind: KnowledgeNodeKind::YearRule,
        title: "TY 2024 Standard 50% Meals".into(),
        tax_year: Some(2024),
        timeless: false,
        category: Some("Meals".into()),
        source_ref: None,
        body: "Standard 50% business meal deductibility.".into(),
        relative_path: String::new(),
        links: Vec::new(),
    };
    let merchant = KnowledgeNode {
        id: "merchant:acme-cloud".into(),
        kind: KnowledgeNodeKind::Merchant,
        title: "Acme Cloud Hosting".into(),
        tax_year: None,
        timeless: true,
        category: Some("Schedule C · Hosting".into()),
        source_ref: Some("Bank PDF p.3".into()),
        body: "Cloud hosting contact user@example.com mapped to [[year:2021-meals-100|old]] and [[year:2024-meals-50|current]].".into(),
        relative_path: String::new(),
        links: Vec::new(),
    };
    let unrelated = KnowledgeNode {
        id: "merchant:unrelated-florist".into(),
        kind: KnowledgeNodeKind::Merchant,
        title: "Unrelated Florist".into(),
        tax_year: None,
        timeless: true,
        category: Some("Personal".into()),
        source_ref: None,
        body: "Should never appear in Acme query.".into(),
        relative_path: String::new(),
        links: Vec::new(),
    };

    for node in [&stale_rule, &current_rule, &merchant, &unrelated] {
        knowledge_graph::record_correction(&knowledge_directory, node).expect("persist node");
    }

    let graph = knowledge_graph::load_knowledge_graph(&knowledge_directory, Some(2024))
        .expect("load graph");
    let context_bundle = knowledge_graph::query_context(
        &graph,
        &["acme cloud"],
        Some(2024),
        PrivacyMode::RedactedMerchantLookup,
        2000,
    )
    .expect("query context");

    assert!(context_bundle.contains("Acme Cloud Hosting"));
    assert!(context_bundle.contains("TY 2024 Standard 50% Meals"));
    assert!(!context_bundle.contains("TY 2021 Temporary 100% Meals"));
    assert!(!context_bundle.contains("Unrelated Florist"));
    assert!(!context_bundle.contains("user@example.com"));

    let empty = knowledge_graph::query_context(
        &graph,
        &["acme cloud"],
        Some(2024),
        PrivacyMode::AggregatesOnlyStrategy,
        2000,
    )
    .expect("aggregates mode");
    assert_eq!(empty, "");

    let error_result = knowledge_graph::query_context(
        &graph,
        &["acme"],
        Some(2024),
        PrivacyMode::AirGappedLocal,
        0,
    );
    assert!(matches!(error_result, Err(LeviError::KnowledgeGraph(_))));
}

#[test]
fn record_correction_updates_index_and_persists_for_model_swaps() {
    let temp_directory = tempfile::tempdir().expect("tempdir");
    let knowledge_directory = temp_directory.path().join("knowledge");
    knowledge_graph::ensure_knowledge_vault(&knowledge_directory, &sample_profile()).expect("init");

    let node = KnowledgeNode {
        id: "merchant:harbor-legal".into(),
        kind: KnowledgeNodeKind::Merchant,
        title: "Harbor Legal Counsel LLP".into(),
        tax_year: None,
        timeless: true,
        category: Some("Schedule C · Legal".into()),
        source_ref: Some("User override".into()),
        body: "Business contract counsel linked to [[policy:conservative-tier-a|follows]].".into(),
        relative_path: String::new(),
        links: Vec::new(),
    };
    let written = knowledge_graph::record_correction(&knowledge_directory, &node).expect("record");
    assert!(written.is_file());

    let index = std::fs::read_to_string(knowledge_directory.join("index.md")).expect("read index");
    assert!(index.contains("merchant:harbor-legal"));

    let reloaded =
        knowledge_graph::load_knowledge_graph(&knowledge_directory, Some(2025)).expect("reload");
    assert!(reloaded.get("merchant:harbor-legal").is_some());
    assert!(reloaded.stats().estimated_tokens_saved > 0);
}

#[test]
fn record_correction_blocks_path_traversal_and_absolute_paths() {
    let temp_directory = tempfile::tempdir().expect("tempdir");
    let knowledge_directory = temp_directory.path().join("knowledge");
    knowledge_graph::ensure_knowledge_vault(&knowledge_directory, &sample_profile()).expect("init");

    for bad_path in ["../../escape.md", "/tmp/escape.md"] {
        let node = KnowledgeNode {
            id: "merchant:bad".into(),
            kind: KnowledgeNodeKind::Merchant,
            title: "Traversal Attempt".into(),
            tax_year: None,
            timeless: true,
            category: None,
            source_ref: None,
            body: "Should fail.".into(),
            relative_path: bad_path.into(),
            links: Vec::new(),
        };
        assert!(matches!(
            knowledge_graph::record_correction(&knowledge_directory, &node),
            Err(levi_core::error::LeviError::KnowledgeGraph(_))
        ));
    }
}
