use serde::Serialize;

use super::{REQUIREMENT, StructuredLeafCandidate, source};
use crate::source_closure::source_action_binding::SourceActionFact;

const ACTION: &str = "IngestClipboardImage";
const IMAGE_BRANCH_LINE: usize = 176;
const IMAGE_DISPATCH_LINE: usize = 60;
const DISPATCH_PATH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const DISPATCH_SHA: &str =
    "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315";
const FIRST_IMAGE: &str =
    "katana:crates/katana-ui/src/views/panels/editor/text_edit.rs:177:26-177:57";
const SECOND_IMAGE: &str =
    "katana:crates/katana-ui/src/views/panels/editor/text_edit.rs:182:26-182:57";

const REVIEWED: &[(&str, &str, &str)] = &[
    (
        "sha256:2f1dc11c7de930aef03e48a7b432951f2529d53dd287dbf4313a113f37bbf55c",
        SECOND_IMAGE,
        "post_edit_image_request",
    ),
    (
        "sha256:6ae68ff84e57c0045aa2dbe842a75cf1a817ba0b2b4e4a703b7c12ec9fe6f876",
        SECOND_IMAGE,
        "post_edit_image_request",
    ),
    (
        "sha256:b8d8e3027da9a1bce6637731d5ae8822d0f987b2e1c056567e16ce2d016e7850",
        FIRST_IMAGE,
        "intercepted_image_paste",
    ),
];

#[derive(Serialize)]
pub(super) struct ReviewedImageRoute {
    source_candidate_fingerprint: String,
    construction: SourceActionFact,
    dispatch: SourceActionFact,
    image_route: &'static str,
}

pub(super) fn inspect(
    candidates: &[StructuredLeafCandidate],
    sources: &[(&str, &str, &str)],
) -> Result<Vec<ReviewedImageRoute>, String> {
    let editor = source::fixed_source(sources, source::EDITOR_PATH, source::EDITOR_SHA)?;
    let dispatch = source::fixed_source(sources, DISPATCH_PATH, DISPATCH_SHA)?;
    verify_dispatch_and_precedence(editor, dispatch)?;
    let routes = candidates
        .iter()
        .filter(|candidate| {
            candidate.requirement_binding.requirement_id == REQUIREMENT
                && candidate.route.action_variant == ACTION
        })
        .map(review)
        .collect::<Result<Vec<_>, _>>()?;
    if routes.len() != REVIEWED.len()
        || REVIEWED.iter().any(|(fingerprint, _, _)| {
            routes
                .iter()
                .filter(|route| route.source_candidate_fingerprint == *fingerprint)
                .count()
                != 1
        })
    {
        return Err("reviewed text edit clipboard route population differs".into());
    }
    Ok(routes)
}

fn review(candidate: &StructuredLeafCandidate) -> Result<ReviewedImageRoute, String> {
    let (_, span, image_route) = REVIEWED
        .iter()
        .find(|(fingerprint, _, _)| *fingerprint == candidate.identity_fingerprint)
        .ok_or("unreviewed text edit clipboard route")?;
    let route = &candidate.route;
    if !matches_fact(
        &route.construction,
        source::EDITOR_PATH,
        source::EDITOR_SHA,
        span,
    ) || !matches_fact(
        &route.dispatch,
        DISPATCH_PATH,
        DISPATCH_SHA,
        "katana:crates/katana-ui/src/app/action/dispatch_secondary.rs:60:12-60:91",
    ) {
        return Err("reviewed text edit clipboard route source differs".into());
    }
    Ok(ReviewedImageRoute {
        source_candidate_fingerprint: candidate.identity_fingerprint.clone(),
        construction: route.construction.clone(),
        dispatch: route.dispatch.clone(),
        image_route,
    })
}

fn matches_fact(fact: &SourceActionFact, path: &str, digest: &str, span: &str) -> bool {
    fact.path == path && fact.sha256 == digest && fact.span == span
}

fn verify_dispatch_and_precedence(editor: &str, dispatch: &str) -> Result<(), String> {
    let expected = [
        "if editable && clipboard_image_paste_intercepted {",
        "*action = AppAction::IngestClipboardImage;",
        "} else if editable && should_ingest_clipboard_image {",
        "if text_changed {",
        "*cursor_range_out = previous_cursor_range;",
        "}",
        "*action = AppAction::IngestClipboardImage;",
        "} else if text_changed {",
        "*action = AppAction::UpdateBuffer(buffer.clone());",
    ];
    if !editor
        .lines()
        .skip(IMAGE_BRANCH_LINE - 1)
        .take(expected.len())
        .map(str::trim)
        .eq(expected)
        || dispatch.lines().nth(IMAGE_DISPATCH_LINE - 1).map(str::trim)
            != Some(
                "AppAction::IngestClipboardImage => self.handle_action_ingest_clipboard_image(),",
            )
    {
        return Err("reviewed text edit clipboard predicates or dispatch differ".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{IMAGE_BRANCH_LINE, IMAGE_DISPATCH_LINE, verify_dispatch_and_precedence};

    #[test]
    fn text_update_cannot_precede_the_image_routes_or_reuse_their_dispatch() {
        let branches = r#"if editable && clipboard_image_paste_intercepted {
            *action = AppAction::IngestClipboardImage;
        } else if editable && should_ingest_clipboard_image {
            if text_changed {
                *cursor_range_out = previous_cursor_range;
            }
            *action = AppAction::IngestClipboardImage;
        } else if text_changed {
            *action = AppAction::UpdateBuffer(buffer.clone());"#;
        let image_dispatch =
            "AppAction::IngestClipboardImage => self.handle_action_ingest_clipboard_image(),";
        let editor = format!("{}{branches}", "\n".repeat(IMAGE_BRANCH_LINE - 1));
        let dispatch = format!("{}{image_dispatch}", "\n".repeat(IMAGE_DISPATCH_LINE - 1));
        assert!(verify_dispatch_and_precedence(&editor, &dispatch).is_ok());

        let changed_editor = editor.replacen(
            "editable && clipboard_image_paste_intercepted",
            "text_changed",
            1,
        );
        let changed_dispatch = dispatch.replace(
            "handle_action_ingest_clipboard_image()",
            "handle_update_buffer()",
        );
        assert!(verify_dispatch_and_precedence(&changed_editor, &dispatch).is_err());
        assert!(verify_dispatch_and_precedence(&editor, &changed_dispatch).is_err());
    }
}
