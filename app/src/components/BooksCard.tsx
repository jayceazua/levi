import { type ReactElement, useEffect, useRef, useState } from "react";

import {
  type BookFilter,
  type OwnerFilter,
  filterBookRows,
  summarizeBooks,
} from "../lib/books";
import { resolveBooksViewState } from "../lib/booksViewState";
import { isSamplePreviewMode } from "../lib/runtimeMode";
import type { BookRow, IngestReport } from "../types/levi";
import { BookRowProofPanel } from "./BookRowProofPanel";
import { BooksFilterToolbar } from "./BooksFilterToolbar";
import { BooksSummaryStats } from "./BooksSummaryStats";
import { BooksTable } from "./BooksTable";
import { SectionCard } from "./SectionCard";
import { StepNavFooter } from "./StepNavFooter";

export interface BooksCardProps {
  readonly taxYear: number;
  readonly ingestReport?: IngestReport | null | undefined;
  readonly onBack: () => void;
  readonly onNext: () => void;
}

/** Year-scoped bookkeeping hub pairing raw statement PDFs with categorized rows. */
export function BooksCard({
  taxYear,
  ingestReport = null,
  onBack,
  onNext,
}: BooksCardProps): ReactElement {
  const [owner, setOwner] = useState<OwnerFilter>("combined");
  const [filter, setFilter] = useState<BookFilter>("all");
  const [query, setQuery] = useState("");
  const [selectedProofRow, setSelectedProofRow] = useState<BookRow | null>(
    null,
  );
  const proofPanelRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (selectedProofRow !== null) {
      proofPanelRef.current?.scrollIntoView({
        behavior: "smooth",
        block: "nearest",
      });
    }
  }, [selectedProofRow]);

  const viewState = resolveBooksViewState(
    taxYear,
    ingestReport,
    isSamplePreviewMode(),
  );
  const visibleRows = filterBookRows(viewState.rows, owner, filter, query);
  const summary = summarizeBooks(visibleRows);

  return (
    <SectionCard
      id="books-heading"
      title={viewState.cardTitle}
      description={`Every categorized row traces back to its exact statement file and page. Pattern: ${viewState.statementPattern}.`}
      badge={<span className="badge">{viewState.badgeLabel}</span>}
    >
      <BooksSummaryStats summary={summary} />

      <BooksFilterToolbar
        query={query}
        owner={owner}
        filter={filter}
        onQueryChange={setQuery}
        onOwnerChange={setOwner}
        onFilterChange={setFilter}
      />

      {viewState.rows.length === 0 ? (
        <div className="empty-state-box">
          <strong>No {taxYear} statements or books imported yet</strong>
          <p className="muted">
            Import bank CSV/OFX files in Account Ledger or upload prior-year
            statements and Excel books in Year Vault to populate your verified
            ledger.
          </p>
        </div>
      ) : (
        <BooksTable
          rows={visibleRows}
          selectedRowId={selectedProofRow?.id}
          onSelectRow={(row) => {
            setSelectedProofRow((current) =>
              current?.id === row.id ? null : row,
            );
          }}
        />
      )}

      {selectedProofRow !== null && (
        <div ref={proofPanelRef}>
          <BookRowProofPanel
            row={selectedProofRow}
            onClose={() => {
              setSelectedProofRow(null);
            }}
          />
        </div>
      )}

      <StepNavFooter
        backLabel="← Back to Year Vault"
        nextLabel="View Tax Forms →"
        onBack={onBack}
        onNext={onNext}
      />
    </SectionCard>
  );
}
