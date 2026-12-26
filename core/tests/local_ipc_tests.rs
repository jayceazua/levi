//! Cross-OS integration and security tests for `levi_core::local_ipc`.

use std::io::Cursor;
#[cfg(unix)]
use std::path::PathBuf;
use std::thread;

use levi_core::local_ipc::session_broker::{RunningLocalBridge, VaultSessionState};
use levi_core::local_ipc::{
    LocalEndpoint, LocalIpcServer, LocalIpcStream, LocalTransportKind, MAX_LOCAL_IPC_FRAME_BYTES,
    read_bounded_line_from_buf_read, send_local_http_json_post, validate_windows_pipe_name,
};
use serde_json::Value;

#[test]
fn windows_pipe_name_validation_rejects_traversal_and_separators() {
    assert!(validate_windows_pipe_name("levi-abcdef123456").is_ok());
    assert!(validate_windows_pipe_name("").is_err());
    assert!(validate_windows_pipe_name("../escape").is_err());
    assert!(validate_windows_pipe_name(r"sub\pipe").is_err());
    assert!(validate_windows_pipe_name("sub/pipe").is_err());
    assert!(validate_windows_pipe_name("bad\nname").is_err());
}

#[test]
fn bounded_line_reader_rejects_oversized_frames_and_reads_multi_frame_chunks() {
    let oversized_payload = format!("{}\n", "A".repeat(256));
    let mut oversized_cursor = Cursor::new(oversized_payload.into_bytes());
    assert!(read_bounded_line_from_buf_read(&mut oversized_cursor, 64).is_err());

    let mut multi_cursor = Cursor::new(b"first-frame\r\nsecond-frame\n".to_vec());
    assert_eq!(
        read_bounded_line_from_buf_read(&mut multi_cursor, 64).expect("read first"),
        Some("first-frame".into())
    );
    assert_eq!(
        read_bounded_line_from_buf_read(&mut multi_cursor, 64).expect("read second"),
        Some("second-frame".into())
    );
    assert_eq!(
        read_bounded_line_from_buf_read(&mut multi_cursor, 64).expect("read eof"),
        None
    );
}

#[test]
fn local_http_post_rejects_request_line_whitespace_and_control_smuggling() {
    let endpoint = LocalEndpoint::WindowsPipeName("levi-unused-test".into());
    assert!(send_local_http_json_post(&endpoint, "/decide HTTP/1.1", b"{}", None).is_err());
    assert!(send_local_http_json_post(&endpoint, "/decide\r\nHost: evil", b"{}", None).is_err());
    assert!(send_local_http_json_post(&endpoint, "/decide", b"{}", Some("tok\r\nX: y")).is_err());
}

#[test]
fn vault_session_stays_unlocked_until_explicit_lock() {
    let session = VaultSessionState::new_locked();
    assert!(!session.is_unlocked());
    assert!(session.with_key(|_| Ok(())).is_err());

    let sample_key = [42u8; 32];
    session.unlock(sample_key).expect("unlock session");
    assert!(session.is_unlocked());

    let observed_first_byte = session
        .with_key(|key_bytes| Ok(key_bytes[0]))
        .expect("read unlocked key");
    assert_eq!(observed_first_byte, 42);

    session.lock().expect("lock session");
    assert!(!session.is_unlocked());
    assert!(session.with_key(|_| Ok(())).is_err());
}

