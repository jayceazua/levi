import {
  type KeyValueRow,
  hasPhrase,
  parseKeyValueRows,
  tokenizeWords,
} from "./docLexer";

export interface Consolidated1099Boxes {
  readonly interest: number | null;
  readonly ordinaryDividends: number | null;
  readonly qualifiedDividends: number | null;
  readonly capitalGains: number | null;
}

type BrokerSection = "none" | "int" | "div" | "b";

interface MutableBoxes {
  interest: number | null;
  ordinaryDividends: number | null;
  qualifiedDividends: number | null;
  capitalGains: number | null;
}

/** Detects whether a single brokerage file is a Consolidated 1099 (INT + DIV + B) without regex. */
export function isConsolidated1099(combined: string): boolean {
  const tokens = tokenizeWords(combined);
  if (
    hasPhrase(tokens, ["consolidated", "1099"]) ||
    hasPhrase(tokens, ["consolidated", "form", "1099"])
  ) {
    return true;
  }
  const hasInt =
    hasPhrase(tokens, ["1099", "int"]) ||
    hasPhrase(tokens, ["taxable", "interest"]);
  const hasDiv =
    hasPhrase(tokens, ["1099", "div"]) ||
    hasPhrase(tokens, ["ordinary", "dividends"]);
  const hasB =
    hasPhrase(tokens, ["1099", "b"]) ||
    hasPhrase(tokens, ["capital", "gain"]) ||
    hasPhrase(tokens, ["realized", "gain"]);
  return Number(hasInt) + Number(hasDiv) + Number(hasB) >= 2;
}

function nextBrokerSection(
  tokens: readonly string[],
  current: BrokerSection,
): BrokerSection {
  if (hasPhrase(tokens, ["1099", "int"])) {
    return "int";
  }
  if (hasPhrase(tokens, ["1099", "div"])) {
    return "div";
  }
  if (hasPhrase(tokens, ["1099", "b"])) {
    return "b";
  }
  return current;
}

const BOX_PHRASE_RULES: readonly {
  readonly slot: keyof MutableBoxes;
  readonly phrases: readonly (readonly string[])[];
}[] = [
  {
    slot: "interest",
    phrases: [
      ["taxable", "interest"],
      ["interest", "income"],
    ],
  },
  {
    slot: "qualifiedDividends",
    phrases: [
      ["qualified", "dividends"],
      ["box", "1b"],
    ],
  },
  {
    slot: "ordinaryDividends",
    phrases: [
      ["ordinary", "dividends"],
      ["box", "1a"],
    ],
  },
  {
    slot: "capitalGains",
    phrases: [
      ["capital", "gain"],
      ["realized", "gain"],
      ["net", "gain"],
    ],
  },
];

function classifyBoxKind(
  tokens: readonly string[],
  section: BrokerSection,
): keyof MutableBoxes | null {
  for (const rule of BOX_PHRASE_RULES) {
    if (rule.phrases.some((phrase) => hasPhrase(tokens, phrase))) {
      return rule.slot;
    }
  }
  if (section === "int" && hasPhrase(tokens, ["box", "1"])) {
    return "interest";
  }
  return section === "b" ? "capitalGains" : null;
}

function applyRowToBoxes(
  boxes: MutableBoxes,
  row: KeyValueRow,
  section: BrokerSection,
): void {
  const amount = row.signedAmount;
  if (amount === null) {
    return;
  }
  const slot = classifyBoxKind(row.labelTokens, section);
  if (slot === null || boxes[slot] !== null) {
    return;
  }
  if (slot !== "capitalGains" && amount < 0) {
    return;
  }
  boxes[slot] = amount;
}

/** Extracts all present box totals from a Consolidated Brokerage 1099 via section state machine. */
export function extractConsolidated1099Boxes(
  text: string,
): Consolidated1099Boxes {
  const rows = parseKeyValueRows(text);
  let section: BrokerSection = "none";
  const boxes: MutableBoxes = {
    interest: null,
    ordinaryDividends: null,
    qualifiedDividends: null,
    capitalGains: null,
  };
  for (const row of rows) {
    section = nextBrokerSection(row.labelTokens, section);
    applyRowToBoxes(boxes, row, section);
  }
  return boxes;
}

/** Extracts net capital gain or loss from a standalone 1099-B statement without regex. */
export function extractCapitalGain(text: string): number | null {
  return extractConsolidated1099Boxes(text).capitalGains;
}

/** Sums extracted Consolidated 1099 boxes for summary display (or null if none found). */
export function sumConsolidatedBoxes(
  boxes: Consolidated1099Boxes,
): number | null {
  const present = [
    boxes.interest,
    boxes.ordinaryDividends,
    boxes.capitalGains,
  ].filter((value): value is number => value !== null);
  if (present.length === 0) {
    return null;
  }
  const total = present.reduce((sum, value) => sum + value, 0);
  return Math.round(total * 100) / 100;
}
