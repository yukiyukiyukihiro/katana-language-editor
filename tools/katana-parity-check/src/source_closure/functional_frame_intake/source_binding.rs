#[path = "source_binding/artifact_hashes.rs"]
mod artifact_hashes;
use super::super::fingerprint::sha256_hex;
use super::super::fixed_reference::SdkSourceRoot;
use super::super::operational_input::FIXED_KATANA_REVISION;
use artifact_hashes::artifact_hashes;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::Path};

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct FunctionalSourceBinding {
    schema: String,
    case: String,
    katana_revision: String,
    source: Vec<SourceAnchor>,
    artifacts: BTreeMap<String, String>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SourceAnchor {
    pub(super) path: String,
    pub(super) start_line: usize,
    pub(super) end_line: usize,
    pub(super) source_sha256: String,
    pub(super) excerpt_sha256: String,
}

struct Anchor {
    path: &'static str,
    start_line: usize,
    end_line: usize,
    marker: &'static str,
}

const LIFECYCLE: &str = "crates/katana-ui/src/app/action/process_group_lifecycle.rs";
const SCHEMA: &str = "kle.functional-source-binding-diagnostic.v2";
pub(super) const EXPANSION_SKIP_CASE: &str = "tab-group-expand-preserve-active";
pub(super) const COLLAPSE_ACTIVE_CASE: &str = "tab-group-collapse-active-member";
pub(super) const CLEAR_ACTIVE_CASE: &str = "tab-group-collapse-clear-active";
pub(super) const PRESERVE_OUTSIDE_ACTIVE_CASE: &str = "tab-group-collapse-preserve-outside-active";
const EXPANSION_SKIP_ANCHOR: Anchor = Anchor {
    path: LIFECYCLE,
    start_line: 66,
    end_line: 68,
    marker: "if collapsed",
};
const PRESERVE_OUTSIDE_ACTIVE_ANCHOR: Anchor = Anchor {
    path: LIFECYCLE,
    start_line: 73,
    end_line: 80,
    marker: "if !group_members.contains(&path_str)",
};
const COLLAPSE_ACTIVE_FALLBACK_ANCHOR: Anchor = Anchor {
    path: LIFECYCLE,
    start_line: 81,
    end_line: 87,
    marker: "self.state.document.active_doc_idx = new_idx",
};
const HEADER_ANCHOR: Anchor = Anchor {
    path: "crates/katana-ui/src/views/top_bar/tab_bar/group_header.rs",
    start_line: 28,
    end_line: 30,
    marker: "AppAction::ToggleCollapseTabGroup",
};
const ANCHORS: &[Anchor] = &[
    HEADER_ANCHOR,
    Anchor {
        path: "crates/katana-ui/src/app/action/dispatch_tertiary.rs",
        start_line: 109,
        end_line: 111,
        marker: "self.handle_action_toggle_collapse_tab_group(group_id)",
    },
    Anchor {
        path: LIFECYCLE,
        start_line: 61,
        end_line: 69,
        marker: "g.collapsed = !g.collapsed",
    },
];

mod active_case;
mod bulk_close;
pub(super) use bulk_close::build as build_bulk_close_anchors;
mod markdown_jump;
pub(super) use markdown_jump::build as build_markdown_jump;
pub(in crate::source_closure) use markdown_jump::matches_markdown_jump_binding;
mod reorder;
pub(super) use reorder::build as build_tab_reorder;
pub(in crate::source_closure) use reorder::{
    matches_tab_position_binding, matches_tab_reorder_binding, matches_tab_ungroup_binding,
};
mod text_commit;
pub(in crate::source_closure) use active_case::matches_active_collapse_binding;
pub(super) use text_commit::build as build_text_commit;
pub(in crate::source_closure) use text_commit::matches_text_commit_binding;

fn case_anchors(case: &str) -> Result<&'static [Anchor], String> {
    match case {
        EXPANSION_SKIP_CASE => Ok(&[EXPANSION_SKIP_ANCHOR]),
        COLLAPSE_ACTIVE_CASE | CLEAR_ACTIVE_CASE => Ok(&[COLLAPSE_ACTIVE_FALLBACK_ANCHOR]),
        PRESERVE_OUTSIDE_ACTIVE_CASE => Ok(&[PRESERVE_OUTSIDE_ACTIVE_ANCHOR]),
        _ => Err(format!("unknown functional source binding case: {case}")),
    }
}

impl FunctionalSourceBinding {
    pub(super) fn build<'a>(
        root: &Path,
        stages: impl IntoIterator<Item = &'a str>,
        case: &str,
    ) -> Result<Self, String> {
        let sdk = SdkSourceRoot::open_default()?;
        let case_anchors = case_anchors(case)?;
        super::super::requirement_diagnostic::toggle_collapse::verify_sdk_route(&sdk)?;
        let mut source = ANCHORS
            .iter()
            .map(|anchor| anchor.read(&sdk))
            .collect::<Result<Vec<_>, _>>()?;
        for anchor in case_anchors {
            source.push(anchor.read(&sdk)?);
        }
        Ok(Self {
            schema: SCHEMA.into(),
            case: case.into(),
            katana_revision: FIXED_KATANA_REVISION.into(),
            source,
            artifacts: artifact_hashes(
                root,
                stages,
                &[
                    "workspace-before.json",
                    "workspace-after.json",
                    "workspace-effect.json",
                ],
            )?,
        })
    }

    #[cfg(test)]
    fn verify_expected_fixed_source_anchor(&self, expected: &SourceAnchor) -> Result<(), String> {
        match self
            .source
            .iter()
            .filter(|actual| *actual == expected)
            .count()
        {
            1 => Ok(()),
            0 => Err("expected fixed source anchor does not match binding".into()),
            _ => Err("expected fixed source anchor is not unique in binding".into()),
        }
    }
}

impl Anchor {
    fn read(&self, sdk: &SdkSourceRoot) -> Result<SourceAnchor, String> {
        let bytes = sdk.read(self.path)?;
        let text = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
        let excerpt = text
            .split_inclusive('\n')
            .collect::<Vec<_>>()
            .get(self.start_line - 1..self.end_line)
            .ok_or_else(|| format!("fixed functional route span missing: {}", self.path))?
            .concat();
        if !excerpt.contains(self.marker) {
            return Err(format!(
                "fixed functional route marker missing: {}",
                self.path
            ));
        }
        Ok(SourceAnchor {
            path: self.path.into(),
            start_line: self.start_line,
            end_line: self.end_line,
            source_sha256: sha256_hex(&bytes),
            excerpt_sha256: sha256_hex(excerpt.as_bytes()),
        })
    }
}

#[cfg(test)]
#[path = "source_binding/tests.rs"]
mod tests;
