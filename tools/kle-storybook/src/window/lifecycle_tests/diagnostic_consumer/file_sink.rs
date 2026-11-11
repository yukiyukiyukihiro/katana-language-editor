use super::{LONG_FRAME_COUNT, TestResult, input};
use crate::host_types::StorybookHost;
use crate::host_types_runtime::WorkspaceLifecycle;
use crate::host_types_runtime::host_workspace::diagnostics::{
    DeliveryPhase, DiagnosticRecord, PrimaryFailure,
};
use kle_storybook_host::{
    AppGroupStore, BootstrapEvent, BootstrapParse, BootstrapSource, CallerOwnedDocuments,
    SaveOutcome, SaveStage, TextDocumentRegistry, TextTabGroups, WorkspaceSaveInput,
};
use std::{fs::File, sync::Arc};

#[test]
fn real_file_bootstrap_once_idle34_has_no_additional_delivery_integration() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("diagnostic.log");
    drop(WorkspaceLifecycle::demo(directory.path())?);
    seed_real_v2_workspace_session(directory.path())?;
    let workspace = WorkspaceLifecycle::demo(directory.path())?;
    let host = StorybookHost::with_workspace_and_diagnostic_writer(
        workspace,
        Box::new(File::create(&path)?),
    )?;
    assert_eq!(host.diagnostics.delivered_count(), 1);
    let initial = std::fs::read(&path)?;
    assert!(!initial.is_empty());
    assert_bootstrap_contents(&host)?;
    let host = idle_discarded_window_frames(host)?;
    assert_eq!(host.diagnostics.delivered_count(), 1);
    assert_eq!(std::fs::read(path)?, initial);
    assert!(
        host.workspace
            .as_ref()
            .ok_or("workspace")?
            .effects
            .drain()
            .is_empty()
    );
    Ok(())
}

fn seed_real_v2_workspace_session(directory: &std::path::Path) -> TestResult {
    let root = directory.canonicalize()?;
    let config = root.join(".kle-demo");
    let document = root.join("document.md");
    let store = AppGroupStore::new(config.join("settings.json"), config.join("global.json"));
    let settings = serde_json::from_slice(&std::fs::read(config.join("settings.json"))?)?;
    let global = serde_json::from_slice(&std::fs::read(config.join("global.json"))?)?;
    let mut documents = CallerOwnedDocuments::try_from_complete_documents(settings, global)?;
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&document, false)?;
    let mut settings_save_error = None;
    let report = store.save(
        &registry,
        &TextTabGroups::new(Vec::new()),
        &mut documents,
        &WorkspaceSaveInput {
            root: Some(root.clone()),
            ..WorkspaceSaveInput::default()
        },
        &mut settings_save_error,
    )?;
    assert!(settings_save_error.is_none());
    assert!(report.attempts.iter().any(|attempt| {
        attempt.stage == SaveStage::V2Write && matches!(attempt.outcome, SaveOutcome::Succeeded)
    }));
    assert_v2_workspace_session(&store, &root, &document)
}

fn assert_v2_workspace_session(
    store: &AppGroupStore,
    root: &std::path::Path,
    document: &std::path::Path,
) -> TestResult {
    let state_path = store.workspace_state_path(root)?;
    let state: serde_json::Value = serde_json::from_slice(&std::fs::read(state_path)?)?;
    assert_eq!(state["version"], 2);
    assert_eq!(
        state["tabs"][0]["path"],
        document.to_string_lossy().as_ref()
    );
    Ok(())
}

fn assert_bootstrap_contents(host: &StorybookHost) -> TestResult {
    let samples = host.diagnostics.delivered();
    let DiagnosticRecord::Bootstrap(report) = &samples[0].record else {
        return Err("bootstrap".into());
    };
    assert!(
        report
            .events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::Source(BootstrapSource::State)))
    );
    assert!(
        report
            .events
            .iter()
            .any(|event| matches!(event, BootstrapEvent::Parse(BootstrapParse::V2)))
    );
    assert!(report.events.iter().any(|event| {
        match event {
            BootstrapEvent::FinalSave(save) => save
                .attempts
                .iter()
                .any(|attempt| matches!(attempt.outcome, SaveOutcome::Succeeded)),
            _ => false,
        }
    }));
    Ok(())
}

fn idle_discarded_window_frames(host: StorybookHost) -> TestResult<StorybookHost> {
    let mut app = super::super::StorybookWindowApp {
        host,
        frame_limit: None,
        frames_rendered: 0,
        lifecycle_error: Arc::new(std::sync::Mutex::new(None)),
        coordinator: Default::default(),
    };
    let context = egui::Context::default();
    run_idle_discarded_frames(&mut app, &context);
    app.coordinator.flush_on_exit(&mut app.host)?;
    assert_finalized_idle_host(&app)?;
    Ok(app.host)
}

fn run_idle_discarded_frames(app: &mut super::super::StorybookWindowApp, context: &egui::Context) {
    for _ in 0..LONG_FRAME_COUNT {
        let mut first = true;
        let output = context.run_ui(input(), |ui| {
            app.advance_native(ui.ctx());
            app.render_interactive(ui);
            if first {
                first = false;
                ui.ctx().request_discard("same ticket");
            }
        });
        output.drop_without_applying_deltas();
    }
}

fn assert_finalized_idle_host(app: &super::super::StorybookWindowApp) -> TestResult {
    assert!(
        app.lifecycle_error
            .lock()
            .map_err(|_| "slot poisoned")?
            .is_none()
    );
    assert_eq!(app.frames_rendered, LONG_FRAME_COUNT);
    Ok(())
}

#[test]
fn readonly_file_constructor_failure_retains_bootstrap_and_original_io_after_drop_integration()
-> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("diagnostic.log");
    std::fs::write(&path, b"sentinel")?;
    let workspace = WorkspaceLifecycle::demo(directory.path())?;
    let result = StorybookHost::with_workspace_and_diagnostic_writer(
        workspace,
        Box::new(File::open(&path)?),
    );
    let error = match result {
        Err(error) => error,
        Ok(_) => return Err("readonly sink accepted".into()),
    };
    assert_eq!(std::fs::read(path)?, b"sentinel");
    assert_eq!(error.0.boundary.acked_prefix, 0);
    assert!(matches!(error.0.primary, PrimaryFailure::Delivery(_)));
    let delivery = error.0.delivery().ok_or("delivery")?;
    assert_eq!(delivery.phase, DeliveryPhase::Write);
    assert!(delivery.source.raw_os_error().is_some());
    assert!(matches!(
        delivery.sample.record,
        DiagnosticRecord::Bootstrap(_)
    ));
    assert!(Arc::ptr_eq(&delivery.sample, &error.0.boundary.samples[0]));
    Ok(())
}
