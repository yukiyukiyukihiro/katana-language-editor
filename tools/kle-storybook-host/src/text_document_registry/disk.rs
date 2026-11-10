use super::{
    Activation, TestResult, active, checkpoint::Checkpoint, fixture::LoadedDocuments, same_host,
    with_fs,
};
use std::fs;

#[test]
fn disk_replacement_does_not_reload_an_existing_host() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::edited(root)?;
        fs::write(&loaded.first, b"external replacement")?;
        let before = Checkpoint::capture(&loaded.registry)?;
        loaded.registry.activate_text(&loaded.second, false)?;
        assert_eq!(
            loaded.registry.activate_text(&loaded.first, true)?,
            Activation::Reused
        );
        before.assert_unchanged(&loaded.registry)?;
        assert_eq!(active(&loaded.registry)?.state().text, "edited");
        assert_eq!(fs::read(&loaded.first)?, b"external replacement");
        Ok(())
    })
}

#[test]
fn deleted_loaded_filename_keeps_other_active_but_generic_selection_reuses_host() -> TestResult {
    with_fs(|root| {
        let mut loaded = LoadedDocuments::edited(root)?;
        loaded.registry.activate_text(&loaded.second, false)?;
        let before = Checkpoint::capture(&loaded.registry)?;
        fs::remove_file(&loaded.first)?;
        assert_eq!(
            loaded.registry.activate_filename(&loaded.first, false)?,
            Activation::Missing
        );
        before.assert_registry_unchanged(&loaded.registry)?;
        assert_eq!(loaded.registry.active_path(), Some(loaded.second.as_path()));
        assert!(same_host(active(&loaded.registry)?, &loaded.second_host));
        assert_eq!(
            loaded.registry.activate_text(&loaded.first, true)?,
            Activation::Reused
        );
        assert_eq!(loaded.registry.active_path(), Some(loaded.first.as_path()));
        assert!(same_host(active(&loaded.registry)?, &loaded.first_host));
        before.assert_documents_unchanged(&loaded.registry)?;
        assert_eq!(fs::read(&loaded.second)?, b"beta");
        assert!(!loaded.first.try_exists()?);
        Ok(())
    })
}
