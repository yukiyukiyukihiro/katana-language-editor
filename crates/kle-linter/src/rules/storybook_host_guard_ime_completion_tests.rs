#![cfg(test)]

use super::scan_host_source;
use std::io;

const LEGACY_COMMIT: &str =
    "#![cfg(test)]\nfn drive() { let _ = egui::ImeEvent::Commit(\"かな\".into()); }";
const LEGACY_DISABLED: &str = "#![cfg(test)]\nfn drive() { let _ = egui::ImeEvent::Disabled; }";

const COMMIT: &str = r#"
#![cfg(test)]
fn drive() {
    let _ = egui::Event::Ime(egui::ImeEvent::Commit("入力".into()));
}
"#;
const DISABLED: &str = r#"
#![cfg(test)]
fn drive() {
    let _ = egui::Event::Ime(egui::ImeEvent::Disabled);
}
"#;
const CANCEL: &str = r#"
#![cfg(test)]
fn drive() {
    let _ = egui::Event::Ime(egui::ImeEvent::Preedit {
        text: "".into(), active_range_chars: None,
    });
}
"#;
const ALIASED: &str = r#"
#![cfg(test)]
use egui::{Event as OsInput, ImeEvent as Composition};
fn drive() {
    let _ = OsInput::Ime(Composition::Commit("入力".into()));
}
"#;

#[test]
fn strict_driver_accepts_exact_ime_commit_tuple_input() -> io::Result<()> {
    assert_allowed(COMMIT)?;
    assert_allowed(LEGACY_COMMIT)
}

#[test]
fn strict_driver_rejects_deprecated_ime_disabled_unit_input() -> io::Result<()> {
    assert_allowed(COMMIT)?;
    assert_rejected(DISABLED)?;
    assert_rejected(LEGACY_DISABLED)?;
    assert_replacement_rejected(
        ALIASED,
        "Composition::Commit(\"入力\".into())",
        "Composition::Disabled",
    )
}

#[test]
fn strict_driver_accepts_exact_ime_cancel_preedit_input() -> io::Result<()> {
    assert_allowed(CANCEL)
}

#[test]
fn strict_driver_accepts_canonical_ime_completion_aliases() -> io::Result<()> {
    assert_allowed(ALIASED)
}

#[test]
fn strict_driver_keeps_ime_completion_negative_boundaries() -> io::Result<()> {
    for (old, new) in [
        ("#![cfg(test)]", ""),
        ("ImeEvent::Commit", "ImeEvent::Unknown"),
        ("ImeEvent::Commit", "ImeEvent::Enabled"),
        ("ImeEvent::Commit", "ImeEvent::DeleteSurrounding"),
        ("ImeEvent::Commit", "ImeEvent::Commit::forged"),
        ("Event::Ime", "Event::Copy"),
    ] {
        assert_replacement_rejected(COMMIT, old, new)?;
    }
    for (old, new) in [
        ("#![cfg(test)]", ""),
        ("ImeEvent::Preedit", "ImeEvent::Unknown"),
        ("ImeEvent::Preedit", "ImeEvent::Disabled::forged"),
    ] {
        assert_replacement_rejected(CANCEL, old, new)?;
    }
    assert_origin_boundaries()
}

fn assert_origin_boundaries() -> io::Result<()> {
    for (old, new) in [
        ("Event as OsInput", "Painter as OsInput"),
        ("ImeEvent as Composition", "Painter as Composition"),
        ("use egui::{", "use katana_language_editor_egui::egui::{"),
        ("fn drive()", "struct egui; fn drive()"),
    ] {
        assert_replacement_rejected(ALIASED, old, new)?;
    }
    for extra in [
        "use egui::Painter;",
        "use katana_language_editor_egui::egui::Painter as KucRootBindingReceipt;",
    ] {
        assert_allowed(COMMIT)?;
        assert_rejected(&format!("{COMMIT}\n{extra}"))?;
    }
    Ok(())
}

fn assert_replacement_rejected(source: &str, old: &str, new: &str) -> io::Result<()> {
    assert_allowed(source)?;
    assert_eq!(
        source.matches(old).count(),
        1,
        "declared mutation population"
    );
    let changed = source.replace(old, new);
    assert_ne!(changed, source);
    assert_rejected(&changed)
}

fn assert_allowed(source: &str) -> io::Result<()> {
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.is_empty(),
        "positive baseline rejected: {violations:?}"
    );
    Ok(())
}

fn assert_rejected(source: &str) -> io::Result<()> {
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations
            .iter()
            .any(|finding| finding.rule == "storybook-host-ui-duplication"),
        "forbidden completion input accepted: {source}"
    );
    Ok(())
}
