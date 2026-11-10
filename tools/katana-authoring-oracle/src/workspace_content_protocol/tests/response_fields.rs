use serde_json::json;

use super::{TestResult, duplicate_key, response};
use crate::workspace_content_protocol::dto::{Hit, Response, Role, Unreadable};

#[test]
fn rejects_response_unknown_missing_duplicate_and_wrong_types() -> TestResult {
    let original = serde_json::to_value(response())?;
    let fields = original.as_object().ok_or("test object required")?;
    for key in fields.keys() {
        let text = duplicate_key(&original, key)?;
        assert!(serde_json::from_str::<Response>(&text).is_err());
        let mut reduced = fields.clone();
        reduced.remove(key);
        assert!(serde_json::from_value::<Response>(json!(reduced)).is_err());
    }
    let mut unknown = original.clone();
    unknown["extra"] = json!(0);
    assert!(serde_json::from_value::<Response>(unknown).is_err());
    for (field, invalid) in [
        ("schema", json!(true)),
        ("role", json!("other")),
        ("status", json!("error")),
        ("hits", json!({})),
        ("unreadable", json!(null)),
    ] {
        let mut value = original.clone();
        value[field] = invalid;
        assert!(serde_json::from_value::<Response>(value).is_err());
    }
    Ok(())
}

#[test]
fn rejects_hit_unknown_missing_and_duplicate_fields() -> TestResult {
    let value = serde_json::to_value(response())?;
    let hit = &value["hits"][0];
    let fields = hit.as_object().ok_or("test hit object required")?;
    for key in fields.keys() {
        assert!(serde_json::from_str::<Hit>(&duplicate_key(hit, key)?).is_err());
        let mut reduced = fields.clone();
        reduced.remove(key);
        assert!(serde_json::from_value::<Hit>(json!(reduced)).is_err());
    }
    let mut unknown = hit.clone();
    unknown["extra"] = json!(true);
    assert!(serde_json::from_value::<Hit>(unknown).is_err());
    Ok(())
}

#[test]
fn rejects_non_integer_negative_and_overflow_hit_coordinates() -> TestResult {
    let value = serde_json::to_value(response())?;
    for field in ["line_index", "start_byte", "end_byte"] {
        for invalid in [json!(true), json!(1.0), json!(-1), json!("0"), json!(null)] {
            let mut hit = value["hits"][0].clone();
            hit[field] = invalid;
            assert!(serde_json::from_value::<Hit>(hit).is_err());
        }
        let mut hit = value["hits"][0].clone();
        hit[field] = json!(usize::MAX);
        let text = serde_json::to_string(&hit)?;
        let overflowing = text.replace(&usize::MAX.to_string(), &format!("{}0", usize::MAX));
        assert!(serde_json::from_str::<Hit>(&overflowing).is_err());
    }
    Ok(())
}

#[test]
fn rejects_non_string_hit_path_and_snippet() -> TestResult {
    let value = serde_json::to_value(response())?;
    for field in ["relative_path", "snippet"] {
        let mut hit = value["hits"][0].clone();
        hit[field] = json!(false);
        assert!(serde_json::from_value::<Hit>(hit).is_err());
    }
    Ok(())
}

#[test]
fn rejects_unreadable_unknown_missing_duplicate_and_wrong_types() -> TestResult {
    let value = json!({"relative_path": "missing.md", "error_kind": "NotFound"});
    let fields = value.as_object().ok_or("diagnostic object required")?;
    for key in fields.keys() {
        let text = duplicate_key(&value, key)?;
        assert!(serde_json::from_str::<Unreadable>(&text).is_err());
        let mut reduced = fields.clone();
        reduced.remove(key);
        assert!(serde_json::from_value::<Unreadable>(json!(reduced)).is_err());
        let mut invalid = value.clone();
        invalid[key] = json!(false);
        assert!(serde_json::from_value::<Unreadable>(invalid).is_err());
    }
    let mut unknown = value.clone();
    unknown["extra"] = json!(true);
    assert!(serde_json::from_value::<Unreadable>(unknown).is_err());
    Ok(())
}

#[test]
fn rejects_empty_non_ascii_or_non_alphabetic_error_kind() {
    for invalid in [
        "",
        "Not Found",
        "Not_Found",
        "NotFound1",
        "NotFound\n",
        "NotFound\t",
        "未発見",
        "NotFöund",
    ] {
        let mut value = response();
        value.unreadable.push(Unreadable {
            relative_path: "missing.md".to_owned(),
            error_kind: invalid.to_owned(),
        });
        assert!(value.validate(Role::Consumer).is_err());
    }
}

#[test]
fn accepts_nonempty_ascii_alphabetic_error_kind() -> TestResult {
    for valid in [
        "NotFound",
        "InvalidData",
        "PermissionDenied",
        "Other",
        "Uncategorized",
    ] {
        let mut value = response();
        value.unreadable.push(Unreadable {
            relative_path: "missing.md".to_owned(),
            error_kind: valid.to_owned(),
        });
        value.validate(Role::Consumer)?;
    }
    Ok(())
}
