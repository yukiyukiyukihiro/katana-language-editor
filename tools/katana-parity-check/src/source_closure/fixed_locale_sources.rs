use std::path::Path;

use super::fixed_reference::SdkSourceRoot;

const LOCALES_DIRECTORY: &str = "crates/katana-ui/locales";
const LOCALES_METADATA_FILE: &str = "languages.json";

#[cfg(test)]
#[path = "fixed_locale_sources_tests.rs"]
mod tests;

type LocaleSource = (String, Vec<u8>);

pub(super) fn read(sdk: &SdkSourceRoot) -> Result<Vec<LocaleSource>, String> {
    let mut paths = sdk.directory_paths(LOCALES_DIRECTORY)?;
    paths.retain(|path| is_locale_path(Path::new(path)));
    paths.sort_unstable();
    if paths.is_empty() {
        return Err("fixed KatanA locale directory contains no locale JSON files".into());
    }
    paths
        .into_iter()
        .map(|path| {
            let name = Path::new(&path)
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| format!("fixed locale path is not valid UTF-8: {path}"))?
                .to_owned();
            Ok((name, sdk.read(&path)?))
        })
        .collect()
}

fn is_locale_path(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension == "json")
        && path
            .file_name()
            .is_none_or(|name| name != LOCALES_METADATA_FILE)
}
