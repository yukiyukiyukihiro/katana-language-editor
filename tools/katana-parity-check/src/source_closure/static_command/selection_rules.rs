use std::collections::BTreeMap;

use super::super::{ast::rule_sites, model::FixedAstSite};
use crate::source_closure::requirement_diagnostic::file_command_route::shortcut_arbitration::ShortcutArbitration;

pub(super) fn shared_sites(
    context: &str,
    keys: &str,
    shortcuts: &str,
    proof: &ShortcutArbitration,
) -> Result<BTreeMap<&'static str, Vec<FixedAstSite>>, String> {
    let priority = &proof.context_priority;
    let allows = &proof.context_eligibility;
    let reserved = &proof.editor_reservation;
    let select = &proof.dispatch.registered_action_selection;
    let consume = &proof.dispatch.input_consumption;
    [
        (context, "ShortcutContextResolver::resolve", priority),
        (context, "ShortcutContextResolver::context_allows", allows),
        (keys, "ShortcutKeyOps::editor_keeps_shortcut", reserved),
        (shortcuts, "KatanaApp::handle_shortcuts", select),
        (shortcuts, "command_shortcut_consumed", consume),
    ]
    .into_iter()
    .map(|(text, owner, rule)| Ok((owner, rule_sites(text, owner, "statement", rule)?)))
    .collect()
}
