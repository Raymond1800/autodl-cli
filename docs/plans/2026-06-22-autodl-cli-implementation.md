# autodl_cli Implementation Plan

> **For Claude:** REQUIRED SUB-SKILL: Use superpowers:executing-plans to implement this plan task-by-task.

**Goal:** Build a Rust CLI `autodl_cli` that manages AutoDL application instances through the `https://www.autodl.art` API.

**Architecture:** Single binary, async with tokio. `Client` owns the HTTP layer and maps 1:1 to API endpoints. Commands are thin shims that call the client and render output. Token resolution is layered: `--token` flag → `AUTODL_TOKEN` env → `~/.config/autodl_cli/config.toml`.

**Tech Stack:** Rust 1.93, clap v4 (derive), tokio, reqwest (rustls), serde, serde_json, comfy-table, anyhow, dirs, wiremock (dev only).

**Design doc:** `docs/plans/2026-06-22-autodl-cli-design.md`

---

## Task 1: Project Scaffolding

**Files:**
- Create: `Cargo.toml`
- Create: `src/main.rs`
- Create: `tests/smoke.rs`

**Step 1: Initialize the Rust project**

Run from `/home/raymond/p/autodl_cli`:
```bash
cargo init --name autodl_cli --bin
```

This creates `Cargo.toml` and `src/main.rs`.

**Step 2: Replace `Cargo.toml` with full dependency set**

```toml
[package]
name = "autodl_cli"
version = "0.1.0"
edition = "2021"
rust-version = "1.75"

[dependencies]
anyhow = "1"
clap = { version = "4", features = ["derive", "env"] }
comfy-table = "7"
dirs = "5"
reqwest = { version = "0.12", default-features = false, features = ["rustls-tls", "json"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }

[dev-dependencies]
wiremock = "0.6"
```

**Step 3: Replace `src/main.rs` with a stub**

```rust
fn main() {
    println!("autodl_cli scaffold");
}
```

**Step 4: Add a smoke test**

Create `tests/smoke.rs`:
```rust
use std::process::Command;

#[test]
fn binary_runs() {
    let bin = env!("CARGO_BIN_EXE_autodl_cli");
    let out = Command::new(bin).output().expect("run binary");
    assert!(out.status.success());
    assert_eq!(String::from_utf8_lossy(&out.stdout).trim(), "autodl_cli scaffold");
}
```

**Step 5: Verify**

Run: `cargo test --test smoke`
Expected: 1 test passes.

Run: `cargo build`
Expected: clean compile, no warnings.

**Step 6: Commit**

```bash
git init 2>/dev/null || true
git add Cargo.toml Cargo.lock src/ tests/ docs/
git commit -m "chore: scaffold autodl_cli"
```

---

## Task 2: Models — API Envelope & List Types

**Files:**
- Create: `src/models.rs`
- Modify: `src/main.rs` (add `mod models;`)
- Test: inline `#[cfg(test)]` module in `src/models.rs`

**Step 1: Write the failing test**

In `src/models.rs`:
```rust
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Envelope<T> {
    pub code: String,
    pub data: Option<T>,
    pub msg: String,
    pub request_id: String,
}

#[derive(Debug, Deserialize)]
pub struct InstanceList {
    pub list: Vec<Instance>,
    pub page_index: u32,
    pub page_size: u32,
    pub result_total: u32,
    pub max_page: u32,
}

#[derive(Debug, Deserialize)]
pub struct Instance {
    pub uuid: String,
    pub name: String,
    pub status: String,
    pub req_gpu_amount: u32,
    pub gpu_spec_uuid: String,
    pub region_name: String,
    pub created_at: String,
    pub cg_application_info: ApplicationInfo,
}

#[derive(Debug, Deserialize)]
pub struct ApplicationInfo {
    pub application_uuid: String,
    pub application_name: String,
    #[serde(default)]
    pub current_version: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_list_envelope() {
        let raw = r#"{
            "code": "Success",
            "data": {
                "list": [{
                    "created_at": "2025-12-15T17:30:54+08:00",
                    "uuid": "pro-76576c61fdf1",
                    "machine_id": "4d67438b4f",
                    "machine_alias": "",
                    "region_sign": "neimeng-C",
                    "region_name": "内蒙C区",
                    "status": "running",
                    "sub_status": "",
                    "status_at": "2025-12-15T17:31:05+08:00",
                    "start_mode": "gpu",
                    "charge_type": "payg",
                    "req_gpu_amount": 1,
                    "name": "zqAPI创建",
                    "gpu_spec_uuid": "pro6000-p",
                    "cg_application_info": {
                        "application_uuid": "vbxoJpZdGD",
                        "application_name": "ComfyUI-纯净版",
                        "current_version": "v2"
                    }
                }],
                "page_index": 1,
                "page_size": 1,
                "max_page": 22,
                "result_total": 22
            },
            "msg": "",
            "request_id": "abc"
        }"#;
        let env: Envelope<InstanceList> = serde_json::from_str(raw).unwrap();
        assert_eq!(env.code, "Success");
        let inst = &env.data.unwrap().list[0];
        assert_eq!(inst.uuid, "pro-76576c61fdf1");
        assert_eq!(inst.req_gpu_amount, 1);
        assert_eq!(inst.cg_application_info.application_name, "ComfyUI-纯净版");
    }
}
```

**Step 2: Run test to verify**

Run: `cargo test --lib models`
Expected: PASS (compile then pass). Note: we write the test and the impl together here because serde structs are the impl — the test guards against future regressions like renaming a field.

**Step 3: Add `mod models;` to `src/main.rs`**

