use super::reviewed_source::{RoutePin, verify_available_sources};
use crate::source_closure::fixed_reference::SdkSourceRoot;
use crate::source_closure::structured_leaf_candidates::{
    StructuredLeafCandidate, StructuredLeafCandidatesReport,
};

const REQUIREMENT: &str = "document.tab-operation-family";
pub(in crate::source_closure) const RESTORE_OFFER_LINES: (usize, usize) = (28, 34);
mod bulk_close_outer;
mod sources;
use sources::{MENU, PRIMARY, SECONDARY, SOURCES, TERTIARY};
pub(in crate::source_closure) use sources::{TRAILING_CLOSE, TRAILING_UNPIN};

const ROUTES: &[RoutePin] = &[
    menu("CloseDocument", (43, 46), 44, PRIMARY, 48),
    menu("CloseOtherDocuments", (47, 50), 48, SECONDARY, 29),
    menu("CloseAllDocuments", (51, 54), 52, SECONDARY, 30),
    menu("CloseDocumentsToRight", (55, 58), 56, SECONDARY, 31),
    menu("CloseDocumentsToLeft", (59, 62), 60, SECONDARY, 32),
    menu("TogglePinDocument", (76, 79), 77, SECONDARY, 33),
    RoutePin {
        requirement: REQUIREMENT,
        action: "TogglePinDocument",
        binding_path: TRAILING_UNPIN,
        branch_lines: (82, 84),
        construction_lines: (83, 83),
        dispatch_path: SECONDARY,
        dispatch_lines: (33, 33),
    },
    menu("RestoreClosedDocument", (30, 33), 31, SECONDARY, 34),
    menu(
        "RestoreClosedDocument",
        RESTORE_OFFER_LINES,
        31,
        SECONDARY,
        34,
    ),
    RoutePin {
        requirement: REQUIREMENT,
        action: "RemoveTabFromGroup",
        binding_path: MENU,
        branch_lines: (143, 146),
        construction_lines: (144, 144),
        dispatch_path: TERTIARY,
        dispatch_lines: (93, 95),
    },
    RoutePin {
        requirement: REQUIREMENT,
        action: "CloseDocument",
        binding_path: TRAILING_CLOSE,
        branch_lines: (107, 109),
        construction_lines: (108, 108),
        dispatch_path: PRIMARY,
        dispatch_lines: (48, 48),
    },
];

const BULK_CLOSE_ACTIONS: &[&str] = &[
    "CloseOtherDocuments",
    "CloseAllDocuments",
    "CloseDocumentsToRight",
    "CloseDocumentsToLeft",
];

fn bulk_close_route(action: &str) -> Result<&'static RoutePin, String> {
    if !BULK_CLOSE_ACTIONS.contains(&action) {
        return Err(format!("unsupported bulk-close action: {action}"));
    }

    let mut routes = ROUTES.iter().filter(|route| route.action == action);
    let route = routes
        .next()
        .ok_or_else(|| format!("missing bulk-close route: {action}"))?;
    if routes.next().is_some() {
        return Err(format!("ambiguous bulk-close route: {action}"));
    }
    Ok(route)
}

const fn menu(
    action: &'static str,
    branch_lines: (usize, usize),
    construction: usize,
    dispatch_path: &'static str,
    dispatch: usize,
) -> RoutePin {
    RoutePin {
        requirement: REQUIREMENT,
        action,
        binding_path: MENU,
        branch_lines,
        construction_lines: (construction, construction),
        dispatch_path,
        dispatch_lines: (dispatch, dispatch),
    }
}

pub(in crate::source_closure) fn reviewed_tab_menu_candidates<'a>(
    report: &'a StructuredLeafCandidatesReport,
    sources: &[(&str, &str, &str)],
) -> Result<Vec<&'a StructuredLeafCandidate>, String> {
    verify_catalog_sources(sources)?;
    ROUTES.iter().map(|route| route.candidate(report)).collect()
}

fn verify_catalog_sources(sources: &[(&str, &str, &str)]) -> Result<(), String> {
    verify_available_sources(SOURCES, sources)?;
    verify_available_sources(bulk_close_outer::OUTER, sources)
}

pub(in crate::source_closure) fn reviewed_bulk_close_candidate<'a>(
    report: &'a StructuredLeafCandidatesReport,
    sdk: &SdkSourceRoot,
    action: &str,
) -> Result<&'a StructuredLeafCandidate, String> {
    let route = bulk_close_route(action)?;
    super::reviewed_source::inspect_sources(SOURCES, |path| sdk.read(path))?;
    bulk_close_outer::verify(|path| sdk.read(path))?;
    route.candidate(report)
}

#[cfg(test)]
#[path = "tab_menu_route/bulk_close_tests.rs"]
mod bulk_close_tests;
#[cfg(test)]
#[path = "tab_menu_route/source_tests.rs"]
mod source_tests;
