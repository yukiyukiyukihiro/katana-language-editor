use crate::args::{StorybookArgs, StorybookMode};
use crate::functional_run::FunctionalRunError;
use crate::host_types::StorybookHost;
use kle_storybook_host::ActiveDocumentView;

#[path = "functional_run_tests/background.rs"]
mod background;
mod contract_check;
mod pending_actions;
mod timed_history;
use background::{assert_single_background_registration, render_discarded_shared_frame};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn functional_modes_open_the_same_real_workspace_without_replacing_documents() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    let text = "日x本x\n⭐️ / ☆\n";
    std::fs::write(&path, text)?;
    let root = std::fs::canonicalize(directory.path())?;
    let mut baseline = None;
    for mode in [
        "--interactive",
        "--interaction-check",
        "--contract-check",
        "--motion-artifact",
    ] {
        let args = workspace_args(mode, directory.path())?;
        let host = crate::functional_host(&args)?;
        assert_initial_workspace(&host, &root, text)?;
        assert_eq!(std::fs::read_to_string(&path)?, text);
        let settings = std::fs::read(root.join(".kle-demo/settings.json"))?;
        if let Some(previous) = &baseline {
            assert_eq!(&settings, previous);
        } else {
            baseline = Some(settings);
        }
    }
    Ok(())
}

fn workspace_args(
    mode: &str,
    directory: &std::path::Path,
) -> Result<StorybookArgs, Box<dyn std::error::Error>> {
    Ok(StorybookArgs::parse(
        [mode, "--workspace-path", directory.to_str().ok_or("path")?]
            .into_iter()
            .map(str::to_owned),
    )?)
}

fn assert_initial_workspace(
    host: &StorybookHost,
    root: &std::path::Path,
    text: &str,
) -> TestResult {
    let workspace = host.workspace.as_ref().ok_or("real workspace missing")?;
    let owner = workspace.owner.try_borrow()?;
    let view = owner.view();
    assert_eq!(view.workspace.root.as_deref(), Some(root));
    let ActiveDocumentView::Text { path, state } = view.active else {
        return Err("active text document missing".into());
    };
    assert_eq!(path, root.join("document.md"));
    assert_eq!(state.text, text);
    assert_eq!(state.revision, 1);
    assert_eq!((state.undo_len, state.redo_len), (0, 0));
    assert!(!state.dirty);
    Ok(())
}

#[test]
fn incomplete_functional_checks_never_publish_component_motion_completion() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut host = StorybookHost::functional_workspace(directory.path())?;
    let owner = std::rc::Rc::clone(&host.workspace.as_ref().ok_or("workspace")?.owner);
    for mode in [
        StorybookMode::InteractionCheck,
        StorybookMode::ContractCheck,
        StorybookMode::MotionArtifact,
    ] {
        let result = host.run_functional_check(mode);
        assert!(
            matches!(&result, Err(FunctionalRunError::Incomplete(actual)) if *actual == mode),
            "mode={mode:?}, actual result={result:?}"
        );
        assert!(std::rc::Rc::ptr_eq(
            &owner,
            &host.workspace.as_ref().ok_or("workspace")?.owner
        ));
        assert!(!directory.path().join("search-motion-evidence.txt").exists());
    }
    Ok(())
}

#[test]
fn real_component_scenario_is_rejected_by_the_functional_runner() -> TestResult {
    let mut diagnostic = StorybookHost::new()?;
    assert!(matches!(
        diagnostic.run_functional_check(StorybookMode::ContractCheck),
        Err(FunctionalRunError::DiagnosticProvider)
    ));
    assert!(diagnostic.workspace.is_none());
    Ok(())
}

#[test]
fn failed_workspace_bootstrap_is_not_replaced_with_a_component_scenario() -> TestResult {
    let directory = tempfile::tempdir()?;
    let config = directory.path().join(".kle-demo");
    std::fs::create_dir_all(&config)?;
    std::fs::write(config.join("settings.json"), b"invalid-json")?;
    assert!(StorybookHost::functional_workspace(directory.path()).is_err());
    assert_eq!(
        std::fs::read(config.join("settings.json"))?,
        b"invalid-json"
    );
    Ok(())
}

#[test]
fn shared_headless_frames_keep_the_context_and_active_document() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut host = StorybookHost::functional_workspace(directory.path())?;
    let context = host.functional_context()?;
    let before = context.cumulative_frame_nr();
    let owner = std::rc::Rc::clone(&host.workspace.as_ref().ok_or("workspace")?.owner);
    let active = owner.try_borrow()?.view().active;
    host.probe_functional_frame()?;
    let after = context.cumulative_frame_nr();
    assert!(after > before);
    host.probe_functional_frame()?;
    assert!(context.cumulative_frame_nr() > after);
    assert_eq!(owner.try_borrow()?.view().active, active);
    Ok(())
}

#[test]
fn discarded_shared_passes_poll_only_one_real_pending_document() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut host = StorybookHost::functional_workspace(directory.path())?;
    let root = std::fs::canonicalize(directory.path())?;
    let opened = root.join("opened.md");
    let first = root.join("first.md");
    let second = root.join("second.md");
    std::fs::write(&opened, "opened")?;
    std::fs::write(&first, "first")?;
    std::fs::write(&second, "second")?;
    let owner = std::rc::Rc::clone(&host.workspace.as_ref().ok_or("workspace")?.owner);
    let operation = owner.try_borrow_mut()?.add_group_and_open(
        "pending",
        vec![opened.clone(), first.clone(), second.clone()],
    )?;
    operation.binding_epoch?;
    operation.outcome.save_before_open?;
    assert_eq!(
        owner.try_borrow()?.view().pending,
        vec![first.clone(), second.clone()]
    );
    render_discarded_shared_frame(&mut host)?;
    let view = owner.try_borrow()?;
    assert_single_background_registration(&view, &opened, &first, &second)?;
    Ok(())
}

#[test]
fn shared_runner_retains_the_first_real_host_failure_after_borrow_is_released() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut host = StorybookHost::functional_workspace(directory.path())?;
    let owner = std::rc::Rc::clone(&host.workspace.as_ref().ok_or("workspace")?.owner);
    let borrow = owner.try_borrow_mut()?;
    let first = match host.probe_functional_frame() {
        Err(FunctionalRunError::Host(error)) => error,
        other => return Err(format!("expected host failure: {other:?}").into()),
    };
    drop(borrow);
    let next = match host.probe_functional_frame() {
        Err(FunctionalRunError::Host(error)) => error,
        other => return Err(format!("expected retained host failure: {other:?}").into()),
    };
    assert!(std::sync::Arc::ptr_eq(&first.0, &next.0));
    Ok(())
}
