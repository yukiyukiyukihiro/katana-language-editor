use super::{BULK_CLOSE_ACTIONS, bulk_close_route};

#[test]
fn rejects_non_bulk_close_action() {
    assert!(
        matches!(bulk_close_route("CloseDocument"), Err(error) if error.contains("unsupported bulk-close action"))
    );
}

#[test]
fn selects_each_exact_bulk_close_route() -> Result<(), String> {
    for action in BULK_CLOSE_ACTIONS {
        let route = bulk_close_route(action)?;
        assert_eq!(route.action, *action);
    }
    Ok(())
}
