use super::handler_route::ActionSite;
use super::types::SourceActionFact;

const PREVIEW_TASK_CLICK: ActionSite = ActionSite {
    path: "crates/katana-ui/src/views/panels/preview/content.rs",
    sha256: "sha256:ae219423baacf63f243a10ad562abc4248945db3cc722359c2653177601eb04b",
    span: "katana:crates/katana-ui/src/views/panels/preview/content.rs:141:46-144:37",
};
const SESSION_DIAGNOSTICS_REFRESH: ActionSite = ActionSite {
    path: "crates/katana-ui/src/app/workspace/open/session.rs",
    sha256: "sha256:c73ba1f73e2e88664b1969124f8f06608d057afee544407cfe4119768217428c",
    span: "katana:crates/katana-ui/src/app/workspace/open/session.rs:188:33-188:80",
};

pub(super) fn accepts_requirement(
    action: &str,
    construction: &SourceActionFact,
    requirement: &str,
) -> bool {
    let unrelated = match (action, requirement) {
        ("ToggleTaskList", "preview.back-to-top") => &PREVIEW_TASK_CLICK,
        ("RefreshDiagnostics", "view.layout-persistence") => &SESSION_DIAGNOSTICS_REFRESH,
        _ => return true,
    };
    !unrelated.matches(construction)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adjacent_actions_keep_only_their_own_effect() {
        for (action, site, unrelated, own) in [
            (
                "ToggleTaskList",
                &PREVIEW_TASK_CLICK,
                "preview.back-to-top",
                "preview.task-toggle-valid",
            ),
            (
                "RefreshDiagnostics",
                &SESSION_DIAGNOSTICS_REFRESH,
                "view.layout-persistence",
                "document.tab-operation-family",
            ),
        ] {
            let mut fact = SourceActionFact {
                path: site.path.into(),
                sha256: site.sha256.into(),
                span: site.span.into(),
            };
            assert!(!accepts_requirement(action, &fact, unrelated));
            assert!(accepts_requirement(action, &fact, own));
            fact.sha256.clear();
            assert!(accepts_requirement(action, &fact, unrelated));
        }
    }
}
