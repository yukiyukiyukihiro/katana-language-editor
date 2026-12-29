use super::*;
use syn::visit::Visit;

const ROOT: &str = "/fixture";
const PROJECTION: &str = "/fixture/tools/kle-storybook-host/src/projection/route.rs";
const HISTORY_TEST: &str = "/fixture/tools/kle-storybook-host/src/history_input/tests.rs";

fn lint(source: &str, path: &str) -> syn::Result<Vec<Violation>> {
    let file = crate::rules::parse_fixture(source)?;
    let relative = Path::new(path)
        .strip_prefix(ROOT)
        .map_err(|error| syn::Error::new(proc_macro2::Span::call_site(), error))?;
    if !is_target(relative) {
        return Ok(Vec::new());
    }
    let mut visitor = Visitor::new(path.into(), origins::Origins::from_file(&file));
    visitor.visit_file(&file);
    Ok(visitor.violations)
}

#[test]
fn rejects_proven_direct_entries_through_paths_aliases_values_and_closures() -> syn::Result<()> {
    for source in [
        "use crate::effects::HostEffectApplier; fn run() { let _ = HostEffectApplier::apply_batch; }",
        "fn run() { let _ = crate::effects::HostEffectApplier::apply_batch; }",
        "use crate::effects::{HostEffectApplier as Raw, BatchOptions as RawOptions}; fn run() { let apply = Raw::apply_batch; let options = RawOptions::new; let _ = (apply, options); }",
        "fn run() { let apply = || crate::effects::HostEffectApplier::apply_batch; let _ = apply; }",
        "fn run() { let _ = <crate::effects::HostEffectApplier>::apply_batch; }",
        "fn run() { use crate::effects::{BatchOptions as RawOptions, HostEffectApplier as Raw}; let _ = (Raw::apply_batch, RawOptions::new); }",
    ] {
        assert!(!lint(source, PROJECTION)?.is_empty(), "accepted: {source}");
    }
    Ok(())
}

#[test]
fn accepts_bound_entries_other_owners_and_test_scopes() -> syn::Result<()> {
    for (source, path) in [
        (
            "use crate::effects::{HostEffectApplier, BatchOptions}; fn run() { let _ = HostEffectApplier::apply_bound_batch; let _ = BatchOptions::for_ui_root; }",
            PROJECTION,
        ),
        (
            "fn run() { let _ = crate::other::HostEffectApplier::apply_batch; let _ = crate::other::BatchOptions::new; }",
            PROJECTION,
        ),
        (
            "#[cfg(test)] fn direct() { let _ = crate::effects::HostEffectApplier::apply_batch; }",
            PROJECTION,
        ),
        (
            "fn direct() { let _ = crate::effects::HostEffectApplier::apply_batch; }",
            HISTORY_TEST,
        ),
    ] {
        assert!(lint(source, path)?.is_empty(), "rejected: {source}");
    }
    Ok(())
}

#[test]
fn accepts_ambiguous_type_rebindings_but_not_a_proven_qualified_origin() -> syn::Result<()> {
    let ambiguous = "use crate::effects::HostEffectApplier as Raw; struct Raw; fn run() { let _ = Raw::apply_batch; }";
    assert!(lint(ambiguous, PROJECTION)?.is_empty());
    let qualified = "use crate::effects::HostEffectApplier as Raw; struct Raw; fn run() { let _ = crate::effects::HostEffectApplier::apply_batch; }";
    assert!(!lint(qualified, PROJECTION)?.is_empty());
    Ok(())
}

#[test]
fn accepts_a_block_local_owner_shadow() -> syn::Result<()> {
    let source = "use crate::effects::HostEffectApplier as Raw; fn run() { struct Raw; impl Raw { fn apply_batch() {} } let _ = Raw::apply_batch; }";
    assert!(lint(source, PROJECTION)?.is_empty());
    Ok(())
}

#[test]
fn rejects_outer_alias_when_block_only_imports_std() -> syn::Result<()> {
    let source = "use crate::effects::HostEffectApplier as Raw; fn run() { use std; let _ = Raw::apply_batch; }";
    assert!(!lint(source, PROJECTION)?.is_empty());
    Ok(())
}

#[test]
fn accepts_block_shadow_with_std_import() -> syn::Result<()> {
    let source = "use crate::effects::HostEffectApplier as Raw; fn run() { use std; struct Raw; impl Raw { fn apply_batch() {} } let _ = Raw::apply_batch; }";
    assert!(lint(source, PROJECTION)?.is_empty());
    Ok(())
}

#[test]
fn invalid_fixture_syntax_remains_an_error() {
    assert!(lint("fn broken(", PROJECTION).is_err());
}
