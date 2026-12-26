import { DEMO_YEAR_VAULT } from "../data/yearVault";
import { scanVaultYears } from "../lib/ipc";
import { getLocalSnapshot } from "../lib/localSnapshot";
import type { LiveYearVaultRecord } from "../types/levi";
import { useTauriQuery } from "./useTauriQuery";

const EMPTY_VAULT_RECORDS: readonly LiveYearVaultRecord[] = [];
const LOCAL_SNAPSHOT = getLocalSnapshot();

export interface VaultYearsResult {
  readonly records: readonly LiveYearVaultRecord[];
  readonly years: readonly number[];
  readonly isLive: boolean;
}

/** Loads real tax-year directories on desktop or synced sample vault years in browser demo mode. */
export function useVaultYears(
  workspaceRoot: string,
  sampleMode: boolean,
  refreshTick: number,
  extraDemoYears: readonly number[] = [],
): VaultYearsResult {
  const trimmedRoot = workspaceRoot.trim();
  const { data: records, isLive } = useTauriQuery({
    enabled: !sampleMode && trimmedRoot.length > 0,
    fallback: EMPTY_VAULT_RECORDS,
    dependencies: [trimmedRoot, refreshTick],
    query: () => scanVaultYears(trimmedRoot),
  });

  if (sampleMode) {
    const baseYears = (LOCAL_SNAPSHOT?.yearVault ?? DEMO_YEAR_VAULT).map(
      (record) => record.year,
    );
    const mergedYears = Array.from(new Set([...baseYears, ...extraDemoYears]));
    mergedYears.sort((leftYear, rightYear) => rightYear - leftYear);
    return { records: EMPTY_VAULT_RECORDS, years: mergedYears, isLive: false };
  }

  const years = records
    .map((record) => record.year)
    .sort((leftYear, rightYear) => rightYear - leftYear);

  return { records, years, isLive };
}
