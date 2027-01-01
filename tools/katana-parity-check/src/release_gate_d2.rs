use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_sources::{JUSTFILE, RELEASE_WORKFLOW, TEST_AND_BUILD_WORKFLOW};

#[path = "release_gate_d2_contract.rs"]
mod contract;
#[path = "release_gate_d2_publication.rs"]
mod publication;
#[path = "release_gate_d2_quality.rs"]
mod quality;
#[cfg(test)]
#[path = "release_gate_d2_tests.rs"]
mod tests;

const NATIVE: &str = include_str!("../../../.github/workflows/d2-native-acceptance.yml");
const PREFLIGHT: &str = include_str!("../../../.github/workflows/release-preflight.yml");
const STORYBOOK: &str = include_str!("../../kle-storybook/Cargo.toml");

impl ReleaseGateAudit {
    pub(crate) fn validate_d2_native_wiring() -> Result<(), String> {
        Self::validate_d2_native_sources(
            NATIVE,
            TEST_AND_BUILD_WORKFLOW,
            PREFLIGHT,
            RELEASE_WORKFLOW,
            STORYBOOK,
            JUSTFILE,
        )
    }

    fn validate_d2_native_sources(
        native: &str,
        ci: &str,
        preflight: &str,
        release: &str,
        manifest: &str,
        justfile: &str,
    ) -> Result<(), String> {
        if native.trim_end() != contract::NATIVE_WORKFLOW {
            return Err("D2 native workflow must retain the fixed isolated protocol".into());
        }
        for caller in [ci, preflight, release] {
            if caller
                .lines()
                .any(|line| line.trim_start().starts_with("continue-on-error:"))
            {
                return Err("D2 callers must not ignore failed gates".into());
            }
        }
        Self::validate_d2_quality_producers(ci, preflight, justfile)?;
        Self::validate_d2_features(manifest)?;
        Self::validate_d2_job(ci, "d2-native", contract::CI_NATIVE_CALL)?;
        Self::validate_d2_job(ci, "test", contract::CI_RESULT_GATE)?;
        Self::validate_d2_job(preflight, "d2-native", contract::CI_NATIVE_CALL)?;
        Self::validate_d2_job(preflight, "preflight", contract::PREFLIGHT_RESULT_GATE)?;
        Self::validate_d2_job(
            release,
            "source-closure",
            contract::RELEASE_SOURCE_CLOSURE_CALL,
        )?;
        Self::validate_d2_job(release, "d2-native", contract::RELEASE_NATIVE_CALL)?;
        Self::validate_d2_job(release, "native-ime", contract::RELEASE_IME_CALL)?;
        Self::validate_d2_release(release)?;
        Self::validate_d2_recipes(justfile)
    }

    pub(super) fn validate_d2_job(source: &str, id: &str, expected: &str) -> Result<(), String> {
        let lines = source.lines().collect::<Vec<_>>();
        let body = Self::job_section(&lines, id)?;
        let actual = format!("  {id}:\n{}", body.join("\n"));
        if actual.trim_end() != expected {
            return Err(format!(
                "D2 {id} job must keep its exact fail-closed wiring"
            ));
        }
        Ok(())
    }

    fn validate_d2_features(manifest: &str) -> Result<(), String> {
        let parsed: toml::Value = toml::from_str(manifest).map_err(|error| error.to_string())?;
        let features = parsed
            .get("features")
            .and_then(toml::Value::as_table)
            .ok_or("D2 requires explicit features")?;
        let empty = toml::Value::Array(Vec::new());
        let native = toml::Value::Array(vec![toml::Value::String(
            "katana-ui-core/native-ime-evidence".into(),
        )]);
        if features.len() != 2
            || features.get("default") != Some(&empty)
            || features.get("native-acceptance") != Some(&native)
        {
            return Err("D2 requires only KUC native IME evidence outside default features".into());
        }
        Ok(())
    }
}
