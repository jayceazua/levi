//! Integration tests for `core/src/sales_tax.rs`.

mod common;

use levi_core::error::LeviError;
use levi_core::sales_tax::{self, NexusStatus, SalesChannel, SalesOrder, StateNexusRule};

#[test]
fn evaluates_nexus_thresholds_and_splits_marketplace_from_direct() {
    let rules = vec![
        StateNexusRule {
            state: "CA".into(),
            sales_threshold: common::dec("100000"),
            txn_threshold: None,
            dor_portal_url: "https://www.cdtfa.ca.gov/".into(),
        },
        StateNexusRule {
            state: "WA".into(),
            sales_threshold: common::dec("100000"),
            txn_threshold: Some(2),
            dor_portal_url: "https://dor.wa.gov/".into(),
        },
    ];
    let orders = vec![
        SalesOrder {
            state: "CA".into(),
            subtotal: common::dec("60000"),
            tax_collected: common::dec("4800"),
            channel: SalesChannel::Direct,
        },
        SalesOrder {
            state: "CA".into(),
            subtotal: common::dec("25000"),
            tax_collected: common::dec("0"),
            channel: SalesChannel::MarketplaceFacilitator,
        },
        SalesOrder {
            state: "WA".into(),
            subtotal: common::dec("100"),
            tax_collected: common::dec("9"),
            channel: SalesChannel::Direct,
        },
        SalesOrder {
            state: "WA".into(),
            subtotal: common::dec("150"),
            tax_collected: common::dec("13.50"),
            channel: SalesChannel::Direct,
        },
    ];
    let summaries = sales_tax::evaluate_nexus(&orders, &rules).expect("nexus");
    let ca = summaries
        .iter()
        .find(|summary| summary.state == "CA")
        .expect("CA");
    assert_eq!(ca.gross_sales, common::dec("85000.00"));
    assert_eq!(ca.direct_sales, common::dec("60000.00"));
    assert_eq!(ca.marketplace_sales, common::dec("25000.00"));
    assert_eq!(ca.status, NexusStatus::Approaching);

    let wa = summaries
        .iter()
        .find(|summary| summary.state == "WA")
        .expect("WA");
    assert_eq!(wa.status, NexusStatus::Triggered); // 2 of 2 txn threshold

    let (tax, total) =
        sales_tax::compute_sales_tax(common::dec("100.00"), common::dec("0.0825")).expect("tax");
    assert_eq!(tax, common::dec("8.25"));
    assert_eq!(total, common::dec("108.25"));

    assert!(matches!(
        sales_tax::compute_sales_tax(common::dec("-1"), common::dec("0.05")),
        Err(LeviError::SalesTax(_))
    ));
}
