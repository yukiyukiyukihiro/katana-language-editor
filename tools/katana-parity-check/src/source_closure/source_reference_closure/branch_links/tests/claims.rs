#![cfg(test)]

use super::super::{Qualification, Relation};
use super::{
    assertions,
    fixture::{self, Case},
};

pub(super) fn metadata(case: &Case<'_>) -> Result<(), String> {
    let index = fixture::execution(case)?;
    let mutations: &[fn(&mut Relation)] = &[
        |row| row.branch_id.push('x'),
        |row| row.raw_identity.push('x'),
        |row| row.branch_identity.push('x'),
        |row| row.edge_identity.push('x'),
        |row| row.owner.push('x'),
        |row| row.kind.push('x'),
        |row| row.span.push('x'),
    ];
    for mutation in mutations {
        assertions::claims(case, 1, "identity/order", |rows| {
            mutation(&mut rows[index]);
            Ok(1)
        })?;
    }
    super::parents::metadata(case)
}

pub(super) fn support_target(case: &Case<'_>) -> Result<(), String> {
    let support = fixture::support(case)?;
    let target = production_for(case)?;
    assertions::claims(case, 1, "role differs", |rows| {
        rows[target].qualification = rows[support].qualification.clone();
        Ok(1)
    })?;
    assertions::claims(case, 1, "identity/order", |rows| {
        rows[support].owner = "tests::openable_files_accept_html_and_htm_paths".into();
        Ok(1)
    })
}

fn production_for(case: &Case<'_>) -> Result<usize, String> {
    let matches = case
        .reference
        .branch_links
        .rows
        .iter()
        .enumerate()
        .filter(|(_, row)| {
            row.owner == "impl::append_extensions"
                && case.fixture.binding.t2.unbound_branches[row.ordinal].file
                    == super::super::test_support::PATH
                && row.kind == "for"
        })
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    match matches.as_slice() {
        [index] => Ok(*index),
        _ => Err("exact production for fixture absent".into()),
    }
}

pub(super) fn occurrence(case: &Case<'_>) -> Result<(), String> {
    let index = fixture::execution(case)?;
    assertions::claims(case, 1, "identity/order", |rows| {
        let original = rows[index]
            .occurrence_identity
            .as_ref()
            .ok_or("actual occurrence missing")?;
        rows[index].occurrence_identity = Some(format!("{original}foreign-ordered-occurrence"));
        Ok(1)
    })?;
    super::parents::occurrence(case)
}

pub(super) fn population(case: &Case<'_>) -> Result<(), String> {
    let index = fixture::execution(case)?;
    assertions::claims(case, 1, "population differs", |rows| {
        rows.remove(index);
        Ok(1)
    })?;
    assertions::claims(case, 1, "population differs", |rows| {
        rows.push(rows[index].clone());
        Ok(1)
    })?;
    assertions::claims(case, 2, "identity/order", |rows| {
        let second = fixture::support(case)?;
        assert_ne!(index, second);
        rows.swap(index, second);
        Ok(2)
    })
}

pub(super) fn all_support(case: &Case<'_>) -> Result<(), String> {
    let support = fixture::support(case)?;
    assertions::claims(case, fixture::RAW_UNBOUND, "role differs", |rows| {
        for row in rows.iter_mut() {
            row.qualification = Qualification::TestSourceSupportOpen {
                proof: "forged blanket support is not checked source".into(),
            };
        }
        assert_ne!(rows[support], case.reference.branch_links.rows[support]);
        Ok(rows.len())
    })
}
