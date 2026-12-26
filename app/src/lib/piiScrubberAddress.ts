/** Zero-regex linear-time scanners for P.O. Boxes and U.S. street addresses. */

const STREET_SUFFIXES: ReadonlySet<string> = new Set([
  "st",
  "street",
  "ave",
  "avenue",
  "rd",
  "road",
  "blvd",
  "boulevard",
  "dr",
  "drive",
  "ln",
  "lane",
  "way",
  "ct",
  "court",
  "pl",
  "place",
  "terrace",
  "ter",
  "circle",
  "cir",
  "loop",
  "trail",
  "trl",
  "parkway",
  "pkwy",
  "highway",
  "hwy",
]);

function isDigit(code: number): boolean {
  return code >= 48 && code <= 57;
}

function isLetter(code: number): boolean {
  return (code >= 65 && code <= 90) || (code >= 97 && code <= 122);
}

function isWordChar(code: number): boolean {
  return isDigit(code) || isLetter(code) || code === 95;
}

export function boundaryBefore(text: string, idx: number): boolean {
  return idx === 0 || !isWordChar(text.charCodeAt(idx - 1));
}

export function boundaryAfter(text: string, end: number): boolean {
  return end >= text.length || !isWordChar(text.charCodeAt(end));
}

function poBoxPrefixLength(probe: string): number {
  if (probe.startsWith("p.o. box ")) {
    return 9;
  }
  return probe.startsWith("po box ") ? 7 : 0;
}

/** Matches P.O. Box / PO Box addresses. */
export function matchPoBoxEnd(text: string, pos: number): number | null {
  if (!boundaryBefore(text, pos)) {
    return null;
  }
  const offset = poBoxPrefixLength(text.slice(pos, pos + 12).toLowerCase());
  if (offset === 0) {
    return null;
  }
  let cur = pos + offset;
  while (cur < text.length && isDigit(text.charCodeAt(cur))) {
    cur += 1;
  }
  return cur > pos + offset && boundaryAfter(text, cur) ? cur : null;
}

function scanStreetNumberEnd(text: string, pos: number): number | null {
  let cur = pos;
  while (cur < text.length && isDigit(text.charCodeAt(cur))) {
    cur += 1;
  }
  const len = cur - pos;
  return len >= 1 && len <= 6 && text[cur] === " " ? cur + 1 : null;
}

function scanAlphaWordEnd(text: string, start: number): number {
  let cur = start;
  while (
    cur < text.length &&
    (isLetter(text.charCodeAt(cur)) || text[cur] === ".")
  ) {
    cur += 1;
  }
  return cur;
}

/** Matches U.S. street addresses like "742 Evergreen Ave" or "123 Main St". */
export function matchStreetAddressEnd(
  text: string,
  pos: number,
): number | null {
  if (!boundaryBefore(text, pos)) {
    return null;
  }
  let cur = scanStreetNumberEnd(text, pos);
  if (cur === null) {
    return null;
  }
  for (let wordIndex = 0; wordIndex < 4; wordIndex += 1) {
    const wordEnd = scanAlphaWordEnd(text, cur);
    const rawWord = text.slice(cur, wordEnd).toLowerCase();
    const cleanWord = rawWord.endsWith(".") ? rawWord.slice(0, -1) : rawWord;
    if (cleanWord.length === 0) {
      return null;
    }
    if (wordIndex >= 1 && STREET_SUFFIXES.has(cleanWord)) {
      return boundaryAfter(text, wordEnd) ? wordEnd : null;
    }
    if (text[wordEnd] !== " ") {
      return null;
    }
    cur = wordEnd + 1;
  }
  return null;
}
