use super::super::requirement_binding::RequirementBinding;
use super::handler_route::ActionSite;
use super::types::SourceActionFact;

const REQUIREMENT: &str = "document.dirty-refresh";
const UPDATE: &str = "UpdateBuffer";
const DOCUMENT: &str = "crates/katana-ui/src/app/document.rs";
const DOCUMENT_SHA: &str =
    "sha256:8893a8dec351261e5663e331b084808afe42c207f5d389326bba0e0022b8043f";
const SELECT_REFRESH: &str = "katana:crates/katana-ui/src/app/document.rs:70:38-70:85";
const SEARCH_GUARD_SOURCE_LINE: usize = 150;

const CONSTRUCTION: ActionSite = ActionSite {
    path: "crates/katana-ui/src/views/panels/editor/text_edit.rs",
    sha256: "sha256:e7de8b50b6026e9bd1b02018c95c7b2d5a42be0319f00c3b5d19b294e0b2bf71",
    span: "katana:crates/katana-ui/src/views/panels/editor/text_edit.rs:184:26-184:65",
};
const DISPATCH: ActionSite = ActionSite {
    path: "crates/katana-ui/src/app/action/dispatch.rs",
    sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
    span: "katana:crates/katana-ui/src/app/action/dispatch.rs:58:12-58:71",
};

const HANDLER: [((usize, usize), &str); 2] = [
    (
        (139, 148),
        "sha256:3594c4af85792b61e9e25141a19fd02ec51d9bb5551224b700d0bd7712050f7d",
    ),
    (
        (SEARCH_GUARD_SOURCE_LINE, 152),
        "sha256:a29e228a1e94a2f232ab4d4a65226af73bdc2446ff84e8219061c07206f9da80",
    ),
];

/* WHY: 本文入力は別ファイルのハンドラーへ届くため、固定した呼出元・配送先・分岐を揃えて照合する。 */
pub(super) fn accepts_handler(
    action: &str,
    construction: &SourceActionFact,
    dispatch: &SourceActionFact,
    binding: &RequirementBinding,
) -> bool {
    action == UPDATE
        && CONSTRUCTION.matches(construction)
        && DISPATCH.matches(dispatch)
        && binding.requirement_id == REQUIREMENT
        && binding.short_reference == DOCUMENT
        && binding.source_path == DOCUMENT
        && binding.source_sha256 == DOCUMENT_SHA
        /* WHY: 実T2を参照するため、走査順で変わるIDではなく固定原本の位置を照合する。 */
        && HANDLER.iter().any(|&(lines, excerpt)| {
            (binding.span_start_line, binding.span_end_line) == lines
                && binding.source_excerpt_sha256 == excerpt
        })
}

pub(super) fn accepts_requirement(
    action: &str,
    fact: &SourceActionFact,
    requirement: &str,
) -> bool {
    let selection_refresh = action == "RefreshDiagnostics"
        && fact.path == DOCUMENT
        && fact.sha256 == DOCUMENT_SHA
        && fact.span == SELECT_REFRESH;
    !selection_refresh || ![REQUIREMENT, "view.layout-persistence"].contains(&requirement)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fact(site: &ActionSite) -> SourceActionFact {
        SourceActionFact {
            path: site.path.into(),
            sha256: site.sha256.into(),
            span: site.span.into(),
        }
    }

    fn binding(((start, end), excerpt): ((usize, usize), &str), id: &str) -> RequirementBinding {
        RequirementBinding {
            requirement_id: REQUIREMENT.into(),
            short_reference: DOCUMENT.into(),
            source_path: DOCUMENT.into(),
            source_sha256: DOCUMENT_SHA.into(),
            branch_id: id.into(),
            span_start_line: start,
            span_end_line: end,
            source_excerpt_sha256: excerpt.into(),
        }
    }

    #[test]
    fn document_update_accepts_only_the_two_pinned_handler_outcomes() {
        let construction = fact(&CONSTRUCTION);
        let dispatch = fact(&DISPATCH);
        for branch in HANDLER {
            for id in [
                "branch:sha256:816fb5f6b7bb07c026fe392cb739d28ddce81e201e32441ca9c62ec8480e0db8",
                "branch:sha256:54ead82118867c9c98785b90af25502bdd5ac675024bdd4e48544e78e6b10e46",
            ] {
                let mut binding = binding(branch, id);
                assert!(accepts_handler(UPDATE, &construction, &dispatch, &binding));
                binding.source_excerpt_sha256.clear();
                assert!(!accepts_handler(UPDATE, &construction, &dispatch, &binding));
            }
        }
        assert!(!accepts_handler(
            UPDATE,
            &construction,
            &construction,
            &binding(HANDLER[0], "branch:current-parent"),
        ));
    }
}
