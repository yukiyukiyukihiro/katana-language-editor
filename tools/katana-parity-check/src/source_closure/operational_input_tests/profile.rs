use super::super::operational_fixture::{Fixture, fixture};
use super::super::operational_test_support::{TestResult, mutate_input, reject};

#[test]
fn profile_raw_evidence_mismatches_reject() -> TestResult {
    for field in [
        "rustc_vv_raw",
        "rustc_cfg_raw",
        "cargo_resolution_raw",
        "cargo_lock_raw",
        "source_tree",
        "cfg_edge_probe",
    ] {
        let fixture = fixture(field)?;
        mutate_input(&fixture, |value| {
            let hash = serde_json::json!(
                "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            );
            if field == "source_tree" {
                value["profile_probes"][0][field][0]["sha256"] = hash;
            } else {
                value["profile_probes"][0][field]["sha256"] = hash;
            }
            Ok(())
        })?;
        reject(fixture)?;
    }
    Ok(())
}

#[test]
fn profile_runner_command_and_edge_contract_mismatches_reject() -> TestResult {
    for case in [
        "runner",
        "host",
        "rustc-command",
        "cfg-command",
        "edge-omission",
    ] {
        let fixture = fixture(case)?;
        mutate_profile_contract(&fixture, case)?;
        reject(fixture)?;
    }
    Ok(())
}

fn mutate_profile_contract(fixture: &Fixture, case: &str) -> TestResult {
    mutate_input(fixture, |value| {
        match case {
            "runner" => {
                value["profile_probes"][0]["runner_label"] = serde_json::json!("windows-latest")
            }
            "host" => {
                value["profile_probes"][0]["rustc_host_triple"] = serde_json::json!("wrong-host")
            }
            "rustc-command" => {
                value["profile_probes"][0]["rustc_vv_raw"]["command_or_source"] =
                    serde_json::json!("rustc --version")
            }
            "cfg-command" => {
                value["profile_probes"][0]["rustc_cfg_raw"]["command_or_source"] =
                    serde_json::json!("manual cfg")
            }
            "edge-omission" => {
                value["profile_probes"][0]["active_edge_ids"] =
                    serde_json::json!(["edge:macos-latest:other"])
            }
            _ => {}
        }
        Ok(())
    })
}
