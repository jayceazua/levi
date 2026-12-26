//! Integration tests for Levi's local JSON-RPC 2.0 MCP dispatcher (`levi-mcp`).

use serde_json::{Value, json};

use levi_core::mcp_dispatch::handle_jsonrpc_line;

#[test]
fn mcp_initialize_and_tools_list_advertise_all_deterministic_tools() {
    let init_req = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {}
    });
    let init_reply: Value =
        serde_json::from_str(&handle_jsonrpc_line(&init_req.to_string()).expect("init reply"))
            .expect("json");
    assert_eq!(init_reply["result"]["serverInfo"]["name"], "levi-mcp");

    let list_req = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list",
        "params": {}
    });
    let list_reply: Value =
        serde_json::from_str(&handle_jsonrpc_line(&list_req.to_string()).expect("list reply"))
            .expect("json");
    let tools = list_reply["result"]["tools"]
        .as_array()
        .expect("tools array");
    assert_eq!(tools.len(), 6);
}

#[test]
fn mcp_tools_call_reconciles_qif_and_prepares_consolidated_1099_and_1120s() {
    let qif_call = json!({
        "jsonrpc": "2.0",
        "id": 3,
        "method": "tools/call",
        "params": {
            "name": "levi_reconcile_statement",
            "arguments": {
                "filename": "bank_export.dat",
                "statement_text": "!Type:Bank\nD04/01/2025\nT500.00\nPClient\n^\nD04/02/2025\nT-100.00\nPHosting\n^\n",
                "beginning_balance": "1000.00",
                "ending_balance": "1400.00"
            }
        }
    });
    let qif_reply: Value =
        serde_json::from_str(&handle_jsonrpc_line(&qif_call.to_string()).expect("qif reply"))
            .expect("json");
    assert_eq!(
        qif_reply["result"]["structuredContent"]["transaction_count"],
        2
    );
    assert_eq!(qif_reply["result"]["structuredContent"]["reconciled"], true);

    let first_pass_call = json!({
        "jsonrpc": "2.0",
        "id": 4,
        "method": "tools/call",
        "params": {
            "name": "levi_organize_first_pass",
            "arguments": {
                "tax_year": 2025,
                "standard_deduction": "15000",
                "documents": [
                    {
                        "filename": "Schwab_Consolidated_1099.pdf",
                        "text": "Consolidated 1099 2025\nPayer: Charles Schwab\n1099-INT Taxable interest: $400.00\n1099-DIV Ordinary dividends: $1,200.00\n1099-B Net capital gain: $2,500.00"
                    }
                ]
            }
        }
    });
    let fp_reply: Value = serde_json::from_str(
        &handle_jsonrpc_line(&first_pass_call.to_string()).expect("first pass reply"),
    )
    .expect("json");
    assert_eq!(
        fp_reply["result"]["structuredContent"]["total_income"],
        "4100.00"
    );

    let scorp_call = json!({
        "jsonrpc": "2.0",
        "id": 5,
        "method": "tools/call",
        "params": {
            "name": "levi_evaluate_form_1120s",
            "arguments": {
                "tax_year": 2025,
                "entity_name": "Demo S-Corp",
                "gross_receipts": "150000",
                "cost_of_goods_sold": "0",
                "officer_compensation": "60000",
                "other_deductions": "20000",
                "nondeductible_expenses": "0",
                "total_distributions": "40000",
                "beginning_aaa": "10000",
                "shareholders": [
                    {
                        "name": "Owner",
                        "ownership_pct": "100",
                        "beginning_stock_basis": "10000",
                        "stock_contributions": "0",
                        "beginning_debt_basis": "0"
                    }
                ]
            }
        }
    });
    let scorp_reply: Value =
        serde_json::from_str(&handle_jsonrpc_line(&scorp_call.to_string()).expect("scorp reply"))
            .expect("json");
    assert_eq!(
        scorp_reply["result"]["structuredContent"]["ordinary_business_income"],
        "70000"
    );
}

#[test]
fn mcp_tools_call_runs_offline_tax_research() {
    let research_call = json!({
        "jsonrpc": "2.0",
        "id": 6,
        "method": "tools/call",
        "params": {
            "name": "levi_run_tax_research",
            "arguments": {
                "rules_dir": "../rules",
                "request": {
                    "tax_year": 2025,
                    "question": "What is the simplified home office deduction limit?",
                    "filing_status": "single",
                    "schedule_c_net_profit": null,
                    "w2_wages": null,
                    "domicile_state": null,
                    "prior_year_residence_state": null,
                    "save_to_knowledge_vault": false
                }
            }
        }
    });
    let research_reply: Value = serde_json::from_str(
        &handle_jsonrpc_line(&research_call.to_string()).expect("research reply"),
    )
    .expect("json");
    assert_eq!(
        research_reply["result"]["structuredContent"]["verified"],
        true
    );
    assert_eq!(
        research_reply["result"]["structuredContent"]["outbound_bytes"],
        0
    );
}
