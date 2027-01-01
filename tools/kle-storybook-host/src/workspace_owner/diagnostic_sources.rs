use super::WorkspaceAppOwner;
use crate::{FunctionalEditorHost, HostError};
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq, Eq)]
pub struct WorkspaceDiagnosticSource {
    pub path: PathBuf,
    pub text: String,
}

impl WorkspaceAppOwner {
    /// タブの選択や保存をせず、診断対象の本文をタブ順に集める。
    pub fn diagnostic_sources(&self) -> Result<Vec<WorkspaceDiagnosticSource>, HostError> {
        let records = self
            .coordinator
            .registry_for_owner()
            .owner_diagnostic_records();
        let mut sources = Vec::new();
        for (_, path, host) in records.filter(|(_, path, _)| is_lintable_markdown(path)) {
            if let Some(text) = source_text(path, host)? {
                sources.push(WorkspaceDiagnosticSource {
                    path: path.to_owned(),
                    text,
                });
            }
        }
        Ok(sources)
    }
}

fn is_lintable_markdown(path: &Path) -> bool {
    let raw = path.to_string_lossy();
    if raw.starts_with("Katana://") {
        return raw.starts_with("Katana://Demo/")
            && (raw.ends_with("lint-fix.md") || raw.ends_with("lint-fix.ja.md"));
    }
    path.extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("md") || ext.eq_ignore_ascii_case("markdown"))
}

fn source_text(
    path: &Path,
    host: Option<&FunctionalEditorHost>,
) -> Result<Option<String>, HostError> {
    let Some(host) = host else {
        /* WHY: 固定版KatanAは読めない未読込タブを診断対象から外す。 */
        return match std::fs::read_to_string(path) {
            Ok(text) => Ok(Some(text)),
            Err(error) => {
                tracing::warn!(?path, %error, "skipping unreadable diagnostic source");
                Ok(None)
            }
        };
    };
    let shared = host.shared();
    let state = shared
        .try_borrow()
        .map_err(|_| HostError::StateBorrowConflict)?;
    Ok(Some(state.snapshot.text().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::{Path, is_lintable_markdown};

    #[test]
    fn missing_or_invalid_unloaded_text_is_not_an_empty_document() -> std::io::Result<()> {
        let directory = tempfile::tempdir()?;
        let file = directory.path().join("unloaded.md");
        assert!(matches!(super::source_text(&file, None), Ok(None)));
        std::fs::write(&file, [0xff])?;
        assert!(matches!(super::source_text(&file, None), Ok(None)));
        std::fs::write(&file, "")?;
        assert!(matches!(super::source_text(&file, None), Ok(Some(value)) if value.is_empty()));
        Ok(())
    }

    #[test]
    fn admits_only_markdown_paths_and_the_fixed_lint_demos() {
        for (path, expected) in [
            ("notes.MD", true),
            ("notes.markDOWN", true),
            ("notes.txt", false),
            ("Katana://Demo/lint-fix.md", true),
            ("Katana://Demo/lint-fix.ja.md", true),
            ("Katana://Demo/overview.md", false),
            ("Katana://Other/lint-fix.md", false),
            ("Katana://Demo/Lint-Fix.md", false),
        ] {
            assert_eq!(is_lintable_markdown(Path::new(path)), expected, "{path}");
        }
    }
}
