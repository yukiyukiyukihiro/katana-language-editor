use super::{TestResult, frame, host, read};
use crate::{
    functional_input::InputFailure, functional_run::FunctionalRunState, host_types::StorybookHost,
};
use std::fs;

#[test]
fn search_change_in_observed_frame_is_accepted_and_recorded() -> TestResult {
    let (_workspace, mut host) = host()?;
    let output = tempfile::tempdir()?;
    host.input_toolbar("search")?;
    host.input_query("x")?;
    host.input_events(FunctionalRunState::select_all())?;
    let mut input = FunctionalRunState::input();
    input.events = vec![egui::Event::Text("日本".into())];
    let observed = host.input_observed_frame(input, |_| Ok(()))?;
    observed.write_artifact(&host, output.path(), "search")?;
    let record = read(output.path(), "search.forwarding.json")?;
    assert_eq!(record["host"]["after"]["search"]["query"], "日本");
    assert_ne!(
        record["host"]["before"]["search"],
        record["host"]["after"]["search"]
    );
    Ok(())
}

fn shared_host(host: &StorybookHost) -> TestResult<StorybookHost> {
    let owner = std::rc::Rc::clone(&host.workspace.as_ref().ok_or("workspace")?.owner);
    let shared = crate::host_types_runtime::WorkspaceLifecycle::for_test_owner(owner)?;
    Ok(StorybookHost::with_workspace(shared)?)
}

#[test]
fn external_search_change_invalidates_observed_frame_without_advancing_its_context() -> TestResult {
    let (_workspace, mut host) = host()?;
    host.input_toolbar("search")?;
    host.input_query("x")?;
    let mut other = shared_host(&host)?;
    frame(&mut other)?;
    let observed = frame(&mut host)?;
    let before = host.functional_context()?.cumulative_frame_nr();
    other.input_query("日本")?;
    assert_eq!(host.functional_context()?.cumulative_frame_nr(), before);
    let output = tempfile::tempdir()?;
    let error = observed
        .write_artifact(&host, output.path(), "stale")
        .err()
        .ok_or("accepted stale search")?;
    assert!(matches!(
        error.downcast_ref::<InputFailure>(),
        Some(InputFailure::Observation(
            "host state changed after observed frame"
        ))
    ));
    assert_eq!(fs::read_dir(output.path())?.count(), 0);
    Ok(())
}
