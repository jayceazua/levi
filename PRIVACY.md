# Privacy Guarantee & Boundary Design

Levi is built for people who refuse to upload their financial lives to a black-box cloud.

## Hard Rules

1. **Raw documents never leave your device.** Bank statements, tax returns, W-2s, 1099s, receipts, and spreadsheets are parsed locally.
2. **PII is excluded by allowlist, not just redaction.** Outbound payloads in `core/src/privacy.rs` only accept explicitly permitted keys:
   - `redacted_merchant_lookup`: `{"merchant": str, "mcc": str | null}`
   - `aggregates_only_strategy`: `{"tax_year": int, "category_totals": {str: str}}`
3. **High-risk identifiers trigger a hard block.** If a string contains patterns resembling an SSN, EIN, routing/account number, card number, email address, phone number, or street address, the scrubber masks it or returns `LeviError::PrivacyViolation` before any network call can occur.
4. **Deduplicate & cache locally.** Unique merchants are looked up once and stored locally so repeat runs cost minimal (or zero) tokens.
5. **Inspectable zero-wire option.** Set `PrivacyMode::AirGappedLocal` to disable all outbound AI calls and rely strictly on local rules and/or a local model (e.g., Ollama / llama.cpp).
