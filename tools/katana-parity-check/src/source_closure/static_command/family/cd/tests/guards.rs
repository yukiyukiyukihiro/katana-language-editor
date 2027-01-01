use super::super::{links, model::NodeKind, program, specs};
use super::support::{Texts, bundle};

const GUARDS: &[(&str, &str)] = &[
    ("primary", "crate::shell_ui::ShellUiOps::is_headless()"),
    (
        "primary",
        "let Some(idx) = self.state.document.active_doc_idx",
    ),
    ("pick_file", "crate::shell_ui::ShellUiOps::is_headless()"),
    ("file_current", "!Self::is_openable_file(app, &path)"),
    ("file_current", "app.state.workspace.data.is_none()"),
    ("file_temporary", "!Self::is_openable_file(app, &path)"),
    (
        "close_document",
        "idx < self.state.document.open_documents.len() && self.state.document.open_documents[idx].is_pinned",
    ),
    ("close_document", "should_confirm"),
    ("save", "!self.state.document.open_documents[idx].is_dirty"),
    (
        "save",
        "self.state.document.open_documents[idx].path.is_virtual_path()",
    ),
    (
        "save",
        "let Err(e) = self.fs.save_document(&mut self.state.document.open_documents[idx])",
    ),
    (
        "restore",
        "let Some(path) = active_path && let Some(new_idx) = self.state.document.open_documents.iter().position(|d| d.path == path)",
    ),
];

#[test]
fn all_twelve_nested_guard_sites_are_actual_source_not_assumed_routes() -> Result<(), String> {
    let bundle = bundle()?;
    let texts = Texts::from_bundle(&bundle)?;
    assert_eq!(GUARDS.len(), 12);
    for &(id, guard) in GUARDS {
        let spec = specs::find(id)?;
        let positive = program::collect(&texts, &spec)?;
        let sites = links::matching(&positive, guard, NodeKind::Condition)?;
        assert_eq!(sites.len(), 1, "{id}: {guard}");
        assert!(sites[0].parent.is_some());
        let mut changed = Texts::from_bundle(&bundle)?;
        changed.splice(spec.path, &sites[0].site.bytes, "!true")?;
        assert!(program::collect(&changed, &spec).is_err());
    }
    Ok(())
}

#[test]
fn pinned_return_precedes_dirty_confirmation_and_force_close() -> Result<(), String> {
    let bundle = bundle()?;
    let mut sources = Texts::from_bundle(&bundle)?;
    let spec = specs::find("close_document")?;
    let positive = program::collect(&sources, &spec)?;
    let pinned = links::matching(&positive, GUARDS[6].1, NodeKind::Condition)?;
    let confirm = links::matching(&positive, "should_confirm", NodeKind::Condition)?;
    assert_eq!(pinned.len(), 1);
    assert_eq!(confirm.len(), 1);
    assert!(pinned[0].site.bytes.start < confirm[0].site.bytes.start);
    sources.replace(
        spec.path,
        "self.state.document.open_documents[idx].is_pinned",
        "self.state.document.open_documents[idx].is_dirty",
    )?;
    assert!(program::collect(&sources, &spec).is_err());
    Ok(())
}

#[test]
fn restored_pin_sort_and_post_sort_active_lookup_are_not_interchangeable() -> Result<(), String> {
    let bundle = bundle()?;
    let mut sources = Texts::from_bundle(&bundle)?;
    let spec = specs::find("restore")?;
    let positive = program::collect(&sources, &spec)?;
    let sort = links::matching(
        &positive,
        "self.state.document.open_documents.sort_by_key(|d| !d.is_pinned)",
        NodeKind::Expression,
    )?;
    let active = links::matching(&positive, GUARDS[11].1, NodeKind::Condition)?;
    assert_eq!(sort.len(), 1);
    assert_eq!(active.len(), 1);
    assert!(sort[0].site.bytes.start < active[0].site.bytes.start);
    /* WHY: 同じsortを持つ別methodでなく、検証済みrestoreのAST siteだけを変異する。 */
    assert_eq!(sort[0].raw.matches("!d.is_pinned").count(), 1);
    let replacement = sort[0].raw.replacen("!d.is_pinned", "d.is_pinned", 1);
    sources.splice(spec.path, &sort[0].site.bytes, &replacement)?;
    assert!(program::collect(&sources, &spec).is_err());
    Ok(())
}
