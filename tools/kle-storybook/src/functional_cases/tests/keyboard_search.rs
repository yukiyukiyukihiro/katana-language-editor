use super::{CaseFixture, TestResult};
use crate::functional_cases::{FIRST_MATCH_RANGE, SECOND_MATCH_RANGE};
use crate::functional_run::FunctionalRunState;
use egui::{Key, Modifiers};

mod fixture;
use fixture::{
    THIRD_MATCH_RANGE, expect_empty, expect_query_focus, expect_unchanged, focus_editor_at_end,
    navigate, press, primary,
};

const FORWARD_NAVIGATION: &[(usize, (usize, usize))] = &[
    (1, FIRST_MATCH_RANGE),
    (2, SECOND_MATCH_RANGE),
    (0, THIRD_MATCH_RANGE),
];
const REVERSE_NAVIGATION: &[(usize, (usize, usize))] = &[
    (2, SECOND_MATCH_RANGE),
    (1, FIRST_MATCH_RANGE),
    (0, THIRD_MATCH_RANGE),
];

#[test]
fn enter_moves_next_and_wraps() -> TestResult {
    navigate(Key::Enter, Modifiers::default(), FORWARD_NAVIGATION)
}

#[test]
fn shift_enter_moves_previous_and_wraps() -> TestResult {
    navigate(Key::Enter, Modifiers::SHIFT, REVERSE_NAVIGATION)
}

#[test]
fn arrow_down_moves_next_and_wraps_with_query_focus() -> TestResult {
    navigate(Key::ArrowDown, Modifiers::default(), FORWARD_NAVIGATION)
}

#[test]
fn arrow_up_moves_previous_and_wraps_with_query_focus() -> TestResult {
    navigate(Key::ArrowUp, Modifiers::default(), REVERSE_NAVIGATION)
}

#[test]
fn no_match_navigation_is_a_no_op() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    fixture.host.input_toolbar("search")?;
    fixture.host.input_query("absent")?;
    expect_empty(&fixture, "absent")?;
    for (key, modifiers) in [
        (Key::Enter, Modifiers::default()),
        (Key::Enter, Modifiers::SHIFT),
        (Key::ArrowDown, Modifiers::default()),
        (Key::ArrowUp, Modifiers::default()),
    ] {
        expect_query_focus(&mut fixture)?;
        press(&mut fixture, key, modifiers)?;
        expect_empty(&fixture, "absent")?;
    }
    Ok(())
}

#[test]
fn empty_query_navigation_is_a_no_op() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    fixture.host.input_toolbar("search")?;
    fixture.host.input_focus_accesskit("Find")?;
    expect_empty(&fixture, "")?;
    for (key, modifiers) in [
        (Key::Enter, Modifiers::default()),
        (Key::Enter, Modifiers::SHIFT),
        (Key::ArrowDown, Modifiers::default()),
        (Key::ArrowUp, Modifiers::default()),
    ] {
        expect_query_focus(&mut fixture)?;
        press(&mut fixture, key, modifiers)?;
        expect_empty(&fixture, "")?;
    }
    Ok(())
}

#[test]
fn opening_search_focuses_query_without_extra_focus_input() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    focus_editor_at_end(&mut fixture)?;
    fixture.host.input_toolbar("search")?;
    expect_query_focus(&mut fixture)?;
    fixture
        .host
        .input_events(vec![egui::Event::Text("x".into())])?;
    fixture::expect_x(&fixture, Some(0))?;
    expect_query_focus(&mut fixture)?;
    expect_unchanged(&fixture)
}

#[test]
fn primary_f_opens_then_closes_search() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    focus_editor_at_end(&mut fixture)?;
    press(&mut fixture, Key::F, primary())?;
    expect_empty(&fixture, "")?;
    expect_query_focus(&mut fixture)?;
    fixture
        .host
        .input_events(vec![egui::Event::Text("x".into())])?;
    fixture::expect_x(&fixture, Some(0))?;
    expect_unchanged(&fixture)?;
    press(&mut fixture, Key::F, primary())?;
    let search = fixture.host.observe_search()?;
    assert!(!search.visible, "second primary+F must close search");
    assert_eq!(search.query, "x");
    assert!(search.pending_scroll.is_none());
    expect_unchanged(&fixture)
}
