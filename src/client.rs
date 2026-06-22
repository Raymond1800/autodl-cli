// HTTP client wrapping all AutoDL API endpoints. Callers (commands) land in a
// later task; the allow keeps the binary build/clippy clean until then.
#![allow(dead_code)]

use anyhow::{anyhow, Result};
use reqwest::Client as Http;

use crate::models::{
    CreateRequest, Envelope, InstanceList, InstanceRequest, ListRequest, PowerOnRequest,
    Snapshot,
};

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

    async fn get<D: serde::de::DeserializeOwned, Q: serde::Serialize + ?Sized>(
        &self,
        path: &str,
        query: &Q,
    ) -> Result<D> {
        let url = format!("{}{}", self.base, path);
        let resp = self
            .http
            .get(&url)
            .bearer_auth(&self.token)
            .query(query)
            .send()
            .await?;
        let env: Envelope<D> = resp.json().await?;
        unwrap_envelope(env)
    }

    async fn post<D: serde::de::DeserializeOwned, B: serde::Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<D> {
        let url = format!("{}{}", self.base, path);
        let resp = self
            .http
            .post(&url)
            .bearer_auth(&self.token)
            .json(body)
            .send()
            .await?;
        let env: Envelope<D> = resp.json().await?;
        unwrap_envelope(env)
    }

    pub async fn list_instances(&self, page_index: u32, page_size: u32) -> Result<InstanceList> {
        self.post(
            "/api/v1/adl_dev/dev/instance/pro/list",
            &ListRequest {
                page_index,
                page_size,
            },
        )
        .await
    }

    pub async fn create_instance(&self, req: CreateRequest) -> Result<String> {
        self.post::<String, _>("/api/v1/adl_dev/dev/instance/pro/create", &req)
            .await
    }

    pub async fn get_snapshot(&self, instance_uuid: String) -> Result<Snapshot> {
        // API docs show GET with a body; reqwest doesn't support bodies on GET
        // cleanly, so we send instance_uuid as a query parameter. Verified
        // against live API during smoke testing (docs/manual-smoke.md).
        self.get(
            "/api/v1/adl_dev/dev/instance/pro/snapshot",
            &[("instance_uuid", instance_uuid.as_str())],
        )
        .await
    }

    pub async fn get_status(&self, instance_uuid: String) -> Result<String> {
        self.get(
            "/api/v1/adl_dev/dev/instance/pro/status",
            &[("instance_uuid", instance_uuid.as_str())],
        )
        .await
    }

    pub async fn power_on(&self, instance_uuid: String) -> Result<()> {
        self.post_void(
            "/api/v1/adl_dev/dev/instance/pro/power_on",
            &PowerOnRequest {
                instance_uuid,
                payload: "gpu".into(),
            },
        )
        .await
    }

    pub async fn power_off(&self, instance_uuid: String) -> Result<()> {
        self.post_void(
            "/api/v1/adl_dev/dev/instance/pro/power_off",
            &InstanceRequest { instance_uuid },
        )
        .await
    }

    pub async fn release(&self, instance_uuid: String) -> Result<()> {
        self.post_void(
            "/api/v1/adl_dev/dev/instance/pro/release",
            &InstanceRequest { instance_uuid },
        )
        .await
    }

    async fn post_void<B: serde::Serialize + ?Sized>(&self, path: &str, body: &B) -> Result<()> {
        let url = format!("{}{}", self.base, path);
        let resp = self
            .http
            .post(&url)
            .bearer_auth(&self.token)
            .json(body)
            .send()
            .await?;
        let env: Envelope<Option<serde_json::Value>> = resp.json().await?;
        if env.code != "Success" {
            return Err(anyhow!("{} (request_id: {})", env.msg, env.request_id));
        }
        Ok(())
    }
}

