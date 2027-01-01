use super::super::operational_fixture::fixture;
use super::super::operational_test_support::{TestResult, mutate_input, reject};

#[test]
fn root_raw_evidence_sha_and_schema_mismatch_reject() -> TestResult {
    for (name, key) in [
        ("revision", "katana_revision"),
        ("tree", "katana_tree"),
        ("external", "katana_external_ui"),
        ("user", "user_mandated_extensions"),
        ("aliases", "requirement_source_aliases"),
        ("kle", "kle_tree"),
        ("kuc", "kuc_tree"),
        ("generator", "generator_schema"),
    ] {
        let fixture = fixture(name)?;
        mutate_input(&fixture, |value| {
            let hash = serde_json::json!(
                "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            );
            if matches!(name, "tree" | "external" | "kle" | "kuc") {
                value["root"]["evidence"][key][0]["sha256"] = hash;
            } else {
                value["root"]["evidence"][key]["sha256"] = hash;
            }
            Ok(())
        })?;
        reject(fixture)?;
    }
    Ok(())
}

#[test]
fn schema_version_and_placeholder_evidence_metadata_reject() -> TestResult {
    let schema_fixture = fixture("schema-version")?;
    mutate_input(&schema_fixture, |value| {
        value["input_schema_version"] = serde_json::json!(2);
        Ok(())
    })?;
    reject(schema_fixture)?;
    let placeholder_fixture = fixture("placeholder-evidence")?;
    mutate_input(&placeholder_fixture, |value| {
        value["root"]["evidence"]["katana_revision"]["capture_id"] =
            serde_json::json!("placeholder");
        Ok(())
    })?;
    reject(placeholder_fixture)
}

#[test]
fn root_evidence_and_revision_mismatches_reject() -> TestResult {
    for field in [
        "katana_tree_fingerprint",
        "katana_external_ui_fingerprint",
        "user_mandated_extensions_fingerprint",
        "requirement_source_aliases_fingerprint",
        "kle_tree_fingerprint",
        "kuc_tree_fingerprint",
        "generator_fingerprint",
    ] {
        let fixture = fixture(field)?;
        mutate_input(&fixture, |value| {
            value["root"][field] = serde_json::json!(
                "sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
            );
            Ok(())
        })?;
        reject(fixture)?;
    }
    let fixture = fixture("revision")?;
    mutate_input(&fixture, |value| {
        value["root"]["katana_revision"] = serde_json::json!("deadbeef");
        Ok(())
    })?;
    reject(fixture)
}

#[test]
fn captured_requirement_source_alias_bytes_must_match_the_checker_ledger() -> TestResult {
    let fixture = fixture("aliases-content")?;
    let bytes = b"{}\n";
    std::fs::write(
        fixture
            .root
            .join("input/raw/provenance/editor-requirement-source-aliases.json"),
        bytes,
    )?;
    let hash = crate::source_closure::fingerprint::sha256_hex(bytes);
    mutate_input(&fixture, |value| {
        value["root"]["requirement_source_aliases_fingerprint"] = serde_json::json!(hash);
        value["root"]["evidence"]["requirement_source_aliases"]["sha256"] = serde_json::json!(hash);
        Ok(())
    })?;
    reject(fixture)
}

#[test]
fn invalid_path_exit_status_and_placeholder_evidence_reject() -> TestResult {
    for (name, path) in [("absolute", "/tmp/evidence"), ("traversal", "../evidence")] {
        let fixture = fixture(name)?;
        mutate_input(&fixture, |value| {
            value["root"]["evidence"]["katana_revision"]["path"] = serde_json::json!(path);
            Ok(())
        })?;
        reject(fixture)?;
    }
    let missing = fixture("missing")?;
    mutate_input(&missing, |value| {
        value["root"]["evidence"]["katana_revision"]["path"] = serde_json::json!("raw/missing");
        Ok(())
    })?;
    reject(missing)?;
    let exit = fixture("exit")?;
    mutate_input(&exit, |value| {
        value["root"]["evidence"]["katana_revision"]["exit_status"] = serde_json::json!(1);
        Ok(())
    })?;
    reject(exit)?;
    let placeholder = fixture("placeholder")?;
    mutate_input(&placeholder, |value| {
        value["root"]["katana_tree_fingerprint"] = serde_json::json!(
            "sha256:0000000000000000000000000000000000000000000000000000000000000000"
        );
        Ok(())
    })?;
    reject(placeholder)
}
