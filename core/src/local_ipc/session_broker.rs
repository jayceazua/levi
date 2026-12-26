//! Local multi-agent session broker and `zeroize`-backed in-RAM vault lock state.
//!
//! Keeps unlocked vault keys strictly in RAM until the user explicitly clicks
//! Lock or closes Levi (no unexpected mid-session timeout), wiping key bytes
//! deterministically on drop. Dispatches JSON-RPC 2.0 requests from verified
//! same-user local peers directly into [`crate::mcp_dispatch::handle_jsonrpc_line`]
//! and logs metadata-only peer audit records to `_levi/local_ipc_audit.jsonl`.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::error::{LeviError, Result};
use crate::mcp_dispatch::handle_jsonrpc_line;
use crate::pii_vault::VAULT_KEY_LEN_BYTES;

use super::{
    LocalEndpoint, LocalIpcServer, LocalIpcStream, LocalTransportKind, MAX_LOCAL_IPC_FRAME_BYTES,
    VerifiedPeerIdentity,
};

/// Plain-English transport description shown in the desktop Privacy & AI UI.
pub const PRIVATE_LOCAL_TRANSPORT_LABEL: &str = "Private to your account · No open network ports";

/// Maximum concurrent verified local AI agent connections served per workspace bridge.
pub const MAX_CONCURRENT_LOCAL_AGENTS: usize = 32;

const ACCEPT_POLL_SLEEP_MS: u64 = 25;
const AUDIT_LOG_FILENAME: &str = "local_ipc_audit.jsonl";
#[cfg(unix)]
const OWNER_AUDIT_FILE_MODE: u32 = 0o600;

/// RAII guard that decrements the active agent counter even if a connection handler unwinds.
struct ConnectedAgentGuard {
    counter: Arc<AtomicUsize>,
}

impl ConnectedAgentGuard {
    fn try_acquire(counter: &Arc<AtomicUsize>) -> Option<Self> {
        let mut current = counter.load(Ordering::Acquire);
        loop {
            if current >= MAX_CONCURRENT_LOCAL_AGENTS {
                return None;
            }
            match counter.compare_exchange_weak(
                current,
                current + 1,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => {
                    return Some(Self {
                        counter: Arc::clone(counter),
                    });
                }
                Err(observed) => current = observed,
            }
        }
    }
}

impl Drop for ConnectedAgentGuard {
    fn drop(&mut self) {
        self.counter.fetch_sub(1, Ordering::AcqRel);
    }
}

/// In-RAM unlocked vault session that stays unlocked until explicitly locked or dropped.
///
/// Key bytes live inside [`Zeroizing`] so memory is deterministically wiped on
/// lock or app exit.
#[derive(Default)]
pub struct VaultSessionState {
    unlocked_key: Mutex<Option<Zeroizing<[u8; VAULT_KEY_LEN_BYTES]>>>,
}

impl VaultSessionState {
    /// Creates a new locked vault session.
    #[must_use]
    pub fn new_locked() -> Self {
        Self::default()
    }

    /// Stores an unlocked 32-byte derived key in RAM until [`Self::lock`] or drop.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::LocalIpc`] if the session lock is poisoned.
    pub fn unlock(&self, derived_key: [u8; VAULT_KEY_LEN_BYTES]) -> Result<()> {
        let mut guard = self
            .unlocked_key
            .lock()
            .map_err(|_| LeviError::LocalIpc("vault session mutex poisoned".into()))?;
        *guard = Some(Zeroizing::new(derived_key));
        Ok(())
    }

    /// Returns `true` when the vault session currently holds an unlocked key in RAM.
    #[must_use]
    pub fn is_unlocked(&self) -> bool {
        self.unlocked_key.lock().is_ok_and(|guard| guard.is_some())
    }

    /// Immediately locks the session and wipes the derived key from RAM.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::LocalIpc`] if the session lock is poisoned.
    pub fn lock(&self) -> Result<()> {
        let mut guard = self
            .unlocked_key
            .lock()
            .map_err(|_| LeviError::LocalIpc("vault session mutex poisoned".into()))?;
        *guard = None;
        Ok(())
    }

    /// Executes `operation` with read-only access to the unlocked 32-byte key.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::PrivacyViolation`] if the vault session is currently locked,
    /// or [`LeviError::LocalIpc`] if the mutex is poisoned.
    pub fn with_key<OutputType>(
        &self,
        operation: impl FnOnce(&[u8; VAULT_KEY_LEN_BYTES]) -> Result<OutputType>,
    ) -> Result<OutputType> {
        let guard = self
            .unlocked_key
            .lock()
            .map_err(|_| LeviError::LocalIpc("vault session mutex poisoned".into()))?;
        let key_ref = guard.as_ref().ok_or_else(|| {
            LeviError::PrivacyViolation("vault session is locked; unlock Levi first".into())
        })?;
        operation(key_ref)
    }
}

/// Metadata-only audit entry persisted to `_levi/local_ipc_audit.jsonl` (zero PII).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalIpcAuditEntry {
    /// RFC 3339 UTC timestamp.
    pub timestamp: String,
    /// OS-native local transport used.
    pub transport_kind: LocalTransportKind,
    /// Verified OS user identifier.
    pub os_user_id: String,
    /// Optional peer process ID.
    pub process_id: Option<u32>,
    /// JSON-RPC method invoked (e.g. `"tools/call"`).
    pub rpc_method: String,
}

