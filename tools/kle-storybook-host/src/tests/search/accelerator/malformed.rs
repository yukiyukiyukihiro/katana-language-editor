use super::{HostError, ToolbarEvent, dispatch, host, pair, plain};
use katana_ui_core::molecule::toolbar::{KeyCombo, KeyModifier};

fn marker(action: &str, combo: KeyCombo) -> ToolbarEvent {
    ToolbarEvent::AcceleratorTriggered {
        action_id: action.into(),
        combo,
    }
}

#[test]
fn unit_orphan_marker_is_inert_and_never_crosses_batches() -> Result<(), HostError> {
    let host = host()?;
    dispatch(&host, plain(&host))?;
    let shared = host.shared();
    shared.borrow_mut().search_navigation.activate(&(4..7))?;
    let before = shared.borrow().clone();
    dispatch(
        &host,
        vec![marker("search", KeyCombo::command_or_control("f"))],
    )?;
    let after = shared.borrow();
    assert_eq!(after.search_visible, before.search_visible);
    assert_eq!(after.search_results, before.search_results);
    assert_eq!(after.active_match, before.active_match);
    assert_eq!(
        after.search_navigation.pending(),
        before.search_navigation.pending()
    );
    drop(after);
    dispatch(&host, plain(&host))?;
    assert!(shared.borrow().search_visible);
    Ok(())
}

#[test]
fn unit_wrong_combos_and_different_marker_action_keep_plain_open() -> Result<(), HostError> {
    let combos = [
        KeyCombo::command_or_control("g"),
        KeyCombo::new("f", Vec::new()),
        KeyCombo::new("f", vec![KeyModifier::Control]),
        KeyCombo::new("f", vec![KeyModifier::Command]),
        KeyCombo::new("f", vec![KeyModifier::CommandOrControl, KeyModifier::Shift]),
        KeyCombo::new("f", vec![KeyModifier::CommandOrControl, KeyModifier::Alt]),
    ];
    for combo in combos {
        assert_plain_after_marker(marker("search", combo))?;
    }
    assert_plain_after_marker(marker("undo", KeyCombo::command_or_control("f")))
}

fn assert_plain_after_marker(marker: ToolbarEvent) -> Result<(), HostError> {
    let host = host()?;
    dispatch(&host, plain(&host))?;
    let mut events = vec![marker];
    events.extend(plain(&host));
    dispatch(&host, events)?;
    assert!(host.shared().borrow().search_visible);
    Ok(())
}

#[test]
fn unit_intervening_lifecycle_breaks_pair_without_consuming_activation() -> Result<(), HostError> {
    let host = host()?;
    dispatch(&host, plain(&host))?;
    let events = vec![
        marker("search", KeyCombo::command_or_control("f")),
        ToolbarEvent::OverflowOpened,
        ToolbarEvent::CommandActivated {
            action_id: "search".into(),
        },
    ];
    dispatch(&host, events)?;
    assert!(host.shared().borrow().search_visible);
    Ok(())
}

#[test]
fn unit_unrelated_next_command_is_applied_and_origin_expires() -> Result<(), HostError> {
    let host = host()?;
    dispatch(&host, plain(&host))?;
    let mut expected = host.shared().borrow().clone();
    expected.undo()?;
    let events = vec![
        marker("search", KeyCombo::command_or_control("f")),
        ToolbarEvent::CommandActivated {
            action_id: "undo".into(),
        },
        ToolbarEvent::CommandActivated {
            action_id: "search".into(),
        },
    ];
    dispatch(&host, events)?;
    assert_eq!(host.shared().borrow().snapshot(), expected.snapshot());
    assert_eq!(host.state().undo_len, expected.history.undo_len());
    assert!(host.shared().borrow().search_visible);
    Ok(())
}

#[test]
fn unit_orphan_followed_by_real_pair_does_not_swallow_pair() -> Result<(), HostError> {
    let host = host()?;
    dispatch(&host, plain(&host))?;
    let mut events = vec![marker("search", KeyCombo::command_or_control("f"))];
    events.extend(pair(&host));
    dispatch(&host, events)?;
    assert!(!host.shared().borrow().search_visible);
    Ok(())
}

#[test]
fn unit_reversed_pair_leaves_plain_open_and_no_future_origin() -> Result<(), HostError> {
    let host = host()?;
    let mut events = plain(&host);
    events.push(marker("search", KeyCombo::command_or_control("f")));
    dispatch(&host, events)?;
    assert!(host.shared().borrow().search_visible);
    dispatch(&host, plain(&host))?;
    assert!(host.shared().borrow().search_visible);
    Ok(())
}

#[test]
fn unit_unrelated_unknown_next_command_is_not_consumed() -> Result<(), HostError> {
    let host = host()?;
    let document = host.state();
    let events = vec![
        marker("search", KeyCombo::command_or_control("f")),
        ToolbarEvent::CommandActivated {
            action_id: "unknown".into(),
        },
    ];
    assert!(matches!(
        dispatch(&host, events),
        Err(HostError::UnsupportedEvent)
    ));
    assert_eq!(host.state(), document);
    assert!(!host.shared().borrow().search_visible);
    Ok(())
}
