use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_sources::TEST_AND_BUILD_WORKFLOW;

const REQUIRED_STEPS: &[(&str, &str, &str)] = &[
    (
        "Run tests",
        "if: matrix.os != 'ubuntu-latest'",
        "run: just unit-test",
    ),
    (
        "Run Linux tests",
        "if: matrix.os == 'ubuntu-latest'",
        "run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just unit-test",
    ),
    (
        "Run coverage",
        "if: matrix.os == 'ubuntu-latest'",
        "run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just coverage",
    ),
];

#[test]
fn test_and_build_workflow_enforces_strict_unit_and_coverage_routes() -> Result<(), String> {
    ReleaseGateAudit::validate_test_and_build_workflow()
}

#[test]
fn test_and_build_workflow_rejects_ignored_failures() {
    for (anchor, replacement) in [
        (
            "        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just coverage",
            "        continue-on-error: true\n        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just coverage",
        ),
        (
            "        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just unit-test",
            "        continue-on-error: true\n        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just unit-test",
        ),
        ("  test:", "  test:\n    continue-on-error: true"),
    ] {
        assert!(TEST_AND_BUILD_WORKFLOW.contains(anchor));
        let workflow = TEST_AND_BUILD_WORKFLOW.replacen(anchor, replacement, 1);
        let lines = workflow.lines().collect::<Vec<_>>();
        let result = ReleaseGateAudit::validate_test_and_build_workflow_from_lines(&lines);
        assert!(matches!(result, Err(error) if error.contains("must not ignore")));
    }
}

#[test]
fn test_and_build_workflow_rejects_missing_commands() {
    for command in [
        "run: just unit-test",
        "run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just unit-test",
        "run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just coverage",
    ] {
        assert!(TEST_AND_BUILD_WORKFLOW.contains(command));
        let workflow = TEST_AND_BUILD_WORKFLOW.replacen(command, "run: just help", 1);
        let lines = workflow.lines().collect::<Vec<_>>();
        let result = ReleaseGateAudit::validate_test_and_build_workflow_from_lines(&lines);
        assert!(
            matches!(&result, Err(error) if error.contains("must run")),
            "{command}: {result:?}"
        );
    }
}

#[test]
fn test_and_build_workflow_rejects_duplicate_guards_and_commands() {
    for (step_name, condition, command) in REQUIRED_STEPS {
        reject_duplicate_step_values(step_name, condition, command);
    }
}

fn reject_duplicate_step_values(step_name: &str, condition: &str, command: &str) {
    let anchor = format!("      - name: {step_name}\n        {condition}\n        {command}");
    assert!(
        TEST_AND_BUILD_WORKFLOW.contains(&anchor),
        "mutation anchor missing: {anchor}"
    );
    for duplicate in [condition, "if: false", command, "run: just help"] {
        for replacement in [
            format!("{anchor}\n        {duplicate}"),
            format!(
                "      - name: {step_name}\n        {duplicate}\n        {condition}\n        {command}"
            ),
        ] {
            let workflow = TEST_AND_BUILD_WORKFLOW.replacen(&anchor, &replacement, 1);
            let lines = workflow.lines().collect::<Vec<_>>();
            let result = ReleaseGateAudit::validate_test_and_build_workflow_from_lines(&lines);
            assert!(
                result.is_err(),
                "{step_name}: accepted duplicate {duplicate}"
            );
        }
    }
}

#[test]
fn test_and_build_workflow_rejects_invalid_unit_and_coverage_guards() {
    for (anchor, replacement) in [
        (
            "        if: matrix.os != 'ubuntu-latest'\n        run: just unit-test",
            "        if: matrix.os == 'ubuntu-latest'\n        run: just unit-test",
        ),
        (
            "        if: matrix.os == 'ubuntu-latest'\n        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just unit-test",
            "        if: matrix.os != 'ubuntu-latest'\n        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just unit-test",
        ),
        (
            "        if: matrix.os == 'ubuntu-latest'\n        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just coverage",
            "        if: matrix.os != 'ubuntu-latest'\n        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just coverage",
        ),
    ] {
        assert!(
            TEST_AND_BUILD_WORKFLOW.contains(anchor),
            "mutation anchor missing: {anchor}"
        );
        let workflow = TEST_AND_BUILD_WORKFLOW.replacen(anchor, replacement, 1);
        let lines = workflow.lines().collect::<Vec<_>>();
        assert!(ReleaseGateAudit::validate_test_and_build_workflow_from_lines(&lines).is_err());
    }
}

#[test]
fn test_and_build_workflow_rejects_native_bypasses_and_ignored_failures() {
    for (anchor, replacement) in [
        (
            "        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just unit-test",
            "        run: just unit-test",
        ),
        (
            "        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just coverage",
            "        run: just coverage",
        ),
        (
            "        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just unit-test",
            "        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just unit-test || true",
        ),
        (
            "        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just coverage",
            "        run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just coverage || true",
        ),
    ] {
        assert!(
            TEST_AND_BUILD_WORKFLOW.contains(anchor),
            "mutation anchor missing: {anchor}"
        );
        let workflow = TEST_AND_BUILD_WORKFLOW.replacen(anchor, replacement, 1);
        let lines = workflow.lines().collect::<Vec<_>>();
        assert!(ReleaseGateAudit::validate_test_and_build_workflow_from_lines(&lines).is_err());
    }
}

#[test]
fn test_and_build_workflow_rejects_nested_fixed_katana_checkout() {
    for (anchor, replacement) in [
        (
            "        working-directory: katana-language-editor",
            "        working-directory: .",
        ),
        (
            "          path: katana-language-editor",
            "          path: .",
        ),
        (
            "          path: katana",
            "          path: katana-language-editor/katana",
        ),
        (
            "  KATANA_REPO: ${{ github.workspace }}/katana",
            "  KATANA_REPO: ${{ github.workspace }}/katana-language-editor/katana",
        ),
    ] {
        assert!(TEST_AND_BUILD_WORKFLOW.contains(anchor));
        let workflow = TEST_AND_BUILD_WORKFLOW.replacen(anchor, replacement, 1);
        let lines = workflow.lines().collect::<Vec<_>>();
        let result = ReleaseGateAudit::validate_test_and_build_workflow_from_lines(&lines);
        assert!(
            matches!(result, Err(error) if error.contains("KatanA") || error.contains("checkout"))
        );
    }
}
