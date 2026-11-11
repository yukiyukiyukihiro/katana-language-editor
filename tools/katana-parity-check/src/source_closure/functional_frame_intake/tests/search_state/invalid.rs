use super::{TestResult, fixture, install_state, run, write_frame};
use serde_json::{Value, json};

#[test]
fn missing_field_old_schema_and_bad_hash_report_their_own_failures() -> TestResult {
    assert_missing_search()?;
    assert_old_schema()?;
    assert_bad_hash()
}

fn assert_missing_search() -> TestResult {
    let (dir, _, _) = fixture()?;
    install_state(dir.path())?;
    write_frame(dir.path(), "in.forwarding.json", |v| {
        if let Some(object) = v["host"]["after"].as_object_mut() {
            object.remove("search");
        }
    })?;
    assert!(
        run(dir.path())
            .err()
            .ok_or("missing search accepted")?
            .contains("missing field `search`")
    );
    Ok(())
}

fn assert_old_schema() -> TestResult {
    let (dir, _, _) = fixture()?;
    write_frame(dir.path(), "in.forwarding.json", |v| {
        v["schema"] = json!("kle.functional-frame-forwarding.v1")
    })?;
    assert!(
        run(dir.path())
            .err()
            .ok_or("old schema accepted")?
            .contains("invalid forwarding header")
    );
    Ok(())
}

fn assert_bad_hash() -> TestResult {
    let (dir, _, _) = fixture()?;
    write_frame(dir.path(), "in.manifest.json", |v| {
        v["pixel_hash"] = json!("BAD")
    })?;
    assert!(
        run(dir.path())
            .err()
            .ok_or("bad hash accepted")?
            .contains("invalid lower-case SHA-256")
    );
    Ok(())
}

#[test]
fn invalid_search_semantics_are_rejected_before_pair_matching() -> TestResult {
    for value in matchranges() {
        assert_invalid("matches", value, "invalid search match range")?;
    }
    for (key, value, expected) in invalidproperties() {
        assert_invalid(key, value, expected)?;
    }
    Ok(())
}

fn matchranges() -> [Value; 6] {
    [
        json!([{"start":2,"end":4}]),
        json!([{"start":1,"end":1}]),
        json!([{"start":1,"end":4},{"start":1,"end":4}]),
        json!([{"start":0,"end":4},{"start":1,"end":5}]),
        json!([{"start":4,"end":5},{"start":1,"end":4}]),
        json!([{"start":1,"end":6}]),
    ]
}

fn invalidproperties() -> [(&'static str, Value, &'static str); 4] {
    [
        ("active_index", json!(1), "invalid search active index"),
        ("query", json!(""), "invalid search match range"),
        (
            "validation_error",
            json!("invalid"),
            "invalid search error state",
        ),
        (
            "pending_scroll",
            json!({"token":"t","target":{"ByteOffset":{"byte_offset":2}},"alignment":"Nearest"}),
            "invalid search scroll target",
        ),
    ]
}

fn assert_invalid(key: &str, value: Value, expected: &str) -> TestResult {
    let (dir, _, _) = fixture()?;
    install_state(dir.path())?;
    write_frame(dir.path(), "in.forwarding.json", |v| {
        v["host"]["after"]["search"][key] = value
    })?;
    let error = run(dir.path()).err().ok_or("invalid search accepted")?;
    assert!(error.contains(expected), "{key}: {error}");
    Ok(())
}

#[test]
fn invalid_regex_and_exact_scroll_shape_are_checked() -> TestResult {
    let (dir, _, _) = fixture()?;
    install_state(dir.path())?;
    write_frame(dir.path(), "in.forwarding.json", |v| {
        let search = &mut v["host"]["after"]["search"];
        search["regex"] = json!(true);
        search["validation_error"] = json!("invalid regex");
    })?;
    assert!(
        run(dir.path())
            .err()
            .ok_or("invalid regex accepted")?
            .contains("invalid search error state")
    );
    let (dir, _, _) = fixture()?;
    install_state(dir.path())?;
    write_frame(dir.path(), "in.forwarding.json", |v| {
        v["host"]["after"]["search"]["pending_scroll"] = json!({"token":"t", "target":{"ByteOffset":{"byte_offset":1,"extra":true}}, "alignment":"Nearest"});
    })?;
    assert!(
        run(dir.path())
            .err()
            .ok_or("extra scroll field accepted")?
            .contains("unknown field `extra`")
    );
    Ok(())
}

#[test]
fn invalid_regex_with_pending_scroll_is_rejected() -> TestResult {
    let (dir, _, _) = fixture()?;
    install_state(dir.path())?;
    write_frame(dir.path(), "in.forwarding.json", |record| {
        let search = &mut record["host"]["after"]["search"];
        search["query"] = json!("[");
        search["regex"] = json!(true);
        search["validation_error"] = json!("invalid regex");
        search["matches"] = serde_json::Value::Null;
        search["active_index"] = serde_json::Value::Null;
        search["pending_scroll"] = json!({"token":"t", "target":{"ByteRange":{"byte_start":1,"byte_end":4}}, "alignment":"Nearest"});
    })?;
    assert!(
        run(dir.path())
            .err()
            .ok_or("invalid regex scroll accepted")?
            .contains("invalid search error state")
    );
    Ok(())
}

#[test]
fn closed_missing_results_reject_active_or_pending() -> TestResult {
    for field in ["active_index", "pending_scroll"] {
        let (dir, _, _) = fixture()?;
        install_state(dir.path())?;
        write_frame(dir.path(), "in.forwarding.json", |record| {
            let search = &mut record["host"]["after"]["search"];
            search["visible"] = json!(false);
            search["matches"] = serde_json::Value::Null;
            search["active_index"] = serde_json::Value::Null;
            search[field] = if field == "active_index" {
                json!(0)
            } else {
                json!({"token":"t", "target":{"ByteOffset":{"byte_offset":1}}, "alignment":"Nearest"})
            };
        })?;
        assert!(
            run(dir.path())
                .err()
                .ok_or("invalid closed search accepted")?
                .contains("search matches missing")
        );
    }
    Ok(())
}

#[test]
fn regex_duplicate_zero_width_is_rejected() -> TestResult {
    let (dir, _, _) = fixture()?;
    install_state(dir.path())?;
    write_frame(dir.path(), "in.forwarding.json", |record| {
        let search = &mut record["host"]["after"]["search"];
        search["regex"] = json!(true);
        search["matches"] = json!([{"start":1,"end":1},{"start":1,"end":1}]);
    })?;
    assert!(
        run(dir.path())
            .err()
            .ok_or("duplicate accepted")?
            .contains("invalid search match range")
    );
    Ok(())
}
