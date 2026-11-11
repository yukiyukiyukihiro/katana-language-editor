use std::path::Path;

const SOURCE_PATH_COMPONENTS: [&str; 3] = ["crates", "katana-language-editor", "src"];
const SEMANTIC_ROOTS: [&str; 3] = ["editing", "markdown", "search"];

pub(super) fn is_neutral_semantic(path: &Path) -> bool {
    let Some(relative) = neutral_source_relative(path) else {
        return false;
    };
    SEMANTIC_ROOTS
        .iter()
        .any(|root| relative == format!("{root}.rs") || relative.starts_with(&format!("{root}/")))
}

pub(super) fn is_neutral_core_source(path: &Path) -> bool {
    neutral_source_relative(path).is_some_and(|relative| relative.ends_with(".rs"))
}

fn neutral_source_relative(path: &Path) -> Option<String> {
    let path = path.to_string_lossy().replace('\\', "/");
    let parts: Vec<_> = path.split('/').collect();
    let index = parts
        .windows(SOURCE_PATH_COMPONENTS.len())
        .position(|parts| parts == SOURCE_PATH_COMPONENTS)?;
    Some(parts[index + SOURCE_PATH_COMPONENTS.len()..].join("/"))
}
