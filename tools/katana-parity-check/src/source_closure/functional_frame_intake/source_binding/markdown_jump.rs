use super::{
    Anchor, FIXED_KATANA_REVISION, FunctionalSourceBinding, SCHEMA, SdkSourceRoot, artifact_hashes,
};
use crate::source_closure::functional_frame_intake::validation::markdown_jump::{
    Case, EFFECT, STAGES,
};
use std::path::Path;

const PREVIEW_FALLBACK: &str = "workspace-markdown-jump-preview-fallback";
const MODE_PRESERVED: &str = "workspace-markdown-jump-mode-preserved";

const HANDLER: &str = "crates/katana-ui/src/app/action/process_document.rs";
const ANCHORS: &[Anchor] = &[
    Anchor {
        path: "crates/katana-ui/src/app_action_types.rs",
        start_line: 26,
        end_line: 30,
        marker: "SelectDocumentAndJump {",
    },
    Anchor {
        path: "crates/katana-ui/src/views/modals/search_tabs/md_tab.rs",
        start_line: 110,
        end_line: 116,
        marker: "AppAction::SelectDocumentAndJump",
    },
    Anchor {
        path: "crates/katana-ui/src/app/action/dispatch.rs",
        start_line: 36,
        end_line: 40,
        marker: "self.handle_action_select_and_jump(path, line)",
    },
    Anchor {
        path: HANDLER,
        start_line: 156,
        end_line: 158,
        marker: "self.state.layout.show_search_modal = false",
    },
    Anchor {
        path: HANDLER,
        start_line: 166,
        end_line: 166,
        marker: "self.state.scroll.scroll_to_line = Some(line)",
    },
];
const FALLBACK: Anchor = Anchor {
    path: HANDLER,
    start_line: 163,
    end_line: 165,
    marker: "self.state.set_active_view_mode(ViewMode::CodeOnly)",
};

pub(in crate::source_closure::functional_frame_intake) fn build(
    root: &Path,
    case: Case,
) -> Result<FunctionalSourceBinding, String> {
    let sdk = SdkSourceRoot::open_default()?;
    let mut source = ANCHORS
        .iter()
        .map(|anchor| anchor.read(&sdk))
        .collect::<Result<Vec<_>, _>>()?;
    let case = match case {
        Case::PreviewFallback => {
            source.push(FALLBACK.read(&sdk)?);
            PREVIEW_FALLBACK
        }
        Case::ModePreserved => MODE_PRESERVED,
    };
    Ok(FunctionalSourceBinding {
        schema: SCHEMA.into(),
        case: case.into(),
        katana_revision: FIXED_KATANA_REVISION.into(),
        source,
        artifacts: artifact_hashes(root, STAGES, &[EFFECT])?,
    })
}

pub(in crate::source_closure) fn matches_markdown_jump_binding(
    bytes: &[u8],
    planned: (&str, usize, usize, &str),
    requires_preview_fallback: bool,
) -> Result<bool, String> {
    let binding: FunctionalSourceBinding =
        serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    Ok(binding.schema == SCHEMA
        && binding.katana_revision == FIXED_KATANA_REVISION
        && (binding.case == PREVIEW_FALLBACK
            || !requires_preview_fallback && binding.case == MODE_PRESERVED)
        && binding
            .source
            .iter()
            .filter(|anchor| {
                (
                    anchor.path.as_str(),
                    anchor.start_line,
                    anchor.end_line,
                    anchor.source_sha256.as_str(),
                ) == planned
            })
            .count()
            == 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preview_branch_rejects_a_preserved_mode_even_with_the_same_anchor() -> Result<(), String> {
        let sdk = SdkSourceRoot::open_default()?;
        let mut binding = fallback_binding(&sdk)?;
        assert!(matches_case(&binding, true)?);
        binding.case = MODE_PRESERVED.into();
        assert!(!matches_case(&binding, true)?);
        assert!(matches_case(&binding, false)?);
        binding.source.push(FALLBACK.read(&sdk)?);
        assert!(!matches_case(&binding, false)?);
        Ok(())
    }

    fn fallback_binding(sdk: &SdkSourceRoot) -> Result<FunctionalSourceBinding, String> {
        Ok(FunctionalSourceBinding {
            schema: SCHEMA.into(),
            case: PREVIEW_FALLBACK.into(),
            katana_revision: FIXED_KATANA_REVISION.into(),
            source: vec![FALLBACK.read(sdk)?],
            artifacts: std::collections::BTreeMap::new(),
        })
    }

    fn matches_case(
        binding: &FunctionalSourceBinding,
        requires_fallback: bool,
    ) -> Result<bool, String> {
        let bytes = serde_json::to_vec(binding).map_err(|error| error.to_string())?;
        let source_sha = binding.source[0].source_sha256.as_str();
        matches_markdown_jump_binding(&bytes, (HANDLER, 163, 165, source_sha), requires_fallback)
    }
}
