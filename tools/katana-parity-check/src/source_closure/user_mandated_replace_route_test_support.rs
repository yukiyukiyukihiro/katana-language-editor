use super::{ACTION_DISPATCH, ACTION_TYPES, ReplaceRouteSources};

pub(super) fn fixed_checkout_contains_only_the_single_span_resolver() -> Result<(), String> {
    super::UserMandatedReplaceRouteAudit::validate()
}

fn sources() -> ReplaceRouteSources {
    ReplaceRouteSources {
        action_types: "ReplaceText { span: Range<usize>, replacement: String }".into(),
        action_dispatch: "AppAction::ReplaceText { span, replacement } self.handle_replace_text(ctx, span, replacement)".into(),
        document_edit: "span: std::ops::Range<usize> updated.replace_range(span, &replacement)".into(),
        document_search: "DocSearchNext DocSearchPrev".into(),
        qualified_replace_mentions: vec![ACTION_DISPATCH.into()],
        replace_struct_mentions: vec![ACTION_DISPATCH.into(), ACTION_TYPES.into()],
        replace_all_mentions: Vec::new(),
    }
}

pub(super) fn accepts_a_single_span_resolver_without_a_ui_origin() -> Result<(), String> {
    sources().validate()
}

pub(super) fn rejects_a_general_replace_all_action() {
    let mut sources = sources();
    sources.replace_all_mentions.push("views/search.rs".into());
    assert!(sources.validate().is_err());
}

pub(super) fn rejects_a_replace_control_origin() {
    let mut sources = sources();
    sources
        .qualified_replace_mentions
        .push("views/search.rs".into());
    assert!(sources.validate().is_err());
}

pub(super) fn rejects_an_unqualified_replace_constructor() {
    let mut sources = sources();
    sources
        .replace_struct_mentions
        .push("views/search.rs".into());
    assert!(sources.validate().is_err());
}
