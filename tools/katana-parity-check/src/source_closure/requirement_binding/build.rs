use super::super::artifact_model::{BranchCatalogArtifact, SourceClosureArtifact};
use super::super::fingerprint::sha256_hex;
use super::super::operational_input::FIXED_KATANA_REVISION;
use super::super::root_model::ManifestRoot;
use super::super::source_requirement_alias_ledger::{
    ALIAS_LEDGER, AliasEntry, RequirementSourceAliasLedger, SOURCE_UNIVERSE,
};
use super::helpers::ensure_same_root;
use super::types::RequirementBindingResult;

#[path = "build_accumulator.rs"]
mod accumulator;

impl RequirementSourceAliasLedger {
    pub(crate) fn bind_verified_requirements(
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
    ) -> Result<RequirementBindingResult, String> {
        ensure_checked_in_root(&source.root)?;
        let entries = Self::verified_alias_entries()?;
        RequirementBindingResult::build(&entries, source, branches)
    }
}

fn ensure_checked_in_root(root: &ManifestRoot) -> Result<(), String> {
    if root.katana_revision != FIXED_KATANA_REVISION {
        return Err("verified requirement binding has a foreign KatanA revision".into());
    }
    if root.requirement_source_aliases_fingerprint != sha256_hex(ALIAS_LEDGER.as_bytes()) {
        return Err("verified requirement binding has a foreign alias ledger fingerprint".into());
    }
    if root.source_universe_fingerprint != sha256_hex(SOURCE_UNIVERSE.as_bytes()) {
        return Err(
            "verified requirement binding has a foreign source universe fingerprint".into(),
        );
    }
    Ok(())
}

impl RequirementBindingResult {
    pub(crate) fn build(
        entries: &[AliasEntry],
        source: &SourceClosureArtifact,
        branches: &BranchCatalogArtifact,
    ) -> Result<Self, String> {
        ensure_same_root(&source.root, &branches.root)?;
        let mut result = accumulator::BindingAccumulator::new(branches)?;
        for entry in entries {
            result.bind_entry(entry, source, branches)?;
        }
        result.finish(source, branches)
    }
}