fn unwrap_envelope<D>(env: Envelope<D>) -> Result<D> {
    if env.code != "Success" {
        return Err(anyhow!("{} (request_id: {})", env.msg, env.request_id));
    }
    env.data
        .ok_or_else(|| anyhow!("API returned Success but no data"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn instance_list_one() -> serde_json::Value {
        serde_json::json!({
            "code": "Success",
            "data": {
                "list": [{
                    "created_at": "2025-12-15T17:30:54+08:00",
                    "uuid": "pro-1",
                    "region_sign": "neimeng-C",
                    "region_name": "内蒙C区",
                    "status": "running",
                    "req_gpu_amount": 1,
                    "name": "test",
                    "gpu_spec_uuid": "pro6000-p",
                    "cg_application_info": {
                        "application_uuid": "vbxoJpZdGD",
                        "application_name": "ComfyUI",
                        "current_version": "v2"
                    }
                }],
                "page_index": 1,
                "page_size": 10,
                "max_page": 1,
                "result_total": 1
            },
            "msg": "",
            "request_id": "rid"
        })
    }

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
                    "max_page": 0,
                    "result_total": 0
                },
                "msg": "",
                "request_id": "rid"
            })))
            .mount(&server)
            .await;

        let client = Client::new("my-token".into(), Some(server.uri()));
        let res = client.list_instances(1, 10).await;
        assert!(res.is_ok(), "expected success, got: {:?}", res);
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
                "request_id": "rid-1"
            })))
            .mount(&server)
            .await;

        let client = Client::new("t".into(), Some(server.uri()));
        let err = client
            .list_instances(1, 10)
            .await
            .expect_err("should error");
        let msg = format!("{:#}", err);
        assert!(
            msg.contains("boom"),
            "expected 'boom' in error, got: {msg}"
        );
        assert!(
            msg.contains("rid-1"),
            "expected 'rid-1' in error, got: {msg}"
        );
    }

    #[tokio::test]
    async fn list_instances_parses_response() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/adl_dev/dev/instance/pro/list"))
            .respond_with(ResponseTemplate::new(200).set_body_json(instance_list_one()))
            .mount(&server)
            .await;

        let client = Client::new("t".into(), Some(server.uri()));
        let list = client.list_instances(1, 10).await.expect("ok");
        assert_eq!(list.result_total, 1);
        assert_eq!(list.list.len(), 1);
        assert_eq!(list.list[0].uuid, "pro-1");
    }

    #[tokio::test]
    async fn create_instance_returns_uuid() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v1/adl_dev/dev/instance/pro/create"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": "Success",
                "data": "pro-76419909953e",
                "msg": "",
                "request_id": "rid"
            })))
            .mount(&server)
            .await;

        let client = Client::new("t".into(), Some(server.uri()));
        let req = CreateRequest {
            data_center_list: Vec::new(),
            req_gpu_amount: 1,
            expand_system_disk_by_gb: 0,
            gpu_spec_uuid: "pro6000-p".into(),
            application_uuid: "vbxoJpZdGD".into(),
            application_version: "v2".into(),
            instance_name: Some("foo".into()),
        };
        let uuid = client.create_instance(req).await.expect("ok");
        assert_eq!(uuid, "pro-76419909953e");
    }

    #[tokio::test]
    async fn get_status_returns_string() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v1/adl_dev/dev/instance/pro/status"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": "Success",
                "data": "running",
                "msg": "",
                "request_id": "rid"
            })))
            .mount(&server)
            .await;

        let client = Client::new("t".into(), Some(server.uri()));
        let status = client.get_status("pro-1".into()).await.expect("ok");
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
                    "region_sign": "bj-B1",
                    "payg_price": 1970,
                    "origin_pay_price": 3030,
                    "snapshot_gpu_alias_name": "NVIDIA RTX PRO 6000",
                    "cg_application_info": {
                        "application_uuid": "vbxoJpZdGD",
                        "application_name": "ComfyUI",
                        "current_version": "v2"
                    }
                },
                "msg": "",
                "request_id": "rid"
            })))
            .mount(&server)
            .await;

        let client = Client::new("t".into(), Some(server.uri()));
        let snap = client.get_snapshot("pro-1".into()).await.expect("ok");
        assert_eq!(snap.payg_price, 1970);
    }

    #[tokio::test]
    async fn power_on_off_release_round_trip() {
        // Each endpoint is stubbed with a null-data success envelope; each
        // method must return Ok(()).
        let cases: &[(&str, &str)] = &[
            ("power_on", "/api/v1/adl_dev/dev/instance/pro/power_on"),
            ("power_off", "/api/v1/adl_dev/dev/instance/pro/power_off"),
            ("release", "/api/v1/adl_dev/dev/instance/pro/release"),
        ];

        for (name, endpoint) in cases {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .and(path(*endpoint))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "code": "Success",
                    "data": null,
                    "msg": "",
                    "request_id": "rid"
                })))
                .mount(&server)
                .await;

            let client = Client::new("t".into(), Some(server.uri()));
            let res = match *name {
                "power_on" => client.power_on("pro-1".into()).await,
                "power_off" => client.power_off("pro-1".into()).await,
                "release" => client.release("pro-1".into()).await,
                _ => unreachable!(),
            };
            assert!(res.is_ok(), "{} failed: {:?}", name, res);
        }
    }
}
