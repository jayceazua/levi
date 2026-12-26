import type { ChangeEvent, ReactElement, SyntheticEvent } from "react";

import { RESEARCH_QUICK_PROMPTS } from "../data/researchCatalog";
import { useTaxResearch } from "../hooks/useTaxResearch";
import type { FilingStatus } from "../types/levi";
import { ResearchAnswerCard } from "./ResearchAnswerCard";

export interface TaxResearchPanelProps {
  readonly taxYear: number;
  readonly workspaceRoot: string | null;
  readonly filingStatus: FilingStatus;
  readonly domicileState: string;
  readonly priorYearResidenceState: string;
}

/** Interactive Cited Tax Research Q&A grounded in year-scoped IRC provisions and local rules. */
export function TaxResearchPanel({
  taxYear,
  workspaceRoot,
  filingStatus,
  domicileState,
  priorYearResidenceState,
}: TaxResearchPanelProps): ReactElement {
  const research = useTaxResearch({
    taxYear,
    workspaceRoot,
    filingStatus,
    domicileState,
    priorYearResidenceState,
  });

  const handleSubmit = (event: SyntheticEvent<HTMLFormElement>): void => {
    event.preventDefault();
    void research.submitQuestion();
  };

  const handleQuestionChange = (event: ChangeEvent<HTMLInputElement>): void => {
    research.setQuestion(event.target.value);
  };

  const handleProfitChange = (event: ChangeEvent<HTMLInputElement>): void => {
    research.setScheduleCProfit(event.target.value);
  };

  const handleSaveToggle = (event: ChangeEvent<HTMLInputElement>): void => {
    research.setSaveToVault(event.target.checked);
  };

  return (
    <section
      className="card stack-md"
      aria-labelledby="cited-tax-research-heading"
    >
      <div>
        <h2 id="cited-tax-research-heading">
          Cited Tax Research Q&amp;A (TY {String(taxYear)})
        </h2>
        <p className="muted">
          Ask a federal tax question and get a primary-authority cited answer
          grounded in {String(taxYear)} IRS rules. Personal identifiers are
          redacted automatically and zero bytes leave your device.
        </p>
      </div>

      <form className="research-form" onSubmit={handleSubmit}>
        <label className="research-input-wrap">
          <span className="muted">Tax question</span>
          <input
            type="text"
            className="text-input"
            value={research.question}
            onChange={handleQuestionChange}
            placeholder="e.g., How does IRC §199A QBI apply to my Schedule C profit?"
            aria-label="Tax research question"
          />
        </label>

        <label className="research-profit-wrap">
          <span className="muted">Schedule C net ($)</span>
          <input
            type="text"
            className="text-input"
            value={research.scheduleCProfit}
            onChange={handleProfitChange}
            aria-label="Schedule C net profit estimate"
          />
        </label>

        <button type="submit" className="btn-primary" disabled={research.busy}>
          {research.busy ? "Verifying Citations…" : "Ask Cited Research"}
        </button>
      </form>

      <div className="research-controls-row">
        <div className="pills" aria-label="Suggested tax research questions">
          {RESEARCH_QUICK_PROMPTS.map((prompt) => (
            <button
              key={prompt}
              type="button"
              className="btn-secondary research-chip"
              disabled={research.busy}
              onClick={() => {
                void research.submitQuestion(prompt);
              }}
            >
              {prompt}
            </button>
          ))}
        </div>

        {workspaceRoot !== null && (
          <label className="research-save-toggle">
            <input
              type="checkbox"
              checked={research.saveToVault}
              onChange={handleSaveToggle}
            />
            <span className="muted">Save verified memo to Tax RSI notes</span>
          </label>
        )}
      </div>

      {research.errorMessage !== null && (
        <p className="status-warn" role="alert">
          {research.errorMessage}
        </p>
      )}

      {research.answers.length > 0 && (
        <div className="stack-sm">
          {research.answers.map((answer, index) => (
            <ResearchAnswerCard
              key={`${answer.answer_id}-${String(index)}`}
              answer={answer}
            />
          ))}
        </div>
      )}
    </section>
  );
}
