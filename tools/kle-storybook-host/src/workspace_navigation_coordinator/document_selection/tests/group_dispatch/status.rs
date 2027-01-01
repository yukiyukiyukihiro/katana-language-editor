use super::TestResult;
use crate::{
    DocumentSelectionError, DocumentSelectionOutcome, DocumentSelectionReport, HostError,
    StorageError, UnavailableDocumentEffect,
};
use std::{io::ErrorKind, path::Path};

pub(super) fn missing(report: &DocumentSelectionReport, path: &Path, lazy: bool) -> TestResult {
    let error = match (&report.outcome, lazy) {
        (DocumentSelectionOutcome::ForegroundLoadFailed(error), false) => error,
        (DocumentSelectionOutcome::RetainedUnloaded(error), true) => error,
        (outcome, lazy) => return Err(format!("wrong failure {outcome:?}, lazy={lazy}").into()),
    };
    let DocumentSelectionError::Host {
        requested_path,
        source,
    } = error
    else {
        return Err("lost host error".into());
    };
    assert_eq!(requested_path.as_os_str(), path.as_os_str());
    let HostError::Storage(StorageError::Io {
        path: _io_path,
        source,
    }) = source
    else {
        return Err("lost storage IO error".into());
    };
    assert_eq!(source.kind(), ErrorKind::NotFound);
    assert!(report.append_save.is_none());
    markers(report, lazy);
    Ok(())
}

pub(super) fn markers(report: &DocumentSelectionReport, lazy: bool) {
    if lazy {
        assert!(
            !report
                .unavailable
                .contains(&UnavailableDocumentEffect::CannotOpenStatus)
        );
    } else {
        assert_eq!(
            report.unavailable,
            vec![UnavailableDocumentEffect::CannotOpenStatus]
        );
    }
}
