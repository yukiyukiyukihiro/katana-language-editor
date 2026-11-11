use super::super::consumer_artifact_intake::files::{read_json, safe_file, safe_root};
use super::source_binding::{
    CLEAR_ACTIVE_CASE, COLLAPSE_ACTIVE_CASE, DeferredSourceBinding, EXPANSION_SKIP_CASE,
    PRESERVE_OUTSIDE_ACTIVE_CASE,
};
use super::validation::{DeferredIndex, Intake};
use super::{CliOptions, IndexHeader, decode};
use std::{fs, path::Path};

const INDEX: &str = "functional-stage-index.json";
const BINDING: &str = "functional-source-binding.json";

pub(in crate::source_closure) fn bind(options: &CliOptions) -> Result<(), String> {
    let operation = options.one("operation")?;
    if !matches!(operation, "emit" | "verify") {
        return Err("functional source binding operation must be emit or verify".into());
    }
    let root = safe_root(Path::new(options.one("artifact-dir")?))?;
    let binding = checked_binding(&root)?;
    if operation == "emit" {
        return write(&root, &binding);
    }
    let saved: DeferredSourceBinding = read_json(&root, BINDING, "functional source binding")?;
    if saved != binding {
        return Err("functional source binding differs from authenticated source or media".into());
    }
    Ok(())
}

pub(in crate::source_closure) fn checked_binding_bytes(root: &Path) -> Result<Vec<u8>, String> {
    let root = safe_root(root)?;
    let path = safe_file(&root, BINDING, "functional source binding")?;
    let bytes = fs::read(&path).map_err(|error| error.to_string())?;
    let saved: DeferredSourceBinding = serde_json::from_slice(&bytes)
        .map_err(|error| format!("functional source binding is invalid: {error}"))?;
    if saved != checked_binding(&root)? {
        return Err("functional source binding differs from checked source or media".into());
    }
    if fs::read(path).map_err(|error| error.to_string())? != bytes {
        return Err("functional source binding changed during validation".into());
    }
    Ok(bytes)
}

fn checked_binding(root: &Path) -> Result<DeferredSourceBinding, String> {
    let path = safe_file(root, INDEX, "deferred tab index")?;
    let bytes = fs::read(&path).map_err(|error| error.to_string())?;
    let header: IndexHeader = decode(&bytes)?;
    if !matches!(
        header.schema.as_str(),
        DeferredIndex::SCHEMA_WITH_EFFECT
            | DeferredIndex::SCHEMA_EXPANSION
            | DeferredIndex::SCHEMA_CLEAR_ACTIVE
            | DeferredIndex::SCHEMA_PRESERVE_OUTSIDE_ACTIVE
    ) {
        return Err("functional source binding requires a deferred tab effect index".into());
    }
    let index: DeferredIndex = decode(&bytes)?;
    let intake = Intake::new(root);
    for stage in index.stage_ids() {
        Intake::stage_id(stage)?;
    }
    let case = deferred_case(&header.schema);
    let binding = DeferredSourceBinding::build(root, index.stage_ids(), case)?;
    intake.validate_deferred(&index)?;
    if fs::read(path).map_err(|error| error.to_string())? != bytes
        || DeferredSourceBinding::build(root, index.stage_ids(), case)? != binding
    {
        return Err("functional source binding inputs changed during validation".into());
    }
    Ok(binding)
}

fn deferred_case(schema: &str) -> &'static str {
    if schema == DeferredIndex::SCHEMA_CLEAR_ACTIVE {
        CLEAR_ACTIVE_CASE
    } else if schema == DeferredIndex::SCHEMA_PRESERVE_OUTSIDE_ACTIVE {
        PRESERVE_OUTSIDE_ACTIVE_CASE
    } else if schema == DeferredIndex::SCHEMA_EXPANSION {
        EXPANSION_SKIP_CASE
    } else {
        COLLAPSE_ACTIVE_CASE
    }
}

fn write(root: &Path, binding: &DeferredSourceBinding) -> Result<(), String> {
    let mut bytes = serde_json::to_vec_pretty(binding).map_err(|error| error.to_string())?;
    bytes.push(b'\n');
    use std::io::Write;
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join(BINDING))
        .map_err(|error| format!("cannot create functional source binding: {error}"))?;
    file.write_all(&bytes).map_err(|error| error.to_string())
}
