export interface SecurityStep {
  readonly label: string;
  readonly title: string;
  readonly summary: string;
  readonly note: string;
}

export const LANDING_SECURITY_STEPS: readonly SecurityStep[] = [
  {
    label: "Local Files",
    title: "Nothing is uploaded to a Levi server",
    summary:
      "Your W-2s, 1099s, and bank statements stay in ordinary folders on your drive or your own synced storage. Levi has no servers and no account login.",
    note: "No servers, no account, no tracking",
  },
  {
    label: "Encrypted ID Vault",
    title: "Lock SSNs, EINs, and routing numbers locally",
    summary:
      "Save sensitive tax IDs in a passphrase-encrypted file on your machine. Any optional AI API key stays inside your system keychain.",
    note: "Passphrase-locked vault & system keychain",
  },
  {
    label: "Offline by Default",
    title: "Zero network traffic unless you opt in",
    summary:
      "Run completely offline with built-in IRS rules or a local AI model. If you connect an external model, Levi strips SSNs, EINs, addresses, and account numbers first.",
    note: "0 bytes sent by default",
  },
];