#[test]
fn running_local_bridge_serves_verified_mcp_round_trip_and_writes_audit_log() {
    let temp_directory = tempfile::tempdir().expect("create temp workspace");
    let workspace_root = temp_directory.path().to_path_buf();
    std::fs::create_dir_all(workspace_root.join("_levi")).expect("create _levi directory");

    let endpoint = LocalEndpoint::for_workspace(&workspace_root).expect("compute endpoint");
    let mut bridge =
        RunningLocalBridge::start(endpoint.clone(), &workspace_root).expect("start local bridge");

    let mut client = LocalIpcStream::connect(&endpoint).expect("connect verified client");
    client
        .write_bounded_line(r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#)
        .expect("send initialize");
    let init_reply = client
        .read_bounded_line(MAX_LOCAL_IPC_FRAME_BYTES)
        .expect("read init reply")
        .expect("non-empty init reply");
    let init_json: Value = serde_json::from_str(&init_reply).expect("parse init json");
    assert_eq!(init_json["id"], 1);
    assert_eq!(init_json["result"]["serverInfo"]["name"], "levi-mcp");

    client
        .write_bounded_line(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#)
        .expect("send tools/list");
    let tools_reply = client
        .read_bounded_line(MAX_LOCAL_IPC_FRAME_BYTES)
        .expect("read tools reply")
        .expect("non-empty tools reply");
    let tools_json: Value = serde_json::from_str(&tools_reply).expect("parse tools json");
    let tools_array = tools_json["result"]["tools"]
        .as_array()
        .expect("tools array");
    assert!(tools_array.len() >= 6);

    drop(client);
    bridge.stop();

    let audit_log_path = workspace_root.join("_levi").join("local_ipc_audit.jsonl");
    let audit_text = std::fs::read_to_string(&audit_log_path).expect("read local ipc audit log");
    assert!(audit_text.contains("\"rpc_method\":\"initialize\""));
    assert!(audit_text.contains("\"rpc_method\":\"tools/list\""));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let audit_mode = std::fs::symlink_metadata(&audit_log_path)
            .expect("stat audit log")
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(audit_mode, 0o600);
    }
}

#[cfg(unix)]
#[test]
fn unix_socket_enforces_0700_0600_short_paths_peercred_and_rejects_symlinks() {
    use std::os::unix::fs::{PermissionsExt, symlink};

    use levi_core::local_ipc::MAX_UNIX_SOCKET_PATH_BYTES;

    let deep_workspace = PathBuf::from(format!(
        "/tmp/{}/workspace",
        "very-long-segment-".repeat(12)
    ));
    let hashed_endpoint =
        LocalEndpoint::for_workspace(&deep_workspace).expect("hash deep workspace path");
    let LocalEndpoint::UnixSocketPath(hashed_path) = hashed_endpoint else {
        panic!("expected UnixSocketPath on Unix");
    };
    assert!(
        hashed_path.as_os_str().len() <= MAX_UNIX_SOCKET_PATH_BYTES,
        "socket path exceeded macOS safe limit: {}",
        hashed_path.display()
    );

    let temp_directory = tempfile::tempdir().expect("create temp directory");
    let private_directory = temp_directory.path().join("run");
    let socket_path = private_directory.join("levi-test.sock");
    let endpoint = LocalEndpoint::UnixSocketPath(socket_path.clone());

    let server = LocalIpcServer::bind(endpoint.clone()).expect("bind unix server");
    let directory_mode = std::fs::symlink_metadata(&private_directory)
        .expect("stat private directory")
        .permissions()
        .mode()
        & 0o777;
    let socket_mode = std::fs::symlink_metadata(&socket_path)
        .expect("stat socket file")
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(directory_mode, 0o700);
    assert_eq!(socket_mode, 0o600);

    let duplicate_endpoint = endpoint.clone();
    let accept_thread = thread::spawn(move || {
        let (_stream, identity) = server.accept_verified().expect("accept verified unix peer");
        // Duplicate bind against an active listener must fail closed.
        assert!(LocalIpcServer::bind(duplicate_endpoint).is_err());
        identity
    });
    let _client = LocalIpcStream::connect(&endpoint).expect("connect to unix socket");
    let verified_identity = accept_thread.join().expect("join accept thread");
    assert_eq!(
        verified_identity.transport_kind,
        LocalTransportKind::UnixDomainSocket
    );
    assert_ne!(verified_identity.os_user_id, "");

    // Dropping the server cleans up the socket file.
    assert!(!socket_path.exists());

    // Symlink planted at socket path must be rejected on both bind and connect.
    let decoy_target = temp_directory.path().join("decoy.txt");
    std::fs::write(&decoy_target, "decoy").expect("write decoy");
    let symlink_socket = private_directory.join("symlink.sock");
    symlink(&decoy_target, &symlink_socket).expect("create symlink");
    let symlink_endpoint = LocalEndpoint::UnixSocketPath(symlink_socket);
    assert!(LocalIpcServer::bind(symlink_endpoint.clone()).is_err());
    assert!(LocalIpcStream::connect(&symlink_endpoint).is_err());
}

#[cfg(windows)]
#[test]
fn windows_named_pipe_blocks_duplicate_bind_and_verifies_owner_connection() {
    let pipe_name = format!("levi-test-pipe-{}", std::process::id());
    let endpoint = LocalEndpoint::WindowsPipeName(pipe_name);
    let server = LocalIpcServer::bind(endpoint.clone()).expect("bind hardened windows pipe");

    // FILE_FLAG_FIRST_PIPE_INSTANCE must block a second listener squatting the same pipe name.
    assert!(LocalIpcServer::bind(endpoint.clone()).is_err());

    let accept_thread = thread::spawn(move || {
        let (_stream, identity) = server
            .accept_verified()
            .expect("accept verified windows peer");
        identity
    });
    let _client = LocalIpcStream::connect(&endpoint).expect("connect to windows pipe");
    let verified_identity = accept_thread.join().expect("join accept thread");
    assert_eq!(
        verified_identity.transport_kind,
        LocalTransportKind::WindowsNamedPipe
    );
    assert!(verified_identity.process_id.is_some());
}
