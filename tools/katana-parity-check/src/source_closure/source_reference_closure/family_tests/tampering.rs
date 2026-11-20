use super::support::{positive, proof_mutation, rejected, stored, with_fixture};

#[test]
fn foreign_owner_and_rehashed_guard_cannot_forge_a_source_family() -> Result<(), String> {
    with_fixture(|fixture, context| {
        positive(fixture, context)?;
        let mut owner = fixture.binding.clone();
        proof_mutation(&mut owner, |proof| {
            proof["commands"][0]["definition"]["resolved_owner"] = "ForeignAction".into();
            Ok(())
        })?;
        rejected(fixture, context, &owner)?;
        let mut guard = fixture.binding.clone();
        proof_mutation(&mut guard, rewrite_guard)?;
        rejected(fixture, context, &guard)
    })
}

fn rewrite_guard(proof: &mut serde_json::Value) -> Result<(), String> {
    let programs = proof["programs"].as_array_mut().ok_or("programs missing")?;
    let program = programs
        .iter_mut()
        .find(|p| p["id"] == "close_document")
        .ok_or("close missing")?;
    let nodes = program["nodes"].as_array_mut().ok_or("nodes missing")?;
    let node = nodes
        .iter_mut()
        .find(|n| n["kind"] == "condition")
        .ok_or("guard missing")?;
    node["raw"] = "true".into();
    node["site"]["excerpt_sha256"] = crate::source_closure::fingerprint::sha256_hex(b"true").into();
    Ok(())
}

#[test]
fn stored_43_input_mutation_is_rejected_even_after_metadata_rehash() -> Result<(), String> {
    with_fixture(|fixture, context| {
        positive(fixture, context)?;
        let mut binding = fixture.binding.clone();
        let family = stored(&mut binding)?;
        assert_eq!(family.inputs.files.len(), 43);
        let file = family
            .inputs
            .files
            .first_mut()
            .ok_or("missing fixed input")?;
        file.bytes.push(b' ');
        file.sha256 = crate::source_closure::fingerprint::sha256_raw_hex(&file.bytes);
        rejected(fixture, context, &binding)
    })
}

#[test]
fn family_cannot_be_relocated_to_a_foreign_requirement_or_sibling_reference() -> Result<(), String>
{
    with_fixture(|fixture, context| {
        positive(fixture, context)?;
        for foreign in ["requirement", "reference"] {
            let mut binding = fixture.binding.clone();
            let super::super::ReferenceClosureCapture::Captured(value) =
                &mut binding.reference_closure
            else {
                return Err("genuine capture missing".into());
            };
            let row = value
                .records
                .iter_mut()
                .find(|row| super::super::family::key::matches(&row.key))
                .ok_or("family row missing")?;
            if foreign == "requirement" {
                row.key.requirement_id = "replace.current".into();
            } else {
                row.key.short_reference.push_str(":Foreign::get");
            }
            rejected(fixture, context, &binding)?;
        }
        Ok(())
    })
}
