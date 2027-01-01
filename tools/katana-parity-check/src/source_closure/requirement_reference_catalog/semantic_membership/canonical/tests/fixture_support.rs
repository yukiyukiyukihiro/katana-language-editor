use super::*;

pub(in crate::source_closure) struct OpenFixture {
    pub(in crate::source_closure) source: SourceClosureArtifact,
    pub(in crate::source_closure) source_bytes: Vec<u8>,
    pub(in crate::source_closure) branches: BranchCatalogArtifact,
    pub(super) branch_bytes: Vec<u8>,
    anchors: SourceAnchorEvidence,
    pub(super) scopes: BranchScopeEvidence,
    pub(super) sdk: SdkSourceRoot,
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
        let fixture = reference_fixture::sdk_fixture(extra_paths)?;
        let mut source = fixture.closure;
        let root = fixed_reference_root()?;
        let state = reference_fixture::scan(&fixture.sdk, root)?;
        source.files = reference_fixture::files(&state);
        source.unresolved_edges = state.unresolved_edges.clone();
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

    pub(super) fn current(&self) -> CurrentSourceContext<'_> {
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

struct FixtureArtifacts {
    source_bytes: Vec<u8>,
    branches: BranchCatalogArtifact,
    pub(super) branch_bytes: Vec<u8>,
    anchors: SourceAnchorEvidence,
    pub(super) scopes: BranchScopeEvidence,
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
    let branch_bytes = super::super::identity::canonical(&branches)?;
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
        sdk,
    )
}
