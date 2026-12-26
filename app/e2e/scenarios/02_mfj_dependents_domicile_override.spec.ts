import { expect, test } from "@playwright/test";

import { installMockTauriDesktop } from "../mocks/mockTauriBridge";

test("Scenario 2: MFJ + Dependents + Domicile TX vs Prior-Year CA override persists across Forms and Review", async ({
  page,
}) => {
  const desktop = await installMockTauriDesktop(page, {
    dialogPickedFolder: "/tmp/levi-family-vault",
  });

  await page.goto("/");

  // Step 1: Folder + 2025
  await page.getByRole("button", { name: "Choose Folder…" }).click();
  await page.getByRole("radio", { name: "2025" }).click();
  await page.getByRole("button", { name: "Continue →" }).click();

  // Step 2: Married Filing Jointly
  await page.getByRole("button", { name: "Married Filing Jointly" }).click();
  await page.getByRole("button", { name: "Continue →" }).click();

  // Step 3: Domicile TX vs Prior-Year Residence CA override
  await page.getByLabel("City").fill("Dallas");
  await page.getByLabel("Mailing State").first().selectOption("TX");
  await page.getByLabel("Current State of Domicile").selectOption("TX");
  await page
    .getByLabel("Prior-Year State of Residence (Override)")
    .selectOption("CA");
  await page.getByLabel("Move Date (optional)").fill("2024-06-15");
  await page
    .getByLabel("Override Note (optional)")
    .fill("Lived in CA during 2023; domiciled in TX for 2025");
  await expect(page.getByText("Override Active")).toBeVisible();
  await page.getByRole("button", { name: "Continue →" }).click();

  // Step 4: Add dependent + Form 2441 dependent care
  await page
    .getByRole("button", { name: "Yes, I have children or dependents" })
    .click();
  await page.getByLabel("Paid daycare / after-school care (Form 2441)").check();
  await page.getByRole("button", { name: "Continue →" }).click();

  // Step 5 & 6: Complete setup
  await page.getByRole("button", { name: "Continue →" }).click();
  await page
    .getByRole("button", { name: "Save Setup & Open Workspace →" })
    .click();

  // Verify saved profile carries exact domicile vs prior-year override fields.
  await expect.poll(() => desktop.getSavedProfile()).not.toBeNull();
  const savedProfile = desktop.getSavedProfile();
  expect(savedProfile?.["filing_status"]).toBe("married_filing_jointly");
  expect(savedProfile?.["domicile_state"]).toBe("TX");
  expect(savedProfile?.["prior_year_residence_state"]).toBe("CA");
  expect(savedProfile?.["has_dependents"]).toBe(true);
  expect(savedProfile?.["has_dependent_care_expenses"]).toBe(true);

  // Verify Overview displays both Domicile TX and Prior-year residence CA.
  await page.getByRole("button", { name: "Overview", exact: true }).click();
  await expect(page.getByText("Domicile:")).toBeVisible();
  await expect(page.getByText("Prior-year residence:")).toBeVisible();

  // Verify Forms view shows clean-slate waiting state with active residency override.
  await page.getByRole("button", { name: "Forms", exact: true }).click();
  await expect(
    page.getByText("Active Override: Domicile TX · Prior Res. CA"),
  ).toBeVisible();

  // Verify Review -> Prior-Year Check reflects the override cleanly.
  await page.getByRole("button", { name: "Review", exact: true }).click();
  await page
    .getByRole("button", { name: "Prior-Year Check", exact: true })
    .click();
  await expect(page.getByText("TX").first()).toBeVisible();
  await expect(page.getByText("CA").first()).toBeVisible();
});
