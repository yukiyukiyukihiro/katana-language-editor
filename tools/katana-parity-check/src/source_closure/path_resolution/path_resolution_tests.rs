use std::fs;
use std::path::{Path, PathBuf};

use super::{resolve_module_path, resolve_rust_name_path_candidates};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;

fn write_source(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let path = root.join(relative);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    fs::write(&path, "fn fixture() {}").map_err(|error| error.to_string())?;
    Ok(path)
}

fn names(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

fn canonical(path: PathBuf) -> Result<PathBuf, String> {
    path.canonicalize().map_err(|error| error.to_string())
}

#[test]
fn external_and_missing_paths_do_not_resolve_to_current_or_parent_module() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let current = write_source(fixture.path(), "src/about_info/mod.rs")?;
    let nested = write_source(fixture.path(), "src/outer/inner/mod.rs")?;
    write_source(fixture.path(), "src/outer/mod.rs")?;
    let crate_root = write_source(fixture.path(), "src/lib.rs")?;
    write_source(fixture.path(), "src/existing.rs")?;

    for (path, query) in [
        (&current, names(&["std", "env", "consts", "OS"])),
        (&current, names(&["unknown_crate", "item"])),
        (&current, names(&["Self", "Item"])),
        (&current, names(&["self", "missing"])),
        (&nested, names(&["super", "missing"])),
        (&crate_root, names(&["super", "existing"])),
    ] {
        assert!(
            resolve_rust_name_path_candidates(fixture.path(), path, &query)?.is_empty(),
            "query {:?} from {} must remain unresolved",
            query,
            path.display()
        );
    }
    Ok(())
}

#[test]
fn crate_self_and_super_paths_resolve_actual_child_modules() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let current = write_source(fixture.path(), "src/parent/mod.rs")?;
    let child = write_source(fixture.path(), "src/parent/child.rs")?;
    let nested = write_source(fixture.path(), "src/parent/child/nested.rs")?;
    let sibling = write_source(fixture.path(), "src/sibling.rs")?;

    for (query, expected) in [
        (names(&["crate", "parent", "child"]), child.clone()),
        (names(&["self", "child"]), child),
        (names(&["crate", "parent", "child", "nested"]), nested),
        (names(&["super", "sibling"]), sibling),
    ] {
        assert_eq!(
            resolve_rust_name_path_candidates(fixture.path(), &current, &query)?,
            vec![canonical(expected)?]
        );
    }
    Ok(())
}

#[test]
fn same_level_file_and_directory_module_candidates_remain_ambiguous() -> Result<(), String> {
    let fixture = FixtureBuilder::root()?;
    let current = write_source(fixture.path(), "src/about_info/mod.rs")?;
    let file = write_source(fixture.path(), "src/about_info/child.rs")?;
    let module = write_source(fixture.path(), "src/about_info/child/mod.rs")?;

    assert_eq!(
        resolve_rust_name_path_candidates(fixture.path(), &current, &names(&["self", "child"]))?,
        vec![canonical(file)?, canonical(module)?]
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn module_and_qualified_resolution_do_not_accept_a_symlink_to_another_captured_file()
-> Result<(), String> {
    use std::os::unix::fs::symlink;

    let fixture = FixtureBuilder::root()?;
    let current = write_source(fixture.path(), "src/parent/mod.rs")?;
    let captured = write_source(fixture.path(), "src/parent/b.rs")?;
    let substituted = fixture.path().join("src/parent/a.rs");
    symlink(&captured, &substituted).map_err(|error| error.to_string())?;
    write_source(fixture.path(), "src/parent/a/mod.rs")?;

    assert!(resolve_module_path(fixture.path(), &current, "a").is_none());
    assert!(
        resolve_rust_name_path_candidates(fixture.path(), &current, &names(&["self", "a"]))?
            .is_empty()
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn dangling_terminal_and_intermediate_symlinks_do_not_fall_back() -> Result<(), String> {
    use std::os::unix::fs::symlink;

    let fixture = FixtureBuilder::root()?;
    let current = write_source(fixture.path(), "src/parent/mod.rs")?;
    let shorter = write_source(fixture.path(), "src/parent/alias.rs")?;
    assert_dangling_terminal_does_not_resolve(fixture.path(), &current)?;

    let intermediate = fixture.path().join("src/parent/alias");
    assert_eq!(
        resolve_rust_name_path_candidates(
            fixture.path(),
            &current,
            &names(&["self", "alias", "child"])
        )?,
        vec![canonical(shorter)?]
    );
    symlink("missing-directory", &intermediate).map_err(|error| error.to_string())?;
    assert!(resolve_module_path(fixture.path(), &current, "alias/child").is_none());
    assert!(
        resolve_rust_name_path_candidates(
            fixture.path(),
            &current,
            &names(&["self", "alias", "child"])
        )?
        .is_empty()
    );
    Ok(())
}

#[cfg(unix)]
fn assert_dangling_terminal_does_not_resolve(root: &Path, current: &Path) -> Result<(), String> {
    use std::os::unix::fs::symlink;

    fs::create_dir_all(root.join("src/parent/a")).map_err(|error| error.to_string())?;
    symlink("missing.rs", root.join("src/parent/a.rs")).map_err(|error| error.to_string())?;
    write_source(root, "src/parent/a/mod.rs")?;

    assert!(resolve_module_path(root, current, "a").is_none());
    assert!(resolve_rust_name_path_candidates(root, current, &names(&["self", "a"]))?.is_empty());

    Ok(())
}
