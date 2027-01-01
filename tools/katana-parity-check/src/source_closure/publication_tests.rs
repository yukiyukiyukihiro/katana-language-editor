use super::*;

#[test]
fn triple_publication_rolls_back_all_prior_artifacts_when_later_publish_fails()
-> Result<(), Box<dyn std::error::Error>> {
    let root = std::env::temp_dir().join(format!(
        "kpc-pair-publication-{}-{}",
        std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos()
    ));
    fs::create_dir_all(&root)?;
    let (temps, outputs) = transaction_paths(&root);
    fs::write(&temps[0], b"source")?;
    fs::write(&temps[1], b"branch")?;

    let result = crate::source_closure::materializer::SourceClosureMaterializer::publish_noncanonical_transaction_for_test(
        &crate::source_closure::materializer::PublicationPaths {
            source_temp: &temps[0], branch_temp: &temps[1], action_temp: &temps[2],
            leaf_temp: &temps[3], native_target_temp: &temps[4],
            source_output: &outputs[0], branch_output: &outputs[1], action_output: &outputs[2],
            leaf_output: &outputs[3], native_target_output: &outputs[4],
            context_menu_temp: &temps[5], context_menu_output: &outputs[5],
        },
    );

    let message = result.err().ok_or("branch publish must fail")?;
    assert!(message.contains("rolled back 2 published artifacts"));
    assert_prior_outputs_removed(&outputs)?;
    let _ = fs::remove_dir_all(root);
    Ok(())
}

#[test]
fn materializer_refuses_existing_action_origins_artifact_before_any_publish()
-> Result<(), Box<dyn std::error::Error>> {
    let fixture = fixture("immutable-action-origins")?;
    let verified =
        SourceClosureInputLoaderVerifier::load(&fixture.input_json).map_err(test_error)?;
    let artifact_dir = fixture.root.join("artifacts");
    fs::create_dir_all(&artifact_dir)?;
    fs::write(artifact_dir.join("action-origins.json"), b"immutable")?;

    let result =
        SourceClosureMaterializer::materialize(&verified, &fixture.katana_root, &artifact_dir);

    let message = match result {
        Ok(_) => {
            return Err(test_error("immutable action origins must reject"));
        }
        Err(error) => error,
    };
    assert!(message.contains("refusing to overwrite immutable source-closure artifact"));
    assert!(!artifact_dir.join("source-closure.json").exists());
    assert!(!artifact_dir.join("branch-catalog.json").exists());
    cleanup_dir(fixture.root)?;
    Ok(())
}

const PUBLICATION_ARTIFACT_COUNT: usize = 6;

fn transaction_paths(
    root: &std::path::Path,
) -> (
    [std::path::PathBuf; PUBLICATION_ARTIFACT_COUNT],
    [std::path::PathBuf; PUBLICATION_ARTIFACT_COUNT],
) {
    let temps = [
        root.join(".source-closure.json.tmp"),
        root.join(".branch-catalog.json.tmp"),
        root.join(".action-origins.json.tmp"),
        root.join(".leaf-manifest.json.tmp"),
        root.join(".source-derived-native-target.json.tmp"),
        root.join(".context-menu-target-manifest.json.tmp"),
    ];
    let outputs = [
        root.join("source-closure.json"),
        root.join("branch-catalog.json"),
        root.join("action-origins.json"),
        root.join("leaf-manifest.json"),
        root.join("source-derived-native-target.json"),
        root.join("context-menu-target-manifest.json"),
    ];
    (temps, outputs)
}

fn assert_prior_outputs_removed(
    outputs: &[std::path::PathBuf; PUBLICATION_ARTIFACT_COUNT],
) -> Result<(), String> {
    assert!(
        !outputs[0].exists(),
        "source final must not remain when branch final is absent"
    );
    assert!(!outputs[1].exists());
    assert!(!outputs[2].exists());
    Ok(())
}
