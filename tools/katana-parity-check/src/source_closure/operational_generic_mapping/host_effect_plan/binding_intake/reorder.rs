use crate::source_closure::functional_frame_intake::{
    matches_tab_reorder_binding, matches_tab_ungroup_binding,
};

use super::super::HostEffectStage;

const TRANSFER_CANDIDATE: &str =
    "sha256:a474b00d60bccfd2bc372da3f4566eba0d1fa11c63cf4a385392bc47ee85072a";
const TRANSFER_BRANCH: &str =
    "branch:sha256:03ff757b3af3917cd137ece06274f653c88fec28510bddc8c03a101c6d4e8e0a";
const UNGROUP_CANDIDATE: &str =
    "sha256:26f00c76edcbddb9d0ea18e78729cd20b004147c5fe63ba3d62538e6858b17fb";
const UNGROUP_BRANCH: &str =
    "branch:sha256:1b47750930da5b83b9944a0124376ed24d18ad323b71cb24f290d4afb9731fbb";
const DRAG_SOURCE: &str = "crates/katana-ui/src/views/top_bar/tab_bar/drag.rs";
const DRAG_SHA256: &str = "sha256:cc6b599ffe444248d2d615d58371a5771192d9687ecaf7b6a3943328d26df8f3";
const UNGROUP_CONSTRUCTION: &str =
    "katana:crates/katana-ui/src/views/top_bar/tab_bar/drag.rs:96:25-100:21";

const CATALOG_EXCERPT: &str =
    "sha256:e5f9a2bf907abf208a541fd9d89e2399f219e4bad4cf04ea8087aa6961361eeb";

pub(super) fn validate(stage: &HostEffectStage, binding: &[u8]) -> Result<(), String> {
    const MISMATCH: &str = "unsupported host effect binding: tab reorder differs from the reviewed same-position route";
    let anchor = &stage.requirement_binding;
    if stage.effect_kind != "in_process_host_effect"
        || anchor.source_excerpt_sha256 != CATALOG_EXCERPT
        || stage.action_origin_ids != ["katana:AppAction::ReorderDocument"]
    {
        return Err(MISMATCH.into());
    }
    let planned = (
        anchor.source_path.as_str(),
        anchor.span_start_line,
        anchor.span_end_line,
        anchor.source_sha256.as_str(),
    );
    let matches = match stage.source_candidate_fingerprint.as_str() {
        TRANSFER_CANDIDATE if stage.source_branch_ids == [TRANSFER_BRANCH] => {
            matches_tab_reorder_binding(binding, planned)?
        }
        UNGROUP_CANDIDATE if matches_ungroup_stage(stage) => {
            matches_tab_ungroup_binding(binding, planned)?
        }
        _ => false,
    };
    if !matches {
        return Err(MISMATCH.into());
    }
    Ok(())
}

fn matches_ungroup_stage(stage: &HostEffectStage) -> bool {
    let construction = &stage.source_action_route.construction;
    stage.source_branch_ids == [UNGROUP_BRANCH]
        && stage.requirement_binding.source_sha256 == DRAG_SHA256
        && construction.path == DRAG_SOURCE
        && construction.sha256 == DRAG_SHA256
        && construction.span == UNGROUP_CONSTRUCTION
}

#[cfg(test)]
#[path = "reorder_tests.rs"]
mod tests;
