use super::super::{Activation, TestResult, TextDocumentRegistry, active, same_host, with_fs};
use super::super::{checkpoint::Checkpoint, fixture::LoadedDocuments};
use std::{fs, path::Path};

#[test]
fn parent_component_alias_is_a_separate_raw_key_despite_equal_canonical_path() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::new(root)?;
        fs::create_dir(root.join("child"))?;
        let alias = root.join("child").join("..").join("first.md");
        assert_ne!(alias, loaded.first);
        assert_eq!(fs::canonicalize(&alias)?, fs::canonicalize(&loaded.first)?);
        assert_distinct_alias_reuse(&mut loaded, &alias)?;
        assert_eq!(loaded.registry.open_count(), 3);
        assert_eq!(
            loaded.registry.paths().collect::<Vec<_>>(),
            vec![
                loaded.first.as_path(),
                loaded.second.as_path(),
                alias.as_path()
            ]
        );
        Ok(())
    })
}

fn assert_distinct_alias_reuse(loaded: &mut LoadedDocuments, alias: &Path) -> TestResult {
    assert_eq!(
        loaded.registry.activate_text(alias, false)?,
        Activation::Opened
    );
    assert_eq!(loaded.registry.active_path(), Some(alias));
    assert!(!same_host(active(&loaded.registry)?, &loaded.first_host));
    let before = Checkpoint::capture(&loaded.registry)?;
    assert_eq!(
        loaded.registry.activate_text(alias, true)?,
        Activation::Reused
    );
    before.assert_unchanged(&loaded.registry)
}

#[test]
fn dot_component_obeys_pathbuf_partial_eq_without_replacing_the_stored_key() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::edited(root)?;
        let dotted = root.join(".").join("first.md");
        assert_eq!(dotted, loaded.first);
        assert_ne!(dotted.as_os_str(), loaded.first.as_os_str());
        let before = Checkpoint::capture(&loaded.registry)?;
        assert_eq!(
            loaded.registry.activate_text(&dotted, true)?,
            Activation::Reused
        );
        before.assert_unchanged(&loaded.registry)
    })
}

#[test]
fn filename_existing_file_opens_and_reuses_the_real_host() -> TestResult {
    with_fs(|root| {
        let file = super::super::write(root, "document.md", b"unchanged")?;
        let mut registry = TextDocumentRegistry::new();
        assert_eq!(
            registry.activate_filename(&file, false)?,
            Activation::Opened
        );
        let before = Checkpoint::capture(&registry)?;
        assert_eq!(registry.activate_filename(&file, true)?, Activation::Reused);
        before.assert_unchanged(&registry)
    })
}
