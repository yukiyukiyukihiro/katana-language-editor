use super::super::native_policy::FRAME_SCHEMA;
use super::{FrameEvidence, FramesReceipt};
use std::collections::BTreeSet;
const FRAME_KEYS: [&str; 10] = [
    "frame_index",
    "sentinel_verified",
    "selection_anchor",
    "selection_focus",
    "selected_text",
    "copy_verified",
    "effects",
    "applied",
    "state_unchanged",
    "filesystem_unchanged",
];
const EXPECTED_ANCHOR: u64 = 3;
const EXPECTED_FOCUS: u64 = 2;

fn frame(frame_index: usize) -> FrameEvidence {
    const ANCHOR: usize = 3;
    const FOCUS: usize = 2;
    FrameEvidence {
        frame_index,
        sentinel_verified: true,
        selection_anchor: ANCHOR,
        selection_focus: FOCUS,
        selected_text: "c".into(),
        copy_verified: true,
        effects: 1,
        applied: 1,
        state_unchanged: true,
        filesystem_unchanged: true,
    }
}

#[test]
fn d2_native_frames_serializer_preserves_exact_protocol_types_and_keys()
-> Result<(), Box<dyn std::error::Error>> {
    let frames = [frame(0), frame(1)];
    let value = serde_json::to_value(FramesReceipt::checked(&frames)?)?;
    let object = value.as_object().ok_or("receipt object")?;
    assert_eq!(
        object.keys().map(String::as_str).collect::<BTreeSet<_>>(),
        BTreeSet::from(["frames", "schema"])
    );
    assert_eq!(value["schema"], FRAME_SCHEMA);
    let serialized = value["frames"].as_array().ok_or("frames array")?;
    assert_eq!(serialized.len(), frames.len());
    for (index, value) in serialized.iter().enumerate() {
        assert_frame(value, index)?;
    }
    Ok(())
}

fn assert_frame(value: &serde_json::Value, index: usize) -> Result<(), Box<dyn std::error::Error>> {
    let keys = value
        .as_object()
        .ok_or("frame object")?
        .keys()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    assert_eq!(keys, BTreeSet::from(FRAME_KEYS));
    assert_eq!(value["frame_index"].as_u64(), Some(u64::try_from(index)?));
    assert_eq!(value["selection_anchor"].as_u64(), Some(EXPECTED_ANCHOR));
    assert_eq!(value["selection_focus"].as_u64(), Some(EXPECTED_FOCUS));
    assert_eq!(value["selected_text"].as_str(), Some("c"));
    assert_eq!(value["effects"].as_u64(), Some(1));
    assert_eq!(value["applied"].as_u64(), Some(1));
    for key in [
        "sentinel_verified",
        "copy_verified",
        "state_unchanged",
        "filesystem_unchanged",
    ] {
        assert_eq!(value[key].as_bool(), Some(true));
    }
    Ok(())
}

#[test]
fn d2_native_frames_rejects_partial_wrong_order_and_failed_facts() {
    let mut frames = [frame(0), frame(1)];
    frames[1].frame_index = 0;
    assert!(FramesReceipt::checked(&frames).is_err());
    frames[1] = frame(1);
    frames[1].sentinel_verified = false;
    assert!(FramesReceipt::checked(&frames).is_err());
    frames[1] = frame(1);
    frames[1].applied = 0;
    assert!(FramesReceipt::checked(&frames).is_err());
    frames[1] = frame(1);
    frames[1].filesystem_unchanged = false;
    assert!(FramesReceipt::checked(&frames).is_err());
}
