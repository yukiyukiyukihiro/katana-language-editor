use std::{error::Error, io, path::Path};

use serde_json::{Value, json};

use super::{
    SCHEMA,
    dto::{Hit, Response, Role, Status},
};

#[path = "tests/paths.rs"]
mod paths;
#[path = "tests/request.rs"]
mod request;
#[path = "tests/response.rs"]
mod response;
#[path = "tests/response_fields.rs"]
mod response_fields;
#[path = "tests/stdio.rs"]
mod stdio;

type TestResult = Result<(), Box<dyn Error>>;

fn root() -> &'static Path {
    if cfg!(windows) {
        Path::new(r"C:\kle-oracle")
    } else {
        Path::new("/kle-oracle")
    }
}

fn request_value() -> Value {
    json!({
        "schema": SCHEMA,
        "root": root(),
        "candidate_files": ["nested/one.md"],
        "query": "needle",
        "case_sensitive": false,
        "whole_word": false,
        "regex": false,
        "limit": 10,
    })
}

fn response() -> Response {
    Response {
        schema: SCHEMA.to_owned(),
        role: Role::Consumer,
        status: Status::Ok,
        hits: vec![Hit {
            relative_path: "nested/one.md".to_owned(),
            line_index: 0,
            start_byte: 0,
            end_byte: 6,
            snippet: "needle".to_owned(),
        }],
        unreadable: Vec::new(),
    }
}

fn duplicate_key(value: &Value, key: &str) -> Result<String, Box<dyn Error>> {
    let object = serde_json::to_string(value)?;
    let tail = object
        .strip_prefix('{')
        .ok_or_else(|| io::Error::other("test object required"))?;
    let field = value
        .get(key)
        .ok_or_else(|| io::Error::other("test field required"))?;
    Ok(format!("{{{}:{field},{tail}", serde_json::to_string(key)?))
}
