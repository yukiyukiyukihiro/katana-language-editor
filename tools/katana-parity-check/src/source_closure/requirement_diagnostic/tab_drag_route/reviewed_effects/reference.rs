use super::{ROUTES, SOURCES, required_source, verify_available_sources};
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

mod exact;
mod pins;
use pins::{CALLER_PINS, DISPATCH_BRIDGE};

pub(in crate::source_closure) fn reference_tab_drag_candidates(
    report: &StructuredLeafCandidatesReport,
    sources: &[(&str, &str, &str)],
) -> Result<Vec<String>, String> {
    verify_sources(sources)?;
    let mut links = Vec::new();
    for pin in ROUTES {
        let candidate = pin.route.candidate(report)?;
        exact::verify(pin, candidate, sources)?;
        links.push(candidate.identity_fingerprint.clone());
    }
    links.sort();
    Ok(links)
}

fn verify_sources(sources: &[(&str, &str, &str)]) -> Result<(), String> {
    verify_available_sources(SOURCES, sources)?;
    verify_available_sources(CALLER_PINS, sources)?;
    verify_available_sources(DISPATCH_BRIDGE, sources)?;
    super::super::verify(
        required_source(sources, super::super::CALLER)?,
        required_source(sources, super::super::WRAPPER)?,
        required_source(sources, super::super::ROUTE)?,
    )?;
    Ok(())
}
