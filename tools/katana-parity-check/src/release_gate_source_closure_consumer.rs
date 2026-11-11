use crate::release_gate::ReleaseGateAudit;
use crate::release_gate_source_closure_artifact::CANONICAL_ARTIFACT_DIRECTORY;

impl ReleaseGateAudit {
    pub(super) fn validate_consumer_job_dependencies(lines: &[&str]) -> Result<(), String> {
        let assemble = Self::job_section(lines, "assemble-validate-materialize")?;
        let producer = Self::job_section(lines, "produce-consumer-profile")?;
        let joined = Self::job_section(lines, "validate-joined-consumer")?;
        validate_capture_attempt(lines, assemble)?;
        validate_dependencies(producer, joined)?;
        validate_attempt_artifacts(assemble, producer, joined)?;
        validate_commands(assemble, joined)?;
        validate_join_order(joined)
    }
}

fn validate_capture_attempt(lines: &[&str], assemble: &[&str]) -> Result<(), String> {
    const ATTEMPT: &str = "${{ github.run_id }}-${{ github.run_attempt }}";
    let capture = ReleaseGateAudit::job_section(lines, "capture-profile")?;
    let upload = ReleaseGateAudit::step_section(capture, "Upload profile artifact")?;
    ReleaseGateAudit::exact_trimmed_line(
        upload,
        &format!("name: source-closure-profile-${{{{ matrix.profile }}}}-{ATTEMPT}"),
    )?;
    for (label, profile) in [
        ("macOS", "macos-latest"),
        ("Windows", "windows-latest"),
        ("Linux", "ubuntu-latest"),
    ] {
        let step = ReleaseGateAudit::step_section(
            assemble,
            &format!("Download {label} native profile artifact"),
        )?;
        ReleaseGateAudit::exact_trimmed_line(
            step,
            &format!("name: source-closure-profile-{profile}-{ATTEMPT}"),
        )?;
    }
    Ok(())
}

fn validate_commands(assemble: &[&str], joined: &[&str]) -> Result<(), String> {
    let mapping = ReleaseGateAudit::step_section(assemble, "Validate reviewed source mapping")?;
    ReleaseGateAudit::exact_trimmed_line(
        mapping,
        "cargo run --locked -p katana-parity-check -- source-closure emit-consumer-plan \\",
    )?;
    let prepare = ReleaseGateAudit::step_section(joined, "Prepare consumer join destination")?;
    ReleaseGateAudit::exact_trimmed_line(prepare, "working-directory: katana-language-editor")?;
    ReleaseGateAudit::exact_trimmed_line(
        prepare,
        "run: mkdir -p artifacts/v0-1-0/source-closure-input/4f6a6287c650a38633c7baeb544a92e739c68567",
    )?;
    validate_final_join(joined)
}

fn validate_final_join(joined: &[&str]) -> Result<(), String> {
    let join = ReleaseGateAudit::step_section(joined, "Join verified consumer profiles")?;
    for line in [
        "cargo run --locked -p katana-parity-check -- source-closure join-consumer-artifacts",
        "--input target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/source/leaf-manifest.json",
        "--source-closure target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/source/source-closure.json",
        "--branches target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/source/branch-catalog.json",
        "--mapping target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/source/generic-interaction-mapping.json",
        "--run-id \"${{ env.SOURCE_CLOSURE_RUN_ID }}\"",
        "--macos-artifact target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/consumer/macos-latest",
        "--windows-artifact target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/consumer/windows-latest",
        "--linux-artifact target/source-closure/${{ env.SOURCE_CLOSURE_RUN_ID }}/staging/consumer/ubuntu-latest",
    ] {
        ReleaseGateAudit::exact_trimmed_line(join, line)?;
    }
    ReleaseGateAudit::exact_trimmed_line(
        join,
        &format!("--output-dir {CANONICAL_ARTIFACT_DIRECTORY}"),
    )?;
    Ok(())
}

fn validate_dependencies(producer: &[&str], joined: &[&str]) -> Result<(), String> {
    for (job, section) in [("producer", producer), ("join", joined)] {
        if section.iter().map(|line| line.trim()).any(|line| {
            line.starts_with("if:")
                || line.starts_with("continue-on-error:")
                || line.contains("|| true")
        }) {
            return Err(format!("source-closure consumer {job} must fail closed"));
        }
    }
    ReleaseGateAudit::exact_trimmed_line(producer, "needs: assemble-validate-materialize")?;
    ReleaseGateAudit::exact_trimmed_line(producer, "runs-on: ${{ matrix.profile }}")?;
    ReleaseGateAudit::exact_trimmed_line(
        producer,
        "profile: [macos-latest, windows-latest, ubuntu-latest]",
    )?;
    ReleaseGateAudit::exact_trimmed_line(
        joined,
        "needs: [assemble-validate-materialize, produce-consumer-profile]",
    )?;
    let producer_step =
        ReleaseGateAudit::step_section(producer, "Produce validated consumer profile")?;
    ReleaseGateAudit::exact_trimmed_line(
        producer_step,
        "uses: ./katana-language-editor/.github/actions/source-closure-consumer-profile",
    )?;
    Ok(())
}

