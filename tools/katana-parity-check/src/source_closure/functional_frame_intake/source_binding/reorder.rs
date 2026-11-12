use super::{
    Anchor, FIXED_KATANA_REVISION, FunctionalSourceBinding, SCHEMA, SdkSourceRoot, artifact_hashes,
};
use crate::source_closure::{
    functional_frame_intake::validation::reorder::{EFFECT, STAGES},
    requirement_diagnostic::SAME_SLOT_TRANSFER_START,
};
use std::path::Path;

const CASE: &str = "tab-drag-same-position-group-transfer";
const DECISION: &str = "crates/katana-ui/src/views/top_bar/tab_bar/drag.rs";
const ANCHORS: &[Anchor] = &[
    Anchor {
        path: DECISION,
        start_line: SAME_SLOT_TRANSFER_START,
        end_line: 86,
        marker: "Some(AppAction::ReorderDocument",
    },
    Anchor {
        path: "crates/katana-ui/src/app/action/dispatch_secondary.rs",
        start_line: 35,
        end_line: 39,
        marker: "self.handle_action_reorder_document(from, to, new_group_id)",
    },
    Anchor {
        path: "crates/katana-ui/src/app/action/process_reorder.rs",
        start_line: 74,
        end_line: 95,
        marker: "g.members.push(doc_str)",
    },
];
const EXTRA: &[&str] = &["workspace-before.json", "workspace-after.json", EFFECT];

pub(in crate::source_closure::functional_frame_intake) fn build(
    root: &Path,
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
        artifacts: artifact_hashes(root, STAGES, EXTRA)?,
    })
}

pub(in crate::source_closure) fn matches_tab_reorder_binding(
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
                anchor.path == DECISION
                    && (
                        anchor.path.as_str(),
                        anchor.start_line,
                        anchor.end_line,
                        anchor.source_sha256.as_str(),
                    ) == planned
            })
            .count()
            == 1)
}