/// Snapshot status of the optional local multi-agent bridge for a workspace.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalBridgeStatus {
    /// Whether the local multi-agent channel is currently active.
    pub enabled: bool,
    /// Plain-English summary suitable for desktop UI display.
    pub transport_label: String,
    /// Number of currently connected verified local AI tool clients.
    pub connected_agents_count: usize,
    /// Whether the workspace vault stays unlocked until lock or app exit.
    pub stays_unlocked_until_close: bool,
}

/// Running background handle for a verified local IPC MCP session broker.
pub struct RunningLocalBridge {
    endpoint: LocalEndpoint,
    stop_flag: Arc<AtomicBool>,
    connected_agents: Arc<AtomicUsize>,
    accept_thread: Option<JoinHandle<()>>,
}

impl RunningLocalBridge {
    /// Starts a background listener serving JSON-RPC 2.0 MCP requests over `endpoint`.
    ///
    /// # Errors
    ///
    /// Returns [`LeviError::LocalIpc`] if binding the hardened OS-native endpoint fails.
    pub fn start(endpoint: LocalEndpoint, workspace_root: &Path) -> Result<Self> {
        let server = LocalIpcServer::bind(endpoint.clone())?;
        server.set_nonblocking(true)?;
        let stop_flag = Arc::new(AtomicBool::new(false));
        let connected_agents = Arc::new(AtomicUsize::new(0));
        let thread_stop = Arc::clone(&stop_flag);
        let thread_connected = Arc::clone(&connected_agents);
        let audit_log_path = workspace_root.join("_levi").join(AUDIT_LOG_FILENAME);

        let accept_thread = thread::spawn(move || {
            while !thread_stop.load(Ordering::Acquire) {
                match server.accept_verified() {
                    Ok((stream, identity)) => {
                        let Some(agent_guard) = ConnectedAgentGuard::try_acquire(&thread_connected)
                        else {
                            drop(stream);
                            continue;
                        };
                        let client_audit_path = audit_log_path.clone();
                        thread::spawn(move || {
                            let _active_guard = agent_guard;
                            serve_verified_connection(stream, &identity, &client_audit_path);
                        });
                    }
                    Err(_) => {
                        thread::sleep(Duration::from_millis(ACCEPT_POLL_SLEEP_MS));
                    }
                }
            }
        });

        Ok(Self {
            endpoint,
            stop_flag,
            connected_agents,
            accept_thread: Some(accept_thread),
        })
    }

    /// Returns the bound local endpoint.
    #[must_use]
    pub const fn endpoint(&self) -> &LocalEndpoint {
        &self.endpoint
    }

    /// Returns the number of currently connected verified local clients.
    #[must_use]
    pub fn connected_agents_count(&self) -> usize {
        self.connected_agents.load(Ordering::Acquire)
    }

    /// Returns a plain-English status snapshot for UI display.
    #[must_use]
    pub fn status(&self) -> LocalBridgeStatus {
        LocalBridgeStatus {
            enabled: true,
            transport_label: PRIVATE_LOCAL_TRANSPORT_LABEL.into(),
            connected_agents_count: self.connected_agents_count(),
            stays_unlocked_until_close: true,
        }
    }

    /// Cleanly stops the background accept loop and removes the local endpoint.
    pub fn stop(&mut self) {
        self.stop_flag.store(true, Ordering::Release);
        if let Some(handle) = self.accept_thread.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for RunningLocalBridge {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Serves one already-authenticated local connection until EOF or error.
pub fn serve_verified_connection(
    mut stream: LocalIpcStream,
    identity: &VerifiedPeerIdentity,
    audit_log_path: &Path,
) {
    while let Ok(Some(line)) = stream.read_bounded_line(MAX_LOCAL_IPC_FRAME_BYTES) {
        let rpc_method = extract_jsonrpc_method(&line);
        let _ = append_audit_entry(audit_log_path, identity, &rpc_method);
        if let Some(reply) = handle_jsonrpc_line(&line)
            && stream.write_bounded_line(&reply).is_err()
        {
            break;
        }
    }
}

fn extract_jsonrpc_method(raw_line: &str) -> String {
    serde_json::from_str::<serde_json::Value>(raw_line)
        .ok()
        .and_then(|parsed| {
            parsed
                .get("method")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned)
        })
        .unwrap_or_else(|| "unknown".into())
}

fn append_audit_entry(
    audit_log_path: &Path,
    identity: &VerifiedPeerIdentity,
    rpc_method: &str,
) -> Result<()> {
    let Some(parent_directory) = audit_log_path.parent() else {
        return Ok(());
    };
    if !parent_directory.exists() {
        return Ok(());
    }
    let entry = LocalIpcAuditEntry {
        timestamp: chrono::Utc::now().to_rfc3339(),
        transport_kind: identity.transport_kind,
        os_user_id: identity.os_user_id.clone(),
        process_id: identity.process_id,
        rpc_method: rpc_method.to_owned(),
    };
    let encoded = serde_json::to_string(&entry).map_err(|error| {
        LeviError::LocalIpc(format!("failed serializing local IPC audit entry: {error}"))
    })?;
    let mut file_options = OpenOptions::new();
    file_options.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        file_options.mode(OWNER_AUDIT_FILE_MODE);
    }
    let mut file = file_options
        .open(audit_log_path)
        .map_err(|error| LeviError::Io {
            path: audit_log_path.to_path_buf(),
            source: error,
        })?;
    writeln!(file, "{encoded}").map_err(|error| LeviError::Io {
        path: audit_log_path.to_path_buf(),
        source: error,
    })
}
