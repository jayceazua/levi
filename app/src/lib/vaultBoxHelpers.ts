import type { PiiVaultPayload } from "./ipc";

export const EMPTY_PII_VAULT: PiiVaultPayload = {
  legal_name: null,
  ssn_or_itin: null,
  ein: null,
  street_address: null,
  apt_unit: null,
  city_state_zip: null,
  routing_number: null,
  account_number: null,
};

export function resolveVaultBoxCopy(
  inDesktop: boolean,
  canEncrypt: boolean,
): { readonly badge: string; readonly description: string } {
  if (canEncrypt) {
    return {
      badge: "Desktop Active",
      description:
        "Locks SSNs, EINs, and routing numbers on your drive with your passphrase.",
    };
  }
  if (inDesktop) {
    return {
      badge: "Select Folder First",
      description:
        "Choose your tax folder in Guided Setup or Storage to enable passphrase-locked _levi/pii_vault.enc.",
    };
  }
  return {
    badge: "Desktop App Feature",
    description:
      "The web workspace never stores SSNs or bank numbers. In the desktop app, this locks IDs into _levi/pii_vault.enc with your passphrase.",
  };
}
