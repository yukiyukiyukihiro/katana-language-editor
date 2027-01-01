use super::super::requirement_binding::RequirementBinding;
use super::handler_route::{ActionSite, HandlerBranch, HandlerBranches};
use super::types::SourceActionFact;

const COMMANDS: &str = "crates/katana-ui/src/state/command_inventory/view_commands.rs";
const COMMANDS_SHA: &str =
    "sha256:f73e623798485c5e5e01ddf0cd3300590a957b1b9fe01d043715031aa7c7988a";
const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const DISPATCH_SHA: &str =
    "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315";

struct ViewCommand {
    action: &'static str,
    origin: ActionSite,
    dispatch: ActionSite,
    outcomes: &'static [HandlerBranches],
}

const COMMAND_ROUTES: &[ViewCommand] = &[
    ViewCommand {
        action: "ToggleSplitMode",
        origin: ActionSite {
            path: COMMANDS,
            sha256: COMMANDS_SHA,
            span: "katana:crates/katana-ui/src/state/command_inventory/view_commands.rs:124:24-124:50",
        },
        dispatch: ActionSite {
            path: DISPATCH,
            sha256: DISPATCH_SHA,
            span: "katana:crates/katana-ui/src/app/action/dispatch_secondary.rs:123:12-125:13",
        },
        outcomes: &[handler(
            "view.command-toggle-split",
            &[(
                "branch:sha256:d1aa290dbe78dbf320010a03f4c12376a0ce30e767872c34d23a78527b95f7c8",
                (123, 125),
                "sha256:5a91e7f850a9bbf494aba46b38607333cbc0d3497e143417bf0dd1ad60adfa51",
            )],
        )],
    },
    ViewCommand {
        action: "ToggleCodePreview",
        origin: ActionSite {
            path: COMMANDS,
            sha256: COMMANDS_SHA,
            span: "katana:crates/katana-ui/src/state/command_inventory/view_commands.rs:133:24-133:52",
        },
        dispatch: ActionSite {
            path: DISPATCH,
            sha256: DISPATCH_SHA,
            span: "katana:crates/katana-ui/src/app/action/dispatch_secondary.rs:126:12-133:13",
        },
        outcomes: &[
            handler(
                "view.command-toggle-code-preview.from-split",
                &[(
                    "branch:sha256:3cf53a138cdd29e078d04ab0bfd5502066dd7af6746d848ec998314f4b94bbcc",
                    (128, 128),
                    "sha256:4c3f551e02d29025ed047e303db1130e4d02c18c00024143317356f2a30b0462",
                )],
            ),
            handler(
                "view.command-toggle-code-preview.from-preview",
                &[(
                    "branch:sha256:11d8033116ce47b3e82730d244bfd706769a403b79b670fda59b59a5e3687bc8",
                    (129, 129),
                    "sha256:c0022b9a71d370125c5f43ceae7382db28acd31eaac664169ff979444a578f56",
                )],
            ),
            handler(
                "view.command-toggle-code-preview.from-code",
                &[(
                    "branch:sha256:088fea124d9b67e2e620970331955808013a3b2e59ea111944c5e373c0a2b6b9",
                    (130, 130),
                    "sha256:4c3f551e02d29025ed047e303db1130e4d02c18c00024143317356f2a30b0462",
                )],
            ),
        ],
    },
];

const fn handler(requirement: &'static str, branches: &'static [HandlerBranch]) -> HandlerBranches {
    HandlerBranches {
        requirement,
        path: DISPATCH,
        sha256: DISPATCH_SHA,
        branches,
    }
}

pub(super) fn accepts_handler(
    action: &str,
    origin: &SourceActionFact,
    dispatch: &SourceActionFact,
    binding: &RequirementBinding,
) -> bool {
    COMMAND_ROUTES.iter().any(|route| {
        route.action == action
            && route.origin.matches(origin)
            && route.dispatch.matches(dispatch)
            && route
                .outcomes
                .iter()
                .any(|outcome| outcome.matches(binding))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_commands_preserve_their_exact_dispatch_outcomes() {
        for route in COMMAND_ROUTES {
            for outcome in route.outcomes {
                check_outcome(route, outcome);
            }
        }
    }

    fn check_outcome(route: &ViewCommand, outcome: &HandlerBranches) {
        let mut binding = binding(outcome);
        let origin = fact(&route.origin);
        let dispatch = fact(&route.dispatch);
        assert!(accepts_handler(route.action, &origin, &dispatch, &binding));
        assert!(!accepts_handler(route.action, &dispatch, &origin, &binding));
        for other in COMMAND_ROUTES.iter().flat_map(|command| command.outcomes) {
            if other.requirement != outcome.requirement {
                binding.requirement_id = other.requirement.into();
                assert!(!accepts_handler(route.action, &origin, &dispatch, &binding));
            }
        }
    }

    fn fact(site: &ActionSite) -> SourceActionFact {
        SourceActionFact {
            path: site.path.into(),
            sha256: site.sha256.into(),
            span: site.span.into(),
        }
    }

    fn binding(handler: &HandlerBranches) -> RequirementBinding {
        let (id, (start, end), excerpt) = handler.branches[0];
        RequirementBinding {
            requirement_id: handler.requirement.into(),
            short_reference: handler.path.into(),
            source_path: handler.path.into(),
            source_sha256: handler.sha256.into(),
            branch_id: id.into(),
            span_start_line: start,
            span_end_line: end,
            source_excerpt_sha256: excerpt.into(),
        }
    }
}
