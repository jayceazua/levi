//! Levi core library — local-first U.S. Federal tax bookkeeping engine.
//!
//! All monetary calculations use exact [`rust_decimal::Decimal`] arithmetic,
//! never binary floating point, and outbound AI payloads must pass through
//! [`privacy`].

pub mod audit_trail;
pub mod backfill;
pub mod calculators;
pub mod carryforward;
pub mod classifier_memory;
pub mod credits;
pub mod decision;
pub mod doc_lexer;
pub mod error;
pub mod file_sniff;
pub mod first_pass;
pub mod form_graph;
pub mod ingest;
pub mod knowledge_graph;
pub mod ledger;
pub mod local_ipc;
pub mod mcp_dispatch;
pub mod merchant_cache;
pub mod models;
pub mod network_log;
pub mod passthrough;
pub mod pdf_fill;
pub mod pdf_intake;
pub mod pii_scanner;
pub mod pii_vault;
pub mod prior_year_diff;
pub mod privacy;
pub mod profile;
pub mod reconcile;
pub mod research;
pub mod rsi;
pub mod rules;
pub mod sales_tax;
pub mod schema_extract;
pub mod statement_formats;
pub mod transcript;
pub mod validation;
pub mod workbook_export;
pub mod xlsx_ingest;
