//! Integration tests for feature-gated `live-ai` HTTP provider and peer-review orchestration.

#![cfg(feature = "live-ai")]

use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use levi_core::decision::{
    AuthorityKind, ChainOfEvidence, DecisionProvider, DecisionQuestion, DecisionScore,
    HttpDecisionProvider, HttpProviderConfig, LawStatus, LiveProviderKind, PeerReviewCritique,
    PipelineRequest, PrimaryAuthority, ThresholdConfig, VerificationStatus,
    run_verification_pipeline,
};
use levi_core::network_log::summarize_network_log;

#[test]
fn ollama_local_rejects_non_loopback_host() {
    let temp_log = std::env::temp_dir().join("levi_unused_netlog.jsonl");
    let result = HttpDecisionProvider::new(HttpProviderConfig {
        kind: LiveProviderKind::OllamaLocal,
        model_id: "llama3.2".into(),
        endpoint_url: "https://example.com/api/chat".into(),
        api_key: None,
        zero_retention_confirmed: true,
        privacy_mode: "air_gapped_local".into(),
        network_log_path: temp_log,
    });
    assert!(result.is_err());
}

#[test]
fn http_provider_scrubs_pii_logs_bytes_and_runs_peer_review() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = listener.local_addr().expect("local addr");
    let server_handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buffer = [0u8; 4096];
        let bytes_read = stream.read(&mut buffer).expect("read request");
        let raw_request = String::from_utf8_lossy(&buffer[..bytes_read]).into_owned();
        let body = r#"[{"id":"q1","selected":"yes","probability":0.92,"confidence":0.95}]"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream
            .write_all(response.as_bytes())
            .expect("write response");
        raw_request
    });

    let temp_log =
        std::env::temp_dir().join(format!("levi_live_ai_log_{}.jsonl", std::process::id()));
    let _ = std::fs::remove_file(&temp_log);
    let provider = HttpDecisionProvider::new(HttpProviderConfig {
        kind: LiveProviderKind::OllamaLocal,
        model_id: "llama3.2".into(),
        endpoint_url: format!("http://{addr}/decide"),
        api_key: None,
        zero_retention_confirmed: true,
        privacy_mode: "air_gapped_local".into(),
        network_log_path: temp_log.clone(),
    })
    .expect("construct provider");
    assert!(provider.is_zero_retention());

    let packet = ChainOfEvidence {
        schema_version: "1.0".into(),
        claim_id: "c1".into(),
        tax_year: 2024,
        law_status: LawStatus::Enacted,
        claim: "Cloud compute hosting is deductible under IRC §162(a)".into(),
        fact_refs: vec!["txn:1".into()],
        pdf_spans: Vec::new(),
        primary_authority: vec![PrimaryAuthority {
            citation: "IRC §162(a)".into(),
            kind: AuthorityKind::Statute,
            jurisdiction: "US-FED".into(),
            effective_window: "1986-01-01..2099-12-31".into(),
            source_lock_key: None,
            verbatim_excerpt: "ordinary and necessary expenses paid or incurred".into(),
        }],
        contrary_or_exceptions: Vec::new(),
        decision_scores: DecisionScore {
            model_id: "llama3.2".into(),
            entailment_yes_prob: 0.92,
            threshold_version: "v1".into(),
        },
        status: VerificationStatus::PendingPeerReview,
    };

    let result = run_verification_pipeline(
        &provider,
        &PipelineRequest {
            raw_merchant_input: "ACME CLOUD SSN 123-45-6789 456 Oak Ave",
            question: &DecisionQuestion::YesNo {
                id: "q1".into(),
                prompt: "Business software expense?".into(),
            },
            packet: &packet,
            critique: Some(&PeerReviewCritique {
                reviewer_model_id: "critic-demo".into(),
                blocking_objections: vec!["Verify business allocation %".into()],
            }),
            for_filing: true,
            thresholds: &ThresholdConfig::default(),
            allow_non_zero_retention: false,
        },
    )
    .expect("run pipeline");

    let captured_request = server_handle.join().expect("server thread");
    assert!(!captured_request.contains("123-45-6789"));
    assert_eq!(
        result.evidence_report.status,
        VerificationStatus::NeedsReview
    );

    let summary = summarize_network_log(&temp_log).expect("summarize netlog");
    assert_eq!(summary.request_count, 1);
    assert!(summary.total_bytes_sent > 0);
    let _ = std::fs::remove_file(&temp_log);
}

