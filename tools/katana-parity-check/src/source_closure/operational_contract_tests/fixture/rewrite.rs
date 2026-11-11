const CAPTURE_ID_PARTS: usize = 3;

pub(super) fn rewrite_value(value: &mut serde_json::Value, run_id: &str) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, value) in map.iter_mut() {
                if key == "capture_id"
                    && let serde_json::Value::String(capture_id) = value
                {
                    let suffix = capture_id
                        .splitn(CAPTURE_ID_PARTS, "::")
                        .nth(2)
                        .unwrap_or("capture");
                    *capture_id = format!("run::{run_id}::{suffix}");
                }
                rewrite_value(value, run_id);
            }
        }
        serde_json::Value::Array(values) => values
            .iter_mut()
            .for_each(|value| rewrite_value(value, run_id)),
        _ => {}
    }
}

pub(super) fn rewrite_raw_paths(value: &mut serde_json::Value) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, value) in map.iter_mut() {
                if key == "path"
                    && let serde_json::Value::String(path) = value
                    && let Some(stripped) = path.strip_prefix("raw/")
                {
                    *path = stripped.into();
                }
                rewrite_raw_paths(value);
            }
        }
        serde_json::Value::Array(values) => values.iter_mut().for_each(rewrite_raw_paths),
        _ => {}
    }
}
