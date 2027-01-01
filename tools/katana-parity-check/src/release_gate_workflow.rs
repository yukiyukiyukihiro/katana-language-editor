use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_sources::TEST_AND_BUILD_WORKFLOW;

#[cfg(test)]
#[path = "release_gate_test_workflow_tests.rs"]
mod tests;

impl ReleaseGateAudit {
    pub(crate) fn validate_test_and_build_workflow() -> Result<(), String> {
        Self::validate_test_and_build_workflow_from_lines(
            &TEST_AND_BUILD_WORKFLOW.lines().collect::<Vec<_>>(),
        )
    }

    pub(crate) fn validate_test_and_build_workflow_from_lines(
        lines: &[&str],
    ) -> Result<(), String> {
        reject_ignored_workflow_failures(lines)?;
        let test_job = Self::job_section(lines, "quality")?;
        Self::validate_test_and_build_checkout_layout(lines, test_job)?;
        let tests = Self::step_section(test_job, "Run tests")?;
        Self::validate_required_step(
            tests,
            "test-and-build Run tests",
            "if: matrix.os != 'ubuntu-latest'",
            "run: just unit-test",
        )?;
        let linux_tests = Self::step_section(test_job, "Run Linux tests")?;
        Self::validate_required_step(
            linux_tests,
            "test-and-build Run Linux tests",
            "if: matrix.os == 'ubuntu-latest'",
            "run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just unit-test",
        )?;
        let coverage = Self::step_section(test_job, "Run coverage")?;
        Self::validate_required_step(
            coverage,
            "test-and-build Run coverage",
            "if: matrix.os == 'ubuntu-latest'",
            "run: xvfb-run --auto-servernum --server-args=\"-screen 0 1280x1024x24\" just coverage",
        )
    }

    fn validate_test_and_build_checkout_layout(
        workflow: &[&str],
        test_job: &[&str],
    ) -> Result<(), String> {
        validate_checkout_environment(workflow, test_job)?;
        validate_checkout_paths(test_job)
    }

    fn validate_required_step(
        step: &[&str],
        label: &str,
        expected_condition: &str,
        expected_command: &str,
    ) -> Result<(), String> {
        let mut conditions = step
            .iter()
            .map(|line| line.trim())
            .filter(|line| line.starts_with("if:"));
        if conditions.next() != Some(expected_condition) || conditions.next().is_some() {
            return Err(format!("{label} step must require `{expected_condition}`"));
        }
        let mut commands = step
            .iter()
            .map(|line| line.trim())
            .filter(|line| line.starts_with("run:"));
        if commands.next() != Some(expected_command) || commands.next().is_some() {
            return Err(format!(
                "{label} step must run `{}`",
                expected_command.trim_start_matches("run: ")
            ));
        }
        Ok(())
    }
}

fn validate_checkout_environment(workflow: &[&str], test_job: &[&str]) -> Result<(), String> {
    validate_checkout_line(workflow, "KATANA_REPO: ${{ github.workspace }}/katana")?;
    validate_checkout_line(test_job, "working-directory: katana-language-editor")
}

fn validate_checkout_line(lines: &[&str], expected: &str) -> Result<(), String> {
    if lines.iter().any(|line| line.trim() == expected) {
        Ok(())
    } else {
        Err(format!(
            "test-and-build workflow must keep fixed KatanA outside the KLE scan root: missing `{expected}`"
        ))
    }
}

fn validate_checkout_paths(test_job: &[&str]) -> Result<(), String> {
    let kle_checkout = ReleaseGateAudit::step_section(test_job, "Checkout KLE")?;
    if !kle_checkout
        .iter()
        .any(|line| line.trim() == "path: katana-language-editor")
    {
        return Err(
            "test-and-build KLE checkout must use the isolated `katana-language-editor` path"
                .to_string(),
        );
    }
    validate_fixed_katana_checkout(test_job)
}

fn validate_fixed_katana_checkout(test_job: &[&str]) -> Result<(), String> {
    let katana_checkout =
        ReleaseGateAudit::step_section(test_job, "Checkout fixed KatanA reference")?;
    if !katana_checkout
        .iter()
        .any(|line| line.trim() == "path: katana")
    {
        return Err(
            "test-and-build fixed KatanA checkout must remain a KLE sibling checkout".to_string(),
        );
    }
    ReleaseGateAudit::validate_fixed_source_closure_katana_checkout(test_job)
}

fn reject_ignored_workflow_failures(lines: &[&str]) -> Result<(), String> {
    if lines
        .iter()
        .any(|line| line.trim_start().starts_with("continue-on-error:"))
    {
        return Err("test-and-build workflow must not ignore job or step failures".to_string());
    }
    Ok(())
}

impl ReleaseGateAudit {
    pub(crate) fn job_section<'lines, 'line>(
        lines: &'lines [&'line str],
        job: &str,
    ) -> Result<&'lines [&'line str], String> {
        let header = format!("  {job}:");
        let starts = lines
            .iter()
            .enumerate()
            .filter_map(|(index, line)| (*line == header).then_some(index))
            .collect::<Vec<_>>();
        if starts.is_empty() {
            return Err(format!("source-closure workflow is missing {job} job"));
        }
        if starts.len() != 1 {
            return Err(format!(
                "source-closure workflow must define exactly one {job} job"
            ));
        }
        let start = starts[0];
        let end = lines
            .iter()
            .enumerate()
            .skip(start + 1)
            .find(|(_, line)| line.starts_with("  ") && !line.starts_with("    "))
            .map(|(index, _)| index)
            .unwrap_or(lines.len());
        if end <= start + 1 {
            return Err(format!(
                "source-closure workflow {job} job must not be empty"
            ));
        }
        Ok(&lines[start + 1..end])
    }

    pub(crate) fn exact_trimmed_line<'a>(
        lines: &[&'a str],
        expected: &str,
    ) -> Result<&'a str, String> {
        lines
            .iter()
            .find(|line| line.trim() == expected)
            .copied()
            .ok_or_else(|| format!("source-closure native host E2E is missing `{expected}`"))
    }

    pub(crate) fn step_section<'lines, 'line>(
        lines: &'lines [&'line str],
        step_name: &str,
    ) -> Result<&'lines [&'line str], String> {
        let header = format!("      - name: {step_name}");
        let start = lines
            .iter()
            .position(|line| *line == header)
            .ok_or_else(|| format!("source-closure workflow is missing `{step_name}` step"))?;
        let end = lines
            .iter()
            .enumerate()
            .skip(start + 1)
            .find(|(_, line)| line.starts_with("      - name:"))
            .map(|(index, _)| index)
            .unwrap_or(lines.len());
        Ok(&lines[start..end])
    }
}
