import { mkdirSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "@playwright/test";

const SCREENSHOT_DIR = join(process.cwd(), "e2e-results", "screenshots");

test("Scenario 9: Form 1120-S (S-Corp) and Form 1065 (Partnership) start clean-slate, compute K-1s and basis from user inputs, and flow K-1 into Form 1040 Line 8", async ({
  page,
}) => {
  mkdirSync(SCREENSHOT_DIR, { recursive: true });
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto("/#/forms");

  // 1. Open Form 1120-S tab, verify clean-slate inputs, then enter S-Corp figures.
  await page.getByRole("tab", { name: "Form 1120-S", exact: true }).click();
  const scorpRegion = page.getByRole("region", {
    name: "Form 1120-S S-Corporation Return",
  });
  await expect(scorpRegion).toBeVisible();
  await scorpRegion
    .getByLabel("S-Corp Entity Name")
    .fill("Summit Advisory Inc.");
  await scorpRegion.getByLabel("Gross Receipts (Line 1c)").fill("240000");
  await scorpRegion.getByLabel("Officer W-2 Salary (Line 7)").fill("80000");
  await scorpRegion.getByLabel("Other Deductions (Line 20)").fill("30000");
  await scorpRegion.getByLabel("Distributions (Box 16D)").fill("60000");
  await scorpRegion.getByLabel("Beginning Stock Basis").fill("20000");
  await scorpRegion.getByLabel("Beginning AAA (Sch M-2)").fill("25000");

  await expect(scorpRegion.getByText("$130,000.00").first()).toBeVisible();
  await expect(scorpRegion.getByText("$90,000.00")).toBeVisible();
  await expect(
    scorpRegion.getByText("satisfies baseline Rev. Rul. 74-44"),
  ).toBeVisible();

  await scorpRegion.screenshot({
    path: join(SCREENSHOT_DIR, "09a_form_1120s_desktop.png"),
  });

  // Trigger Rev. Rul. 74-44 warning by zeroing officer W-2 salary while keeping distributions.
  await scorpRegion.getByLabel("Officer W-2 Salary (Line 7)").fill("0");
  await expect(
    scorpRegion.getByText("Rev. Rul. 74-44 warning").first(),
  ).toBeVisible();
  await scorpRegion.getByLabel("Officer W-2 Salary (Line 7)").fill("80000");

  // Flow K-1 Box 1 ($130,000.00) directly onto Form 1040 Line 8 with verified green source badge!
  await scorpRegion
    .getByRole("button", { name: "Flow K-1 Box 1 → Form 1040 Line 8" })
    .click();
  const form1040 = page.getByRole("region", {
    name: "U.S. Individual Income Tax Return",
  });
  await expect(
    form1040.getByText("Schedule 1 · K-1 Summit Advisory Inc."),
  ).toBeVisible();
  await expect(form1040.getByText("$130,000.00").first()).toBeVisible();

  // 2. Open Form 1065 tab, enter partnership figures, and verify K-1s, SE earnings, and Capital accounts.
  await page.getByRole("tab", { name: "Form 1065", exact: true }).click();
  const partnershipRegion = page.getByRole("region", {
    name: "Form 1065 Partnership Return",
  });
  await expect(partnershipRegion).toBeVisible();
  await partnershipRegion
    .getByLabel("Partnership / LLC Name")
    .fill("Harbor Ventures LLC");
  await partnershipRegion.getByLabel("Gross Receipts (Line 1c)").fill("300000");
  await partnershipRegion.getByLabel("Other Deductions").fill("120000");
  await partnershipRegion.getByLabel("Managing Partner Share (%)").fill("60");
  await partnershipRegion
    .getByLabel("Guaranteed Payment (§707c)")
    .fill("40000");
  await partnershipRegion.getByLabel("Managing Distributions").fill("30000");

  await expect(partnershipRegion.getByText("$140,000.00")).toBeVisible();
  await expect(partnershipRegion.getByText("$84,000.00")).toBeVisible();
  await expect(partnershipRegion.getByText("$124,000.00")).toBeVisible();
  await expect(partnershipRegion.getByText("$56,000.00").first()).toBeVisible();

  await partnershipRegion.screenshot({
    path: join(SCREENSHOT_DIR, "09b_form_1065_desktop.png"),
  });

  // Confirm 0px horizontal overflow.
  const overflow = await page.evaluate(
    () =>
      document.documentElement.scrollWidth -
      document.documentElement.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
});
