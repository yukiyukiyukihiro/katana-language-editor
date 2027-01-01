use super::super::scan_state::{DispatchArm, HandlerCallFact};
use std::collections::BTreeMap;

const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_tertiary.rs";
const UNGROUP_ARM: &str =
    "katana:crates/katana-ui/src/app/action/dispatch_tertiary.rs:105:12-108:13";
/* WHY: Vec の宣言と保存処理を含む固定ソースを揃え、インライン分岐の2呼出しを照合する。 */
const PINS: &[(&str, &str)] = &[
    (
        DISPATCH,
        "sha256:115375ae436daeb437d16e6847c70c5b229284a5c1f6f684c36e6c744573d2ea",
    ),
    (
        "crates/katana-ui/src/state/document.rs",
        "sha256:5034f63efa9d46f9a4837416d8029f5413fcb15b9260ae0c5110d6955ad1e37b",
    ),
    (
        "crates/katana-ui/src/app/workspace/mod.rs",
        "sha256:c2e433dff43897a35fbdf7c6fc23ef97febbf4ccc62d39903a7685e036099dd4",
    ),
    (
        "crates/katana-ui/src/app/workspace/manage.rs",
        "sha256:69aaefda615db43bc22ebcce1f4ca6975d0a65dc3ade5958f159e0f540ef1777",
    ),
];
const EXPECTED_UNCERTAINTIES: &[&str] = &[
    "multiple direct handler calls",
    "macro, closure, trait, or indirect dispatch remains unresolved",
];

pub(super) fn proves_ungroup(arm: &DispatchArm, sources: &BTreeMap<String, String>) -> bool {
    arm.file == DISPATCH
        && arm.action_variant == "UngroupTabGroup"
        && arm.arm_span == UNGROUP_ARM
        && arm
            .unresolved_reasons
            .iter()
            .map(String::as_str)
            .eq(EXPECTED_UNCERTAINTIES.iter().copied())
        && matches_calls(&arm.handler_call_facts)
        && PINS
            .iter()
            .all(|(path, digest)| sources.get(*path).is_some_and(|found| found == digest))
}

fn matches_calls(calls: &[HandlerCallFact]) -> bool {
    let [retain, save] = calls else {
        return false;
    };
    retain.syntax == "self.state.document.tab_groups.retain"
        && retain.kind == "method"
        && retain.receiver_shape == "other"
        && retain.method.as_deref() == Some("retain")
        && save.syntax == "self.save_workspace_state"
        && save.kind == "self_method"
        && save.receiver_shape == "self"
        && save.method.as_deref() == Some("save_workspace_state")
}

#[cfg(test)]
mod tests {
    use super::{
        BTreeMap, DISPATCH, DispatchArm, EXPECTED_UNCERTAINTIES, HandlerCallFact, PINS,
        UNGROUP_ARM, proves_ungroup,
    };

    fn call(syntax: &str, kind: &str, receiver: &str, method: &str) -> HandlerCallFact {
        HandlerCallFact {
            syntax: syntax.into(),
            kind: kind.into(),
            receiver_shape: receiver.into(),
            method: Some(method.into()),
            span: UNGROUP_ARM.into(),
            path_resolution: None,
            path_target: None,
        }
    }

    fn observed_arm() -> DispatchArm {
        DispatchArm {
            file: DISPATCH.into(),
            dispatch_symbol: "KatanaApp::dispatch_tertiary".into(),
            dispatch_span: UNGROUP_ARM.into(),
            action_variant: "UngroupTabGroup".into(),
            variant_pattern_span: UNGROUP_ARM.into(),
            arm_span: UNGROUP_ARM.into(),
            receiver_type: Some("KatanaApp".into()),
            handler_calls: Vec::new(),
            handler_call_facts: vec![
                call(
                    "self.state.document.tab_groups.retain",
                    "method",
                    "other",
                    "retain",
                ),
                call(
                    "self.save_workspace_state",
                    "self_method",
                    "self",
                    "save_workspace_state",
                ),
            ],
            unresolved_reasons: EXPECTED_UNCERTAINTIES
                .iter()
                .copied()
                .map(str::to_owned)
                .collect(),
        }
    }

    #[test]
    fn pinned_inline_effect_requires_both_calls_and_their_source_authority() {
        let sources = PINS
            .iter()
            .map(|(path, digest)| ((*path).into(), (*digest).into()))
            .collect();
        let mut arm = observed_arm();
        assert!(proves_ungroup(&arm, &sources));
        assert!(!proves_ungroup(&arm, &BTreeMap::new()));
        arm.handler_call_facts[0].syntax = "self.state.document.open_documents.retain".into();
        assert!(!proves_ungroup(&arm, &sources));
        let mut arm = observed_arm();
        arm.unresolved_reasons.push("nested conditional".into());
        assert!(!proves_ungroup(&arm, &sources));
    }
}
