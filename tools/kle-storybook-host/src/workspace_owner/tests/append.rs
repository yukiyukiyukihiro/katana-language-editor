use super::{
    TestResult,
    fixture::{Fixture, OPAQUE_SETTINGS_NUMBER},
    save_expectations,
};
use crate::{ActiveDocumentView, DocumentSelectionOutcome, SelectionIntent, WorkspaceDocumentView};
use serde_json::json;
use std::path::PathBuf;

const INITIAL_RECORD_COUNT: usize = 3;
const DISTANT_RAW_INDEX: usize = 91;
const APPEND_SLOT: usize = 3;
const APPENDED_RECORD_COUNT: usize = INITIAL_RECORD_COUNT + 1;
const APPENDED_SLOTS: &[(usize, bool, bool)] = &[
    (0, false, true),
    (1, false, false),
    (2, false, true),
    (APPEND_SLOT, false, false),
];

#[test]
fn background_append_resolves_raw3_and_raw91_without_rewriting_saved_raw() -> TestResult {
    for raw in [INITIAL_RECORD_COUNT, DISTANT_RAW_INDEX] {
        raw_case(raw)?;
    }
    Ok(())
}

fn raw_case(raw: usize) -> TestResult {
    let mut f = Fixture::new(Some(raw), true)?;
    let expected = prepare_padding(&mut f, raw);
    assert_eq!(
        f.owner.view().active,
        ActiveDocumentView::InvalidRaw {
            index: raw,
            len: raw
        }
    );
    assert_eq!(f.epoch()?, 0);
    let result = f
        .owner
        .select_document(&f.paths[APPEND_SLOT], SelectionIntent::Background)?;
    assert!(matches!(
        result.outcome.outcome,
        DocumentSelectionOutcome::AppendedUnloaded
    ));
    assert_eq!(result.binding_epoch?, 1);
    check_unloaded(&f, raw, &expected)?;
    let save = result.outcome.append_save.ok_or("missing append save")??;
    save_expectations::report(&save, false, None);
    check_disk(&f, raw)?;
    Ok(())
}

fn check_unloaded(f: &Fixture, raw: usize, expected: &[WorkspaceDocumentView]) -> TestResult {
    assert_eq!(f.owner.view().raw_active_index, Some(raw));
    assert_eq!(
        f.owner.view().active,
        ActiveDocumentView::Unloaded {
            path: f.paths[APPEND_SLOT].clone()
        }
    );
    assert_eq!(f.owner.view().documents, expected);
    f.retained_original(0, 0)?;
    f.retained_original(1, 2)?;
    for original in &f.originals {
        original.unchanged()?;
    }
    Ok(())
}

fn prepare_padding(f: &mut Fixture, raw: usize) -> Vec<WorkspaceDocumentView> {
    let mut expected: Vec<_> = [(0, true), (1, false), (2, true)]
        .iter()
        .map(|&(i, loaded)| WorkspaceDocumentView {
            path: f.paths[i].clone(),
            pinned: false,
            loaded,
        })
        .collect();
    for i in INITIAL_RECORD_COUNT..raw {
        let path = f.directory.path().join(format!("padding-{i}.md"));
        f.owner
            .coordinator
            .owner_registry_step(|r| r.append_unloaded(&path));
        expected.push(WorkspaceDocumentView {
            path,
            pinned: false,
            loaded: false,
        });
    }
    expected.push(WorkspaceDocumentView {
        path: f.paths[APPEND_SLOT].clone(),
        pinned: false,
        loaded: false,
    });
    expected
}

fn check_disk(f: &Fixture, raw: usize) -> TestResult {
    let mut paths: Vec<PathBuf> = f.paths[..INITIAL_RECORD_COUNT].to_vec();
    paths.extend(
        (INITIAL_RECORD_COUNT..raw).map(|i| f.directory.path().join(format!("padding-{i}.md"))),
    );
    paths.push(f.paths[APPEND_SLOT].clone());
    let settings = json!({"workspace":{"open_tabs":paths,"active_tab_idx":raw},
        "behavior":{"confirm_close_dirty_tab":true},"keep":{"opaque":[OPAQUE_SETTINGS_NUMBER,"x"]}});
    let global = json!({"persisted":[],"histories":[],"open_workspace_tabs":[],
        "active_workspace":null});
    let tabs: Vec<_> = paths
        .iter()
        .map(|path| json!({"path":path,"pinned":false}))
        .collect();
    let session = json!({"version":save_expectations::SESSION_VERSION,"tabs":tabs,"active_path":f.paths[APPEND_SLOT],
        "expanded_directories":[],"groups":save_expectations::group(f, &[0])});
    save_expectations::files(f, &settings, &global, &session)?;
    assert!(f.owner.view().pending.is_empty());
    assert_eq!(
        f.owner
            .coordinator
            .registry_for_owner()
            .recently_closed()
            .count(),
        0
    );
    Ok(())
}

#[test]
fn nonactive_background_append_keeps_epoch_and_text_stamp() -> TestResult {
    let mut f = Fixture::new(Some(0), true)?;
    f.expected.slots = APPENDED_SLOTS;
    let stamp = f.owner.binding_stamp()?;
    let result = f
        .owner
        .select_document(&f.paths[APPEND_SLOT], SelectionIntent::Background)?;
    assert!(matches!(
        result.outcome.outcome,
        DocumentSelectionOutcome::AppendedUnloaded
    ));
    assert_eq!(result.binding_epoch?, 0);
    assert!(f.owner.accepts_binding(&stamp)?);
    save_expectations::report(
        &result.outcome.append_save.ok_or("append save")??,
        false,
        None,
    );
    assert_eq!(f.saved()?["workspace"]["active_tab_idx"], 0);
    f.unchanged_hosts()
}

#[test]
fn append_below_raw91_keeps_invalid_binding_and_persists_raw_without_fault() -> TestResult {
    let mut f = Fixture::new(Some(DISTANT_RAW_INDEX), true)?;
    f.expected.slots = APPENDED_SLOTS;
    let stamp = f.owner.binding_stamp()?;
    let result = f
        .owner
        .select_document(&f.paths[APPEND_SLOT], SelectionIntent::Background)?;
    assert!(matches!(
        result.outcome.outcome,
        DocumentSelectionOutcome::AppendedUnloaded
    ));
    assert_eq!(result.binding_epoch?, 0);
    assert_eq!(
        f.owner.view().active,
        ActiveDocumentView::InvalidRaw {
            index: DISTANT_RAW_INDEX,
            len: APPENDED_RECORD_COUNT,
        }
    );
    assert!(!f.owner.accepts_binding(&stamp)?);
    save_expectations::unregistered(result.outcome.append_save.as_ref().ok_or("append save")?)?;
    assert_eq!(f.saved()?["workspace"]["active_tab_idx"], DISTANT_RAW_INDEX);
    f.unchanged_hosts()
}
