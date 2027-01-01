#[test]
fn immutable_output_does_not_replace_an_existing_file() -> Result<(), String> {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|error| error.to_string())?
        .as_nanos();
    let path = std::env::temp_dir().join(format!(
        "kle-mapping-output-{}-{nonce}.json",
        std::process::id()
    ));
    super::write_json(&path, &vec!["original"], "test output")?;
    let replacement = super::write_json(&path, &vec!["replacement"], "test output");
    let bytes = std::fs::read(&path).map_err(|error| error.to_string())?;
    std::fs::remove_file(&path).map_err(|error| error.to_string())?;
    assert!(replacement.is_err());
    let actual: Vec<String> = serde_json::from_slice(&bytes).map_err(|error| error.to_string())?;
    assert_eq!(actual, ["original"]);
    Ok(())
}
