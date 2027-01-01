#[cfg(test)]
use super::pins::ENTRIES;
use super::{
    PinnedRoleEvidence, ReferenceRole,
    pins::{EntrySpec, EvidenceRole},
};
use crate::source_closure::{
    branch_catalog::ValidatedScopeSourceBytes,
    fingerprint::sha256_hex,
    requirement_diagnostic::{file_command_reference_route, reference_tab_drag_candidates},
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

pub(super) fn role_evidence(
    spec: &EntrySpec,
    structured: &StructuredLeafCandidatesReport,
    sources: &[ValidatedScopeSourceBytes<'_>],
) -> Result<PinnedRoleEvidence, String> {
    pinned_excerpt(spec, required_source(sources, spec.source_path)?.as_bytes())?;
    let role = match spec.role {
        EvidenceRole::StaticCommandFamilyOrigin => {
            verify_static_family_origin(spec, structured, sources)?;
            ReferenceRole::StaticCommandFamilyOrigin
        }
        EvidenceRole::DeclarationTestSupport => ReferenceRole::DeclarationTestSupport,
        EvidenceRole::SharedHostTransport => ReferenceRole::SharedHostTransport,
        EvidenceRole::RouteCandidate => ReferenceRole::RouteCandidate {
            candidate_links: route_links(spec, structured, sources)?,
        },
    };
    Ok(PinnedRoleEvidence {
        role,
        symbol: spec.symbol.into(),
        evidence_path: spec.source_path.into(),
        file_sha: spec.file_sha.into(),
        line_range: (spec.start, spec.end),
        excerpt_sha: spec.excerpt_sha.into(),
    })
}

fn route_links(
    spec: &EntrySpec,
    structured: &StructuredLeafCandidatesReport,
    sources: &[ValidatedScopeSourceBytes<'_>],
) -> Result<Vec<String>, String> {
    match (spec.requirement_id, spec.symbol) {
        ("document.tab-operation-family", "TabItem::handle_drag") => {
            reference_tab_drag_candidates(structured, sources)
        }
        _ => Err(format!("unreviewed reference route: {}", spec.symbol)),
    }
}

fn verify_static_family_origin(
    spec: &EntrySpec,
    structured: &StructuredLeafCandidatesReport,
    sources: &[ValidatedScopeSourceBytes<'_>],
) -> Result<(), String> {
    let expected = "crates/katana-ui/src/state/command_inventory/file_commands.rs";
    if spec.requirement_id != "shortcut.command-inventory-family"
        || spec.symbol != "FileCommands::get"
        || spec.source_path != expected
        || spec.short_reference != expected
        || spec.unresolved_source_path != expected
    {
        return Err("foreign static command family role".into());
    }
    file_command_reference_route(sources)?;
    reject_unreviewed_file_commands(structured, spec.source_path)
}

fn reject_unreviewed_file_commands(
    structured: &StructuredLeafCandidatesReport,
    path: &str,
) -> Result<(), String> {
    if structured.candidates.iter().any(|candidate| {
        candidate.requirement_binding.source_path == path
            || candidate.route.construction.path == path
    }) {
        return Err(
            "unreviewed FileCommands structured candidate requires a static command contract"
                .into(),
        );
    }
    Ok(())
}

pub(in crate::source_closure) fn required_source<'a>(
    sources: &[ValidatedScopeSourceBytes<'a>],
    path: &str,
) -> Result<&'a str, String> {
    let mut matches = sources
        .iter()
        .copied()
        .filter(|(actual_path, _, _)| *actual_path == path);
    match (matches.next(), matches.next()) {
        (Some((_, _, text)), None) => Ok(text),
        _ => Err(format!(
            "reference role requires one validated source: {path}"
        )),
    }
}

pub(in crate::source_closure) fn pinned_excerpt(
    spec: &EntrySpec,
    bytes: &[u8],
) -> Result<String, String> {
    if sha256_hex(bytes) != spec.file_sha {
        return Err(format!(
            "reviewed reference original SHA differs: {}",
            spec.source_path
        ));
    }
    let source =
        std::str::from_utf8(bytes).map_err(|e| format!("reviewed source is not UTF-8: {e}"))?;
    let lines = source.lines().collect::<Vec<_>>();
    let excerpt = lines
        .get(spec.start - 1..spec.end)
        .ok_or_else(|| format!("reviewed reference span is missing: {}", spec.symbol))?
        .join("\n");
    if sha256_hex(excerpt.as_bytes()) != spec.excerpt_sha {
        return Err(format!(
            "reviewed reference excerpt SHA differs: {}",
            spec.symbol
        ));
    }
    Ok(excerpt)
}

#[cfg(test)]
pub(in crate::source_closure) fn source_paths() -> Vec<&'static str> {
    let mut paths = ENTRIES
        .iter()
        .map(|spec| spec.source_path)
        .collect::<Vec<_>>();
    paths.extend(ROUTE_SOURCES);
    paths.sort();
    paths.dedup();
    paths
}

#[cfg(test)]
const ROUTE_SOURCES: &[&str] = &[
    "crates/katana-ui/src/views/top_bar/tab_bar/tab_item/mod.rs",
    "crates/katana-ui/src/views/top_bar/tab_drag.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/strip_renderer.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/mod.rs",
    "crates/katana-ui/src/views/top_bar/tab_bar/drag.rs",
    "crates/katana-ui/src/views/app_frame/tab_toolbar.rs",
    "crates/katana-ui/src/app/action/mod.rs",
    "crates/katana-ui/src/app/action/dispatch_secondary.rs",
    "crates/katana-ui/src/app/action/process_reorder.rs",
    "crates/katana-ui/src/state/command_inventory/mod.rs",
    "crates/katana-ui/src/shell_ui/shell_ui_shortcuts.rs",
    "crates/katana-ui/src/shell_ui/shell_ui_update.rs",
];
