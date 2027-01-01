use super::super::drag_catalog::IssuedDragCatalog;
use super::super::{RetainedTabSession, TabCatalog};
use super::support::{Case, TestResult};
use crate::workspace_owner::projection::tabs::catalog::RootRow;
use crate::workspace_owner::projection::tabs::catalog::TabRow;

#[test]
fn missing_record_and_invalid_order_cannot_issue_drag() -> TestResult {
    for invalid in 0..4 {
        let case = Case::new()?;
        let mut owner = case.owner.borrow_mut();
        let mut catalog = TabCatalog::new(&owner)?;
        catalog.drag_offered = true;
        match invalid {
            0 => catalog.tabs.first_mut().ok_or("missing tab")?.identity = uuid::Uuid::new_v4(),
            1 => catalog.order.push(RootRow::Tab(usize::MAX)),
            2 => catalog
                .groups
                .first_mut()
                .ok_or("missing group")?
                .members
                .push(usize::MAX),
            _ => catalog.order.push(RootRow::Tab(0)),
        }
        let stamp = owner.binding_stamp()?;
        let revision = owner.projection.revision;
        let lease =
            RetainedTabSession::issue(&case.owner, &mut owner, case.root, stamp, revision, catalog);
        assert!(lease.is_err());
        assert!(owner.apply_pending_tab_action()?.is_none());
    }
    Ok(())
}

#[test]
fn duplicate_record_occurrences_keep_both_visible_positions() -> TestResult {
    let case = Case::new()?;
    let owner = case.owner.borrow();
    let mut catalog = TabCatalog::new(&owner)?;
    let first = catalog.tabs.first().ok_or("missing tab")?;
    let raw = owner
        .resolve_record_slot(first.identity)
        .ok_or("missing record")?;
    let duplicate = TabRow {
        target: first.target.clone(),
        identity: first.identity,
        path: first.path.clone(),
        group: None,
        label: first.label.clone(),
        active: first.active,
        dirty: first.dirty,
        pinned: first.pinned,
        virtual_path: first.virtual_path,
    };
    catalog.order.push(RootRow::Tab(catalog.tabs.len()));
    catalog.tabs.push(duplicate);
    catalog.drag_offered = true;
    catalog.bind_generation(uuid::Uuid::new_v4())?;
    let issued = IssuedDragCatalog::new(&owner, &catalog)
        .map_err(|error| format!("issued catalog: {error:?}"))?;
    let visible = issued.visible_raw();
    assert_eq!(visible.iter().filter(|&&index| index == raw).count(), 2);
    Ok(())
}
