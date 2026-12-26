import { type ReactElement, useState } from "react";

import { WORKFLOW_TEMPLATES } from "../data/workflows";
import {
  WORKFLOW_CATEGORIES,
  type WorkflowSortMode,
  filterAndSortWorkflows,
} from "../lib/workflows";
import type { WorkflowCategory } from "../types/levi";
import { SectionCard } from "./SectionCard";
import { WorkflowTemplateCard } from "./WorkflowTemplateCard";

export interface WorkflowCatalogProps {
  readonly onStartWorkflow: (id: string) => void;
}

/** Searchable, filterable, sortable catalog of declarative tax workflows. */
export function WorkflowCatalog({
  onStartWorkflow,
}: WorkflowCatalogProps): ReactElement {
  const [category, setCategory] = useState<"All" | WorkflowCategory>("All");
  const [sortMode, setSortMode] = useState<WorkflowSortMode>("alpha");
  const [query, setQuery] = useState("");
  const [expandedId, setExpandedId] = useState<string | null>(null);

  const filtered = filterAndSortWorkflows(
    WORKFLOW_TEMPLATES,
    category,
    query,
    sortMode,
  );

  return (
    <SectionCard
      id="wf-heading"
      title="Workflows"
      description="Proven, citation-backed tax processes across 1040, 1065, 1120-S, and IRS notices — 100% free and local."
      badge={<span className="badge">{filtered.length} templates</span>}
    >
      <div className="wf-toolbar">
        <input
          type="search"
          className="wf-search"
          placeholder="Search workflows (e.g. 1065, S-Corp, mileage)…"
          value={query}
          onChange={(event) => {
            setQuery(event.target.value);
          }}
        />
        <select
          aria-label="Filter workflow category"
          className="select-sm"
          value={category}
          onChange={(event) => {
            const next = WORKFLOW_CATEGORIES.find(
              (item) => item === event.target.value,
            );
            if (next !== undefined) {
              setCategory(next);
            }
          }}
        >
          {WORKFLOW_CATEGORIES.map((item) => (
            <option key={item} value={item}>
              Category: {item}
            </option>
          ))}
        </select>
        <select
          aria-label="Sort workflows"
          className="select-sm"
          value={sortMode}
          onChange={(event) => {
            setSortMode(event.target.value === "steps" ? "steps" : "alpha");
          }}
        >
          <option value="alpha">Sort: A–Z</option>
          <option value="steps">Sort: Most steps</option>
        </select>
      </div>

      <div className="stack-sm">
        {filtered.map((template) => {
          const isOpen = expandedId === template.id;
          return (
            <WorkflowTemplateCard
              key={template.id}
              template={template}
              expanded={isOpen}
              onToggleExpand={() => {
                setExpandedId(isOpen ? null : template.id);
              }}
              onStart={() => {
                onStartWorkflow(template.id);
              }}
            />
          );
        })}
      </div>
    </SectionCard>
  );
}
