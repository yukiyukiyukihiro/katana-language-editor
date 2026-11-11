use std::fs;

use crate::{
    capability_manifest::capability_manifest_test_fixtures::FixtureBuilder,
    source_closure::{
        fixed_locale_sources,
        fixed_reference::{SdkSourceRoot, create_test_fixed_reference_checkout},
    },
};

#[test]
fn reads_all_ten_locales_from_the_fixed_sdk_and_ignores_worktree_changes() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let checkout = fixture.path().join("checkout");
    create_test_fixed_reference_checkout(&checkout)?;
    let sdk = SdkSourceRoot::open(&checkout)?;
    let baseline = fixed_locale_sources::read(&sdk)?;
    assert_eq!(baseline.len(), 10);
    assert!(baseline.windows(2).all(|pair| pair[0].0 < pair[1].0));
    assert!(baseline.iter().all(|(name, _)| name != "languages.json"));

    let locale_dir = checkout.join("crates/katana-ui/locales");
    let edited = locale_dir.join(&baseline[0].0);
    fs::write(&edited, b"worktree edit").map_err(|error| error.to_string())?;
    fs::remove_file(locale_dir.join(&baseline[1].0)).map_err(|error| error.to_string())?;
    fs::write(locale_dir.join("worktree-only.json"), b"{}").map_err(|error| error.to_string())?;

    assert_eq!(fixed_locale_sources::read(&sdk)?, baseline);
    Ok(())
}

#[test]
fn filename_filter_preserves_path_extension_semantics() {
    let mut paths = vec![
        "crates/katana-ui/locales/.json".to_string(),
        "crates/katana-ui/locales/UPPER.JSON".to_string(),
        "crates/katana-ui/locales/en.json".to_string(),
        "crates/katana-ui/locales/languages.json".to_string(),
        "crates/katana-ui/locales/not-json.txt".to_string(),
    ];
    paths.retain(|path| fixed_locale_sources::is_locale_path(std::path::Path::new(path)));
    assert_eq!(paths, ["crates/katana-ui/locales/en.json"]);
}
