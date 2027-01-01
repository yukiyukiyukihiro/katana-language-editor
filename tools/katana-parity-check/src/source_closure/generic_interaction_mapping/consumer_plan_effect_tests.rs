use super::{DeclaredEffectKind, fixture_inputs, mapping_for, provenance};

#[test]
fn consumer_plan_refuses_empty_retained_ui_profile() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    for (effect, wire) in [
        (DeclaredEffectKind::InProcessHost, "in_process_host_effect"),
        (
            DeclaredEffectKind::NativeExternalHost,
            "native_external_host_effect",
        ),
    ] {
        let mut mapping = mapping_for(&evidence, &branches)?;
        for entry in &mut mapping.mappings {
            entry.declared_effect_kind = effect;
        }
        assert!(
            mapping
                .enrich(&evidence, &branches)?
                .iter()
                .all(|leaf| { leaf.declared_effect_kind == wire })
        );
        assert!(matches!(
            mapping.consumer_plan(&evidence, &branches, "macos-latest", provenance()),
            Err(error) if error.contains("no retained UI source leaves")
        ));
    }
    Ok(())
}

#[test]
fn collection_stages_keep_retained_ui_and_omit_host_effects() -> Result<(), String> {
    let (evidence, branches) = fixture_inputs()?;
    let mut mapping = mapping_for(&evidence, &branches)?;
    for entry in &mut mapping.mappings {
        entry.declared_effect_kind = DeclaredEffectKind::KucRetainedUi;
    }
    let plan = mapping.consumer_plan(&evidence, &branches, "macos-latest", provenance())?;
    let mut leafs = mapping.enrich(&evidence, &branches)?;
    let mut host = leafs.first().cloned().ok_or("missing leaf fixture")?;
    host.leaf_id = "host-effect-fixture".into();
    host.declared_effect_kind = DeclaredEffectKind::InProcessHost.as_str().into();
    leafs.push(host);
    let mixed = mapping.plan_stages(leafs, "macos-latest")?;
    let expected = plan
        .stages
        .iter()
        .map(|stage| stage.leaf_id.as_str())
        .collect::<Vec<_>>();
    let actual = mixed
        .iter()
        .map(|stage| stage.leaf_id.as_str())
        .collect::<Vec<_>>();
    assert!(!expected.is_empty());
    assert_eq!(actual, expected);
    Ok(())
}

#[test]
fn declared_effect_kind_rejects_unknown_wire_values() {
    let result = serde_json::from_str::<DeclaredEffectKind>(r#""unknown_effect""#);
    assert!(result.is_err());
}
