use crate::source_closure::{
    fingerprint::sha256_hex,
    structured_leaf_candidates::{StructuredLeafCandidate, StructuredLeafCandidatesReport},
};

pub(super) struct SourcePin {
    pub(super) path: &'static str,
    pub(super) sha256: &'static str,
    pub(super) lines: &'static [(usize, &'static str)],
}

#[derive(serde::Serialize)]
pub(super) struct SourceEvidence {
    path: &'static str,
    sha256: &'static str,
    lines: Vec<usize>,
}

pub(super) fn inspect_sources(
    pins: &[SourcePin],
    read: impl Fn(&str) -> Result<Vec<u8>, String>,
) -> Result<Vec<SourceEvidence>, String> {
    pins.iter()
        .map(|pin| {
            let bytes = read(pin.path)?;
            let source = std::str::from_utf8(&bytes).map_err(|error| error.to_string())?;
            if sha256_hex(&bytes) != pin.sha256
                || pin.lines.iter().any(|(line, expected)| {
                    source.lines().nth(line - 1).map(str::trim) != Some(expected)
                })
            {
                return Err(format!("reviewed source differs: {}", pin.path));
            }
            Ok(SourceEvidence {
                path: pin.path,
                sha256: pin.sha256,
                lines: pin.lines.iter().map(|(line, _)| *line).collect(),
            })
        })
        .collect()
}

pub(super) fn verify_available_sources(
    pins: &[SourcePin],
    sources: &[(&str, &str, &str)],
) -> Result<(), String> {
    inspect_sources(pins, |path| {
        Ok(required_source(sources, path)?.as_bytes().to_vec())
    })?;
    Ok(())
}

pub(super) fn required_source<'a>(
    sources: &[(&str, &str, &'a str)],
    path: &str,
) -> Result<&'a str, String> {
    sources
        .iter()
        .find(|(candidate, _, _)| *candidate == path)
        .map(|(_, _, text)| *text)
        .ok_or_else(|| format!("reviewed source is missing: {path}"))
}

pub(super) struct RoutePin {
    pub(super) requirement: &'static str,
    pub(super) action: &'static str,
    pub(super) binding_path: &'static str,
    pub(super) branch_lines: (usize, usize),
    pub(super) construction_lines: (usize, usize),
    pub(super) dispatch_path: &'static str,
    pub(super) dispatch_lines: (usize, usize),
}

impl RoutePin {
    pub(super) fn candidate<'a>(
        &self,
        report: &'a StructuredLeafCandidatesReport,
    ) -> Result<&'a StructuredLeafCandidate, String> {
        let mut matching = report.candidates.iter().filter(|candidate| {
            let binding = &candidate.requirement_binding;
            let route = &candidate.route;
            binding.requirement_id == self.requirement
                && binding.source_path == self.binding_path
                && (binding.span_start_line, binding.span_end_line) == self.branch_lines
                && route.action_variant == self.action
                && route.construction.matches_line_range(
                    self.binding_path,
                    self.construction_lines.0,
                    self.construction_lines.1,
                )
                && route.dispatch.matches_line_range(
                    self.dispatch_path,
                    self.dispatch_lines.0,
                    self.dispatch_lines.1,
                )
        });
        let identity = || format!("{} / {}", self.requirement, self.action);
        let candidate = matching
            .next()
            .ok_or_else(|| format!("missing reviewed source candidate: {}", identity()))?;
        if matching.next().is_some() {
            return Err(format!(
                "multiple reviewed source candidates: {}",
                identity()
            ));
        }
        Ok(candidate)
    }
}
