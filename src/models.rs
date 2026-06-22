// Model types for the AutoDL application-instance API. These are not wired into
// the CLI yet (client + commands land in later tasks); the allow keeps the
// library build/clippy clean until each type gains its first caller.
#![allow(dead_code)]

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Envelope<T> {
    pub code: String,
    pub data: Option<T>,
    pub msg: String,
    pub request_id: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct InstanceList {
    pub list: Vec<Instance>,
    pub page_index: u32,
    pub page_size: u32,
    pub result_total: u32,
    pub max_page: u32,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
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

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ApplicationInfo {
    pub application_uuid: String,
    pub application_name: String,
    #[serde(default)]
    pub current_version: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deserializes_list_envelope() {
        let json = r#"{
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

        let env: Envelope<InstanceList> = serde_json::from_str(json).unwrap();
        assert_eq!(env.code, "Success");
        let list = env.data.expect("data should be present");
        assert_eq!(list.list.len(), 1);
        let first = &list.list[0];
        assert_eq!(first.uuid, "pro-76576c61fdf1");
        assert_eq!(first.req_gpu_amount, 1);
        assert_eq!(first.cg_application_info.application_name, "ComfyUI-纯净版");
    }

    #[test]
    fn deserializes_snapshot() {
        let json = r#"{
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

        let env: Envelope<Snapshot> = serde_json::from_str(json).unwrap();
        let snap = env.data.expect("data should be present");
        assert_eq!(snap.ssh_port, 34222);
        assert_eq!(snap.payg_price, 1970);
    }

    #[test]
    fn serializes_create_request_omitting_empty_data_centers() {
        let req = CreateRequest {
            data_center_list: Vec::new(),
            req_gpu_amount: 1,
            expand_system_disk_by_gb: 0,
            gpu_spec_uuid: "pro6000-p".to_string(),
            application_uuid: "vbxoJpZdGD".to_string(),
            application_version: "v2".to_string(),
            instance_name: Some("foo".to_string()),
        };

        let json = serde_json::to_string(&req).unwrap();
        assert!(
            !json.contains("data_center_list"),
            "expected data_center_list to be omitted, got: {json}"
        );
        assert!(
            json.contains(r#""req_gpu_amount":1"#),
            "expected req_gpu_amount to be 1, got: {json}"
        );
        assert!(
            json.contains(r#""instance_name":"foo""#),
            "expected instance_name to be \"foo\", got: {json}"
        );
    }
}
