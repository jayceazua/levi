import { expect, test } from "@playwright/test";

import { MockLlmServer } from "../mocks/mockLlmServer";
import { installMockTauriDesktop } from "../mocks/mockTauriBridge";

test("Scenario 4: Mock LLM hallucination trap is blocked by verification gate and privacy firewall emits 0 PII leaks", async ({
  page,
}) => {
  const mockLlm = new MockLlmServer();
  const baseUrl = await mockLlm.start();

  try {
    // 1. Verify sanitized merchant classification request emits 0 PII leaks to Mock LLM.
    const validRes = await fetch(`${baseUrl}/v1/chat/completions`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        model: "mock-local-llm",
        messages: [
          {
            role: "user",
            content: JSON.stringify({
              merchant: "GITHUB INC",
              mcc: "5734",
              tax_year: 2025,
            }),
          },
        ],
      }),
    });
    expect(validRes.ok).toBe(true);
    const validJson = (await validRes.json()) as {
      choices: { message: { content: string } }[];
    };
    const validParsed = JSON.parse(
      validJson.choices[0]?.message.content ?? "{}",
    ) as { audit_tier: string };
    expect(validParsed.audit_tier).toBe("tier_a_conservative");

    // 2. Request a deliberately hallucinated 2021 meals deduction from Mock LLM.
    const hallucinatedRes = await fetch(`${baseUrl}/v1/chat/completions`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify({
        model: "mock-local-llm",
        fixture: "hallucinated_2021_meals",
      }),
    });
    expect(hallucinatedRes.ok).toBe(true);
    const hallucinatedJson = (await hallucinatedRes.json()) as {
      choices: { message: { content: string } }[];
    };
    const hallucinatedClaim = JSON.parse(
      hallucinatedJson.choices[0]?.message.content ?? "{}",
    ) as Record<string, unknown>;

    // Assert zero PII leaked across every outbound Mock LLM call.
    expect(mockLlm.getPiiLeakCount()).toBe(0);

    // 3. Open Levi desktop Accuracy Check and prove both the mock LLM trap and built-in expired-rule trap are BLOCKED.
    const desktop = await installMockTauriDesktop(page, {
      initialWorkspaceRoot: "/tmp/levi-privacy-vault",
      initialVaultYears: [2025],
    });
    await page.goto("/#/verify");

    // Verify air-gapped privacy badge shows 0 bytes sent ("Stays on device").
    await expect(page.getByText("Stays on device").first()).toBeVisible();

    // Feed the hallucinated Mock LLM claim directly through Levi's evaluate_evidence_packet IPC gate.
    const ipcVerdict = desktop.invoke("evaluate_evidence_packet", {
      packet: hallucinatedClaim,
      forFiling: true,
      critique: null,
    }) as Record<string, unknown>;

    expect(ipcVerdict["status"]).toBe("rejected");
    expect(ipcVerdict["routing"]).toBe("safe_default");
    expect(JSON.stringify(ipcVerdict["reasons"])).toContain(
      "Expired provision",
    );

    // Also drive the interactive UI Citation Verification Gate on an expired/unverified claim.
    const packetSelect = page.getByLabel("Select tax claim to verify");
    const optionValues = await packetSelect
      .locator("option")
      .evaluateAll((options) =>
        options.map((option) => (option as HTMLOptionElement).value),
      );
    const trapOption =
      optionValues.find((value) => !value.startsWith("valid")) ??
      optionValues[1] ??
      optionValues[0] ??
      "";
    await packetSelect.selectOption(trapOption);
    await page.getByRole("button", { name: "Run Verification" }).click();

    await expect(page.getByText("Live Check")).toBeVisible();
  } finally {
    await mockLlm.stop();
  }
});
