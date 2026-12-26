import { open } from "@tauri-apps/plugin-dialog";

import { isTauriRuntime } from "./ipc";
import { getLocalSnapshot } from "./localSnapshot";

export const DESKTOP_DEFAULT_TAX_YEAR = 2025;
export const DEMO_DEFAULT_TAX_YEAR = 2024;

/**
 * Returns true only during private local dev when a gitignored localSnapshot.json is present.
 * Both the public web workspace (VITE_PUBLIC_DEMO=true) and the desktop app boot 100% clean-slate with zero mock data.
 */
export function isSamplePreviewMode(): boolean {
  return !isTauriRuntime() && getLocalSnapshot() !== null;
}

/** Opens the native OS folder chooser on desktop; returns null in browser preview. */
export async function pickLocalDirectory(
  title: string,
): Promise<string | null> {
  if (!isTauriRuntime()) {
    return null;
  }
  const selection = await open({
    title,
    directory: true,
    multiple: false,
  });
  return typeof selection === "string" ? selection : null;
}

/** Opens the native OS multi-file chooser on desktop; returns empty list in browser preview. */
export async function pickLocalFiles(
  title: string,
  extensions: readonly string[],
): Promise<readonly string[]> {
  if (!isTauriRuntime()) {
    return [];
  }
  const selection = await open({
    title,
    directory: false,
    multiple: true,
    filters: [
      { name: "Tax & Financial Documents", extensions: [...extensions] },
    ],
  });
  if (typeof selection === "string") {
    return [selection];
  }
  return Array.isArray(selection) ? selection : [];
}
