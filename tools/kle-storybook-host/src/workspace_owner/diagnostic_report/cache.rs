use super::{
    HashMap, LintOptions, MarkdownDiagnostic, Path, PathBuf, Value, WorkspaceDiagnosticError,
    WorkspaceDiagnosticSource, evaluate,
};
use std::rc::Rc;

#[derive(Default)]
pub(in crate::workspace_owner) struct DiagnosticCache {
    documents: HashMap<PathBuf, CachedDocument>,
}

struct CachedDocument {
    text: String,
    context: Rc<DiagnosticContext>,
    diagnostics: Vec<MarkdownDiagnostic>,
    row_ids: Vec<uuid::Uuid>,
}

impl CachedDocument {
    fn new(
        text: String,
        context: Rc<DiagnosticContext>,
        diagnostics: Vec<MarkdownDiagnostic>,
    ) -> Self {
        let row_ids = diagnostics.iter().map(|_| uuid::Uuid::new_v4()).collect();
        Self {
            text,
            context,
            diagnostics,
            row_ids,
        }
    }
}

#[derive(PartialEq, Eq)]
struct DiagnosticContext {
    options: LintOptions,
    rule_severity: Value,
}

impl DiagnosticCache {
    pub(in crate::workspace_owner) fn remove(&mut self, path: &Path) {
        self.documents.remove(path);
    }

    pub(in crate::workspace_owner) fn for_path(&self, path: &Path) -> &[MarkdownDiagnostic] {
        self.documents
            .get(path)
            .map_or(&[], |entry| entry.diagnostics.as_slice())
    }

    pub(in crate::workspace_owner) fn row_id(
        &self,
        path: &Path,
        index: usize,
    ) -> Option<uuid::Uuid> {
        self.documents.get(path)?.row_ids.get(index).copied()
    }

    pub(in crate::workspace_owner) fn matches_text(&self, path: &Path, text: &str) -> bool {
        self.documents
            .get(path)
            .is_some_and(|entry| entry.text == text)
    }

    pub(super) fn refresh(
        &mut self,
        sources: Vec<WorkspaceDiagnosticSource>,
        options: &LintOptions,
        settings: &Value,
    ) -> Result<(), WorkspaceDiagnosticError> {
        let context = Rc::new(DiagnosticContext {
            options: options.clone(),
            rule_severity: settings["linter"]["rule_severity"].clone(),
        });
        let mut updated = Vec::new();
        for source in sources {
            if self.is_current(&source, &context) {
                continue;
            }
            let diagnostics = evaluate(&source, options, settings)?;
            updated.push((
                source.path,
                CachedDocument::new(source.text, Rc::clone(&context), diagnostics),
            ));
        }
        self.documents.extend(updated);
        Ok(())
    }

    fn is_current(&self, source: &WorkspaceDiagnosticSource, context: &DiagnosticContext) -> bool {
        self.documents
            .get(&source.path)
            .is_some_and(|cached| cached.text == source.text && cached.context.as_ref() == context)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use katana_markdown_linter::rules::markdown::DiagnosticSeverity;
    use serde_json::json;

    type TestResult = Result<(), Box<dyn std::error::Error>>;

    #[test]
    fn refresh_reuses_equal_input_and_rechecks_changed_settings_and_text() -> TestResult {
        let mut cache = DiagnosticCache::default();
        let path = Path::new("lint.md");
        let text = "# Title\n\nMissing final newline";
        let options = LintOptions::default();
        let warning = json!({"linter": {"rule_severity": {"MD047": "warning"}}});
        let error = json!({"linter": {"rule_severity": {"MD047": "error"}}});
        cache.refresh(source(path, text), &options, &warning)?;
        let original = Rc::clone(&cache.documents.get(path).ok_or("cached document")?.context);
        assert_eq!(md047(&cache, path), Some(DiagnosticSeverity::Warning));

        cache.refresh(source(path, text), &options, &warning)?;
        let reused = &cache.documents.get(path).ok_or("reused document")?.context;
        assert!(Rc::ptr_eq(&original, reused));

        cache.refresh(source(path, text), &options, &error)?;
        assert_eq!(md047(&cache, path), Some(DiagnosticSeverity::Error));

        cache.refresh(source(path, &format!("{text}\n")), &options, &error)?;
        assert_eq!(md047(&cache, path), None);
        Ok(())
    }

    fn source(path: &Path, text: &str) -> Vec<WorkspaceDiagnosticSource> {
        vec![WorkspaceDiagnosticSource {
            path: path.to_owned(),
            text: text.to_owned(),
        }]
    }

    fn md047(cache: &DiagnosticCache, path: &Path) -> Option<DiagnosticSeverity> {
        cache
            .for_path(path)
            .iter()
            .find(|diagnostic| diagnostic.rule_id == "MD047")
            .map(|diagnostic| diagnostic.severity)
    }
}
