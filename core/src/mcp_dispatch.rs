//! Zero-network JSON-RPC 2.0 Model Context Protocol (`MCP`) dispatcher exposing
//! Levi's deterministic Rust tax primitives to local AI agents (`levi-mcp`).
//!
//! Supported MCP methods:
//! - `initialize`
//! - `notifications/initialized`
//! - `tools/list`
//! - `tools/call`
//!
//! Every tool executes strictly locally with exact [`rust_decimal::Decimal`]
//! arithmetic and structured JSON outputs — never inventing tax figures.

use std::path::PathBuf;
use std::str::FromStr;

use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::first_pass::{DroppedDocumentInput, FirstPassConfig, organize_and_prepare_first_pass};
use crate::passthrough::{Form1065Input, Form1120SInput, compute_form_1065, compute_form_1120s};
use crate::reconcile;
use crate::research::{TaxResearchRequest, run_tax_research};
use crate::rsi::{RsiCycleRequest, run_rsi_cycle};
use crate::statement_formats::parse_any_statement_bytes;

const PROTOCOL_VERSION: &str = "2024-11-05";

#[derive(Debug, Deserialize)]
struct ReconcileToolArgs {
    filename: String,
    statement_text: String,
    beginning_balance: String,
    ending_balance: String,
}

#[derive(Debug, Deserialize)]
struct FirstPassToolArgs {
    tax_year: i32,
    standard_deduction: String,
    #[serde(default)]
    has_dependents_in_profile: bool,
    documents: Vec<DroppedDocumentInput>,
}

#[derive(Debug, Deserialize)]
struct TaxResearchToolArgs {
    rules_dir: String,
    #[serde(default)]
    workspace_root: Option<String>,
    request: TaxResearchRequest,
}

#[derive(Debug, Deserialize)]
struct RsiCycleToolArgs {
    workspace_root: String,
    request: RsiCycleRequest,
}

fn jsonrpc_ok(id: &Value, result: &Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "result": result,
    })
}

fn jsonrpc_err(id: &Value, code: i64, message: &str) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "error": {
            "code": code,
            "message": message,
        }
    })
}

fn tool_text_result(payload: &Value) -> Value {
    let rendered = serde_json::to_string_pretty(payload).unwrap_or_else(|_| String::from("{}"));
    json!({
        "content": [
            {
                "type": "text",
                "text": rendered
            }
        ],
        "structuredContent": payload,
        "isError": false
    })
}

fn list_tools_payload() -> Value {
    json!({
        "tools": [
            {
                "name": "levi_reconcile_statement",
                "description": "Auto-detects CSV, OFX/QFX, QIF, MT940, or CAMT.053 statements via magic bytes and reconciles to $0.00 using exact Decimal arithmetic.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "filename": { "type": "string" },
                        "statement_text": { "type": "string" },
                        "beginning_balance": { "type": "string" },
                        "ending_balance": { "type": "string" }
                    },
                    "required": ["filename", "statement_text", "beginning_balance", "ending_balance"]
                }
            },
            {
                "name": "levi_organize_first_pass",
                "description": "Deduplicates a messy batch of tax docs (W-2, Consolidated 1099, 1099-INT/DIV/B/NEC, K-1, 1098, receipts), routes folders, extracts box totals, and flags inline Your Call items.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "tax_year": { "type": "integer" },
                        "standard_deduction": { "type": "string" },
                        "has_dependents_in_profile": { "type": "boolean" },
                        "documents": { "type": "array" }
                    },
                    "required": ["tax_year", "standard_deduction", "documents"]
                }
            },
            {
                "name": "levi_evaluate_form_1120s",
                "description": "Computes Form 1120-S (S-Corp) Page 1, Schedule K-1s, Form 7203 stock/debt basis, Schedule M-2 AAA, Rev. Rul. 74-44 check, and Schedule C savings.",
                "inputSchema": { "type": "object" }
            },
            {
                "name": "levi_evaluate_form_1065",
                "description": "Computes Form 1065 (Partnership / Multi-Member LLC) Page 1, partner Schedule K-1s, guaranteed payments, SE earnings, and IRC §704(b) capital rollforwards.",
                "inputSchema": { "type": "object" }
            },
            {
                "name": "levi_run_tax_research",
                "description": "Runs an offline, year-scoped Federal tax research query with PII scrubbing and verified primary IRS/IRC citations (0 bytes sent).",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "rules_dir": { "type": "string" },
                        "workspace_root": { "type": "string" },
                        "request": { "type": "object" }
                    },
                    "required": ["rules_dir", "request"]
                }
            },
            {
                "name": "levi_run_rsi_cycle",
                "description": "Runs a local Super Learner and verifier-gated Recursive Self-Improvement (RSI) promotion cycle against <workspace_root>/_levi/.",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "workspace_root": { "type": "string" },
                        "request": { "type": "object" }
                    },
                    "required": ["workspace_root", "request"]
                }
            }
        ]
    })
}

