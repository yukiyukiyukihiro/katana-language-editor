use super::{ROUNDS, TEST_ID, TestResult, evidence::FrameEvidence};
use super::{fixture::Fixture, grant::NativeGrant};
use serde::Serialize;

#[derive(Serialize)]
pub(super) struct AppEvidence {
    schema: &'static str,
    test_id: &'static str,
    checkout_sha: String,
    run_id: u64,
    run_attempt: u64,
    session_token: String,
    round_count: usize,
    summary: Summary,
    frames: Vec<FrameEvidence>,
    images: super::image::Images,
}

#[derive(Serialize)]
struct Summary {
    bootstrap_deliveries: usize,
    delivered_count: usize,
    delivered_tail: usize,
    sink_bytes: usize,
    claimed_frames: usize,
    rendered_frames: usize,
    pending_samples: usize,
}

impl Fixture {
    pub(super) fn finish(
        &self,
        grant: &NativeGrant,
        frames: Vec<FrameEvidence>,
    ) -> TestResult<AppEvidence> {
        assert_eq!(frames.len(), ROUNDS);
        validate_frames(&frames)?;
        let (delivered_count, delivered_tail, sink_bytes) = self.assert_final_delivery()?;
        let summary = Summary {
            bootstrap_deliveries: self.initial_deliveries,
            delivered_count,
            delivered_tail,
            sink_bytes,
            claimed_frames: self.workspace()?.reports.claimed_count,
            rendered_frames: self.app.frames_rendered,
            pending_samples: self.app.host.diagnostics.pending_len(),
        };
        let images = super::image::produce(grant)?;
        Ok(AppEvidence::new(grant, frames, summary, images))
    }
}

impl AppEvidence {
    fn new(
        grant: &NativeGrant,
        frames: Vec<FrameEvidence>,
        summary: Summary,
        images: super::image::Images,
    ) -> Self {
        let record = &grant.record;
        Self {
            schema: "kle.d3.app-native-copy.frames.v2",
            test_id: TEST_ID,
            checkout_sha: record.checkout_sha.clone(),
            run_id: record.run_id,
            run_attempt: record.run_attempt,
            session_token: record.session_token.clone(),
            round_count: frames.len(),
            summary,
            frames,
            images,
        }
    }
}

fn validate_frames(frames: &[FrameEvidence]) -> TestResult {
    let first = frames.first().ok_or("no Copy evidence")?;
    for (index, frame) in frames.iter().enumerate() {
        assert_eq!(frame.frame_index, index);
        frame.validate(
            first,
            index.checked_sub(1).map(|previous| &frames[previous]),
        )?;
    }
    Ok(())
}
