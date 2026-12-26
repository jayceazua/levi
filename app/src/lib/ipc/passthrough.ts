import { invoke } from "@tauri-apps/api/core";

import type {
  Form1065Input,
  Form1065Result,
  Form1120SInput,
  Form1120SResult,
} from "../../types/passthrough";

/** Evaluates Form 1120-S with K-1s, Form 7203 stock basis, and AAA via Rust core. */
export async function evaluateForm1120SIpc(
  input: Form1120SInput,
): Promise<Form1120SResult> {
  return invoke<Form1120SResult>("evaluate_form_1120s", { input });
}

/** Evaluates Form 1065 with partner K-1s and §704(b) capital rollforward via Rust core. */
export async function evaluateForm1065Ipc(
  input: Form1065Input,
): Promise<Form1065Result> {
  return invoke<Form1065Result>("evaluate_form_1065", { input });
}
