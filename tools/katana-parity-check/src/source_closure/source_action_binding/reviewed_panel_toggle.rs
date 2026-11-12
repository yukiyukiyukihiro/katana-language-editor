use std::collections::BTreeMap;

use super::super::scan_state::DispatchArm;
use super::types::SourceActionFact;

const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const ACTION: &str = "ToggleProblemsPanel";
const ARM: &str = "katana:crates/katana-ui/src/app/action/dispatch_secondary.rs:105:12-105:91";
const ORIGIN: &str = "katana:crates/katana-ui/src/views/top_bar/status_bar.rs:90:34-90:64";
const STATUS_SHA: &str = "sha256:0d6b6328533cd82a41b9370b2b407dd063ad78d3b6a48e82177f1c3472ba2496";
const SOURCE_PINS: &[(&str, &str)] = &[
    (
        DISPATCH,
        "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
    ),
    (
        "crates/katana-ui/src/state/diagnostics.rs",
        "sha256:44fd19eb73ccf2bcf9f25dfc0ff608051cd7c7f0479119f746868ced025af0bb",
    ),
    (
        "crates/katana-ui/src/views/top_bar/status_bar.rs",
        STATUS_SHA,
    ),
];

/* WHY: 固定分岐はハンドラーを呼ばず、診断パネルの真偽値をその場で反転する。 */
pub(super) fn proves_panel_toggle(arm: &DispatchArm, sources: &BTreeMap<String, String>) -> bool {
    arm.action_variant == ACTION
        && arm.file == DISPATCH
        && arm.dispatch_symbol == "impl::dispatch_secondary"
        && arm.receiver_type.as_deref() == Some("KatanaApp")
        && arm.arm_span == ARM
        && arm.handler_call_facts.is_empty()
        && arm.handler_calls.is_empty()
        && arm.unresolved_reasons == ["zero direct handler calls"]
        && SOURCE_PINS
            .iter()
            .all(|(path, digest)| sources.get(*path).is_some_and(|found| found == digest))
}

pub(super) fn accepts_requirement(
    action: &str,
    fact: &SourceActionFact,
    requirement: &str,
) -> bool {
    let reviewed_origin = action == ACTION
        && fact.path == "crates/katana-ui/src/views/top_bar/status_bar.rs"
        && fact.span == ORIGIN
        && fact.sha256 == STATUS_SHA;
    let toggle_requirement = requirement == "diagnostic.problems-panel-toggle";
    reviewed_origin == toggle_requirement
}

#[cfg(test)]
mod tests {
    use super::{
        ACTION, DISPATCH, ORIGIN, SOURCE_PINS, STATUS_SHA, SourceActionFact, accepts_requirement,
        proves_panel_toggle,
    };
    use crate::source_closure::{
        ast_scan::SourceClosureVisitor,
        fingerprint::sha256_hex,
        fixed_reference::{SdkSourceRoot, fixed_reference_root},
        scan_state::ScanState,
    };
    use std::collections::BTreeMap;

    fn authenticated_digests(sdk: &SdkSourceRoot) -> Result<BTreeMap<String, String>, String> {
        SOURCE_PINS
            .iter()
            .map(|(path, _)| Ok(((*path).to_owned(), sha256_hex(&sdk.read(path)?))))
            .collect()
    }

    #[test]
    fn authentic_fixed_panel_toggle_clears_only_its_inline_dispatch_obligation()
    -> Result<(), String> {
        let root = fixed_reference_root()?;
        let sdk = SdkSourceRoot::open(root)?;
        let digests = authenticated_digests(&sdk)?;
        let dispatch = String::from_utf8(sdk.read(DISPATCH)?).map_err(|error| error.to_string())?;
        let parsed = syn::parse_file(&dispatch).map_err(|error| error.to_string())?;
        let mut state = ScanState::default();
        SourceClosureVisitor::new(
            root,
            &root.join(DISPATCH),
            DISPATCH,
            &mut state,
            &mut Vec::new(),
        )
        .scan_file(&parsed);
        let mut matching = state
            .dispatch_arms
            .iter()
            .filter(|arm| arm.action_variant == ACTION);
        let arm = matching
            .next()
            .ok_or("missing fixed diagnostics panel dispatch")?;
        assert!(matching.next().is_none());
        assert!(proves_panel_toggle(arm, &digests));
        let mut changed = arm.clone();
        changed.action_variant = "ToggleDocSearch".into();
        assert!(!proves_panel_toggle(&changed, &digests));
        assert!(!proves_panel_toggle(arm, &BTreeMap::new()));
        Ok(())
    }
    #[test]
    fn problem_panel_toggle_needs_its_exact_status_control_origin() {
        let fact = SourceActionFact {
            path: "crates/katana-ui/src/views/top_bar/status_bar.rs".into(),
            sha256: STATUS_SHA.into(),
            span: ORIGIN.into(),
        };
        let toggle = "diagnostic.problems-panel-toggle";
        assert!(accepts_requirement(ACTION, &fact, toggle));
        assert!(!accepts_requirement("SelectDocument", &fact, toggle));
        assert!(!accepts_requirement(
            ACTION,
            &fact,
            "diagnostic.docs-request"
        ));
        assert!(accepts_requirement(
            "SelectDocument",
            &fact,
            "document.multi-tab-state"
        ));
    }
}
