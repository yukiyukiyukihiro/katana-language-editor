use super::{TestResult, assert_session_matches_view, saved_session_bytes};
use serde_json::Value;

#[test]
fn checked_session_bytes_reject_changed_pin_active_path_and_group_fields() -> TestResult {
    let (fixture, _, _) = super::super::setup()?;
    let bytes = saved_session_bytes(&fixture)?;
    assert_session_matches_view(&fixture, &bytes)?;
    let original: Value = serde_json::from_slice(&bytes)?;

    let mut altered_pin = original.clone();
    altered_pin["tabs"][0]["pinned"] = Value::Bool(
        !original["tabs"][0]["pinned"]
            .as_bool()
            .ok_or("persisted pin is not a boolean")?,
    );
    assert!(assert_session_matches_view(&fixture, &serde_json::to_vec(&altered_pin)?).is_err());

    let mut altered_active_path = original.clone();
    altered_active_path["active_path"] = Value::String("/distinct/active.md".into());
    assert!(
        assert_session_matches_view(&fixture, &serde_json::to_vec(&altered_active_path)?).is_err()
    );

    let mut altered_group = original;
    altered_group["groups"][0]["name"] = Value::String("altered".into());
    assert!(assert_session_matches_view(&fixture, &serde_json::to_vec(&altered_group)?).is_err());
    Ok(())
}
