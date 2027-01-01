use super::locked_history as sources;
use super::{ISOLATED_LINUX_ENTRYPOINT, LOCKED_HISTORY_MANIFEST};
use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_sources::JUSTFILE;

fn validate(justfile: &str, manifest: &str, entrypoint: &str) -> Result<(), String> {
    sources::LockedHistoryGate::validate(
        &justfile.lines().collect::<Vec<_>>(),
        manifest,
        entrypoint,
    )
}

fn assert_error_contains(result: Result<(), String>, expected: &str) -> Result<(), String> {
    match result {
        Ok(()) => Err(format!("expected error containing {expected}, got Ok")),
        Err(error) if error.contains(expected) => Ok(()),
        Err(error) => Err(format!("expected error containing {expected}, got {error}")),
    }
}

fn mutate(source: &str, anchor: &str, replacement: &str) -> String {
    assert!(source.contains(anchor), "mutation anchor missing: {anchor}");
    source.replacen(anchor, replacement, 1)
}

fn reject_recipe(anchor: &str, replacement: &str, expected: &str) -> Result<(), String> {
    let justfile = mutate(JUSTFILE, anchor, replacement);
    let lines = justfile.lines().collect::<Vec<_>>();
    assert_error_contains(
        ReleaseGateAudit::validate_release_dependency_graph_from_lines(&lines),
        expected,
    )
}

fn reject_manifest(anchor: &str, replacement: &str, expected: &str) -> Result<(), String> {
    let manifest = mutate(LOCKED_HISTORY_MANIFEST, anchor, replacement);
    assert_error_contains(
        validate(JUSTFILE, &manifest, ISOLATED_LINUX_ENTRYPOINT),
        expected,
    )
}

#[test]
fn locked_history_contract_accepts_current_sources() -> Result<(), String> {
    ReleaseGateAudit::validate_release_dependency_graph_from_lines(
        &JUSTFILE.lines().collect::<Vec<_>>(),
    )?;
    validate(JUSTFILE, LOCKED_HISTORY_MANIFEST, ISOLATED_LINUX_ENTRYPOINT)
}

#[test]
fn locked_history_rejects_missing_parent_dependency() -> Result<(), String> {
    reject_recipe(
        "katana-authoring-oracle-check: katana-formatting-reference-check katana-locked-history-oracle-check",
        "katana-authoring-oracle-check: katana-formatting-reference-check",
        "must depend",
    )
}

#[test]
fn locked_history_rejects_missing_or_duplicate_recipe() -> Result<(), String> {
    let header = "katana-locked-history-oracle-check:";
    reject_recipe(header, "", "exactly one")?;
    reject_recipe(header, &format!("{header}\n{header}"), "exactly one")
}

#[test]
fn locked_history_rejects_filtered_ignored_or_extra_commands() -> Result<(), String> {
    let anchor = format!("    {}", sources::LOCKED_COMMAND);
    for suffix in [
        " selected_test",
        " --test selected_test",
        " || true",
        "\n\n    echo extra",
        "\n    \n# intervening comment\n    echo extra",
    ] {
        reject_recipe(&anchor, &format!("{anchor}{suffix}"), "exact locked")?;
    }
    Ok(())
}

#[test]
fn locked_history_accepts_body_comments_and_blanks() -> Result<(), String> {
    let anchor = format!("    {}", sources::LOCKED_COMMAND);
    let justfile = mutate(
        JUSTFILE,
        &anchor,
        &format!("\n    # locked oracle\n{anchor}\n    \n    # end"),
    );
    validate(
        &justfile,
        LOCKED_HISTORY_MANIFEST,
        ISOLATED_LINUX_ENTRYPOINT,
    )
}

#[test]
fn locked_history_retains_existing_kuc_error_order() -> Result<(), String> {
    let justfile = mutate(
        JUSTFILE,
        "    {{CARGO}} run --locked -p kle-kuc-contract-check",
        "    true",
    );
    let justfile = mutate(&justfile, "katana-locked-history-oracle-check:", "");
    assert_error_contains(
        ReleaseGateAudit::validate_release_dependency_graph_from_lines(
            &justfile.lines().collect::<Vec<_>>(),
        ),
        "actual KUC verifier",
    )
}

#[test]
fn locked_history_rejects_wrong_family_pins_and_non_registry_keys() -> Result<(), String> {
    for name in ["egui", "epaint", "ecolor", "emath", "epaint_default_fonts"] {
        let anchor = format!("{name} = {{ version = \"=0.36.1\"");
        reject_manifest(
            &anchor,
            &format!("{name} = {{ version = \"=0.36.2\""),
            "=0.36.1",
        )?;
        for override_key in [
            "path = \"../override\"",
            "git = \"https://example.invalid/override\"",
            "registry = \"alternate\"",
            "package = \"alternate\"",
            "workspace = true",
        ] {
            reject_manifest(
                &anchor,
                &format!("{anchor}, {override_key}"),
                "registry dependency keys",
            )?;
        }
    }
    Ok(())
}

#[test]
fn locked_history_rejects_patch_and_replace_overrides() -> Result<(), String> {
    for override_table in [
        "[patch.crates-io]\nepaint = { path = \"../override\" }",
        "[replace]\n\"epaint:0.36.1\" = { path = \"../override\" }",
        "[workspace.patch.crates-io]\nepaint = { path = \"../override\" }",
    ] {
        reject_manifest(
            "[workspace]",
            &format!("[workspace]\n\n{override_table}"),
            "override registry",
        )?;
    }
    Ok(())
}

#[test]
fn locked_history_rejects_removed_or_additional_fonts_and_publish() -> Result<(), String> {
    for features in ["features = []", "features = [\"default_fonts\", \"serde\"]"] {
        reject_manifest("features = [\"default_fonts\"]", features, "default_fonts")?;
    }
    reject_manifest("publish = false", "publish = true", "publish = false")
}

#[test]
fn locked_history_rejects_removed_font_dependency() -> Result<(), String> {
    reject_manifest(
        "epaint_default_fonts = { version = \"=0.36.1\" }",
        "",
        "exactly the five",
    )
}

#[cfg(test)]
#[path = "release_gate_locked_history_entrypoint_tests.rs"]
mod entrypoint_tests;
