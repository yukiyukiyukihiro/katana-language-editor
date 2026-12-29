use super::*;

#[test]
fn parse_task_states_reads_checkbox_state_regardless_of_task_order() -> Result<(), String> {
    let tasks = "- [ ] 12.4 Some text\n- [x] 12.4b Another\n";
    let states = parse_task_states(tasks)?;
    assert!(states.task_12_4_open());
    assert!(!states.task_12_4b_open());
    Ok(())
}

#[test]
fn parse_task_states_requires_both_tasks() {
    assert!(parse_task_states("- [ ] 12.4 only\n").is_err());
}

#[test]
fn validate_no_evidence_task_states_accepts_open_states() -> Result<(), String> {
    let task_states = TaskStates {
        task_12_4_checked: Some(false),
        task_12_4b_checked: Some(false),
    };
    validate_no_evidence_task_states(&task_states)
}

#[test]
fn validate_no_evidence_task_states_rejects_closed_12_4() {
    let task_states = TaskStates {
        task_12_4_checked: Some(true),
        task_12_4b_checked: Some(false),
    };
    assert!(matches!(
        validate_no_evidence_task_states(&task_states).as_ref(),
        Err(error) if error.contains("12.4 must be open")
    ));
}

#[test]
fn validate_no_evidence_task_states_rejects_closed_12_4b() {
    let task_states = TaskStates {
        task_12_4_checked: Some(false),
        task_12_4b_checked: Some(true),
    };
    assert!(matches!(
        validate_no_evidence_task_states(&task_states).as_ref(),
        Err(error) if error.contains("12.4b must be open")
    ));
}

#[test]
fn validate_evidence_task_states_rejects_open_12_4b() {
    let task_states = TaskStates {
        task_12_4_checked: Some(false),
        task_12_4b_checked: Some(false),
    };
    assert!(matches!(
        validate_evidence_task_states(&task_states, false).as_ref(),
        Err(error) if error.contains("12.4b must be completed")
    ));
}

#[test]
fn validate_evidence_task_states_accepts_open_12_4_when_gaps_exist() -> Result<(), String> {
    let task_states = TaskStates {
        task_12_4_checked: Some(false),
        task_12_4b_checked: Some(true),
    };
    validate_evidence_task_states(&task_states, true)
}

#[test]
fn validate_evidence_task_states_rejects_closed_12_4_when_gaps_exist() {
    let task_states = TaskStates {
        task_12_4_checked: Some(true),
        task_12_4b_checked: Some(true),
    };
    assert!(matches!(
        validate_evidence_task_states(&task_states, true).as_ref(),
        Err(error) if error.contains("12.4 must remain open")
    ));
}

#[test]
fn validate_evidence_task_states_rejects_open_12_4_when_no_gaps() {
    let task_states = TaskStates {
        task_12_4_checked: Some(false),
        task_12_4b_checked: Some(true),
    };
    assert!(matches!(
        validate_evidence_task_states(&task_states, false).as_ref(),
        Err(error) if error.contains("12.4 should be closed")
    ));
}

#[test]
fn validate_evidence_task_states_accepts_closed_12_4_when_no_gaps() -> Result<(), String> {
    let task_states = TaskStates {
        task_12_4_checked: Some(true),
        task_12_4b_checked: Some(true),
    };
    validate_evidence_task_states(&task_states, false)
}

#[test]
fn audit_dispatches_by_evidence_then_requires_matching_gap_state() -> Result<(), String> {
    let validate = ActualRepoTaskStateAudit::validate_task_state_matches_evidence;
    let absent = "- [ ] 12.4 Matrix\n- [ ] 12.4b Adapter\n";
    let partial = "- [ ] 12.4 Matrix\n- [x] 12.4b Adapter\n";
    let complete = "- [x] 12.4 Matrix\n- [x] 12.4b Adapter\n";
    validate(absent, false, true)?;
    validate(partial, true, true)?;
    validate(complete, true, false)?;
    assert!(validate(absent, true, true).is_err());
    assert!(validate(partial, false, true).is_err());
    assert!(validate(partial, true, false).is_err());
    assert!(validate(complete, true, true).is_err());
    Ok(())
}
