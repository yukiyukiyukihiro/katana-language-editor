#![cfg(test)]

use super::TestResult;
use super::root_navigation::RootCase;

#[test]
fn public_root_pointer_selects_tabs_from_text_and_empty_body() -> TestResult {
    for (active, label, expected) in [(Some(0), "b.md", 2), (None, "a.md", 0)] {
        let mut case = RootCase::new(active)?;
        case.click_button(label)?;
        case.verify_selection(Some(expected))?;
    }
    Ok(())
}
