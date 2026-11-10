use super::host_state::assert_beta;
use super::{
    TestResult,
    fixture::Fixture,
    literals::{FIRST_SLOT, RAW_INDEX, SECOND_SLOT},
};
use crate::{ActiveDocumentView, BootstrapEvent, BootstrapLoad, WorkspaceBootstrap};
use serde_json::json;
use std::fs;

#[test]
fn d3_v2_prefilter_active_duplicates_pin_order_and_collapsed() -> TestResult {
    let f = Fixture::new()?;
    f.state(&f.v2().to_string())?;
    let output = WorkspaceBootstrap::restore(f.input()?)?;
    let view = output.owner.view();
    let layout: Vec<_> = view
        .documents
        .iter()
        .map(|d| (&d.path, d.pinned, d.loaded))
        .collect();
    assert_eq!(
        layout,
        vec![
            (&f.a, true, false),
            (&f.b, false, true),
            (&f.a, false, false)
        ]
    );
    assert_eq!(view.raw_active_index, Some(SECOND_SLOT));
    assert_group(&view, &f);
    match view.active {
        ActiveDocumentView::Text { path, state } => {
            assert_eq!(path, f.b);
            assert_beta(state);
        }
        other => return Err(format!("expected loaded b, got {other:?}").into()),
    }
    Ok(())
}

fn assert_group(view: &crate::WorkspaceOwnerView<'_>, f: &Fixture) {
    assert_eq!(view.groups.groups().len(), 1);
    let group = &view.groups.groups()[FIRST_SLOT];
    assert_eq!(
        (&*group.id, &*group.name, &*group.color_hex, group.collapsed),
        ("g", "Group", "#D94A4A", true)
    );
    assert_eq!(
        group.members,
        vec![
            f.a.display().to_string(),
            f.b.display().to_string(),
            f.a.display().to_string()
        ]
    );
    assert!(
        view.workspace
            .expanded_directories
            .contains(std::path::Path::new("v2-expanded"))
    );
}

#[test]
fn d3_active_io_failure_skips_record_without_repruning_groups() -> TestResult {
    let f = Fixture::new()?;
    let directory = f.root.join("directory.md");
    fs::create_dir(&directory)?;
    let raw = json!({"version":2,"tabs":[{"path":f.a,"pinned":false},
        {"path":directory,"pinned":true},{"path":f.b,"pinned":true}],"active_path":directory,
        "groups":[{"id":"only-failed","name":"Failed","collapsed":true,"members":[directory]}]});
    f.state(&raw.to_string())?;
    let output = WorkspaceBootstrap::restore(f.input()?)?;
    let view = output.owner.view();
    assert_eq!(
        view.documents
            .iter()
            .map(|d| (&d.path, d.loaded, d.pinned))
            .collect::<Vec<_>>(),
        vec![(&f.a, false, false), (&f.b, false, true)]
    );
    assert_eq!(view.raw_active_index, Some(SECOND_SLOT));
    assert!(matches!(view.active,ActiveDocumentView::Unloaded { path } if path == f.b));
    assert_eq!(
        view.groups.groups()[FIRST_SLOT].members,
        vec![directory.display().to_string()]
    );
    assert_skipped_host(&output.report);
    Ok(())
}

fn assert_skipped_host(report: &crate::WorkspaceBootstrapReport) {
    assert!(report.events.iter().any(|e| matches!(
        e,
        BootstrapEvent::Record {
            outcome: BootstrapLoad::Skipped(crate::WorkspaceOpenError::Host { .. }),
            ..
        }
    )));
}

#[test]
fn d3_legacy_none_raw91_and_empty_apply_two_clamps() -> TestResult {
    for (raw, expected) in [(None, FIRST_SLOT), (Some(RAW_INDEX), SECOND_SLOT)] {
        let f = Fixture::new()?;
        f.state(&f.legacy(raw).to_string())?;
        let output = WorkspaceBootstrap::restore(f.input()?)?;
        let view = output.owner.view();
        assert_eq!(view.raw_active_index, Some(expected));
        assert_eq!(
            view.documents.iter().map(|d| d.loaded).collect::<Vec<_>>(),
            vec![expected == FIRST_SLOT, expected == SECOND_SLOT]
        );
        assert!(view.documents.iter().all(|d| !d.pinned));
        assert!(
            view.workspace
                .expanded_directories
                .contains(std::path::Path::new("legacy-expanded"))
        );
    }
    Ok(())
}

#[test]
fn d3_empty_legacy_clears_expanded_on_json_parse_only() -> TestResult {
    let f = Fixture::new()?;
    f.state(r#"{"tabs":[],"active_idx":91}"#)?;
    let output = WorkspaceBootstrap::restore(f.input()?)?;
    assert_eq!(output.owner.view().raw_active_index, None);
    assert!(matches!(
        output.owner.view().active,
        ActiveDocumentView::None
    ));
    assert!(
        output
            .owner
            .view()
            .workspace
            .expanded_directories
            .is_empty()
    );
    Ok(())
}

#[test]
fn d3_second_clamp_after_last_active_record_fails() -> TestResult {
    let f = Fixture::new()?;
    let invalid = f.root.join("invalid.md");
    fs::write(&invalid, [u8::MAX])?;
    f.state(&json!({"tabs":[f.a,invalid],"active_idx":RAW_INDEX}).to_string())?;
    let output = WorkspaceBootstrap::restore(f.input()?)?;
    assert_eq!(output.owner.view().raw_active_index, Some(FIRST_SLOT));
    assert!(
        matches!(output.owner.view().active,ActiveDocumentView::Unloaded { path } if path == f.a)
    );
    assert!(
        output
            .report
            .events
            .iter()
            .any(|e| matches!(e, BootstrapEvent::CandidateActive(Some(SECOND_SLOT))))
    );
    assert!(
        output
            .report
            .events
            .iter()
            .any(|e| matches!(e, BootstrapEvent::FinalActive(Some(FIRST_SLOT))))
    );
    Ok(())
}

#[test]
fn d3_single_active_failure_leaves_no_active_and_no_groups_reprune() -> TestResult {
    let f = Fixture::new()?;
    let invalid = f.root.join("bad.md");
    fs::write(&invalid, [u8::MAX])?;
    f.state(
        &json!({"version":2,"tabs":[{"path":invalid,"pinned":true}],"active_path":invalid,
        "groups":[{"id":"g","name":"g","members":[invalid]}]})
        .to_string(),
    )?;
    let output = WorkspaceBootstrap::restore(f.input()?)?;
    assert!(output.owner.view().documents.is_empty());
    assert_eq!(output.owner.view().raw_active_index, None);
    assert_eq!(output.owner.view().groups.groups().len(), 1);
    Ok(())
}