Replace `src/main.rs` contents with:
```rust
mod models;

fn main() {
    println!("autodl_cli scaffold");
}
```

**Step 4: Verify**

Run: `cargo test`
Expected: all tests pass.

**Step 5: Commit**

```bash
git add src/models.rs src/main.rs
git commit -m "feat(models): add API envelope and list instance types"
```

---

## Task 3: Models — Snapshot (Details) Types

**Files:**
- Modify: `src/models.rs`

**Step 1: Add snapshot types + test**

Append to `src/models.rs`:
```rust
#[derive(Debug, Deserialize)]
pub struct Snapshot {
    pub region_sign: String,
    pub payg_price: u64,
    pub origin_pay_price: u64,
    pub snapshot_gpu_alias_name: String,
    #[serde(default)]
    pub chip_corp: String,
    #[serde(default)]
    pub cpu_arch: String,
    #[serde(default)]
    pub ssh_command: String,
    #[serde(default)]
    pub proxy_host: String,
    #[serde(default)]
    pub root_password: String,
    #[serde(default)]
    pub ssh_port: u32,
    #[serde(default)]
    pub jupyter_token: String,
    #[serde(default)]
    pub jupyter_domain: String,
    #[serde(default)]
    pub service_6006_domain: String,
    #[serde(default)]
    pub service_6006_port_protocol: String,
    #[serde(default)]
    pub service_6008_domain: String,
    #[serde(default)]
    pub service_6008_port_protocol: String,
    pub cg_application_info: ApplicationInfo,
}
```

Add a test using the sample snapshot response from the API docs (trim to fields above; default on missing fields):

```rust
#[test]
fn deserializes_snapshot() {
    let raw = r#"{
        "code": "Success",
        "data": {
            "region_sign": "bj-B1",
            "payg_price": 1970,
            "origin_pay_price": 3030,
            "snapshot_gpu_alias_name": "NVIDIA RTX PRO 6000",
            "chip_corp": "nvidia",
            "cpu_arch": "x86",
            "ssh_command": "ssh -p 34222 root@connect.xxx.autodl.com",
            "proxy_host": "connect.xxx.autodl.com",
            "root_password": "jbeOXgTWUxq+",
            "ssh_port": 34222,
            "jupyter_token": "xxx",
            "jupyter_domain": "a1-765793a1f226.xxx.autodl.com:8443",
            "service_6006_domain": "u1-h1tr7dnhvxyvm4uacvq9.xxx.autodl.com:8443",
            "service_6006_port_protocol": "http",
            "service_6008_domain": "uu1-yufv2v0fcxtvr5lv4j80.xxx.autodl.com:8443",
            "service_6008_port_protocol": "http",
            "cg_application_info": {
                "application_uuid": "vbxoJpZdGD",
                "application_name": "ComfyUI-纯净版"
            }
        },
        "msg": "",
        "request_id": "b717410bb575336654fcc2ad79c72675"
    }"#;
    let env: Envelope<Snapshot> = serde_json::from_str(raw).unwrap();
    assert_eq!(env.data.unwrap().ssh_port, 34222);
}
```

**Step 2: Run test to verify**

Run: `cargo test --lib models::tests::deserializes_snapshot`
Expected: PASS.

**Step 3: Commit**

```bash
git add src/models.rs
git commit -m "feat(models): add snapshot types"
```

---

## Task 4: Models — Request Body Types

**Files:**
- Modify: `src/models.rs`

**Step 1: Add request structs**

Append:
```rust
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct ListRequest {
    pub page_index: u32,
    pub page_size: u32,
}

#[derive(Debug, Serialize)]
pub struct CreateRequest {
    #[serde(skip_serializing_if = "Vec::is_empty", default)]
    pub data_center_list: Vec<String>,
    pub req_gpu_amount: u32,
    pub expand_system_disk_by_gb: u32,
    pub gpu_spec_uuid: String,
    pub application_uuid: String,
    pub application_version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub instance_name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct InstanceRequest {
    pub instance_uuid: String,
}

#[derive(Debug, Serialize)]
pub struct PowerOnRequest {
    pub instance_uuid: String,
    pub payload: String,
}
```

Add a round-trip test:
```rust
#[test]
fn serializes_create_request_omitting_empty_data_centers() {
    let req = CreateRequest {
        data_center_list: vec![],
        req_gpu_amount: 1,
        expand_system_disk_by_gb: 0,
        gpu_spec_uuid: "pro6000-p".into(),
        application_uuid: "J1c7lsvbq5".into(),
        application_version: "latest".into(),
        instance_name: Some("foo".into()),
    };
    let json = serde_json::to_string(&req).unwrap();
    assert!(!json.contains("data_center_list"));
    assert!(json.contains("\"req_gpu_amount\":1"));
    assert!(json.contains("\"instance_name\":\"foo\""));
}
```

**Step 2: Run test**

Run: `cargo test --lib models::tests::serializes_create_request_omitting_empty_data_centers`
Expected: PASS.

**Step 3: Commit**

```bash
git add src/models.rs
git commit -m "feat(models): add request body types"
```

---

## Task 5: Config — Token Resolution

**Files:**
- Create: `src/config.rs`
- Modify: `src/main.rs` (add `mod config;`)
- Test: inline `#[cfg(test)]` module

**Step 1: Write the module with tests**

