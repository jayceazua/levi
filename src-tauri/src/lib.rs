//! Tauri v2 desktop wrapper connecting the Levi UI to `levi_core`.

use tauri::Manager;

pub mod commands;
pub mod keychain;
pub mod local_bridge;
pub mod storage_commands;
pub mod workspace_commands;

/// Builds and runs the Tauri v2 desktop application.
///
/// # Panics
///
/// Panics if the underlying OS window runtime fails to initialize.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            if let Ok(resource_dir) = app.path().resource_dir() {
                commands::register_resource_dir(resource_dir);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::init_workspace,
            commands::load_workspace_profile,
            commands::ingest_statements,
            commands::compute_ledger_report,
            commands::evaluate_evidence_packet,
            commands::diff_tax_years,
            commands::load_knowledge_graph,
            commands::save_knowledge_node,
            commands::evaluate_sales_tax_nexus,
            commands::estimate_income_tax,
            commands::estimate_paycheck,
            commands::estimate_self_employment,
            commands::federal_deadlines,
            commands::evaluate_credits_and_dependents,
            workspace_commands::load_rule_pack_bundle,
            workspace_commands::diff_rule_packs,
            workspace_commands::evaluate_form_pack,
            workspace_commands::load_audit_sign_offs,
            workspace_commands::record_audit_sign_off,
            workspace_commands::load_carryforward_ledger,
            workspace_commands::save_carryforward_ledger,
            workspace_commands::load_classifier_policies,
            workspace_commands::plan_pdf_inbox,
            workspace_commands::export_xfdf_binder_prefill,
            workspace_commands::fill_irs_pdf_form,
            workspace_commands::compute_sha256_hex,
            workspace_commands::run_rsi_cycle,
            workspace_commands::load_rsi_state,
            workspace_commands::rollback_rsi_cycle,
            workspace_commands::run_tax_research,
            storage_commands::get_network_audit_summary,
            storage_commands::lookup_merchant_cache,
            storage_commands::upsert_merchant_cache,
            storage_commands::save_pii_vault,
            storage_commands::load_pii_vault,
            storage_commands::scan_and_route_workspace_inbox,
            storage_commands::parse_irs_transcript,
            storage_commands::export_audit_workbook,
            storage_commands::scan_vault_years,
            storage_commands::create_tax_year_folder,
            storage_commands::plan_backfill_import,
            storage_commands::commit_backfill_import,
            storage_commands::parse_xlsx_bookkeeping_file,
            storage_commands::prepare_first_pass_return,
            storage_commands::load_first_pass_return,
            storage_commands::compare_vault_years,
            storage_commands::evaluate_form_1120s,
            storage_commands::evaluate_form_1065,
            keychain::set_provider_api_key,
            keychain::has_provider_api_key,
            keychain::delete_provider_api_key,
            local_bridge::get_local_agent_bridge_status,
            local_bridge::set_local_agent_bridge_enabled,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Levi desktop application");

    app.run(|_app_handle, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            local_bridge::shutdown_all_local_bridges();
        }
    });
}
