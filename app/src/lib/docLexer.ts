/** Zero-regex deterministic document lexer and structured key-value row parser. */

import { parseCurrencyValue } from "./currencyParser";

export interface KeyValueRow {
  readonly lineNumber: number;
  readonly rawLine: string;
  readonly labelTokens: readonly string[];
  readonly valueText: string;
  readonly signedAmount: number | null;
}

function isAsciiDigit(code: number): boolean {
  return code >= 48 && code <= 57;
}

function isAsciiAlphaNum(code: number): boolean {
  return (
    isAsciiDigit(code) ||
    (code >= 65 && code <= 90) ||
    (code >= 97 && code <= 122)
  );
}

/** Splits text into ASCII-lowercased alphanumeric word tokens without regex. */
export function tokenizeWords(text: string): readonly string[] {
  const tokens: string[] = [];
  let start = -1;
  for (let idx = 0; idx < text.length; idx += 1) {
    if (isAsciiAlphaNum(text.charCodeAt(idx))) {
      if (start === -1) {
        start = idx;
      }
    } else if (start !== -1) {
      tokens.push(text.slice(start, idx).toLowerCase());
      start = -1;
    }
  }
  if (start !== -1) {
    tokens.push(text.slice(start).toLowerCase());
  }
  return tokens;
}

function phraseMatchesAt(
  tokens: readonly string[],
  start: number,
  phrase: readonly string[],
): boolean {
  for (let offset = 0; offset < phrase.length; offset += 1) {
    if (tokens[start + offset] !== phrase[offset]) {
      return false;
    }
  }
  return true;
}

/** Returns true when `tokens` contains the exact contiguous word-boundary `phrase`. */
export function hasPhrase(
  tokens: readonly string[],
  phrase: readonly string[],
): boolean {
  if (phrase.length === 0 || phrase.length > tokens.length) {
    return false;
  }
  for (let idx = 0; idx <= tokens.length - phrase.length; idx += 1) {
    if (phraseMatchesAt(tokens, idx, phrase)) {
      return true;
    }
  }
  return false;
}

function splitWhitespace(text: string): readonly string[] {
  const parts: string[] = [];
  let start = -1;
  for (let idx = 0; idx < text.length; idx += 1) {
    const isSpace = text.charCodeAt(idx) <= 32;
    if (!isSpace && start === -1) {
      start = idx;
    } else if (isSpace && start !== -1) {
      parts.push(text.slice(start, idx));
      start = -1;
    }
  }
  if (start !== -1) {
    parts.push(text.slice(start));
  }
  return parts;
}

function looksMonetary(token: string): boolean {
  return (
    token.includes("$") ||
    token.includes(".") ||
    token.includes(",") ||
    (token.startsWith("(") && token.endsWith(")"))
  );
}

function extractAmountFromValue(value: string): number | null {
  const direct = parseCurrencyValue(value);
  if (direct !== null) {
    return direct;
  }
  const words = splitWhitespace(value);
  for (const word of words) {
    const cleaned = word.replaceAll(";", "");
    if (looksMonetary(cleaned)) {
      const parsed = parseCurrencyValue(cleaned);
      if (parsed !== null) {
        return parsed;
      }
    }
  }
  const first = words[0];
  return first === undefined ? null : parseCurrencyValue(first);
}

function splitLine(line: string): {
  readonly label: string;
  readonly value: string;
  readonly explicitSep: boolean;
} {
  const colonIdx = line.indexOf(":");
  if (colonIdx !== -1) {
    return {
      label: line.slice(0, colonIdx).trim(),
      value: line.slice(colonIdx + 1).trim(),
      explicitSep: true,
    };
  }
  const eqIdx = line.indexOf("=");
  if (eqIdx !== -1) {
    return {
      label: line.slice(0, eqIdx).trim(),
      value: line.slice(eqIdx + 1).trim(),
      explicitSep: true,
    };
  }
  const spaceIdx = line.lastIndexOf(" ");
  if (spaceIdx !== -1) {
    const tail = line.slice(spaceIdx + 1).trim();
    if (looksMonetary(tail) && parseCurrencyValue(tail) !== null) {
      return {
        label: line.slice(0, spaceIdx).trim(),
        value: tail,
        explicitSep: false,
      };
    }
  }
  return { label: line.trim(), value: "", explicitSep: false };
}

function parseRowAmount(value: string, explicitSep: boolean): number | null {
  if (value.length === 0) {
    return null;
  }
  return explicitSep
    ? extractAmountFromValue(value)
    : parseCurrencyValue(value);
}

/** Parses non-empty document lines into structured KeyValueRow entries without regex. */
export function parseKeyValueRows(text: string): readonly KeyValueRow[] {
  const rows: KeyValueRow[] = [];
  const lines = text.replaceAll("\r\n", "\n").split("\n");
  for (let idx = 0; idx < lines.length; idx += 1) {
    const trimmed = (lines[idx] ?? "").trim();
    if (trimmed.length === 0) {
      continue;
    }
    const parts = splitLine(trimmed);
    rows.push({
      lineNumber: idx + 1,
      rawLine: trimmed,
      labelTokens: tokenizeWords(parts.label),
      valueText: parts.value,
      signedAmount: parseRowAmount(parts.value, parts.explicitSep),
    });
  }
  return rows;
}

function digitRunEnd(text: string, start: number): number {
  let cursor = start;
  while (cursor < text.length && isAsciiDigit(text.charCodeAt(cursor))) {
    cursor += 1;
  }
  return cursor;
}

/** Scans text linearly for the first 4-digit tax year in `minYear..=maxYear`. */
export function extractFirstTaxYear(
  text: string,
  minYear = 1950,
  maxYear = 2099,
): number | null {
  let idx = 0;
  while (idx < text.length) {
    const end = digitRunEnd(text, idx);
    if (end - idx === 4) {
      const year = Number(text.slice(idx, end));
      if (year >= minYear && year <= maxYear) {
        return year;
      }
    }
    idx = end > idx ? end : idx + 1;
  }
  return null;
}
