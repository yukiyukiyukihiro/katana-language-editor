use serde::Serialize;

use super::super::ast::checked_tokens;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(super) enum Eligibility {
    Always,
    WorkspacePresent,
    ActiveDocumentPresent,
    RecentlyClosedNonempty,
}

impl Eligibility {
    pub(super) fn expression(self) -> &'static str {
        match self {
            Self::Always => "|_| true",
            Self::WorkspacePresent => "|state| state.workspace.data.is_some()",
            Self::ActiveDocumentPresent => "|state| state.document.active_doc_idx.is_some()",
            Self::RecentlyClosedNonempty => {
                "|state| !state.document.recently_closed_tabs.is_empty()"
            }
        }
    }

    pub(super) fn parse(raw: &str) -> Result<Self, String> {
        syn::parse_str::<syn::ExprClosure>(raw).map_err(|error| error.to_string())?;
        let options = [
            Self::Always,
            Self::WorkspacePresent,
            Self::ActiveDocumentPresent,
            Self::RecentlyClosedNonempty,
        ];
        let found = options
            .into_iter()
            .filter(|kind| checked_tokens(raw, kind.expression(), "availability").is_ok())
            .collect::<Vec<_>>();
        super::super::ast::only(found, "closed availability predicate")
    }
}
