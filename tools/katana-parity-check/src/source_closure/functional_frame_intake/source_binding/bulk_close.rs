use crate::source_closure::functional_frame_intake::bulk_close::Case;

use super::{Anchor, SdkSourceRoot, SourceAnchor};

const MENU: &str = "crates/katana-ui/src/views/top_bar/tab_bar/tab_context_menu.rs";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const TABS: &str = "crates/katana-ui/src/app/action/process_tabs.rs";

const OTHERS: &[Anchor] = &[
    anchor(MENU, 47, 50, "AppAction::CloseOtherDocuments(self.idx)"),
    anchor(
        DISPATCH,
        29,
        29,
        "self.handle_action_close_other_documents(idx)",
    ),
    anchor(TABS, 13, 23, "let is_target = doc.path == target_doc_path"),
    anchor(
        TABS,
        24,
        29,
        "self.state.document.active_doc_idx = Some(a_idx)",
    ),
];
const ALL: &[Anchor] = &[
    anchor(MENU, 51, 54, "AppAction::CloseAllDocuments"),
    anchor(DISPATCH, 30, 30, "self.handle_action_close_all_documents()"),
    anchor(TABS, 35, 41, "if doc.is_pinned"),
    anchor(TABS, 42, 49, "self.state.document.active_doc_idx = None"),
];
const RIGHT: &[Anchor] = &[
    anchor(MENU, 55, 58, "AppAction::CloseDocumentsToRight(self.idx)"),
    anchor(DISPATCH, 31, 31, "self.handle_action_close_to_right(idx)"),
    anchor(TABS, 57, 63, "if i <= idx || doc.is_pinned"),
    anchor(
        TABS,
        64,
        77,
        "self.state.document.active_doc_idx = new_idx.or(Some(",
    ),
];
const LEFT: &[Anchor] = &[
    anchor(MENU, 59, 62, "AppAction::CloseDocumentsToLeft(self.idx)"),
    anchor(DISPATCH, 32, 32, "self.handle_action_close_to_left(idx)"),
    anchor(TABS, 85, 91, "if i >= idx || doc.is_pinned"),
    anchor(
        TABS,
        92,
        103,
        "self.state.document.active_doc_idx = new_idx.or(Some(0))",
    ),
];

const fn anchor(
    path: &'static str,
    start_line: usize,
    end_line: usize,
    marker: &'static str,
) -> Anchor {
    Anchor {
        path,
        start_line,
        end_line,
        marker,
    }
}

fn route(case: Case) -> &'static [Anchor] {
    match case {
        Case::Others => OTHERS,
        Case::All => ALL,
        Case::Right => RIGHT,
        Case::Left => LEFT,
    }
}

pub(in crate::source_closure::functional_frame_intake) fn build(
    case: Case,
) -> Result<Vec<SourceAnchor>, String> {
    let sdk = SdkSourceRoot::open_default()?;
    route(case)
        .iter()
        .map(|anchor| {
            anchor
                .read(&sdk)
                .map_err(|error| format!("{}: {error}", case.id()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn bulk_close_exact_fixed_routes_do_not_share_construction_dispatch_or_effect()
    -> Result<(), String> {
        let cases = [Case::Others, Case::All, Case::Right, Case::Left];
        let sdk = SdkSourceRoot::open_default()?;
        let mut spans = BTreeSet::new();
        for case in cases {
            for anchor in route(case) {
                let verified = anchor.read(&sdk)?;
                assert!(spans.insert((verified.path, verified.start_line, verified.end_line)));
            }
        }
        assert_eq!(spans.len(), 16);
        Ok(())
    }
}
