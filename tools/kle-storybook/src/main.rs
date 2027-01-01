mod app_update_fence;
mod args;
mod consumer_artifact;
mod functional_cases;
mod functional_input;
mod functional_run;
mod host_runtime;
mod host_types;
mod host_types_runtime;
#[cfg(feature = "native-acceptance")]
mod native_ime_join;
mod root_runtime;
mod scenario_manifest;
mod scenario_manifest_catalog;
mod scenario_manifest_document_find;
mod scenario_manifest_leaf;
mod scenario_manifest_replace;
#[cfg(test)]
mod scenario_manifest_tests;
mod scenario_manifest_types;
mod search_motion_sequence;
mod window;

#[cfg(test)]
mod args_tests;
#[cfg(test)]
mod artifact_integrity;
#[cfg(test)]
#[path = "../test_support/diagnostic_pointer.rs"]
mod diagnostic_pointer;
#[cfg(test)]
mod functional_run_tests;
#[cfg(test)]
mod host_ui_selection_tests;
#[path = "../test_support/frame_results.rs"]
mod test_support_frame_results;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_host_projection;

use args::{StorybookArgs, StorybookMode};
use consumer_artifact::ConsumerArtifactRunner;
use host_types::StorybookHost;
use window::StorybookWindow;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "native-acceptance")]
    {
        let mut args = std::env::args_os().skip(1);
        match args.next().as_deref().and_then(std::ffi::OsStr::to_str) {
            Some("--verify-native-ime") => return native_ime_join::NativeImeJoin::verify(args),
            Some("--verify-native-ime-platform") => {
                println!("{}", native_ime_join::NativeImeJoin::verify_platform(args)?);
                return Ok(());
            }
            _ => {}
        }
    }
    let args = StorybookArgs::parse(std::env::args().skip(1))?;
    run(args)
}

fn run(args: StorybookArgs) -> Result<(), Box<dyn std::error::Error>> {
    match args.mode {
        StorybookMode::ContractPreflight | StorybookMode::MotionPreflight
            if args.workspace_is_explicit() =>
        {
            Err("preflight uses an isolated workspace and does not accept --workspace-path".into())
        }
        StorybookMode::Interactive | StorybookMode::Smoke => run_window(args),
        StorybookMode::InteractionCheck | StorybookMode::ContractCheck => run_functional_mode(args),
        StorybookMode::ContractPreflight => run_contract_preflight(),
        StorybookMode::MotionArtifact => run_motion(args),
        StorybookMode::MotionPreflight => run_motion_preflight(args),
        StorybookMode::ConsumerArtifactPlan => run_consumer_plan(args),
        StorybookMode::ComponentDiagnosticCheck => run_component_check(),
        StorybookMode::ComponentDiagnosticMotion => run_component_motion(args),
        StorybookMode::ComponentDiagnosticSmoke => run_component_smoke(args),
    }
}

fn run_window(args: StorybookArgs) -> Result<(), Box<dyn std::error::Error>> {
    match args.mode {
        StorybookMode::Interactive => StorybookWindow::new(args.resolved_frames())
            .with_workspace(args.workspace_path())
            .run(args.interactive_frame_limit())?,
        StorybookMode::Smoke => {
            StorybookWindow::new(args.resolved_frames()).run_smoke(functional_host(&args)?)?
        }
        _ => return Err("window runner received a non-window mode".into()),
    }
    Ok(())
}

fn run_contract_preflight() -> Result<(), Box<dyn std::error::Error>> {
    StorybookHost::run_contract_preflight()?;
    eprintln!("KLE ローカルの機能シナリオ検査に合格");
    Ok(())
}

fn run_motion(args: StorybookArgs) -> Result<(), Box<dyn std::error::Error>> {
    if args.functional_case().is_some() {
        return run_functional_mode(args);
    }
    let media = functional_cases::PreparedMedia::prepare(&args)?;
    let mut host = functional_host(&args)?;
    media.write(&mut host)?;
    /* WHY: 同一rootの媒体成功だけでは、未接続の全caseを受入済みにしない。 */
    Err(functional_run::FunctionalRunError::Incomplete(args.mode).into())
}

fn run_motion_preflight(args: StorybookArgs) -> Result<(), Box<dyn std::error::Error>> {
    let workspace = functional_cases::IsolatedWorkspace::new("kle-storybook-motion-preflight-")?;
    let media = functional_cases::PreparedMedia::prepare_workspace(&args, workspace.path())?;
    let mut host = StorybookHost::functional_workspace(workspace.path())?;
    media.write(&mut host)?;
    eprintln!("KLE ローカルの操作媒体生成に合格");
    Ok(())
}

fn run_functional_mode(args: StorybookArgs) -> Result<(), Box<dyn std::error::Error>> {
    let mut host = functional_host(&args)?;
    if let Some(case) = args.functional_case() {
        host.run_functional_case(case, args.workspace_path())?;
    }
    host.run_functional_check(args.mode)?;
    Ok(())
}

fn functional_host(
    args: &StorybookArgs,
) -> Result<StorybookHost, root_runtime::StorybookRootError> {
    StorybookHost::functional_workspace(args.workspace_path())
}

fn run_component_check() -> Result<(), Box<dyn std::error::Error>> {
    let artifact_dir = ConsumerArtifactRunner::write_full_editor_artifact_for_run(
        std::path::Path::new("target/acceptance/kle-storybook-consumer-artifact"),
    )?;
    eprintln!("KUC component diagnostics only: {}", artifact_dir.display());
    StorybookHost::new()?.run_live_check(StorybookMode::ContractCheck)?;
    Ok(())
}

fn run_component_motion(args: StorybookArgs) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("KUC component motion diagnostics only; not functional editor acceptance");
    let mut host = StorybookHost::new()?;
    host.write_search_motion_sequence(&args.resolved_artifact_output(), args.resolved_frames())?;
    Ok(())
}

fn run_component_smoke(args: StorybookArgs) -> Result<(), Box<dyn std::error::Error>> {
    eprintln!("KUC component smoke diagnostics only; not functional editor acceptance");
    StorybookWindow::new(args.resolved_frames()).run_component_smoke(StorybookHost::functional()?)
}

fn run_consumer_plan(args: StorybookArgs) -> Result<(), Box<dyn std::error::Error>> {
    let artifact_dir = ConsumerArtifactRunner::write_source_leaf_artifact(
        args.required_consumer_plan_input()?,
        &args.resolved_artifact_output(),
    )?;
    eprintln!(
        "KUC source-leaf consumer artifact: {}",
        artifact_dir.display()
    );
    Ok(())
}
