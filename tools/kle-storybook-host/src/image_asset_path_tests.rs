use super::image_asset_path::ImageAssetSettings;
use std::path::Path;

#[test]
fn default_settings_match_the_asset_path_contract() {
    let settings = ImageAssetSettings::default();
    assert_eq!(settings.image_save_directory, "./asset/img");
    assert_eq!(settings.image_name_format, "{uuid}");
    assert!(settings.create_directory_if_not_exists);
}

#[test]
fn default_paths_match_reference_example() {
    let plan = ImageAssetSettings::default().plan_payload(
        Path::new("/users/doc/document.md"),
        "png",
        "1234",
    );
    assert_eq!(
        plan.destination(),
        Path::new("/users/doc/./asset/img/1234.png")
    );
    assert_eq!(plan.markdown_path(), "./asset/img/1234.png");
}

#[test]
fn custom_directory_and_name_format_match_reference_example() {
    let settings = ImageAssetSettings {
        image_save_directory: "assets".to_owned(),
        image_name_format: "{uuid}".to_owned(),
        create_directory_if_not_exists: false,
    };
    let plan = settings.plan_payload(Path::new("docs/page.md"), "jpg", "1234");
    assert_eq!(plan.destination(), Path::new("docs/assets/1234.jpg"));
    assert_eq!(plan.markdown_path(), "assets/1234.jpg");
    assert!(!plan.create_directory_if_not_exists());
}

#[test]
fn replaces_every_uuid_token() {
    let settings = ImageAssetSettings {
        image_save_directory: "assets".to_owned(),
        image_name_format: "{uuid}-{uuid}".to_owned(),
        create_directory_if_not_exists: true,
    };
    let plan = settings.plan_payload(Path::new("doc.md"), "webp", "id");
    assert_eq!(plan.markdown_path(), "assets/id-id.webp");
}

#[test]
fn preserves_uppercase_extension() {
    let plan =
        ImageAssetSettings::default().plan_file(Path::new("doc.md"), Path::new("source.PNG"), "id");
    assert_eq!(plan.markdown_path(), "./asset/img/id.PNG");
}

#[test]
fn missing_file_extension_falls_back_to_png() {
    let plan =
        ImageAssetSettings::default().plan_file(Path::new("doc.md"), Path::new("source"), "id");
    assert_eq!(plan.markdown_path(), "./asset/img/id.png");
}

#[test]
fn unicode_paths_are_preserved() {
    let plan =
        ImageAssetSettings::default().plan_payload(Path::new("資料/文書.md"), "png", "識別子");
    assert_eq!(plan.destination(), Path::new("資料/./asset/img/識別子.png"));
    assert_eq!(plan.markdown_path(), "./asset/img/識別子.png");
}

#[cfg(unix)]
#[test]
fn non_unicode_file_extension_falls_back_to_png() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    const NON_UNICODE_EXTENSION_BYTE: u8 = 0xff;
    let source =
        Path::new("source").with_extension(OsString::from_vec(vec![NON_UNICODE_EXTENSION_BYTE]));
    let plan = ImageAssetSettings::default().plan_file(Path::new("doc.md"), &source, "id");
    assert_eq!(plan.markdown_path(), "./asset/img/id.png");
}

#[cfg(windows)]
#[test]
fn non_unicode_file_extension_falls_back_to_png() {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    const NON_UNICODE_EXTENSION_UNIT: u16 = 0xd800;
    let source =
        Path::new("source").with_extension(OsString::from_wide(&[NON_UNICODE_EXTENSION_UNIT]));
    let plan = ImageAssetSettings::default().plan_file(Path::new("doc.md"), &source, "id");
    assert_eq!(plan.markdown_path(), "./asset/img/id.png");
}

#[test]
fn markdown_path_uses_forward_slashes() {
    let settings = ImageAssetSettings {
        image_save_directory: r"assets\images".to_owned(),
        image_name_format: "{uuid}".to_owned(),
        create_directory_if_not_exists: true,
    };
    let plan = settings.plan_payload(Path::new("docs/page.md"), "png", "id");
    assert_eq!(plan.markdown_path(), "assets/images/id.png");
}

#[test]
fn prefixed_uuid_name_matches_fixed_source_fixture() {
    let settings = ImageAssetSettings {
        image_name_format: "img_{uuid}".to_owned(),
        ..Default::default()
    };
    let plan = settings.plan_payload(Path::new("/users/doc/notes.md"), "png", "1234");
    assert_eq!(
        plan.destination(),
        Path::new("/users/doc/./asset/img/img_1234.png")
    );
    assert_eq!(plan.markdown_path(), "./asset/img/img_1234.png");
}
