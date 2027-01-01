use super::{SHORTCUTS, capture};
use crate::source_closure::fixed_reference::SdkSourceRoot;

fn shortcuts() -> Result<String, String> {
    String::from_utf8(SdkSourceRoot::open_default()?.read(SHORTCUTS)?)
        .map_err(|error| error.to_string())
}

#[test]
fn captures_fixed_selection_and_consumption_statements() -> Result<(), String> {
    let evidence = capture(&shortcuts()?)?;
    let selection = &evidence.registered_action_selection.ordered_statements;
    assert!(
        selection
            .iter()
            .any(|statement| statement.raw.contains("break;"))
    );
    let consumption = &evidence.input_consumption.ordered_statements;
    assert!(
        consumption
            .last()
            .is_some_and(|statement| statement.raw.contains("i.consume_shortcut"))
    );
    Ok(())
}

#[test]
fn rejects_changed_ordering_and_first_match_semantics() -> Result<(), String> {
    let source = shortcuts()?;
    for (old, new) in [
        (
            "count_mods(b).cmp(&count_mods(a))",
            "count_mods(a).cmp(&count_mods(b))",
        ),
        ("                break;", "                continue;"),
        ("ShortcutKeyOps::editor_keeps_shortcut(&parsed)", "true"),
    ] {
        assert!(source.contains(old));
        assert!(capture(&source.replacen(old, new, 1)).is_err());
    }
    Ok(())
}
