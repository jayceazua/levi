import { mkdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";

import type {
  FullResult,
  Reporter,
  TestCase,
  TestResult,
} from "@playwright/test/reporter";

interface EvalScenarioEntry {
  readonly scenario: string;
  readonly file: string;
  readonly status: string;
  readonly durationMs: number;
  readonly error: string | null;
}

/** Writes structured JSON and Markdown E2E Eval Scorecards for CI confidence gates. */
export default class EvalScorecardReporter implements Reporter {
  private readonly entries: EvalScenarioEntry[] = [];
  private outputDir = "e2e-results";

  onBegin(): void {
    this.outputDir = join(process.cwd(), "e2e-results");
  }

  onTestEnd(test: TestCase, result: TestResult): void {
    const firstError = result.errors[0]?.message ?? null;
    this.entries.push({
      scenario: test.title,
      file: test.location.file.split("/").slice(-1)[0] ?? "unknown",
      status: result.status,
      durationMs: result.duration,
      error: firstError,
    });
  }

  onEnd(result: FullResult): void {
    mkdirSync(this.outputDir, { recursive: true });
    const total = this.entries.length;
    const passed = this.entries.filter(
      (entry) => entry.status === "passed",
    ).length;
    const failed = total - passed;
    const passRatePct = total > 0 ? Math.round((passed / total) * 100) : 0;

    const scorecard = {
      generatedAt: new Date().toISOString(),
      overallStatus: result.status,
      totalScenarios: total,
      passedScenarios: passed,
      failedScenarios: failed,
      passRatePct,
      scenarios: this.entries,
    };

    writeFileSync(
      join(this.outputDir, "eval-scorecard.json"),
      JSON.stringify(scorecard, null, 2),
      "utf-8",
    );

    const rows = this.entries
      .map((entry) => {
        const icon = entry.status === "passed" ? "PASS" : "FAIL";
        return `| ${icon} | ${entry.file} | ${entry.scenario} | ${String(entry.durationMs)}ms |`;
      })
      .join("\n");

    const markdown = [
      "# Levi E2E Eval Scorecard",
      "",
      `- **Overall Status:** ${result.status.toUpperCase()}`,
      `- **Pass Rate:** ${String(passed)}/${String(total)} (${String(passRatePct)}%)`,
      "",
      "| Status | Suite | Scenario | Duration |",
      "| :--- | :--- | :--- | ---: |",
      rows,
      "",
    ].join("\n");

    writeFileSync(join(this.outputDir, "eval-scorecard.md"), markdown, "utf-8");
  }
}
