use super::super::super::{
    ValidationContext, model::CanonicalMembershipEvidence, tests::OpenFixture,
};
use super::{TAB_CALL_ORDINAL, TAB_FILE, TAB_FILE_ORDINAL, TAB_REQUIREMENT, reviewed_tab_source};

#[test]
fn tab_call_requires_the_fixed_same_row_reference_and_file_identity() -> Result<(), String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let CanonicalMembershipEvidence::Captured { catalog } = &fixture.binding.semantic_memberships
    else {
        return Err("missing captured source references".into());
    };
    let row = catalog
        .references
        .rows
        .iter()
        .find(|row| row.requirement_id == TAB_REQUIREMENT)
        .ok_or("missing Tab requirement")?;
    let call = row
        .occurrences
        .get(TAB_CALL_ORDINAL)
        .ok_or("missing Tab call reference")?;
    assert_eq!(
        reviewed_tab_source(row, call).map(|file| file.path.as_str()),
        Some(TAB_FILE)
    );
    assert_changed_references_are_rejected(row, call)
}

fn assert_changed_references_are_rejected(
    row: &crate::source_closure::requirement_reference_catalog::model::RequirementRow,
    call: &crate::source_closure::requirement_reference_catalog::model::Occurrence,
) -> Result<(), String> {
    let mut changed = row.clone();
    changed.raw_row.push(' ');
    assert!(reviewed_tab_source(&changed, call).is_none());
    let mut changed = row.clone();
    changed.occurrences[TAB_FILE_ORDINAL]
        .file
        .as_mut()
        .ok_or("missing source")?
        .sha256
        .push('0');
    assert!(reviewed_tab_source(&changed, call).is_none());
    Ok(())
}
