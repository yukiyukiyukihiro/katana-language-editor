use super::super::GroupLifecycleAction;
use super::support::{TestResult, group, run, with_context};

#[test]
fn l9_close_unknown_still_saves() -> TestResult {
    run(
        GroupLifecycleAction::Close {
            id: "unknown".into(),
        },
        vec![group("g", &[]), group("g", &[])],
    )
}

#[test]
fn l10_settings_path_collision_keeps_model_and_runs_save() -> TestResult {
    with_context(|f| {
        super::collisions::check(
            f,
            super::action_cases::Case::Rename,
            super::collision_paths::Target::Settings,
            false,
        )
    })
}

#[test]
fn l11_no_workspace_still_saves_settings() -> TestResult {
    with_context(|f| {
        super::skip_cases::check(
            f,
            super::action_cases::Case::Recolor,
            crate::SaveSkip::NoWorkspace,
        )
    })
}

#[test]
fn l12_public_entry_preserves_navigation_sidecars() -> TestResult {
    with_context(|f| super::preservation::check(f, super::action_cases::Case::Ungroup))
}
