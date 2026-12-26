//! Domain error hierarchy for `levi_core`.

use std::path::PathBuf;

use thiserror::Error;

/// Unified domain error type for CLI and Tauri IPC boundaries.
#[derive(Debug, Error)]
pub enum LeviError {
    /// Outbound payload violated the selected privacy mode or allowlist.
    #[error("privacy violation: {0}")]
    PrivacyViolation(String),

    /// Profile or mailing-address data was missing or malformed.
    #[error("profile error: {0}")]
    Profile(String),

    /// Annual IRS rule pack failed schema or precision checks.
    #[error("rule pack error: {0}")]
    RulePack(String),

    /// Reconciliation received invalid monetary input.
    #[error("reconciliation error: {0}")]
    Reconciliation(String),

    /// CSV or OFX/QFX statement ingestion failed.
    #[error("ingest error: {0}")]
    Ingest(String),

    /// Editable classifier memory file could not be read or validated.
    #[error("classifier memory error: {0}")]
    ClassifierMemory(String),

    /// Local Markdown knowledge graph parsing or validation failed.
    #[error("knowledge graph error: {0}")]
    KnowledgeGraph(String),

    /// Prior-year comparison or drift check failed validation.
    #[error("prior-year diff error: {0}")]
    PriorYearDiff(String),

    /// Audit sign-off trail validation or hashing failed.
    #[error("audit trail error: {0}")]
    AuditTrail(String),

    /// Tax calculator received invalid inputs.
    #[error("calculator error: {0}")]
    Calculator(String),

    /// Multi-year carryforward or basis rollforward validation failed.
    #[error("carryforward error: {0}")]
    Carryforward(String),

    /// Local PDF intake or `AcroForm` export failed.
    #[error("PDF error: {0}")]
    Pdf(String),

    /// Sales-tax nexus or offline rate pack validation failed.
    #[error("sales tax error: {0}")]
    SalesTax(String),

    /// Declarative form DAG validation or expression evaluation failed.
    #[error("form graph error: {0}")]
    FormGraph(String),

    /// Double-entry bookkeeping or Schedule L balance-sheet error.
    #[error("ledger error: {0}")]
    Ledger(String),

    /// Decision-model routing, Chain-of-Evidence, or peer-review error.
    #[error("verification error: {0}")]
    Verification(String),

    /// Cross-OS local socket or named-pipe security/transport error.
    #[error("local IPC error: {0}")]
    LocalIpc(String),

    /// JSON parsing failure preserving path and source error context.
    #[error("failed to parse JSON file '{path}': {source}")]
    JsonParse {
        /// File path where parsing failed.
        path: PathBuf,
        /// Underlying `serde_json` error.
        #[source]
        source: serde_json::Error,
    },

    /// Filesystem IO failure preserving path and source error context.
    #[error("IO error at '{path}': {source}")]
    Io {
        /// File or directory path involved in the failure.
        path: PathBuf,
        /// Underlying `std::io::Error`.
        #[source]
        source: std::io::Error,
    },
}

/// Convenience alias for fallible `levi_core` operations.
pub type Result<T> = std::result::Result<T, LeviError>;
