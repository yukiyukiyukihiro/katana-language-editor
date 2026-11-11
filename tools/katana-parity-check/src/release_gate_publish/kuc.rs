use crate::release_gate::ReleaseGateAudit;

const PUBLISH_HELPER_CALL: &str = "kuc_release_set=\"$(python3 \"${SCRIPT_DIR}/kuc_release_set.py\" --manifest \"${workspace_manifest}\")\"";
const BLOCKER_HELPER_CALL: &str = "if ! kuc_dependency_output=\"$(python3 \"${SCRIPT_DIR}/kuc_release_set.py\" --manifest \"${PWD}/Cargo.toml\" 2>&1)\"; then";
const VERSIONED_REGISTRY_CHECK: &str =
    "if ! cargo info \"${package}@${registry_version}\" --registry crates-io >/dev/null 2>&1; then";
const PUBLISH_RESULT_LOOP: &[&str] = &[
    "local workspace_manifest=\"${PWD}/Cargo.toml\"",
    "while IFS=$'\\t' read -r package registry_version; do",
    "[[ -n \"${package}\" && -n \"${registry_version}\" ]] || {",
    "done <<< \"${kuc_release_set}\"",
];
const HELPER_POLICY_EVIDENCE: &[&str] = &[
    "DEPENDENCY = \"katana-ui-core\"",
    "APPROVED_VERSION = \"",
    "REQUIRED_FEATURES = frozenset({\"egui\", \"text-raster\"})",
    "CRATES_IO_SOURCES = frozenset({",
    "version != f\"={APPROVED_VERSION}\"",
    "REQUIRED_FEATURES.difference(features)",
    "for key in (\"path\", \"git\"):",
    "if \"registry\" in declaration:",
    "def validate_metadata(metadata: object, lockfile: object)",
    "dependency.get(\"req\") != f\"={APPROVED_VERSION}\"",
    "dependency.get(\"source\")",
    "source not in CRATES_IO_SOURCES",
    "[\"cargo\", \"metadata\", \"--format-version\", \"1\", \"--locked\",",
    "\"--manifest-path\", str(manifest_path)",
    "metadata.get(\"workspace_members\")",
    "resolve.get(\"nodes\") if isinstance(resolve, dict) else None",
    "node_by_id.get(package[\"id\"])",
    "Cargo.lock does not contain the canonical",
    "CHECKSUM_PATTERN.fullmatch(checksum)",
    "validate_metadata(metadata, lockfile)",
    "package, version = validate_manifest(read_manifest(args.manifest))",
    "read_workspace_metadata(args.manifest)",
    "print(f\"{package}\\t{version}\")",
];

impl ReleaseGateAudit {
    pub(crate) fn validate_kuc_release_set_gate(
        publish_lines: &[&str],
        blocker_lines: &[&str],
        helper: &str,
    ) -> Result<(), String> {
        validate_publish_wiring(publish_lines)?;
        validate_blocker_wiring(blocker_lines)?;
        validate_helper_policy(helper)?;
        validate_approved_pin(helper)
    }
}

fn validate_publish_wiring(lines: &[&str]) -> Result<(), String> {
    require_exact_line(lines, "require_kuc_release_set", "KUC release-set gate")?;
    require_exact_line(lines, PUBLISH_HELPER_CALL, "KUC helper invocation")?;
    require_exact_line(lines, VERSIONED_REGISTRY_CHECK, "versioned crates.io check")?;
    for expected in PUBLISH_RESULT_LOOP {
        require_exact_line(lines, expected, "KUC package/version result handling")?;
    }
    let gate = ReleaseGateAudit::exact_line_index(lines, "require_kuc_release_set")
        .ok_or_else(|| "publish-crates.sh must verify the KUC release set".to_string())?;
    let first_publish = ReleaseGateAudit::line_index(lines, "publish_if_needed ")
        .ok_or_else(|| "publish-crates.sh must contain a KLE publish step".to_string())?;
    if gate >= first_publish {
        return Err("KUC release-set verification must precede every KLE publish".to_string());
    }
    reject_kuc_publish(lines)
}

fn validate_blocker_wiring(lines: &[&str]) -> Result<(), String> {
    require_exact_line(
        lines,
        BLOCKER_HELPER_CALL,
        "release blocker helper invocation",
    )?;
    require_any_line(lines, "kuc-registry-dependency", "KUC dependency blocker")
}

fn validate_helper_policy(helper: &str) -> Result<(), String> {
    for required in HELPER_POLICY_EVIDENCE {
        if !helper.lines().any(|line| line.contains(required)) {
            return Err(format!(
                "KUC release helper is missing policy wiring: {required}"
            ));
        }
    }
    Ok(())
}

fn validate_approved_pin(helper: &str) -> Result<(), String> {
    let pins = helper
        .lines()
        .filter_map(|line| {
            line.trim()
                .strip_prefix("APPROVED_VERSION = \"")?
                .strip_suffix('"')
        })
        .collect::<Vec<_>>();
    if pins.len() != 1 {
        return Err("KUC release helper must declare one approved version".to_string());
    }
    let workspace_pin = ReleaseGateAudit::workspace_kuc_version()?;
    if workspace_pin != pins[0] {
        return Err(format!(
            "KUC helper approved pin {} does not match workspace pin {workspace_pin}",
            pins[0]
        ));
    }
    Ok(())
}

fn reject_kuc_publish(lines: &[&str]) -> Result<(), String> {
    if lines.iter().any(|line| {
        line.contains("publish_if_needed katana-ui-core")
            || (line.contains("cargo publish") && line.contains("katana-ui-core"))
    }) {
        return Err("publish-crates.sh must not publish KUC crates".to_string());
    }
    Ok(())
}

fn require_exact_line(lines: &[&str], expected: &str, label: &str) -> Result<(), String> {
    if ReleaseGateAudit::exact_line_index(lines, expected).is_none() {
        return Err(format!("release source is missing {label}: {expected}"));
    }
    Ok(())
}

fn require_any_line(lines: &[&str], expected: &str, label: &str) -> Result<(), String> {
    if !lines.iter().any(|line| line.contains(expected)) {
        return Err(format!("release source is missing {label}: {expected}"));
    }
    Ok(())
}
