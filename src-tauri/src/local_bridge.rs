//! Tauri-managed opt-in local multi-agent session bridge.
//!
//! Off by default: the desktop UI always talks to `levi_core` in-process.
//! When explicitly enabled by the user, binds a kernel-authenticated local
//! channel (hardened `0600` UDS on macOS/Linux; owner-only Named Pipe with
//! `PIPE_REJECT_REMOTE_CLIENTS` on Windows) and cleans it up immediately on
//! disable or app exit.

// Tauri v2 IPC handlers require owned arguments for serde deserialization.
#![allow(clippy::needless_pass_by_value)]

use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

use levi_core::local_ipc::LocalEndpoint;
use levi_core::local_ipc::session_broker::{
    LocalBridgeStatus, PRIVATE_LOCAL_TRANSPORT_LABEL, RunningLocalBridge,
};

static ACTIVE_BRIDGES: OnceLock<Mutex<BTreeMap<String, RunningLocalBridge>>> = OnceLock::new();

fn bridges_map() -> &'static Mutex<BTreeMap<String, RunningLocalBridge>> {
    ACTIVE_BRIDGES.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn disabled_status() -> LocalBridgeStatus {
    LocalBridgeStatus {
        enabled: false,
        transport_label: PRIVATE_LOCAL_TRANSPORT_LABEL.into(),
        connected_agents_count: 0,
        stays_unlocked_until_close: true,
    }
}

/// Returns the current local multi-agent channel status for `root`.
///
/// # Errors
///
/// Returns an error string if the bridge registry lock is poisoned.
#[tauri::command]
pub fn get_local_agent_bridge_status(root: String) -> Result<LocalBridgeStatus, String> {
    let canonical_key = crate::commands::expand_tilde(&root)
        .to_string_lossy()
        .into_owned();
    let guard = bridges_map()
        .lock()
        .map_err(|_| String::from("local bridge registry lock poisoned"))?;
    Ok(guard
        .get(&canonical_key)
        .map_or_else(disabled_status, RunningLocalBridge::status))
}

/// Starts or stops the opt-in kernel-authenticated local channel for `root`.
///
/// # Errors
///
/// Returns an error string if binding the OS-native local channel fails.
#[tauri::command]
pub fn set_local_agent_bridge_enabled(
    root: String,
    enabled: bool,
) -> Result<LocalBridgeStatus, String> {
    let workspace_path = crate::commands::expand_tilde(&root);
    let canonical_key = workspace_path.to_string_lossy().into_owned();
    let mut guard = bridges_map()
        .lock()
        .map_err(|_| String::from("local bridge registry lock poisoned"))?;

    if !enabled {
        if let Some(mut running) = guard.remove(&canonical_key) {
            running.stop();
        }
        return Ok(disabled_status());
    }

    if let Some(existing) = guard.get(&canonical_key) {
        return Ok(existing.status());
    }

    let endpoint =
        LocalEndpoint::for_workspace(&workspace_path).map_err(|error| error.to_string())?;
    let running =
        RunningLocalBridge::start(endpoint, &workspace_path).map_err(|error| error.to_string())?;
    let status = running.status();
    guard.insert(canonical_key, running);
    Ok(status)
}

/// Stops every running local bridge cleanly during desktop application shutdown.
pub fn shutdown_all_local_bridges() {
    if let Ok(mut guard) = bridges_map().lock() {
        for (_, mut bridge) in std::mem::take(&mut *guard) {
            bridge.stop();
        }
    }
}
