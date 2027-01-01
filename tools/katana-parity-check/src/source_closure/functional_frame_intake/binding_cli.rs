use super::super::consumer_artifact_intake::files::{read_json, safe_file, safe_root};
use super::source_binding::{
    CLEAR_ACTIVE_CASE, COLLAPSE_ACTIVE_CASE, EXPANSION_SKIP_CASE, FunctionalSourceBinding,
    PRESERVE_OUTSIDE_ACTIVE_CASE, build_markdown_jump, build_tab_reorder, build_text_commit,
};
use super::validation::{
    DeferredIndex, Intake, markdown_jump::MarkdownJumpIndex, reorder::TabReorderIndex,
    validate_text_commit,
};
use super::{
    CliOptions, IndexHeader, decode,
    model::{self, StageIndex},
};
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
    let saved: FunctionalSourceBinding = read_json(&root, BINDING, "functional source binding")?;
    if saved != binding {
        return Err("functional source binding differs from authenticated source or media".into());
    }
    Ok(())
}

pub(in crate::source_closure) fn checked_binding_bytes(root: &Path) -> Result<Vec<u8>, String> {
    let root = safe_root(root)?;
    let path = safe_file(&root, BINDING, "functional source binding")?;
    let bytes = fs::read(&path).map_err(|error| error.to_string())?;
    let saved: FunctionalSourceBinding = serde_json::from_slice(&bytes)
        .map_err(|error| format!("functional source binding is invalid: {error}"))?;
    if saved != checked_binding(&root)? {
        return Err("functional source binding differs from checked source or media".into());
    }
    if fs::read(path).map_err(|error| error.to_string())? != bytes {
        return Err("functional source binding changed during validation".into());
    }
    Ok(bytes)
}

fn checked_binding(root: &Path) -> Result<FunctionalSourceBinding, String> {
    let path = safe_file(root, INDEX, "deferred tab index")?;
    let bytes = fs::read(&path).map_err(|error| error.to_string())?;
    let header: IndexHeader = decode(&bytes)?;
    match header.schema.as_str() {
        schema if TabReorderIndex::case_for_schema(schema).is_some() => {
            checked_tab_reorder(root, &path, &bytes)
        }
        MarkdownJumpIndex::SCHEMA => checked_markdown_jump(root, &path, &bytes),
        model::INDEX => checked_text_commit(root, &path, &bytes),
        schema @ (DeferredIndex::SCHEMA_WITH_EFFECT
        | DeferredIndex::SCHEMA_EXPANSION
        | DeferredIndex::SCHEMA_CLEAR_ACTIVE
        | DeferredIndex::SCHEMA_PRESERVE_OUTSIDE_ACTIVE) => {
            checked_deferred(root, &path, &bytes, schema)
        }
        _ => Err("functional source binding requires a supported effect index".into()),
    }
}

fn checked_deferred(
    root: &Path,
    path: &Path,
    bytes: &[u8],
    schema: &str,
) -> Result<FunctionalSourceBinding, String> {
    let index: DeferredIndex = decode(bytes)?;
    let intake = Intake::new(root);
    for stage in index.stage_ids() {
        Intake::stage_id(stage)?;
    }
    let case = deferred_case(schema);
    let binding = FunctionalSourceBinding::build(root, index.stage_ids(), case)?;
    intake.validate_deferred(&index)?;
    if fs::read(path).map_err(|error| error.to_string())? != bytes
        || FunctionalSourceBinding::build(root, index.stage_ids(), case)? != binding
    {
        return Err("functional source binding inputs changed during validation".into());
    }
    Ok(binding)
}

fn checked_tab_reorder(
    root: &Path,
    path: &Path,
    bytes: &[u8],
) -> Result<FunctionalSourceBinding, String> {
    let index: TabReorderIndex = decode(bytes)?;
    let case = index.case()?;
    let binding = build_tab_reorder(root, case)?;
    Intake::new(root).validate_reorder(&index)?;
    if fs::read(path).map_err(|error| error.to_string())? != bytes
        || build_tab_reorder(root, case)? != binding
    {
        return Err("functional tab reorder inputs changed during validation".into());
    }
    Ok(binding)
}

fn checked_markdown_jump(
    root: &Path,
    path: &Path,
    bytes: &[u8],
) -> Result<FunctionalSourceBinding, String> {
    let index = decode(bytes)?;
    let case = Intake::new(root).validate_markdown_jump(&index)?;
    let binding = build_markdown_jump(root, case)?;
    if fs::read(path).map_err(|error| error.to_string())? != bytes
        || Intake::new(root).validate_markdown_jump(&index)? != case
        || build_markdown_jump(root, case)? != binding
    {
        return Err("functional Markdown jump inputs changed during validation".into());
    }
    Ok(binding)
}

fn checked_text_commit(
    root: &Path,
    path: &Path,
    bytes: &[u8],
) -> Result<FunctionalSourceBinding, String> {
    let index: StageIndex = decode(bytes)?;
    let stages = index
        .stage_pairs
        .iter()
        .flat_map(|pair| [&pair.input_stage, &pair.settled_stage])
        .cloned()
        .collect::<Vec<_>>();
    for stage in &stages {
        Intake::stage_id(stage)?;
    }
    let binding = build_text_commit(root, stages.iter().map(String::as_str))?;
    validate_text_commit(root, index)?;
    if fs::read(path).map_err(|error| error.to_string())? != bytes
        || build_text_commit(root, stages.iter().map(String::as_str))? != binding
    {
        return Err("functional text commit inputs changed during validation".into());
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

fn write(root: &Path, binding: &FunctionalSourceBinding) -> Result<(), String> {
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