fn dispatch_tool_call(name: &str, args: Value) -> Result<Value, String> {
    match name {
        "levi_reconcile_statement" => {
            let parsed: ReconcileToolArgs =
                serde_json::from_value(args).map_err(|err| format!("invalid args: {err}"))?;
            let beginning = Decimal::from_str(&parsed.beginning_balance)
                .map_err(|err| format!("invalid beginning_balance: {err}"))?;
            let ending = Decimal::from_str(&parsed.ending_balance)
                .map_err(|err| format!("invalid ending_balance: {err}"))?;
            let txns =
                parse_any_statement_bytes(&parsed.filename, parsed.statement_text.as_bytes())
                    .map_err(|err| err.to_string())?;
            let result = reconcile::reconcile_statement(beginning, ending, &txns);
            serde_json::to_value(json!({
                "transaction_count": txns.len(),
                "reconciled": result.delta.is_zero(),
                "reconciliation": result,
            }))
            .map_err(|err| err.to_string())
        }
        "levi_organize_first_pass" => {
            let parsed: FirstPassToolArgs =
                serde_json::from_value(args).map_err(|err| format!("invalid args: {err}"))?;
            let deduction = Decimal::from_str(&parsed.standard_deduction)
                .map_err(|err| format!("invalid standard_deduction: {err}"))?;
            let summary = organize_and_prepare_first_pass(
                &parsed.documents,
                &FirstPassConfig {
                    tax_year: parsed.tax_year,
                    standard_deduction: deduction,
                    has_dependents_in_profile: parsed.has_dependents_in_profile,
                },
            );
            serde_json::to_value(&summary).map_err(|err| err.to_string())
        }
        "levi_evaluate_form_1120s" => {
            let input: Form1120SInput = serde_json::from_value(args)
                .map_err(|err| format!("invalid 1120-S input: {err}"))?;
            let result = compute_form_1120s(&input).map_err(|err| err.to_string())?;
            serde_json::to_value(&result).map_err(|err| err.to_string())
        }
        "levi_evaluate_form_1065" => {
            let input: Form1065Input =
                serde_json::from_value(args).map_err(|err| format!("invalid 1065 input: {err}"))?;
            let result = compute_form_1065(&input).map_err(|err| err.to_string())?;
            serde_json::to_value(&result).map_err(|err| err.to_string())
        }
        "levi_run_tax_research" => {
            let parsed: TaxResearchToolArgs = serde_json::from_value(args)
                .map_err(|err| format!("invalid research args: {err}"))?;
            let rules_dir = PathBuf::from(&parsed.rules_dir);
            let workspace_root = parsed.workspace_root.map(PathBuf::from);
            let answer = run_tax_research(&rules_dir, workspace_root.as_deref(), &parsed.request)
                .map_err(|err| err.to_string())?;
            serde_json::to_value(&answer).map_err(|err| err.to_string())
        }
        "levi_run_rsi_cycle" => {
            let parsed: RsiCycleToolArgs =
                serde_json::from_value(args).map_err(|err| format!("invalid RSI args: {err}"))?;
            let workspace_root = PathBuf::from(&parsed.workspace_root);
            let report =
                run_rsi_cycle(&workspace_root, &parsed.request).map_err(|err| err.to_string())?;
            serde_json::to_value(&report).map_err(|err| err.to_string())
        }
        other => Err(format!("unknown MCP tool '{other}'")),
    }
}

/// Processes a single JSON-RPC 2.0 MCP line; returns `None` for notifications with no ID.
#[must_use]
pub fn handle_jsonrpc_line(line: &str) -> Option<String> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let request: Value = match serde_json::from_str(trimmed) {
        Ok(val) => val,
        Err(err) => {
            return serde_json::to_string(&jsonrpc_err(
                &Value::Null,
                -32700,
                &format!("parse error: {err}"),
            ))
            .ok();
        }
    };
    let id = request.get("id").cloned();
    let method = request
        .get("method")
        .and_then(Value::as_str)
        .unwrap_or_default();

    // JSON-RPC notifications omit `id` and expect no reply.
    let response_id = id?;
    let response = match method {
        "initialize" => {
            let payload = json!({
                "protocolVersion": PROTOCOL_VERSION,
                "capabilities": { "tools": {} },
                "serverInfo": {
                    "name": "levi-mcp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            });
            jsonrpc_ok(&response_id, &payload)
        }
        "tools/list" => jsonrpc_ok(&response_id, &list_tools_payload()),
        "tools/call" => {
            let params = request.get("params").cloned().unwrap_or(Value::Null);
            let tool_name = params
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default();
            let tool_args = params.get("arguments").cloned().unwrap_or(Value::Null);
            match dispatch_tool_call(tool_name, tool_args) {
                Ok(payload) => jsonrpc_ok(&response_id, &tool_text_result(&payload)),
                Err(message) => jsonrpc_err(&response_id, -32602, &message),
            }
        }
        _ => jsonrpc_err(&response_id, -32601, &format!("method not found: {method}")),
    };
    serde_json::to_string(&response).ok()
}
