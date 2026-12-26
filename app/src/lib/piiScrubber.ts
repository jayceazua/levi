/** Linear-time zero-regex PII scrubber for offline browser preview research prompts. */

import {
  boundaryAfter,
  boundaryBefore,
  matchLabeledAccountEnd,
  matchLongDigitRunEnd,
  matchPhoneEnd,
  matchPoBoxEnd,
  matchStreetAddressEnd,
} from "./piiScrubberExtra";

function isDigit(code: number): boolean {
  return code >= 48 && code <= 57;
}

function isWordChar(code: number): boolean {
  return (
    isDigit(code) ||
    (code >= 65 && code <= 90) ||
    (code >= 97 && code <= 122) ||
    code === 95
  );
}

function hasDigits(text: string, pos: number, count: number): boolean {
  if (pos + count > text.length) {
    return false;
  }
  for (let offset = 0; offset < count; offset += 1) {
    if (!isDigit(text.charCodeAt(pos + offset))) {
      return false;
    }
  }
  return true;
}

function isEmailLocal(ch: string): boolean {
  const code = ch.charCodeAt(0);
  return (
    isWordChar(code) || ch === "." || ch === "%" || ch === "+" || ch === "-"
  );
}

function isEmailDomain(ch: string): boolean {
  const code = ch.charCodeAt(0);
  return isWordChar(code) || ch === "." || ch === "-";
}

function scanWhile(
  text: string,
  start: number,
  predicate: (ch: string) => boolean,
): number {
  let cursor = start;
  while (cursor < text.length && predicate(text[cursor] ?? "")) {
    cursor += 1;
  }
  return cursor;
}

function matchEmailEnd(text: string, pos: number): number | null {
  if (!boundaryBefore(text, pos)) {
    return null;
  }
  const localEnd = scanWhile(text, pos, isEmailLocal);
  if (localEnd === pos || text[localEnd] !== "@") {
    return null;
  }
  const domainStart = localEnd + 1;
  const domainEnd = scanWhile(text, domainStart, isEmailDomain);
  const domain = text.slice(domainStart, domainEnd);
  const dotIdx = domain.lastIndexOf(".");
  const validDomain = dotIdx > 0 && domain.length - dotIdx - 1 >= 2;
  return validDomain && boundaryAfter(text, domainEnd) ? domainEnd : null;
}

function matchSsnEnd(text: string, pos: number): number | null {
  const sep1 = text[pos + 3];
  const sep2 = text[pos + 6];
  const ok =
    boundaryBefore(text, pos) &&
    hasDigits(text, pos, 3) &&
    (sep1 === "-" || sep1 === " ") &&
    hasDigits(text, pos + 4, 2) &&
    (sep2 === "-" || sep2 === " ") &&
    hasDigits(text, pos + 7, 4) &&
    boundaryAfter(text, pos + 11);
  return ok ? pos + 11 : null;
}

function matchEinEnd(text: string, pos: number): number | null {
  const ok =
    boundaryBefore(text, pos) &&
    hasDigits(text, pos, 2) &&
    text[pos + 2] === "-" &&
    hasDigits(text, pos + 3, 7) &&
    boundaryAfter(text, pos + 10);
  return ok ? pos + 10 : null;
}

interface ScrubberHit {
  readonly end: number;
  readonly token: string;
}

const MATCHERS: readonly {
  readonly fn: (text: string, pos: number) => number | null;
  readonly token: string;
}[] = [
  { fn: matchSsnEnd, token: "[REDACTED_SSN]" },
  { fn: matchEinEnd, token: "[REDACTED_EIN]" },
  { fn: matchEmailEnd, token: "[REDACTED_EMAIL]" },
  { fn: matchPhoneEnd, token: "[REDACTED_PHONE]" },
  { fn: matchLabeledAccountEnd, token: "[REDACTED_ACCOUNT]" },
  { fn: matchPoBoxEnd, token: "[REDACTED_ADDRESS]" },
  { fn: matchStreetAddressEnd, token: "[REDACTED_ADDRESS]" },
  { fn: matchLongDigitRunEnd, token: "[REDACTED_NUMBER]" },
];

function matchSpan(text: string, pos: number): ScrubberHit | null {
  for (const matcher of MATCHERS) {
    const end = matcher.fn(text, pos);
    if (end !== null) {
      return { end, token: matcher.token };
    }
  }
  return null;
}

function runSingleScrubPass(text: string): {
  readonly scrubbed: string;
  readonly redactions: number;
} {
  let out = "";
  let redactions = 0;
  let idx = 0;
  while (idx < text.length) {
    const hit = matchSpan(text, idx);
    if (hit !== null) {
      out += hit.token;
      redactions += 1;
      idx = hit.end;
    } else {
      out += text[idx] ?? "";
      idx += 1;
    }
  }
  return { scrubbed: out, redactions };
}

function collapseWhitespace(text: string): string {
  return text
    .split("\n")
    .flatMap((line) => line.split("\t"))
    .flatMap((chunk) => chunk.split(" "))
    .filter((part) => part.length > 0)
    .join(" ");
}

/** Redacts SSNs, EINs, emails, phones, accounts, and addresses across single- and multi-line text without regex. */
export function scrubPiiLocal(rawText: string): {
  readonly scrubbed: string;
  readonly redactions: number;
} {
  const first = runSingleScrubPass(rawText);
  if (!rawText.includes("\n") && !rawText.includes("\r")) {
    return first;
  }
  let current = collapseWhitespace(first.scrubbed);
  let totalRedactions = first.redactions;
  for (let pass = 0; pass < 3; pass += 1) {
    const next = runSingleScrubPass(current);
    if (next.redactions === 0) {
      break;
    }
    totalRedactions += next.redactions;
    current = collapseWhitespace(next.scrubbed);
  }
  return { scrubbed: current, redactions: totalRedactions };
}
