use super::image_ingest::{candidate, file_host, payload};
use crate::image_clipboard::CapturedPaste;
use crate::{FunctionalEditorHost, HostError, ImageAssetSettings, image_asset_io::ImageAssetError};
use std::error::Error;

#[test]
fn workspace_settings_keep_opaque_fields_unchanged() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    let settings = serde_json::json!({
        "ingest": {
            "image_save_directory": "../custom", "image_name_format": "name",
            "show_confirmation_dialog": {"opaque": "not a boolean"}, "opaque": [1]
        },
        "other": "opaque"
    });
    let mut next = host.shared().borrow().clone();
    next.image_ingest.workspace_settings = Some(settings.clone());
    next.apply_captured_paste(payload())?;
    assert_eq!(next.snapshot.text(), "text![](../custom/name.png)");
    assert_eq!(
        next.image_ingest.workspace_settings.as_ref(),
        Some(&settings)
    );
    Ok(())
}

#[test]
fn malformed_config_is_typed_only_for_image() -> Result<(), Box<dyn Error>> {
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    let mut next = host.shared().borrow().clone();
    next.image_ingest.workspace_settings = Some(serde_json::json!({
        "ingest": {"image_name_format": false}
    }));
    next.apply_captured_paste(CapturedPaste::Text("ok".into()))?;
    assert!(matches!(
        next.apply_captured_paste(payload()),
        Err(HostError::ImageAsset(ImageAssetError::InvalidSettings {
            field: "image_name_format"
        }))
    ));
    Ok(())
}

#[test]
fn unsaved_document_is_typed_rejection() -> Result<(), HostError> {
    let memory = FunctionalEditorHost::with_document("", false)?;
    assert!(matches!(
        candidate(&memory),
        Err(HostError::ImageAsset(ImageAssetError::UnsavedDocument))
    ));
    Ok(())
}

#[test]
fn missing_settings_use_defaults_only_three_consumed_fields_are_typed() -> Result<(), Box<dyn Error>>
{
    assert_eq!(
        ImageAssetSettings::from_workspace(&serde_json::json!({}))?,
        ImageAssetSettings::default()
    );
    for ingest in [
        serde_json::json!({"image_save_directory": false}),
        serde_json::json!({"image_name_format": false}),
        serde_json::json!({"create_directory_if_not_exists": "yes"}),
    ] {
        assert!(matches!(
            ImageAssetSettings::from_workspace(&serde_json::json!({"ingest": ingest})),
            Err(ImageAssetError::InvalidSettings { .. })
        ));
    }
    let directory = tempfile::tempdir()?;
    let host = file_host(directory.path())?;
    let mut next = host.shared().borrow().clone();
    next.image_ingest.workspace_settings =
        Some(serde_json::json!({"ingest": {"show_confirmation_dialog": "opaque"}}));
    next.apply_captured_paste(payload())?;
    assert!(next.snapshot.text().contains("./asset/img/"));
    Ok(())
}
