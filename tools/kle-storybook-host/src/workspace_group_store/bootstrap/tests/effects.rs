use super::{TestResult, fixture::Fixture};
use crate::{ActiveDocumentView, WorkspaceUnsupportedKind, WorkspaceViewMode};
use crate::{
    BootstrapClipboard, BootstrapEffect, BootstrapEvent, BootstrapLoad, WorkspaceBootstrap,
};
use serde_json::json;
use std::fs;

#[test]
fn d3_nontext_active_skip_and_inactive_unsupported_are_explicit() -> TestResult {
    for (name, kind) in [
        ("image.png", WorkspaceUnsupportedKind::Image),
        ("document.pdf", WorkspaceUnsupportedKind::BinaryDocument),
    ] {
        let f = Fixture::new()?;
        let media = f.root.join(name);
        fs::write(&media, "not-text-display")?;
        for active in [false, true] {
            f.state(
                &json!({"tabs":[media,f.a],"active_idx":if active { 0 } else { 1 }}).to_string(),
            )?;
            let output = WorkspaceBootstrap::restore(f.input()?)?;
            assert!(output.report.events.iter().any(|e| matches!(e,
                BootstrapEvent::Record { outcome: BootstrapLoad::Skipped(crate::WorkspaceOpenError::UnsupportedDocumentKind { kind: observed, .. }), .. } if active && observed == &kind)
                || matches!(e,BootstrapEvent::Record { outcome: BootstrapLoad::UnloadedUnsupported(observed), .. } if !active && observed == &kind)));
            assert_eq!(fs::read_to_string(&media)?, "not-text-display");
        }
    }
    Ok(())
}

#[test]
fn d3_all_effects_undelivered_owner_and_navigation_start_clean() -> TestResult {
    let f = Fixture::new()?;
    f.state(&f.legacy(None).to_string())?;
    let output = WorkspaceBootstrap::restore(f.input()?)?;
    assert_effects(&output.report, &f);
    assert_navigation(&output.owner)?;
    Ok(())
}

fn assert_effects(report: &crate::WorkspaceBootstrapReport, f: &Fixture) {
    let effects: Vec<_> = report
        .events
        .iter()
        .filter_map(|e| match e {
            BootstrapEvent::Undelivered(effect) => Some(effect.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(
        effects,
        vec![
            BootstrapEffect::WorkspaceTabScroll(f.root.clone()),
            BootstrapEffect::SplitInitialization(f.a.clone()),
            BootstrapEffect::SplitInitialization(f.b.clone()),
            BootstrapEffect::ScrollReset,
            BootstrapEffect::TocReset,
            BootstrapEffect::PreviewRefresh(f.a.clone()),
            BootstrapEffect::DiagnosticsRefresh
        ]
    );
    assert!(
        report
            .events
            .iter()
            .any(|e| matches!(e, BootstrapEvent::OwnerSeeded))
    );
}

fn assert_navigation(owner: &crate::WorkspaceAppOwner) -> TestResult {
    let view = owner.view();
    assert!(matches!(view.active, ActiveDocumentView::Text { .. }));
    assert!(view.pending.is_empty());
    assert!(!view.search_modal_open);
    assert_eq!(view.scroll_to_line, None);
    assert_eq!(view.view_mode, WorkspaceViewMode::PreviewOnly);
    assert_eq!(view.pending_close_confirm, None);
    assert_eq!(view.settings_save_error, None);
    assert_eq!(view.binding_epoch?, 0);
    assert!(owner.accepts_binding(&owner.binding_stamp()?)?);
    Ok(())
}

#[test]
fn d3_bootstrap_uses_existing_factory_policy_for_new_hosts_only() -> TestResult {
    for clipboard in [BootstrapClipboard::Disabled, BootstrapClipboard::System] {
        let f = Fixture::new()?;
        f.state(&f.legacy(None).to_string())?;
        let mut input = f.input()?;
        input.clipboard = clipboard;
        let mut report = crate::WorkspaceBootstrapReport::default();
        let coordinator = crate::WorkspaceNavigationCoordinator::bootstrap_records(
            &[(f.a.clone(), false)],
            None,
            input.policy,
            clipboard,
            &mut report,
        )?;
        let host = coordinator.active_host().ok_or("loaded host")?;
        let mut state = host.shared().borrow().clipboard.clone();
        match clipboard {
            BootstrapClipboard::Disabled => assert!(matches!(
                state.prepare_write("candidate".into()),
                Err(crate::ClipboardError::Unconfigured)
            )),
            BootstrapClipboard::System => {
                assert!(state.prepare_write("candidate".into()).is_ok());
                assert!(state.backend_is_uninitialized());
            }
        }
        assert!(!host.shared().borrow().clipboard.has_pending_write());
    }
    Ok(())
}