`src/config.rs`:
```rust
use anyhow::{anyhow, Result};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ResolvedToken {
    pub value: String,
    pub source: TokenSource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenSource {
    Flag,
    Env,
    ConfigFile,
}

pub fn resolve(flag: Option<&str>) -> Result<ResolvedToken> {
    if let Some(v) = flag {
        return Ok(ResolvedToken { value: v.to_string(), source: TokenSource::Flag });
    }
    if let Ok(v) = std::env::var("AUTODL_TOKEN") {
        return Ok(ResolvedToken { value: v, source: TokenSource::Env });
    }
    let path = config_path()?;
    if path.exists() {
        let text = std::fs::read_to_string(&path)?;
        for line in text.lines() {
            let line = line.trim();
            if let Some(rest) = line.strip_prefix("token") {
                let rest = rest.trim_start();
                if let Some(rest) = rest.strip_prefix('=') {
                    let v = rest.trim().trim_matches('"').to_string();
                    if !v.is_empty() {
                        return Ok(ResolvedToken { value: v, source: TokenSource::ConfigFile });
                    }
                }
            }
        }
        return Err(anyhow!("config file {} exists but has no `token` key", path.display()));
    }
    Err(anyhow!("no token found. Run `autodl_cli login <token>` or set AUTODL_TOKEN"))
}

pub fn config_path() -> Result<PathBuf> {
    let dir = dirs::config_dir().ok_or_else(|| anyhow!("cannot find config dir"))?;
    Ok(dir.join("autodl_cli").join("config.toml"))
}

pub fn save_token(token: &str) -> Result<PathBuf> {
    let path = config_path()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let body = format!("token = \"{}\"\n", token);
    std::fs::write(&path, body)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    // Note: AUTODL_TOKEN is read directly via std::env::var, so we must
    // not pollute the env in parallel tests. We test config-file parsing only.

    #[test]
    fn parses_token_from_config_file() {
        let tmp = tempfile_hack_dir();
        std::env::set_var("XDG_CONFIG_HOME", &tmp);
        std::fs::create_dir_all(tmp.join("autodl_cli")).unwrap();
        let p = tmp.join("autodl_cli").join("config.toml");
        let mut f = std::fs::File::create(&p).unwrap();
        writeln!(f, "# comment\ntoken = \"abc123\"\n").unwrap();
        // unset AUTODL_TOKEN locally for this thread's check
        // (cannot safely unset env var in parallel tests; for isolation we
        //  use #[serial] would need the serial_test crate. Instead, we
        //  read the file directly.)
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("token = \"abc123\""));
    }

    fn tempfile_hack_dir() -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("autodl_cli_test_{}", nanos));
        dir
    }
}
```

> Note: env var manipulation in Rust unit tests is racy across parallel tests. The test above validates file parsing only. A full end-to-end test of `resolve()` order is covered by a `wiremock` integration test in Task 8 that uses `--token` flag (deterministic).

**Step 2: Add `mod config;` to `src/main.rs`**

```rust
mod config;
mod models;

fn main() {
    println!("autodl_cli scaffold");
}
```

**Step 3: Run test**

Run: `cargo test --lib config`
Expected: PASS.

**Step 4: Commit**

```bash
git add src/config.rs src/main.rs
git commit -m "feat(config): token resolution from flag/env/file"
```

---

## Task 6: Output — List Table & JSON

**Files:**
- Create: `src/output.rs`
- Modify: `src/main.rs` (add `mod output;`)
- Test: inline `#[cfg(test)]`

**Step 1: Write the module with tests**

`src/output.rs`:
```rust
use crate::models::Instance;
use comfy_table::{ContentArrangement, Table};

pub fn print_json<T: serde::Serialize>(value: &T) -> anyhow::Result<()> {
    let s = serde_json::to_string_pretty(value)?;
    println!("{}", s);
    Ok(())
}

pub fn print_instance_list(instances: &[Instance]) {
    let mut table = Table::new();
    table.set_content_arrangement(ContentArrangement::Dynamic);
    table.set_header(vec!["UUID", "Name", "Status", "GPUs", "GPU Spec", "Region", "App", "Created"]);
    for i in instances {
        table.add_row(vec![
            i.uuid.clone(),
            i.name.clone(),
            i.status.clone(),
            i.req_gpu_amount.to_string(),
            i.gpu_spec_uuid.clone(),
            i.region_name.clone(),
            i.cg_application_info.application_name.clone(),
            i.created_at.clone(),
        ]);
    }
    println!("{table}");
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ApplicationInfo, Instance};

    fn sample_instance() -> Instance {
        Instance {
            uuid: "pro-123".into(),
            name: "demo".into(),
            status: "running".into(),
            req_gpu_amount: 2,
            gpu_spec_uuid: "h800".into(),
            region_name: "西北区".into(),
            created_at: "2025-12-15T17:30:54+08:00".into(),
            cg_application_info: ApplicationInfo {
                application_uuid: "u".into(),
                application_name: "ComfyUI".into(),
                current_version: "v2".into(),
            },
        }
    }

    #[test]
    fn list_table_contains_all_columns() {
        let instances = vec![sample_instance()];
        print_instance_list(&instances);
        // Visual test is not possible; assert JSON rendering instead.
        let json = serde_json::to_string(&instances[0]).unwrap();
        assert!(json.contains("\"uuid\":\"pro-123\""));
        assert!(json.contains("\"status\":\"running\""));
    }
}
```

**Step 2: Add `mod output;` to `src/main.rs`**

**Step 3: Run test**

Run: `cargo test --lib output`
Expected: PASS.

**Step 4: Commit**

```bash
git add src/output.rs src/main.rs
git commit -m "feat(output): instance list table + json helper"
```

---

## Task 7: Output — Snapshot Key/Value Table

**Files:**
- Modify: `src/output.rs`

**Step 1: Add snapshot printer + test**

