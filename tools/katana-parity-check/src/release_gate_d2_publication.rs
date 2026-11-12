use crate::release_gate::ReleaseGateAudit;

use super::contract;

impl ReleaseGateAudit {
    pub(super) fn validate_d2_release(source: &str) -> Result<(), String> {
        let lines = source.lines().collect::<Vec<_>>();
        let body = Self::job_section(&lines, "release")?;
        let first_step = body
            .iter()
            .position(|line| line.starts_with("      - name:"))
            .ok_or("D2 release has no steps")?;
        Self::validate_d2_release_preamble(body, first_step)?;
        Self::validate_d2_release_proof_steps(body)?;
        Self::validate_d2_release_order(body, first_step)?;
        Self::validate_d2_release_receipt(body)
    }

    fn validate_d2_release_preamble(body: &[&str], first_step: usize) -> Result<(), String> {
        let preamble = format!("  release:\n{}", body[..first_step].join("\n"));
        if preamble.trim_end() != contract::RELEASE_PREAMBLE {
            return Err(
                "D2 release must always evaluate both dependencies including manual releases"
                    .into(),
            );
        }
        if body
            .iter()
            .any(|line| line.trim_start().starts_with("continue-on-error:"))
        {
            return Err("D2 release must not ignore failed proof".into());
        }
        Ok(())
    }

    fn validate_d2_release_proof_steps(body: &[&str]) -> Result<(), String> {
        for (name, expected) in [
            (
                "Require source closure and native success",
                contract::RELEASE_RESULTS,
            ),
            ("Download D2 native evidence", contract::RELEASE_DOWNLOAD),
            (
                "Verify D2 native publication proof",
                contract::RELEASE_PROOF,
            ),
        ] {
            if body
                .iter()
                .filter(|line| **line == format!("      - name: {name}"))
                .count()
                != 1
            {
                return Err(format!("D2 release requires exactly one {name}"));
            }
            let step = Self::step_section(body, name)?;
            if step.join("\n").trim_end() != expected {
                return Err(format!("D2 release proof step changed: {name}"));
            }
        }
        Ok(())
    }

    fn validate_d2_release_order(body: &[&str], first_step: usize) -> Result<(), String> {
        let ordered = [
            "Require source closure and native success",
            "Checkout",
            "Download validated source-closure evidence",
            "Download D2 native evidence",
            "Verify D2 native publication proof",
            "Release check",
            "Create release tag",
            "Create GitHub Release",
            "Publish crates.io",
        ]
        .iter()
        .map(|name| {
            body.iter()
                .position(|line| *line == format!("      - name: {name}"))
                .ok_or_else(|| format!("D2 release is missing {name}"))
        })
        .collect::<Result<Vec<_>, _>>()?;
        if ordered[0] != first_step || !ordered.windows(2).all(|pair| pair[0] < pair[1]) {
            return Err("D2 proof must precede every publication operation".into());
        }
        Ok(())
    }

    fn validate_d2_release_receipt(body: &[&str]) -> Result<(), String> {
        let check = Self::step_section(body, "Release check")?;
        Self::exact_trimmed_line(
            check,
            "D2_NATIVE_RECEIPT: ${{ runner.temp }}/kle-d2-native-artifact/receipt.json",
        )?;
        Self::exact_trimmed_line(
            check,
            r#"run: xvfb-run --auto-servernum --server-args="-screen 0 1280x1024x24 -nolisten tcp" just VERSION="${{ steps.version.outputs.version }}" release-check"#,
        )?;
        Ok(())
    }

    pub(super) fn validate_d2_recipes(source: &str) -> Result<(), String> {
        Self::validate_d2_deferred_configuration(source)?;
        Self::validate_d2_canonical_recipes(source)?;
        Self::validate_d2_formal_release_check(source)
    }

    fn validate_d2_deferred_configuration(source: &str) -> Result<(), String> {
        for expected in [
            "D2_NATIVE_RECEIPT := env_var_or_default(\"D2_NATIVE_RECEIPT\", \"\")",
            "KATANA_REPO := env_var_or_default(\"KATANA_REPO\", \"\")",
            "COVERAGE_MIN_LINES := env_var_or_default(\"COVERAGE_MIN_LINES\", \"64\")",
        ] {
            if !source.lines().any(|line| line == expected) {
                return Err(format!(
                    "D2 Justfile must preserve deferred configuration: {expected}"
                ));
            }
        }
        Ok(())
    }

    fn validate_d2_canonical_recipes(source: &str) -> Result<(), String> {
        for expected in [
            "unit-test: diagnostic-probe-test isolated-runner-test\n    set -euo pipefail; receipt_dir=\"$(mktemp -d \"${KLE_D2_LOCAL_EVIDENCE_DIR:-${TMPDIR:-/tmp}}/kle-d2.XXXXXXXXXXXX\")\"; receipt_dir=\"$(cd \"$receipt_dir\" && pwd -P)\"; python3 scripts/testing/d2_native_acceptance.py base-tests --jobs {{JOBS}} --receipt \"$receipt_dir/receipt.json\"",
            "coverage:\n    set -euo pipefail; receipt_dir=\"$(mktemp -d \"${KLE_D2_LOCAL_EVIDENCE_DIR:-${TMPDIR:-/tmp}}/kle-d2.XXXXXXXXXXXX\")\"; receipt_dir=\"$(cd \"$receipt_dir\" && pwd -P)\"; python3 scripts/testing/d2_native_acceptance.py coverage --jobs {{JOBS}} --fail-under-lines {{COVERAGE_MIN_LINES}} --receipt \"$receipt_dir/receipt.json\"",
            "d2-native-receipt-check:\n    test -n \"{{D2_NATIVE_RECEIPT}}\"\n    python3 scripts/testing/d2_native_acceptance.py verify-receipt --receipt \"{{D2_NATIVE_RECEIPT}}\" --run-id \"${GITHUB_RUN_ID:?current GitHub run required}\" --run-attempt \"${GITHUB_RUN_ATTEMPT:?current GitHub attempt required}\" --expected-sha \"$(git rev-parse HEAD)\"",
        ] {
            let header = expected.lines().next().ok_or("D2 empty recipe contract")?;
            let lines = source.lines().collect::<Vec<_>>();
            let start = lines
                .iter()
                .position(|line| line.starts_with(header))
                .ok_or_else(|| format!("D2 recipe missing: {header}"))?;
            let end = start
                + 1
                + lines[start + 1..]
                    .iter()
                    .take_while(|line| line.starts_with("    "))
                    .count();
            if lines[start..end].join("\n") != expected {
                return Err(format!("D2 recipe must preserve canonical CLI: {header}"));
            }
        }
        Ok(())
    }

    fn validate_d2_formal_release_check(source: &str) -> Result<(), String> {
        if !source.contains("release-check: release-target-check release-check-clean-generated-artifacts\n    just d2-native-receipt-check\n    just release-verify") {
            return Err("D2 formal release-check must require remote proof before quality/publication".into());
        }
        Ok(())
    }
}
