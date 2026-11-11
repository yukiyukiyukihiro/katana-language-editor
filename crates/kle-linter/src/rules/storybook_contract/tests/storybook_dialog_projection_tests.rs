use super::super::{FORBIDDEN_PATTERNS, StorybookContractRule};

const ROOT_SOURCES: &[&str] = &[
    include_str!("../../../../../../tools/kle-storybook/src/root_runtime/workspace_projection.rs"),
    include_str!("../../../../../../tools/kle-storybook/src/host_workspace/search_dialog.rs"),
    include_str!("../../../../../../tools/kle-storybook/src/host_types_runtime/constructors.rs"),
    include_str!("../../../../../../tools/kle-storybook/src/root_runtime/domain_error.rs"),
];

#[test]
fn real_dialog_relays_keep_payload_construction_outside_the_launcher() {
    for source in ROOT_SOURCES {
        assert!(
            forbidden(source).is_empty(),
            "forbidden relay: {:?}",
            forbidden(source)
        );
    }
}

#[test]
fn dialog_payload_construction_cannot_be_appended_to_a_valid_relay() {
    for source in ROOT_SOURCES {
        for payload in [
            "SelectionDialogProjection",
            "SearchResultProjection",
            "SearchResultMode",
            "SearchResultRow",
        ] {
            let changed = format!("{source}\nfn invalid() {{ let _ = {payload}::new(); }}");
            assert!(
                forbidden(&changed).contains(&payload),
                "payload escaped: {payload}"
            );
        }
    }
}

#[test]
fn opaque_lease_and_error_type_names_are_not_payloads() {
    for source in [
        "SelectionDialogProjectionLease",
        "SelectionDialogProjectionError",
    ] {
        assert!(forbidden(source).is_empty());
    }
}

fn forbidden(source: &str) -> Vec<&'static str> {
    FORBIDDEN_PATTERNS
        .iter()
        .filter_map(|(_, pattern)| {
            StorybookContractRule::first_line(source, pattern).map(|_| *pattern)
        })
        .collect()
}
