use super::super::{
    SCHEMA,
    model::{ReferenceClosureCapture, SourceDisposition, SubjectRelation},
};
use super::support::{positive, rejected, stored, with_fixture};

#[test]
fn genuine_sdk_and_embedded_close_only_the_eighth_source_reference() -> Result<(), String> {
    with_fixture(|fixture, context| {
        let before = raw_snapshot(&fixture.binding)?;
        positive(fixture, context)?;
        let validated = fixture.validated(context)?;
        let reference = validated.source_reference()?;
        assert_eq!(reference.value.schema, SCHEMA);
        assert_eq!(reference.value.records.len(), 8);
        assert!(reference.residuals().is_empty());
        assert_family_record(reference)?;
        assert_eq!(fixture.binding.t2.unresolved.len(), 8);
        assert_eq!(fixture.binding.t2.unbound_branches.len(), 7659);
        assert_eq!(fixture.binding.structured.candidates.len(), 182);
        assert!(
            !fixture
                .binding
                .source_completeness_with_reference(reference)?
                .is_empty()
        );
        assert_eq!(before, raw_snapshot(&fixture.binding)?);
        Ok(())
    })
}

fn assert_family_record(reference: &super::super::ValidatedReferenceClosure) -> Result<(), String> {
    assert_proof_population(reference)?;
    assert_family_relation(reference);
    assert_eq!(
        reference
            .value
            .records
            .iter()
            .map(|row| row.edges.len())
            .sum::<usize>(),
        12
    );
    Ok(())
}

fn raw_snapshot(
    binding: &crate::source_closure::canonical_leaf_binding::CanonicalLeafBindingEvidence,
) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&(&binding.t2, &binding.t3, &binding.structured)).map_err(|e| e.to_string())
}

fn assert_proof_population(
    reference: &super::super::ValidatedReferenceClosure,
) -> Result<(), String> {
    let family =
        super::super::family::stored(&reference.value).map_err(|error| error.to_string())?;
    assert_eq!(family.inputs.files.len(), 43);
    let proof: serde_json::Value =
        serde_json::from_str(&family.proof_json).map_err(|e| e.to_string())?;
    assert_eq!(
        proof["commands"]
            .as_array()
            .ok_or("commands missing")?
            .len(),
        6
    );
    assert_eq!(
        proof["programs"]
            .as_array()
            .ok_or("programs missing")?
            .len(),
        29
    );
    Ok(())
}

fn assert_family_relation(reference: &super::super::ValidatedReferenceClosure) {
    let rows = reference
        .value
        .records
        .iter()
        .filter(|row| {
            matches!(
                row.disposition,
                SourceDisposition::StaticCommandFamilyVerified { .. }
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(rows.len(), 1);
    assert!(
        rows[0]
            .subjects
            .iter()
            .any(|subject| matches!(subject.relation, SubjectRelation::ExactStaticCommandOrigin))
    );
}

#[test]
fn every_missing_command_is_rejected_after_a_genuine_all_six_positive() -> Result<(), String> {
    with_fixture(|fixture, context| {
        positive(fixture, context)?;
        for index in 0..6 {
            let mut binding = fixture.binding.clone();
            super::support::proof_mutation(&mut binding, |proof| {
                let commands = proof["commands"].as_array_mut().ok_or("commands missing")?;
                assert_eq!(commands.len(), 6);
                commands.remove(index);
                Ok(())
            })?;
            rejected(fixture, context, &binding)?;
        }
        Ok(())
    })
}

#[test]
fn unknown_schemas_old_source_revision_and_empty_missing_reason_are_not_upgraded()
-> Result<(), String> {
    with_fixture(|fixture, context| {
        positive(fixture, context)?;
        for schema in ["kle.source-reference-closure.v1", "foreign.v2"] {
            let mut binding = fixture.binding.clone();
            if let ReferenceClosureCapture::Captured(value) = &mut binding.reference_closure {
                value.schema = schema.into();
            }
            rejected(fixture, context, &binding)?;
        }
        let mut binding = fixture.binding.clone();
        binding.source_analysis_revision = "kle.source-analysis.v10-source-reference".into();
        rejected(fixture, context, &binding)?;
        let mut binding = fixture.binding.clone();
        binding.reference_closure = ReferenceClosureCapture::NotCaptured { reason: " ".into() };
        rejected(fixture, context, &binding)?;
        let mut binding = fixture.binding.clone();
        stored(&mut binding)?.schema = "foreign-family.v1".into();
        rejected(fixture, context, &binding)
    })
}
