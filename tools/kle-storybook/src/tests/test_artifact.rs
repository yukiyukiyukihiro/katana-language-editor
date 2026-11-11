pub(super) fn test_artifact_dir(name: &str) -> std::io::Result<tempfile::TempDir> {
    tempfile::Builder::new()
        .prefix(&format!("kle-storybook-{name}-"))
        .tempdir()
}

#[test]
fn generated_test_directory_is_owned_until_drop() -> std::io::Result<()> {
    let directory = test_artifact_dir("lifecycle")?;
    let path = directory.path().to_owned();
    std::fs::write(path.join("generated.txt"), "generated")?;
    assert!(path.join("generated.txt").is_file());
    drop(directory);
    assert!(!path.exists());
    Ok(())
}
