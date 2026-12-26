//! Integration tests for exact Decimal statement reconciliation.

mod common;

use levi_core::models::Transaction;
use levi_core::reconcile;

#[test]
fn reconcile_exact_zero_delta_and_no_float_drift() {
    let transactions = vec![
        Transaction {
            posted_date: "2024-01-01".into(),
            raw_description: "ITEM A".into(),
            amount: common::dec("0.10"),
            source_file: "jan.csv".into(),
            source_page: Some(1),
            source_line: Some(1),
            mcc: None,
        },
        Transaction {
            posted_date: "2024-01-02".into(),
            raw_description: "ITEM B".into(),
            amount: common::dec("0.20"),
            source_file: "jan.csv".into(),
            source_page: Some(1),
            source_line: Some(2),
            mcc: None,
        },
    ];
    let result =
        reconcile::reconcile_statement(common::dec("0.00"), common::dec("0.30"), &transactions);
    assert!(result.is_reconciled());
    assert_eq!(result.expected_ending_balance, common::dec("0.30"));
}

#[test]
fn reconcile_catches_one_cent_mismatch() {
    let transactions = vec![Transaction {
        posted_date: "2024-01-10".into(),
        raw_description: "HOSTING".into(),
        amount: common::dec("-10.00"),
        source_file: "jan.csv".into(),
        source_page: None,
        source_line: None,
        mcc: None,
    }];
    let result =
        reconcile::reconcile_statement(common::dec("100.00"), common::dec("89.99"), &transactions);
    assert!(!result.is_reconciled());
    assert_eq!(result.delta, common::dec("-0.01"));
}