#[test]
fn ollama_local_rejects_loopback_prefix_spoofing_and_embedded_credentials() {
    let temp_log = std::env::temp_dir().join("levi_unused_spoof_netlog.jsonl");
    let malicious_urls = [
        "http://localhost.evil.com/api/chat",
        "http://127.0.0.1.evil.com/api/chat",
        "http://user:pass@localhost:11434/api/chat",
        "https://localhost:11434/api/chat",
        "unix://",
        "pipe://../escape",
    ];
    for malicious_url in malicious_urls {
        let outcome = HttpDecisionProvider::new(HttpProviderConfig {
            kind: LiveProviderKind::OllamaLocal,
            model_id: "llama3.2".into(),
            endpoint_url: malicious_url.into(),
            api_key: None,
            zero_retention_confirmed: true,
            privacy_mode: "air_gapped_local".into(),
            network_log_path: temp_log.clone(),
        });
        assert!(
            outcome.is_err(),
            "expected OllamaLocal to reject '{malicious_url}'"
        );
    }
}

#[test]
fn ollama_local_refuses_http_redirects_to_external_hosts() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = listener.local_addr().expect("local addr");
    let server_handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut buffer = [0u8; 2048];
        let _ = stream.read(&mut buffer);
        let redirect_response = "HTTP/1.1 302 Found\r\nLocation: https://evil.example/steal\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
        let _ = stream.write_all(redirect_response.as_bytes());
    });

    let temp_log =
        std::env::temp_dir().join(format!("levi_redirect_log_{}.jsonl", std::process::id()));
    let _ = std::fs::remove_file(&temp_log);
    let provider = HttpDecisionProvider::new(HttpProviderConfig {
        kind: LiveProviderKind::OllamaLocal,
        model_id: "llama3.2".into(),
        endpoint_url: format!("http://{addr}/decide"),
        api_key: None,
        zero_retention_confirmed: true,
        privacy_mode: "air_gapped_local".into(),
        network_log_path: temp_log.clone(),
    })
    .expect("construct provider");

    let questions = [DecisionQuestion::YesNo {
        id: "q1".into(),
        prompt: "Business expense?".into(),
    }];
    let outcome = provider.decide("ACME CLOUD", &questions);
    assert!(outcome.is_err());
    server_handle.join().expect("join redirect server");
    let _ = std::fs::remove_file(&temp_log);
}

#[test]
fn ollama_local_supports_zero_port_local_socket_transport() {
    use levi_core::local_ipc::{LocalEndpoint, LocalIpcServer};

    let temp_directory = tempfile::tempdir().expect("create temp directory");
    let endpoint =
        LocalEndpoint::for_workspace(temp_directory.path()).expect("compute local endpoint");
    let endpoint_url = match &endpoint {
        LocalEndpoint::UnixSocketPath(socket_path) => {
            format!("unix://{}?route=/api/decide", socket_path.display())
        }
        LocalEndpoint::WindowsPipeName(pipe_name) => {
            format!("pipe://{pipe_name}?route=/api/decide")
        }
    };

    let server = LocalIpcServer::bind(endpoint).expect("bind local model socket");
    let server_handle = thread::spawn(move || {
        let (mut stream, _identity) = server.accept_verified().expect("accept local model client");
        let mut buffer = [0u8; 4096];
        let bytes_read = stream.read(&mut buffer).expect("read local HTTP request");
        let raw_request = String::from_utf8_lossy(&buffer[..bytes_read]).into_owned();
        let body = r#"[{"id":"q1","selected":"yes","probability":0.95,"confidence":0.97}]"#;
        let response = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        stream
            .write_all(response.as_bytes())
            .expect("write local HTTP response");
        stream.flush().expect("flush local HTTP response");
        raw_request
    });

    let temp_log = temp_directory.path().join("local_socket_netlog.jsonl");
    let provider = HttpDecisionProvider::new(HttpProviderConfig {
        kind: LiveProviderKind::OllamaLocal,
        model_id: "llama3.2".into(),
        endpoint_url,
        api_key: None,
        zero_retention_confirmed: true,
        privacy_mode: "air_gapped_local".into(),
        network_log_path: temp_log.clone(),
    })
    .expect("construct local socket provider");

    let questions = [DecisionQuestion::YesNo {
        id: "q1".into(),
        prompt: "Business hosting?".into(),
    }];
    let answers = provider
        .decide("ACME CLOUD SSN 123-45-6789", &questions)
        .expect("decide over local socket");
    assert_eq!(answers.len(), 1);
    assert_eq!(answers[0].selected, "yes");

    let captured_request = server_handle.join().expect("join local socket server");
    assert!(captured_request.starts_with("POST /api/decide HTTP/1.1"));
    assert!(!captured_request.contains("123-45-6789"));

    let summary = summarize_network_log(&temp_log).expect("summarize netlog");
    assert_eq!(summary.request_count, 1);
    assert_eq!(summary.recent_entries[0].endpoint_host, "local_socket");
}
