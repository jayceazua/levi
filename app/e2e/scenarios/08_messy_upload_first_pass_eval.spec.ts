import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "@playwright/test";

const SCREENSHOT_DIR = join(process.cwd(), "e2e-results", "screenshots");

test("Scenario 8: Messy multi-file upload auto-organizes folders, extracts Form 1040 boxes locally, skips duplicates, and resolves inline Your Call flags", async ({
  page,
}) => {
  mkdirSync(SCREENSHOT_DIR, { recursive: true });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/#/forms");

  await expect(
    page.getByText("Drop a messy pile of tax documents", { exact: true }),
  ).toBeVisible();

  const w2Body =
    "Form W-2 Wage and Tax Statement 2025\nEmployer: Northwind Co.\nBox 1 Wages, tips, other compensation: $84,200.00\nBox 2 Federal income tax withheld: $12,450.00";

  await page.locator('input[type="file"]').setInputFiles([
    {
      name: "W2_Northwind_2025.txt",
      mimeType: "text/plain",
      buffer: Buffer.from(w2Body, "utf-8"),
    },
    {
      name: "W2_Northwind_2025_copy.txt",
      mimeType: "text/plain",
      buffer: Buffer.from(w2Body, "utf-8"),
    },
    {
      name: "FirstBank_1099INT_2025.txt",
      mimeType: "text/plain",
      buffer: Buffer.from(
        "Form 1099-INT 2025\nPayer: First Bank\nBox 1 Taxable interest: $1,180.00",
        "utf-8",
      ),
    },
    {
      name: "Vanguard_1099DIV_2025.txt",
      mimeType: "text/plain",
      buffer: Buffer.from(
        "Form 1099-DIV 2025\nPayer: Vanguard\nBox 1a Ordinary dividends: $2,410.00",
        "utf-8",
      ),
    },
    {
      name: "RidgeLLC_K1_2025.txt",
      mimeType: "text/plain",
      buffer: Buffer.from(
        "Schedule K-1 (Form 1065) 2025\nPartnership: Ridge LLC\nBox 1 Ordinary business income: $6,950.00",
        "utf-8",
      ),
    },
    {
      name: "CivicLending_1098_2025.txt",
      mimeType: "text/plain",
      buffer: Buffer.from(
        "Form 1098 Mortgage Interest Statement 2025\nLender: Civic Home Lending\nBox 1 Mortgage interest received: $14,200.00",
        "utf-8",
      ),
    },
    {
      name: "HomeOffice_Fiber_Receipt_2025.txt",
      mimeType: "text/plain",
      buffer: Buffer.from(
        "Receipt 2025\nVendor: Sonic Fiber Home Office Internet\nTotal paid: $960.00",
        "utf-8",
      ),
    },
    {
      name: "blurry_scan.txt",
      mimeType: "text/plain",
      buffer: Buffer.from("   ", "utf-8"),
    },
  ]);

  // Verify auto-organization, duplicate guard, and zero network upload badge.
  await expect(page.getByText("✓ 7 files organized")).toBeVisible();
  await expect(page.getByText("1 duplicate skipped")).toBeVisible();
  await expect(page.getByText("0 bytes sent", { exact: true })).toBeVisible();

  // Verify Form 1040 prepared lines with green verified source badges & exact math.
  const formRegion = page.getByRole("region", {
    name: "U.S. Individual Income Tax Return",
  });
  await expect(
    formRegion.getByText("W-2 · Northwind Co.").first(),
  ).toBeVisible();
  await expect(formRegion.getByText("$84,200.00")).toBeVisible();
  await expect(formRegion.getByText("1099-INT · First Bank")).toBeVisible();
  await expect(formRegion.getByText("$1,180.00")).toBeVisible();
  await expect(formRegion.getByText("1099-DIV · Vanguard")).toBeVisible();
  await expect(formRegion.getByText("$2,410.00")).toBeVisible();
  await expect(
    formRegion.getByText("Schedule 1 · K-1 Ridge LLC"),
  ).toBeVisible();
  await expect(formRegion.getByText("$6,950.00")).toBeVisible();
  await expect(formRegion.getByText("$94,740.00")).toBeVisible();

  // Verify inline red Attention alerts appear right inside Form 1040 and can be resolved inline.
  await expect(
    formRegion.getByRole("button", {
      name: "Attention: dependent eligibility",
    }),
  ).toBeVisible();
  const homeOfficeBar = formRegion.getByRole("button", {
    name: "Attention: home office deduction",
  });
  await expect(homeOfficeBar).toBeVisible();
  await expect(
    formRegion.getByRole("button", {
      name: "Attention: standard vs. itemized deduction",
    }),
  ).toBeVisible();
  await expect(
    formRegion.getByRole("button", {
      name: "Attention: review 1 unreadable or unclassified file",
    }),
  ).toBeVisible();

  await formRegion.screenshot({
    path: join(SCREENSHOT_DIR, "08_first_pass_prepared_form.png"),
  });

  await homeOfficeBar.click();
  await formRegion
    .getByRole("button", { name: "Use simplified method ($5/sq ft)" })
    .click();
  await expect(
    formRegion.getByRole("button", {
      name: "Attention: home office deduction — Use simplified method",
    }),
  ).toBeVisible();
});