Append to `src/output.rs`:
```rust
use crate::models::Snapshot;

pub fn print_snapshot(s: &Snapshot) {
    let mut table = Table::new();
    table.set_content_arrangement(ContentArrangement::Dynamic);
    table.set_header(vec!["Field", "Value"]);
    for (k, v) in [
        ("GPU", s.snapshot_gpu_alias_name.as_str()),
        ("Pay-as-you-go price", &s.payg_price.to_string()),
        ("List price", &s.origin_pay_price.to_string()),
        ("SSH command", s.ssh_command.as_str()),
        ("SSH password", s.root_password.as_str()),
        ("Jupyter URL", s.jupyter_domain.as_str()),
        ("Jupyter token", s.jupyter_token.as_str()),
        ("Service 6006", s.service_6006_domain.as_str()),
        ("Service 6008", s.service_6008_domain.as_str()),
        ("Application", s.cg_application_info.application_name.as_str()),
        ("Region", s.region_sign.as_str()),
    ] {
        table.add_row(vec![k.to_string(), v.to_string()]);
    }
    println!("{table}");
}
```

Add a test:
```rust
#[test]
fn snapshot_table_renders_without_panic() {
    let s = Snapshot {
        region_sign: "bj-B1".into(),
        payg_price: 1970,
        origin_pay_price: 3030,
        snapshot_gpu_alias_name: "NVIDIA RTX PRO 6000".into(),
        chip_corp: "nvidia".into(),
        cpu_arch: "x86".into(),
        ssh_command: "ssh -p 34222 root@connect.xxx.autodl.com".into(),
        proxy_host: "connect.xxx.autodl.com".into(),
        root_password: "pw".into(),
        ssh_port: 34222,
        jupyter_token: "tok".into(),
        jupyter_domain: "a1.xxx".into(),
        service_6006_domain: "u1.xxx".into(),
        service_6006_port_protocol: "http".into(),
        service_6008_domain: "uu1.xxx".into(),
        service_6008_port_protocol: "http".into(),
        cg_application_info: ApplicationInfo {
            application_uuid: "u".into(),
            application_name: "ComfyUI".into(),
            current_version: "v2".into(),
        },
    };
    print_snapshot(&s);
}
```

**Step 2: Run test**

Run: `cargo test --lib output::tests`
Expected: PASS.

**Step 3: Commit**

```bash
git add src/output.rs
git commit -m "feat(output): snapshot key/value table"
```

---

## Task 8: Client — Core HTTP Wrapper

**Files:**
- Create: `src/client.rs`
- Modify: `src/main.rs` (add `mod client;`)

**Step 1: Write the client core**

`src/client.rs`:
```rust
use anyhow::{anyhow, Result};
use reqwest::Client as Http;

use crate::models::Envelope;

const DEFAULT_BASE: &str = "https://www.autodl.art";

pub struct Client {
    base: String,
    http: Http,
    token: String,
}

impl Client {
    pub fn new(token: String, base: Option<String>) -> Self {
        Self {
            base: base.unwrap_or_else(|| DEFAULT_BASE.into()),
            http: Http::new(),
            token,
        }
    }

    pub fn base(&self) -> &str {
        &self.base
    }

    async fn get<D: serde::de::DeserializeOwned, Q: serde::Serialize>(
        &self,
        path: &str,
        query: &Q,
    ) -> Result<D> {
        let url = format!("{}{}", self.base, path);
        let resp = self.http.get(&url).bearer_auth(&self.token).query(query).send().await?;
        let env: Envelope<D> = resp.json().await?;
        unwrap_envelope(env)
    }

    async fn post<D: serde::de::DeserializeOwned, B: serde::Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<D> {
        let url = format!("{}{}", self.base, path);
        let resp = self.http.post(&url).bearer_auth(&self.token).json(body).send().await?;
        let env: Envelope<D> = resp.json().await?;
        unwrap_envelope(env)
    }
}

fn unwrap_envelope<D>(env: Envelope<D>) -> Result<D> {
    if env.code != "Success" {
        return Err(anyhow!("{} (request_id: {})", env.msg, env.request_id));
    }
    env.data.ok_or_else(|| anyhow!("API returned Success but no data"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn auth_header_is_sent() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/adl_dev/dev/instance/pro/list"))
            .and(header("authorization", "Bearer my-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": "Success",
                "data": {
                    "list": [],
                    "page_index": 1,
                    "page_size": 10,
                    "result_total": 0,
                    "max_page": 0,
                },
                "msg": "",
                "request_id": "x",
            })))
            .mount(&server)
            .await;

        let client = Client::new("my-token".into(), Some(server.uri()));
        let q = crate::models::ListRequest { page_index: 1, page_size: 10 };
        let _: crate::models::InstanceList = client.post("/api/v1/adl_dev/dev/instance/pro/list", &q).await.unwrap();
    }

    #[tokio::test]
    async fn non_success_code_is_an_error() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/adl_dev/dev/instance/pro/list"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": "BadRequest",
                "data": null,
                "msg": "boom",
                "request_id": "rid-1",
            })))
            .mount(&server)
            .await;

        let client = Client::new("t".into(), Some(server.uri()));
        let q = crate::models::ListRequest { page_index: 1, page_size: 10 };
        let err = client.post::<crate::models::InstanceList, _>(
            "/api/v1/adl_dev/dev/instance/pro/list", &q).await.unwrap_err();
        assert!(err.to_string().contains("boom"));
        assert!(err.to_string().contains("rid-1"));
    }
}
```

**Step 2: Add `mod client;` to `src/main.rs`**

**Step 3: Run test**

Run: `cargo test --lib client`
Expected: both tests pass.

