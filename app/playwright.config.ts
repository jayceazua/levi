import { existsSync } from "node:fs";
import { defineConfig, devices } from "@playwright/test";

const SYSTEM_CHROME = "/usr/bin/google-chrome";
const useSystemChrome =
  process.env["CI"] === undefined && existsSync(SYSTEM_CHROME);

export default defineConfig({
  testDir: "./e2e/scenarios",
  fullyParallel: false,
  forbidOnly: Boolean(process.env["CI"]),
  retries: process.env["CI"] ? 1 : 0,
  workers: 1,
  timeout: 45_000,
  outputDir: "./e2e-results/artifacts",
  reporter: [["list"], ["./e2e/reporters/evalScorecardReporter.ts"]],
  use: {
    baseURL: "http://127.0.0.1:4173",
    trace: "on-first-retry",
    screenshot: "only-on-failure",
    ...(useSystemChrome
      ? { launchOptions: { executablePath: SYSTEM_CHROME } }
      : {}),
  },
  projects: [
    {
      name: "desktop-chromium",
      use: {
        ...devices["Desktop Chrome"],
        viewport: { width: 1440, height: 900 },
      },
    },
  ],
  webServer: {
    command: "pnpm preview --host 127.0.0.1 --port 4173 --strictPort",
    url: "http://127.0.0.1:4173",
    reuseExistingServer: !process.env["CI"],
    timeout: 30_000,
  },
});
