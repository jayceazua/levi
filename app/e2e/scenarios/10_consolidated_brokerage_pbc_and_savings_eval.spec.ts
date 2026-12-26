import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "@playwright/test";

const SCREENSHOT_DIR = join(process.cwd(), "e2e-results", "screenshots");

test("Scenario 10: Refreshed landing savings estimator, Overview PBC checklist, and single-file Consolidated 1099 multi-line extraction", async ({
  page,
}) => {
  mkdirSync(SCREENSHOT_DIR, { recursive: true });
  const consoleErrors: string[] = [];
  page.on("console", (msg) => {
    if (msg.type() === "error") {
      consoleErrors.push(msg.text());
    }
  });

  // 1. Verify refreshed Landing Page First-Pass Prep tab & Annual Savings Estimator.
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/");
  await expect(
    page.getByRole("tab", { name: "First-Pass Prep" }),
  ).toHaveAttribute("aria-selected", "true");
  await expect(
    page.getByText("Drop a messy pile. Get a sourced Form 1040"),
  ).toBeVisible();

  const savingsSection = page.locator("#savings-estimator");
  await savingsSection.scrollIntoViewIfNeeded();
  await expect(page.getByTestId("savings-annual-total")).toHaveText("$640/yr");
  await page
    .getByRole("button", { name: "S-Corp (1120-S) or Partnership" })
    .click();
  await expect(page.getByTestId("savings-annual-total")).toHaveText(
    "$1,490/yr",
  );
  await savingsSection.screenshot({
    path: join(SCREENSHOT_DIR, "10a_landing_savings.png"),
  });

  // Verify mobile responsiveness (390px) with 0px horizontal overflow.
  await page.setViewportSize({ width: 390, height: 844 });
  await savingsSection.scrollIntoViewIfNeeded();
  const mobileOverflow = await page.evaluate(
    () =>
      document.documentElement.scrollWidth -
      document.documentElement.clientWidth,
  );
  expect(mobileOverflow).toBeLessThanOrEqual(0);
  await savingsSection.screenshot({
    path: join(SCREENSHOT_DIR, "10d_landing_savings_mobile.png"),
  });

  // 2. Verify self-hosted desktop downloads, clean zero-slop footer, and Local MCP tab with 6 tools.
  await page.setViewportSize({ width: 1440, height: 900 });
  const downloadSection = page.locator("#download");
  await expect(
    downloadSection.getByRole("link", { name: "Download Apple Silicon" }),
  ).toHaveAttribute("href", "/downloads/Levi-macOS-Apple-Silicon.dmg");
  await expect(
    downloadSection.getByRole("link", { name: "Download Installer (.exe)" }),
  ).toHaveAttribute("href", "/downloads/Levi-Windows-Setup.exe");
  await expect(
    downloadSection.getByRole("link", { name: "Download Package (.deb)" }),
  ).toHaveAttribute("href", "/downloads/Levi-Linux-amd64.deb");
  const footer = page.locator("footer.landing-footer");
  await expect(footer).toContainText("Not tax or legal advice.");
  await expect(footer).not.toContainText("Not affiliated with");
  await page.getByRole("tab", { name: "Local MCP" }).click();
  await expect(page.getByText("Local MCP Server (6 Tools)")).toBeVisible();
  await page.getByRole("button", { name: "View Local MCP Setup" }).click();
  await expect(
    page.getByText("Local MCP Server (Claude, Cursor & AI tools)"),
  ).toBeVisible();
  await expect(
    page.getByText("Encrypted Tax ID Vault (_levi/pii_vault.enc)"),
  ).toBeVisible();

  // 3. Verify Overview starts 100% clean-slate empty (zero mock data), then updates live from real browser CSV upload.
  await page.goto("/#/overview");
  const pbcCard = page.getByRole("region", {
    name: "Missing documents and pending decisions",
  });
  await expect(pbcCard).toBeVisible();
  await expect(page.getByText("No statements", { exact: true })).toBeVisible();
  await expect(page.getByText("No open review flags")).toBeVisible();
  await pbcCard.screenshot({
    path: join(SCREENSHOT_DIR, "10b_overview_pbc.png"),
  });

  // Upload a real CSV statement locally in browser Account Ledger (0 bytes uploaded).
  await page.goto("/#/workspace");
  await page.getByLabel("Beginning balance").fill("1000.00");
  await page.getByLabel("Statement ending balance").fill("2500.00");
  const realCsv = [
    "Date,Description,Amount",
    "2025-02-10,CLIENT CONSULTING RETAINER,1800.00",
    "2025-02-14,CLOUD INFRASTRUCTURE,-300.00",
  ].join("\n");
  await page.locator('input[type="file"]').setInputFiles({
    name: "2025_checking.csv",
    mimeType: "text/csv",
    buffer: Buffer.from(realCsv, "utf-8"),
  });
  await page.getByRole("button", { name: "Ingest & Reconcile" }).click();
  await expect(page.getByText("0.00").first()).toBeVisible();
  await page.getByRole("button", { name: "Compute Schedule L" }).click();
  await expect(page.getByText("$1,500.00").first()).toBeVisible();

  await page.goto("/#/overview");
  await expect(page.getByText("$0.00 delta", { exact: true })).toBeVisible();

  // 4. Verify Export Reviewed status persists when navigating away and returning.
  await page.goto("/#/export");
  await page.getByRole("button", { name: "Mark Reviewed" }).click();
  await expect(page.getByText("Status: Reviewed")).toBeVisible();
  await page.getByRole("button", { name: "Compare Prior Year" }).click();
  await page.goto("/#/export");
  await expect(page.getByText("Status: Reviewed")).toBeVisible();

  // 5. Drop ONE Consolidated Brokerage 1099 file into Forms, assert Lines 2b, 3b, 7, 9 AND Schedule C tab intact.
  await page.goto("/#/forms");
  const consolidatedText = [
    "Consolidated 1099 Tax Statement 2025",
    "Broker: Charles Schwab",
    "1099-INT Taxable interest: $410.00",
    "1099-DIV Ordinary dividends: $2,410.00",
    "Box 1b Qualified dividends: $1,950.00",
    "1099-B Net capital gain: $3,250.00",
  ].join("\n");

  await page.locator('input[type="file"]').setInputFiles({
    name: "Schwab_Consolidated_1099_2025.txt",
    mimeType: "text/plain",
    buffer: Buffer.from(consolidatedText, "utf-8"),
  });

  await expect(page.getByText("✓ 1 file organized")).toBeVisible();
  await expect(page.getByRole("tab", { name: "Schedule C" })).toBeVisible();
  const formRegion = page.getByRole("region", {
    name: "U.S. Individual Income Tax Return",
  });
  await expect(formRegion.getByText("1099-INT · Charles Schwab")).toBeVisible();
  await expect(formRegion.getByText("$410.00")).toBeVisible();
  await expect(formRegion.getByText("1099-DIV · Charles Schwab")).toBeVisible();
  await expect(formRegion.getByText("$2,410.00")).toBeVisible();
  await expect(formRegion.getByText("1099-B · Charles Schwab")).toBeVisible();
  await expect(formRegion.getByText("$3,250.00")).toBeVisible();
  await expect(formRegion.getByText("$6,070.00")).toBeVisible();

  await formRegion.screenshot({
    path: join(SCREENSHOT_DIR, "10c_consolidated_1099_form.png"),
  });
  expect(consoleErrors).toEqual([]);
});
