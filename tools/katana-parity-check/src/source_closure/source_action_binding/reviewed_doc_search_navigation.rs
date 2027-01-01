use super::super::requirement_binding::RequirementBinding;
use super::handler_route::{ActionSite, HandlerBranches};
use super::types::SourceActionFact;

const BUTTON: &str = "crates/katana-ui/src/views/top_bar/search.rs";
const BUTTON_SHA: &str = "sha256:ce3cbd6e5fd90eb1f8e0d90dc7b6f407e2608f28c7c1194f4d9b77a2a8f1ba5b";
const KEYBOARD: &str = "crates/katana-ui/src/views/top_bar/search_logic.rs";
const KEYBOARD_SHA: &str =
    "sha256:bedb9759bf22a7f6ef913eadc6861e126d2c154640130856c13f5a61acda1d69";
const QUERY_EDIT: ActionSite = ActionSite {
    path: KEYBOARD,
    sha256: KEYBOARD_SHA,
    span: "katana:crates/katana-ui/src/views/top_bar/search_logic.rs:40:27-40:59",
};
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const DISPATCH_SHA: &str =
    "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315";
const HANDLER: &str = "crates/katana-ui/src/app/action/process_helpers.rs";
const HANDLER_SHA: &str = "sha256:c513d283fdeadd98aac4e32fc0897b17352168c5e412c051472f28ff37b64e4b";
const REQUIREMENT: &str = "scroll.search-and-jump";
const RESULT_SHA: &str = "sha256:1aa09a17c5cced2e8efe3de6f30622429c6a3e716441ec60b8f1e67da8ec1bd6";

struct Navigation {
    action: &'static str,
    button: ActionSite,
    keyboard: ActionSite,
    dispatch: ActionSite,
    handler: HandlerBranches,
}

const NAVIGATION: &[Navigation] = &[
    Navigation {
        action: "DocSearchNext",
        button: ActionSite {
            path: BUTTON,
            sha256: BUTTON_SHA,
            span: "katana:crates/katana-ui/src/views/top_bar/search.rs:84:31-84:55",
        },
        keyboard: ActionSite {
            path: KEYBOARD,
            sha256: KEYBOARD_SHA,
            span: "katana:crates/katana-ui/src/views/top_bar/search_logic.rs:34:27-34:51",
        },
        dispatch: ActionSite {
            path: DISPATCH,
            sha256: DISPATCH_SHA,
            span: "katana:crates/katana-ui/src/app/action/dispatch_secondary.rs:103:12-103:80",
        },
        handler: HandlerBranches {
            requirement: REQUIREMENT,
            path: HANDLER,
            sha256: HANDLER_SHA,
            branches: &[(
                "branch:sha256:beac04537a7aedb908732b1523bf551c612c2970a3a9747a93b2f1f775746aed",
                (44, 53),
                RESULT_SHA,
            )],
        },
    },
    Navigation {
        action: "DocSearchPrev",
        button: ActionSite {
            path: BUTTON,
            sha256: BUTTON_SHA,
            span: "katana:crates/katana-ui/src/views/top_bar/search.rs:96:31-96:55",
        },
        keyboard: ActionSite {
            path: KEYBOARD,
            sha256: KEYBOARD_SHA,
            span: "katana:crates/katana-ui/src/views/top_bar/search_logic.rs:36:27-36:51",
        },
        dispatch: ActionSite {
            path: DISPATCH,
            sha256: DISPATCH_SHA,
            span: "katana:crates/katana-ui/src/app/action/dispatch_secondary.rs:104:12-104:80",
        },
        handler: HandlerBranches {
            requirement: REQUIREMENT,
            path: HANDLER,
            sha256: HANDLER_SHA,
            branches: &[(
                "branch:sha256:5e3eb2f40504b64f492c01f3c0f53612dd3c2fc91a0bc50bf775a18f05d0c6f9",
                (64, 73),
                RESULT_SHA,
            )],
        },
    },
];

fn navigation(action: &str, fact: &SourceActionFact) -> Option<&'static Navigation> {
    NAVIGATION.iter().find(|route| {
        route.action == action && (route.button.matches(fact) || route.keyboard.matches(fact))
    })
}

/* WHY: 検索語の編集、結果の移動、検索の開閉は異なる入力分岐で発生する。 */
pub(super) fn accepts_requirement(
    action: &str,
    construction: &SourceActionFact,
    requirement: &str,
) -> bool {
    let opening_or_closing = ["search.open-focus", "search.escape-close"].contains(&requirement);
    let query_edit = action == "DocSearchQueryChanged" && QUERY_EDIT.matches(construction);
    let navigation = navigation(action, construction).is_some();
    !(opening_or_closing && (query_edit || navigation)
        || requirement == "search.zero-result" && navigation)
}

pub(super) fn accepts_handler(
    action: &str,
    construction: &SourceActionFact,
    dispatch: &SourceActionFact,
    binding: &RequirementBinding,
) -> bool {
    navigation(action, construction)
        .is_some_and(|route| route.dispatch.matches(dispatch) && route.handler.matches(binding))
}

#[cfg(test)]
#[path = "reviewed_doc_search_navigation_tests.rs"]
mod tests;
