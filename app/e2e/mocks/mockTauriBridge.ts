import type { Page } from "@playwright/test";

import { MockDesktopBackend, type MockDesktopSeed } from "./mockDesktopBackend";

export type { MockDesktopSeed };
export { MockDesktopBackend };

interface MockBridgeWindow extends Window {
  __leviMockInvoke?: (
    command: string,
    args?: Record<string, unknown>,
  ) => Promise<unknown>;
  __TAURI_INTERNALS__?: {
    invoke: (
      command: string,
      args?: Record<string, unknown>,
    ) => Promise<unknown>;
    convertFileSrc: (filePath: string) => string;
  };
}

/**
 * Installs a thin `window.__TAURI_INTERNALS__` bridge forwarding every desktop IPC call
 * into a strongly typed Node-side `MockDesktopBackend` instance.
 */
export async function installMockTauriDesktop(
  page: Page,
  seed: MockDesktopSeed = {},
): Promise<MockDesktopBackend> {
  const backend = new MockDesktopBackend(seed);

  await page.exposeFunction(
    "__leviMockInvoke",
    (command: string, args: Record<string, unknown> = {}): unknown =>
      backend.invoke(command, args),
  );

  await page.addInitScript((initialRoot: string | null) => {
    if (initialRoot !== null) {
      window.localStorage.setItem("levi.workspaceRoot", initialRoot);
    }
    const bridgeWindow = window as MockBridgeWindow;
    bridgeWindow.__TAURI_INTERNALS__ = {
      invoke: (
        command: string,
        args: Record<string, unknown> = {},
      ): Promise<unknown> => {
        if (!bridgeWindow.__leviMockInvoke) {
          return Promise.reject(new Error("Mock IPC bridge not installed"));
        }
        return bridgeWindow.__leviMockInvoke(command, args);
      },
      convertFileSrc: (filePath: string): string => filePath,
    };
  }, seed.initialWorkspaceRoot ?? null);

  return backend;
}
