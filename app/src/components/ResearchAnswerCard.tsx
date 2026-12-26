import type { ReactElement } from "react";

import type { TaxResearchAnswer } from "../types/levi";
import { StatusPill } from "./StatusPill";

export interface ResearchAnswerCardProps {
  readonly answer: TaxResearchAnswer;
}

/** Renders a single verified, IRC-cited tax research memo with exact math and privacy status. */
export function ResearchAnswerCard({
  answer,
}: ResearchAnswerCardProps): ReactElement {
  return (
    <article
      className="research-answer-card"
      aria-label={`Cited research answer for tax year ${String(answer.tax_year)}`}
    >
      <div className="row-between">
        <strong>{answer.scrubbed_question}</strong>
        <div className="pills">
          <StatusPill
            tone={answer.verified ? "green" : "red"}
            label={answer.verified ? "Citations Verified" : "Unverified"}
          />
          <StatusPill tone="green" label={answer.privacy_mode_label} />
        </div>
      </div>

      <p className="research-summary">{answer.summary}</p>

      {answer.key_points.length > 0 && (
        <ul className="research-points">
          {answer.key_points.map((point) => (
            <li key={point}>{point}</li>
          ))}
        </ul>
      )}

      {answer.calculations.length > 0 && (
        <div className="research-calc-grid">
          {answer.calculations.map((line) => (
            <div key={line.label} className="research-calc-row">
              <div>
                <strong>{line.label}</strong>
                <span className="muted mono-sm">{line.formula}</span>
              </div>
              <strong className="research-calc-amount">{line.amount}</strong>
            </div>
          ))}
        </div>
      )}

      <div className="research-citations">
        {answer.citations.map((authority) => (
          <div key={authority.citation} className="research-citation-item">
            <div className="row-between">
              <strong className="research-citation-code">
                {authority.citation}
              </strong>
              <span className="mono-sm muted">{authority.title}</span>
            </div>
            <p className="muted">{authority.summary}</p>
          </div>
        ))}
      </div>

      {answer.warnings.length > 0 && (
        <div className="research-warnings">
          {answer.warnings.map((warning) => (
            <p key={warning} className="muted">
              {warning}
            </p>
          ))}
        </div>
      )}

      {answer.saved_note_path !== null && (
        <p className="mono-sm muted">
          Saved to your local Tax RSI knowledge notes.
        </p>
      )}
    </article>
  );
}
