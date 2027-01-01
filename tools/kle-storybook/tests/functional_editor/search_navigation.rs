use katana_ui_core::text_surface::TextSurfaceEvent;
use kle_storybook_host::DocumentState;

use super::support::Session;
use super::support::input;

pub(super) fn assert_navigation_result(
    session: &mut Session,
    summary: &str,
    before: &DocumentState,
    event_start: usize,
) -> Result<(), String> {
    session.frame(input(Vec::new()), |_| {})?;
    session.accessibility().assert_status(summary)?;
    if &session.state() != before {
        return Err(format!(
            "search navigation changed document state: before={before:?}, after={:?}",
            session.state()
        ));
    }
    assert_scroll_acknowledgement(session, event_start)?;
    assert_idle_has_no_scroll_result(session)?;
    if &session.state() != before {
        return Err("idle search reprojection changed document state".into());
    }
    session.accessibility().assert_status(summary)
}

fn assert_idle_has_no_scroll_result(session: &mut Session) -> Result<(), String> {
    let event_count = session.forwarder.text_history.len();
    session.frame(input(Vec::new()), |_| {})?;
    if session.forwarder.text_history[event_count..]
        .iter()
        .any(|event| {
            matches!(
                event,
                TextSurfaceEvent::ScrollRequestAcknowledged(_)
                    | TextSurfaceEvent::ScrollRequestRejected { .. }
            )
        })
    {
        return Err("idle reprojection duplicated a scroll acknowledgement".into());
    }
    Ok(())
}

fn assert_scroll_acknowledgement(session: &Session, start: usize) -> Result<(), String> {
    let events = &session.forwarder.text_history[start..];
    let acknowledgements = acknowledged(events);
    let rejected = events
        .iter()
        .filter(|event| matches!(event, TextSurfaceEvent::ScrollRequestRejected { .. }))
        .count();
    if acknowledgements.len() != 1 || rejected != 0 {
        return Err(format!(
            "navigation scroll result differed: acknowledgements={}, rejected={rejected}, events={events:?}",
            acknowledgements.len()
        ));
    }
    assert_new_acknowledgement(session, start, acknowledgements[0])
}

fn acknowledged(
    events: &[TextSurfaceEvent],
) -> Vec<&katana_ui_core::text_surface::TextSurfaceScrollRequestAcknowledgement> {
    events
        .iter()
        .filter_map(|event| match event {
            TextSurfaceEvent::ScrollRequestAcknowledged(ack) => Some(ack),
            _ => None,
        })
        .collect()
}

fn assert_new_acknowledgement(
    session: &Session,
    start: usize,
    acknowledgement: &katana_ui_core::text_surface::TextSurfaceScrollRequestAcknowledgement,
) -> Result<(), String> {
    let earlier_tokens: Vec<_> = session.forwarder.text_history[..start]
        .iter()
        .filter_map(|event| match event {
            TextSurfaceEvent::ScrollRequestAcknowledged(ack) => Some(&ack.token),
            _ => None,
        })
        .collect();
    let bounds = acknowledgement.target_bounds;
    if acknowledgement.token.as_str().is_empty()
        || bounds.is_none_or(|bounds| bounds.width == 0 || bounds.height == 0)
        || earlier_tokens.contains(&&acknowledgement.token)
    {
        return Err(format!(
            "navigation acknowledgement omitted token or target bounds: {acknowledgement:?}"
        ));
    }
    Ok(())
}
