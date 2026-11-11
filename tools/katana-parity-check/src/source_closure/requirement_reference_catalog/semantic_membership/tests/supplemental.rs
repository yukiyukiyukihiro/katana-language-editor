use super::super::supplemental;
use super::{baseline, reference_root};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact, edge_model::SourceClosureFile,
    fixed_reference::SdkSourceRoot,
};

#[test]
fn four_core_files_are_sdk_observations_only_and_cannot_enter_closure() -> Result<(), String> {
    let value = super::super::retention::authenticate(&baseline()?)?;
    let mut closure: SourceClosureArtifact =
        serde_json::from_value(value["source_closure"].clone())
            .map_err(|error| error.to_string())?;
    supplemental::reject_admission(&closure)?;
    let sdk = SdkSourceRoot::open(std::path::Path::new(&reference_root()))?;
    let observations = supplemental::observe(&sdk)?;
    assert_eq!(observations.len(), 4);
    let values = serde_json::to_value(&observations).map_err(|error| error.to_string())?;
    for record in values.as_array().ok_or("supplement array missing")? {
        assert_eq!(record["canonical_admission"], "open");
        assert_eq!(record["origin"], "fixed_katana_workspace_outside_closure");
        let path = record["path"].as_str().ok_or("supplement path missing")?;
        assert!(!closure.files.iter().any(|file| file.path == path));
        closure.files.push(SourceClosureFile {
            path: path.into(),
            sha256: record["sha256"]
                .as_str()
                .ok_or("supplement hash missing")?
                .into(),
            incoming_edges: Vec::new(),
            classification: "not_admitted".into(),
            classification_rationale: "regression input only".into(),
        });
        assert!(supplemental::reject_admission(&closure).is_err());
        closure.files.pop();
    }
    assert_eq!(closure.files.len(), 612);
    Ok(())
}
