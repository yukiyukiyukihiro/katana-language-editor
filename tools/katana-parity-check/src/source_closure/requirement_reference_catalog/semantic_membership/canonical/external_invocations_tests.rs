use super::super::super::{
    ValidationContext, model::CanonicalMembershipEvidence, tests::OpenFixture,
};
use super::{
    CURSOR_EDITOR_ORDINAL, CURSOR_REQUIREMENT, EDITOR_FILE, TAB_CALL_ORDINAL, TAB_FILE_ORDINAL,
    TAB_REQUIREMENT, reviewed_cursor_source, reviewed_tab_source,
};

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
        Some(EDITOR_FILE)
    );
    assert_changed_references_are_rejected(row, call)
}

#[test]
fn cursor_show_requires_the_fixed_editor_reference() -> Result<(), String> {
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
        .find(|row| row.requirement_id == CURSOR_REQUIREMENT)
        .ok_or("missing cursor requirement")?;
    let editor = row
        .occurrences
        .get(CURSOR_EDITOR_ORDINAL)
        .ok_or("missing editor reference")?;
    assert_eq!(
        reviewed_cursor_source(row, editor).map(|file| file.path),
        Some(EDITOR_FILE.into())
    );
    let mut changed = row.clone();
    changed.raw_row.push(' ');
    assert!(reviewed_cursor_source(&changed, editor).is_none());
    assert!(reviewed_cursor_source(row, &row.occurrences[0]).is_none());
    Ok(())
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
