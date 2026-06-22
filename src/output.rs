// Output helpers: pretty JSON and comfy-table renderings of instance lists and
// snapshots. Not wired into main yet; the allow keeps the binary build/clippy
// clean until the command layer lands.
#![allow(dead_code)]

use crate::models::{Instance, Snapshot};
use comfy_table::{ContentArrangement, Table};

pub fn print_json<T: serde::Serialize>(value: &T) -> anyhow::Result<()> {
    let s = serde_json::to_string_pretty(value)?;
    println!("{}", s);
    Ok(())
}

pub fn print_instance_list(instances: &[Instance]) {
    let mut table = Table::new();
    table.set_content_arrangement(ContentArrangement::Dynamic);
    table.set_header(vec![
        "UUID",
        "Name",
        "Status",
        "GPUs",
        "GPU Spec",
        "Region",
        "App",
        "Created",
    ]);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{ApplicationInfo, Instance, Snapshot};

    fn sample_app() -> ApplicationInfo {
        ApplicationInfo {
            application_uuid: "vbxoJpZdGD".to_string(),
            application_name: "ComfyUI-纯净版".to_string(),
            current_version: "v2".to_string(),
        }
    }

    #[test]
    fn list_table_renders_without_panic() {
        let instance = Instance {
            uuid: "pro-76576c61fdf1".to_string(),
            name: "zqAPI创建".to_string(),
            status: "running".to_string(),
            req_gpu_amount: 1,
            gpu_spec_uuid: "pro6000-p".to_string(),
            region_name: "内蒙C区".to_string(),
            created_at: "2025-12-15T17:30:54+08:00".to_string(),
            cg_application_info: sample_app(),
        };

        // Renders without panic; visual layout is verified by integration tests.
        print_instance_list(std::slice::from_ref(&instance));

        // stdout is not easily captured in unit tests, so we round-trip through
        // serde to confirm the fields the table consumes are the expected ones.
        let json = serde_json::to_string(&instance).expect("instance must serialize");
        assert!(
            json.contains(r#""uuid":"pro-76576c61fdf1""#),
            "expected uuid in json, got: {json}"
        );
        assert!(
            json.contains(r#""status":"running""#),
            "expected status in json, got: {json}"
        );
        assert!(
            json.contains(r#""req_gpu_amount":1"#),
            "expected req_gpu_amount in json, got: {json}"
        );
        assert!(
            json.contains(r#""application_name":"ComfyUI-纯净版""#),
            "expected application_name in json, got: {json}"
        );
    }

    #[test]
    fn snapshot_table_renders_without_panic() {
        let snap = Snapshot {
            region_sign: "bj-B1".to_string(),
            payg_price: 1970,
            origin_pay_price: 3030,
            snapshot_gpu_alias_name: "NVIDIA RTX PRO 6000".to_string(),
            chip_corp: "nvidia".to_string(),
            cpu_arch: "x86".to_string(),
            ssh_command: "ssh -p 34222 root@connect.xxx.autodl.com".to_string(),
            proxy_host: "connect.xxx.autodl.com".to_string(),
            root_password: "jbeOXgTWUxq+".to_string(),
            ssh_port: 34222,
            jupyter_token: "xxx".to_string(),
            jupyter_domain: "a1-765793a1f226.xxx.autodl.com:8443".to_string(),
            service_6006_domain: "u1-h1tr7dnhvxyvm4uacvq9.xxx.autodl.com:8443".to_string(),
            service_6006_port_protocol: "http".to_string(),
            service_6008_domain: "uu1-yufv2v0fcxtvr5lv4j80.xxx.autodl.com:8443".to_string(),
            service_6008_port_protocol: "http".to_string(),
            cg_application_info: sample_app(),
        };

        // Just verify rendering does not panic.
        print_snapshot(&snap);
    }
}
