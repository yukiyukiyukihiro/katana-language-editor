use super::TextDocumentRegistry;

pub(crate) struct ReorderFixture;

impl ReorderFixture {
    pub(crate) fn seed_first_demo_raw_path(
        registry: &mut TextDocumentRegistry,
    ) -> Result<(), &'static str> {
        let record = registry
            .records
            .first_mut()
            .ok_or("real A must be loaded first")?;
        record.raw_path = "Katana://Demo/a.md".into();
        Ok(())
    }
}
