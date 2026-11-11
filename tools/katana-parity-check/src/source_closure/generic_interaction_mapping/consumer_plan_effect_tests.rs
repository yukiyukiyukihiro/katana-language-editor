use super::{DeclaredEffectKind, fixture_inputs, mapping_for, provenance};

#[test]
fn consumer_plan_refuses_mapped_host_effects() -> Result<(), String> {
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
            Err(error) if error.contains("consumer artifact evidence") && error.contains(wire)
        ));
    }
    Ok(())
}

#[test]
fn declared_effect_kind_rejects_unknown_wire_values() {
    let result = serde_json::from_str::<DeclaredEffectKind>(r#""unknown_effect""#);
    assert!(result.is_err());
}
