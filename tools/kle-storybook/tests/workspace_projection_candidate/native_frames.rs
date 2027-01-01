use super::native_policy::FRAME_SCHEMA;
use serde::Serialize;

const FRAME_COUNT: usize = 2;
const SELECTION_ANCHOR: usize = 3;
const SELECTION_FOCUS: usize = 2;

#[derive(Debug, Clone, Serialize)]
pub(super) struct FrameEvidence {
    pub frame_index: usize,
    pub sentinel_verified: bool,
    pub selection_anchor: usize,
    pub selection_focus: usize,
    pub selected_text: String,
    pub copy_verified: bool,
    pub effects: usize,
    pub applied: usize,
    pub state_unchanged: bool,
    pub filesystem_unchanged: bool,
}

#[derive(Serialize)]
pub(super) struct FramesReceipt<'a> {
    schema: &'static str,
    frames: &'a [FrameEvidence; FRAME_COUNT],
}

impl<'a> FramesReceipt<'a> {
    pub fn checked(frames: &'a [FrameEvidence; FRAME_COUNT]) -> Result<Self, String> {
        for (index, frame) in frames.iter().enumerate() {
            if frame.frame_index != index
                || !frame.sentinel_verified
                || !frame.copy_verified
                || frame.selection_anchor != SELECTION_ANCHOR
                || frame.selection_focus != SELECTION_FOCUS
                || frame.selected_text != "c"
                || frame.effects != 1
                || frame.applied != 1
                || !frame.state_unchanged
                || !frame.filesystem_unchanged
            {
                return Err("native frame evidence did not satisfy the shared protocol".into());
            }
        }
        Ok(Self {
            schema: FRAME_SCHEMA,
            frames,
        })
    }
}

#[cfg(test)]
#[path = "native_frames_tests.rs"]
mod tests;
