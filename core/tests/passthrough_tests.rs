//! Integration tests for Form 1120-S (S-Corp) and Form 1065 (Partnership) pass-through engines.

use rust_decimal::Decimal;

use levi_core::passthrough::{
    Form1065Input, Form1120SInput, PartnershipPartnerInput, SCorpShareholderInput,
    compute_form_1065, compute_form_1120s,
};

#[test]
fn computes_form_1120s_k1_form_7203_basis_and_scorp_tax_savings() {
    let input = Form1120SInput {
        tax_year: 2025,
        entity_name: String::from("Northwind Advisory Inc."),
        gross_receipts: Decimal::from(240_000),
        cost_of_goods_sold: Decimal::from(10_000),
        officer_compensation: Decimal::from(80_000),
        other_deductions: Decimal::from(30_000),
        nondeductible_expenses: Decimal::from(1_500),
        total_distributions: Decimal::from(60_000),
        beginning_aaa: Decimal::from(25_000),
        shareholders: vec![SCorpShareholderInput {
            name: String::from("Alex Morgan"),
            ownership_pct: Decimal::from(100),
            beginning_stock_basis: Decimal::from(20_000),
            stock_contributions: Decimal::ZERO,
            beginning_debt_basis: Decimal::ZERO,
        }],
    };

    let result = compute_form_1120s(&input).expect("compute 1120-S");
    assert_eq!(result.gross_profit, Decimal::from(230_000));
    assert_eq!(result.total_deductions, Decimal::from(110_000));
    assert_eq!(result.ordinary_business_income, Decimal::from(120_000));
    assert_eq!(result.ending_aaa, Decimal::from(83_500));
    assert_eq!(result.reasonable_comp_status, "ok");

    let k1 = &result.shareholder_k1s[0];
    assert_eq!(k1.box1_ordinary_income, Decimal::from(120_000));
    assert_eq!(k1.box16d_distributions, Decimal::from(60_000));
    assert_eq!(k1.basis_before_distributions, Decimal::from(140_000));
    assert_eq!(k1.ending_stock_basis, Decimal::from(78_500));
    assert_eq!(k1.excess_distribution_gain, Decimal::ZERO);
    assert!(result.scorp_comparison.estimated_payroll_tax_savings > Decimal::ZERO);
}

#[test]
fn flags_rev_rul_74_44_zero_salary_and_excess_distribution_over_stock_basis() {
    let input = Form1120SInput {
        tax_year: 2025,
        entity_name: String::from("ZeroSalary S-Corp"),
        gross_receipts: Decimal::from(100_000),
        cost_of_goods_sold: Decimal::ZERO,
        officer_compensation: Decimal::ZERO,
        other_deductions: Decimal::from(40_000),
        nondeductible_expenses: Decimal::ZERO,
        total_distributions: Decimal::from(80_000),
        beginning_aaa: Decimal::ZERO,
        shareholders: vec![SCorpShareholderInput {
            name: String::from("Owner One"),
            ownership_pct: Decimal::from(100),
            beginning_stock_basis: Decimal::from(5_000),
            stock_contributions: Decimal::ZERO,
            beginning_debt_basis: Decimal::ZERO,
        }],
    };

    let result = compute_form_1120s(&input).expect("compute risky 1120-S");
    assert_eq!(result.reasonable_comp_status, "warning");
    assert_eq!(
        result.shareholder_k1s[0].excess_distribution_gain,
        Decimal::from(15_000)
    );
    assert!(
        result
            .alerts
            .iter()
            .any(|alert| alert.contains("Rev. Rul. 74-44"))
    );
    assert!(
        result
            .alerts
            .iter()
            .any(|alert| alert.contains("IRC §1368(b)(2)"))
    );
}

#[test]
fn computes_form_1065_partner_k1s_guaranteed_payments_and_capital_rollforward() {
    let input = Form1065Input {
        tax_year: 2025,
        entity_name: String::from("Ridge Ventures LLC"),
        gross_receipts: Decimal::from(300_000),
        cost_of_goods_sold: Decimal::from(20_000),
        other_deductions: Decimal::from(100_000),
        partners: vec![
            PartnershipPartnerInput {
                name: String::from("Jordan Lee (Managing)"),
                profit_pct: Decimal::from(60),
                guaranteed_payment: Decimal::from(40_000),
                is_general_partner: true,
                beginning_capital: Decimal::from(50_000),
                capital_contributed: Decimal::ZERO,
                distributions: Decimal::from(30_000),
            },
            PartnershipPartnerInput {
                name: String::from("Taylor Kim (Limited)"),
                profit_pct: Decimal::from(40),
                guaranteed_payment: Decimal::ZERO,
                is_general_partner: false,
                beginning_capital: Decimal::from(40_000),
                capital_contributed: Decimal::from(10_000),
                distributions: Decimal::from(20_000),
            },
        ],
    };

    let result = compute_form_1065(&input).expect("compute 1065");
    assert_eq!(result.gross_profit, Decimal::from(280_000));
    assert_eq!(result.total_guaranteed_payments, Decimal::from(40_000));
    assert_eq!(result.ordinary_business_income, Decimal::from(140_000));

    let managing = &result.partner_k1s[0];
    assert_eq!(managing.box1_ordinary_income, Decimal::from(84_000));
    assert_eq!(managing.box4c_guaranteed_payments, Decimal::from(40_000));
    assert_eq!(
        managing.box14a_self_employment_earnings,
        Decimal::from(124_000)
    );
    assert_eq!(managing.box20z_qbi_income, Decimal::from(84_000));
    assert_eq!(managing.ending_capital, Decimal::from(104_000));

    let limited = &result.partner_k1s[1];
    assert_eq!(limited.box1_ordinary_income, Decimal::from(56_000));
    assert_eq!(limited.box14a_self_employment_earnings, Decimal::ZERO);
    assert_eq!(limited.ending_capital, Decimal::from(86_000));
}

#[test]
fn rejects_ownership_percentages_not_summing_to_100() {
    let invalid = Form1065Input {
        tax_year: 2025,
        entity_name: String::from("Broken Split LLC"),
        gross_receipts: Decimal::from(100_000),
        cost_of_goods_sold: Decimal::ZERO,
        other_deductions: Decimal::ZERO,
        partners: vec![PartnershipPartnerInput {
            name: String::from("Only 70%"),
            profit_pct: Decimal::from(70),
            guaranteed_payment: Decimal::ZERO,
            is_general_partner: true,
            beginning_capital: Decimal::ZERO,
            capital_contributed: Decimal::ZERO,
            distributions: Decimal::ZERO,
        }],
    };
    assert!(compute_form_1065(&invalid).is_err());
}
