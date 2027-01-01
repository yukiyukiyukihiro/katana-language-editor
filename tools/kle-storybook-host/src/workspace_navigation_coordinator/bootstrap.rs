use super::{WorkspaceNavigationCoordinator, admission::unsupported_kind};
use crate::{BootstrapClipboard, BootstrapEffect, BootstrapEvent, BootstrapLoad, HostError};
use crate::{StorageError, TextAccessPolicy, TextDocumentRegistry, WorkspaceBootstrapError};
use crate::{WorkspaceBootstrapReport, WorkspaceOpenError};
use std::path::{Path, PathBuf};

impl WorkspaceNavigationCoordinator {
    pub(crate) fn bootstrap_records(
        tabs: &[(PathBuf, bool)],
        raw: Option<usize>,
        policy: TextAccessPolicy,
        clipboard: BootstrapClipboard,
        report: &mut WorkspaceBootstrapReport,
    ) -> Result<Self, WorkspaceBootstrapError> {
        let mut registry = match clipboard {
            BootstrapClipboard::Disabled => TextDocumentRegistry::new(),
            BootstrapClipboard::System => TextDocumentRegistry::new_with_system_clipboard(),
        };
        let active = (!tabs.is_empty()).then(|| raw.unwrap_or(0).min(tabs.len() - 1));
        report.events.push(BootstrapEvent::CandidateActive(active));
        for (index, (path, pinned)) in tabs.iter().enumerate() {
            let outcome = insert(&mut registry, path, *pinned, Some(index) == active, policy)?;
            record_effect(path, outcome, report);
        }
        let active = registry.bootstrap_active(raw);
        report.events.push(BootstrapEvent::FinalActive(active));
        if let Some(path) = registry.active_path() {
            active_effects(path, report);
        }
        Ok(Self {
            registry,
            ..Self::default()
        })
    }
}

fn insert(
    registry: &mut TextDocumentRegistry,
    path: &Path,
    pinned: bool,
    load: bool,
    policy: TextAccessPolicy,
) -> Result<BootstrapLoad, WorkspaceBootstrapError> {
    if load && let Some(kind) = unsupported_kind(path) {
        return Ok(BootstrapLoad::Skipped(
            WorkspaceOpenError::UnsupportedDocumentKind {
                path: path.into(),
                kind,
            },
        ));
    }
    match registry.bootstrap_push(path, pinned, load, policy.read_only) {
        Ok(()) => Ok(inserted_kind(path, load)),
        Err(source @ HostError::Storage(StorageError::Io { .. })) => {
            Ok(BootstrapLoad::Skipped(WorkspaceOpenError::Host {
                attempted_path: path.into(),
                source,
            }))
        }
        /* WHY: 原典の既知I/O失敗だけ継続し、予測不能なhostエラーは隠さない。 */
        Err(error) => Err(error.into()),
    }
}

fn inserted_kind(path: &Path, loaded: bool) -> BootstrapLoad {
    if loaded {
        return BootstrapLoad::Loaded;
    }
    match unsupported_kind(path) {
        Some(kind) => BootstrapLoad::UnloadedUnsupported(kind),
        None => BootstrapLoad::Unloaded,
    }
}

fn record_effect(path: &Path, outcome: BootstrapLoad, report: &mut WorkspaceBootstrapReport) {
    report.events.push(BootstrapEvent::Record {
        path: path.into(),
        outcome,
    });
    report.events.push(BootstrapEvent::Undelivered(
        BootstrapEffect::SplitInitialization(path.into()),
    ));
}

fn active_effects(path: &Path, report: &mut WorkspaceBootstrapReport) {
    for effect in [
        BootstrapEffect::ScrollReset,
        BootstrapEffect::TocReset,
        BootstrapEffect::PreviewRefresh(path.into()),
        BootstrapEffect::DiagnosticsRefresh,
    ] {
        report.events.push(BootstrapEvent::Undelivered(effect));
    }
}
