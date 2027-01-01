use super::{CaseFixture, FunctionalRunState, Key, Modifiers, TestResult};
use crate::functional_cases::{
    ExpectedDocument, ExpectedSearch, FIRST_MATCH_RANGE, ORIGINAL, SECOND_MATCH_RANGE,
};
use egui::accesskit::{Action, Role, TreeId};

pub(super) const THIRD_MATCH_RANGE: (usize, usize) = (0, 3);
const NAVIGATION_QUERY: &str = "日|x";
const NAVIGATION_MATCH_RANGES: &[(usize, usize)] =
    &[THIRD_MATCH_RANGE, FIRST_MATCH_RANGE, SECOND_MATCH_RANGE];

pub(super) fn primary() -> Modifiers {
    Modifiers {
        command: true,
        mac_cmd: cfg!(target_os = "macos"),
        ctrl: !cfg!(target_os = "macos"),
        ..Modifiers::default()
    }
}

pub(super) fn press(fixture: &mut CaseFixture, key: Key, modifiers: Modifiers) -> TestResult {
    let mut input = FunctionalRunState::input();
    input.events = FunctionalRunState::key(key, modifiers);
    fixture.host.input_frame(input, |_| Ok(()))?;
    Ok(())
}

pub(super) fn focus_editor_at_end(fixture: &mut CaseFixture) -> TestResult {
    fixture.host.input_focus_text()?;
    /* WHY: 下矢印は表示行を移動するため、末尾改行の後ろは全選択の終端から確定する。 */
    press(fixture, Key::A, primary())?;
    fixture.host.expect_document(
        "select through the final newline before search",
        &fixture.root,
        ExpectedDocument::SELECTED,
    )?;
    press(fixture, Key::ArrowRight, Modifiers::NONE)?;
    expect_unchanged(fixture)
}

pub(super) fn expect_unchanged(fixture: &CaseFixture) -> TestResult {
    fixture.host.expect_document(
        "search keyboard preserves document and history",
        &fixture.root,
        ExpectedDocument::INITIAL,
    )?;
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    fixture.assert_owner()
}

pub(super) fn expect_x(fixture: &CaseFixture, active: Option<usize>) -> TestResult {
    fixture.host.expect_search(
        "keyboard search x",
        ExpectedSearch {
            query: "x",
            replacement: "",
            regex: false,
            ranges: Some(&[FIRST_MATCH_RANGE, SECOND_MATCH_RANGE]),
            active,
            invalid: false,
        },
    )?;
    Ok(())
}

pub(super) fn expect_empty(fixture: &CaseFixture, query: &'static str) -> TestResult {
    fixture.host.expect_search(
        "keyboard search without matches",
        ExpectedSearch {
            query,
            replacement: "",
            regex: false,
            ranges: Some(&[]),
            active: None,
            invalid: false,
        },
    )?;
    assert!(fixture.host.observe_search()?.pending_scroll.is_none());
    expect_unchanged(fixture)
}

pub(super) fn expect_query_focus(fixture: &mut CaseFixture) -> TestResult {
    let frame = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let update = frame.accesskit.ok_or("missing search AccessKit update")?;
    assert_query_focus(&update);
    Ok(())
}

fn assert_query_focus(update: &egui::accesskit::TreeUpdate) {
    assert_eq!(update.tree_id, TreeId::ROOT);
    let targets: Vec<_> = update
        .nodes
        .iter()
        .filter(|(_, node)| {
            node.role() == Role::TextInput
                && node.label() == Some("Find")
                && node.supports_action(Action::Focus)
                && !node.is_disabled()
                && !node.is_hidden()
        })
        .map(|(id, _)| *id)
        .collect();
    assert_eq!(
        targets.len(),
        1,
        "expected one public Find input; focus={:?}, targets={targets:?}",
        update.focus
    );
    assert_eq!(
        targets.first(),
        Some(&update.focus),
        "Find must own focus after search opens; targets={targets:?}, actual_focus={:?}",
        update.focus
    );
}

fn expect_navigation(fixture: &CaseFixture, active: usize) -> TestResult {
    fixture.host.expect_search(
        "three-match keyboard navigation",
        ExpectedSearch {
            query: NAVIGATION_QUERY,
            replacement: "",
            regex: true,
            ranges: Some(NAVIGATION_MATCH_RANGES),
            active: Some(active),
            invalid: false,
        },
    )?;
    Ok(())
}

pub(super) fn navigate(
    key: Key,
    modifiers: Modifiers,
    expected: &[(usize, (usize, usize))],
) -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    fixture.host.input_toolbar("search")?;
    fixture.host.input_search_control("kle.search:use-regex")?;
    fixture.host.input_query(NAVIGATION_QUERY)?;
    expect_navigation(&fixture, 0)?;
    expect_unchanged(&fixture)?;
    expect_query_focus(&mut fixture)?;
    for &(active, (start, end)) in expected {
        /* WHY: 固定版singleline TextEditはEnterでfocusを失うため、矢印のfocus条件をEnterへ流用しない。 */
        if key != Key::Enter {
            expect_query_focus(&mut fixture)?;
        }
        press(&mut fixture, key, modifiers)?;
        expect_navigation(&fixture, active)?;
        fixture.host.expect_scroll_range(start, end)?;
        expect_unchanged(&fixture)?;
    }
    Ok(())
}
