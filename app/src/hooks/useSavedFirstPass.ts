import { useEffect, useState } from "react";

import { isTauriRuntime, loadFirstPassReturnIpc } from "../lib/ipc";
import type { FirstPassSummary } from "../types/firstPass";

/** Auto-hydrates persisted `03_working/first_pass_return.json` on desktop when root or year changes. */
export function useSavedFirstPass(
  workspaceRoot: string,
  taxYear: number,
): readonly [
  FirstPassSummary | null,
  (summary: FirstPassSummary | null) => void,
] {
  const [summary, setSummary] = useState<FirstPassSummary | null>(null);

  useEffect(() => {
    const trimmedRoot = workspaceRoot.trim();
    if (!isTauriRuntime() || trimmedRoot.length === 0) {
      return;
    }
    let cancelled = false;
    void loadFirstPassReturnIpc(trimmedRoot, taxYear)
      .then((saved) => {
        if (!cancelled) {
          setSummary(saved);
        }
      })
      .catch(() => undefined);
    return () => {
      cancelled = true;
    };
  }, [workspaceRoot, taxYear]);

  return [summary, setSummary];
}
