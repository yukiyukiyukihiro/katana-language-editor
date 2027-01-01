use super::*;
use crate::workspace_owner::tests::fixture::Fixture;
use katana_language_editor::HostProjectionProvider;
use std::fs;

type PersistedFiles = Vec<(PathBuf, Option<Vec<u8>>)>;

pub(super) fn record_identity(case: &Case, slot: usize) -> TestResult<uuid::Uuid> {
    case.owner
        .borrow()
        .coordinator
        .registry_for_owner()
        .owner_tab_record(slot)
        .map(|(identity, _, _)| identity)
        .ok_or_else(|| "fixture record missing".into())
}

pub(super) fn case(active: Option<usize>, dirty: bool) -> TestResult<Case> {
    case_with_group(active, dirty, "g", "Group")
}

pub(super) fn case_with_group(
    active: Option<usize>,
    dirty: bool,
    group_id: &str,
    group_name: &str,
) -> TestResult<Case> {
    case_with_setup(active, dirty, |owner| {
        let mut groups = owner.context.groups.groups().to_vec();
        let group = groups.first_mut().ok_or("fixture group missing")?;
        group.id = group_id.to_owned();
        group.name = group_name.to_owned();
        owner.context.groups = crate::TextTabGroups::new(groups);
        Ok(())
    })
}

pub(super) fn case_with_setup(
    active: Option<usize>,
    dirty: bool,
    setup: impl FnOnce(&mut crate::WorkspaceAppOwner) -> TestResult,
) -> TestResult<Case> {
    let fixture = Fixture::new(active, dirty)?;
    let mut owner_value = fixture.owner;
    setup(&mut owner_value)?;
    let directory = fixture.directory;
    let files = fixture.paths.into_iter().collect::<Vec<_>>();
    let owner = Rc::new(RefCell::new(owner_value));
    let mut provider = crate::WorkspaceLeaseProvider::new(Rc::clone(&owner));
    let _lease = provider
        .retain_lease()
        .map_err(|error| format!("lease: {error:?}"))?;
    assemble_case(owner, files, directory)
}

fn assemble_case(
    owner: Rc<RefCell<crate::WorkspaceAppOwner>>,
    files: Vec<PathBuf>,
    directory: tempfile::TempDir,
) -> TestResult<Case> {
    let borrowed = owner.borrow();
    let catalog = TabCatalog::new(&borrowed)?;
    let targets = CatalogTargets::new(&catalog);
    let log = borrowed.projection.tabs.clone();
    let handle = proposal_port(&owner, &borrowed, catalog, log.clone())?;
    drop(borrowed);
    Ok(Case {
        owner,
        handle,
        correlation: targets.correlation,
        tabs: targets.tabs,
        groups: targets.groups,
        colors: targets.colors,
        files,
        _directory: directory,
        log,
    })
}

fn proposal_port(
    owner: &Rc<RefCell<crate::WorkspaceAppOwner>>,
    borrowed: &crate::WorkspaceAppOwner,
    catalog: TabCatalog,
    outcomes: crate::WorkspaceTabLog,
) -> TestResult<TabStripProposalPortHandle> {
    Ok(TabStripProposalPortHandle::new(WorkspaceTabPort {
        owner: Rc::downgrade(owner),
        stamp: borrowed.binding_stamp()?,
        revision: borrowed.projection.revision,
        catalog,
        outcomes,
    }))
}

struct CatalogTargets {
    correlation: katana_ui_core::egui::text_command_surface::TabStripCorrelation,
    tabs: Vec<katana_ui_core::egui::text_command_surface::TabStripTabTarget>,
    groups: Vec<katana_ui_core::egui::text_command_surface::TabStripGroupTarget>,
    colors: Vec<katana_ui_core::egui::text_command_surface::TabStripSwatchTarget>,
}

impl CatalogTargets {
    fn new(catalog: &TabCatalog) -> Self {
        Self {
            correlation: catalog.correlation.clone(),
            tabs: catalog.tabs.iter().map(|tab| tab.target.clone()).collect(),
            groups: catalog
                .groups
                .iter()
                .map(|group| group.target.clone())
                .collect(),
            colors: catalog
                .colors
                .iter()
                .map(|choice| choice.target.clone())
                .collect(),
        }
    }
}

pub(super) fn persisted_files(case: &Case) -> TestResult<PersistedFiles> {
    let root = case.files[0].parent().ok_or("fixture root missing")?;
    let owner = case.owner.borrow();
    let session = owner.context.store.workspace_state_path(root)?;
    case.files
        .iter()
        .cloned()
        .chain([
            root.join("settings.json"),
            root.join("global.json"),
            session,
        ])
        .map(|path| {
            let bytes = match fs::read(&path) {
                Ok(bytes) => Some(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => return Err(error.into()),
            };
            Ok((path, bytes))
        })
        .collect()
}
