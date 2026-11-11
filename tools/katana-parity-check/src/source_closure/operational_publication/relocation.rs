use crate::source_closure::operational_input::{EvidenceRef, SourceClosureInput};

pub(super) fn canonical_publication_input(
    original: &SourceClosureInput,
) -> Result<SourceClosureInput, String> {
    let mut value = serde_json::to_value(original)
        .map_err(|error| format!("verified input serialization failed: {error}"))?;
    rewrite_evidence_paths(&mut value);
    let mut input: SourceClosureInput = serde_json::from_value(value)
        .map_err(|error| format!("publication input is invalid: {error}"))?;
    refresh_fingerprints(&mut input);
    Ok(input)
}

fn refresh_fingerprints(input: &mut SourceClosureInput) {
    let evidence = &input.root.evidence;
    input.root.katana_external_ui_fingerprint =
        EvidenceRef::set_fingerprint(&evidence.katana_external_ui);
    input.root.kle_tree_fingerprint = EvidenceRef::set_fingerprint(&evidence.kle_tree);
    input.root.kuc_tree_fingerprint = EvidenceRef::set_fingerprint(&evidence.kuc_tree);
    input.root.generator_fingerprint = EvidenceRef::set_fingerprint(&[
        evidence.generator_binary.clone(),
        evidence.generator_schema.clone(),
    ]);
    for profile in &mut input.profile_probes {
        profile.source_tree_fingerprint =
            EvidenceRef::profile_tree_fingerprint(&profile.id, &profile.source_tree);
        profile.fingerprint = profile.identity_fingerprint();
    }
    input.root.release_profile_matrix_fingerprint = input.matrix_fingerprint();
}

fn rewrite_evidence_paths(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, value) in map.iter_mut() {
                if key == "path"
                    && let serde_json::Value::String(path) = value
                    && (path.starts_with("profiles/") || path.starts_with("provenance/"))
                {
                    *path = format!("evidence/{path}");
                }
                rewrite_evidence_paths(value);
            }
        }
        serde_json::Value::Array(values) => values.iter_mut().for_each(rewrite_evidence_paths),
        _ => {}
    }
}
