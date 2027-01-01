use super::{TestResult, fixture, install_state, run, write_frame};
use serde_json::{Value, json};

#[test]
fn v2_text_search_is_accepted_and_tamper_is_rejected() -> TestResult {
    let (dir, _, _) = fixture()?;
    install_state(dir.path())?;
    run(dir.path())?;
    write_frame(dir.path(), "out.forwarding.json", |v| {
        v["host"]["before"]["search"]["query"] = json!("tampered")
    })?;
    assert!(
        run(dir.path())
            .err()
            .ok_or("tamper accepted")?
            .contains("settled host state")
    );
    Ok(())
}

fn set_regex_error(record: &mut Value) {
    for boundary in ["before", "after"] {
        let host = &mut record["host"][boundary];
        if host["kind"] == "text" {
            let search = &mut host["search"];
            search["query"] = json!("[");
            search["regex"] = json!(true);
            search["validation_error"] = json!("invalid regex");
            search["matches"] = Value::Null;
            search["active_index"] = Value::Null;
        }
    }
}

fn set_scroll(record: &mut Value, target: Value) {
    for boundary in ["before", "after"] {
        let host = &mut record["host"][boundary];
        if host["kind"] == "text" {
            host["search"]["pending_scroll"] = target.clone();
        }
    }
}

#[test]
fn valid_invalid_regex_and_scroll_wire_values_are_accepted() -> TestResult {
    for invalid_regex in [false, true] {
        let (dir, _, _) = fixture()?;
        install_state(dir.path())?;
        for file in ["in.forwarding.json", "out.forwarding.json"] {
            write_frame(dir.path(), file, |record| {
                if invalid_regex {
                    set_regex_error(record);
                } else {
                    set_scroll(
                        record,
                        json!({"token":"t", "target":{"ByteRange":{"byte_start":1,"byte_end":4}}, "alignment":"Nearest"}),
                    );
                }
            })?;
        }
        run(dir.path())?;
    }
    Ok(())
}

#[test]
fn adjacent_matches_are_accepted() -> TestResult {
    let (dir, _, _) = fixture()?;
    install_state(dir.path())?;
    for file in ["in.forwarding.json", "out.forwarding.json"] {
        write_frame(dir.path(), file, |record| {
            for boundary in ["before", "after"] {
                let host = &mut record["host"][boundary];
                if host["kind"] == "text" {
                    host["text"] = json!("a語");
                    host["search"]["query"] = json!(".");
                    host["search"]["regex"] = json!(true);
                    host["search"]["matches"] = json!([{"start":0,"end":1},{"start":1,"end":4}]);
                }
            }
        })?;
    }
    run(dir.path())?;
    Ok(())
}

#[test]
fn regex_zero_width_and_closed_search_are_accepted() -> TestResult {
    for closed in [false, true] {
        let (dir, _, _) = fixture()?;
        install_state(dir.path())?;
        for file in ["in.forwarding.json", "out.forwarding.json"] {
            write_frame(dir.path(), file, |record| {
                set_zero_width_or_closed_search(record, closed);
            })?;
        }
        run(dir.path())?;
    }
    Ok(())
}

fn set_zero_width_or_closed_search(record: &mut Value, closed: bool) {
    for boundary in ["before", "after"] {
        let host = &mut record["host"][boundary];
        if host["kind"] == "text" {
            let search = &mut host["search"];
            if closed {
                search["visible"] = json!(false);
                search["matches"] = Value::Null;
                search["active_index"] = Value::Null;
            } else {
                search["query"] = json!("^");
                search["regex"] = json!(true);
                search["matches"] = json!([{"start":0,"end":0}]);
            }
        }
    }
}
