#![cfg(test)]

use super::{
    assertions,
    fixture::{self, Case},
    oracle,
};
use crate::source_closure::source_reference_closure::canonical_bytes;

const BYTE_INPUTS: usize = 3;

pub(super) fn final_bytes(case: &Case<'_>) -> Result<(), String> {
    let source = &case.fixture.source_bytes;
    let branches = canonical_bytes(&case.fixture.branches).map_err(|error| error.to_string())?;
    let binding = oracle::encode(&case.fixture.binding)?;
    case.reference
        .require_binding_bytes(source, &branches, &binding)?;
    for index in 0..BYTE_INPUTS {
        fixture::baseline(case)?;
        let mut inputs = [source.clone(), branches.clone(), binding.clone()];
        let original = inputs[index].clone();
        inputs[index].push(b' ');
        assert_ne!(inputs[index], original);
        let result = case
            .reference
            .require_binding_bytes(&inputs[0], &inputs[1], &inputs[2]);
        let expected = if index == 2 {
            "binding bytes are not canonical"
        } else {
            "source/branch bytes"
        };
        assertions::error(result, expected)?;
    }
    assert_eq!(
        oracle::old_wire(case)?,
        oracle::encode(&case.reference.capture())?
    );
    leaf_bytes(case)
}

fn leaf_bytes(case: &Case<'_>) -> Result<(), String> {
    let source = &case.fixture.source_bytes;
    let branches = canonical_bytes(&case.fixture.branches).map_err(|error| error.to_string())?;
    let leaf = canonical_bytes(&case.fixture.manifest()?).map_err(|error| error.to_string())?;
    let seal = case.reference.bind_final_leaf(source, &branches, &leaf)?;
    seal.require_sdk()?;
    seal.verify(source, &branches, &leaf)?;
    let mut changed = leaf.clone();
    changed.push(b' ');
    assert_ne!(changed, leaf);
    assertions::error(
        seal.verify(source, &branches, &changed),
        "bytes drifted after validation",
    )
}