fn validate_attempt_artifacts(
    assemble: &[&str],
    producer: &[&str],
    joined: &[&str],
) -> Result<(), String> {
    let mapping =
        "name: source-closure-reviewed-mapping-${{ github.run_id }}-${{ github.run_attempt }}";
    validate_mapping_artifacts(assemble, producer, joined, mapping)?;
    validate_consumer_profile_artifacts(producer, joined)
}

fn validate_mapping_artifacts(
    assemble: &[&str],
    producer: &[&str],
    joined: &[&str],
    mapping: &str,
) -> Result<(), String> {
    for (job, step, name) in [
        (assemble, "Upload reviewed source mapping", mapping),
        (producer, "Download mapping review inputs", mapping),
        (joined, "Download mapping review inputs", mapping),
    ] {
        let step = ReleaseGateAudit::step_section(job, step)?;
        ReleaseGateAudit::exact_trimmed_line(step, name)?;
    }
    Ok(())
}

fn validate_consumer_profile_artifacts(producer: &[&str], joined: &[&str]) -> Result<(), String> {
    for (job, step, name) in [
        (
            producer,
            "Upload validated consumer profile",
            "name: source-closure-consumer-${{ matrix.profile }}-${{ github.run_id }}-${{ github.run_attempt }}",
        ),
        (
            joined,
            "Download macOS consumer profile",
            "name: source-closure-consumer-macos-latest-${{ github.run_id }}-${{ github.run_attempt }}",
        ),
        (
            joined,
            "Download Windows consumer profile",
            "name: source-closure-consumer-windows-latest-${{ github.run_id }}-${{ github.run_attempt }}",
        ),
        (
            joined,
            "Download Linux consumer profile",
            "name: source-closure-consumer-ubuntu-latest-${{ github.run_id }}-${{ github.run_attempt }}",
        ),
    ] {
        let step = ReleaseGateAudit::step_section(job, step)?;
        ReleaseGateAudit::exact_trimmed_line(step, name)?;
    }
    Ok(())
}

fn validate_join_order(joined: &[&str]) -> Result<(), String> {
    let mut next = 0;
    for name in [
        "Prepare consumer join destination",
        "Join verified consumer profiles",
        "Validate KLE release parity",
        "Upload assembled source-closure evidence",
    ] {
        let header = format!("      - name: {name}");
        let mut matches = joined
            .iter()
            .enumerate()
            .filter(|(_, line)| **line == header);
        let (index, _) = matches
            .next()
            .ok_or_else(|| format!("missing consumer join step: {name}"))?;
        if index < next || matches.next().is_some() {
            return Err(format!(
                "consumer join step is out of order or duplicated: {name}"
            ));
        }
        next = index + 1;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::ReleaseGateAudit;
    use crate::release_gate_sources::SOURCE_CLOSURE_WORKFLOW;

    #[test]
    fn release_gate_rejects_raw_profile_download_without_attempt() {
        let workflow = SOURCE_CLOSURE_WORKFLOW.replace(
            "name: source-closure-profile-windows-latest-${{ github.run_id }}-${{ github.run_attempt }}",
            "name: source-closure-profile-windows-latest-${{ github.run_id }}",
        );
        let lines = workflow.lines().collect::<Vec<_>>();
        assert!(matches!(
            ReleaseGateAudit::validate_consumer_job_dependencies(&lines),
            Err(message) if message.contains("source-closure-profile-windows-latest")
        ));
    }

    #[test]
    fn release_gate_rejects_consumer_join_without_output_parent() {
        let workflow = SOURCE_CLOSURE_WORKFLOW.replace(
            "run: mkdir -p artifacts/v0-1-0/source-closure-input/",
            "run: test -d artifacts/v0-1-0/source-closure-input/",
        );
        let lines = workflow.lines().collect::<Vec<_>>();
        assert!(matches!(
            ReleaseGateAudit::validate_consumer_job_dependencies(&lines),
            Err(message) if message.contains("mkdir -p artifacts/v0-1-0/source-closure-input")
        ));
    }

    #[test]
    fn release_gate_rejects_late_consumer_join_directory_preparation() {
        let joined = [
            "      - name: Join verified consumer profiles",
            "      - name: Prepare consumer join destination",
            "      - name: Validate KLE release parity",
            "      - name: Upload assembled source-closure evidence",
        ];
        assert!(super::validate_join_order(&joined).is_err());
    }

    #[test]
    fn release_gate_rejects_consumer_join_without_profile_dependency() {
        let workflow = SOURCE_CLOSURE_WORKFLOW.replace(
            "needs: [assemble-validate-materialize, produce-consumer-profile]",
            "needs: assemble-validate-materialize",
        );
        let lines = workflow.lines().collect::<Vec<_>>();
        assert!(ReleaseGateAudit::validate_consumer_job_dependencies(&lines).is_err());
    }

    #[test]
    fn release_gate_rejects_consumer_producer_with_disabled_failure() {
        let workflow = SOURCE_CLOSURE_WORKFLOW.replace(
            "      - name: Produce validated consumer profile",
            "      - name: Produce validated consumer profile\n        continue-on-error: true",
        );
        let lines = workflow.lines().collect::<Vec<_>>();
        assert!(matches!(
            ReleaseGateAudit::validate_consumer_job_dependencies(&lines),
            Err(message) if message.contains("consumer producer must fail closed")
        ));
    }
}
