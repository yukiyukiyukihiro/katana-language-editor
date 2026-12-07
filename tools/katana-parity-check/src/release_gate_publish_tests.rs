use crate::release_gate::ReleaseGateAudit;

fn assert_error_contains(result: Result<(), String>, expected: &str) -> Result<(), String> {
    match result {
        Ok(()) => Err(format!("expected error containing {expected}, got Ok")),
        Err(error) if error.contains(expected) => Ok(()),
        Err(error) => Err(format!("expected error containing {expected}, got {error}")),
    }
}

fn validate_sources(publish: &str, blocker: &str, helper: &str) -> Result<(), String> {
    ReleaseGateAudit::validate_kuc_release_set_gate(
        &publish.lines().collect::<Vec<_>>(),
        &blocker.lines().collect::<Vec<_>>(),
        helper,
    )
}

fn assert_helper_mutation_rejected(helper: &str, expected: &str) -> Result<(), String> {
    if helper == crate::release_gate_sources::KUC_RELEASE_SET_HELPER {
        return Err("helper mutation did not change its source".to_string());
    }
    assert_error_contains(
        validate_sources(
            crate::release_gate_sources::PUBLISH_CRATES,
            crate::release_gate_sources::RELEASE_BLOCKERS,
            helper,
        ),
        expected,
    )
}

fn assert_publish_mutation_rejected(publish: &str, expected: &str) -> Result<(), String> {
    assert_error_contains(
        validate_sources(
            publish,
            crate::release_gate_sources::RELEASE_BLOCKERS,
            crate::release_gate_sources::KUC_RELEASE_SET_HELPER,
        ),
        expected,
    )
}

fn assert_gate_order_mutation_rejected() -> Result<(), String> {
    let source = crate::release_gate_sources::PUBLISH_CRATES;
    let gate = source
        .find("require_kuc_release_set\n")
        .ok_or_else(|| "KUC gate missing from fixture".to_string())?;
    let gate_end = gate + "require_kuc_release_set\n".len();
    let reordered = format!(
        "{}{}{}",
        &source[..gate],
        &source[gate_end..],
        &source[gate..gate_end]
    );
    assert_ne!(reordered, source);
    assert_error_contains(
        ReleaseGateAudit::validate_kuc_release_set_gate_from_lines(
            &reordered.lines().collect::<Vec<_>>(),
        ),
        "must precede",
    )
}

fn assert_blocker_helper_mutation_rejected() -> Result<(), String> {
    let original = crate::release_gate_sources::RELEASE_BLOCKERS;
    let blocker = original.replace(
        "if ! kuc_dependency_output=\"$(python3 \"${SCRIPT_DIR}/kuc_release_set.py\" --manifest \"${PWD}/Cargo.toml\" 2>&1)\"; then",
        "if false; then",
    );
    assert_ne!(blocker, original);
    assert_error_contains(
        validate_sources(
            crate::release_gate_sources::PUBLISH_CRATES,
            &blocker,
            crate::release_gate_sources::KUC_RELEASE_SET_HELPER,
        ),
        "release blocker helper invocation",
    )
}

fn assert_kuc_publish_mutation_rejected() -> Result<(), String> {
    let original = crate::release_gate_sources::PUBLISH_CRATES;
    let publish = original.replace(
        "publish_if_needed katana-language-editor \"${CARGO_REGISTRY_TOKEN}\"",
        "publish_if_needed katana-ui-core \"${CARGO_REGISTRY_TOKEN}\"",
    );
    assert_ne!(publish, original);
    assert_publish_mutation_rejected(&publish, "must not publish KUC crates")
}

#[test]
fn publish_crates_waits_for_egui_visibility() -> Result<(), String> {
    ReleaseGateAudit::validate_publish_crate_visibility_ordering()
}

