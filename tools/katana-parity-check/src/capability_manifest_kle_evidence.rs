use std::path::Path;

use super::capability_manifest_harness::HarnessResolver;
use crate::{
    capability_manifest::{
        CapabilityManifestAudit, KleActualFrameHarness, KleActualInputEvidence, KleSourceLocator,
    },
    source_inventory_repo::SourceInventoryRepo,
};

pub(crate) struct KleEvidenceValidator;

impl KleEvidenceValidator {
    pub(crate) fn describe_actual_input(
        workspace_root: &Path,
        evidence: &KleActualInputEvidence,
    ) -> String {
        let selector = match Self::locate_selector(workspace_root, evidence) {
            Ok(selector) => selector,
            Err(error) => return error,
        };
        match HarnessResolver::resolve(workspace_root, evidence, selector) {
            Ok(chain) => HarnessResolver::format_chain(evidence.harness.symbol, &chain),
            Err(error) => format!("unresolved: {error}"),
        }
    }

    fn locate_selector(
        workspace_root: &Path,
        evidence: &KleActualInputEvidence,
    ) -> Result<syn::ItemFn, String> {
        let source = SourceInventoryRepo::read_file(&workspace_root.join(evidence.source_path))
            .map_err(|error| {
                format!(
                    "unresolved KLE actual-input source: {}: {error}",
                    evidence.source_path
                )
            })?;
        super::input_syntax::Kind::Harness
            .select(&source, evidence.selector)
            .map_err(|error| {
                format!(
                    "invalid KLE actual-input source {}: {error}",
                    evidence.source_path
                )
            })?
            .ok_or_else(|| {
                format!(
                    "unresolved KLE actual-input selector: {}::{}",
                    evidence.source_path, evidence.selector
                )
            })
    }

    pub(crate) fn validate(evidence: &KleActualInputEvidence) -> Result<(), String> {
        let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .map_err(|error| format!("failed to resolve KLE workspace root: {error}"))?;
        Self::validate_at(&workspace_root, evidence)
    }

    pub(crate) fn validate_at(
        workspace_root: &Path,
        evidence: &KleActualInputEvidence,
    ) -> Result<(), String> {
        let mut failures = Vec::new();
        CapabilityManifestAudit::collect_failure(
            &mut failures,
            Self::validate_frame_harness(workspace_root, &evidence.harness),
        );
        let source = match read_actual_input_source(workspace_root, evidence, &mut failures) {
            Some(source) => source,
            None => return Err(failures.join("; ")),
        };
        let test = match select_actual_input_test(&source, evidence, &mut failures) {
            Some(test) => test,
            None => return Err(failures.join("; ")),
        };
        CapabilityManifestAudit::collect_failure(
            &mut failures,
            resolve_actual_input(workspace_root, evidence, test),
        );
        failures
            .is_empty()
            .then_some(())
            .ok_or_else(|| failures.join("; "))
    }

    pub(crate) fn validate_frame_harness(
        workspace_root: &Path,
        harness: &KleActualFrameHarness,
    ) -> Result<(), String> {
        let mut failures = Vec::new();
        for (locator, name) in [
            (
                harness.public_show_callsite,
                "actual-frame public show callsite",
            ),
            (
                harness.scenario_implementation,
                "actual-frame scenario implementation",
            ),
            (harness.raw_input_root, "RawInput root"),
            (harness.raw_input_construction, "RawInput construction"),
        ] {
            CapabilityManifestAudit::collect_failure(
                &mut failures,
                validate_kle_source_locator(workspace_root, &locator, name),
            );
        }
        failures
            .is_empty()
            .then_some(())
            .ok_or_else(|| failures.join("; "))
    }
}
fn select_actual_input_test(
    source: &str,
    evidence: &KleActualInputEvidence,
    failures: &mut Vec<String>,
) -> Option<syn::ItemFn> {
    match super::input_syntax::Kind::Harness.select(source, evidence.selector) {
        Ok(Some(test)) => Some(test),
        Ok(None) => {
            add_missing_selector_failures(failures, evidence);
            None
        }
        Err(error) => {
            failures.push(format!(
                "invalid KLE input source {}: {error}",
                evidence.source_path
            ));
            None
        }
    }
}
fn resolve_actual_input(
    workspace_root: &Path,
    evidence: &KleActualInputEvidence,
    test: syn::ItemFn,
) -> Result<(), String> {
    match HarnessResolver::resolve(workspace_root, evidence, test) {
        Ok(_) => Ok(()),
        Err(error) => Err(error),
    }
}

fn read_actual_input_source(
    workspace_root: &Path,
    evidence: &KleActualInputEvidence,
    failures: &mut Vec<String>,
) -> Option<String> {
    SourceInventoryRepo::read_file(&workspace_root.join(evidence.source_path))
        .map_err(|_| {
            failures.push(format!(
                "missing KLE actual-input source: {}",
                evidence.source_path
            ));
            add_missing_selector_failures(failures, evidence);
        })
        .ok()
}

fn add_missing_selector_failures(failures: &mut Vec<String>, evidence: &KleActualInputEvidence) {
    failures.push(format!(
        "missing KLE actual-input selector: {}::{}",
        evidence.source_path, evidence.selector
    ));
    failures.push(format!(
        "missing KLE actual-input harness call: {}::{} requires {}",
        evidence.source_path, evidence.selector, evidence.harness.call_path
    ));
}

fn validate_kle_source_locator(
    workspace_root: &Path,
    locator: &KleSourceLocator,
    name: &str,
) -> Result<(), String> {
    let source = SourceInventoryRepo::read_file(&workspace_root.join(locator.source_path))
        .map_err(|_| format!("missing KLE {name} source: {}", locator.source_path))?;
    let Some(actual_line) = source.lines().nth(locator.line.saturating_sub(1)) else {
        return Err(format!(
            "missing KLE {name} line: {}:{}",
            locator.source_path, locator.line
        ));
    };
    actual_line
        .contains(locator.marker)
        .then_some(())
        .ok_or_else(|| {
            format!(
                "KLE {name} marker mismatch: {}:{} expected {:?}",
                locator.source_path, locator.line, locator.marker,
            )
        })
}
