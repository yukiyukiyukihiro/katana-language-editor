use super::super::{TestResult, fixture::Fixture, native_image_io};
use super::schema::{CaseId, Cleanup, FailureCondition};
use super::{ASSET, cleanup};
use std::{fs, io::Write, os::unix::fs::PermissionsExt, path::Path};

const UF_IMMUTABLE: u32 = 2;
const WRITE_BITS: u32 = 0o222;

pub(super) fn prepare(f: &Fixture, id: CaseId) -> TestResult {
    if id == CaseId::PublishFailure {
        fs::create_dir(f.directory.path().join("images"))?;
        fs::write(f.directory.path().join(ASSET), b"old")?;
    }
    Ok(())
}

pub(super) fn enable(
    f: &Fixture,
    id: CaseId,
    cleanup: &mut Cleanup,
) -> TestResult<Option<FailureCondition>> {
    if id != CaseId::PublishFailure {
        return Ok(None);
    }
    let asset = f.directory.path().join(ASSET);
    let parent = asset.parent().ok_or("asset parent missing")?;
    native_image_io::change_flags(&asset, "uchg")?;
    let flags = native_image_io::file_flags(&asset)?;
    cleanup.immutable_during = Some(flags);
    assert_ne!(flags & UF_IMMUTABLE, 0);
    let (asset_mode, parent_mode) = modes(&asset, parent)?;
    Ok(Some(FailureCondition {
        asset_mode,
        parent_mode,
        parent_probe_before: probe(parent)?,
        parent_probe_after: false,
    }))
}

pub(super) fn after(f: &Fixture, condition: &mut Option<FailureCondition>) -> TestResult {
    if let Some(condition) = condition {
        let asset = f.directory.path().join(ASSET);
        let parent = asset.parent().ok_or("asset parent missing")?;
        let expected = (condition.asset_mode, condition.parent_mode);
        assert_eq!(modes(&asset, parent)?, expected);
        assert_ne!(native_image_io::file_flags(&asset)? & UF_IMMUTABLE, 0);
        condition.parent_probe_after = probe(parent)?;
    }
    Ok(())
}

pub(super) fn restore(f: &Fixture, id: CaseId, cleanup: &mut Cleanup) -> TestResult {
    if id != CaseId::PublishFailure {
        return Ok(());
    }
    let asset = f.directory.path().join(ASSET);
    if !asset.try_exists()? {
        return Ok(());
    }
    native_image_io::change_flags(&asset, "nouchg")?;
    let flags = native_image_io::file_flags(&asset)?;
    cleanup.immutable_restored = Some(flags);
    if flags != 0 {
        return Err(format!("restored asset flags are {flags}").into());
    }
    Ok(())
}

fn modes(asset: &Path, parent: &Path) -> TestResult<(u32, u32)> {
    let file = fs::symlink_metadata(asset)?;
    let directory = fs::symlink_metadata(parent)?;
    assert!(file.is_file() && directory.is_dir());
    let modes = (file.permissions().mode(), directory.permissions().mode());
    assert_ne!(modes.0 & WRITE_BITS, 0);
    assert_ne!(modes.1 & WRITE_BITS, 0);
    Ok(modes)
}

fn probe(parent: &Path) -> TestResult<bool> {
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    let written = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> TestResult {
        file.write_all(b"parent remains writable")?;
        file.as_file().sync_all()?;
        Ok(())
    }));
    let closed = file.close().map_err(Into::into);
    cleanup::settle(written, vec![closed])?;
    Ok(true)
}
