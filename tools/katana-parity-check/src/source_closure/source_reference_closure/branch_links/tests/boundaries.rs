#![cfg(test)]

use super::{assertions, fixture::Case, oracle, parents};
use crate::source_closure::{
    action_origins::materialize_action_origins, fixed_reference::fixed_reference_root,
    generic_interaction_mapping::reviewed_catalog::source_selection, requirement_diagnostic,
};

mod collapse;
mod mapping;
pub(super) fn collapse(case: &Case<'_>) -> Result<(), String> {
    collapse::collapse(case)
}

pub(super) fn all_support(case: &Case<'_>) -> Result<(), String> {
    super::claims::all_support(case)?;
    for field in ["execution_performed", "profile_authenticated"] {
        assertions::binding(
            case,
            "invalid source-only family schema or qualification",
            |binding| {
                let stored = parents::stored(binding)?;
                let mut value =
                    serde_json::to_value(&*stored).map_err(|error| error.to_string())?;
                assert_eq!(value[field], false);
                value[field] = true.into();
                *stored = serde_json::from_value(value).map_err(|error| error.to_string())?;
                Ok(())
            },
        )?;
    }
    Ok(())
}

pub(super) fn partition(case: &Case<'_>) -> Result<(), String> {
    let state = requirement_diagnostic::reference_queue_state(fixed_reference_root()?)?;
    let actions = materialize_action_origins(case.fixture.source.root.clone(), &state);
    let sources = case.fixture.binding.branch_scopes.validated_source_bytes(
        &case.fixture.source,
        &case.fixture.source_bytes,
        &case.fixture.branches,
    )?;
    let select = || {
        source_selection::inspect(
            &case.fixture.binding.structured,
            &case.fixture.source,
            &case.fixture.branches,
            &case.fixture.binding.t2,
            &case.fixture.binding.t3,
            &actions,
            &sources,
        )
    };
    let before = oracle::encode(&select()?)?;
    inspect_mapping(case)?;
    assert_eq!(before, oracle::encode(&select()?)?);
    let value = serde_json::to_value(select()?).map_err(|error| error.to_string())?;
    assert_partition(&value)
}

fn assert_partition(value: &serde_json::Value) -> Result<(), String> {
    const TAB_COUNT: usize = 22;
    const NOT_EVALUATED: usize = 160;
    for (field, count, sha) in [
        (
            "matched_by_tab_selector",
            TAB_COUNT,
            "sha256:fdb7478ceba2dcf7e2d46f8ca1a6ce5abb45f251b15b284f8660d5c026eb178f",
        ),
        (
            "not_evaluated",
            NOT_EVALUATED,
            "sha256:660cdaee0d1426794f228c8e4f232d19712dc99ebc0b02ac64b92bce9e92ccf9",
        ),
    ] {
        let ids = value[field]
            .as_array()
            .ok_or("missing original partition")?;
        assert_eq!(ids.len(), count);
        assert_eq!(
            crate::source_closure::fingerprint::sha256_hex(&oracle::encode(ids)?),
            sha
        );
    }
    assert_eq!(value["diagnostic_only"], true);
    assert_eq!(value["execution_performed"], false);
    assert_eq!(value["passing_claimed"], false);
    Ok(())
}

fn inspect_mapping(case: &Case<'_>) -> Result<(), String> {
    let catalog = mapping::inspect(case)?;
    let value = serde_json::to_value(catalog).map_err(|error| error.to_string())?;
    assert_eq!(value["execution_performed"], false);
    mapping::require_same_candidates(case, &value)
}
