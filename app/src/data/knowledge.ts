import type { KnowledgeEdge, KnowledgeNode } from "../types/levi";

/** Purely synthetic local knowledge-graph nodes mirroring `_levi/knowledge/*.md`. */
export const DEMO_KNOWLEDGE_NODES: readonly KnowledgeNode[] = [
  {
    id: "merchant:acme-cloud",
    kind: "merchant",
    title: "Acme Cloud Hosting",
    taxYear: null,
    timeless: true,
    category: "Sch C · Hosting",
    sourceRef: "Jan-Apr.pdf · p.3",
    relativePath: "merchants/acme-cloud.md",
    summary:
      "Recurring server hosting used exclusively for client web apps. Matched locally from your saved notes for $0.",
  },
  {
    id: "merchant:harbor-legal",
    kind: "merchant",
    title: "Harbor Legal Counsel LLP",
    taxYear: null,
    timeless: true,
    category: "Sch C · Legal",
    sourceRef: "Jan-Apr.pdf · p.7",
    relativePath: "merchants/harbor-legal.md",
    summary:
      "Outside business contract counsel. Confirmed deductible under IRC §162(a) on prior returns.",
  },
  {
    id: "merchant:office-depot",
    kind: "merchant",
    title: "Office Depot Supplies",
    taxYear: null,
    timeless: true,
    category: "Sch C · Supplies",
    sourceRef: "Jan-Apr.pdf · p.10",
    relativePath: "merchants/office-depot.md",
    summary:
      "Mixed retailer: require itemized receipt PDF before moving from needs_receipt to Tier A.",
  },
  {
    id: "merchant:bistro-demo",
    kind: "merchant",
    title: "Bistro Demo Cafe",
    taxYear: null,
    timeless: true,
    category: "Meals · Review",
    sourceRef: "Sample note",
    relativePath: "merchants/bistro-demo.md",
    summary:
      "Business dining vendor. Example node linked to a TY 2021 temporary rule so you can see stale-law warnings.",
  },
  {
    id: "cat:sch-c-hosting",
    kind: "category",
    title: "Sch C · Hosting",
    taxYear: null,
    timeless: true,
    category: "Schedule C · Line 27a",
    sourceRef: "IRC §162(a)",
    relativePath: "categories/sch-c-hosting.md",
    summary: "Cloud infrastructure, domains, and production hosting fees.",
  },
  {
    id: "cat:sch-c-legal",
    kind: "category",
    title: "Sch C · Legal",
    taxYear: null,
    timeless: true,
    category: "Schedule C · Line 17",
    sourceRef: "IRC §162(a)",
    relativePath: "categories/sch-c-legal.md",
    summary:
      "Legal and professional services ordinary and necessary to the business.",
  },
  {
    id: "cat:sch-c-supplies",
    kind: "category",
    title: "Sch C · Supplies",
    taxYear: null,
    timeless: true,
    category: "Schedule C · Line 22",
    sourceRef: "IRC §162(a)",
    relativePath: "categories/sch-c-supplies.md",
    summary:
      "Consumable office supplies backed by itemized proof and bank statements.",
  },
  {
    id: "policy:conservative-tier-a",
    kind: "policy",
    title: "Conservative Tier A",
    taxYear: null,
    timeless: true,
    category: "Standing Policy",
    sourceRef: "IRC §274(d)",
    relativePath: "policies/conservative-tier-a.md",
    summary:
      "Default to conservative classifications when proof is missing. Never guess personal vs. business.",
  },
  {
    id: "policy:mixed-retailer",
    kind: "policy",
    title: "Mixed Retailer Gate",
    taxYear: null,
    timeless: true,
    category: "Standing Policy",
    sourceRef: "IRC §274(d)",
    relativePath: "policies/mixed-retailer.md",
    summary:
      "Flag big-box and office-supply merchants as needs_receipt until an itemized PDF is linked.",
  },
  {
    id: "year:2021-meals-100",
    kind: "year_rule",
    title: "TY 2021 Meals (100%)",
    taxYear: 2021,
    timeless: false,
    category: "Meals · Line 24b",
    sourceRef: "IRC §274(n)(2)(D)",
    relativePath: "years/2021-meals-100.md",
    summary:
      "Temporary pandemic 100% deduction applies ONLY to TY 2021–2022. Auto-blocked from TY 2023+ prompts.",
  },
];

export const DEMO_KNOWLEDGE_EDGES: readonly KnowledgeEdge[] = [
  {
    fromId: "merchant:acme-cloud",
    toId: "cat:sch-c-hosting",
    relation: "categorized_as",
  },
  {
    fromId: "merchant:harbor-legal",
    toId: "cat:sch-c-legal",
    relation: "categorized_as",
  },
  {
    fromId: "merchant:office-depot",
    toId: "cat:sch-c-supplies",
    relation: "categorized_as",
  },
  {
    fromId: "merchant:office-depot",
    toId: "policy:mixed-retailer",
    relation: "enforces",
  },
  {
    fromId: "cat:sch-c-hosting",
    toId: "policy:conservative-tier-a",
    relation: "follows",
  },
  {
    fromId: "cat:sch-c-legal",
    toId: "policy:conservative-tier-a",
    relation: "follows",
  },
  {
    fromId: "policy:mixed-retailer",
    toId: "policy:conservative-tier-a",
    relation: "extends",
  },
  {
    fromId: "merchant:bistro-demo",
    toId: "year:2021-meals-100",
    relation: "cited_rule",
  },
];
