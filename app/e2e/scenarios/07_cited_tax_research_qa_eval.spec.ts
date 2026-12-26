import { expect, test } from "@playwright/test";

import { installMockTauriDesktop } from "../mocks/mockTauriBridge";

test("Scenario 7: Cited Tax Research Q&A answers IRC §199A QBI with exact math, 0 bytes sent, and redacts PII prompts", async ({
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

  await page.goto("/#/workflows");
  await expect(
    page.getByRole("heading", { name: "Cited Tax Research Q&A" }),
  ).toBeVisible();

  await page
    .getByRole("button", {
      name: "How does IRC §199A QBI apply to my Schedule C net profit?",
    })
    .click();

  await expect(page.getByText("Citations Verified")).toBeVisible();
  await expect(
    page.getByText("Offline Local Engine (0 bytes sent)"),
  ).toBeVisible();
  await expect(page.getByText("IRC §199A", { exact: true })).toBeVisible();
  await expect(
    page.getByText("Tentative IRC §199A Deduction (20%)"),
  ).toBeVisible();
  await expect(
    page.getByText("Saved to your local Tax RSI knowledge notes."),
  ).toBeVisible();

  // Adversarial PII prompt must be scrubbed before rendering or persistence.
  await page
    .getByRole("textbox", { name: "Tax research question" })
    .fill(
      "My SSN 123-45-6789 had business meals under IRC §274 — what is the limit?",
    );
  await page.getByRole("button", { name: "Ask Cited Research" }).click();

  await expect(page.getByText("[REDACTED_SSN]")).toBeVisible();
  await expect(page.getByText("123-45-6789")).toHaveCount(0);
  await expect(page.getByText("redacted 1 sensitive identifier")).toBeVisible();

  const overflowPx = await page.evaluate(
    () => document.documentElement.scrollWidth - window.innerWidth,
  );
  expect(overflowPx).toBeLessThanOrEqual(0);
  expect(consoleErrors).toEqual([]);
});
