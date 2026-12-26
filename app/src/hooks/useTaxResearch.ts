import { useState } from "react";

import { formatErrorMessage } from "../lib/errors";
import { isTauriRuntime, runTaxResearchIpc } from "../lib/ipc";
import { evaluateBrowserTaxResearch } from "../lib/researchFallback";
import type {
  FilingStatus,
  TaxResearchAnswer,
  TaxResearchRequest,
} from "../types/levi";

export interface UseTaxResearchOptions {
  readonly taxYear: number;
  readonly workspaceRoot: string | null;
  readonly filingStatus: FilingStatus;
  readonly domicileState: string;
  readonly priorYearResidenceState: string;
}

export interface UseTaxResearchState {
  readonly question: string;
  readonly scheduleCProfit: string;
  readonly saveToVault: boolean;
  readonly busy: boolean;
  readonly errorMessage: string | null;
  readonly answers: readonly TaxResearchAnswer[];
  readonly setQuestion: (value: string) => void;
  readonly setScheduleCProfit: (value: string) => void;
  readonly setSaveToVault: (value: boolean) => void;
  readonly submitQuestion: (overridePrompt?: string) => Promise<void>;
}

/** Manages Cited Tax Research Q&A execution across desktop IPC and browser preview mode. */
export function useTaxResearch({
  taxYear,
  workspaceRoot,
  filingStatus,
  domicileState,
  priorYearResidenceState,
}: UseTaxResearchOptions): UseTaxResearchState {
  const [question, setQuestion] = useState("");
  const [scheduleCProfit, setScheduleCProfit] = useState("100000");
  const [saveToVault, setSaveToVault] = useState(true);
  const [busy, setBusy] = useState(false);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);
  const [answers, setAnswers] = useState<readonly TaxResearchAnswer[]>([]);

  const submitQuestion = async (overridePrompt?: string): Promise<void> => {
    const promptText = (overridePrompt ?? question).trim();
    if (promptText.length === 0) {
      setErrorMessage("Enter a tax research question to cite IRS authorities.");
      return;
    }
    setBusy(true);
    setErrorMessage(null);
    if (overridePrompt !== undefined) {
      setQuestion(overridePrompt);
    }

    const cleanedProfit = scheduleCProfit.replaceAll(",", "").trim();
    const request: TaxResearchRequest = {
      tax_year: taxYear,
      question: promptText,
      filing_status: filingStatus,
      schedule_c_net_profit: cleanedProfit.length > 0 ? cleanedProfit : null,
      w2_wages: null,
      domicile_state: domicileState.length > 0 ? domicileState : null,
      prior_year_residence_state:
        priorYearResidenceState.length > 0 ? priorYearResidenceState : null,
      save_to_knowledge_vault: saveToVault && workspaceRoot !== null,
    };

    try {
      const answer = isTauriRuntime()
        ? await runTaxResearchIpc(workspaceRoot, request)
        : evaluateBrowserTaxResearch(request);
      setAnswers((previous) => [answer, ...previous]);
    } catch (error: unknown) {
      setErrorMessage(`Research check failed: ${formatErrorMessage(error)}`);
    } finally {
      setBusy(false);
    }
  };

  return {
    question,
    scheduleCProfit,
    saveToVault,
    busy,
    errorMessage,
    answers,
    setQuestion,
    setScheduleCProfit,
    setSaveToVault,
    submitQuestion,
  };
}
