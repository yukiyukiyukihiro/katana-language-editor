use crate::{LeaseProvider, projection::EventBatch};
use katana_ui_core::{
    molecule::structured::SearchNavigationDirection as Direction,
    text_surface::{
        TextSurfaceEvent, TextSurfaceFocusRequestAcknowledgement, TextSurfaceFocusRequestToken,
        TextSurfaceScrollRequestAcknowledgement, TextSurfaceScrollRequestToken,
    },
};
use std::error::Error;

#[path = "search_navigation_notice/fixture.rs"]
mod fixture;
use fixture::NoticeFixture;

type TestResult<T = ()> = Result<T, Box<dyn Error>>;

#[test]
fn next_success_clears_real_save_rejection_without_changing_document() -> TestResult {
    assert_navigation(Direction::Next, 1, 8..13)
}

#[test]
fn previous_success_clears_real_save_rejection_without_changing_document() -> TestResult {
    assert_navigation(Direction::Previous, 2, 16..21)
}

fn assert_navigation(
    direction: Direction,
    index: usize,
    range: std::ops::Range<usize>,
) -> TestResult {
    let fixture = NoticeFixture::new()?;
    fixture.reject_save()?;
    let before = fixture.host.state();
    fixture.dispatch(NoticeFixture::navigation(direction))?;
    assert_eq!(fixture.host.last_effect_error(), None);
    fixture.assert_status("Ready");
    fixture.assert_preserved(&before)?;
    fixture.assert_navigation(index, range)
}

#[test]
fn focus_acknowledgement_alone_preserves_save_rejection() -> TestResult {
    let event =
        TextSurfaceEvent::FocusRequestAcknowledged(TextSurfaceFocusRequestAcknowledgement {
            token: TextSurfaceFocusRequestToken::new("notice.focus"),
            focused: true,
        });
    assert_lifecycle(event)
}

#[test]
fn scroll_acknowledgement_alone_preserves_save_rejection() -> TestResult {
    let event =
        TextSurfaceEvent::ScrollRequestAcknowledged(TextSurfaceScrollRequestAcknowledgement {
            token: TextSurfaceScrollRequestToken::new("notice.scroll"),
            target_bounds: None,
            scroll_x: 0,
            scroll_y: 42,
        });
    assert_lifecycle(event)
}

fn assert_lifecycle(event: TextSurfaceEvent) -> TestResult {
    let fixture = NoticeFixture::new()?;
    let notice = fixture.reject_save()?;
    let before = fixture.host.state();
    let mut batch = NoticeFixture::empty_batch();
    batch.text.push(event);
    fixture.dispatch(batch)?;
    assert_eq!(
        fixture.host.last_effect_error().as_deref(),
        Some(notice.as_str())
    );
    fixture.assert_status(&notice);
    fixture.assert_preserved(&before)
}

#[test]
fn later_save_failure_rolls_back_navigation_and_retains_rejection() -> TestResult {
    let fixture = NoticeFixture::new()?;
    let notice = fixture.reject_save()?;
    let before = fixture.host.state();
    let mut batch = NoticeFixture::navigation(Direction::Next);
    batch.toolbar.push(NoticeFixture::command("save"));
    fixture.dispatch(batch)?;
    assert_eq!(
        fixture.host.last_effect_error().as_deref(),
        Some(notice.as_str())
    );
    fixture.assert_status(&notice);
    fixture.assert_preserved(&before)?;
    fixture.assert_no_navigation();
    Ok(())
}

#[test]
fn stale_document_batch_is_rejected_without_clearing_failure() -> TestResult {
    let fixture = NoticeFixture::new()?;
    let stale = fixture.effect(NoticeFixture::navigation(Direction::Next));
    fixture.edit("alpha / alpha / alpha\nchanged")?;
    fixture.reject_save()?;
    let before = fixture.host.state();
    assert!(stale.consume_once().is_err());
    let notice = fixture
        .host
        .last_effect_error()
        .ok_or("missing stale failure")?;
    assert!(notice.starts_with("stale host revision:"));
    fixture.assert_status(&notice);
    fixture.assert_preserved(&before)?;
    fixture.assert_no_navigation();
    Ok(())
}

#[test]
fn stale_projection_batch_is_rejected_without_clearing_failure() -> TestResult {
    let fixture = NoticeFixture::new()?;
    fixture.reject_save()?;
    let stale = fixture.effect(NoticeFixture::navigation(Direction::Previous));
    let mut provider = LeaseProvider::new(fixture.host.clone());
    drop(provider.advance_revision()?);
    let before = fixture.host.state();
    assert!(stale.consume_once().is_err());
    let notice = fixture
        .host
        .last_effect_error()
        .ok_or("missing stale failure")?;
    assert_eq!(notice, "KUC rejected a stale projection lease");
    fixture.assert_status(&notice);
    fixture.assert_preserved(&before)?;
    fixture.assert_no_navigation();
    Ok(())
}
