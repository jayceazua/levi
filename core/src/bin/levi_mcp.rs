//! Local Model Context Protocol (`MCP`) server for Levi (`levi_mcp`).
//!
//! Supported modes:
//! - Default (no flags): runs completely offline over anonymous `stdin`/`stdout`
//!   pipes with zero open network ports and zero socket files.
//! - `--listen-local <workspace_root>`: binds a kernel-authenticated local channel
//!   (hardened `0600` Unix Domain Socket on macOS/Linux, or owner-only Named Pipe
//!   with `PIPE_REJECT_REMOTE_CLIENTS` on Windows) so multiple local AI tools can
//!   share one workspace session safely.
//! - `--connect-local <workspace_root>`: bridges `stdin`/`stdout` to an already
//!   running Levi local channel for `<workspace_root>`.

use std::env;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::process::ExitCode;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use levi_core::local_ipc::session_broker::{
    MAX_CONCURRENT_LOCAL_AGENTS, serve_verified_connection,
};
use levi_core::local_ipc::{
    LocalEndpoint, LocalIpcServer, LocalIpcStream, MAX_LOCAL_IPC_FRAME_BYTES,
};
use levi_core::mcp_dispatch::handle_jsonrpc_line;

const USAGE_TEXT: &str =
    "Usage: levi_mcp [--listen-local <workspace_root> | --connect-local <workspace_root>]";

fn run_stdio_mode() -> io::Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut stdout_lock = stdout.lock();

    for line_result in stdin.lock().lines() {
        let line = line_result?;
        if let Some(reply) = handle_jsonrpc_line(&line) {
            writeln!(stdout_lock, "{reply}")?;
            stdout_lock.flush()?;
        }
    }
    Ok(())
}

fn run_listen_local(workspace_root: &Path) -> Result<(), String> {
    let endpoint =
        LocalEndpoint::for_workspace(workspace_root).map_err(|error| error.to_string())?;
    let server = LocalIpcServer::bind(endpoint).map_err(|error| error.to_string())?;
    let audit_log_path = workspace_root.join("_levi").join("local_ipc_audit.jsonl");
    let active_clients = Arc::new(AtomicUsize::new(0));

    loop {
        match server.accept_verified() {
            Ok((stream, identity)) => {
                if active_clients.load(Ordering::Acquire) >= MAX_CONCURRENT_LOCAL_AGENTS {
                    drop(stream);
                    eprintln!("levi_mcp rejected local peer: concurrent connection limit reached");
                    continue;
                }
                let counter = Arc::clone(&active_clients);
                let connection_audit_path = audit_log_path.clone();
                counter.fetch_add(1, Ordering::AcqRel);
                std::thread::spawn(move || {
                    serve_verified_connection(stream, &identity, &connection_audit_path);
                    counter.fetch_sub(1, Ordering::AcqRel);
                });
            }
            Err(error) => {
                eprintln!("levi_mcp rejected or failed local peer connection: {error}");
            }
        }
    }
}

fn run_connect_local(workspace_root: &Path) -> Result<(), String> {
    let endpoint =
        LocalEndpoint::for_workspace(workspace_root).map_err(|error| error.to_string())?;
    let mut stream = LocalIpcStream::connect(&endpoint).map_err(|error| error.to_string())?;
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut stdout_lock = stdout.lock();

    for line_result in stdin.lock().lines() {
        let line = line_result.map_err(|error| error.to_string())?;
        if line.trim().is_empty() {
            continue;
        }
        stream
            .write_bounded_line(&line)
            .map_err(|error| error.to_string())?;
        let is_notification = serde_json::from_str::<serde_json::Value>(&line)
            .is_ok_and(|parsed| parsed.get("id").is_none());
        if !is_notification
            && let Some(reply) = stream
                .read_bounded_line(MAX_LOCAL_IPC_FRAME_BYTES)
                .map_err(|error| error.to_string())?
        {
            writeln!(stdout_lock, "{reply}").map_err(|error| error.to_string())?;
            stdout_lock.flush().map_err(|error| error.to_string())?;
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let outcome = match arguments.as_slice() {
        [] => run_stdio_mode().map_err(|error| error.to_string()),
        [flag, workspace] if flag == "--listen-local" => run_listen_local(Path::new(workspace)),
        [flag, workspace] if flag == "--connect-local" => run_connect_local(Path::new(workspace)),
        _ => Err(USAGE_TEXT.into()),
    };

    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
