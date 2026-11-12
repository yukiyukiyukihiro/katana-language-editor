use crate::source_closure::functional_frame_intake::matches_tab_reorder_binding;

use super::super::HostEffectStage;

const CANDIDATE: &str = "sha256:a474b00d60bccfd2bc372da3f4566eba0d1fa11c63cf4a385392bc47ee85072a";
const BRANCH: &str =
    "branch:sha256:03ff757b3af3917cd137ece06274f653c88fec28510bddc8c03a101c6d4e8e0a";

const CATALOG_EXCERPT: &str =
    "sha256:e5f9a2bf907abf208a541fd9d89e2399f219e4bad4cf04ea8087aa6961361eeb";

pub(super) fn validate(stage: &HostEffectStage, binding: &[u8]) -> Result<(), String> {
    let anchor = &stage.requirement_binding;
    if stage.effect_kind != "in_process_host_effect"
        || stage.source_candidate_fingerprint != CANDIDATE
        || stage.source_branch_ids != [BRANCH]
        || anchor.source_excerpt_sha256 != CATALOG_EXCERPT
        || stage.action_origin_ids != ["katana:AppAction::ReorderDocument"]
        || !matches_tab_reorder_binding(
            binding,
            (
                &anchor.source_path,
                anchor.span_start_line,
                anchor.span_end_line,
                &anchor.source_sha256,
            ),
        )?
    {
        return Err("unsupported host effect binding: tab reorder differs from the reviewed same-position group transfer".into());
    }
    Ok(())
}
