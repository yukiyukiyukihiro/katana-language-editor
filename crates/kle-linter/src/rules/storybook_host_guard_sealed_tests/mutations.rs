use super::rejected_mutation;
use std::io;

const ORIGIN_MUTATIONS: &[(&str, &str)] = &[
    ("use crate::LeaseProvider;", "use foreign::LeaseProvider;"),
    ("use katana_language_editor_egui::{", "use foreign::{"),
    (
        "BoundInputSession<LeaseProvider>",
        "BoundInputSession<ForeignProvider>",
    ),
    (
        "BoundInputSession<LeaseProvider>",
        "BoundInputSession<LeaseProvider, ForeignProvider>",
    ),
    (
        "&mut BoundInputSession<LeaseProvider>",
        "&BoundInputSession<LeaseProvider>",
    ),
    (
        "use crate::LeaseProvider;",
        "type LeaseProvider = foreign::LeaseProvider;",
    ),
    (
        "use crate::LeaseProvider;",
        "use crate::LeaseProvider; struct BoundInputSession;",
    ),
    ("pass_results::PassResults", "other::PassResults"),
    ("transport::Dispatch", "other::Dispatch"),
    ("#![cfg(test)]", ""),
    ("#![cfg(test)]", "#![cfg(any(test, feature = \"bypass\"))]"),
];

const STAGE_MUTATIONS: &[(&str, &str)] = &[
    ("key.provider().host().clone()", "foreign_host.clone()"),
    (
        "host.begin_standalone_input(key)",
        "host.begin_standalone_input(other_key)",
    ),
    (
        "session.synchronize_stage(projection).map_err(debug_error)?;",
        "",
    ),
    (
        "session.synchronize_stage(projection)",
        "other_session.synchronize_stage(projection)",
    ),
    (
        "session.bind(frame, &mut dispatch)",
        "other_session.bind(frame, &mut dispatch)",
    ),
    ("scope.forward(pending)", "other_scope.forward(pending)"),
    ("scope.forward(pending)", "scope.forward(other_pending)"),
    (
        "let (_, observed) = bound.complete()?;",
        "let observed = bound;",
    ),
    (
        "let (_, observed) = bound.complete()?;",
        "bound.complete()?; let (_, observed) = bound.complete()?;",
    ),
    ("bound.complete()?", "bound.complete().ok()"),
    (
        "assert!(bound.receipt().consumed_once());",
        "assert!(true);",
    ),
    (
        "bound.receipt().consumed_once()",
        "fake_receipt.consumed_once()",
    ),
    ("Ok((observed, output))", "Ok((forged_observed, output))"),
];

const RENDER_MUTATIONS: &[(&str, &str)] = &[
    (
        "passes.record(session.show_current_unforwarded(inner));",
        "let _ = session.show_current_unforwarded(inner);",
    ),
    (
        "passes.record(session.show_current_unforwarded(inner));",
        "passes = session.show_current_unforwarded(inner);",
    ),
    (
        "passes.record(session.show_current_unforwarded(inner));",
        "passes.record(session.show_current_unforwarded(inner)); passes.record(session.show_current_unforwarded(inner));",
    ),
    (
        "passes.record(session.show_current_unforwarded(inner));",
        "passes.record(session.show_current_unforwarded(inner).unwrap());",
    ),
    (
        "passes.record(session.show_current_unforwarded(inner));",
        "scope.forward(pending)?; passes.record(session.show_current_unforwarded(inner));",
    ),
    (
        "session.show_current_unforwarded(inner)",
        "foreign.show_current_unforwarded(inner)",
    ),
    (
        "session.show_current_unforwarded(inner)",
        "session.unknown_show(inner)",
    ),
    (
        "session.show_current_unforwarded(inner)",
        "session.show(inner)",
    ),
    (
        "passes.finish(output.platform_output.num_completed_passes)?",
        "passes.finish(1)?",
    ),
    (
        "passes.finish(output.platform_output.num_completed_passes)?",
        "passes.finish(output.platform_output.num_completed_passes).ok()",
    ),
    ("output.textures_delta.clear();", ""),
    ("context.run_ui(input", "other_context.run_ui(input"),
    ("context.run_ui(input", "context.run_ui(foreign_input"),
    (
        "egui::CentralPanel::default()",
        "foreign::CentralPanel::default()",
    ),
];

#[test]
fn strict_sealed_driver_rejects_foreign_types_and_provider_origins() -> io::Result<()> {
    reject_all(ORIGIN_MUTATIONS)
}

#[test]
fn strict_sealed_driver_rejects_missing_duplicate_or_cross_stage_steps() -> io::Result<()> {
    reject_all(STAGE_MUTATIONS)
}

#[test]
fn strict_sealed_driver_rejects_partial_passes_and_in_frame_delivery() -> io::Result<()> {
    reject_all(RENDER_MUTATIONS)
}

fn reject_all(cases: &[(&str, &str)]) -> io::Result<()> {
    for (old, changed) in cases {
        rejected_mutation(old, changed)?;
    }
    Ok(())
}
