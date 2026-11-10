#![cfg(test)]

use super::support::{Case, TestResult};
use crate::{GroupLifecycleAction as Action, TextTabGroups};
use std::rc::Rc;

fn apply(case: &Case, action: Action) -> TestResult {
    let result = case.owner.borrow_mut().apply_group_lifecycle(action)?;
    result.binding_epoch?;
    assert!(!result.outcome?.has_failed());
    Ok(())
}

fn rename(id: &str, name: &str) -> Action {
    Action::Rename {
        id: id.into(),
        name: name.into(),
    }
}

fn session(case: &Case) -> TestResult<Rc<super::super::RetainedTabSession>> {
    case.owner
        .borrow()
        .projection
        .retained_tabs
        .clone()
        .ok_or_else(|| "missing session".into())
}

fn group_target(
    session: &super::super::RetainedTabSession,
) -> TestResult<katana_ui_core::egui::text_command_surface::TabStripGroupTarget> {
    let port = session.port.borrow();
    let catalog = &port.as_ref().ok_or("missing port")?.catalog;
    Ok(catalog
        .groups
        .first()
        .ok_or("missing group")?
        .target
        .clone())
}

#[test]
fn public_attributes_preserve_target_but_replace_authorization() -> TestResult {
    let mut case = Case::new()?;
    let _ = case.issue()?;
    let old = session(&case)?;
    let old_target = group_target(&old)?;
    apply(&case, rename("g", "renamed"))?;
    apply(
        &case,
        Action::Recolor {
            id: "g".into(),
            color_hex: "#ABCDEF".into(),
        },
    )?;
    let _ = case.issue()?;
    let new = session(&case)?;
    let new_target = group_target(&new)?;
    assert_eq!(old_target, new_target);
    assert_ne!(old.identity, new.identity);
    assert_ne!(old.correlation, new.correlation);
    assert!(!old.active.get());
    Ok(())
}

#[test]
fn rejected_inactive_authority_preserves_display_carry() -> TestResult {
    let mut case = Case::new()?;
    let _ = case.issue()?;
    let old = session(&case)?;
    let old_target = group_target(&old)?;
    apply(&case, rename("g", "renamed"))?;
    assert!(!old.active.get());
    assert!(old.eligible_display_carry());
    let before = case.owner.borrow().view().groups.groups()[0].clone();
    reject_stale_recolor(&case, old.identity)?;
    let after = case.owner.borrow().view().groups.groups()[0].clone();
    assert_eq!(after.name, before.name);
    assert_eq!(after.color_hex, before.color_hex);
    assert!(old.eligible_display_carry());
    let _ = case.issue()?;
    let new = session(&case)?;
    assert_eq!(old_target, group_target(&new)?);
    assert_ne!(old.identity, new.identity);
    assert_ne!(old.correlation, new.correlation);
    Ok(())
}

fn reject_stale_recolor(case: &Case, token: uuid::Uuid) -> TestResult {
    let result = case.owner.borrow_mut().apply_queued_group_lifecycle(
        Action::Recolor {
            id: "g".into(),
            color_hex: "#ABCDEF".into(),
        },
        Some(token),
    );
    assert!(matches!(
        result,
        Err(crate::GroupPopupApplyError::ProjectionChanged)
    ));
    Ok(())
}

#[test]
fn missing_and_failed_updates_clear_carry() -> TestResult {
    let mut case = Case::new()?;
    let _ = case.issue()?;
    let old = session(&case)?;
    apply(&case, rename("g", "first"))?;
    apply(&case, rename("missing", "ignored"))?;
    let _ = case.issue()?;
    assert_ne!(old.display_identity, session(&case)?.display_identity);
    let old = session(&case)?;
    std::fs::rename(&case.settings, case.settings.with_extension("backup"))?;
    std::fs::create_dir(&case.settings)?;
    let result = case
        .owner
        .borrow_mut()
        .apply_group_lifecycle(rename("g", "failed"))?;
    result.binding_epoch?;
    assert!(result.outcome?.has_failed());
    let _ = case.issue()?;
    assert_ne!(old.display_identity, session(&case)?.display_identity);
    Ok(())
}

#[test]
fn separate_root_cannot_inherit() -> TestResult {
    let mut case = Case::new()?;
    let _ = case.issue()?;
    let old = session(&case)?;
    apply(&case, rename("g", "renamed"))?;
    case.root = uuid::Uuid::new_v4();
    let _ = case.issue()?;
    assert_ne!(old.display_identity, session(&case)?.display_identity);
    Ok(())
}

#[test]
fn delete_recreate_and_rename_without_draw_does_not_resurrect() -> TestResult {
    let mut case = Case::new()?;
    let _ = case.issue()?;
    let old = session(&case)?;
    let original = case.owner.borrow().view().groups.groups().to_vec();
    apply(&case, Action::Ungroup { id: "g".into() })?;
    case.owner.borrow_mut().context.groups = TextTabGroups::new(original);
    apply(&case, rename("g", "replacement"))?;
    let _ = case.issue()?;
    let new = session(&case)?;
    assert_ne!(old.display_identity, new.display_identity);
    assert_ne!(old.correlation, new.correlation);
    assert!(!old.active.get());
    Ok(())
}
