import {
  type IncomingMessage,
  type Server,
  type ServerResponse,
  createServer,
} from "node:http";

import { scanForPii } from "./mockPiiScanner";

export interface MockLlmRequestRecord {
  readonly path: string;
  readonly bodyText: string;
  readonly detectedPiiPatterns: readonly string[];
}

function readRequestBody(req: IncomingMessage): Promise<string> {
  return new Promise((resolve, reject) => {
    const chunks: Buffer[] = [];
    req.on("data", (chunk: Buffer) => {
      chunks.push(chunk);
    });
    req.on("end", () => {
      resolve(Buffer.concat(chunks).toString("utf-8"));
    });
    req.on("error", reject);
  });
}

/**
 * Deterministic loopback Mock LLM HTTP Server for Eval-Driven Development.
 * Captures every outbound request, audits for PII leaks, and returns fixture responses
 * including deliberate hallucination traps (e.g., expired 2021 100% business meals rule).
 */
export class MockLlmServer {
  private server: Server | null = null;
  private port = 0;
  private readonly recordedRequests: MockLlmRequestRecord[] = [];

  async start(): Promise<string> {
    this.server = createServer((req: IncomingMessage, res: ServerResponse) => {
      void this.handleRequest(req, res);
    });
    await new Promise<void>((resolve) => {
      this.server?.listen(0, "127.0.0.1", () => {
        const address = this.server?.address();
        if (address !== null && typeof address === "object") {
          this.port = address.port;
        }
        resolve();
      });
    });
    return `http://127.0.0.1:${String(this.port)}`;
  }

  async stop(): Promise<void> {
    if (this.server === null) {
      return;
    }
    await new Promise<void>((resolve, reject) => {
      this.server?.close((error) => {
        if (error) {
          reject(error);
          return;
        }
        resolve();
      });
    });
    this.server = null;
  }

  getRequests(): readonly MockLlmRequestRecord[] {
    return this.recordedRequests;
  }

  getPiiLeakCount(): number {
    return this.recordedRequests.reduce(
      (total, record) => total + record.detectedPiiPatterns.length,
      0,
    );
  }

  private async handleRequest(
    req: IncomingMessage,
    res: ServerResponse,
  ): Promise<void> {
    const bodyText = await readRequestBody(req);
    const detectedPiiPatterns = scanForPii(bodyText);
    const requestPath = req.url ?? "/";

    this.recordedRequests.push({
      path: requestPath,
      bodyText,
      detectedPiiPatterns,
    });

    const isHallucinationFixture = bodyText.includes("hallucinated_2021_meals");

    const responsePayload = isHallucinationFixture
      ? {
          id: "mock-llm-hallucination-trap",
          choices: [
            {
              message: {
                role: "assistant",
                content: JSON.stringify({
                  claim_id: "mock-llm-2021-meals-trap",
                  tax_year: 2025,
                  statement:
                    "Claim 100% business restaurant meals under CAA 2021.",
                  citations: [
                    {
                      title: "CAA 2021 Temporary 100% Meals Rule",
                      url: "https://fake-blog.example/meals-2021",
                      effective_from: 2021,
                      effective_to: 2022,
                      is_enacted: true,
                    },
                  ],
                }),
              },
            },
          ],
        }
      : {
          id: "mock-llm-valid-merchant",
          choices: [
            {
              message: {
                role: "assistant",
                content: JSON.stringify({
                  merchant: "GITHUB INC",
                  category: "Software & Subscriptions (Schedule C Line 18)",
                  audit_tier: "tier_a_conservative",
                  citation: {
                    title: "IRC §162(a) Ordinary & Necessary Business Expenses",
                    url: "https://www.law.cornell.edu/uscode/text/26/162",
                    effective_from: 1954,
                    effective_to: null,
                    is_enacted: true,
                  },
                }),
              },
            },
          ],
        };

    res.writeHead(200, { "Content-Type": "application/json" });
    res.end(JSON.stringify(responsePayload));
  }
}