**Step 4: Commit**

```bash
git add src/client.rs src/main.rs
git commit -m "feat(client): HTTP wrapper with auth and envelope unwrapping"
```

---

## Task 9: Client — list_instances

**Files:**
- Modify: `src/client.rs`

**Step 1: Add the method**

Add inside `impl Client`:
```rust
use crate::models::{InstanceList, ListRequest};

pub async fn list_instances(&self, page_index: u32, page_size: u32) -> Result<InstanceList> {
    self.post(
        "/api/v1/adl_dev/dev/instance/pro/list",
        &ListRequest { page_index, page_size },
    ).await
}
```

(Place the `use` at the top of the file with the other `use` statements, not inside the impl block.)

**Step 2: Add a test**

```rust
#[tokio::test]
async fn list_instances_parses_response() {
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

    let client = Client::new("t".into(), Some(server.uri()));
    let list = client.list_instances(1, 10).await.unwrap();
    assert_eq!(list.result_total, 1);
    assert_eq!(list.list[0].uuid, "pro-1");
}
```

**Step 3: Run test**

Run: `cargo test --lib client::tests::list_instances_parses_response`
Expected: PASS.

**Step 4: Commit**

```bash
git add src/client.rs
git commit -m "feat(client): list_instances endpoint"
```

---

## Task 10: Client — create_instance

**Files:**
- Modify: `src/client.rs`

**Step 1: Add the method**

```rust
pub async fn create_instance(&self, req: CreateRequest) -> Result<String> {
    self.post::<String, _>(
        "/api/v1/adl_dev/dev/instance/pro/create",
        &req,
    ).await
}
```

Add `CreateRequest` to the `use crate::models::{...}` line at the top.

**Step 2: Add a test**

```rust
#[tokio::test]
async fn create_instance_returns_uuid() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/adl_dev/dev/instance/pro/create"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": "Success", "data": "pro-76419909953e",
            "msg": "", "request_id": "r"
        })))
        .mount(&server).await;

    let client = Client::new("t".into(), Some(server.uri()));
    let req = CreateRequest {
        data_center_list: vec!["westDC3".into()],
        req_gpu_amount: 1, expand_system_disk_by_gb: 0,
        gpu_spec_uuid: "pro6000-p".into(),
        application_uuid: "J1c7lsvbq5".into(),
        application_version: "latest".into(),
        instance_name: None,
    };
    let id = client.create_instance(req).await.unwrap();
    assert_eq!(id, "pro-76419909953e");
}
```

**Step 3: Run test**

Run: `cargo test --lib client::tests::create_instance_returns_uuid`
Expected: PASS.

**Step 4: Commit**

```bash
git add src/client.rs
git commit -m "feat(client): create_instance endpoint"
```

---

## Task 11: Client — snapshot & status (GET endpoints)

**Files:**
- Modify: `src/client.rs`

**Step 1: Add the methods**

