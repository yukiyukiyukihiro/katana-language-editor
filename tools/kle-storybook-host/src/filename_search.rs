//! 固定filename modalの入力世代と結果cacheを保持する、I/Oなしのhost。

mod collect;
mod model;

pub use model::{FilenameEntry, FilenameSearchInput, FilenameSearchOutcome, FilenameWorkspace};

use katana_language_editor::search::filename::{
    FilenameOptions, FilenamePatternIssue, FilenameQuery as CoreFilenameQuery,
};
use std::path::PathBuf;

/// Filter入力前のcompiled plan。更新時に消費し、filterを再parseしない。
#[derive(Debug)]
pub struct FilenameFilterSnapshot {
    plan: CoreFilenameQuery,
}

impl FilenameFilterSnapshot {
    pub fn compile(include_before: &str, exclude_before: &str) -> Self {
        Self {
            plan: CoreFilenameQuery::compile(
                "",
                include_before,
                exclude_before,
                FilenameOptions::new(),
            ),
        }
    }

    pub fn include_issues(&self) -> &[FilenamePatternIssue] {
        self.plan.include_issues()
    }

    pub fn exclude_issues(&self) -> &[FilenamePatternIssue] {
        self.plan.exclude_issues()
    }
}

#[derive(Debug, PartialEq, Eq)]
struct CacheKey {
    query: String,
    options: FilenameOptions,
    include: String,
    exclude: String,
    root: Option<PathBuf>,
}

impl From<&FilenameSearchInput<'_>> for CacheKey {
    fn from(input: &FilenameSearchInput<'_>) -> Self {
        Self {
            query: input.query.to_owned(),
            options: input.options,
            include: input.include.to_owned(),
            exclude: input.exclude.to_owned(),
            root: input.workspace.map(|workspace| workspace.root.clone()),
        }
    }
}

/// 結果とkeyはhostだけが更新し、呼出元には読み取り専用で公開する。
#[derive(Debug)]
pub struct FilenameSearchState {
    results: Vec<PathBuf>,
    key: Option<CacheKey>,
    plan: CoreFilenameQuery,
}

impl Default for FilenameSearchState {
    fn default() -> Self {
        Self {
            results: Vec::new(),
            key: None,
            plan: CoreFilenameQuery::compile("", "", "", FilenameOptions::new()),
        }
    }
}

impl FilenameSearchState {
    pub fn results(&self) -> &[PathBuf] {
        &self.results
    }

    /// Query errorとfilter issueを元の型のまま参照できる。
    pub fn plan(&self) -> &CoreFilenameQuery {
        &self.plan
    }

    /// 外側のworkspace切替で明示的に破棄する結果とcacheだけを消す。
    pub fn clear_workspace_results(&mut self) {
        self.key = None;
        self.results.clear();
    }

    pub fn update(
        &mut self,
        snapshot: FilenameFilterSnapshot,
        input: FilenameSearchInput<'_>,
    ) -> FilenameSearchOutcome {
        /* WHY: 同一keyでも診断は今回の入力前filterから更新する必要がある。 */
        self.plan = snapshot.plan.with_query(input.query, input.options);
        let key = CacheKey::from(&input);
        if self.key.as_ref() == Some(&key) {
            return FilenameSearchOutcome::Unchanged;
        }
        self.key = Some(key);
        if input.query.is_empty()
            && !self.plan.has_include_patterns()
            && !self.plan.has_exclude_patterns()
        {
            self.results.clear();
            return FilenameSearchOutcome::Cleared;
        }
        let Some(workspace) = input.workspace else {
            return FilenameSearchOutcome::RetainedWithoutWorkspace;
        };
        self.results = collect::matches(workspace, &self.plan);
        FilenameSearchOutcome::Recomputed
    }
}

#[cfg(test)]
mod tests;
