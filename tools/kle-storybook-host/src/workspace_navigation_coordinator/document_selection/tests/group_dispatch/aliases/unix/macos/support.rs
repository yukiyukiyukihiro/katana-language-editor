use super::{BFixture, Records, TestResult, helpers};
use crate::text_document_registry::direct_selection::fixture::Payload;
use crate::{
    DocumentSelectionError, DocumentSelectionOutcome, DocumentSelectionReport, HostError,
    StorageError, UnavailableDocumentEffect,
};
use std::{
    ffi::OsString,
    fs, io,
    os::unix::ffi::{OsStrExt, OsStringExt},
    path::{Path, PathBuf},
};

const MACOS_EILSEQ: i32 = 92;

pub(super) fn rejected_paths(f: &BFixture) -> TestResult<[PathBuf; 2]> {
    let names: [&[u8]; 2] = [b"raw\xff.md", b"raw\xfe.md"];
    let paths = names.map(|name| f.root.join(OsString::from_vec(name.to_vec())));
    for (path, name) in paths.iter().zip(names) {
        assert_eq!(path.file_name().ok_or("raw name")?.as_bytes(), name);
        assert!(path.to_str().is_none());
        let error = match fs::write(path, b"not created") {
            Err(error) => error,
            Ok(()) => return Err("macOS unexpectedly created invalid UTF-8 name".into()),
        };
        assert_eq!(
            error.raw_os_error(),
            Some(MACOS_EILSEQ),
            "{path:?}: {error}"
        );
        assert_eq!(
            error.kind(),
            io::Error::from_raw_os_error(MACOS_EILSEQ).kind()
        );
        for entry in fs::read_dir(&f.root)? {
            assert_ne!(entry?.file_name().as_bytes(), name);
        }
    }
    assert_ne!(paths[0].as_os_str(), paths[1].as_os_str());
    assert_eq!(paths[0].to_string_lossy(), paths[1].to_string_lossy());
    Ok(paths)
}

pub(super) fn raw_unloaded(f: &BFixture, paths: &[PathBuf]) {
    let actual = Records::capture(&f.nav.registry);
    assert_eq!(actual.slots.len(), paths.len());
    assert_eq!(f.nav.open_count(), paths.len());
    assert_eq!(actual.active, None);
    assert!(actual.recent.is_empty());
    assert!(f.nav.active_path().is_none());
    assert!(f.nav.active_host().is_none());
    for (slot, path) in actual.slots.iter().zip(paths) {
        assert_eq!(
            slot.path.as_os_str().as_bytes(),
            path.as_os_str().as_bytes()
        );
        assert!(!slot.pinned);
        assert!(matches!(&slot.payload, Payload::Unloaded));
    }
}

pub(super) fn failed_open(
    report: &DocumentSelectionReport,
    path: &Path,
    expected: &io::Error,
) -> TestResult {
    assert!(report.append_save.is_none());
    assert_eq!(
        report.unavailable,
        vec![UnavailableDocumentEffect::CannotOpenStatus]
    );
    let DocumentSelectionOutcome::ForegroundLoadFailed(error) = &report.outcome else {
        return Err(format!("expected real foreground failure: {:?}", report.outcome).into());
    };
    let DocumentSelectionError::Host {
        requested_path,
        source,
    } = error
    else {
        return Err("missing typed host error".into());
    };
    assert_eq!(
        requested_path.as_os_str().as_bytes(),
        path.as_os_str().as_bytes()
    );
    storage_io(source, path, expected)
}

fn storage_io(error: &HostError, requested: &Path, expected: &io::Error) -> TestResult {
    let HostError::Storage(StorageError::Io { path, source }) = error else {
        return Err("missing typed storage IO error".into());
    };
    assert_eq!(
        path.as_os_str().as_bytes(),
        requested.as_os_str().as_bytes()
    );
    assert_eq!(source.kind(), expected.kind());
    assert_eq!(source.raw_os_error(), expected.raw_os_error());
    assert_eq!(source.to_string(), expected.to_string());
    Ok(())
}

pub(super) fn group_json(
    f: &BFixture,
    tabs: &[(PathBuf, bool)],
    expanded: &[PathBuf],
) -> TestResult {
    let groups = serde_json::json!([{"id":"other","name":"other","color_hex":"#123456","collapsed":true,"members":[]}]);
    assert_eq!(serde_json::to_value(f.groups.groups())?, groups);
    helpers::with_groups_expanded(f, tabs, None, groups, expanded)
}
