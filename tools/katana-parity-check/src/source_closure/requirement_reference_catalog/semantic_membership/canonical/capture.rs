#[path = "capture/assembly.rs"]
mod assembly;
#[path = "capture/validation.rs"]
mod validation;

use super::super::super::{generation, model::Catalog};
use super::{
    ValidationContext, admission_witness, carry_forward, identity, model::WorkspaceAdmissions,
    typed_facts,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::{BranchScopeEvidence, ValidatedScopeSourceBytes},
    fixed_reference::SdkSourceRoot,
    operational_input::SourceClosureInput,
    source_anchor_binding::SourceAnchorEvidence,
};
pub(in crate::source_closure) use assembly::assemble;
use assembly::raw_from_verified_parts;
#[cfg(test)]
use serde::Serialize;
pub(in crate::source_closure) use validation::{validate_embedded, validate_sdk};

pub(in crate::source_closure) struct CurrentSourceContext<'a> {
    pub(in crate::source_closure) source: &'a SourceClosureArtifact,
    pub(in crate::source_closure) source_bytes: &'a [u8],
    pub(in crate::source_closure) branches: &'a BranchCatalogArtifact,
    pub(in crate::source_closure) branch_bytes: &'a [u8],
    pub(in crate::source_closure) anchors: &'a SourceAnchorEvidence,
    pub(in crate::source_closure) scopes: &'a BranchScopeEvidence,
    pub(in crate::source_closure) capture_input: Option<&'a SourceClosureInput>,
}
impl CurrentSourceContext<'_> {
    pub(super) fn validated_scope_sources(
        &self,
    ) -> Result<Vec<ValidatedScopeSourceBytes<'_>>, String> {
        self.scopes
            .validated_source_bytes(self.source, self.source_bytes, self.branches)
    }
}

pub(in crate::source_closure) struct SdkInputs<'a> {
    pub(in crate::source_closure) sdk: &'a SdkSourceRoot,
    pub(in crate::source_closure) archive: Option<&'a [u8]>,
}

pub(in crate::source_closure) struct RawCanonicalCapture {
    root: crate::source_closure::root_model::ManifestRoot,
    root_sha256: String,
    source_closure_sha256: String,
    source_anchor_sha256: String,
    branch_scope_sha256: String,
    branch_catalog_sha256: String,
    references: Catalog,
    workspace_admissions: WorkspaceAdmissions,
    typed_facts: typed_facts::TypedFacts,
    carry_forward_obligations: Vec<carry_forward::CarryForwardObligation>,
    capture_open: Vec<String>,
}

#[cfg(test)]
#[derive(Serialize)]
pub(in crate::source_closure) struct ReviewCaptureView<'a> {
    kind: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    references: &'a Catalog,
    workspace_admissions: &'a WorkspaceAdmissions,
    typed_facts: &'a typed_facts::TypedFacts,
}
#[cfg(test)]
impl<'a> ReviewCaptureView<'a> {
    pub(in crate::source_closure) fn new(raw: &'a RawCanonicalCapture) -> Self {
        Self {
            kind: "kle.semantic-role-review-capture.private.v1",
            diagnostic_only: true,
            execution_performed: false,
            passing_claimed: false,
            references: &raw.references,
            workspace_admissions: &raw.workspace_admissions,
            typed_facts: &raw.typed_facts,
        }
    }
    pub(in crate::source_closure) fn canonical_bytes(&self) -> Result<Vec<u8>, String> {
        identity::canonical(self)
    }
}

fn anchors<'a>(
    current: &'a CurrentSourceContext<'_>,
) -> Result<&'a crate::source_closure::source_anchor::model::SourceAnchorCatalog, String> {
    current
        .anchors
        .validate(current.source, current.source_bytes)?;
    let SourceAnchorEvidence::Captured { catalog } = current.anchors else {
        return Err("semantic capture requires captured anchors".into());
    };
    Ok(catalog)
}
fn verify_bytes(current: &CurrentSourceContext<'_>) -> Result<(), String> {
    if current.source.publication_bytes()? != current.source_bytes
        || identity::canonical(current.branches)? != current.branch_bytes
    {
        return Err("semantic capture bytes differ from canonical source/branches".into());
    }
    Ok(())
}

pub(in crate::source_closure) fn capture_raw(
    current: &CurrentSourceContext<'_>,
    sdk: SdkInputs<'_>,
    context: &ValidationContext,
) -> Result<RawCanonicalCapture, String> {
    verify_bytes(current)?;
    let anchors = anchors(current)?;
    let anchor_bytes = identity::canonical(anchors)?;
    /* WHY: v1の既存認証順序・SDK lock読取を変更しない。 */
    let references = generation::build(
        current.source,
        current.source_bytes,
        &anchor_bytes,
        anchors,
        sdk.sdk,
    )?;
    current.scopes.validate_sdk_authenticated(
        current.source,
        current.source_bytes,
        current.branches,
        sdk.sdk,
    )?;
    let witness = admission_witness::capture(current.capture_input, current.source, Some(sdk.sdk))?;
    let external = external_source_witness(&sdk)?;
    raw_from_verified_parts(current, references, witness, external, context)
}

fn external_source_witness(
    sdk: &SdkInputs<'_>,
) -> Result<Option<super::external_facts::ExternalSourceWitness>, String> {
    let Some(archive) = sdk.archive else {
        return Ok(None);
    };
    let lock = sdk.sdk.read("Cargo.lock")?;
    Ok(Some(super::external_facts::ExternalSourceWitness {
        lock,
        archive: archive.to_vec(),
    }))
}
