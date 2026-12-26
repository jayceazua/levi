import type { PrivacyMode } from "../types/levi";

/** Formats the exact outbound JSON preview allowed under each privacy tier. */
export function buildPayloadPreview(mode: PrivacyMode): string {
  if (mode === "air_gapped_local") {
    return "// 0 bytes leave this machine\n// Local deterministic rules or Ollama only";
  }
  if (mode === "redacted_merchant_lookup") {
    return JSON.stringify(
      { merchant: "EXAMPLE CLOUD HOST", mcc: "7372" },
      null,
      2,
    );
  }
  return JSON.stringify(
    {
      tax_year: 2024,
      category_totals: {
        legal_services: "6500.00",
        cloud_hosting: "4200.00",
        office_expense: "300.00",
      },
    },
    null,
    2,
  );
}
