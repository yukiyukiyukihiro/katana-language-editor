use serde::Serialize;

use super::{StructuredLeafCandidate, fixed_source, source};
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

/* WHY: 事前検出の画像取得元と、編集後の file URL 判定を固定原本で区別する。 */
const PAYLOAD_PINS: &[(&str, &str)] = &[
    (
        "crates/katana-ui/src/app/action/clipboard_image.rs",
        "sha256:2017aee51e73ea6417de54b44ecdb41f283ae082b65e882dca6231c9f77a9de3",
    ),
    (
        "crates/katana-ui/src/views/panels/editor/logic.rs",
        "sha256:99c1bf476f8e5cf55ffc4231f1ea6b0a8f42f9d96eba2616fb6b86b94db00f61",
    ),
    (
        "crates/katana-ui/src/views/panels/editor/paste.rs",
        "sha256:78551824c079441eac8f91a7c122a6e3e5b7bdbff9f0a1d93d8e58dc36ed8944",
    ),
];

const RAW: &str = "paste.raw-image-selection-preservation";
const URL: &str = "paste.file-url-selection-preservation";

const REVIEWED: &[(&str, &str, &str, &str)] = &[
    (
        "sha256:19f3665aeae6537179cbe0fdf2df66c1af01bc53a8e74f30b49fd2638243831d",
        URL,
        SECOND_IMAGE,
        "post_edit_image_request",
    ),
    (
        "sha256:3bd7de4d61d2a13fc7edd325d1f4132445cfc6bfde51d5119c6f0ae155b69cb1",
        URL,
        SECOND_IMAGE,
        "post_edit_image_request",
    ),
    (
        "sha256:81884f4950f5bc061c21d918efb6102597eab1cd61f994b67bfb9160ad541888",
        RAW,
        FIRST_IMAGE,
        "intercepted_image_paste",
    ),
    (
        "sha256:af9318ecad1ed8d630b28a1e63f5222f261466eddbf7ff7ebe3e99d400680039",
        URL,
        FIRST_IMAGE,
        "intercepted_image_paste",
    ),
];

#[derive(Serialize)]
pub(super) struct ReviewedImageRoute {
    source_candidate_fingerprint: String,
    requirement_id: &'static str,
    construction: SourceActionFact,
    dispatch: SourceActionFact,
    image_route: &'static str,
}

pub(super) fn inspect(
    candidates: &[StructuredLeafCandidate],
    sources: &[(&str, &str, &str)],
) -> Result<Vec<ReviewedImageRoute>, String> {
    let editor = fixed_source(sources, source::EDITOR_PATH, source::EDITOR_SHA)?;
    let dispatch = fixed_source(sources, DISPATCH_PATH, DISPATCH_SHA)?;
    verify_dispatch_and_precedence(editor, dispatch)?;
    for &(path, digest) in PAYLOAD_PINS {
        fixed_source(sources, path, digest)?;
    }
    let routes = candidates
        .iter()
        .filter(|candidate| {
            candidate.route.action_variant == ACTION
                && candidate.route.construction.path == source::EDITOR_PATH
                && [RAW, URL].contains(&candidate.requirement_binding.requirement_id.as_str())
        })
        .map(review)
        .collect::<Result<Vec<_>, _>>()?;
    if routes.len() != REVIEWED.len()
        || REVIEWED.iter().any(|(fingerprint, _, _, _)| {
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
    let (_, requirement, span, image_route) = REVIEWED
        .iter()
        .find(|(fingerprint, requirement, _, _)| {
            *fingerprint == candidate.identity_fingerprint
                && *requirement == candidate.requirement_binding.requirement_id
        })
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
        requirement_id: requirement,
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
