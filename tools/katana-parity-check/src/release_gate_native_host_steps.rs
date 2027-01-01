use crate::release_gate::ReleaseGateAudit;

const NATIVE_HOST_LAYOUT_ARTIFACT: &str =
    "source-closure-native-host-e2e-${{ github.run_id }}-${{ github.run_attempt }}";

pub(crate) const COLLECTION_STEP: &str = "Stage source closure for execution evidence";

pub(crate) struct NativeHostStepAudit;

impl NativeHostStepAudit {
    pub(crate) fn validate_native_host_layout_handoff(
        assemble: &[&str],
        native: &[&str],
    ) -> Result<(), String> {
        Self::validate_native_host_layout_upload(assemble)?;
        Self::validate_native_host_layout_download(native)
    }

    fn validate_native_host_layout_upload(assemble: &[&str]) -> Result<(), String> {
        let required_assemble = [
            "- name: Prepare native host E2E layout",
            "target/source-closure/native-host-e2e",
            "artifacts/source-derived-native-target.json",
            "artifacts/context-menu-target-manifest.json",
            "profiles/macos-latest/probe.json",
            "name: source-closure-native-host-e2e-${{ github.run_id }}-${{ github.run_attempt }}",
        ];
        for needle in required_assemble {
            if !assemble
                .iter()
                .any(|line| line.trim() == needle || line.contains(needle))
            {
                return Err(format!(
                    "source-closure assemble job is missing native host layout evidence `{needle}`"
                ));
            }
        }
        Ok(())
    }

    fn validate_native_host_layout_download(native: &[&str]) -> Result<(), String> {
        let required_native = [
            "- name: Download native host E2E layout",
            "name: source-closure-native-host-e2e-${{ github.run_id }}-${{ github.run_attempt }}",
            "path: katana-language-editor/target/source-closure",
        ];
        for needle in required_native {
            if !native.iter().any(|line| line.trim() == needle) {
                return Err(format!(
                    "source-closure native job is missing native host layout evidence `{needle}`"
                ));
            }
        }
        if !native
            .iter()
            .any(|line| line.contains(NATIVE_HOST_LAYOUT_ARTIFACT))
        {
            return Err(
                "source-closure native job must download the same-run native host layout artifact"
                    .to_string(),
            );
        }
        Ok(())
    }

    pub(crate) fn validate_collection_step(lines: &[&str]) -> Result<(), String> {
        let step = ReleaseGateAudit::step_section(lines, COLLECTION_STEP)?;
        let actual = step
            .iter()
            .map(|line| line.trim())
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect::<Vec<_>>();
        if actual
            .iter()
            .any(|line| line.contains("--artifact-dir") || line.contains("--canonical-root"))
        {
            return Err("source-closure collection step uses unsupported --artifact-dir or --canonical-root".into());
        }
        let expected = [
            "- name: Stage source closure for execution evidence",
            "id: source_closure_materialization",
            "working-directory: katana-language-editor",
            "run: >-",
            "cargo run --locked -p katana-parity-check -- source-closure stage-source-closure",
            "--input target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/assembled/source-closure-input.json",
            "--katana-repo ../katana",
        ];
        if actual != expected {
            return Err("source-closure collection step must run stage-source-closure with the fixed input and checkout".into());
        }
        Ok(())
    }

    pub(crate) fn validate_physical_test_step(lines: &[&str]) -> Result<(), String> {
        let step = ReleaseGateAudit::step_section(lines, "Run physical native host E2E")?;
        let command = step
            .iter()
            .map(|line| line.trim())
            .collect::<Vec<_>>()
            .join(" ");
        for expected in [
            "KATANA_REPO=../katana",
            "cargo test",
            "--manifest-path tools/katana-host-e2e/Cargo.toml",
            "--test physical_open_workspace",
        ] {
            if !command.contains(expected) {
                return Err(format!(
                    "physical native host E2E command is missing `{expected}`"
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn validate_full_editor_parity_gate_step(lines: &[&str]) -> Result<(), String> {
        let step = ReleaseGateAudit::step_section(lines, "Run full KatanA editor parity gate")?;
        let command = step
            .iter()
            .map(|line| line.trim())
            .collect::<Vec<_>>()
            .join(" ");
        let expected = "KATANA_REPO=../katana just full-parity-check";
        if !command.contains(expected) {
            return Err(format!(
                "full KatanA editor parity gate is missing `{expected}`"
            ));
        }
        Ok(())
    }
}
