use super::{ImageAssetError, baseline::Baseline, filesystem};
use std::{error::Error, fs};

#[cfg(target_os = "macos")]
mod macos;

#[test]
fn baseline_rejects_concurrent_bytes_without_replacing_asset() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("fixed.png");
    fs::write(&path, b"old")?;
    let baseline = Baseline::capture(&path)?;
    fs::write(&path, b"external")?;
    assert!(matches!(
        baseline.validate(&path),
        Err(ImageAssetError::ExternalChange { .. })
    ));
    assert_eq!(fs::read(&path)?, b"external");
    Ok(())
}

#[test]
fn cleanup_refuses_replaced_temporary_and_reports_residual_path() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let file = filesystem::temporary(&directory.path().join("fixed.png"))?;
    let path = file.path().to_owned();
    let moved = directory.path().join("moved-temp");
    fs::rename(&path, &moved)?;
    fs::write(&path, b"foreign")?;
    let failures = filesystem::cleanup(Some(file), Vec::new());
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].0, path);
    assert_eq!(fs::read(&path)?, b"foreign");
    assert!(moved.exists());
    Ok(())
}

#[test]
fn cleanup_removes_own_temp_but_retains_nonempty_owned_directory_with_path()
-> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let created = directory.path().join("created");
    let mut owned = Vec::new();
    filesystem::prepare_directory(&created, true, &mut owned)?;
    let file = filesystem::temporary(&created.join("fixed.png"))?;
    let path = file.path().to_owned();
    fs::write(created.join("foreign"), b"foreign")?;
    let failures = filesystem::cleanup(Some(file), owned);
    assert!(!path.exists());
    assert_eq!(failures.len(), 1);
    assert_eq!(failures[0].0, created);
    assert_eq!(fs::read(created.join("foreign"))?, b"foreign");
    Ok(())
}