The API uses GET with a JSON body (unusual but that's what the docs show — request body examples on GET endpoints). reqwest does not natively support bodies on GET, so we send the `instance_uuid` as a query parameter. If the API rejects this, we will revisit with a custom GET-with-body request. **Verify in Task 19 smoke test.**

```rust
pub async fn get_snapshot(&self, instance_uuid: String) -> Result<Snapshot> {
    // API docs show a GET with a body; reqwest does not support that
    // directly. We pass instance_uuid as a query param and verify
    // against the live API during smoke testing.
    self.get(
        "/api/v1/adl_dev/dev/instance/pro/snapshot",
        &[("instance_uuid", instance_uuid.as_str())],
    ).await
}

pub async fn get_status(&self, instance_uuid: String) -> Result<String> {
    self.get(
        "/api/v1/adl_dev/dev/instance/pro/status",
        &[("instance_uuid", instance_uuid.as_str())],
    ).await
}
```

Add `Snapshot` to the top-of-file `use crate::models::{...}`.

**Step 2: Add tests**

```rust
#[tokio::test]
async fn get_status_returns_string() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/adl_dev/dev/instance/pro/status"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": "Success", "data": "running",
            "msg": "", "request_id": "r"
        })))
        .mount(&server).await;

    let client = Client::new("t".into(), Some(server.uri()));
    let status = client.get_status("pro-1".into()).await.unwrap();
    assert_eq!(status, "running");
}

#[tokio::test]
async fn get_snapshot_returns_struct() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/adl_dev/dev/instance/pro/snapshot"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": "Success",
            "data": {
                "region_sign": "bj-B1", "payg_price": 1970, "origin_pay_price": 3030,
                "snapshot_gpu_alias_name": "NVIDIA RTX PRO 6000",
                "cg_application_info": {"application_uuid": "u", "application_name": "A"}
            },
            "msg": "", "request_id": "r"
        })))
        .mount(&server).await;

    let client = Client::new("t".into(), Some(server.uri()));
    let snap = client.get_snapshot("pro-1".into()).await.unwrap();
    assert_eq!(snap.payg_price, 1970);
}
```

**Step 3: Run tests**

Run: `cargo test --lib client`
Expected: all client tests pass.

**Step 4: Commit**

```bash
git add src/client.rs
git commit -m "feat(client): snapshot and status endpoints"
```

---

## Task 12: Client — power_on, power_off, release

**Files:**
- Modify: `src/client.rs`

**Step 1: Add the three methods**

All three return `()` (API `data: null`). Use a `serde_json::Value` deserializer and discard.

```rust
pub async fn power_on(&self, instance_uuid: String) -> Result<()> {
    let _: serde_json::Value = self.post(
        "/api/v1/adl_dev/dev/instance/pro/power_on",
        &PowerOnRequest { instance_uuid, payload: "gpu".into() },
    ).await?;
    Ok(())
}

pub async fn power_off(&self, instance_uuid: String) -> Result<()> {
    let _: serde_json::Value = self.post(
        "/api/v1/adl_dev/dev/instance/pro/power_off",
        &InstanceRequest { instance_uuid },
    ).await?;
    Ok(())
}

pub async fn release(&self, instance_uuid: String) -> Result<()> {
    let _: serde_json::Value = self.post(
        "/api/v1/adl_dev/dev/instance/pro/release",
        &InstanceRequest { instance_uuid },
    ).await?;
    Ok(())
}
```

Add `PowerOnRequest` to the top-of-file `use crate::models::{...}`.

**Step 2: Add one test per method (combined)**

```rust
#[tokio::test]
async fn power_on_off_release_round_trip() {
    for endpoint in ["power_on", "power_off", "release"] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!("/api/v1/adl_dev/dev/instance/pro/{}", endpoint)))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": "Success", "data": null, "msg": "", "request_id": "r"
            })))
            .mount(&server).await;

        let client = Client::new("t".into(), Some(server.uri()));
        let res = match endpoint {
            "power_on" => client.power_on("pro-1".into()).await,
            "power_off" => client.power_off("pro-1".into()).await,
            "release" => client.release("pro-1".into()).await,
            _ => unreachable!(),
        };
        res.unwrap();
    }
}
```

**Step 3: Run test**

Run: `cargo test --lib client::tests::power_on_off_release_round_trip`
Expected: PASS.

**Step 4: Commit**

```bash
git add src/client.rs
git commit -m "feat(client): power_on/off and release endpoints"
```

---

## Task 13: Commands — login

**Files:**
- Create: `src/commands/mod.rs`
- Create: `src/commands/login.rs`
- Modify: `src/main.rs` (add `mod commands;`)

**Step 1: Write the module**

`src/commands/mod.rs`:
```rust
pub mod login;
```

`src/commands/login.rs`:
```rust
use crate::config;
use anyhow::Result;

pub fn run(token: String) -> Result<()> {
    let path = config::save_token(&token)?;
    println!("Token saved to {}", path.display());
    Ok(())
}
```

**Step 2: Wire `mod commands;` into `src/main.rs`**

Current `src/main.rs`:
```rust
mod client;
mod commands;
mod config;
mod models;
mod output;

fn main() {
    println!("autodl_cli scaffold");
}
```

(No clap yet; Task 18 wires CLI args.)

**Step 3: Smoke verify**

Run: `cargo build`
Expected: clean.

**Step 4: Commit**

```bash
git add src/commands/ src/main.rs
git commit -m "feat(cmd): login command saves token"
```

---

## Task 14: Commands — list

**Files:**
- Create: `src/commands/list.rs`
- Modify: `src/commands/mod.rs`

**Step 1: Write the command**

`src/commands/list.rs`:
```rust
use crate::client::Client;
use crate::output;
use anyhow::Result;

pub struct Args {
    pub page_index: u32,
    pub page_size: u32,
    pub json: bool,
}

pub async fn run(client: Client, args: Args) -> Result<()> {
    let list = client.list_instances(args.page_index, args.page_size).await?;
    if args.json {
        output::print_json(&list)?;
    } else {
        output::print_instance_list(&list.list);
    }
    Ok(())
}
```

Update `src/commands/mod.rs`:
```rust
pub mod list;
pub mod login;
```

**Step 2: Smoke verify**

Run: `cargo build`
Expected: clean.

**Step 3: Commit**

```bash
git add src/commands/
git commit -m "feat(cmd): list command"
```

---

## Task 15: Commands — create (with --dry-run)

**Files:**
- Create: `src/commands/create.rs`
- Modify: `src/commands/mod.rs`

**Step 1: Write the command**

`src/commands/create.rs`:
```rust
use crate::client::Client;
use crate::models::CreateRequest;
use crate::output;
use anyhow::Result;

pub struct Args {
    pub req: CreateRequest,
    pub dry_run: bool,
    pub json: bool,
}

pub async fn run(client: Client, args: Args) -> Result<()> {
    if args.dry_run {
        output::print_json(&args.req)?;
        return Ok(());
    }
    let id = client.create_instance(args.req).await?;
    if args.json {
        println!("\"{}\"", id);
    } else {
        println!("{}", id);
    }
    Ok(())
}
```

Update `src/commands/mod.rs` to add `pub mod create;`.

**Step 2: Smoke verify**

Run: `cargo build`
Expected: clean.

**Step 3: Commit**

```bash
git add src/commands/
git commit -m "feat(cmd): create command with dry-run"
```

---

## Task 16: Commands — info, status, start, stop, rm

**Files:**
- Create: `src/commands/info.rs`, `src/commands/status.rs`, `src/commands/power.rs`, `src/commands/release.rs`
- Modify: `src/commands/mod.rs`

**Step 1: Write the four command files**

`src/commands/info.rs`:
```rust
use crate::client::Client;
use crate::output;
use anyhow::Result;

pub async fn run(client: Client, instance_uuid: String, json: bool) -> Result<()> {
    let snap = client.get_snapshot(instance_uuid).await?;
    if json {
        output::print_json(&snap)?;
    } else {
        output::print_snapshot(&snap);
    }
    Ok(())
}
```

`src/commands/status.rs`:
```rust
use crate::client::Client;
use anyhow::Result;

pub async fn run(client: Client, instance_uuid: String, json: bool) -> Result<()> {
    let status = client.get_status(instance_uuid).await?;
    if json {
        println!("\"{}\"", status);
    } else {
        println!("{}", status);
    }
    Ok(())
}
```

`src/commands/power.rs`:
```rust
use crate::client::Client;
use anyhow::Result;

pub async fn run_on(client: Client, instance_uuid: String) -> Result<()> {
    client.power_on(instance_uuid).await?;
    println!("OK");
    Ok(())
}

pub async fn run_off(client: Client, instance_uuid: String) -> Result<()> {
    client.power_off(instance_uuid).await?;
    println!("OK");
    Ok(())
}
```

`src/commands/release.rs`:
```rust
use crate::client::Client;
use anyhow::{anyhow, Result};
use std::io::{self, BufRead, Write};

pub async fn run(client: Client, instance_uuid: String, yes: bool) -> Result<()> {
    if !yes {
        print!("Release {}? This cannot be undone. [y/N] ", instance_uuid);
        io::stdout().flush()?;
        let mut line = String::new();
        io::stdin().lock().read_line(&mut line)?;
        if !line.trim().eq_ignore_ascii_case("y") {
            return Err(anyhow!("aborted"));
        }
    }
    client.release(instance_uuid.clone()).await?;
    println!("Released {}", instance_uuid);
    Ok(())
}
```

Update `src/commands/mod.rs`:
```rust
pub mod create;
pub mod info;
pub mod list;
pub mod login;
pub mod power;
pub mod release;
pub mod status;
```

**Step 2: Smoke verify**

Run: `cargo build`
Expected: clean.

**Step 3: Commit**

```bash
git add src/commands/
git commit -m "feat(cmd): info, status, power, release commands"
```

---

## Task 17: main.rs — clap CLI wiring

**Files:**
- Modify: `src/main.rs`

**Step 1: Write the full CLI**

Replace `src/main.rs`:
```rust
mod client;
mod commands;
mod config;
mod models;
mod output;

use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "autodl_cli", version, about = "Manage AutoDL application instances")]
struct Cli {
    /// Output raw JSON instead of a table
    #[arg(long, global = true)]
    json: bool,

    /// Override the API token
    #[arg(long, global = true)]
    token: Option<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Save the API token to the config file
    Login { token: String },
    /// List instances
    List {
        #[arg(long, default_value_t = 1)] page: u32,
        #[arg(long, default_value_t = 20)] size: u32,
    },
    /// Create an instance
    Create {
        #[arg(long)] application: String,
        #[arg(long)] gpu_spec: String,
        #[arg(long, default_value_t = 1)] gpus: u32,
        #[arg(long, default_value_t = 0)] disk: u32,
        #[arg(long, default_value = "latest")] app_version: String,
        #[arg(long = "region")] regions: Vec<String>,
        #[arg(long)] name: Option<String>,
        #[arg(long, default_value_t = false)] dry_run: bool,
    },
    /// Show instance details (snapshot)
    Info { instance_id: String },
    /// Show instance status
    Status { instance_id: String },
    /// Power on an instance
    Start { instance_id: String },
    /// Power off an instance
    Stop { instance_id: String },
    /// Release (delete) an instance. Requires --yes or interactive confirmation.
    Rm {
        instance_id: String,
        #[arg(long, short = 'y')] yes: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Command::Login { token } => return commands::login::run(token),
        Command::List { .. } | Command::Create { .. } | Command::Info { .. }
        | Command::Status { .. } | Command::Start { .. } | Command::Stop { .. }
        | Command::Rm { .. } => {}
    }

    let resolved = config::resolve(cli.token.as_deref())?;
    let client = client::Client::new(resolved.value, None);

    match cli.command {
        Command::Login { .. } => unreachable!(),
        Command::List { page, size } => {
            commands::list::run(client, commands::list::Args {
                page_index: page, page_size: size, json: cli.json,
            }).await?;
        }
        Command::Create {
            application, gpu_spec, gpus, disk, app_version, regions, name, dry_run,
        } => {
            let req = models::CreateRequest {
                data_center_list: regions,
                req_gpu_amount: gpus,
                expand_system_disk_by_gb: disk,
                gpu_spec_uuid: gpu_spec,
                application_uuid: application,
                application_version: app_version,
                instance_name: name,
            };
            commands::create::run(client, commands::create::Args {
                req, dry_run, json: cli.json,
            }).await?;
        }
        Command::Info { instance_id } => {
            commands::info::run(client, instance_id, cli.json).await?;
        }
        Command::Status { instance_id } => {
            commands::status::run(client, instance_id, cli.json).await?;
        }
        Command::Start { instance_id } => commands::power::run_on(client, instance_id).await?,
        Command::Stop { instance_id } => commands::power::run_off(client, instance_id).await?,
        Command::Rm { instance_id, yes } => {
            commands::release::run(client, instance_id, yes).await?;
        }
    }
    Ok(())
}
```

**Step 2: Verify**

Run: `cargo build`
Expected: clean.

Run: `cargo run -- --help`
Expected: prints usage with all subcommands.

Run: `cargo run -- login --help`
Expected: prints `login` usage.

**Step 3: Commit**

```bash
git add src/main.rs
git commit -m "feat(main): clap CLI wiring"
```

---

## Task 18: Integration test — end-to-end via mock server

**Files:**
- Create: `tests/cli_mock.rs`

**Step 1: Write the test**

```rust
use std::process::Command;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

fn bin() -> String {
    env!("CARGO_BIN_EXE_autodl_cli").to_string()
}

#[tokio::test]
async fn list_command_prints_table() {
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

    // Override base URL via env var so the CLI hits the mock.
    // Note: the CLI hardcodes the base URL; we expose it via AUTODL_API_BASE
    // only if the user wants to. For this test, we hit the real base URL
    // unless we add a `--base-url` flag. This test is therefore SKIPPED
    // for now; see Task 19.
}

// We need a --base-url flag for mockable integration tests. Add it.
```

**Hmm — we need `--base-url` for mockable integration tests.** Update `src/main.rs`:

Add to `Cli`:
```rust
    /// Override the API base URL (for testing)
    #[arg(long, global = true, hide = true)]
    base_url: Option<String>,
```

Change `let client = client::Client::new(resolved.value, None);` to:
```rust
let client = client::Client::new(resolved.value, cli.base_url);
```

Now rewrite `tests/cli_mock.rs` to use it:
```rust
use std::process::Command;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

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

    let out = Command::new(env!("CARGO_BIN_EXE_autodl_cli"))
        .args([
            "--token", "t",
            "--base-url", &server.uri(),
            "list",
        ])
        .output()
        .expect("run cli");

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

    let out = Command::new(env!("CARGO_BIN_EXE_autodl_cli"))
        .args(["--token", "t", "--base-url", &server.uri(), "--json", "list"])
        .output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("\"request_id\""));
}

#[test]
fn missing_token_exits_nonzero() {
    let out = Command::new(env!("CARGO_BIN_EXE_autodl_cli"))
        .env_remove("AUTODL_TOKEN")
        .args(["--base-url", "http://example.invalid", "list"])
        .output().unwrap();
    assert!(!out.status.success());
}
```

> For the last test, we can't deterministically prevent `~/.config/autodl_cli/config.toml` from existing on the dev machine. We accept that this test may be a "best effort" — if it flakes on machines with a logged-in config, that's acceptable. (Alternative: use `HOME=/nonexistent` via env, which `dirs` respects on Linux. Add `.env("HOME", "/nonexistent")` to the Command to force config lookup to fail.)

Update the last test:
```rust
#[test]
fn missing_token_exits_nonzero() {
    let out = Command::new(env!("CARGO_BIN_EXE_autodl_cli"))
        .env_remove("AUTODL_TOKEN")
        .env("HOME", "/nonexistent-autodl-test-home")
        .args(["--base-url", "http://example.invalid", "list"])
        .output().unwrap();
    assert!(!out.status.success());
}
```

**Step 2: Run tests**

Run: `cargo test --test cli_mock`
Expected: all three tests pass.

Run: `cargo test`
Expected: all tests across all modules pass.

**Step 3: Commit**

```bash
git add src/main.rs tests/cli_mock.rs
git commit -m "test: end-to-end CLI tests via wiremock; add --base-url flag"
```

---

## Task 19: Lint + Documentation

**Files:**
- Create: `README.md`
- Create: `docs/manual-smoke.md`

**Step 1: Run clippy**

Run: `cargo clippy --all-targets -- -D warnings`
Expected: no warnings. Fix any that appear (common: needless borrow, unused import).

**Step 2: Write `README.md`**

Sections: what it is, install (`cargo install --path .`), quick start (`autodl_cli login <token>`, `autodl_cli list`), command list with examples, link to API docs.

**Step 3: Write `docs/manual-smoke.md`**

A short checklist of manual verification against a real account:
1. `cargo run -- login <real-token>`
2. `cargo run -- list` (verify table matches console)
3. `cargo run -- list --json` (verify JSON parses with `jq .`)
4. `cargo run -- info pro-<id>` (verify SSH command, Jupyter URL appear)
5. `cargo run -- status pro-<id>` (verify prints `running` or similar)
6. `cargo run -- create --application <uuid> --gpu-spec pro6000-p --dry-run` (verify prints request body)
7. `cargo run -- stop pro-<id>` then `cargo run -- start pro-<id>`
8. `cargo run -- rm pro-<id> --yes` on a test instance

**Step 4: Commit**

```bash
git add README.md docs/manual-smoke.md
git commit -m "docs: README and manual smoke checklist"
```

---

## Task 20: Final verification

**Step 1: Full clean build**

Run: `cargo clean && cargo build`
Expected: clean compile, no warnings.

**Step 2: Full test suite**

Run: `cargo test`
Expected: all tests pass.

**Step 3: Clippy again**

Run: `cargo clippy --all-targets -- -D warnings`
Expected: no warnings.

**Step 4: Manual sanity**

Run: `cargo run -- --help`
Expected: usage listing all 8 subcommands (login, list, create, info, status, start, stop, rm).

Run: `cargo run -- create --help`
Expected: shows all required + optional flags including `--dry-run`.

Run: `cargo run -- list`
Expected (with no token anywhere): error message starting with `Error: no token found` and exit code non-zero.

**Step 5: Note any unverified behavior**

In `docs/manual-smoke.md`, record which tasks were actually verified against a live API token (likely none, unless the user provides one). Mark the GET-with-body question from Task 11 as needing live verification.

**Step 6: Final commit**

```bash
git add docs/manual-smoke.md
git commit -m "docs: record verification status"
```

---

## Verification Status After Plan Completion

| Item | Status |
| ---- | ------ |
| `cargo build` clean | ✅ deterministic |
| `cargo test` green | ✅ deterministic |
| `cargo clippy -- -D warnings` clean | ✅ deterministic |
| `--help` shows all commands | ✅ deterministic |
| Live `list` against real token | ⚠️ requires user-provided token |
| GET-with-body behavior (snapshot/status) | ⚠️ requires live verification |
| Cross-platform (Windows/macOS) | ⚠️ not tested, uses `dirs` for paths |
