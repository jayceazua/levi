//! Integration tests for Tauri local multi-agent bridge lifecycle commands.

use levi_core::local_ipc::{LocalEndpoint, LocalIpcStream, MAX_LOCAL_IPC_FRAME_BYTES};
use levi_desktop_lib::local_bridge::{
    get_local_agent_bridge_status, set_local_agent_bridge_enabled, shutdown_all_local_bridges,
};
use serde_json::Value;

#[test]
fn tauri_local_bridge_starts_serves_verified_client_and_cleans_up_on_disable() {
    let temp_directory = tempfile::tempdir().expect("create temp workspace");
    let root_text = temp_directory.path().to_string_lossy().into_owned();

    let initial_status =
        get_local_agent_bridge_status(root_text.clone()).expect("read initial bridge status");
    assert!(!initial_status.enabled);
    assert!(initial_status.stays_unlocked_until_close);

    let enabled_status =
        set_local_agent_bridge_enabled(root_text.clone(), true).expect("enable local bridge");
    assert!(enabled_status.enabled);

    let endpoint = LocalEndpoint::for_workspace(temp_directory.path()).expect("compute endpoint");
    let mut client = LocalIpcStream::connect(&endpoint).expect("connect to tauri bridge");
    client
        .write_bounded_line(r#"{"jsonrpc":"2.0","id":7,"method":"tools/list","params":{}}"#)
        .expect("send tools/list");
    let reply_text = client
        .read_bounded_line(MAX_LOCAL_IPC_FRAME_BYTES)
        .expect("read tools/list reply")
        .expect("non-empty reply");
    let reply_json: Value = serde_json::from_str(&reply_text).expect("parse reply");
    assert_eq!(reply_json["id"], 7);
    drop(client);

    let disabled_status =
        set_local_agent_bridge_enabled(root_text, false).expect("disable local bridge");
    assert!(!disabled_status.enabled);
    shutdown_all_local_bridges();
}