#[test]
fn publish_crates_requires_kuc_release_set_before_kle_publish() -> Result<(), String> {
    ReleaseGateAudit::validate_kuc_release_set_gate_from_lines(
        &crate::release_gate_sources::PUBLISH_CRATES
            .lines()
            .collect::<Vec<_>>(),
    )?;

    let helper = crate::release_gate_sources::KUC_RELEASE_SET_HELPER.replace(
        "REQUIRED_FEATURES = frozenset({\"egui\", \"text-raster\"})",
        "REQUIRED_FEATURES = frozenset({\"egui\"})",
    );
    assert_helper_mutation_rejected(&helper, "REQUIRED_FEATURES = frozenset")?;

    let helper = crate::release_gate_sources::KUC_RELEASE_SET_HELPER.replace(
        "read_workspace_metadata(args.manifest)",
        "read_workspace_metadata(args.path)",
    );
    assert_helper_mutation_rejected(&helper, "read_workspace_metadata(args.manifest)")?;

    reject_weak_metadata_checks()
}

fn reject_weak_metadata_checks() -> Result<(), String> {
    for (needle, replacement, expected) in [
        (
            "[\"cargo\", \"metadata\", \"--format-version\", \"1\", \"--locked\",",
            "[\"cargo\", \"metadata\", \"--format-version\", \"1\",",
            "--locked",
        ),
        (
            "resolve.get(\"nodes\") if isinstance(resolve, dict) else None",
            "resolve.get(\"packages\") if isinstance(resolve, dict) else None",
            "resolve.get(\"nodes\")",
        ),
        (
            "validate_metadata(metadata, lockfile)",
            "validate_metadata(metadata)",
            "validate_metadata(metadata, lockfile)",
        ),
    ] {
        let helper =
            crate::release_gate_sources::KUC_RELEASE_SET_HELPER.replace(needle, replacement);
        assert_helper_mutation_rejected(&helper, expected)?;
    }
    Ok(())
}

#[test]
fn publish_crates_rejects_omitted_kuc_target() -> Result<(), String> {
    let helper = crate::release_gate_sources::KUC_RELEASE_SET_HELPER.replace(
        "DEPENDENCY = \"katana-ui-core\"",
        "DEPENDENCY = \"not-a-kuc-crate\"",
    );
    assert_helper_mutation_rejected(&helper, "DEPENDENCY = \"katana-ui-core\"")?;

    let publish = crate::release_gate_sources::PUBLISH_CRATES.replace(
        "kuc_release_set=\"$(python3",
        "kuc_release_set_removed=\"$(python3",
    );
    assert_ne!(publish, crate::release_gate_sources::PUBLISH_CRATES);
    assert_publish_mutation_rejected(&publish, "KUC helper invocation")
}

#[test]
fn publish_crates_rejects_omitted_kuc_version() -> Result<(), String> {
    let source = crate::release_gate_sources::PUBLISH_CRATES.replace(
        "cargo info \"${package}@${registry_version}\" --registry crates-io",
        "cargo info \"${package}\" --registry crates-io",
    );
    assert_ne!(source, crate::release_gate_sources::PUBLISH_CRATES);
    assert_error_contains(
        validate_sources(
            &source,
            crate::release_gate_sources::RELEASE_BLOCKERS,
            crate::release_gate_sources::KUC_RELEASE_SET_HELPER,
        ),
        "versioned crates.io check",
    )?;

    for version in ["0.4.2", "0.4.5", "0.5.0", "0.5.1", "0.5.2"] {
        let helper = crate::release_gate_sources::KUC_RELEASE_SET_HELPER.replace(
            "APPROVED_VERSION = \"0.7.8\"",
            &format!("APPROVED_VERSION = \"{version}\""),
        );
        assert_helper_mutation_rejected(&helper, "does not match workspace pin")?;
    }

    Ok(())
}

#[test]
fn publish_crates_rejects_kuc_gate_after_publish() -> Result<(), String> {
    assert_gate_order_mutation_rejected()?;
    assert_blocker_helper_mutation_rejected()?;
    assert_kuc_publish_mutation_rejected()
}

#[test]
fn publish_crates_ordering_fails_without_egui_visibility_wait() -> Result<(), String> {
    let original = crate::release_gate_sources::PUBLISH_CRATES;
    let source = original.replace("\nwait_for_crate katana-language-editor-egui\n", "\n");
    assert_ne!(source, original);
    let result = ReleaseGateAudit::validate_publish_crate_visibility_from_lines(
        &source.lines().collect::<Vec<_>>(),
    );
    assert_error_contains(result, "katana-language-editor-egui")
}
