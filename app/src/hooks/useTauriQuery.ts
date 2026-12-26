import { type DependencyList, useEffect, useState } from "react";

import { isTauriRuntime } from "../lib/ipc";

export interface TauriQueryOptions<ResultType> {
  readonly enabled: boolean;
  readonly query: () => Promise<ResultType>;
  readonly fallback: ResultType;
  readonly dependencies: DependencyList;
}

export interface TauriQueryState<ResultType> {
  readonly data: ResultType;
  readonly isLive: boolean;
}

/**
 * Runs a typed async Tauri IPC query when running inside the desktop shell,
 * cancelling stale responses cleanly and falling back safely in browser mode.
 */
export function useTauriQuery<ResultType>({
  enabled,
  query,
  fallback,
  dependencies,
}: TauriQueryOptions<ResultType>): TauriQueryState<ResultType> {
  const shouldQuery = enabled && isTauriRuntime();
  const [liveResult, setLiveResult] = useState<ResultType | null>(null);

  useEffect(() => {
    if (!shouldQuery) {
      return;
    }
    let cancelled = false;
    void query()
      .then((response) => {
        if (!cancelled) {
          setLiveResult(response);
        }
      })
      .catch(() => {
        if (!cancelled) {
          setLiveResult(null);
        }
      });
    return () => {
      cancelled = true;
    };
    // Dependencies are explicitly supplied by the caller for each IPC query.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [shouldQuery, ...dependencies]);

  if (shouldQuery && liveResult !== null) {
    return { data: liveResult, isLive: true };
  }
  return { data: fallback, isLive: false };
}
