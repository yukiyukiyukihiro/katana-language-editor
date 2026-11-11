use super::support::{args, fixture};
use super::{Doc, MediaResult, ORIGINAL, PreparedMedia, StorybookHost};
use serde_json::Value;
use std::{fs, io, path::Path};

pub(super) fn read(path: &Path) -> MediaResult<Vec<Value>> {
    let bytes = fs::read(path.join("functional-stage-index.json"))?;
    let index: Value = serde_json::from_slice(&bytes)?;
    assert_eq!(
        index["schema"].as_str(),
        Some("kle.functional-stage-index.v1")
    );
    assert_eq!(index["input_origin"].as_str(), Some("synthetic_raw_input"));
    for forbidden in [
        "run_id",
        "leaf_id",
        "profile_id",
        "native_origin",
        "passing",
    ] {
        assert!(index.get(forbidden).is_none());
    }
    Ok(index["stage_pairs"]
        .as_array()
        .ok_or("stage pair index missing")?
        .clone())
}

#[test]
fn occupied_stage_index_is_preserved_and_cannot_be_reported_as_success() -> MediaResult {
    let (directory, root) = fixture()?;
    let path = directory.path().join("media");
    let prepared = PreparedMedia::prepare(&args(&root, &path)?)?;
    let index = path.join("functional-stage-index.json");
    fs::write(&index, "retained index")?;
    let mut host = StorybookHost::functional_workspace(&root)?;
    let error = prepared
        .write(&mut host)
        .err()
        .ok_or("occupied index accepted")?;
    assert!(matches!(error.downcast_ref::<io::Error>(), Some(error)
        if error.kind() == io::ErrorKind::AlreadyExists));
    assert_eq!(fs::read_to_string(index)?, "retained index");
    host.expect_document("index failure keeps actual edit", &root, Doc::TYPED)?;
    host.expect_case_disk(&root, ORIGINAL)?;
    assert!(!path.join("search-motion-evidence.txt").exists());
    Ok(())
}
