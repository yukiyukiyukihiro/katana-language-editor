#[path = "tests/admission.rs"]
pub(in crate::source_closure) mod admission;
#[path = "tests/embedded.rs"]
mod embedded;
#[path = "tests/identity.rs"]
mod identity;
#[path = "tests/inspection.rs"]
mod inspection;
#[path = "tests/model.rs"]
mod model;
#[path = "tests/projection.rs"]
mod projection;
#[path = "tests/publication.rs"]
mod publication;
#[path = "tests/retention_transition.rs"]
mod retention_transition;
#[path = "tests/role_contract.rs"]
mod role_contract;
#[path = "tests/validation_context.rs"]
mod validation_context;

use super::*;
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::BranchScopeEvidence,
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    fixed_reference::{SdkSourceRoot, fixed_reference_root},
    profile_model::ProfileRecord,
    requirement_reference_catalog::tests::sdk_fixture,
    scan_state::ScanState,
    source_anchor_binding::SourceAnchorEvidence,
};

pub(in crate::source_closure) struct OpenFixture {
    pub(in crate::source_closure) source: SourceClosureArtifact,
    pub(in crate::source_closure) source_bytes: Vec<u8>,
    pub(in crate::source_closure) branches: BranchCatalogArtifact,
    branch_bytes: Vec<u8>,
    anchors: SourceAnchorEvidence,
    scopes: BranchScopeEvidence,
    sdk: SdkSourceRoot,
    pub(in crate::source_closure) binding: CanonicalLeafBindingEvidence,
}
impl OpenFixture {
    pub(in crate::source_closure) fn load(context: &ValidationContext) -> Result<Self, String> {
        Self::load_with_paths(context, &[])
    }

    pub(in crate::source_closure) fn load_with_paths(
        context: &ValidationContext,
        extra_paths: &[&str],
    ) -> Result<Self, String> {
        let mut paths = extra_paths.to_vec();
        for path in super::role_contract::reviewed_source_paths() {
            paths.push(path);
        }
        let fixture = sdk_fixture::Fixture::load_with_paths(&paths)?;
        let mut source = fixture.closure;
        let root = fixed_reference_root()?;
        let state = scan_fixture_sources(&source, &fixture.sdk, root)?;
        source.profiles = syntactic_profiles(&source);
        let capture = capture_fixture_artifacts(&source, &state, root)?;
        let binding =
            build_fixture_binding(capture.context(&source), &fixture.sdk, &state, context)?;
        Ok(Self {
            source,
            source_bytes: capture.source_bytes,
            branches: capture.branches,
            branch_bytes: capture.branch_bytes,
            anchors: capture.anchors,
            scopes: capture.scopes,
            sdk: fixture.sdk,
            binding,
        })
    }
    fn current(&self) -> CurrentSourceContext<'_> {
        CurrentSourceContext {
            source: &self.source,
            source_bytes: &self.source_bytes,
            branches: &self.branches,
            branch_bytes: &self.branch_bytes,
            anchors: &self.anchors,
            scopes: &self.scopes,
            capture_input: None,
        }
    }
    pub(in crate::source_closure) fn validated(
        &self,
        context: &ValidationContext,
    ) -> Result<ValidatedMembership, String> {
        self.binding.validate_with_context(
            &self.source,
            &self.branches,
            &self.source_bytes,
            context,
        )
    }
    pub(in crate::source_closure) fn manifest(
        &self,
    ) -> Result<crate::source_closure::artifact_model::LeafManifestArtifact, String> {
        Ok(
            crate::source_closure::artifact_model::LeafManifestArtifact {
                root: self.source.root.clone(),
                leafs: self.binding.project_leafs(&self.branches)?,
                canonical_binding: self.binding.clone(),
            },
        )
    }
}

fn captured(
    evidence: &CanonicalMembershipEvidence,
) -> Result<&super::model::CanonicalMembershipCatalog, String> {
    match evidence {
        CanonicalMembershipEvidence::Captured { catalog } => Ok(catalog),
        _ => Err("capture missing".into()),
    }
}

struct FixtureArtifacts {
    source_bytes: Vec<u8>,
    branches: BranchCatalogArtifact,
    branch_bytes: Vec<u8>,
    anchors: SourceAnchorEvidence,
    scopes: BranchScopeEvidence,
}

impl FixtureArtifacts {
    fn context<'a>(&'a self, source: &'a SourceClosureArtifact) -> CurrentSourceContext<'a> {
        CurrentSourceContext {
            source,
            source_bytes: &self.source_bytes,
            branches: &self.branches,
            branch_bytes: &self.branch_bytes,
            anchors: &self.anchors,
            scopes: &self.scopes,
            capture_input: None,
        }
    }
}

fn capture_fixture_artifacts(
    source: &SourceClosureArtifact,
    state: &ScanState,
    root: &std::path::Path,
) -> Result<FixtureArtifacts, String> {
    let source_bytes = source.publication_bytes()?;
    let branches = crate::source_closure::branch_catalog::materialize_branch_catalog(
        source.root.clone(),
        state,
        &source.profiles,
        root,
    )?;
    let branch_bytes = super::identity::canonical(&branches)?;
    let anchors = SourceAnchorEvidence::capture(source, &source_bytes, root)?;
    let scopes = BranchScopeEvidence::capture(source, &source_bytes, &branches, state, root)?;
    Ok(FixtureArtifacts {
        source_bytes,
        branches,
        branch_bytes,
        anchors,
        scopes,
    })
}

fn scan_fixture_sources(
    source: &SourceClosureArtifact,
    sdk: &SdkSourceRoot,
    root: &std::path::Path,
) -> Result<ScanState, String> {
    let mut state = ScanState::default();
    let mut discovered = Vec::new();
    for file in &source.files {
        let bytes = sdk.read(&file.path)?;
        let text = std::str::from_utf8(&bytes).map_err(|e| e.to_string())?;
        let syntax = syn::parse_file(text).map_err(|e| e.to_string())?;
        crate::source_closure::ast_scan::SourceClosureVisitor::new(
            root,
            &root.join(&file.path),
            &file.path,
            &mut state,
            &mut discovered,
        )
        .scan_file(&syntax);
    }
    Ok(state)
}

fn syntactic_profiles(source: &SourceClosureArtifact) -> Vec<ProfileRecord> {
    /* WHY: profileは構文比較用の単体fixture。実runner/capture authorityは申告しない。 */
    crate::source_closure::root_model::CANONICAL_PROFILE_IDS
        .into_iter()
        .map(|id| ProfileRecord {
            id: id.into(),
            runner_label: id.into(),
            katana_revision: source.root.katana_revision.clone(),
            fingerprint: "syntactic-profile-fixture-not-native".into(),
            rustc_host_triple: "not-native".into(),
            rustc_cfg_sha256: "not-native".into(),
            cargo_resolution_sha256: "not-native".into(),
            lockfile_sha256: "not-native".into(),
            active_edge_ids: Vec::new(),
            inactive_cfg_edges: Vec::new(),
        })
        .collect()
}

fn build_fixture_binding(
    current: CurrentSourceContext<'_>,
    sdk: &SdkSourceRoot,
    state: &ScanState,
    context: &ValidationContext,
) -> Result<CanonicalLeafBindingEvidence, String> {
    let raw = capture_raw(&current, SdkInputs { sdk, archive: None }, context)?;
    let semantic = assemble(raw, context)?;
    CanonicalLeafBindingEvidence::build_with_evidence(
        current.source,
        current.branches,
        state,
        current.anchors.clone(),
        current.scopes.clone(),
        semantic,
    )
}
