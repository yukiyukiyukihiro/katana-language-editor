use super::super::{owners, source};
use super::support::{Texts, bundle};

#[test]
fn canonical_owner_graph_accepts_then_rejects_foreign_duplicate_and_shadow() -> Result<(), String> {
    let bundle = bundle()?;
    let path = "crates/katana-ui/src/app/action/file_open.rs";
    for (old, new) in [
        ("use crate::shell::KatanaApp;", "use foreign::KatanaApp;"),
        (
            "use crate::shell::KatanaApp;",
            "use crate::shell::KatanaApp; use foreign::KatanaApp;",
        ),
        (
            "use crate::shell::KatanaApp;",
            "use crate::shell::KatanaApp; type KatanaApp = Foreign;",
        ),
        (
            "pub(crate) use file_open::FileOpenOps;",
            "pub(crate) use foreign::FileOpenOps;",
        ),
    ] {
        let mut sources = Texts::from_bundle(&bundle)?;
        owners::derive(&sources)?;
        let target = if old.starts_with("pub") {
            "crates/katana-ui/src/app/action/mod.rs"
        } else {
            path
        };
        mutate_owner(&mut sources, target, old, new)?;
        assert!(owners::derive(&sources).is_err());
    }
    Ok(())
}

#[test]
fn nested_owner_modules_are_required_without_branch_fabrication() -> Result<(), String> {
    let bundle = bundle()?;
    for (path, old) in [
        ("crates/katana-ui/src/app/mod.rs", "pub mod doc_close;"),
        ("crates/katana-ui/src/app/workspace/mod.rs", "mod poll;"),
        (
            "crates/katana-ui/src/app/workspace/open/mod.rs",
            "mod handlers;",
        ),
        (
            "crates/katana-ui/src/app/workspace/open/mod.rs",
            "mod session;",
        ),
    ] {
        let mut sources = Texts::from_bundle(&bundle)?;
        owners::derive(&sources)?;
        sources.replace(path, old, "")?;
        assert!(owners::derive(&sources).is_err());
    }
    Ok(())
}

fn mutate_owner(sources: &mut Texts, path: &str, old: &str, new: &str) -> Result<(), String> {
    /* WHY: 内部test moduleの同名importでなく、実collectorが認証するtop-level ownerを変異する。 */
    let site = source::ast(sources, path)?.exact_item("family_owner", old)?;
    sources.splice(path, &site.bytes, new)
}
