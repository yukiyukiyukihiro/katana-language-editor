use super::run_cli;

#[test]
fn membership_inspection_requires_input_and_rejects_publication_options() {
    let command = "inspect-canonical-memberships".to_string();
    assert!(matches!(
        run_cli(std::slice::from_ref(&command)),
        Err(error) if error.contains("missing required option --input")
    ));
    assert!(matches!(
        run_cli(&[command, "--canonical-root".into(), "artifacts".into()]),
        Err(error) if error.contains("--canonical-root")
    ));
}

#[test]
fn assemble_input_accepts_the_required_source_universe_option() {
    let arguments = vec![
        "assemble-input".to_string(),
        "--source-universe".to_string(),
        "source-universe.md".to_string(),
    ];

    assert!(matches!(
        run_cli(&arguments),
        Err(error) if error.contains("missing required option --output-dir")
    ));
}

#[test]
fn requirement_binding_diagnostic_dispatches_with_its_required_options() {
    let arguments = vec![
        "audit-requirement-bindings".to_string(),
        "--katana-repo".to_string(),
        "/tmp/katana".to_string(),
    ];

    assert!(matches!(
        run_cli(&arguments),
        Err(error) if error.contains("missing required option --output")
    ));
}

#[test]
fn leaf_enrichment_requires_immutable_source_artifacts() {
    let arguments = vec![
        "enrich-leaf-manifest".to_string(),
        "--input".to_string(),
        "leaf-manifest.json".to_string(),
    ];

    assert!(matches!(
        run_cli(&arguments),
        Err(error) if error.contains("missing required option --source-closure")
    ));
}

#[test]
fn annotation_catalog_requires_the_source_closure_artifact() {
    let arguments = vec![
        "emit-generic-annotation-catalog".to_string(),
        "--input".to_string(),
        "leaf-manifest.json".to_string(),
    ];

    assert!(matches!(
        run_cli(&arguments),
        Err(error) if error.contains("missing required option --source-closure")
    ));
}

#[test]
fn consumer_plan_requires_an_immutable_output() {
    let arguments = vec!["emit-consumer-plan".to_string()];
    assert!(
        matches!(run_cli(&arguments), Err(error) if error.contains("missing required option --output"))
    );
}

#[test]
fn consumer_artifact_validation_requires_canonical_inputs() {
    let arguments = vec![
        "validate-consumer-artifact".to_string(),
        "--artifact-dir".to_string(),
        "artifact".to_string(),
    ];
    assert!(
        matches!(run_cli(&arguments), Err(error) if error.contains("missing required option --input"))
    );
}

#[test]
fn total_mapping_validation_requires_immutable_source_inputs() {
    for (arguments, missing) in [
        (vec!["validate-total-mapping"], "--input"),
        (
            vec!["validate-total-mapping", "--input", "leaf-manifest.json"],
            "--source-closure",
        ),
        (
            vec![
                "validate-total-mapping",
                "--input",
                "leaf-manifest.json",
                "--source-closure",
                "source-closure.json",
            ],
            "--branches",
        ),
    ] {
        let arguments = arguments.into_iter().map(str::to_owned).collect::<Vec<_>>();
        assert!(matches!(
            run_cli(&arguments),
            Err(error) if error.contains(&format!("missing required option {missing}"))
        ));
    }
}

#[test]
fn total_mapping_validation_rejects_publication_options() {
    for option in ["--output", "--artifact-dir", "--profile-id", "--run-id"] {
        let arguments = vec![
            "validate-total-mapping".into(),
            option.into(),
            "unexpected-publication-value".into(),
        ];
        assert!(matches!(
            run_cli(&arguments),
            Err(error) if error == format!("unknown source-closure option: {option}")
        ));
    }
}

#[test]
fn total_mapping_validation_rejects_duplicate_immutable_input() {
    let arguments = [
        "validate-total-mapping",
        "--input",
        "first.json",
        "--input",
        "second.json",
    ]
    .map(str::to_owned);
    assert!(matches!(
        run_cli(&arguments),
        Err(error) if error == "option --input must occur exactly once"
    ));
}
