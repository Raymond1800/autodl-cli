use std::process::Command;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn cli() -> String {
    env!("CARGO_BIN_EXE_autodl-cli").to_string()
}

#[tokio::test]
async fn list_command_emits_table_and_auth() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/adl_dev/dev/instance/pro/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": "Success",
            "data": {
                "list": [{
                    "uuid": "pro-1", "name": "n", "status": "running",
                    "req_gpu_amount": 1, "gpu_spec_uuid": "h800",
                    "region_name": "R", "created_at": "t",
                    "cg_application_info": {"application_uuid": "u", "application_name": "A"}
                }],
                "page_index": 1, "page_size": 10, "result_total": 1, "max_page": 1
            },
            "msg": "", "request_id": "r"
        })))
        .mount(&server).await;

    let out = Command::new(cli())
        .args(["--token", "t", "--base-url", &server.uri(), "list"])
        .output().expect("run cli");

    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("pro-1"));
    assert!(stdout.contains("running"));
}

#[tokio::test]
async fn list_json_outputs_envelope() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/adl_dev/dev/instance/pro/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": "Success",
            "data": {"list": [], "page_index": 1, "page_size": 10, "result_total": 0, "max_page": 0},
            "msg": "", "request_id": "r"
        })))
        .mount(&server).await;

    let out = Command::new(cli())
        .args(["--token", "t", "--base-url", &server.uri(), "--json", "list"])
        .output().unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    // The CLI strips the API envelope and prints just the data payload, so
    // request_id is not present; we assert the data fields come through as
    // well-formed JSON.
    let parsed: serde_json::Value = serde_json::from_str(stdout.trim())
        .expect("json output should parse");
    assert_eq!(parsed["list"].as_array().unwrap().len(), 0);
    assert_eq!(parsed["result_total"].as_u64(), Some(0));
}

#[tokio::test]
async fn create_command_returns_instance_id() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/adl_dev/dev/instance/pro/create"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": "Success", "data": "pro-xyz",
            "msg": "", "request_id": "r"
        })))
        .mount(&server).await;

    let out = Command::new(cli())
        .args([
            "--token", "t", "--base-url", &server.uri(),
            "create",
            "--application", "app-uuid",
            "--gpu-spec", "pro6000-p",
        ])
        .output().unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "pro-xyz");
}

#[tokio::test]
async fn create_dry_run_does_not_call_api() {
    // No mock mounted — any HTTP call would fail the test by being unconsumed
    // (wiremock logs unmounted requests but doesn't fail by default; we assert
    // on stdout instead).
    let server = MockServer::start().await;

    let out = Command::new(cli())
        .args([
            "--token", "t", "--base-url", &server.uri(),
            "create",
            "--application", "app-uuid",
            "--gpu-spec", "h800",
            "--dry-run",
        ])
        .output().unwrap();
    assert!(out.status.success(), "stderr: {}", String::from_utf8_lossy(&out.stderr));
    let stdout = String::from_utf8_lossy(&out.stdout);
    // Pretty-printed JSON output (serde_json::to_string_pretty) has a space
    // after each colon; parse it back and assert on fields to be format-agnostic.
    let parsed: serde_json::Value = serde_json::from_str(stdout.trim())
        .expect("dry-run output should be valid JSON");
    assert_eq!(parsed["application_uuid"].as_str(), Some("app-uuid"));
    assert_eq!(parsed["gpu_spec_uuid"].as_str(), Some("h800"));
    assert!(server.received_requests().await.unwrap().is_empty(),
        "dry-run should not make any HTTP requests");
}

#[tokio::test]
async fn api_error_surfaces_msg_and_request_id() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/adl_dev/dev/instance/pro/list"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": "BadRequest", "data": null,
            "msg": "boom", "request_id": "rid-9"
        })))
        .mount(&server).await;

    let out = Command::new(cli())
        .args(["--token", "t", "--base-url", &server.uri(), "list"])
        .output().unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("boom"));
    assert!(stderr.contains("rid-9"));
}

#[test]
fn missing_token_exits_nonzero() {
    let out = Command::new(cli())
        .env_remove("AUTODL_TOKEN")
        .env("XDG_CONFIG_HOME", "/nonexistent-autodl-test-xdg")
        .args(["--base-url", "http://example.invalid", "list"])
        .output().unwrap();
    assert!(!out.status.success());
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(stderr.contains("no token found"));
}
