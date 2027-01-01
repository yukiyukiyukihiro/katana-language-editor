use super::{ACTION, DISPATCH, DOCUMENT, UPDATE, capture_text};
use crate::source_closure::fixed_reference::SdkSourceRoot;

const SOURCE_COUNT: usize = 4;

fn sources() -> Result<[String; SOURCE_COUNT], String> {
    let sdk = SdkSourceRoot::open_default()?;
    [UPDATE, ACTION, DISPATCH, DOCUMENT]
        .map(|path| String::from_utf8(sdk.read(path)?).map_err(|error| error.to_string()))
        .into_iter()
        .collect::<Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| "save route source count changed".into())
}

#[test]
fn resolves_native_override_through_save_handler() -> Result<(), String> {
    let [update, action, dispatch, document] = sources()?;
    let evidence = serde_json::to_value(capture_text(&update, &action, &dispatch, &document)?)
        .map_err(|error| error.to_string())?;
    for (key, expected) in [
        ("frame", "self.pending_action = native_action"),
        ("take_action", "AppAction::None"),
        ("process_action", "self.dispatch_action"),
        ("save_arm", "AppAction::SaveDocument"),
        ("save_handler", ".save_document("),
    ] {
        let statements = evidence[key]["ordered_statements"]
            .as_array()
            .ok_or("missing ordered statements")?;
        assert!(statements.iter().any(|statement| {
            statement["raw"]
                .as_str()
                .is_some_and(|raw| raw.contains(expected))
        }));
    }
    Ok(())
}

fn changed(source: &str, old: &str, new: &str) -> String {
    assert!(source.contains(old));
    source.replacen(old, new, 1)
}

#[test]
fn rejects_dispatch_order_and_save_effect_changes() -> Result<(), String> {
    let [update, action, dispatch, document] = sources()?;
    let changed_update = changed(&update, "!matches!(native_action", "matches!(native_action");
    assert!(capture_text(&changed_update, &action, &dispatch, &document).is_err());
    let changed_action = changed(&action, "AppAction::None)", "AppAction::SaveDocument)");
    assert!(capture_text(&update, &changed_action, &dispatch, &document).is_err());
    for replacement in [
        "AppAction::SaveDocument if false => self.handle_save_document(),",
        "_ => (), AppAction::SaveDocument => self.handle_save_document(),",
    ] {
        let changed_dispatch = changed(
            &dispatch,
            "AppAction::SaveDocument => self.handle_save_document(),",
            replacement,
        );
        assert!(capture_text(&update, &action, &changed_dispatch, &document).is_err());
    }
    let changed_document = changed(&document, ".save_document(&mut", ".skip_document(&mut");
    assert!(capture_text(&update, &action, &dispatch, &changed_document).is_err());
    Ok(())
}
