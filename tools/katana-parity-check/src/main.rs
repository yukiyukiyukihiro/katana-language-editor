mod baseline;
mod baseline_evidence;
#[cfg(test)]
mod capability_manifest;
mod context_menu_contract;
mod context_menu_contract_declaration;
mod context_menu_contract_entries;
mod context_menu_contract_entries_code;
mod context_menu_contract_entries_root;
mod context_menu_contract_entries_routes;
mod context_menu_contract_entry_types;
mod context_menu_contract_host_e2e;
#[cfg(test)]
mod context_menu_contract_host_tests;
mod context_menu_contract_inventory;
#[cfg(test)]
mod context_menu_contract_tests;
mod context_menu_contract_types;
mod context_menu_contract_validation;
mod fingerprint;
#[cfg(test)]
mod matrix;
mod release_gate;
mod release_gate_d2;
mod release_gate_dependency;
mod release_gate_generic_interaction_annotation_catalog;
mod release_gate_hook;
mod release_gate_kle;
mod release_gate_native_host_steps;
mod release_gate_native_host_workflow;
#[cfg(test)]
mod release_gate_native_host_workflow_tests;
#[cfg(test)]
mod release_gate_preflight_tests;
mod release_gate_publish;
#[cfg(test)]
mod release_gate_publish_tests;
mod release_gate_release_workflow;
#[cfg(test)]
mod release_gate_release_workflow_tests;
#[cfg(test)]
mod release_gate_source_anchor_tests;
mod release_gate_source_closure_artifact;
mod release_gate_source_closure_assemble;
mod release_gate_source_closure_consumer;
mod release_gate_source_closure_consumer_join;
mod release_gate_source_closure_generation;
mod release_gate_source_closure_graph;
mod release_gate_source_closure_host_effect;
#[cfg(test)]
mod release_gate_source_closure_host_effect_tests;
mod release_gate_source_closure_kuc;
#[cfg(test)]
mod release_gate_source_closure_kuc_tests;
mod release_gate_source_closure_provenance;
mod release_gate_source_closure_recipe;
mod release_gate_source_closure_reference;
#[cfg(test)]
mod release_gate_source_closure_test_graph;
mod release_gate_sources;
#[cfg(test)]
mod release_gate_tests;
mod release_gate_workflow;
mod requirements;
pub mod source_closure;
mod source_evidence;
#[cfg(test)]
mod source_inventory;
#[cfg(test)]
mod source_inventory_decisive;
#[cfg(test)]
mod source_inventory_doc;
#[cfg(test)]
mod source_inventory_features;
#[cfg(test)]
mod source_inventory_importance;
mod source_inventory_repo;
mod system;

use baseline::KatanaBaselineAudit;
use context_menu_contract::ContextMenuContractAudit;
use release_gate::ReleaseGateAudit;
use source_closure::UserMandatedReplaceRouteAudit;
use source_closure::{ArtifactValidationMode, LeafCapabilityAudit};

fn main() -> Result<(), String> {
    let arguments = std::env::args().skip(1).collect::<Vec<_>>();
    if arguments.first().map(String::as_str) == Some("source-closure") {
        return source_closure::run_cli(&arguments[1..]);
    }
    let mode = parse_validation_mode(&arguments)?;
    let failures = collect_audit_failures(mode);
    if !failures.is_empty() {
        return Err(format!(
            "katana parity verification failed with {} blocker items:\n{}",
            failures.len(),
            failures.join("\n")
        ));
    }

    println!("katana {mode:?} parity verification completed through source closure");
    Ok(())
}

fn collect_audit_failures(mode: ArtifactValidationMode) -> Vec<String> {
    let mut failures: Vec<String> = vec![];
    collect_source_audit_failures(mode, &mut failures);
    run_audit(
        "requirements and baseline audit",
        KatanaBaselineAudit::validate(),
        &mut failures,
    );
    run_audit(
        "release gate audit",
        ReleaseGateAudit::validate(),
        &mut failures,
    );
    failures
}

fn collect_source_audit_failures(mode: ArtifactValidationMode, failures: &mut Vec<String>) {
    let repo_root = source_inventory_repo::SourceInventoryRepo::resolve_katana_repo();
    run_audit(
        "source-closure artifact audit",
        LeafCapabilityAudit::validate(&repo_root, mode),
        failures,
    );
    if mode == ArtifactValidationMode::Full {
        run_audit(
            "source-closure host E2E execution audit",
            LeafCapabilityAudit::validate_host_e2e_execution(),
            failures,
        );
    }
    run_audit(
        "user-mandated replace source-route audit",
        UserMandatedReplaceRouteAudit::validate(),
        failures,
    );
    if mode == ArtifactValidationMode::Full {
        run_audit(
            "context-menu structural leaf contract audit",
            ContextMenuContractAudit::validate(&repo_root),
            failures,
        );
    }
}

fn parse_validation_mode(arguments: &[String]) -> Result<ArtifactValidationMode, String> {
    match arguments {
        [] => Ok(ArtifactValidationMode::KleRelease),
        [flag, value] if flag == "--mode" && value == "rc" => Ok(ArtifactValidationMode::Rc),
        [flag, value] if flag == "--mode" && value == "kle-release" => Ok(ArtifactValidationMode::KleRelease),
        [flag, value] if flag == "--mode" && value == "downstream-full" => Ok(ArtifactValidationMode::Full),
        [flag, value] if flag == "--mode" && value == "full" => Ok(ArtifactValidationMode::Full),
        _ => Err(
            "usage: katana-parity-check [--mode rc|kle-release|downstream-full|full] or katana-parity-check source-closure …"
                .to_string(),
        ),
    }
}

fn run_audit(name: &str, result: Result<(), String>, failures: &mut Vec<String>) {
    if let Err(error) = result {
        failures.push(format!("{name}: {error}"));
    }
}

#[cfg(test)]
#[path = "main_tests.rs"]
mod tests;
