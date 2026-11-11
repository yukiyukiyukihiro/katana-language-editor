use std::path::Path;

#[path = "authority.rs"]
mod authority;
#[path = "fixture/build.rs"]
mod build;

use super::super::super::{BranchScopeEvidence, model::ScopeCatalog};
use crate::source_closure::artifact_model::{
    BranchCatalogArtifact, BranchRecord, SourceClosureArtifact,
};

pub(in crate::source_closure::branch_catalog::scope_evidence) use build::from_sources;

pub(in crate::source_closure::branch_catalog::scope_evidence) const NESTED_PATH: &str =
    "src/nested.rs";
const NESTED: &str = "#[cfg(unix)] mod outer { #[cfg(target_os = \"macos\")] fn nested() { if true {} } fn sibling() { if true {} } } fn ungated() { if true {} }";

#[derive(Clone)]
pub(in crate::source_closure::branch_catalog::scope_evidence) struct Fixture {
    pub(in crate::source_closure::branch_catalog::scope_evidence) source: SourceClosureArtifact,
    pub(in crate::source_closure::branch_catalog::scope_evidence) bytes: Vec<u8>,
    pub(in crate::source_closure::branch_catalog::scope_evidence) branches: BranchCatalogArtifact,
    pub(in crate::source_closure::branch_catalog::scope_evidence) catalog: ScopeCatalog,
}

pub(in crate::source_closure::branch_catalog::scope_evidence) type FixtureMutation =
    (&'static str, fn(&mut Fixture));

impl Fixture {
    pub(in crate::source_closure::branch_catalog::scope_evidence) fn validate(
        &self,
    ) -> Result<(), String> {
        BranchScopeEvidence::Captured {
            catalog: Box::new(self.catalog.clone()),
        }
        .validate(&self.source, &self.bytes, &self.branches)
    }

    pub(in crate::source_closure::branch_catalog::scope_evidence) fn branch(
        &self,
        symbol: &str,
    ) -> Result<&BranchRecord, String> {
        self.branches
            .branches
            .iter()
            .find(|branch| branch.kind == "if" && branch.symbol == symbol)
            .ok_or_else(|| format!("fixture if branch absent: {symbol}"))
    }
}

pub(in crate::source_closure::branch_catalog::scope_evidence) fn fixture() -> Result<Fixture, String>
{
    let (fixture, _) = from_sources(
        Path::new(env!("CARGO_MANIFEST_DIR")),
        &[
            (NESTED_PATH, NESTED),
            ("src/plain.rs", "fn plain() { if true {} }"),
        ],
    )?;
    fixture.validate()?;
    Ok(fixture)
}

pub(in crate::source_closure::branch_catalog::scope_evidence) fn rejects(
    fixture: &Fixture,
    expected: &str,
) -> Result<(), String> {
    let error = fixture.validate().err().ok_or_else(|| {
        format!("tampered scope evidence unexpectedly accepted; expected {expected}")
    })?;
    assert!(
        error.contains(expected),
        "expected {expected:?}, got {error:?}"
    );
    Ok(())
}
