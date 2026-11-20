use std::sync::OnceLock;

use crate::{
    capability_manifest::capability_manifest_test_fixtures::FixtureBuilder,
    source_closure::{
        artifact_model::{ActionOriginsArtifact, BranchCatalogArtifact, SourceClosureArtifact},
        fingerprint::sha256_hex,
        fixed_reference::{SdkSourceRoot, fixed_reference_root},
        operational_lifecycle::run_cli,
        requirement_binding::RequirementBindingResult,
        source_action_binding::SourceActionBindingReport,
        structured_leaf_candidates::StructuredLeafCandidatesReport,
    },
};

type SourceCapture = (String, String, String);

#[derive(serde::Deserialize)]
pub(super) struct Inputs {
    pub(super) source_closure: SourceClosureArtifact,
    pub(super) branch_catalog: BranchCatalogArtifact,
    pub(super) action_origins: ActionOriginsArtifact,
    pub(super) all_requirement_bindings: RequirementBindingResult,
    pub(super) source_action_bindings: SourceActionBindingReport,
    pub(super) source_leaf_candidates: StructuredLeafCandidatesReport,
    #[serde(skip)]
    pub(super) sources: Vec<SourceCapture>,
    #[serde(skip)]
    pub(super) core: String,
}

pub(super) fn load() -> Result<&'static Inputs, String> {
    static INPUTS: OnceLock<Result<Inputs, String>> = OnceLock::new();
    INPUTS.get_or_init(capture).as_ref().map_err(Clone::clone)
}

fn capture() -> Result<Inputs, String> {
    let directory = FixtureBuilder::root()?;
    let root = fixed_reference_root()?;
    let output = directory.path().join("source-binding.json");
    let args = [
        "audit-requirement-bindings",
        "--katana-repo",
        root.to_str().ok_or("SDK root is not UTF-8")?,
        "--output",
        output.to_str().ok_or("output is not UTF-8")?,
    ]
    .map(str::to_owned);
    /* WHY: 既存の実T2/T3採取を再利用し、profile/leafや診断outcomeを正例に捏造しない。 */
    run_cli(&args)?;
    let bytes = std::fs::read(&output).map_err(|error| error.to_string())?;
    let mut input: Inputs = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    if !input.source_closure.profiles.is_empty() {
        return Err("source-only mapper fixture must not introduce runner profiles".into());
    }
    let sdk = SdkSourceRoot::open(root)?;
    input.sources = read_sources(&input.source_closure, &sdk)?;
    let core = sdk.read(super::pins::CORE_DOCUMENT)?;
    super::source::verify_supplement(&core)?;
    input.core = String::from_utf8(core).map_err(|error| error.to_string())?;
    Ok(input)
}

fn read_sources(
    source: &SourceClosureArtifact,
    sdk: &SdkSourceRoot,
) -> Result<Vec<SourceCapture>, String> {
    source
        .files
        .iter()
        .map(|file| {
            let bytes = sdk.read(&file.path)?;
            let text = String::from_utf8(bytes).map_err(|error| error.to_string())?;
            Ok((file.path.clone(), file.sha256.clone(), text))
        })
        .collect()
}

impl Inputs {
    pub(super) fn sources(&self) -> Vec<(&str, &str, &str)> {
        self.sources
            .iter()
            .map(|(path, hash, text)| (path.as_str(), hash.as_str(), text.as_str()))
            .collect()
    }

    pub(super) fn assert_partition_unchanged(&self) -> Result<(), String> {
        let result = crate::source_closure::generic_interaction_mapping::reviewed_catalog::source_selection::inspect(
            &self.source_leaf_candidates, &self.source_closure, &self.branch_catalog,
            &self.all_requirement_bindings, &self.source_action_bindings,
            &self.action_origins, &self.sources(),
        )?;
        let value = serde_json::to_value(result).map_err(|error| error.to_string())?;
        let selected = partition(&value["matched_by_tab_selector"], 22)?;
        let remainder = partition(&value["not_evaluated"], 160)?;
        assert!(
            selected
                .iter()
                .all(|id| remainder.binary_search(id).is_err())
        );
        assert_eq!(
            ids_sha(selected)?,
            "sha256:fdb7478ceba2dcf7e2d46f8ca1a6ce5abb45f251b15b284f8660d5c026eb178f"
        );
        assert_eq!(
            ids_sha(remainder)?,
            "sha256:660cdaee0d1426794f228c8e4f232d19712dc99ebc0b02ac64b92bce9e92ccf9"
        );
        Ok(())
    }
}

fn partition(value: &serde_json::Value, count: usize) -> Result<Vec<&str>, String> {
    let mut ids = value
        .as_array()
        .ok_or("missing diagnostic partition")?
        .iter()
        .map(|id| id.as_str().ok_or("diagnostic ID is not a string"))
        .collect::<Result<Vec<_>, _>>()?;
    ids.sort_unstable();
    assert_eq!(ids.len(), count);
    assert!(!ids.windows(2).any(|pair| pair[0] == pair[1]));
    Ok(ids)
}

fn ids_sha(mut ids: Vec<&str>) -> Result<String, String> {
    ids.sort_unstable();
    let bytes = serde_json::to_vec(&ids).map_err(|error| error.to_string())?;
    Ok(sha256_hex(&bytes))
}

pub(super) fn assert_population(
    candidates: &[crate::source_closure::structured_leaf_candidates::StructuredLeafCandidate],
) -> Result<(), String> {
    assert_eq!(candidates.len(), 182);
    let update = candidates
        .iter()
        .filter(|c| c.route.action_variant == "UpdateBuffer")
        .collect::<Vec<_>>();
    assert_eq!(update.len(), 14);
    for candidate in update {
        let bytes = serde_json::to_vec(&candidate.route).map_err(|error| error.to_string())?;
        assert_eq!(sha256_hex(&bytes), super::pins::ROUTE_SHA);
        assert_eq!(candidate.route.requirement_binding_ids.len(), 14);
    }
    let ids = candidates
        .iter()
        .map(|c| c.identity_fingerprint.as_str())
        .collect();
    assert_eq!(
        ids_sha(ids)?,
        "sha256:d8e1fae6853b6f3e634876040486f2d87f353685c2fa23b175d0b551def9cc53"
    );
    Ok(())
}
