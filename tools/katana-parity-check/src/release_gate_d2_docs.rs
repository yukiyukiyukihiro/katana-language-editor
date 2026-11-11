use crate::release_gate::ReleaseGateAudit;

impl ReleaseGateAudit {
    pub(super) fn validate_d2_doc_routes(source: &str) -> Result<(), String> {
        let lines = source.lines().collect::<Vec<_>>();
        for (recipe, required) in [
            ("check", &["unit-test"][..]),
            ("pre-push-check", &["unit-test"][..]),
            ("release-verify", &["check", "coverage"][..]),
            (
                "release-preflight-check",
                &["release-target-check", "pre-push-check", "coverage"][..],
            ),
        ] {
            let prefix = format!("{recipe}:");
            if lines
                .iter()
                .filter(|line| line.starts_with(&prefix))
                .count()
                != 1
            {
                return Err(format!("D2 docs2 requires exactly one {recipe} recipe"));
            }
            let dependencies = Self::dependencies_for_recipe(&lines, recipe)?;
            if required.iter().any(|item| !dependencies.contains(item)) {
                return Err(format!(
                    "D2 docs2 must reach base-tests via {recipe}, not a native-only receipt"
                ));
            }
        }
        Ok(())
    }
}
