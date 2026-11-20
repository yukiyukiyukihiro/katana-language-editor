use super::scan_host_source;
use std::io;

#[path = "storybook_host_guard_sealed_tests/mutations.rs"]
mod mutations;

#[path = "storybook_host_guard_sealed_tests/references.rs"]
mod references;

const SEALED: &str = r#"
#![cfg(test)]
use egui::{Context, FullOutput, RawInput};
use crate::LeaseProvider;
use crate::search_navigation::rendered_root_tests::support::{
    pass_results::PassResults, transport::Dispatch,
};
use katana_language_editor_egui::{BoundInputSession, ForwardedObservedKucFrame};
fn complete(
    context: &Context,
    session: &mut BoundInputSession<LeaseProvider>,
    input: RawInput,
) -> TestResult<(ForwardedObservedKucFrame, FullOutput)> {
    let key = session.begin_session().map_err(debug_error)?;
    let host = key.provider().host().clone();
    let (scope, projection) = host.begin_standalone_input(key)?;
    session.synchronize_stage(projection).map_err(debug_error)?;
    let mut passes = PassResults::default();
    let mut output = context.run_ui(input, |outer| {
        egui::CentralPanel::default().show(outer, |inner| {
            passes.record(session.show_current_unforwarded(inner));
        });
    });
    output.textures_delta.clear();
    let frame = passes.finish(output.platform_output.num_completed_passes)?;
    let mut dispatch = Dispatch;
    let pending = session.bind(frame, &mut dispatch).map_err(debug_error)?;
    let bound = scope.forward(pending).map_err(debug_error)?;
    assert!(bound.receipt().consumed_once());
    let (_, observed) = bound.complete()?;
    Ok((observed, output))
}
"#;

#[test]
fn strict_driver_accepts_same_key_provider_sealed_completion() -> io::Result<()> {
    accepted(SEALED)
}

#[test]
fn strict_driver_accepts_canonical_import_aliases_with_exact_provider() -> io::Result<()> {
    assert_eq!(SEALED.matches("BoundInputSession,").count(), 1);
    assert_eq!(SEALED.matches("&mut BoundInputSession<").count(), 1);
    let source = SEALED
        .replace("BoundInputSession,", "BoundInputSession as Session,")
        .replace("&mut BoundInputSession<", "&mut Session<");
    accepted(SEALED)?;
    accepted(&source)
}

#[test]
fn strict_driver_accepts_alpha_renamed_sealed_bindings() -> io::Result<()> {
    let source = SEALED
        .replace("let mut passes =", "let mut all_results =")
        .replace("passes.record(", "all_results.record(")
        .replace("passes.finish(", "all_results.finish(")
        .replace("pending", "input_token");
    accepted(SEALED)?;
    accepted(&source)
}

#[test]
fn strict_driver_accepts_actual_ime_sealed_fixture_sources() -> io::Result<()> {
    accepted(SEALED)?;
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let fixtures = root.join("tools/kle-storybook-host/src/host_history/owner/root_tests");
    for name in ["ime_standalone.rs", "ime_standalone/driver.rs"] {
        let source = std::fs::read_to_string(fixtures.join(name))?;
        accepted(&source)?;
    }
    Ok(())
}

#[test]
fn strict_driver_rejects_unscoped_adapter_rendering() -> io::Result<()> {
    accepted(SEALED)?;
    let extra = "fn rogue(session: &mut BoundInputSession<LeaseProvider>, input: RawInput) { session.show_current_unforwarded(input); }";
    let (_, violations) = scan_host_source(&format!("{SEALED}\n{extra}"))?;
    assert!(
        violations
            .iter()
            .any(|finding| finding.rule == "storybook-host-ui-duplication")
    );
    Ok(())
}

fn accepted(source: &str) -> io::Result<()> {
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.is_empty(),
        "sealed baseline rejected: {violations:?}"
    );
    Ok(())
}

fn rejected_mutation(old: &str, replacement: &str) -> io::Result<()> {
    accepted(SEALED)?;
    assert_eq!(
        SEALED.matches(old).count(),
        1,
        "declared mutation population"
    );
    let changed = SEALED.replace(old, replacement);
    assert_ne!(changed, SEALED);
    let (_, violations) = scan_host_source(&changed)?;
    assert!(
        violations
            .iter()
            .any(|finding| finding.rule == "storybook-host-ui-duplication"),
        "invalid sealed driver accepted: {changed}"
    );
    Ok(())
}

fn rejected_reference(extra: &str) -> io::Result<()> {
    accepted(SEALED)?;
    assert!(!extra.is_empty());
    assert_eq!(SEALED.matches(extra).count(), 0);
    let changed = format!("{SEALED}\n{extra}");
    assert_ne!(changed, SEALED);
    assert_eq!(changed.matches(extra).count(), 1);
    let (_, violations) = scan_host_source(&changed)?;
    assert!(
        violations
            .iter()
            .any(|finding| finding.rule == "storybook-host-ui-duplication"
                && finding
                    .message
                    .contains("unscoped adapter rendering reference")),
        "unscoped adapter reference did not receive its diagnostic: {changed}"
    );
    Ok(())
}
