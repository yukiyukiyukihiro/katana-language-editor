use super::super::consumer_artifact_intake::files::safe_file;
use super::super::fingerprint::sha256_hex;
use super::super::fixed_reference::SdkSourceRoot;
use super::super::operational_input::FIXED_KATANA_REVISION;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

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
            artifacts: artifact_hashes(root, stages, WORKSPACE_ARTIFACTS)?,
        })
    }

    #[cfg(test)]
    fn verify_expected_fixed_source_anchor(&self, expected: &SourceAnchor) -> Result<(), String> {
        let matches = self
            .source
            .iter()
            .filter(|actual| *actual == expected)
            .count();
        match matches {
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
        let lines = text.split_inclusive('\n').collect::<Vec<_>>();
        let excerpt = lines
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

const WORKSPACE_ARTIFACTS: &[&str] = &[
    "workspace-before.json",
    "workspace-after.json",
    "workspace-effect.json",
];

fn artifact_hashes<'a>(
    root: &Path,
    stages: impl IntoIterator<Item = &'a str>,
    extra: &[&str],
) -> Result<BTreeMap<String, String>, String> {
    let mut paths = std::iter::once("functional-stage-index.json")
        .chain(extra.iter().copied())
        .map(str::to_owned)
        .collect::<Vec<_>>();
    for stage in stages {
        for suffix in ["manifest.json", "forwarding.json", "png"] {
            paths.push(format!("{stage}.{suffix}"));
        }
    }
    paths
        .into_iter()
        .map(|name| {
            let path = safe_file(root, &name, "functional source binding input")?;
            let bytes = fs::read(path).map_err(|error| error.to_string())?;
            Ok((name, sha256_hex(&bytes)))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{
        CLEAR_ACTIVE_CASE, COLLAPSE_ACTIVE_CASE, EXPANSION_SKIP_CASE, FIXED_KATANA_REVISION,
        FunctionalSourceBinding, HEADER_ANCHOR, LIFECYCLE, PRESERVE_OUTSIDE_ACTIVE_CASE,
        SourceAnchor, case_anchors, matches_active_collapse_binding,
    };
    use std::collections::BTreeMap;

    fn anchor() -> SourceAnchor {
        SourceAnchor {
            path: "fixed/source.rs".into(),
            start_line: 12,
            end_line: 18,
            source_sha256: "sha256:file".into(),
            excerpt_sha256: "sha256:excerpt".into(),
        }
    }

    fn binding(source: Vec<SourceAnchor>) -> FunctionalSourceBinding {
        FunctionalSourceBinding {
            schema: "kle.functional-source-binding-diagnostic.v2".into(),
            case: "case".into(),
            katana_revision: "revision".into(),
            source,
            artifacts: BTreeMap::new(),
        }
    }

    fn collapse_route_diagnostic() -> FunctionalSourceBinding {
        let mut continuation = anchor();
        continuation.path = LIFECYCLE.into();
        continuation.start_line = 81;
        continuation.end_line = 87;
        let mut header = anchor();
        header.path = HEADER_ANCHOR.path.into();
        header.start_line = HEADER_ANCHOR.start_line;
        header.end_line = HEADER_ANCHOR.end_line;
        let mut diagnostic = binding(vec![header, continuation]);
        diagnostic.case = COLLAPSE_ACTIVE_CASE.into();
        diagnostic.katana_revision = FIXED_KATANA_REVISION.into();
        diagnostic
    }

    #[test]
    fn collapse_route_requires_exact_header_and_separate_continuation() -> Result<(), String> {
        let plan = (
            HEADER_ANCHOR.path,
            HEADER_ANCHOR.start_line,
            HEADER_ANCHOR.end_line,
            "sha256:file",
        );
        let mut diagnostic = collapse_route_diagnostic();
        let bytes = |data: &FunctionalSourceBinding| {
            serde_json::to_vec(data).map_err(|error| error.to_string())
        };
        assert!(matches_active_collapse_binding(&bytes(&diagnostic)?, plan)?);
        let wrong_range = (LIFECYCLE, 81, 87, "sha256:file");
        assert!(!matches_active_collapse_binding(
            &bytes(&diagnostic)?,
            wrong_range
        )?);
        diagnostic.case = CLEAR_ACTIVE_CASE.into();
        assert!(!matches_active_collapse_binding(
            &bytes(&diagnostic)?,
            plan
        )?);
        diagnostic.case = COLLAPSE_ACTIVE_CASE.into();
        diagnostic.source.pop();
        assert!(!matches_active_collapse_binding(
            &bytes(&diagnostic)?,
            plan
        )?);
        Ok(())
    }

    #[test]
    fn accepts_one_exact_fixed_source_anchor_match() {
        let expected = anchor();
        assert!(
            binding(vec![expected])
                .verify_expected_fixed_source_anchor(&anchor())
                .is_ok()
        );
    }

    #[test]
    fn rejects_any_fixed_source_anchor_field_mismatch() {
        for mutate in [
            |value: &mut SourceAnchor| value.path = "other/source.rs".into(),
            |value: &mut SourceAnchor| value.start_line += 1,
            |value: &mut SourceAnchor| value.end_line += 1,
            |value: &mut SourceAnchor| value.source_sha256 = "sha256:other-file".into(),
            |value: &mut SourceAnchor| value.excerpt_sha256 = "sha256:other-excerpt".into(),
        ] {
            let mut expected = anchor();
            mutate(&mut expected);
            assert!(
                binding(vec![anchor()])
                    .verify_expected_fixed_source_anchor(&expected)
                    .is_err()
            );
        }
    }

    #[test]
    fn rejects_duplicate_fixed_source_anchor_matches() {
        let expected = anchor();
        assert_eq!(
            binding(vec![anchor(), anchor()]).verify_expected_fixed_source_anchor(&expected),
            Err("expected fixed source anchor is not unique in binding".into())
        );
    }

    #[test]
    fn binds_expansion_skip_separately_from_collapsed_active_fallback() -> Result<(), String> {
        let expansion = case_anchors(EXPANSION_SKIP_CASE)?;
        let fallback = case_anchors(COLLAPSE_ACTIVE_CASE)?;
        let clear = case_anchors(CLEAR_ACTIVE_CASE)?;
        let outside = case_anchors(PRESERVE_OUTSIDE_ACTIVE_CASE)?;

        assert_eq!((expansion[0].start_line, expansion[0].end_line), (66, 68));
        assert_eq!((fallback[0].start_line, fallback[0].end_line), (81, 87));
        assert_eq!(outside[0].path, LIFECYCLE);
        assert_eq!((outside[0].start_line, outside[0].end_line), (73, 80));
        assert_eq!(outside[0].marker, "if !group_members.contains(&path_str)");
        assert_ne!(expansion[0].marker, fallback[0].marker);
        assert_eq!(fallback[0].start_line, clear[0].start_line);
        assert_eq!(fallback[0].end_line, clear[0].end_line);
        assert_eq!(fallback[0].marker, clear[0].marker);
        Ok(())
    }

    #[test]
    fn rejects_unknown_case_without_an_empty_binding() {
        assert!(matches!(
            case_anchors("unknown-case"),
            Err(error) if error == "unknown functional source binding case: unknown-case"
        ));
    }
}
