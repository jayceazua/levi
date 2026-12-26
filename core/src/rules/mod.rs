//! Loader, single-hop baseline resolver, filing gate, SHA-256 verifier,
//! IRC provision catalog, and year-over-year diff engine for federal rule packs.

mod diff;
mod loader;
mod parser;
mod schema;

pub use diff::diff_rule_packs;
pub use loader::{
    compute_resolved_pack_sha256, load_irc_provisions, load_rule_pack, load_rule_pack_for_filing,
    load_sources_lock, load_sources_lock_at, resolve_rule_pack_json, validate_rule_pack,
    verify_sources_lock,
};
pub use schema::{
    ChildTaxCreditRules, CreditRules, DependentRules, EducationCreditRules, EitcRules,
    IrcProvision, MileageRatePeriod, PayrollFicaRules, ProvisionOverride, RuleChange,
    RuleChangeKind, SelfEmploymentRules, SourceCheckEntry, SourceCheckStatus, SourceLockEntry,
    SourcesLock, TaxBracket, TaxYearRules,
};
