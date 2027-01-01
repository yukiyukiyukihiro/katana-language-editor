use super::super::{DocumentReorderDiagnostic, DocumentReorderReport};
use super::{TestResult, capture::Capture, filesystem, fixture::Fixture, state::Preserved};
use crate::{GroupLifecycleSave, TextReorderError, TextReorderOutcome};
use tracing_subscriber::{filter::LevelFilter, layer::SubscriberExt};

pub(super) fn invoke(
    f: &mut Fixture,
    from: usize,
    to: usize,
    intent: Option<Option<String>>,
    count: usize,
) -> TestResult<Result<DocumentReorderReport, TextReorderError>> {
    let before = filesystem::observe(&f.destinations())?;
    let capture = Capture::new(f.destinations());
    let subscriber = tracing_subscriber::registry()
        .with(capture.clone())
        .with(LevelFilter::DEBUG);
    let preserved = Preserved::take(f);
    let result = run_with_capture(f, subscriber, from, to, intent);
    capture.assert(count, &before)?;
    preserved.assert(f);
    Ok(result)
}

fn run_with_capture(
    f: &mut Fixture,
    subscriber: impl tracing::Subscriber + Send + Sync + 'static,
    from: usize,
    to: usize,
    intent: Option<Option<String>>,
) -> Result<super::super::DocumentReorderReport, TextReorderError> {
    tracing::subscriber::with_default(subscriber, || {
        f.nav.apply_document_reorder(
            from,
            to,
            intent,
            GroupLifecycleSave {
                groups: &mut f.groups,
                store: &f.store,
                documents: &mut f.documents,
                workspace: &f.workspace,
                settings_save_error: &mut f.error,
            },
        )
    })
}

pub(super) fn run(
    f: &mut Fixture,
    from: usize,
    to: usize,
    intent: Option<Option<String>>,
    outcome: TextReorderOutcome,
) -> TestResult<DocumentReorderReport> {
    let report = invoke(f, from, to, intent, 1)??;
    assert_eq!(report.model_outcome, outcome);
    assert_eq!(
        report.diagnostic,
        DocumentReorderDiagnostic::TabMoveChecksumSkipDeclared
    );
    assert_eq!(
        report.diagnostic.metric_name(),
        "diagram_cache_skipped_by_tab_switch"
    );
    assert_eq!(report.diagnostic.message(), "diagram svg cache");
    assert_eq!(report.diagnostic.scope(), "host_reorder_glue_only");
    Ok(report)
}
