use super::*;

#[test]
fn rejects_invalid_descriptor_digest() {
    let mut invalid = descriptor(&["Run"]);
    invalid.locale_label_digests = vec!["not-a-digest".to_owned()];
    assert_eq!(
        HostTargetLocator::from_context_menu_case(&invalid),
        Err(HostTargetSelectionError::InvalidDescriptor)
    );
}

#[test]
fn rejects_accessible_name_mismatch_under_menu() {
    assert_eq!(
        locator(&["Run"]).select_current(&menu_tree(button(Some("Other")), vec![]), [1; 32]),
        Err(HostTargetSelectionError::AccessibleNameMismatch)
    );
}

#[test]
fn rejects_descriptor_digest_with_malformed_payload() {
    let mut invalid = descriptor(&["Run"]);
    invalid.locale_label_digests = vec!["sha256:zz".to_owned()];
    assert_eq!(
        HostTargetLocator::from_context_menu_case(&invalid),
        Err(HostTargetSelectionError::InvalidDescriptor)
    );
}

#[test]
fn rejects_descriptor_digest_with_uppercase_payload() {
    let mut invalid = descriptor(&["Run"]);
    invalid.locale_label_digests[0] = invalid.locale_label_digests[0].to_uppercase();
    assert_eq!(
        HostTargetLocator::from_context_menu_case(&invalid),
        Err(HostTargetSelectionError::InvalidDescriptor)
    );
}

#[test]
fn rejects_descriptor_digest_with_wrong_payload_length() {
    let mut invalid = descriptor(&["Run"]);
    invalid.locale_label_digests = vec!["sha256:00".to_owned()];
    assert_eq!(
        HostTargetLocator::from_context_menu_case(&invalid),
        Err(HostTargetSelectionError::InvalidDescriptor)
    );
}

#[test]
fn rejects_empty_descriptor_digest_set() {
    let mut invalid = descriptor(&["Run"]);
    invalid.locale_label_digests.clear();
    assert_eq!(
        HostTargetLocator::from_context_menu_case(&invalid),
        Err(HostTargetSelectionError::InvalidDescriptor)
    );
}

#[test]
fn legacy_locator_api_still_selects_without_menu_requirement() {
    let locator = HostTargetLocator::from_accessible_name(Role::Button, "Run");
    assert!(
        locator
            .select_current(
                &update(vec![(NodeId(ROOT_NODE_ID), button(Some("Run")))]),
                [1; 32]
            )
            .is_ok()
    );
}
