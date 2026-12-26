export interface MiniTaxMapNode {
  readonly id: string;
  readonly label: string;
  readonly sublabel: string;
  readonly kind: "merchant" | "category" | "policy" | "year_rule";
  readonly centerX: number;
  readonly centerY: number;
  readonly width: number;
  readonly detail: string;
}

export interface MiniTaxMapEdge {
  readonly from: string;
  readonly to: string;
  readonly warn?: boolean;
}

export const LANDING_TAX_MAP_NODES: readonly MiniTaxMapNode[] = [
  {
    id: "cloud",
    label: "Cloud Hosting",
    sublabel: "Vendor",
    kind: "merchant",
    centerX: 92,
    centerY: 50,
    width: 142,
    detail:
      "Learned via RSI once — resolves locally every year for $0 without calling AI again.",
  },
  {
    id: "legal",
    label: "Legal Counsel",
    sublabel: "Vendor",
    kind: "merchant",
    centerX: 92,
    centerY: 130,
    width: 142,
    detail:
      "Matched to Schedule C Line 17 from your prior-year verified notes.",
  },
  {
    id: "dining",
    label: "Business Dining",
    sublabel: "Vendor",
    kind: "merchant",
    centerX: 92,
    centerY: 210,
    width: 142,
    detail:
      "Checked against current-year IRS meal limits so expired rules never apply.",
  },
  {
    id: "hosting-cat",
    label: "Sch C · Hosting",
    sublabel: "Line 27a",
    kind: "category",
    centerX: 282,
    centerY: 50,
    width: 148,
    detail: "Schedule C Line 27a · Ordinary & necessary business expense.",
  },
  {
    id: "legal-cat",
    label: "Sch C · Legal",
    sublabel: "Line 17",
    kind: "category",
    centerX: 282,
    centerY: 130,
    width: 148,
    detail: "Schedule C Line 17 · Linked directly to your receipt policy.",
  },
  {
    id: "meals-2021",
    label: "2021 Meals (Blocked)",
    sublabel: "Expired Rule",
    kind: "year_rule",
    centerX: 282,
    centerY: 210,
    width: 162,
    detail:
      "Expired 100% pandemic meal rule — automatically blocked on 2024+ returns.",
  },
  {
    id: "receipt-policy",
    label: "Receipt Policy",
    sublabel: "Safety Guard",
    kind: "policy",
    centerX: 470,
    centerY: 130,
    width: 146,
    detail:
      "RSI safety guard: hold unproven items and mixed stores (Amazon, Venmo) until a receipt is attached.",
  },
];

export const LANDING_TAX_MAP_EDGES: readonly MiniTaxMapEdge[] = [
  { from: "cloud", to: "hosting-cat" },
  { from: "legal", to: "legal-cat" },
  { from: "hosting-cat", to: "receipt-policy" },
  { from: "legal-cat", to: "receipt-policy" },
  { from: "dining", to: "meals-2021", warn: true },
  { from: "dining", to: "receipt-policy" },
];
