const SNAPSHOT_COUNT: usize = 3;

pub(super) fn snapshots(
    analysis: &super::RequirementAnalysis,
) -> Result<[serde_json::Value; SNAPSHOT_COUNT], String> {
    Ok([
        serde_json::to_value(&analysis.all_bindings).map_err(|error| error.to_string())?,
        serde_json::to_value(&analysis.source_action_bindings)
            .map_err(|error| error.to_string())?,
        serde_json::to_value(&analysis.source_leaf_candidates)
            .map_err(|error| error.to_string())?,
    ])
}

pub(super) fn rehash(analysis: &mut super::RequirementAnalysis) -> Result<(), String> {
    let t2 = &mut analysis.all_bindings;
    t2.fingerprint = t2_fingerprint(&t2.root, &t2.bindings, &t2.unresolved, &t2.unbound_branches)?;
    let t3 = &mut analysis.source_action_bindings;
    t3.requirement_binding_fingerprint
        .clone_from(&analysis.all_bindings.fingerprint);
    t3.fingerprint = t3.fingerprint_value()?;
    let structured = &mut analysis.source_leaf_candidates;
    structured
        .requirement_binding_fingerprint
        .clone_from(&analysis.all_bindings.fingerprint);
    structured
        .source_action_binding_fingerprint
        .clone_from(&t3.fingerprint);
    structured.zero_reference_routes = t3
        .candidates
        .iter()
        .filter(|route| route.requirement_binding_ids.is_empty())
        .cloned()
        .collect();
    structured.fingerprint = structured.fingerprint_value()?;
    Ok(())
}

pub(super) fn t2_fingerprint<R, B, U, N>(
    root: &R,
    bindings: &B,
    unresolved: &U,
    unbound_branches: &N,
) -> Result<String, String>
where
    R: serde::Serialize + ?Sized,
    B: serde::Serialize + ?Sized,
    U: serde::Serialize + ?Sized,
    N: serde::Serialize + ?Sized,
{
    #[derive(serde::Serialize)]
    struct FingerprintInput<'a, R: ?Sized, B: ?Sized, U: ?Sized, N: ?Sized> {
        root: &'a R,
        bindings: &'a B,
        unresolved: &'a U,
        unbound_branches: &'a N,
    }
    let bytes = serde_json::to_vec(&FingerprintInput {
        root,
        bindings,
        unresolved,
        unbound_branches,
    })
    .map_err(|error| error.to_string())?;
    Ok(crate::source_closure::fingerprint::sha256_hex(&bytes))
}
