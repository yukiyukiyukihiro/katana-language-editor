use super::{fixture, run};
use serde_json::{Value, json};
use std::{error::Error, fs};

fn install_nontext_state(dir: &std::path::Path, state: &Value) -> Result<(), Box<dyn Error>> {
    for (name, boundary) in [
        ("in.forwarding.json", "after"),
        ("out.forwarding.json", "before"),
        ("out.forwarding.json", "after"),
    ] {
        let path = dir.join(name);
        let mut record: Value = serde_json::from_slice(&fs::read(&path)?)?;
        record["host"][boundary] = state.clone();
        fs::write(path, record.to_string())?;
    }
    Ok(())
}

fn assert_epoch_change_is_rejected(dir: &std::path::Path) -> Result<(), Box<dyn Error>> {
    let path = dir.join("out.forwarding.json");
    let mut record: Value = serde_json::from_slice(&fs::read(&path)?)?;
    record["host"]["after"]["binding_epoch"] = json!(2);
    fs::write(path, record.to_string())?;
    assert!(
        run(dir)
            .err()
            .ok_or("stale nontext accepted")?
            .contains("settled host state")
    );
    Ok(())
}

#[test]
fn nontext_binding_changes_cannot_reuse_a_settled_frame() -> Result<(), Box<dyn Error>> {
    for state in [
        json!({"kind":"none","binding_epoch":1}),
        json!({"kind":"unloaded","path":"x","binding_epoch":1,"active_index":0}),
        json!({"kind":"invalid_raw","binding_epoch":1,"index":4,"len":1}),
    ] {
        let (dir, _, _) = fixture()?;
        install_nontext_state(dir.path(), &state)?;
        run(dir.path())?;
        assert_epoch_change_is_rejected(dir.path())?;
    }
    Ok(())
}
