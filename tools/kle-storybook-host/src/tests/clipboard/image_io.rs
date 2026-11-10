use super::image_ingest::{candidate, file_host};
use crate::{HostError, ImageAssetSettings, image_asset_io::ImageAssetError};
use std::{error::Error, fs};

#[test]
fn fixed_name_replacement_preserves_permissions_and_document_file() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    fs::create_dir(directory.path().join("images"))?;
    let asset = directory.path().join("images/fixed.png");
    fs::write(&asset, b"old")?;
    set_test_permissions(&asset)?;
    let permissions = fs::metadata(&asset)?.permissions();
    let mut next = candidate(&host)?;
    next.validate_image_batch(&host.shared().borrow())?;
    next.flush_external_io()?;
    assert_eq!(fs::read(&asset)?, b"asset bytes");
    assert_eq!(fs::metadata(&asset)?.permissions(), permissions);
    assert_eq!(
        fs::read_to_string(directory.path().join("document.txt"))?,
        "text"
    );
    assert_eq!(fs::read_dir(directory.path().join("images"))?.count(), 1);
    Ok(())
}

fn set_test_permissions(path: &std::path::Path) -> Result<(), std::io::Error> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        const ASSET_MODE: u32 = 0o640;
        fs::set_permissions(path, fs::Permissions::from_mode(ASSET_MODE))?;
    }
    #[cfg(not(unix))]
    fs::metadata(path)?;
    Ok(())
}

#[test]
fn mkdir_false_does_not_create_and_failure_keeps_current_state() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?.with_image_asset_settings(ImageAssetSettings {
        image_save_directory: "missing/deep".into(),
        image_name_format: "fixed".into(),
        create_directory_if_not_exists: false,
    });
    let before = host.state();
    let mut next = candidate(&host)?;
    assert!(matches!(
        next.flush_external_io(),
        Err(HostError::ImageAsset(ImageAssetError::Io { .. }))
    ));
    assert_eq!(host.state(), before);
    assert!(!directory.path().join("missing").exists());
    Ok(())
}

#[test]
fn invalid_destination_rolls_back_only_new_directories() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?.with_image_asset_settings(ImageAssetSettings {
        image_save_directory: "new/deep".into(),
        image_name_format: "bad\0name".into(),
        create_directory_if_not_exists: true,
    });
    let before = host.state();
    let mut next = candidate(&host)?;
    assert!(matches!(next.flush_external_io(),
        Err(HostError::ImageAsset(ImageAssetError::Io { source, .. }))
        if source.kind() == std::io::ErrorKind::InvalidInput));
    assert!(!directory.path().join("new").exists());
    assert_eq!(host.state(), before);
    assert_eq!(fs::read_dir(directory.path())?.count(), 1);
    Ok(())
}

#[test]
fn readonly_existing_asset_rejects_without_clobber_or_temp_leak() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    fs::create_dir(directory.path().join("images"))?;
    let asset = directory.path().join("images/fixed.png");
    fs::write(&asset, b"existing")?;
    let original = fs::metadata(&asset)?.permissions();
    let mut readonly = original.clone();
    readonly.set_readonly(true);
    fs::set_permissions(&asset, readonly)?;
    let result = candidate(&host)?.flush_external_io();
    fs::set_permissions(&asset, original)?;
    assert!(matches!(
        result,
        Err(HostError::ImageAsset(ImageAssetError::Io { .. }))
    ));
    assert_eq!(fs::read(&asset)?, b"existing");
    assert_eq!(fs::read_dir(directory.path().join("images"))?.count(), 1);
    Ok(())
}

#[test]
fn absolute_and_parent_relative_directories_are_not_sanitized() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let documents = directory.path().join("docs");
    fs::create_dir(&documents)?;
    let host = file_host(&documents)?;
    assert_destination_is_preserved(&host, &documents, "../shared")?;
    let absolute = directory
        .path()
        .join("absolute")
        .to_string_lossy()
        .into_owned();
    assert_destination_is_preserved(&host, &documents, &absolute)?;
    Ok(())
}

fn assert_destination_is_preserved(
    host: &crate::FunctionalEditorHost,
    documents: &std::path::Path,
    destination: &str,
) -> Result<(), Box<dyn Error>> {
    let host = host.clone().with_image_asset_settings(ImageAssetSettings {
        image_save_directory: destination.to_owned(),
        image_name_format: "fixed".into(),
        create_directory_if_not_exists: true,
    });
    let mut next = candidate(&host)?;
    let reference = destination.replace('\\', "/");
    assert!(
        next.snapshot
            .text()
            .contains(&format!("![]({reference}/fixed.png)"))
    );
    next.validate_image_batch(&host.shared().borrow())?;
    next.flush_external_io()?;
    assert_eq!(
        fs::read(documents.join(destination).join("fixed.png"))?,
        b"asset bytes"
    );
    Ok(())
}
