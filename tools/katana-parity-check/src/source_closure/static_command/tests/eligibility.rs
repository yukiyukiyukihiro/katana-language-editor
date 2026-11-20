use super::{VerifiedSourceBytes, pins, registration};

pub(super) fn check_file_save(
    bytes: &VerifiedSourceBytes,
    file: &[super::super::model::OrderedRegistration],
) -> Result<(), String> {
    assert!(
        file.iter()
            .map(|row| row.id.as_str())
            .eq(registration::FILE_IDS)
    );
    let [_, _, _, save, _, _] = file else {
        return Err("expected six commands".into());
    };
    assert_eq!(save.inventory_index, 4);
    let site = save.fields.get("action");
    let Some(site) = site else {
        return Err("missing save action field".into());
    };
    let text = bytes.text(pins::FILE_COMMANDS)?;
    assert_eq!(
        text.get(site.bytes.start..site.bytes.end),
        Some("AppAction::SaveDocument")
    );
    assert_eq!((site.start_line, site.start_column), (41, 24));
    assert_eq!((site.end_line, site.end_column), (41, 47));
    Ok(())
}
