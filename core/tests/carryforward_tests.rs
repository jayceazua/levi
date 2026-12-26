//! Integration tests for `core/src/carryforward.rs`.

mod common;

use std::collections::BTreeMap;

use levi_core::carryforward::{self, AssetDepreciationEntry, CarryforwardLedger, ShareholderBasis};
use levi_core::error::LeviError;

#[test]
fn basis_rollforward_excess_distribution_and_loss_suspension() {
    let entry = ShareholderBasis {
        shareholder_id: "sh-1".into(),
        beginning_stock_basis: common::dec("10000"),
        beginning_debt_basis: common::dec("5000"),
        income_additions: common::dec("2000"),
        distributions: common::dec("15000"), // $3,000 excess gain
        loss_deductions: common::dec("6500"), // $5,000 uses debt basis, $1,500 suspended
    };
    let result = carryforward::rollforward_shareholder_basis(&entry).expect("basis");
    assert_eq!(result.ending_stock_basis, common::dec("0.00"));
    assert_eq!(result.excess_distribution_gain, common::dec("3000.00"));
    assert_eq!(result.ending_debt_basis, common::dec("0.00"));
    assert_eq!(result.suspended_loss_carryforward, common::dec("1500.00"));
}

#[test]
fn capital_loss_cap_depreciation_guard_and_roundtrip() {
    let (ded, cf) = carryforward::apply_capital_loss_cap(common::dec("-8500"), common::dec("3000"));
    assert_eq!(ded, common::dec("3000.00"));
    assert_eq!(cf, common::dec("5500.00"));

    let bad_asset = AssetDepreciationEntry {
        asset_id: "laptop".into(),
        placed_in_service: "2024-02-01".into(),
        cost_basis: common::dec("2000"),
        prior_accumulated: common::dec("1500"),
        current_year_depreciation: common::dec("600"),
    };
    assert!(matches!(
        carryforward::asset_remaining_basis(&bad_asset),
        Err(LeviError::Carryforward(_))
    ));

    let temp_directory = tempfile::tempdir().expect("tempdir");
    let path = temp_directory.path().join("carryforwards.json");
    let ledger = CarryforwardLedger {
        schema_version: 1,
        through_tax_year: 2024,
        balances: BTreeMap::from([("qbi_loss".into(), common::dec("-3200.00"))]),
        shareholder_basis: Vec::new(),
        fixed_assets: Vec::new(),
    };
    carryforward::save_carryforwards(&path, &ledger).expect("save");
    let loaded = carryforward::load_carryforwards(&path).expect("load");
    assert_eq!(loaded, ledger);
}
