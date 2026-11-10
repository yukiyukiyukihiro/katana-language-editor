use super::{FormattingPolicy, MarkdownLintOptions, MarkdownLintRuleConfig};
use std::collections::{BTreeSet, HashMap};

const ACTIVE_FORMATTING_RULES: [&str; 9] = [
    "MD005", "MD007", "MD012", "MD022", "MD030", "MD031", "MD032", "MD047", "MD058",
];

#[test]
fn metadata_active_rule_ids_match_formatting_reference() -> Result<(), Box<dyn std::error::Error>> {
    let metadata = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options();
    let mut active: Vec<_> = metadata
        .rules
        .iter()
        .filter_map(|(id, config)| config.enabled.then_some(id.as_str()))
        .collect();
    active.sort_unstable();
    let mut expected = ACTIVE_FORMATTING_RULES.to_vec();
    expected.sort_unstable();
    assert_eq!(active, expected);
    assert!(metadata.rules.contains_key("MD013"));
    assert!(!metadata.rules.get("MD013").is_some_and(|rule| rule.enabled));
    Ok(())
}

fn unrelated_rule_options() -> MarkdownLintOptions {
    let mut options = ::katana_markdown_linter::MarkdownFormatter::layout_lint_options();
    for (id, properties) in [
        (
            "MD013",
            HashMap::from([("line_length".to_owned(), "72".to_owned())]),
        ),
        (
            "MD009",
            HashMap::from([("strict".to_owned(), "true".to_owned())]),
        ),
        ("MD041", HashMap::new()),
        (
            "CUSTOM",
            HashMap::from([("kept".to_owned(), "yes".to_owned())]),
        ),
    ] {
        options.rules.insert(
            id.to_owned(),
            MarkdownLintRuleConfig {
                enabled: true,
                properties,
            },
        );
    }
    options
}

#[test]
fn prepare_disables_unrelated_rules_and_preserves_metadata_and_input()
-> Result<(), Box<dyn std::error::Error>> {
    let options = unrelated_rule_options();
    let original = options.clone();
    let prepared = FormattingPolicy::prepare(&options);

    assert_eq!(options, original);
    let prepared_keys: BTreeSet<_> = prepared.rules.keys().collect();
    let original_keys: BTreeSet<_> = original.rules.keys().collect();
    assert_eq!(prepared_keys, original_keys);
    for id in ["MD013", "MD009", "MD041", "CUSTOM"] {
        let config = prepared.rules.get(id).ok_or("rule missing")?;
        assert!(!config.enabled, "{id} must be disabled by KLE policy");
    }
    for id in ["MD013", "MD009", "MD041", "CUSTOM"] {
        assert_eq!(prepared.rules[id].properties, original.rules[id].properties);
    }
    Ok(())
}

fn disabled_md022_with_properties() -> MarkdownLintOptions {
    let mut options = MarkdownLintOptions::default();
    let properties = HashMap::from([
        ("include_front_matter".to_owned(), "false".to_owned()),
        ("custom_property".to_owned(), "kept".to_owned()),
    ]);
    options.rules.insert(
        "MD022".to_owned(),
        MarkdownLintRuleConfig {
            enabled: false,
            properties,
        },
    );
    options
}

#[test]
fn md022_compatibility_preserves_settings_and_overrides_front_matter()
-> Result<(), Box<dyn std::error::Error>> {
    let options = disabled_md022_with_properties();
    let original = options.clone();
    let prepared = FormattingPolicy::prepare(&options);
    assert!(!prepared.rules["MD022"].enabled);
    assert_eq!(
        prepared.rules["MD022"].properties["include_front_matter"],
        "true"
    );
    assert_eq!(
        prepared.rules["MD022"].properties["custom_property"],
        "kept"
    );
    assert_eq!(options, original);
    Ok(())
}

#[test]
fn missing_md022_inserts_only_enabled_compatibility_entry() -> Result<(), Box<dyn std::error::Error>>
{
    let mut options = MarkdownLintOptions::default();
    options.rules.remove("MD022");
    let original_keys = options.rules.keys().cloned().collect::<Vec<_>>();
    let prepared = FormattingPolicy::prepare(&options);
    let md022 = prepared
        .rules
        .get("MD022")
        .ok_or("MD022 compatibility entry missing")?;
    assert!(md022.enabled);
    assert_eq!(md022.properties["include_front_matter"], "true");
    assert_eq!(prepared.rules.len(), original_keys.len() + 1);
    assert!(!options.rules.contains_key("MD022"));
    for key in original_keys {
        assert!(prepared.rules.contains_key(&key));
    }
    Ok(())
}
