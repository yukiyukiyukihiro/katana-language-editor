use crate::source_closure::functional_frame_intake::matches_markdown_jump_binding;

use super::super::HostEffectStage;

struct JumpBranch {
    candidate: &'static str,
    branch: &'static str,
    source_excerpt: &'static str,
    requires_preview_fallback: bool,
}

const BRANCHES: &[JumpBranch] = &[
    JumpBranch {
        candidate: "sha256:d606de00387646210feed088479519f9a526f9f590dcd6e4bd81d59b15a8757b",
        branch: "branch:sha256:2b7e116d42683ab6d8af8698fc40ecba1c7fda3e762e876771b7d756756c5b1b",
        source_excerpt: "sha256:46342a00db5284c59b4d1efbd859350fb79f63f7a27da3449795859e183c0c16",
        requires_preview_fallback: false,
    },
    JumpBranch {
        candidate: "sha256:77431c2e802bd84566b7814d649c7a8d713f13f49d7ae2a6e650ffc643ebe125",
        branch: "branch:sha256:4dc4f408d8fff5cc26ef919d597a80bb366e697a03c36447c40a3cb65359d3c5",
        source_excerpt: "sha256:5a4be0d37a39ebf4ef13c6ea56645e7a83daa133ef8cee9caff9b51af1618824",
        requires_preview_fallback: true,
    },
];

pub(super) fn validate(stage: &HostEffectStage, binding: &[u8]) -> Result<(), String> {
    let branch = BRANCHES
        .iter()
        .find(|branch| branch.candidate == stage.source_candidate_fingerprint)
        .ok_or("unsupported host effect binding: not a reviewed Markdown result jump")?;
    let anchor = &stage.requirement_binding;
    if stage.effect_kind != "in_process_host_effect"
        || stage.source_branch_ids != [branch.branch]
        || stage.action_origin_ids != ["katana:AppAction::SelectDocumentAndJump"]
        || anchor.source_excerpt_sha256 != branch.source_excerpt
        || !matches_markdown_jump_binding(
            binding,
            (
                &anchor.source_path,
                anchor.span_start_line,
                anchor.span_end_line,
                &anchor.source_sha256,
            ),
            branch.requires_preview_fallback,
        )?
    {
        return Err(
            "unsupported host effect binding: Markdown jump branch or observed transition differs"
                .into(),
        );
    }
    Ok(())
}
