import { useMemo, useState } from "react";

import { INITIAL_REVIEW_FLAGS } from "../data/workflows";
import { INITIAL_DEMO_MERCHANTS } from "../data/workspace";
import {
  deriveLiveMerchants,
  deriveLiveReviewFlags,
} from "../lib/liveMerchantsAndFlags";
import { getLocalSnapshot } from "../lib/localSnapshot";
import type { FirstPassSummary } from "../types/firstPass";
import type {
  AuditTier,
  DemoMerchant,
  FlagSeverity,
  IngestReport,
  ReviewFlag,
} from "../types/levi";

const LOCAL_SNAPSHOT = getLocalSnapshot();

export interface MerchantAndFlagState {
  readonly merchants: readonly DemoMerchant[];
  readonly reviewFlags: readonly ReviewFlag[];
  readonly changeMerchantTier: (merchantId: number, tier: AuditTier) => void;
  readonly changeFlagSeverity: (flagId: string, severity: FlagSeverity) => void;
}

/** Manages review flags and grouped merchant tiers from live imports (or sample snapshot in preview mode). */
export function useMerchantAndFlagState(
  sampleMode: boolean,
  ingestReport: IngestReport | null = null,
  firstPassSummary: FirstPassSummary | null = null,
): MerchantAndFlagState {
  const [tierOverrides, setTierOverrides] = useState<
    Readonly<Record<number, AuditTier>>
  >({});
  const [severityOverrides, setSeverityOverrides] = useState<
    Readonly<Record<string, FlagSeverity>>
  >({});

  const baseMerchants = useMemo<readonly DemoMerchant[]>(() => {
    if (sampleMode) {
      return (LOCAL_SNAPSHOT?.merchants ?? INITIAL_DEMO_MERCHANTS).map(
        (merchant) => ({
          ...merchant,
        }),
      );
    }
    return deriveLiveMerchants(ingestReport);
  }, [sampleMode, ingestReport]);

  const merchants = useMemo<readonly DemoMerchant[]>(
    () =>
      baseMerchants.map((merchant) => ({
        ...merchant,
        tier: tierOverrides[merchant.id] ?? merchant.tier,
      })),
    [baseMerchants, tierOverrides],
  );

  const baseFlags = useMemo<readonly ReviewFlag[]>(() => {
    if (sampleMode) {
      return (LOCAL_SNAPSHOT?.reviewFlags ?? INITIAL_REVIEW_FLAGS).map(
        (flag) => ({
          ...flag,
        }),
      );
    }
    return deriveLiveReviewFlags(ingestReport, firstPassSummary, baseMerchants);
  }, [sampleMode, ingestReport, firstPassSummary, baseMerchants]);

  const reviewFlags = useMemo<readonly ReviewFlag[]>(
    () =>
      baseFlags.map((flag) => ({
        ...flag,
        severity: severityOverrides[flag.id] ?? flag.severity,
      })),
    [baseFlags, severityOverrides],
  );

  const changeMerchantTier = (merchantId: number, tier: AuditTier): void => {
    setTierOverrides((previous) => ({ ...previous, [merchantId]: tier }));
  };

  const changeFlagSeverity = (flagId: string, severity: FlagSeverity): void => {
    setSeverityOverrides((previous) => ({ ...previous, [flagId]: severity }));
  };

  return { merchants, reviewFlags, changeMerchantTier, changeFlagSeverity };
}
