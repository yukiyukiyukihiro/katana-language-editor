use super::{DELIVERY, TAKE, delivery, fixed_text};
use crate::source_closure::fixed_reference::fixed_reference_root;

#[test]
fn rejects_leaving_the_pending_range_in_the_host() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let spec = DELIVERY.first().ok_or("missing single-pane source")?;
    let source = fixed_text(root, spec.path)?;
    assert!(source.contains(TAKE));
    assert!(delivery(spec, &source.replacen(TAKE, "app.pending_editor_cursor", 1)).is_err());
    Ok(())
}
