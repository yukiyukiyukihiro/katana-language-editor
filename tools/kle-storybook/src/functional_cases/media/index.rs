use super::MediaResult;
use serde::Serialize;
use std::{
    fs::OpenOptions,
    io::{BufWriter, Write},
    path::Path,
};

#[derive(Serialize)]
pub(super) struct CapturedStage {
    pub(super) semantic_stage: &'static str,
    pub(super) input_stage: String,
    pub(super) settled_stage: String,
    pub(super) dimensions: (u32, u32),
}

#[derive(Serialize)]
struct StageIndex<'a> {
    schema: &'static str,
    input_origin: &'static str,
    stage_pairs: &'a [CapturedStage],
}

pub(super) fn write_stage_index(root: &Path, stages: &[CapturedStage]) -> MediaResult {
    let index = StageIndex {
        schema: "kle.functional-stage-index.v1",
        input_origin: "synthetic_raw_input",
        stage_pairs: stages,
    };
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(root.join("functional-stage-index.json"))?;
    let mut writer = BufWriter::new(file);
    serde_json::to_writer_pretty(&mut writer, &index)?;
    writer.flush()?;
    Ok(())
}
