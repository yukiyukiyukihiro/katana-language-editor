use super::types::{WorkspaceContentMatch, WorkspaceContentOptions};
use crate::search::SearchError;
use regex::Regex;

/// A compiled query reusable across workspace documents.
#[derive(Debug, Clone)]
pub struct WorkspaceContentQuery {
    matcher: Option<Regex>,
    suppress_allow_noise: bool,
}

impl WorkspaceContentQuery {
    pub fn compile(query: &str, options: WorkspaceContentOptions) -> Result<Self, SearchError> {
        let matcher = crate::search::raw_regex::compile_raw_regex(
            query,
            options.case_sensitive,
            options.whole_word,
            options.regex,
        )?;
        if matcher.is_none() {
            return Ok(Self {
                matcher,
                suppress_allow_noise: false,
            });
        }

        Ok(Self {
            matcher,
            suppress_allow_noise: !query.to_lowercase().contains("allow"),
        })
    }

    pub fn search_text(&self, text: &str, remaining_limit: usize) -> Vec<WorkspaceContentMatch> {
        let Some(matcher) = &self.matcher else {
            return Vec::new();
        };
        if remaining_limit == 0 {
            return Vec::new();
        }

        let mut matches = Vec::new();
        for (line_index, snippet) in text.lines().enumerate() {
            if self.suppress_allow_noise && snippet.contains("#[allow(") {
                continue;
            }
            for found in matcher.find_iter(snippet) {
                matches.push(WorkspaceContentMatch {
                    line_index,
                    byte_range: found.start()..found.end(),
                    snippet: snippet.to_owned(),
                });
                if matches.len() == remaining_limit {
                    return matches;
                }
            }
        }
        matches
    }
}
