use super::super::{TestResult, diagnostics::SinkMark, fixture::Fixture};
use super::{ASSET, schema::CaseId};
use crate::host_types_runtime::host_workspace::diagnostics::{
    DiagnosticRecord, DiagnosticSample, Disposition,
};
use kle_storybook_host::{HostError, ImageAssetError, WorkspaceEffectOutcome};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct Effect {
    kind: &'static str,
    disposition: &'static str,
    frame_ticket: u64,
    outcome: Outcome,
    delivered_before: usize,
    delivered_after: usize,
    sink_before: usize,
    sink_after: usize,
}

#[derive(Serialize)]
struct Outcome {
    variant: &'static str,
    path: Option<String>,
    io_kind: Option<&'static str>,
}

pub(super) fn observe(f: &Fixture, mark: SinkMark, ticket: u64, id: CaseId) -> TestResult<Effect> {
    f.assert_queues_empty()?;
    let diagnostics = &f.app.host.diagnostics;
    let delivered = diagnostics.delivered();
    let sample = delivered.last().ok_or("missing actual image effect")?;
    let DiagnosticRecord::Effect { frame, outcome } = &sample.record else {
        return Err("image delivery is not an effect".into());
    };
    assert_eq!(*frame, ticket);
    let (kind, outcome) = exact(f, outcome, id)?;
    let disposition = disposition(f, sample, id)?;
    let after = check_append(f, &mark, sample)?;
    Ok(Effect {
        kind,
        disposition,
        frame_ticket: *frame,
        outcome,
        delivered_before: mark.deliveries,
        delivered_after: after.deliveries,
        sink_before: mark.bytes.len(),
        sink_after: after.bytes.len(),
    })
}

fn check_append(f: &Fixture, before: &SinkMark, sample: &DiagnosticSample) -> TestResult<SinkMark> {
    let after = f.sink_mark()?;
    assert_eq!(after.deliveries, before.deliveries + 1);
    let mut expected = before.bytes.clone();
    expected.extend_from_slice(format!("{sample:?}\n").as_bytes());
    assert_eq!(after.bytes, expected);
    assert!(after.bytes.len() > before.bytes.len());
    Ok(after)
}

fn disposition(f: &Fixture, sample: &DiagnosticSample, id: CaseId) -> TestResult<&'static str> {
    let latest = f.app.host.diagnostics.latest_failure();
    if id == CaseId::Insert {
        assert_eq!(sample.disposition, Disposition::Observed);
        assert!(latest.is_none());
        Ok("observed")
    } else {
        assert_eq!(sample.disposition, Disposition::KnownFailure);
        let retained = latest.ok_or("known failure not retained")?;
        assert!(std::ptr::eq(retained, sample));
        Ok("known-failure")
    }
}

fn exact(
    f: &Fixture,
    actual: &WorkspaceEffectOutcome,
    id: CaseId,
) -> TestResult<(&'static str, Outcome)> {
    match (id, actual) {
        (CaseId::Insert, WorkspaceEffectOutcome::Applied) => {
            Ok(("applied", Outcome::without_path("applied")))
        }
        (
            CaseId::UndoConflict,
            WorkspaceEffectOutcome::OperationRejected(HostError::ImageAsset(
                ImageAssetError::ConflictingBatch,
            )),
        ) => Ok(("image-conflict", Outcome::without_path("image-conflict"))),
        (
            CaseId::PublishFailure,
            WorkspaceEffectOutcome::OperationRejected(HostError::ImageAsset(ImageAssetError::Io {
                path,
                source,
            })),
        ) if source.kind() == std::io::ErrorKind::PermissionDenied => permission(f, path),
        _ => Err(format!("unexpected image outcome: {actual:?}").into()),
    }
}

impl Outcome {
    fn without_path(variant: &'static str) -> Self {
        Self {
            variant,
            path: None,
            io_kind: None,
        }
    }
}

fn permission(f: &Fixture, path: &std::path::Path) -> TestResult<(&'static str, Outcome)> {
    let relative = path.strip_prefix(f.directory.path())?;
    assert_eq!(relative, std::path::Path::new(ASSET));
    let path = relative.to_str().ok_or("non UTF-8 error path")?.to_owned();
    Ok((
        "image-permission-denied",
        Outcome {
            variant: "image-io",
            path: Some(path),
            io_kind: Some("permission-denied"),
        },
    ))
}
