/** Zero-regex linear-time scanners for U.S. phone numbers and account/routing numbers. */

import {
  boundaryAfter,
  boundaryBefore,
  matchPoBoxEnd,
  matchStreetAddressEnd,
} from "./piiScrubberAddress";

export { boundaryAfter, boundaryBefore, matchPoBoxEnd, matchStreetAddressEnd };

const LABELED_PREFIXES: readonly string[] = [
  "acct",
  "account",
  "routing",
  "aba",
  "bank",
];

function isDigit(code: number): boolean {
  return code >= 48 && code <= 57;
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

function isPhoneSep(ch: string): boolean {
  return ch === "-" || ch === "." || ch === " ";
}

function skipCountryCode(text: string, pos: number): number {
  if (text[pos] !== "+" || text[pos + 1] !== "1") {
    return pos;
  }
  const after = pos + 2;
  return isPhoneSep(text[after] ?? "") ? after + 1 : after;
}

function scanAreaCodeEnd(text: string, pos: number): number | null {
  if (
    text[pos] === "(" &&
    hasDigits(text, pos + 1, 3) &&
    text[pos + 4] === ")"
  ) {
    const next = pos + 5;
    return isPhoneSep(text[next] ?? "") ? next + 1 : next;
  }
  if (hasDigits(text, pos, 3) && isPhoneSep(text[pos + 3] ?? "")) {
    return pos + 4;
  }
  return null;
}

/** Matches U.S. phone formats such as (555) 123-4567, 555-123-4567, or +1 555 123 4567. */
export function matchPhoneEnd(text: string, pos: number): number | null {
  if (!boundaryBefore(text, pos)) {
    return null;
  }
  const afterArea = scanAreaCodeEnd(text, skipCountryCode(text, pos));
  if (afterArea === null) {
    return null;
  }
  const hasMid =
    hasDigits(text, afterArea, 3) && isPhoneSep(text[afterArea + 3] ?? "");
  const tailStart = afterArea + 4;
  const hasTail =
    hasMid &&
    hasDigits(text, tailStart, 4) &&
    boundaryAfter(text, tailStart + 4);
  return hasTail ? tailStart + 4 : null;
}

function isAccountSep(ch: string): boolean {
  return ch === " " || ch === ":" || ch === "#" || ch === "-";
}

function scanAccountDigits(
  text: string,
  start: number,
): { readonly end: number; readonly digits: number } {
  let cur = start;
  let digits = 0;
  while (
    cur < text.length &&
    (isDigit(text.charCodeAt(cur)) || text[cur] === "-")
  ) {
    if (isDigit(text.charCodeAt(cur))) {
      digits += 1;
    }
    cur += 1;
  }
  return { end: cur, digits };
}

/** Matches labeled bank/routing/account tokens (e.g., "routing: 121000358"). */
export function matchLabeledAccountEnd(
  text: string,
  pos: number,
): number | null {
  if (!boundaryBefore(text, pos)) {
    return null;
  }
  const sliceLower = text.slice(pos, pos + 10).toLowerCase();
  const prefix = LABELED_PREFIXES.find((candidate) =>
    sliceLower.startsWith(candidate),
  );
  if (prefix === undefined || !boundaryAfter(text, pos + prefix.length)) {
    return null;
  }
  let cur = pos + prefix.length;
  while (cur < text.length && isAccountSep(text[cur] ?? "")) {
    cur += 1;
  }
  const scanned = scanAccountDigits(text, cur);
  return scanned.digits >= 4 ? scanned.end : null;
}

/** Matches long 9-19 digit account or card number runs. */
export function matchLongDigitRunEnd(text: string, pos: number): number | null {
  if (!boundaryBefore(text, pos) || !isDigit(text.charCodeAt(pos))) {
    return null;
  }
  let cur = pos;
  while (cur < text.length && isDigit(text.charCodeAt(cur))) {
    cur += 1;
  }
  const length = cur - pos;
  return length >= 9 && length <= 19 && boundaryAfter(text, cur) ? cur : null;
}
