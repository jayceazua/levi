//! Grounded, year-scoped Federal tax research Q&A engine with fail-closed
//! primary-authority citation verification, exact [`Decimal`] worked estimates,
//! PII scrubbing, and optional Markdown note persistence into `_levi/knowledge/`.

use std::collections::BTreeSet;
use std::path::Path;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::error::{LeviError, Result};
use crate::knowledge_graph::slugify;
use crate::privacy;
use crate::profile::FilingStatus;
use crate::rules::{self, IrcProvision, TaxYearRules};
use crate::validation;

const MAX_CITATIONS_RETURNED: usize = 5;
const ANSWER_DIGEST_PREFIX_LEN: usize = 12;
const QBI_DEDUCTION_RATE: Decimal = Decimal::from_parts(20, 0, 0, false, 2);
const HALF_DIVISOR: Decimal = Decimal::from_parts(2, 0, 0, false, 0);
const HUNDRED_PERCENT_MEAL_START_YEAR: i32 = 2021;
const HUNDRED_PERCENT_MEAL_END_YEAR: i32 = 2022;
const STANDARD_MEAL_DEDUCTION_PERCENT: i32 = 50;
const PANDEMIC_RESTAURANT_MEAL_PERCENT: i32 = 100;
const SIMPLIFIED_HOME_OFFICE_RATE_PER_SQFT: Decimal = Decimal::from_parts(5, 0, 0, false, 0);
const SIMPLIFIED_HOME_OFFICE_MAX_SQFT: Decimal = Decimal::from_parts(300, 0, 0, false, 0);
const SIMPLIFIED_HOME_OFFICE_MAX_DEDUCTION: Decimal = Decimal::from_parts(1500, 0, 0, false, 0);
const SE_FILING_THRESHOLD_DOLLARS: Decimal = Decimal::from_parts(400, 0, 0, false, 0);

const VALID_AUTHORITY_PREFIXES: &[&str] = &[
    "IRC §",
    "Treas. Reg. §",
    "Rev. Proc. ",
    "Rev. Rul. ",
    "IRS Pub. ",
    "Notice ",
    "Form ",
];

/// Input payload for a grounded, privacy-preserving tax research query.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxResearchRequest {
    /// Federal tax year to scope rules, brackets, mileage, and IRC provisions.
    pub tax_year: i32,
    /// User's natural-language tax research question (scrubbed before processing).
    pub question: String,
    /// Taxpayer filing status for exact threshold/deduction lookups.
    pub filing_status: FilingStatus,
    /// Optional aggregate Schedule C net profit (exact decimal, never raw rows).
    pub schedule_c_net_profit: Option<Decimal>,
    /// Optional aggregate W-2 wages (exact decimal, never raw rows).
    pub w2_wages: Option<Decimal>,
    /// Optional current state of domicile (2-letter USPS code).
    pub domicile_state: Option<String>,
    /// Optional prior-year state of residence (2-letter USPS code).
    pub prior_year_residence_state: Option<String>,
    /// Whether to save the verified research memo into `_levi/knowledge/research/`.
    pub save_to_knowledge_vault: bool,
}

/// Verified primary federal tax authority supporting a research answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthorityCitation {
    /// Official citation string (e.g., `"IRC §199A"`).
    pub citation: String,
    /// Short statutory or IRS authority title.
    pub title: String,
    /// Effective date range (`YYYY-MM-DD..YYYY-MM-DD`).
    pub effective_window: String,
    /// Statutory lifecycle status (`"enacted"`, `"superseded"`, etc.).
    pub status: String,
    /// Plain-English explanation of the cited authority.
    pub summary: String,
}

/// Exact [`Decimal`] worked calculation step attached to a research answer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CalculationBreakdownLine {
    /// Human-readable line item label.
    pub label: String,
    /// Exact transparent formula string.
    pub formula: String,
    /// Exact formatted result (currency or rate).
    pub amount: String,
}

