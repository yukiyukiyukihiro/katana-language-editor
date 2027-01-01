use std::collections::BTreeMap;

use super::super::scan_state::{DispatchArm, HandlerCallFact};

const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const DISPATCH_SPAN: &str = "katana:crates/katana-ui/src/app/action/dispatch_secondary.rs:";
const FIELD_DISPATCH: &str = "macro, closure, trait, or indirect dispatch remains unresolved";
const SIMPLE: &[&str] = &[FIELD_DISPATCH];
const NESTED_MODE: &[&str] = &[
    "multiple direct handler calls",
    "nested condition or match prevents final handler resolution",
    FIELD_DISPATCH,
];

const PINS: &[(&str, &str)] = &[
    (
        DISPATCH,
        "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
    ),
    (
        "crates/katana-ui/src/shell/types.rs",
        "sha256:5663098c352d2ddd3ca54870cfb45e6c91caeb6079148672ee0afefff857a095",
    ),
    (
        "crates/katana-ui/src/state/app_state_impl.rs",
        "sha256:afde69f660895f07a849c773586648fcfef480f53d596a31e65c5311a2f448eb",
    ),
    (
        "crates/katana-ui/src/state/document.rs",
        "sha256:5034f63efa9d46f9a4837416d8029f5413fcb15b9260ae0c5110d6955ad1e37b",
    ),
];

struct Route {
    action: &'static str,
    span: &'static str,
    methods: &'static [&'static str],
    reasons: &'static [&'static str],
}

const ROUTES: &[Route] = &[
    Route {
        action: "SetSplitDirection",
        span: "61:12-61:92",
        methods: &["set_active_split_direction"],
        reasons: SIMPLE,
    },
    Route {
        action: "SetPaneOrder",
        span: "62:12-62:86",
        methods: &["set_active_pane_order"],
        reasons: SIMPLE,
    },
    Route {
        action: "SetViewMode",
        span: "63:12-63:82",
        methods: &["set_active_view_mode"],
        reasons: SIMPLE,
    },
    Route {
        action: "ToggleSplitMode",
        span: "123:12-125:13",
        methods: &["set_active_view_mode"],
        reasons: SIMPLE,
    },
    Route {
        action: "ToggleCodePreview",
        span: "126:12-133:13",
        methods: &["active_view_mode", "set_active_view_mode"],
        reasons: NESTED_MODE,
    },
];

pub(super) fn proves_layout_dispatch(
    arm: &DispatchArm,
    sources: &BTreeMap<String, String>,
) -> bool {
    let Some(route) = ROUTES
        .iter()
        .find(|route| route.action == arm.action_variant)
    else {
        return false;
    };
    arm.file == DISPATCH
        && arm.dispatch_symbol == "impl::dispatch_secondary"
        && arm.receiver_type.as_deref() == Some("KatanaApp")
        && arm.arm_span.strip_prefix(DISPATCH_SPAN) == Some(route.span)
        && arm
            .unresolved_reasons
            .iter()
            .map(String::as_str)
            .eq(route.reasons.iter().copied())
        && arm.handler_call_facts.len() == route.methods.len()
        && arm
            .handler_call_facts
            .iter()
            .zip(route.methods)
            .all(|(call, method)| matches_state_call(call, method))
        && PINS
            .iter()
            .all(|(path, digest)| sources.get(*path).is_some_and(|found| found == digest))
}

/* WHY: KatanaApp.state の型、分岐本体、状態変更先を固定原本で照合する。 */
fn matches_state_call(call: &HandlerCallFact, method: &str) -> bool {
    call.kind == "method"
        && call.receiver_shape == "other"
        && call.method.as_deref() == Some(method)
        && call.syntax.strip_prefix("self.state.") == Some(method)
}

#[cfg(test)]
mod tests {
    use super::{DISPATCH, PINS, ROUTES, proves_layout_dispatch};
    use crate::source_closure::{
        ast_scan::SourceClosureVisitor,
        fingerprint::sha256_hex,
        fixed_reference::{SdkSourceRoot, fixed_reference_root},
        scan_state::ScanState,
    };
    use std::collections::BTreeMap;

    #[test]
    fn fixed_layout_dispatches_are_rebuilt_from_authenticated_git_sources() -> Result<(), String> {
        let root = fixed_reference_root()?;
        let sdk = SdkSourceRoot::open(root)?;
        let digests = PINS
            .iter()
            .map(|(path, _)| Ok(((*path).to_owned(), sha256_hex(&sdk.read(path)?))))
            .collect::<Result<BTreeMap<_, _>, String>>()?;
        let text = String::from_utf8(sdk.read(DISPATCH)?).map_err(|error| error.to_string())?;
        let parsed = syn::parse_file(&text).map_err(|error| error.to_string())?;
        let mut state = ScanState::default();
        SourceClosureVisitor::new(
            root,
            &root.join(DISPATCH),
            DISPATCH,
            &mut state,
            &mut Vec::new(),
        )
        .scan_file(&parsed);

        verify_routes(&state, &digests)
    }

    fn verify_routes(state: &ScanState, digests: &BTreeMap<String, String>) -> Result<(), String> {
        for route in ROUTES {
            let mut arms = state
                .dispatch_arms
                .iter()
                .filter(|arm| arm.action_variant == route.action);
            let arm = arms
                .next()
                .ok_or_else(|| format!("missing fixed dispatch: {}", route.action))?;
            assert!(
                arms.next().is_none(),
                "duplicate fixed dispatch {}",
                route.action
            );
            assert!(proves_layout_dispatch(arm, digests), "{arm:?}");
            let mut changed = arm.clone();
            changed.handler_call_facts[0].syntax = "self.other_state.set_active_view_mode".into();
            assert!(!proves_layout_dispatch(&changed, digests));
            assert!(!proves_layout_dispatch(arm, &BTreeMap::new()));
        }
        Ok(())
    }
}
