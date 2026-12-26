export interface SecurityStep {
  readonly step: string;
  readonly title: string;
  readonly summary: string;
  readonly proof: string;
}

export interface PrivacyTierPreview {
  readonly mode: string;
  readonly outboundBadge: string;
  readonly tone: "green" | "neutral";
  readonly detail: string;
}

export const LANDING_SECURITY_STEPS: readonly SecurityStep[] = [
  {
    step: "Local Files",
    title: "Nothing is uploaded to a Levi server",
    summary:
      "W-2s, 1099s, statements, and workpapers stay inside ordinary folders on your drive or your own synced cloud. Levi has no backend database and no account login.",
    proof: "No backend, no account, no telemetry",
  },
  {
    step: "Encrypted Tax ID Vault",
    title: "Lock SSNs, EINs, and routing numbers with your passphrase",
    summary:
      "Optional desktop vault locks SSNs, EINs, and routing numbers into a passphrase-encrypted local file on your drive. Optional AI keys stay inside your OS Keychain.",
    proof: "Passphrase-locked vault & OS Keychain",
  },
  {
    step: "Outbound Privacy Filter",
    title: "Identifiers are stripped before any optional AI call",
    summary:
      "If you enable an external model, Levi strips SSNs, EINs, emails, phone numbers, street addresses, and bank account or routing numbers locally and logs the exact byte size.",
    proof: "Offline by default with local byte log",
  },
];

export const LANDING_PRIVACY_TIERS: readonly PrivacyTierPreview[] = [
  {
    mode: "Offline / Local Only",
    outboundBadge: "0 bytes sent",
    tone: "green",
    detail:
      "Default air-gapped mode. Runs IRS rules and local models completely on your machine.",
  },
  {
    mode: "Merchant Name Check",
    outboundBadge: "Store name only",
    tone: "neutral",
    detail:
      "Identifies messy bank descriptors without sending dollar amounts, dates, or balances.",
  },
  {
    mode: "Category Totals Only",
    outboundBadge: "Totals only",
    tone: "neutral",
    detail:
      "Supports tax planning using rolled-up category sums. Raw statements never leave.",
  },
];