/// Verified, privacy-audited output returned by Levi's tax research engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaxResearchAnswer {
    /// Deterministic answer identifier (`research-<tax_year>-<sha256_prefix>`).
    pub answer_id: String,
    /// Tax year the answer is strictly scoped to.
    pub tax_year: i32,
    /// Rule-pack status (`"final"` or `"draft"`).
    pub rule_pack_status: String,
    /// PII-scrubbed version of the user's question.
    pub scrubbed_question: String,
    /// Count of personal identifiers redacted from the input question.
    pub pii_redacted_count: usize,
    /// Concise direct summary answering the question for `tax_year`.
    pub summary: String,
    /// Grounded operational bullet points tied to citations and rules.
    pub key_points: Vec<String>,
    /// Optional exact [`Decimal`] worked calculations using active rule-pack numbers.
    pub calculations: Vec<CalculationBreakdownLine>,
    /// Verified primary authorities supporting the answer (never empty).
    pub citations: Vec<AuthorityCitation>,
    /// Scope warnings (draft rule pack, PII redaction notice, professional review).
    pub warnings: Vec<String>,
    /// Human-readable privacy boundary label.
    pub privacy_mode_label: String,
    /// Exact outbound network bytes transmitted (`0` in local offline mode).
    pub outbound_bytes: usize,
    /// True only after passing [`verify_research_citations`].
    pub verified: bool,
    /// Relative path inside `_levi/knowledge/` when saved to the local vault.
    pub saved_note_path: Option<String>,
}

