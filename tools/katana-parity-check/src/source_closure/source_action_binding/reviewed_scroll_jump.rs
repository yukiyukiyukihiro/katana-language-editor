use super::super::requirement_binding::RequirementBinding;
use super::handler_route::{ActionSite, HandlerBranches};
use super::types::SourceActionFact;

const ACTION: &str = "SelectDocumentAndJump";
const ORIGINS: &[ActionSite] = &[
    ActionSite {
        path: "crates/katana-ui/src/views/modals/search_tabs/md_tab.rs",
        sha256: "sha256:3c54db203c0c44bf65d228623859afcda56eb8dca4ee548ae81a1821f0362d27",
        span: "katana:crates/katana-ui/src/views/modals/search_tabs/md_tab.rs:111:42-115:33",
    },
    ActionSite {
        path: "crates/katana-ui/src/views/panels/problems/diagnostics_renderer.rs",
        sha256: "sha256:d8dea7e8a969a49e1a2704504187f62212d7fde3d414861df3ef75bade9a41e3",
        span: "katana:crates/katana-ui/src/views/panels/problems/diagnostics_renderer.rs:137:30-141:17",
    },
    ActionSite {
        path: "crates/katana-ui/src/views/modals/command_palette_results.rs",
        sha256: "sha256:a09a4e6ece7df74e53386b12e128088bcbf7f0061909d39b359e9fa109505868",
        span: "katana:crates/katana-ui/src/views/modals/command_palette_results.rs:117:22-121:13",
    },
];
const DISPATCH: ActionSite = ActionSite {
    path: "crates/katana-ui/src/app/action/dispatch.rs",
    sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
    span: "katana:crates/katana-ui/src/app/action/dispatch.rs:36:12-40:64",
};
const HANDLER: HandlerBranches = HandlerBranches {
    requirement: "scroll.search-and-jump",
    path: "crates/katana-ui/src/app/action/process_document.rs",
    sha256: "sha256:db321433bc6083cf1040223c88fccf2d9b0460e1b522189ca3418bf5266ea408",
    branches: &[
        (
            "branch:sha256:2b7e116d42683ab6d8af8698fc40ecba1c7fda3e762e876771b7d756756c5b1b",
            (156, 158),
            "sha256:46342a00db5284c59b4d1efbd859350fb79f63f7a27da3449795859e183c0c16",
        ),
        (
            "branch:sha256:4dc4f408d8fff5cc26ef919d597a80bb366e697a03c36447c40a3cb65359d3c5",
            (163, 165),
            "sha256:5a4be0d37a39ebf4ef13c6ea56645e7a83daa133ef8cee9caff9b51af1618824",
        ),
    ],
};

/* WHY: 同じジャンプ命令の固定配送先だけが、検索の閉鎖とプレビューからの切替を行う。 */
pub(super) fn accepts_handler(
    action: &str,
    construction: &SourceActionFact,
    dispatch: &SourceActionFact,
    binding: &RequirementBinding,
) -> bool {
    action == ACTION
        && ORIGINS.iter().any(|origin| origin.matches(construction))
        && DISPATCH.matches(dispatch)
        && HANDLER.matches(binding)
}

#[cfg(test)]
mod tests {
    use super::super::handler_route::HandlerBranch;
    use super::*;

    fn fact(site: &ActionSite) -> SourceActionFact {
        SourceActionFact {
            path: site.path.into(),
            sha256: site.sha256.into(),
            span: site.span.into(),
        }
    }

    fn binding((id, (start, end), excerpt): HandlerBranch) -> RequirementBinding {
        RequirementBinding {
            requirement_id: HANDLER.requirement.into(),
            short_reference: HANDLER.path.into(),
            source_path: HANDLER.path.into(),
            source_sha256: HANDLER.sha256.into(),
            branch_id: id.into(),
            span_start_line: start,
            span_end_line: end,
            source_excerpt_sha256: excerpt.into(),
        }
    }

    #[test]
    fn each_jump_origin_reaches_only_the_pinned_handler_outcomes() {
        let dispatch = fact(&DISPATCH);
        for &branch in HANDLER.branches {
            let mut binding = binding(branch);
            for origin in ORIGINS {
                let mut construction = fact(origin);
                assert!(accepts_handler(ACTION, &construction, &dispatch, &binding));
                construction.sha256.clear();
                assert!(!accepts_handler(ACTION, &construction, &dispatch, &binding));
            }
            let construction = fact(&ORIGINS[0]);
            assert!(!accepts_handler(
                "SelectDocument",
                &construction,
                &dispatch,
                &binding
            ));
            assert!(!accepts_handler(
                ACTION,
                &construction,
                &construction,
                &binding
            ));
            binding.span_end_line = binding.span_start_line;
            assert!(!accepts_handler(ACTION, &construction, &dispatch, &binding));
        }
    }
}
