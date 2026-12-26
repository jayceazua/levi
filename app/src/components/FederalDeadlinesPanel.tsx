import type { ReactElement } from "react";

import { useTauriQuery } from "../hooks/useTauriQuery";
import { getFederalDeadlines, mapDeadlineResponses } from "../lib/calculators";
import { getFederalDeadlinesIpc } from "../lib/ipc";

export interface FederalDeadlinesPanelProps {
  readonly taxYear: number;
}

/** Federal filing and estimated-tax deadlines table shifted under IRC §7503. */
export function FederalDeadlinesPanel({
  taxYear,
}: FederalDeadlinesPanelProps): ReactElement {
  const { data: deadlines, isLive } = useTauriQuery({
    enabled: true,
    fallback: getFederalDeadlines(taxYear),
    dependencies: [taxYear],
    query: async () => {
      const responses = await getFederalDeadlinesIpc(taxYear);
      return mapDeadlineResponses(responses);
    },
  });

  return (
    <div className="stack-sm">
      <div className="table-wrap">
        <table className="data-table">
          <thead>
            <tr>
              <th>Due Date (IRC §7503)</th>
              <th>Deadline</th>
              <th>IRS Forms</th>
            </tr>
          </thead>
          <tbody>
            {deadlines.map((deadline) => (
              <tr key={`${deadline.dueDate}-${deadline.label}`}>
                <td className="mono-sm">{deadline.dueDate}</td>
                <td>
                  <strong>{deadline.label}</strong>
                </td>
                <td>
                  <span className="pill">{deadline.formReference}</span>
                </td>
              </tr>
            ))}
          </tbody>
        </table>
      </div>
      <p className="muted">
        {isLive
          ? "Adjusted automatically for federal weekends and holidays."
          : "Local calendar · Adjusted for federal weekends and holidays."}
      </p>
    </div>
  );
}