/// Fail-closed verifier checking that a [`TaxResearchAnswer`] has valid primary
/// authority citations and zero unredacted personal identifiers.
///
/// # Errors
///
/// Returns [`LeviError::Verification`] if citations are empty, any citation fails
/// primary-authority syntax validation, or PII remains in answer prose.
pub fn verify_research_citations(answer: &TaxResearchAnswer) -> Result<()> {
    if answer.citations.is_empty() {
        return Err(LeviError::Verification(
            "research answer rejected: at least one primary authority citation is required".into(),
        ));
    }
    for authority in &answer.citations {
        let trimmed = authority.citation.trim();
        let has_valid_prefix = VALID_AUTHORITY_PREFIXES
            .iter()
            .any(|prefix| trimmed.starts_with(prefix));
        if !has_valid_prefix || trimmed.len() <= 5 {
            return Err(LeviError::Verification(format!(
                "research answer rejected: unverified authority citation '{trimmed}'"
            )));
        }
    }

    let scrubbed_summary = privacy::scrub_text(&answer.summary, None);
    if scrubbed_summary != answer.summary {
        return Err(LeviError::Verification(
            "research answer rejected: unredacted PII detected in summary".into(),
        ));
    }
    for point in &answer.key_points {
        if privacy::scrub_text(point, None) != *point {
            return Err(LeviError::Verification(
                "research answer rejected: unredacted PII detected in key points".into(),
            ));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ResearchTopic {
    Qbi199A,
    Mileage,
    MealsOrTravel,
    HomeOffice,
    Section179,
    SelfEmployment,
    StandardDeduction,
    Credits,
    Dependents,
    DomicileResidency,
    Deadlines,
    PersonalExpense,
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|needle| haystack.contains(needle))
}

fn detect_topics(question_lower: &str) -> BTreeSet<ResearchTopic> {
    let mut topics = BTreeSet::new();
    let topic_matchers: &[(ResearchTopic, &[&str])] = &[
        (
            ResearchTopic::Qbi199A,
            &["199a", "qbi", "qualified business", "8995", "sstb"],
        ),
        (
            ResearchTopic::Mileage,
            &["mileage", "miles", "vehicle", "car", "auto", "driving"],
        ),
        (
            ResearchTopic::MealsOrTravel,
            &["meal", "meals", "dining", "restaurant", "travel", "274"],
        ),
        (
            ResearchTopic::HomeOffice,
            &["home office", "280a", "8829", "square foot", "sq ft"],
        ),
        (
            ResearchTopic::Section179,
            &["179", "equipment", "laptop", "depreciat", "4562", "asset"],
        ),
        (
            ResearchTopic::SelfEmployment,
            &[
                "self-employment",
                "self employment",
                "se tax",
                "schedule se",
                "1401",
                "1402",
                "164(f)",
                "1099",
            ],
        ),
        (
            ResearchTopic::StandardDeduction,
            &["standard deduction", "63(c)", "bracket", "marginal"],
        ),
        (
            ResearchTopic::Credits,
            &[
                "credit",
                "ctc",
                "child tax",
                "eitc",
                "aotc",
                "llc",
                "education",
                "8863",
                "25a",
            ],
        ),
        (
            ResearchTopic::Dependents,
            &["dependent", "152", "qualifying child"],
        ),
        (
            ResearchTopic::DomicileResidency,
            &["domicile", "residency", "resident", "moved", "state"],
        ),
        (
            ResearchTopic::Deadlines,
            &[
                "deadline",
                "due date",
                "7503",
                "april",
                "extension",
                "1040-es",
            ],
        ),
        (
            ResearchTopic::PersonalExpense,
            &["personal", "262", "nondeductible"],
        ),
    ];
    for &(topic, needles) in topic_matchers {
        if contains_any(question_lower, needles) {
            topics.insert(topic);
        }
    }
    topics
}

fn score_provision(
    provision: &IrcProvision,
    question_lower: &str,
    topics: &BTreeSet<ResearchTopic>,
) -> usize {
    let citation_lower = provision.citation.to_ascii_lowercase();
    let searchable = format!(
        "{citation_lower} {} {}",
        provision.title.to_ascii_lowercase(),
        provision.summary.to_ascii_lowercase()
    );
    let mut score = 0usize;

    let topic_boosts: &[(ResearchTopic, &[&str], usize)] = &[
        (ResearchTopic::Qbi199A, &["199a"], 30),
        (
            ResearchTopic::SelfEmployment,
            &["1401", "1402", "164(f)"],
            25,
        ),
        (ResearchTopic::MealsOrTravel, &["274"], 25),
        (ResearchTopic::Mileage, &["274"], 25),
        (ResearchTopic::HomeOffice, &["280a"], 30),
        (ResearchTopic::Section179, &["179"], 30),
        (ResearchTopic::StandardDeduction, &["63(c)", "1(j)"], 25),
        (ResearchTopic::Credits, &["§24", "25a", "§32"], 25),
        (ResearchTopic::Dependents, &["152"], 25),
        (ResearchTopic::Deadlines, &["7503"], 30),
        (ResearchTopic::PersonalExpense, &["262"], 30),
        (ResearchTopic::DomicileResidency, &["6212"], 20),
    ];
    for &(topic, fragments, boost) in topic_boosts {
        if topics.contains(&topic) && contains_any(&citation_lower, fragments) {
            score += boost;
        }
    }

    for token in question_lower
        .split(|character: char| !character.is_ascii_alphanumeric())
        .filter(|word| word.len() >= 3)
    {
        if searchable.contains(token) {
            score += 2;
        }
    }
    score
}

fn select_citations(
    provisions: &[IrcProvision],
    question_lower: &str,
    topics: &BTreeSet<ResearchTopic>,
) -> Vec<AuthorityCitation> {
    let mut ranked: Vec<(usize, &IrcProvision)> = provisions
        .iter()
        .map(|provision| {
            (
                score_provision(provision, question_lower, topics),
                provision,
            )
        })
        .filter(|(score, _)| *score > 0)
        .collect();
    ranked.sort_by(|left, right| {
        right
            .0
            .cmp(&left.0)
            .then_with(|| left.1.citation.cmp(&right.1.citation))
    });

    let mut chosen: Vec<AuthorityCitation> = ranked
        .into_iter()
        .take(MAX_CITATIONS_RETURNED)
        .map(|(_, provision)| AuthorityCitation {
            citation: provision.citation.clone(),
            title: provision.title.clone(),
            effective_window: provision.effective_window.clone(),
            status: provision.status.clone(),
            summary: provision.summary.clone(),
        })
        .collect();

    if chosen.is_empty() {
        for fallback_code in ["IRC §162(a)", "IRC §61"] {
            if let Some(found) = provisions
                .iter()
                .find(|provision| provision.citation == fallback_code)
            {
                chosen.push(AuthorityCitation {
                    citation: found.citation.clone(),
                    title: found.title.clone(),
                    effective_window: found.effective_window.clone(),
                    status: found.status.clone(),
                    summary: found.summary.clone(),
                });
            }
        }
    }
    chosen
}

fn compute_base_self_employment_tax(
    net_profit: Decimal,
    w2_wages: Decimal,
    rule_pack: &TaxYearRules,
) -> Decimal {
    let net_earnings = (net_profit * rule_pack.self_employment.net_earnings_factor).round_dp(2);
    if net_earnings < SE_FILING_THRESHOLD_DOLLARS {
        return Decimal::ZERO;
    }
    let remaining_social_security_room =
        (rule_pack.self_employment.social_security_wage_base - w2_wages).max(Decimal::ZERO);
    let taxable_social_security = net_earnings.min(remaining_social_security_room);
    let social_security_tax =
        (taxable_social_security * rule_pack.self_employment.social_security_rate).round_dp(2);
    let medicare_tax = (net_earnings * rule_pack.self_employment.medicare_rate).round_dp(2);
    (social_security_tax + medicare_tax).round_dp(2)
}

fn append_qbi_guidance(
    net_profit: Decimal,
    w2_wages: Decimal,
    rule_pack: &TaxYearRules,
    key_points: &mut Vec<String>,
    calculations: &mut Vec<CalculationBreakdownLine>,
) {
    let base_se_tax = compute_base_self_employment_tax(net_profit, w2_wages, rule_pack);
    let half_se_deduction = (base_se_tax / HALF_DIVISOR).round_dp(2);
    let adjusted_qbi = (net_profit - half_se_deduction).max(Decimal::ZERO);
    let tentative_qbi_deduction = (adjusted_qbi * QBI_DEDUCTION_RATE).round_dp(2);
    key_points.push(
        "Under IRC §199A (Form 8995), qualified business income is reduced by the deductible half of self-employment tax (IRC §164(f)) before applying the 20% rate."
            .into(),
    );
    key_points.push(
        "Verify taxable-income thresholds, W-2 wage/property limits, and Specified Service Trade or Business (SSTB) rules on Form 8995 / 8995-A."
            .into(),
    );
    if net_profit > Decimal::ZERO {
        calculations.push(CalculationBreakdownLine {
            label: "Adjusted QBI Base (Schedule C Net - 1/2 SE Tax)".into(),
            formula: format!("${net_profit} - ${half_se_deduction}"),
            amount: format!("${adjusted_qbi}"),
        });
        calculations.push(CalculationBreakdownLine {
            label: "Tentative IRC §199A Deduction (20%)".into(),
            formula: format!("${adjusted_qbi} x 20%"),
            amount: format!("${tentative_qbi_deduction}"),
        });
    }
}

fn append_mileage_and_meal_guidance(
    tax_year: i32,
    rule_pack: &TaxYearRules,
    topics: &BTreeSet<ResearchTopic>,
    key_points: &mut Vec<String>,
    calculations: &mut Vec<CalculationBreakdownLine>,
) {
    if topics.contains(&ResearchTopic::Mileage) {
        if rule_pack.mileage_rate_periods.is_empty() {
            let rate = rule_pack.standard_mileage_rate_business;
            key_points.push(format!(
                "TY {tax_year} IRS business standard mileage rate is ${rate}/mile; contemporaneous mileage logs are required under IRC §274(d)."
            ));
            calculations.push(CalculationBreakdownLine {
                label: format!("TY {tax_year} Business Mileage Rate"),
                formula: "Full-year IRS standard rate".into(),
                amount: format!("${rate}/mile"),
            });
        } else {
            key_points.push(format!(
                "TY {tax_year} has split mid-year IRS business mileage rates — keep odometer dates separated by effective period (IRC §274(d))."
            ));
            for period in &rule_pack.mileage_rate_periods {
                calculations.push(CalculationBreakdownLine {
                    label: format!("Mileage ({} to {})", period.start_date, period.end_date),
                    formula: period.source.clone(),
                    amount: format!("${}/mile", period.rate),
                });
            }
        }
    }

    if topics.contains(&ResearchTopic::MealsOrTravel) {
        let meal_percent = if (HUNDRED_PERCENT_MEAL_START_YEAR..=HUNDRED_PERCENT_MEAL_END_YEAR)
            .contains(&tax_year)
        {
            PANDEMIC_RESTAURANT_MEAL_PERCENT
        } else {
            STANDARD_MEAL_DEDUCTION_PERCENT
        };
        key_points.push(format!(
            "For TY {tax_year}, ordinary business meals are limited to {meal_percent}% under IRC §274(n) and require receipt + business-purpose substantiation under IRC §274(d)."
        ));
    }

    if topics.contains(&ResearchTopic::HomeOffice) {
        key_points.push(format!(
            "Under IRC §280A (Form 8829), the space must be used regularly and exclusively for business. The simplified method allows ${SIMPLIFIED_HOME_OFFICE_RATE_PER_SQFT}/sq ft up to {SIMPLIFIED_HOME_OFFICE_MAX_SQFT} sq ft (max ${SIMPLIFIED_HOME_OFFICE_MAX_DEDUCTION})."
        ));
    }
}

fn append_topic_guidance(
    request: &TaxResearchRequest,
    rule_pack: &TaxYearRules,
    topics: &BTreeSet<ResearchTopic>,
    key_points: &mut Vec<String>,
    calculations: &mut Vec<CalculationBreakdownLine>,
) {
    let net_profit = request.schedule_c_net_profit.unwrap_or(Decimal::ZERO);
    let w2_wages = request.w2_wages.unwrap_or(Decimal::ZERO);

    if topics.contains(&ResearchTopic::Qbi199A) {
        append_qbi_guidance(net_profit, w2_wages, rule_pack, key_points, calculations);
    }
    append_mileage_and_meal_guidance(
        request.tax_year,
        rule_pack,
        topics,
        key_points,
        calculations,
    );

    if topics.contains(&ResearchTopic::SelfEmployment) && net_profit > Decimal::ZERO {
        let base_se_tax = compute_base_self_employment_tax(net_profit, w2_wages, rule_pack);
        let half_se = (base_se_tax / HALF_DIVISOR).round_dp(2);
        calculations.push(CalculationBreakdownLine {
            label: "Base Self-Employment Tax (IRC §1401)".into(),
            formula: format!(
                "Net earnings (${net_profit} x {}) capped at ${} OASDI wage base",
                rule_pack.self_employment.net_earnings_factor,
                rule_pack.self_employment.social_security_wage_base
            ),
            amount: format!("${base_se_tax}"),
        });
        calculations.push(CalculationBreakdownLine {
            label: "Deductible Half of SE Tax (IRC §164(f))".into(),
            formula: format!("${base_se_tax} / 2"),
            amount: format!("${half_se}"),
        });
    }

    if topics.contains(&ResearchTopic::StandardDeduction)
        && let Some(deduction) = rule_pack.standard_deduction.get(&request.filing_status)
    {
        calculations.push(CalculationBreakdownLine {
            label: format!(
                "TY {} Standard Deduction ({:?})",
                request.tax_year, request.filing_status
            ),
            formula: "IRC §63(c) annual rule pack".into(),
            amount: format!("${deduction}"),
        });
    }

    if topics.contains(&ResearchTopic::DomicileResidency) {
        match (
            request.domicile_state.as_deref(),
            request.prior_year_residence_state.as_deref(),
        ) {
            (Some(domicile), Some(prior)) if !domicile.eq_ignore_ascii_case(prior) => {
                key_points.push(format!(
                    "Current domicile ({domicile}) differs from prior-year residence ({prior}): keep your IRS mailing address current under IRC §6212(b) without overwriting historical state residency."
                ));
            }
            _ => {
                key_points.push(
                    "Track current state of domicile separately from prior-year state of residence so backfilled returns never inherit a moved mailing address (IRC §6212(b))."
                        .into(),
                );
            }
        }
    }

    if key_points.is_empty() {
        key_points.push(format!(
            "Scoped strictly to TY {} ({} rule pack) using primary IRC authorities with 0 bytes sent to external servers.",
            request.tax_year, rule_pack.status
        ));
    }
}

fn count_redactions(raw: &str, scrubbed: &str) -> usize {
    if raw == scrubbed {
        return 0;
    }
    let markers = [
        "[REDACTED_SSN]",
        "[REDACTED_EIN]",
        "[REDACTED_ACCOUNT]",
        "[REDACTED_EMAIL]",
        "[REDACTED_PHONE]",
        "[REDACTED]",
    ];
    let matched: usize = markers
        .iter()
        .map(|marker| scrubbed.matches(marker).count())
        .sum();
    matched.max(1)
}

fn compute_answer_id(
    tax_year: i32,
    scrubbed_question: &str,
    citations: &[AuthorityCitation],
) -> String {
    use std::fmt::Write as _;

    let mut hasher = Sha256::new();
    hasher.update(tax_year.to_string().as_bytes());
    hasher.update(b":");
    hasher.update(scrubbed_question.as_bytes());
    for authority in citations {
        hasher.update(b"|");
        hasher.update(authority.citation.as_bytes());
    }
    let mut hex_digest = String::with_capacity(64);
    for byte in hasher.finalize() {
        let _ = write!(hex_digest, "{byte:02x}");
    }
    format!(
        "research-{tax_year}-{}",
        &hex_digest[..ANSWER_DIGEST_PREFIX_LEN]
    )
}

fn save_research_note(workspace_root: &Path, answer: &TaxResearchAnswer) -> Result<String> {
    let research_directory = workspace_root
        .join("_levi")
        .join("knowledge")
        .join("research");
    let slug = slugify(&answer.answer_id);
    let relative_path = format!("research/{slug}.md");
    let citation_lines: Vec<String> = answer
        .citations
        .iter()
        .map(|authority| {
            format!(
                "- **{}** — {}: {}",
                authority.citation, authority.title, authority.summary
            )
        })
        .collect();
    let bullet_lines: Vec<String> = answer
        .key_points
        .iter()
        .map(|point| format!("- {point}"))
        .collect();
    let markdown = format!(
        "# Tax Research Memo ({})\n\n\
         - **Tax Year:** {}\n\
         - **Privacy Boundary:** {}\n\
         - **Question:** {}\n\n\
         ## Summary\n\n{}\n\n\
         ## Key Points\n\n{}\n\n\
         ## Verified Primary Authorities\n\n{}\n",
        answer.answer_id,
        answer.tax_year,
        answer.privacy_mode_label,
        answer.scrubbed_question,
        answer.summary,
        bullet_lines.join("\n"),
        citation_lines.join("\n"),
    );
    validation::atomic_write_text(&research_directory.join(format!("{slug}.md")), &markdown)?;
    Ok(relative_path)
}

/// Runs a deterministic, year-scoped, IRC-cited tax research query with
/// fail-closed PII redaction and citation verification (`0` outbound bytes).
///
/// # Errors
///
/// Returns [`LeviError::Verification`] if the question is empty or verification
/// fails, or [`LeviError::RulePack`] if `request.tax_year` cannot be loaded.
pub fn run_tax_research(
    rules_directory: &Path,
    workspace_root: Option<&Path>,
    request: &TaxResearchRequest,
) -> Result<TaxResearchAnswer> {
    let trimmed_question = request.question.trim();
    if trimmed_question.is_empty() {
        return Err(LeviError::Verification(
            "tax research question cannot be empty".into(),
        ));
    }

    let scrubbed_question = privacy::scrub_text(trimmed_question, None);
    let pii_redacted_count = count_redactions(trimmed_question, &scrubbed_question);
    let rule_pack = rules::load_rule_pack(rules_directory, request.tax_year)?;
    let provisions = rules::load_irc_provisions(rules_directory, request.tax_year)?;

    let question_lower = scrubbed_question.to_ascii_lowercase();
    let topics = detect_topics(&question_lower);
    let citations = select_citations(&provisions, &question_lower, &topics);

    let mut key_points = Vec::new();
    let mut calculations = Vec::new();
    append_topic_guidance(
        request,
        &rule_pack,
        &topics,
        &mut key_points,
        &mut calculations,
    );

    let mut seen_overrides = BTreeSet::new();
    for override_note in &rule_pack.provision_overrides {
        let matches_cited = citations
            .iter()
            .any(|authority| authority.citation == override_note.citation);
        if matches_cited && seen_overrides.insert(override_note.citation.clone()) {
            key_points.push(format!(
                "TY {} statutory note ({}): {}",
                request.tax_year, override_note.citation, override_note.note
            ));
        }
    }

    let primary_codes: Vec<&str> = citations
        .iter()
        .map(|authority| authority.citation.as_str())
        .collect();
    let summary = format!(
        "Grounded TY {} analysis citing {}: {}",
        request.tax_year,
        primary_codes.join(", "),
        citations[0].summary
    );

    let mut warnings = Vec::new();
    if !rule_pack.is_final() {
        warnings.push(format!(
            "TY {} rule pack is marked '{}' — verify final IRS inflation adjustments before filing.",
            request.tax_year, rule_pack.status
        ));
    }
    if pii_redacted_count > 0 {
        warnings.push(format!(
            "Privacy firewall automatically redacted {pii_redacted_count} sensitive identifier(s) from your prompt."
        ));
    }
    warnings.push(
        "Informational research grounded in official IRC citations — confirm complex elections with a CPA/EA."
            .into(),
    );

    let answer_id = compute_answer_id(request.tax_year, &scrubbed_question, &citations);
    let mut answer = TaxResearchAnswer {
        answer_id,
        tax_year: request.tax_year,
        rule_pack_status: rule_pack.status,
        scrubbed_question,
        pii_redacted_count,
        summary,
        key_points,
        calculations,
        citations,
        warnings,
        privacy_mode_label: "Offline Local Engine (0 bytes sent)".into(),
        outbound_bytes: 0,
        verified: false,
        saved_note_path: None,
    };

    verify_research_citations(&answer)?;
    answer.verified = true;

    if request.save_to_knowledge_vault
        && let Some(root_path) = workspace_root
    {
        let saved_path = save_research_note(root_path, &answer)?;
        answer.saved_note_path = Some(saved_path);
    }

    Ok(answer)
}
