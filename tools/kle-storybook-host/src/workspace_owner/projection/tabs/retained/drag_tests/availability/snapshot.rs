use super::{Case, TestResult};
use crate::WorkspaceAppOwner;
use std::path::{Path, PathBuf};
use uuid::Uuid;

type DiskSnapshot = Vec<(PathBuf, Vec<u8>)>;
type RawRows = Vec<(Uuid, PathBuf, bool)>;

pub(super) struct Snapshot {
    binding: u64,
    model: Uuid,
    cut: Option<Uuid>,
    settings: Vec<u8>,
    files: DiskSnapshot,
    rows: RawRows,
}

impl Snapshot {
    pub(super) fn capture(case: &Case) -> TestResult<Self> {
        let owner = case.owner.borrow();
        let rows = Self::raw_rows(&owner)?;
        Self::assert_visible_map(case, &owner, rows.len())?;
        Ok(Self {
            binding: owner.view().binding_epoch?,
            model: owner.tab_model_generation(),
            cut: owner.last_accepted_tab_drag_cut,
            settings: std::fs::read(&case.settings)?,
            files: Self::disk(case._directory.path())?,
            rows,
        })
    }

    fn assert_visible_map(case: &Case, owner: &WorkspaceAppOwner, count: usize) -> TestResult {
        let catalog = case.availability_catalog()?;
        let issued = super::super::super::drag_catalog::IssuedDragCatalog::new(owner, &catalog)
            .map_err(|error| format!("issued catalog: {error:?}"))?;
        let mut mapped_raw = issued.visible_raw();
        mapped_raw.sort_unstable();
        assert_eq!(mapped_raw, (0..count).collect::<Vec<_>>());
        Ok(())
    }

    pub(super) fn assert_unchanged(&self, case: &Case) -> TestResult {
        let owner = case.owner.borrow();
        assert_eq!(owner.view().binding_epoch?, self.binding);
        assert_eq!(owner.tab_model_generation(), self.model);
        assert_eq!(Self::raw_rows(&owner)?, self.rows);
        Self::assert_visible_map(case, &owner, self.rows.len())?;
        assert_eq!(std::fs::read(&case.settings)?, self.settings);
        assert_eq!(Self::disk(case._directory.path())?, self.files);
        Ok(())
    }

    pub(super) fn assert_refused_cut(&self, case: &Case) {
        assert_eq!(case.owner.borrow().last_accepted_tab_drag_cut, self.cut);
    }

    fn raw_rows(owner: &WorkspaceAppOwner) -> TestResult<RawRows> {
        let raw = owner.coordinator.registry_for_owner();
        let rows = (0..raw.open_count())
            .map(|slot| {
                raw.owner_tab_record(slot)
                    .map(|(id, path, pinned)| (id, path.to_owned(), pinned))
                    .ok_or("missing raw registry slot")
            })
            .collect::<Result<Vec<_>, &str>>()?;
        Ok(rows)
    }

    fn disk(root: &Path) -> TestResult<DiskSnapshot> {
        let mut snapshot = Vec::new();
        Self::collect_files(root, &mut snapshot)?;
        snapshot.sort_by(|left, right| left.0.cmp(&right.0));
        Ok(snapshot)
    }

    fn collect_files(root: &Path, output: &mut DiskSnapshot) -> std::io::Result<()> {
        for entry in std::fs::read_dir(root)? {
            let path = entry?.path();
            if path.is_dir() {
                Self::collect_files(&path, output)?;
            } else {
                output.push((path.clone(), std::fs::read(path)?));
            }
        }
        Ok(())
    }
}
