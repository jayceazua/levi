//! Integration tests for the `accounting-core` double-entry ledger & `Schedule L` adapter.

mod common;

use levi_core::error::LeviError;
use levi_core::ledger::{self, AccountKind, JournalEntryInput, JournalLineInput, LedgerAccountDef};

fn sample_accounts() -> Vec<LedgerAccountDef> {
    vec![
        LedgerAccountDef {
            id: "1010_cash".into(),
            name: "Business Checking".into(),
            kind: AccountKind::Asset,
        },
        LedgerAccountDef {
            id: "2010_loan".into(),
            name: "Note Payable".into(),
            kind: AccountKind::Liability,
        },
        LedgerAccountDef {
            id: "3010_capital".into(),
            name: "Member Capital".into(),
            kind: AccountKind::Equity,
        },
        LedgerAccountDef {
            id: "4010_revenue".into(),
            name: "Consulting Revenue".into(),
            kind: AccountKind::Income,
        },
        LedgerAccountDef {
            id: "5010_hosting".into(),
            name: "Cloud Hosting".into(),
            kind: AccountKind::Expense,
        },
    ]
}

#[test]
fn computes_balanced_trial_balance_schedule_l_and_pnl() {
    let entries = vec![
        JournalEntryInput {
            id: "je_1".into(),
            date: "2024-01-01".into(),
            description: "Owner capital contribution".into(),
            lines: vec![
                JournalLineInput {
                    account_id: "1010_cash".into(),
                    debit: Some(common::dec("5000.00")),
                    credit: None,
                    memo: None,
                },
                JournalLineInput {
                    account_id: "3010_capital".into(),
                    debit: None,
                    credit: Some(common::dec("5000.00")),
                    memo: None,
                },
            ],
        },
        JournalEntryInput {
            id: "je_2".into(),
            date: "2024-02-15".into(),
            description: "Client invoice collected".into(),
            lines: vec![
                JournalLineInput {
                    account_id: "1010_cash".into(),
                    debit: Some(common::dec("2500.10")),
                    credit: None,
                    memo: None,
                },
                JournalLineInput {
                    account_id: "4010_revenue".into(),
                    debit: None,
                    credit: Some(common::dec("2500.10")),
                    memo: None,
                },
            ],
        },
        JournalEntryInput {
            id: "je_3".into(),
            date: "2024-03-01".into(),
            description: "Monthly hosting expense".into(),
            lines: vec![
                JournalLineInput {
                    account_id: "5010_hosting".into(),
                    debit: Some(common::dec("499.90")),
                    credit: None,
                    memo: None,
                },
                JournalLineInput {
                    account_id: "1010_cash".into(),
                    debit: None,
                    credit: Some(common::dec("499.90")),
                    memo: None,
                },
            ],
        },
        JournalEntryInput {
            id: "je_4".into(),
            date: "2024-06-01".into(),
            description: "Equipment loan proceeds".into(),
            lines: vec![
                JournalLineInput {
                    account_id: "1010_cash".into(),
                    debit: Some(common::dec("1000.00")),
                    credit: None,
                    memo: None,
                },
                JournalLineInput {
                    account_id: "2010_loan".into(),
                    debit: None,
                    credit: Some(common::dec("1000.00")),
                    memo: None,
                },
            ],
        },
    ];

    let report =
        ledger::compute_ledger_report("2024-01-01", "2024-12-31", &sample_accounts(), &entries)
            .expect("compute ledger report");

    assert!(report.trial_balanced);
    assert_eq!(report.total_debits, common::dec("8500.10"));
    assert_eq!(report.total_credits, common::dec("8500.10"));

    // Net income = 2500.10 - 499.90 = 2000.20 exact
    assert_eq!(report.income_statement.net_income, common::dec("2000.20"));
    // Cash = 5000 + 2500.10 - 499.90 + 1000 = 8000.20 == Loan(1000) + Capital(5000) + NetIncome(2000.20)
    assert!(report.schedule_l.is_balanced);
    assert_eq!(report.schedule_l.total_assets, common::dec("8000.20"));
    assert_eq!(report.schedule_l.total_liabilities, common::dec("1000.00"));
    assert_eq!(report.schedule_l.total_equity, common::dec("7000.20"));
}

#[test]
fn rejects_unbalanced_entries_and_unknown_accounts() {
    let accounts = sample_accounts();

    let unbalanced = vec![JournalEntryInput {
        id: "bad_bal".into(),
        date: "2024-01-01".into(),
        description: "Off by one cent".into(),
        lines: vec![
            JournalLineInput {
                account_id: "1010_cash".into(),
                debit: Some(common::dec("100.00")),
                credit: None,
                memo: None,
            },
            JournalLineInput {
                account_id: "4010_revenue".into(),
                debit: None,
                credit: Some(common::dec("99.99")),
                memo: None,
            },
        ],
    }];
    assert!(matches!(
        ledger::compute_ledger_report("2024-01-01", "2024-12-31", &accounts, &unbalanced),
        Err(LeviError::Ledger(_))
    ));

    let unknown = vec![JournalEntryInput {
        id: "bad_acct".into(),
        date: "2024-01-01".into(),
        description: "Missing account".into(),
        lines: vec![
            JournalLineInput {
                account_id: "9999_missing".into(),
                debit: Some(common::dec("10.00")),
                credit: None,
                memo: None,
            },
            JournalLineInput {
                account_id: "1010_cash".into(),
                debit: None,
                credit: Some(common::dec("10.00")),
                memo: None,
            },
        ],
    }];
    assert!(matches!(
        ledger::compute_ledger_report("2024-01-01", "2024-12-31", &accounts, &unknown),
        Err(LeviError::Ledger(msg)) if msg.contains("unknown account")
    ));
}
