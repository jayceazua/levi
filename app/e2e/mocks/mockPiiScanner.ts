/** Zero-regex linear PII leak detector for the local Mock LLM E2E test server. */

function isDigitChar(ch: string): boolean {
  return ch >= "0" && ch <= "9";
}

function hasDigitRun(text: string, minDigits: number): boolean {
  let run = 0;
  for (let idx = 0; idx < text.length; idx += 1) {
    run = isDigitChar(text[idx] ?? "") ? run + 1 : 0;
    if (run >= minDigits) {
      return true;
    }
  }
  return false;
}

function matchesDashedAt(
  text: string,
  start: number,
  groupSizes: readonly number[],
): boolean {
  let cursor = start;
  for (let groupIdx = 0; groupIdx < groupSizes.length; groupIdx += 1) {
    const size = groupSizes[groupIdx] ?? 0;
    const segment = text.slice(cursor, cursor + size);
    if (segment.length !== size || !Array.from(segment).every(isDigitChar)) {
      return false;
    }
    cursor += size;
    if (groupIdx < groupSizes.length - 1) {
      if (text[cursor] !== "-") {
        return false;
      }
      cursor += 1;
    }
  }
  return true;
}

function hasDashedPattern(
  text: string,
  groupSizes: readonly number[],
): boolean {
  const totalLen =
    groupSizes.reduce((sum, size) => sum + size, 0) + groupSizes.length - 1;
  for (let start = 0; start <= text.length - totalLen; start += 1) {
    if (matchesDashedAt(text, start, groupSizes)) {
      return true;
    }
  }
  return false;
}

const STREET_SUFFIX_WORDS = new Set([
  "st",
  "ave",
  "rd",
  "blvd",
  "ln",
  "dr",
  "terrace",
]);

function hasStreetAddress(text: string): boolean {
  const words = text
    .replaceAll(",", " ")
    .split(" ")
    .filter((word) => word.length > 0);
  for (let idx = 0; idx + 2 < words.length; idx += 1) {
    const num = words[idx] ?? "";
    const suffix = (words[idx + 2] ?? "").toLowerCase();
    if (
      num.length >= 2 &&
      num.length <= 5 &&
      Array.from(num).every(isDigitChar) &&
      STREET_SUFFIX_WORDS.has(suffix)
    ) {
      return true;
    }
  }
  return false;
}

/** Scans an outbound mock LLM payload for prohibited PII patterns without regex. */
export function scanForPii(payloadText: string): string[] {
  const hits: string[] = [];
  const lower = payloadText.toLowerCase();
  if (hasDashedPattern(payloadText, [3, 2, 4])) {
    hits.push("ssn");
  }
  if (hasDashedPattern(payloadText, [2, 7])) {
    hits.push("ein");
  }
  if (lower.includes("routing") && hasDigitRun(payloadText, 9)) {
    hits.push("routing_number");
  }
  if (lower.includes("account") && hasDigitRun(payloadText, 8)) {
    hits.push("account_number");
  }
  if (hasStreetAddress(payloadText)) {
    hits.push("street_address");
  }
  return hits;
}
