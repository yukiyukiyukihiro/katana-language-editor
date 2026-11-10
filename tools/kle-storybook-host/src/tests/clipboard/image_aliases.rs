use super::image_ingest::{candidate, file_host};
use crate::{FunctionalEditorHost, HostError, ImageAssetSettings, image_asset_io::ImageAssetError};
use std::{error::Error, fs};

fn settings(name: &str) -> ImageAssetSettings {
    ImageAssetSettings {
        image_save_directory: ".".into(),
        image_name_format: name.into(),
        create_directory_if_not_exists: true,
    }
}

#[test]
fn active_non_markdown_document_cannot_be_overwritten_by_asset() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("note.png");
    fs::write(&path, "saved text")?;
    let host =
        FunctionalEditorHost::with_file(&path, false)?.with_image_asset_settings(settings("note"));
    let before = host.state();
    let mut next = candidate(&host)?;
    assert!(matches!(
        next.flush_external_io(),
        Err(HostError::ImageAsset(
            ImageAssetError::DocumentTarget { .. }
        ))
    ));
    assert_eq!(fs::read_to_string(path)?, "saved text");
    assert_eq!(host.state(), before);
    assert_eq!(fs::read_dir(directory.path())?.count(), 1);
    Ok(())
}

#[cfg(unix)]
#[test]
fn symlink_asset_follows_target_without_replacing_link() -> Result<(), Box<dyn Error>> {
    use std::os::unix::fs::symlink;
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    fs::create_dir(directory.path().join("images"))?;
    let target = directory.path().join("target.png");
    let link = directory.path().join("images/fixed.png");
    fs::write(&target, b"old")?;
    symlink(&target, &link)?;
    candidate(&host)?.flush_external_io()?;
    assert!(fs::symlink_metadata(&link)?.file_type().is_symlink());
    assert_eq!(fs::read(&target)?, b"asset bytes");
    Ok(())
}

#[test]
fn hardlink_document_alias_is_rejected() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    let document = directory.path().join("document.txt");
    fs::hard_link(&document, directory.path().join("alias.png"))?;
    let host = host.with_image_asset_settings(settings("alias"));
    assert!(matches!(
        candidate(&host)?.flush_external_io(),
        Err(HostError::ImageAsset(
            ImageAssetError::DocumentTarget { .. }
        ))
    ));
    assert_eq!(fs::read_to_string(document)?, "text");
    Ok(())
}

#[test]
fn externally_deleted_saved_document_still_accepts_image() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    let document = directory.path().join("document.txt");
    fs::remove_file(&document)?;
    let mut next = candidate(&host)?;
    next.validate_image_batch(&host.shared().borrow())?;
    next.flush_external_io()?;
    *host.shared().borrow_mut() = next;
    assert_eq!(host.state().text, "text![](images/fixed.png)");
    assert!(host.state().dirty);
    assert!(!document.exists());
    assert_eq!(
        fs::read(directory.path().join("images/fixed.png"))?,
        b"asset bytes"
    );
    Ok(())
}
