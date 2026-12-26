/** Zero-regex exact currency token parser and integer-digit string formatters. */

/** Returns true if every character in a non-empty string is an ASCII digit. */
export function isDigitsOnly(text: string): boolean {
  if (text.length === 0) {
    return false;
  }
  for (let idx = 0; idx < text.length; idx += 1) {
    const code = text.charCodeAt(idx);
    if (code < 48 || code > 57) {
      return false;
    }
  }
  return true;
}

/** Extracts all ASCII digits from a string without regex. */
export function extractDigits(text: string): string {
  let digits = "";
  for (let idx = 0; idx < text.length; idx += 1) {
    const code = text.charCodeAt(idx);
    if (code >= 48 && code <= 57) {
      digits += text[idx] ?? "";
    }
  }
  return digits;
}

/** Inserts thousands-separator commas into a string of whole-dollar digits. */
export function groupThousands(digits: string): string {
  let out = "";
  for (let idx = 0; idx < digits.length; idx += 1) {
    const remaining = digits.length - idx;
    if (idx > 0 && remaining % 3 === 0) {
      out += ",";
    }
    out += digits[idx] ?? "";
  }
  return out;
}

function unwrapSignAndCurrency(raw: string): {
  readonly isNegative: boolean;
  readonly body: string;
} {
  const trimmed = raw.trim();
  const isParen =
    trimmed.startsWith("(") && trimmed.endsWith(")") && trimmed.length >= 3;
  let body = isParen ? trimmed.slice(1, -1).trim() : trimmed;
  let isNegative = isParen;
  if (body.startsWith("-")) {
    isNegative = true;
    body = body.slice(1).trimStart();
  }
  if (body.startsWith("$")) {
    body = body.slice(1).trimStart();
  }
  if (body.startsWith("-")) {
    isNegative = true;
    body = body.slice(1).trimStart();
  }
  return { isNegative, body };
}

function stripThousandsToDecimal(body: string): string | null {
  if (body.length === 0) {
    return null;
  }
  const parts = body.split(".");
  if (parts.length > 2) {
    return null;
  }
  const whole = (parts[0] ?? "").replaceAll(",", "");
  const frac = parts[1];
  if (!isDigitsOnly(whole)) {
    return null;
  }
  if (frac !== undefined && !isDigitsOnly(frac)) {
    return null;
  }
  return frac === undefined ? whole : `${whole}.${frac}`;
}

/** Parses an exact signed currency token like `$1,250.00`, `-450.50`, or `($1,250.00)`. */
export function parseCurrencyValue(raw: string): number | null {
  const { isNegative, body } = unwrapSignAndCurrency(raw);
  const normalized = stripThousandsToDecimal(body);
  if (normalized === null) {
    return null;
  }
  const numeric = Number(normalized);
  if (!Number.isFinite(numeric)) {
    return null;
  }
  const signed = isNegative ? -Math.abs(numeric) : Math.abs(numeric);
  return Math.round(signed * 100) / 100;
}
