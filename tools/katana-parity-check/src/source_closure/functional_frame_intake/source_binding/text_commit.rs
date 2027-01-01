use super::{
    Anchor, FIXED_KATANA_REVISION, FunctionalSourceBinding, SCHEMA, SdkSourceRoot, artifact_hashes,
};

pub(super) const CASE: &str = "text-editable-synthetic-ime-commit";
const EDITOR: &str = "crates/katana-ui/src/views/panels/editor/text_edit.rs";
const ANCHORS: &[Anchor] = &[
    Anchor {
        path: "crates/katana-ui/src/app_action_types.rs",
        start_line: 40,
        end_line: 40,
        marker: "UpdateBuffer(String)",
    },
    Anchor {
        path: EDITOR,
        start_line: 178,
        end_line: 185,
        marker: "AppAction::UpdateBuffer(buffer.clone())",
    },
    Anchor {
        path: EDITOR,
        start_line: 183,
        end_line: 185,
        marker: "else if text_changed",
    },
    Anchor {
        path: "crates/katana-ui/src/app/action/dispatch.rs",
        start_line: 58,
        end_line: 58,
        marker: "AppAction::UpdateBuffer(c) => self.handle_update_buffer(c)",
    },
    Anchor {
        path: "crates/katana-ui/src/app/document.rs",
        start_line: 126,
        end_line: 135,
        marker: "doc.update_buffer(content.clone())",
    },
];

pub(in crate::source_closure::functional_frame_intake) fn build<'a>(
    root: &std::path::Path,
    stages: impl IntoIterator<Item = &'a str>,
) -> Result<FunctionalSourceBinding, String> {
    let sdk = SdkSourceRoot::open_default()?;
    let source = ANCHORS
        .iter()
        .map(|anchor| anchor.read(&sdk))
        .collect::<Result<_, _>>()?;
    Ok(FunctionalSourceBinding {
        schema: SCHEMA.into(),
        case: CASE.into(),
        katana_revision: FIXED_KATANA_REVISION.into(),
        source,
        artifacts: artifact_hashes(root, stages, &[])?,
    })
}

pub(in crate::source_closure) fn matches_text_commit_binding(
    bytes: &[u8],
    planned: (&str, usize, usize, &str),
) -> Result<bool, String> {
    let binding: FunctionalSourceBinding =
        serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    Ok(binding.schema == SCHEMA
        && binding.case == CASE
        && binding.katana_revision == FIXED_KATANA_REVISION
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
