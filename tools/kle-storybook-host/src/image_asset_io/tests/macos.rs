use super::super::{ImageAssetError, ImageAssetWriter, baseline::Baseline};
use crate::{ImageAssetPlan, ImageAssetSettings};
use std::{
    collections::BTreeSet,
    error::Error,
    ffi::OsString,
    fs,
    io::{self, Write},
    os::unix::fs::PermissionsExt,
    path::Path,
    process::Command,
};

const UF_IMMUTABLE: u32 = 0x0000_0002;
type TestResult<T> = Result<T, Box<dyn Error>>;

struct Observation {
    flags: u32,
    writable_file: bool,
    writable_parent: bool,
    publication: Result<(), ImageAssetError>,
    old_bytes: Vec<u8>,
    same_file: bool,
    before: BTreeSet<OsString>,
    after: BTreeSet<OsString>,
    temporary_leaks: usize,
}

#[test]
fn immutable_existing_asset_rejects_replacement_without_leaking_temporary() -> TestResult<()> {
    let directory = tempfile::tempdir()?;
    let document = directory.path().join("document.md");
    let settings = ImageAssetSettings {
        image_save_directory: ".".to_owned(),
        ..ImageAssetSettings::default()
    };
    let plan = settings.plan_payload(&document, "png", "fixed");
    let observed = observe_replacement(&plan, &document, directory.path());
    directory.close()?;
    assert_observation(observed?, plan.destination());
    Ok(())
}

fn assert_observation(observed: Observation, destination: &Path) {
    assert_ne!(observed.flags & UF_IMMUTABLE, 0);
    assert!(observed.writable_file);
    assert!(observed.writable_parent);
    assert!(
        matches!(
            &observed.publication,
            Err(ImageAssetError::Io { path, source })
                if path == destination && source.kind() == io::ErrorKind::PermissionDenied
        ),
        "{:?}",
        observed.publication
    );
    assert_eq!(observed.old_bytes, b"old");
    assert!(observed.same_file);
    assert_eq!(observed.before, observed.after);
    assert_eq!(observed.temporary_leaks, 0);
}

fn observe_replacement(
    plan: &ImageAssetPlan,
    document: &Path,
    parent: &Path,
) -> TestResult<Observation> {
    let destination = plan.destination();
    fs::write(destination, b"old")?;
    let original = same_file::Handle::from_path(destination)?;
    /* WHY: 属性設定自体の失敗も復元対象に含め、復元前の検査失敗で属性を残さない。 */
    let observed = (|| {
        change_flags(destination, "uchg")?;
        observe_immutable(plan, document, parent, &original)
    })();
    restore_flags(destination)?;
    observed
}

fn observe_immutable(
    plan: &ImageAssetPlan,
    document: &Path,
    parent: &Path,
    original: &same_file::Handle,
) -> TestResult<Observation> {
    let destination = plan.destination();
    let flags = file_flags(destination)?;
    let writable_file = fs::symlink_metadata(destination)?.is_file() && writable(destination)?;
    let writable_parent = writable(parent)?;
    write_sibling(parent)?;
    validate_baseline(destination, document)?;
    let before = entries(parent)?;
    let publication = ImageAssetWriter::publish(plan, b"replacement", document);
    let after = entries(parent)?;
    write_sibling(parent)?;
    Ok(Observation {
        flags,
        writable_file: writable_file && writable(destination)?,
        writable_parent: writable_parent && writable(parent)?,
        publication,
        old_bytes: fs::read(destination)?,
        same_file: original == &same_file::Handle::from_path(destination)?,
        temporary_leaks: after.difference(&before).count(),
        before,
        after,
    })
}

fn validate_baseline(destination: &Path, document: &Path) -> TestResult<()> {
    /* WHY: 本番の事前検査を通し、書込み不可の事前拒否と置換時の失敗を区別する。 */
    let baseline = Baseline::capture(destination)?;
    baseline.validate(destination)?;
    baseline.reject_document(document)?;
    Ok(())
}

fn change_flags(path: &Path, flags: &str) -> io::Result<()> {
    let output = Command::new("/usr/bin/chflags")
        .arg(flags)
        .arg(path)
        .output()?;
    if output.status.success() {
        Ok(())
    } else {
        Err(io::Error::other(format!(
            "chflags {flags} failed for {}: {}: {}",
            path.display(),
            output.status,
            String::from_utf8_lossy(&output.stderr)
        )))
    }
}

fn file_flags(path: &Path) -> TestResult<u32> {
    let output = Command::new("/usr/bin/stat")
        .args(["-f", "%f"])
        .arg(path)
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "stat failed for {}: {}: {}",
            path.display(),
            output.status,
            String::from_utf8_lossy(&output.stderr)
        ))
        .into());
    }
    Ok(std::str::from_utf8(&output.stdout)?.trim().parse()?)
}

fn restore_flags(path: &Path) -> TestResult<()> {
    change_flags(path, "nouchg")?;
    if file_flags(path)? & UF_IMMUTABLE != 0 {
        return Err(io::Error::other("asset immutable flag remained after restoration").into());
    }
    Ok(())
}

fn writable(path: &Path) -> io::Result<bool> {
    Ok(fs::metadata(path)?.permissions().mode() & 0o222 != 0)
}

fn entries(parent: &Path) -> io::Result<BTreeSet<OsString>> {
    fs::read_dir(parent)?
        .map(|entry| entry.map(|entry| entry.file_name()))
        .collect()
}

fn write_sibling(parent: &Path) -> io::Result<()> {
    let mut sibling = tempfile::NamedTempFile::new_in(parent)?;
    let written = (|| {
        sibling.write_all(b"parent remains writable")?;
        sibling.as_file().sync_all()
    })();
    sibling.close()?;
    written
}
