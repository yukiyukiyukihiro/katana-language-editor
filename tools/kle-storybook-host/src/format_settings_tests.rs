use super::{FormatConfigOrigin, FormatSettings};
use std::collections::BTreeSet;
use std::fs;

#[path = "format_settings_tests_fallback.rs"]
mod fallback;

fn settings(root: &std::path::Path) -> FormatSettings {
    FormatSettings {
        enabled: true,
        workspace_local: true,
        workspace_root: Some(root.to_path_buf()),
        global_config_file: root.join("global.json"),
        ignored_rules: BTreeSet::new(),
    }
}

#[test]
fn json_precedes_jsonc_and_global() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    fs::write(dir.path().join(".markdownlint.json"), r#"{"MD013": false}"#)?;
    fs::write(dir.path().join(".markdownlint.jsonc"), r#"{"MD013": true}"#)?;
    fs::write(dir.path().join("global.json"), r#"{"MD013": true}"#)?;

    let resolved = settings(dir.path()).resolve()?;
    assert_eq!(
        resolved.origin,
        FormatConfigOrigin::File(dir.path().join(".markdownlint.json"))
    );
    assert!(!resolved.options.rules["MD013"].enabled);
    Ok(())
}

#[test]
fn jsonc_precedes_global_when_json_is_missing() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    fs::write(
        dir.path().join(".markdownlint.jsonc"),
        "{\n  // Exercise JSONC comment parsing.\n  \"MD013\": false\n}",
    )?;
    fs::write(dir.path().join("global.json"), r#"{"MD013": true}"#)?;

    let resolved = settings(dir.path()).resolve()?;
    assert_eq!(
        resolved.origin,
        FormatConfigOrigin::File(dir.path().join(".markdownlint.jsonc"))
    );
    assert!(!resolved.options.rules["MD013"].enabled);
    Ok(())
}

#[test]
fn workspace_local_false_uses_global() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    fs::write(dir.path().join(".markdownlint.json"), r#"{"MD013": false}"#)?;
    fs::write(dir.path().join("global.json"), r#"{"MD013": true}"#)?;
    let mut input = settings(dir.path());
    input.workspace_local = false;

    let resolved = input.resolve()?;
    assert_eq!(
        resolved.origin,
        FormatConfigOrigin::File(dir.path().join("global.json"))
    );
    assert!(resolved.options.rules["MD013"].enabled);
    Ok(())
}

#[test]
fn missing_workspace_uses_global() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let root = dir.path().join("missing-workspace");
    fs::write(dir.path().join("global.json"), r#"{"MD013": false}"#)?;
    let mut input = settings(dir.path());
    input.workspace_root = Some(root);

    let resolved = input.resolve()?;
    assert_eq!(
        resolved.origin,
        FormatConfigOrigin::File(dir.path().join("global.json"))
    );
    assert!(!resolved.options.rules["MD013"].enabled);
    Ok(())
}

#[test]
fn no_workspace_or_global_uses_bundled_options() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let mut input = settings(dir.path());
    input.workspace_root = None;

    let resolved = input.resolve()?;
    assert_eq!(resolved.origin, FormatConfigOrigin::BundledDefault);
    assert_eq!(
        resolved.options.rules["MD007"].properties["start_indent"],
        "2"
    );
    assert_eq!(
        resolved.options.rules["MD007"].properties["start_indented"],
        "false"
    );
    assert!(!resolved.options.rules["MD013"].enabled);
    assert_eq!(resolved.options.rules["MD012"].properties["maximum"], "1");
    assert_eq!(
        resolved.options.rules["MD048"].properties["style"],
        "consistent"
    );
    Ok(())
}

#[test]
fn invalid_selected_workspace_file_falls_back_and_retains_error()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let selected = dir.path().join(".markdownlint.json");
    fs::write(&selected, "{")?;
    fs::write(dir.path().join(".markdownlint.jsonc"), r#"{"MD013": true}"#)?;
    fs::write(dir.path().join("global.json"), r#"{"MD013": true}"#)?;

    let resolved = settings(dir.path()).resolve()?;
    assert_eq!(resolved.origin, FormatConfigOrigin::BundledDefault);
    let rejected = resolved
        .rejected
        .ok_or("selected file failure was not retained")?;
    assert_eq!(rejected.path, selected);
    assert!(!rejected.error.to_string().is_empty());
    Ok(())
}

#[test]
fn ignore_disables_known_and_unknown_rules_without_changing_properties()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    fs::write(
        dir.path().join("global.json"),
        r#"{"MD007":{"start_indent":4}}"#,
    )?;
    let mut input = settings(dir.path());
    input.workspace_local = false;
    input
        .ignored_rules
        .extend(["MD007".to_owned(), "UNKNOWN".to_owned()]);
    let before = input.clone();

    let resolved = input.resolve()?;
    assert_eq!(input.enabled, before.enabled);
    assert_eq!(input.workspace_local, before.workspace_local);
    assert_eq!(input.workspace_root, before.workspace_root);
    assert_eq!(input.global_config_file, before.global_config_file);
    assert_eq!(input.ignored_rules, before.ignored_rules);
    assert!(!resolved.options.rules["MD007"].enabled);
    assert_eq!(
        resolved.options.rules["MD007"].properties["start_indent"],
        "4"
    );
    assert!(!resolved.options.rules["UNKNOWN"].enabled);
    Ok(())
}

#[test]
fn disabled_returns_disabled_without_config_io() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let mut input = settings(dir.path());
    input.enabled = false;
    input.global_config_file = dir.path().join("does-not-exist/global.json");
    input.ignored_rules.insert("MD013".to_owned());

    let resolved = input.resolve()?;
    assert!(!resolved.enabled);
    assert_eq!(resolved.origin, FormatConfigOrigin::Disabled);
    assert!(resolved.options.rules.is_empty());
    assert!(resolved.rejected.is_none());
    Ok(())
}

#[test]
fn unknown_user_rule_does_not_add_validation_or_trigger_fallback()
-> Result<(), Box<dyn std::error::Error>> {
    let dir = tempfile::tempdir()?;
    let path = dir.path().join("global.json");
    fs::write(&path, r#"{"UNRECOGNIZED_RULE":true}"#)?;
    let resolved = settings(dir.path()).resolve()?;
    assert_eq!(resolved.origin, FormatConfigOrigin::File(path));
    assert!(resolved.rejected.is_none());
    assert!(!resolved.options.rules.contains_key("UNRECOGNIZED_RULE"));
    Ok(())
}

#[path = "format_settings_tests_workspace.rs"]
mod workspace;
