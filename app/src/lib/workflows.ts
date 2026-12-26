import type { WorkflowCategory, WorkflowTemplate } from "../types/levi";

export type WorkflowSortMode = "alpha" | "steps";

export const WORKFLOW_CATEGORIES: readonly ("All" | WorkflowCategory)[] = [
  "All",
  "Returns",
  "Entities",
  "Notices",
  "Planning",
];

/** Pure filter and sort helper for the declarative Workflows catalog. */
export function filterAndSortWorkflows(
  templates: readonly WorkflowTemplate[],
  category: "All" | WorkflowCategory,
  query: string,
  sortMode: WorkflowSortMode,
): WorkflowTemplate[] {
  const normalizedQuery = query.trim().toLowerCase();
  return templates
    .filter((template) => {
      const matchCat = category === "All" || template.category === category;
      const matchQuery =
        normalizedQuery.length === 0 ||
        template.title.toLowerCase().includes(normalizedQuery) ||
        template.description.toLowerCase().includes(normalizedQuery) ||
        template.forms.toLowerCase().includes(normalizedQuery);
      return matchCat && matchQuery;
    })
    .sort((left, right) =>
      sortMode === "alpha"
        ? left.title.localeCompare(right.title)
        : right.steps.length - left.steps.length,
    );
}
