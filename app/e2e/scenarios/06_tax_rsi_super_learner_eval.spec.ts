import { expect, test } from "@playwright/test";

import { installMockTauriDesktop } from "../mocks/mockTauriBridge";

test("Scenario 6: Tax RSI Intel guards empty vaults, learns from real imported ledger rows, blocks mixed retailers, and rolls back cleanly", async ({
  page,
}) => {
  const consoleErrors: string[] = [];
  page.on("console", (msg) => {
    if (msg.type() === "error") {
      consoleErrors.push(msg.text());
    }
  });

  await installMockTauriDesktop(page, {
    initialWorkspaceRoot: "/Users/e2e/LeviTaxVault",
    initialVaultYears: [2025],
  });

  // 1. Verify Tax RSI Intel refuses to write fake sample vendors when no ledger rows are imported.
  await page.goto("/#/knowledge");
  await expect(
    page.getByRole("heading", { name: "Tax RSI Intel", level: 2 }),
  ).toBeVisible();
  await expect(page.getByText("No learning checks run yet")).toBeVisible();
  await page.getByRole("button", { name: "Run Learning Check" }).click();
  await expect(page.getByRole("status")).toContainText(
    "Import bank statements or Excel books in Books first",
  );

  // 2. Import real CSV transactions in Account Ledger via SPA nav, then run Tax RSI Intel on real data.
  await page.getByRole("button", { name: "Books", exact: true }).click();
  await page
    .getByRole("button", { name: "Account Ledger", exact: true })
    .click();
  await page.getByLabel("Beginning balance").fill("1000.00");
  await page.getByLabel("Statement ending balance").fill("840.00");
  await page.locator('input[type="file"]').setInputFiles({
    name: "2025_business_checking.csv",
    mimeType: "text/csv",
    buffer: Buffer.from(
      [
        "Date,Description,Amount",
        "2025-02-01,VERCEL *PRO #4812,-40.00",
        "2025-03-01,VERCEL INC,-40.00",
        "2025-04-01,AMAZON MKTPL #9921,-40.00",
        "2025-05-01,AMAZON MKTPL #9988,-40.00",
      ].join("\n"),
      "utf-8",
    ),
  });
  await page.getByRole("button", { name: "Ingest & Reconcile" }).click();
  await expect(page.getByText("4 live rows ingested")).toBeVisible();

  await page
    .locator(".sidebar")
    .getByRole("button", { name: "Review" })
    .click();
  await page
    .getByRole("button", { name: "Tax RSI Intel", exact: true })
    .click();
  await page.getByRole("button", { name: "Run Learning Check" }).click();

  await expect(page.getByRole("status")).toContainText("2 promoted, 1 blocked");
  await expect(
    page.getByText("Combined Accuracy", { exact: true }),
  ).toBeVisible();
  await expect(page.getByText("100.0%").first()).toBeVisible();
  await expect(page.getByText("+2.7%", { exact: true })).toBeVisible();
  await expect(
    page.getByText("Auto ≥72% / Ask <30%", { exact: true }),
  ).toBeVisible();
  await expect(
    page.getByText("Saved vendor rule: vercel -> Sch C · Hosting"),
  ).toBeVisible();
  await expect(
    page.getByText("Blocked by mixed-retailer / P2P safety guard"),
  ).toBeVisible();

  await page.getByRole("button", { name: "Undo Last Update" }).click();
  await expect(page.getByRole("status")).toContainText("Undid 1 promoted rule");

  const overflowPx = await page.evaluate(
    () => document.documentElement.scrollWidth - window.innerWidth,
  );
  expect(overflowPx).toBeLessThanOrEqual(0);
  expect(consoleErrors).toEqual([]);
});
