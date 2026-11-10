use super::{TestResult, fixture::Fixture};
use crate::{BootstrapEvent, SaveOutcome, SaveStage, WorkspaceBootstrap, WorkspaceBootstrapReport};
use serde_json::json;
use std::fs;

const EXPECTED_PHASES: &[&str] = &[
    "read",
    "source",
    "migration",
    "parse",
    "registration",
    "effect",
    "exists",
    "exists",
    "prune",
    "candidate-active",
    "record",
    "effect",
    "record",
    "effect",
    "final-active",
    "effect",
    "effect",
    "effect",
    "effect",
    "owner",
    "final-save",
];

const FINAL_STAGES: &[SaveStage] = &[
    SaveStage::SettingsSerialize,
    SaveStage::SettingsPrepareDir,
    SaveStage::SettingsWrite,
];

#[test]
fn d3_phase_and_all_final_save_stages_match_literal_order() -> TestResult {
    let f = Fixture::new()?;
    let mut input = f.input()?;
    input.persistent_snapshot.push((
        super::super::source::cache_key(&f.root),
        f.legacy(None).to_string(),
    ));
    let output = WorkspaceBootstrap::restore(input)?;
    let phases: Vec<_> = output.report.events.iter().map(phase).collect();
    assert_eq!(phases, EXPECTED_PHASES);
    assert_eq!(
        save_stages(&output.report, "migration")?,
        vec![SaveStage::V2PrepareDir, SaveStage::V2Write]
    );
    assert_eq!(
        save_stages(&output.report, "registration")?,
        vec![
            SaveStage::GlobalPrepareDir,
            SaveStage::GlobalSerialize,
            SaveStage::GlobalWrite
        ]
    );
    assert_eq!(save_stages(&output.report, "final")?, FINAL_STAGES);
    Ok(())
}

fn phase(event: &BootstrapEvent) -> &'static str {
    match event {
        BootstrapEvent::StateRead { .. } => "read",
        BootstrapEvent::Source(_) => "source",
        BootstrapEvent::CacheMigration(_) => "migration",
        BootstrapEvent::Parse(_) => "parse",
        BootstrapEvent::RegistrationSave(_) => "registration",
        BootstrapEvent::Exists { .. } => "exists",
        BootstrapEvent::GroupsPruned => "prune",
        BootstrapEvent::CandidateActive(_) => "candidate-active",
        BootstrapEvent::Record { .. } => "record",
        BootstrapEvent::FinalActive(_) => "final-active",
        BootstrapEvent::Undelivered(_) => "effect",
        BootstrapEvent::OwnerSeeded => "owner",
        BootstrapEvent::FinalSave(_) => "final-save",
    }
}

fn save_stages(report: &WorkspaceBootstrapReport, name: &str) -> TestResult<Vec<SaveStage>> {
    let saved = report
        .events
        .iter()
        .find_map(|event| match (name, event) {
            ("migration", BootstrapEvent::CacheMigration(saved))
            | ("registration", BootstrapEvent::RegistrationSave(saved))
            | ("final", BootstrapEvent::FinalSave(saved)) => Some(saved),
            _ => None,
        })
        .ok_or("save phase missing")?;
    Ok(saved.attempts.iter().map(|attempt| attempt.stage).collect())
}

#[test]
fn d3_migration_and_session_io_failures_do_not_stop_parse_or_final_settings() -> TestResult {
    let f = Fixture::new()?;
    let state = f.store().workspace_state_path(&f.root)?;
    fs::create_dir_all(&state)?;
    let mut input = f.input()?;
    input.persistent_snapshot.push((
        super::super::source::cache_key(&f.root),
        f.legacy(None).to_string(),
    ));
    let output = WorkspaceBootstrap::restore(input)?;
    assert_eq!(output.owner.view().documents.len(), 2);
    assert_eq!(
        f.disk("settings.json")?["workspace"]["open_tabs"],
        json!([])
    );
    assert_failure(&output.report, "migration", SaveStage::V2Write)?;
    assert_eq!(save_stages(&output.report, "final")?, FINAL_STAGES);
    assert!(output.owner.view().settings_save_error.is_none());
    Ok(())
}

#[test]
fn d3_settings_failure_does_not_rewrite_legacy_session_bytes() -> TestResult {
    let f = Fixture::new()?;
    fs::create_dir(f.directory.path().join("settings.json"))?;
    let legacy_bytes = f.legacy(None).to_string();
    f.state(&legacy_bytes)?;
    let output = WorkspaceBootstrap::restore(f.input()?)?;
    assert_failure(&output.report, "final", SaveStage::SettingsWrite)?;
    assert!(output.owner.view().settings_save_error.is_some());
    assert_eq!(
        fs::read(f.store().workspace_state_path(&f.root)?)?,
        legacy_bytes.as_bytes()
    );
    Ok(())
}

fn assert_failure(report: &WorkspaceBootstrapReport, name: &str, stage: SaveStage) -> TestResult {
    let saved = report
        .events
        .iter()
        .find_map(|event| match (name, event) {
            ("migration", BootstrapEvent::CacheMigration(saved))
            | ("registration", BootstrapEvent::RegistrationSave(saved))
            | ("final", BootstrapEvent::FinalSave(saved)) => Some(saved),
            _ => None,
        })
        .ok_or("missing phase")?;
    assert!(saved.attempts.iter().any(|a| a.stage == stage
        && matches!(
            a.outcome,
            SaveOutcome::Failed(crate::SaveFailure::Io { .. })
        )));
    Ok(())
}

#[test]
fn d3_parent_file_prepare_failures_and_temporary_final_skip() -> TestResult {
    let f = Fixture::new()?;
    let blocked = f.directory.path().join("blocked");
    fs::write(&blocked, "parent-file")?;
    let mut input = f.input()?;
    input.store =
        crate::AppGroupStore::new(blocked.join("settings.json"), blocked.join("global.json"));
    input.workspace.temporary = true;
    input.persistent_snapshot.push((
        super::super::source::cache_key(&f.root),
        f.legacy(None).to_string(),
    ));
    let output = WorkspaceBootstrap::restore(input)?;
    assert_failure(&output.report, "migration", SaveStage::V2PrepareDir)?;
    assert_failure(&output.report, "registration", SaveStage::GlobalWrite)?;
    assert_failure(&output.report, "final", SaveStage::SettingsPrepareDir)?;
    assert_eq!(
        save_stages(&output.report, "final")?,
        vec![
            SaveStage::SettingsSerialize,
            SaveStage::SettingsPrepareDir,
            SaveStage::SettingsWrite
        ]
    );
    assert_eq!(fs::read_to_string(blocked)?, "parent-file");
    assert_eq!(output.owner.view().documents.len(), 2);
    Ok(())
}
