#![cfg(test)]

use super::{TabCatalog, TestResult, assertions, fixture};

#[test]
fn catalog_maps_only_the_requested_group_without_consuming_owner_state() -> TestResult {
    for requested in [None, Some("g"), Some("other")] {
        let case = fixture::case_with_setup(Some(0), false, |owner| {
            owner.pending_inline_rename_group = requested.map(str::to_owned);
            Ok(())
        })?;
        let before = case.snapshot()?;
        let catalog = TabCatalog::new(&case.owner.borrow())?;
        assert_eq!(catalog.groups.len(), 1);
        assert_eq!(
            catalog.groups[0].inline_rename_requested,
            requested == Some("g")
        );
        assert!(catalog.groups[0].rename_offered);
        assertions::assert_unchanged(&case, &before)?;
    }
    Ok(())
}

#[test]
fn catalog_never_redirects_a_pending_request_to_a_different_group() -> TestResult {
    let case = fixture::case_with_setup(Some(0), false, |owner| {
        let mut groups = owner.context.groups.groups().to_vec();
        let mut second = groups[0].clone();
        second.id = "second".into();
        second.members.clear();
        groups.push(second);
        owner.context.groups = crate::TextTabGroups::new(groups);
        owner.pending_inline_rename_group = Some("second".into());
        Ok(())
    })?;
    let before = case.snapshot()?;
    let catalog = TabCatalog::new(&case.owner.borrow())?;
    assert_eq!(catalog.groups.len(), 2);
    assert!(!catalog.groups[0].inline_rename_requested);
    assert!(catalog.groups[1].inline_rename_requested);
    assert!(catalog.groups.iter().all(|group| group.rename_offered));
    assertions::assert_unchanged(&case, &before)
}
