#![cfg(test)]

use super::super::super::{HostState, host_state};
use super::{
    APPLIED, Fixture, INPUT, SETTLED, TestResult, assert_media, effect::FrameStamp,
    evidence::Output, header_position, pointer_input,
};
use serde::Serialize;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};

const OUTPUT_ENV: &str = "KLE_TAB_GROUP_DOCUMENT_EVIDENCE_DIR";
const STAGE_COUNT: usize = 3;

#[derive(Debug, PartialEq, Eq, Serialize)]
struct ActiveText {
    path: PathBuf,
    text: String,
    revision: u64,
    selection_anchor: usize,
    selection_focus: usize,
}

impl ActiveText {
    fn read(state: &HostState) -> TestResult<Self> {
        let HostState::Text {
            path,
            text,
            document_revision,
            selection_anchor,
            selection_focus,
            ..
        } = state
        else {
            return Err("collapse must keep a loaded active document".into());
        };
        Ok(Self {
            path: path.clone(),
            text: text.clone(),
            revision: *document_revision,
            selection_anchor: *selection_anchor,
            selection_focus: *selection_focus,
        })
    }
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Document {
    active: ActiveText,
    document_md_bytes: Vec<u8>,
    second_md_bytes: Vec<u8>,
}

impl Document {
    fn capture(fixture: &Fixture, active_file: &str) -> TestResult<Self> {
        let active = ActiveText::read(&host_state::capture(&fixture.owner)?)?;
        assert_eq!(active.path, fixture.root.join(active_file));
        let evidence = Self {
            active,
            document_md_bytes: fs::read(fixture.root.join("document.md"))?,
            second_md_bytes: fs::read(fixture.root.join("second.md"))?,
        };
        let expected = if active_file == "second.md" {
            &evidence.second_md_bytes
        } else {
            &evidence.document_md_bytes
        };
        assert_eq!(evidence.active.text.as_bytes(), expected);
        Ok(evidence)
    }

    fn assert_matches(&self, state: &HostState) -> TestResult {
        assert_eq!(self.active, ActiveText::read(state)?);
        Ok(())
    }
}

#[derive(Serialize)]
pub(super) struct Observation {
    document: Document,
    pub(super) stamp: FrameStamp,
}

pub(super) fn click_and_write(fixture: &mut Fixture, output: &Path) -> TestResult<Observation> {
    let pos = header_position(fixture)?;
    let document = Document::capture(fixture, "second.md")?;
    fixture
        .host
        .input_frame(pointer_input(pos, true), |_| Ok(()))?;
    let click = fixture
        .host
        .input_observed_frame(pointer_input(pos, false), |_| Ok(()))?;
    /* WHY: 押下前の観測と、同じ文書に留まる解放フレームの前後を照合する。 */
    document.assert_matches(&click.observations.before)?;
    document.assert_matches(&click.observations.after)?;
    let stamp = FrameStamp::capture(&click)?;
    let receipt = click.write_artifact(&fixture.host, output, INPUT)?;
    assert_eq!(receipt.stage_id(), INPUT);
    assert_media(output, INPUT)?;
    Ok(Observation { document, stamp })
}

pub(super) fn observe_idle(
    fixture: &mut Fixture,
    output: &Path,
    stage: &str,
) -> TestResult<Observation> {
    let stamp = super::write_idle_frame(fixture, output, stage)?;
    let document = Document::capture(fixture, "document.md")?;
    Ok(Observation { document, stamp })
}

#[derive(Serialize)]
struct Sample<'a> {
    stage_id: &'static str,
    sampled: &'static str,
    observation: &'a Observation,
}

#[derive(Serialize)]
struct Supplement<'a> {
    purpose: &'static str,
    input_origin: &'static str,
    samples: [Sample<'a>; STAGE_COUNT],
}

pub(super) fn check_and_write(
    archive: &Path,
    [input, applied, settled]: [&Observation; STAGE_COUNT],
) -> TestResult {
    assert_eq!(applied.document, settled.document);
    assert_eq!(
        input.document.document_md_bytes,
        applied.document.document_md_bytes
    );
    assert_eq!(
        input.document.second_md_bytes,
        applied.document.second_md_bytes
    );
    let samples = [
        sample(INPUT, "before_pointer_press", input),
        sample(APPLIED, "after_frame", applied),
        sample(SETTLED, "after_frame", settled),
    ];
    write_supplement(archive, samples)
}

fn write_supplement(archive: &Path, samples: [Sample<'_>; STAGE_COUNT]) -> TestResult {
    let Some(destination) = std::env::var_os(OUTPUT_ENV).map(PathBuf::from) else {
        return Ok(());
    };
    let archive = archive.canonicalize()?;
    /* WHY: hosted ZIP は evidence の親も収集するため、補足を sibling にも混ぜない。 */
    let archive_root = if archive.ends_with("evidence") {
        archive.parent().ok_or("missing diagnostic archive root")?
    } else {
        &archive
    };
    if destination.starts_with(archive_root) {
        return Err("document supplement cannot be inside the diagnostic archive".into());
    }
    let output = Output::new_with(OUTPUT_ENV)?;
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(output.path().join("collapse-document.json"))?;
    serde_json::to_writer_pretty(
        file,
        &Supplement {
            purpose: "local_untrusted_diagnostic_only",
            input_origin: "synthetic_raw_input",
            samples,
        },
    )?;
    Ok(())
}

fn sample<'a>(
    stage_id: &'static str,
    sampled: &'static str,
    observation: &'a Observation,
) -> Sample<'a> {
    Sample {
        stage_id,
        sampled,
        observation,
    }
}
