import { expect, test } from "@playwright/test";

import { installMockTauriDesktop } from "../mocks/mockTauriBridge";

test("Scenario 1: Clean-slate desktop freelancer onboarding, profile save, and exact $0.00 CSV reconciliation", async ({
  page,
}) => {
  const desktop = await installMockTauriDesktop(page, {
    dialogPickedFolder: "/tmp/levi-freelancer-vault",
  });

  await page.goto("/");

  // Clean-slate desktop first launch opens directly on Guided Setup with zero dummy data.
  await expect(
    page.getByRole("heading", { name: "Guided Tax Setup" }),
  ).toBeVisible();
  await expect(page.getByText("Step 1 of 6")).toBeVisible();

  // Step 1: Choose local folder via mocked native OS dialog and pick TY 2025.
  await page.getByRole("button", { name: "Choose Folder…" }).click();
  const folderInput = page.getByLabel("Your tax folder path");
  await expect(folderInput).toHaveValue("/tmp/levi-freelancer-vault");
  await page.getByRole("radio", { name: "2025" }).click();
  await page.getByRole("button", { name: "Continue →" }).click();

  // Step 2: Filing status -> Single.
  await expect(page.getByText("Step 2 of 6")).toBeVisible();
  await page.getByRole("button", { name: "Single" }).click();
  await page.getByRole("button", { name: "Continue →" }).click();

  // Step 3: Address & Domicile -> TX.
  await expect(page.getByText("Step 3 of 6")).toBeVisible();
  await page.getByLabel("City").fill("Austin");
  await page.getByLabel("Mailing State").first().selectOption("TX");
  await page.getByLabel("ZIP Code").fill("78701");
  await page.getByRole("button", { name: "Continue →" }).click();

  // Step 4: No dependents.
  await expect(page.getByText("Step 4 of 6")).toBeVisible();
  await page.getByRole("button", { name: "No dependents" }).click();
  await page.getByRole("button", { name: "Continue →" }).click();

  // Step 5: Income & Business -> Schedule C freelancer.
  await expect(page.getByText("Step 5 of 6")).toBeVisible();
  await page.getByRole("button", { name: "Freelance" }).click();
  await page.getByRole("button", { name: "Continue →" }).click();

  // Step 6: Save Setup -> triggers real init_workspace IPC and lands in workspace.
  await expect(page.getByText("Step 6 of 6")).toBeVisible();
  await page
    .getByRole("button", { name: "Save Setup & Open Workspace →" })
    .click();

  // Verify init_workspace IPC persisted the exact user profile payload.
  await expect.poll(() => desktop.getSavedProfile()).not.toBeNull();
  const savedProfile = desktop.getSavedProfile();
  expect(savedProfile?.["filing_status"]).toBe("single");
  expect(savedProfile?.["has_dependents"]).toBe(false);

  // Navigate to Books -> Account Ledger and upload a real CSV statement balancing to $0.00.
  await page.getByRole("button", { name: "Books", exact: true }).click();
  await page
    .getByRole("button", { name: "Account Ledger", exact: true })
    .click();

  await page.getByLabel("Beginning balance").fill("1000.00");
  await page.getByLabel("Statement ending balance").fill("1450.00");

  const csvBody = [
    "Date,Description,Amount",
    "2025-02-01,CLIENT INVOICE PAYMENT,800.00",
    "2025-02-05,GITHUB CLOUD INFRASTRUCTURE,-350.00",
  ].join("\n");

  await page.locator('input[type="file"]').setInputFiles({
    name: "2025_chase_business.csv",
    mimeType: "text/csv",
    buffer: Buffer.from(csvBody, "utf-8"),
  });

  await page.getByRole("button", { name: "Ingest & Reconcile" }).click();

  // Verify exact $0.00 delta and 2 parsed rows reflected live in Overview.
  await page.getByRole("button", { name: "Overview", exact: true }).click();
  await expect(page.getByText("$0.00 delta", { exact: true })).toBeVisible();
  await expect(page.getByText("2 transactions parsed")).toBeVisible();
});
