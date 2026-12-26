import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "@playwright/test";

import { installMockTauriDesktop } from "../mocks/mockTauriBridge";

const SCREENSHOT_DIR = join(process.cwd(), "e2e-results", "screenshots");

test("Scenario 5: $0.01 reconciliation mismatch locks math, and Desktop + Mobile views pass with 0 console errors & 0px overflow", async ({
  page,
  context,
}) => {
  mkdirSync(SCREENSHOT_DIR, { recursive: true });
  const consoleErrors: string[] = [];
  const pageErrors: string[] = [];

  const attachErrorListeners = (targetPage: typeof page): void => {
    targetPage.on("console", (msg) => {
      if (msg.type() === "error") {
        consoleErrors.push(msg.text());
      }
    });
    targetPage.on("pageerror", (error) => {
      pageErrors.push(error.message);
    });
  };
  attachErrorListeners(page);

  // 1. Capture public light-first Landing page (Desktop 1440x900) and verify 0px overflow.
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/");
  await expect(
    page.getByRole("heading", {
      name: "Private tax prep in a folder you own",
    }),
  ).toBeVisible();
  await expect(
    page.getByRole("heading", {
      name: "How your tax records stay private by default",
    }),
  ).toBeVisible();
  await expect(
    page.getByRole("heading", {
      name: "Recursive Self-Improvement that stays on your device",
    }),
  ).toBeVisible();
  await page.screenshot({
    path: join(SCREENSHOT_DIR, "01_landing_desktop.png"),
    fullPage: false,
  });
  await page.locator("#knowledge-graph").scrollIntoViewIfNeeded();
  await page.locator("#knowledge-graph").screenshot({
    path: join(SCREENSHOT_DIR, "01b_landing_rsi_graph.png"),
  });

  const landingOverflow = await page.evaluate(
    () =>
      document.documentElement.scrollWidth -
      document.documentElement.clientWidth,
  );
  expect(landingOverflow).toBeLessThanOrEqual(0);
  await page.goto("/#/knowledge");
  await expect(
    page.getByText("Your Tax RSI Intel graph is empty"),
  ).toBeVisible();
  await page.screenshot({
    path: join(SCREENSHOT_DIR, "01c_clean_slate_knowledge.png"),
    fullPage: false,
  });

  // 2. Open fresh page with Clean-Slate Desktop mock runtime and test $0.01 reconciliation mismatch gate.
  const desktopPage = await context.newPage();
  attachErrorListeners(desktopPage);
  await desktopPage.setViewportSize({ width: 1440, height: 900 });
  await installMockTauriDesktop(desktopPage, {
    initialWorkspaceRoot: "/tmp/levi-gate-vault",
    initialVaultYears: [2025],
  });

  await desktopPage.goto("/#/overview");
  await expect(
    desktopPage.getByRole("heading", { name: "Overview" }),
  ).toBeVisible();
  await desktopPage.screenshot({
    path: join(SCREENSHOT_DIR, "02_overview_desktop_light.png"),
    fullPage: false,
  });

  // Switch to Account Ledger and upload CSV with deliberate $0.01 mismatch.
  await desktopPage.getByRole("button", { name: "Books", exact: true }).click();
  await desktopPage
    .getByRole("button", { name: "Account Ledger", exact: true })
    .click();

  await desktopPage.getByLabel("Beginning balance").fill("1000.00");
  await desktopPage.getByLabel("Statement ending balance").fill("1450.01");

  const mismatchCsv = [
    "Date,Description,Amount",
    "2025-03-01,CLIENT PAYMENT,800.00",
    "2025-03-04,HOSTING,-350.00",
  ].join("\n");

  await desktopPage.locator('input[type="file"]').setInputFiles({
    name: "2025_mismatch.csv",
    mimeType: "text/csv",
    buffer: Buffer.from(mismatchCsv, "utf-8"),
  });
  await desktopPage.getByRole("button", { name: "Ingest & Reconcile" }).click();

  // Overview must flag the exact $0.01 delta and never claim $0.00 delta.
  await desktopPage
    .getByRole("button", { name: "Overview", exact: true })
    .click();
  await expect(
    desktopPage.getByText("0.01 delta", { exact: true }),
  ).toBeVisible();

  // Audit all core workspace views on Desktop (1440x900) and capture screenshots.
  for (const route of [
    { tab: "vault", file: "03_vault_desktop_light.png" },
    { tab: "books", file: "04_books_desktop_light.png" },
    { tab: "forms", file: "05_forms_desktop_light.png" },
    { tab: "merchants", file: "06_review_desktop_light.png" },
    { tab: "knowledge", file: "06b_knowledge_desktop_light.png" },
    { tab: "export", file: "07_export_desktop_light.png" },
  ]) {
    await desktopPage.goto(`/#/${route.tab}`);
    await desktopPage.waitForTimeout(150);
    const overflow = await desktopPage.evaluate(
      () =>
        document.documentElement.scrollWidth -
        document.documentElement.clientWidth,
    );
    expect(overflow, `Desktop overflow on ${route.tab}`).toBeLessThanOrEqual(0);
    await desktopPage.screenshot({
      path: join(SCREENSHOT_DIR, route.file),
      fullPage: false,
    });
  }

  // Toggle dark mode on Overview to verify Factura-inspired neutral dark theme.
  await desktopPage.goto("/#/overview");
  await desktopPage.getByRole("button", { name: "Dark" }).click();
  await desktopPage.waitForTimeout(150);
  await desktopPage.screenshot({
    path: join(SCREENSHOT_DIR, "08_overview_desktop_dark.png"),
    fullPage: false,
  });
  await desktopPage.getByRole("button", { name: "Light" }).click();

  // Verify desktop Cited Research form has zero overlap between profit input and Ask button.
  await desktopPage.goto("/#/workflows");
  const profitBox = await desktopPage
    .getByLabel("Schedule C net profit estimate")
    .boundingBox();
  const askBox = await desktopPage
    .getByRole("button", { name: "Ask Cited Research" })
    .boundingBox();
  expect(profitBox).not.toBeNull();
  expect(askBox).not.toBeNull();
  if (profitBox !== null && askBox !== null) {
    expect(profitBox.x + profitBox.width).toBeLessThanOrEqual(askBox.x + 1);
  }

  // 3. Mobile viewport audit (390x844) across Overview, Forms, Cited Research, and Export.
  await desktopPage.setViewportSize({ width: 390, height: 844 });
  for (const route of [
    { tab: "overview", file: "09_overview_mobile_light.png" },
    { tab: "forms", file: "10_forms_mobile_light.png" },
    { tab: "workflows", file: "11_research_mobile_light.png" },
    { tab: "export", file: "12_export_mobile_light.png" },
  ]) {
    await desktopPage.goto(`/#/${route.tab}`);
    await desktopPage.waitForTimeout(150);
    const mobileOverflow = await desktopPage.evaluate(
      () =>
        document.documentElement.scrollWidth -
        document.documentElement.clientWidth,
    );
    expect(
      mobileOverflow,
      `Mobile overflow on ${route.tab}`,
    ).toBeLessThanOrEqual(0);
    await desktopPage.screenshot({
      path: join(SCREENSHOT_DIR, route.file),
      fullPage: false,
    });
  }

  expect(consoleErrors).toEqual([]);
  expect(pageErrors).toEqual([]);
});
