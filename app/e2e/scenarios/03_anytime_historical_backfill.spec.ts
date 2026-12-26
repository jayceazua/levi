import { expect, test } from "@playwright/test";

import { installMockTauriDesktop } from "../mocks/mockTauriBridge";

test("Scenario 3: Anytime multi-year historical backfill supports pre-2018 years (2012) and never fabricates empty years", async ({
  page,
}) => {
  await installMockTauriDesktop(page, {
    initialWorkspaceRoot: "/tmp/levi-backfill-vault",
    initialVaultYears: [2025],
    dialogPickedFiles: [
      "/Users/demo/Downloads/2012_w2_acme.pdf",
      "/Users/demo/Downloads/2023_chase_statement.csv",
      "/Users/demo/Downloads/ambiguous_receipt.pdf",
    ],
  });

  await page.goto("/#/vault");

  // Confirm ONLY 2025 is initially present (zero fabricated 2018-2024 rows).
  await expect(page.getByText("1 year on disk")).toBeVisible();
  await expect(
    page.getByRole("combobox", { name: "Select tax year" }).locator("option"),
  ).toHaveText(["Tax Year 2025"]);

  // Add historical year 2012 manually using the dynamic year bar (proves no 2018 floor).
  const addYearInput = page.getByLabel("Tax year to add");
  await addYearInput.fill("2012");
  await page.getByRole("button", { name: "+ Add Year" }).click();
  await expect(page.getByText("2 years on disk")).toBeVisible();

  // Select mixed historical files via mocked OS picker -> plan preview opens.
  await page.getByRole("button", { name: "Select Files (Any Year)" }).click();
  await expect(page.getByText("2012_w2_acme.pdf")).toBeVisible();
  await expect(page.getByText("2023_chase_statement.csv")).toBeVisible();
  await expect(page.getByText("ambiguous_receipt.pdf")).toBeVisible();

  // Edit the ambiguous file's year input to 2023 before committing read-only copy.
  const ambiguousYearInput = page.getByLabel(
    "Tax year for ambiguous_receipt.pdf",
  );
  await ambiguousYearInput.fill("2023");

  await page.getByRole("button", { name: "Copy Read-Only to Vault" }).click();
  await expect(page.getByText("3 years on disk")).toBeVisible();

  // Verify Topbar year dropdown contains ONLY [2025, 2023, 2012] (zero fake years in between).
  await expect(
    page.getByRole("combobox", { name: "Select tax year" }).locator("option"),
  ).toHaveText(["Tax Year 2025", "Tax Year 2023", "Tax Year 2012"]);
});
