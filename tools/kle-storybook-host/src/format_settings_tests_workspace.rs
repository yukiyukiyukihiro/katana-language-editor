use super::{FormatConfigOrigin, FormatSettings};

#[test]
fn caller_workspace_format_settings_select_config_and_preserve_ignored_rules()
-> Result<(), Box<dyn std::error::Error>> {
    let directory = tempfile::tempdir()?;
    let workspace_config = directory.path().join(".markdownlint.json");
    let global_config = directory.path().join("global.json");
    std::fs::write(&workspace_config, r#"{"MD022": true, "MD047": true}"#)?;
    std::fs::write(&global_config, r#"{"MD022": true, "MD047": false}"#)?;
    let settings = serde_json::json!({
        "linter": {
            "enabled": true,
            "use_workspace_local_config": true,
            "rule_severity": {"MD022": "ignore", "MD047": "warning"}
        }
    });
    let resolved = FormatSettings::for_workspace(&settings, Some(directory.path()), global_config)
        .resolve()?;
    assert_eq!(resolved.origin, FormatConfigOrigin::File(workspace_config));
    assert!(!resolved.options.rules["MD022"].enabled);
    assert!(resolved.options.rules["MD047"].enabled);
    Ok(())
}
