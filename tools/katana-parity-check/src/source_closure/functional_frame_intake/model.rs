use serde::Deserialize;

pub(super) const INDEX: &str = "kle.functional-stage-index.v1";
pub(super) const FORWARDING: &str = "kle.functional-frame-forwarding.v2";

pub(super) fn required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Search {
    pub visible: bool,
    pub query: String,
    pub replacement: String,
    pub regex: bool,
    pub case_sensitive: bool,
    pub whole_word: bool,
    #[serde(deserialize_with = "required_option")]
    pub matches: Option<Vec<MatchRange>>,
    #[serde(deserialize_with = "required_option")]
    pub active_index: Option<usize>,
    #[serde(deserialize_with = "required_option")]
    pub validation_error: Option<String>,
    #[serde(deserialize_with = "required_option")]
    pub pending_scroll: Option<ScrollRequest>,
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct MatchRange {
    pub start: usize,
    pub end: usize,
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct ScrollRequest {
    pub token: String,
    pub target: ScrollTarget,
    pub alignment: ScrollAlignment,
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) enum ScrollTarget {
    LogicalRow { logical_row: usize },
    ByteOffset { byte_offset: usize },
    ByteRange { byte_start: usize, byte_end: usize },
    RelativePixels { delta_x: u32, delta_y: u32 },
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
pub(super) enum ScrollAlignment {
    Nearest,
    Start,
    Center,
    End,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct StageIndex {
    pub(super) schema: String,
    pub(super) input_origin: String,
    pub(super) stage_pairs: Vec<Pair>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Pair {
    pub(super) semantic_stage: String,
    pub(super) input_stage: String,
    pub(super) settled_stage: String,
    pub(super) dimensions: (u32, u32),
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Manifest {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) root_record_hash: String,
    pub(super) pixel_hash: String,
    pub(super) png_sha256: String,
    pub(super) png_path: String,
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub(super) enum Host {
    Text {
        path: String,
        text: String,
        selection_anchor: usize,
        selection_focus: usize,
        document_revision: u64,
        read_only: bool,
        dirty: bool,
        undo_len: usize,
        redo_len: usize,
        #[serde(deserialize_with = "required_option")]
        search: Option<Box<Search>>,
        binding_epoch: u64,
        active_index: usize,
    },
    Unloaded {
        path: String,
        binding_epoch: u64,
        active_index: usize,
    },
    None {
        binding_epoch: u64,
    },
    InvalidRaw {
        index: usize,
        len: usize,
        binding_epoch: u64,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct HostPair {
    pub(super) before: Host,
    pub(super) after: Host,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Forwarding {
    pub(super) schema: String,
    pub(super) stage_id: String,
    pub(super) png_sha256: String,
    pub(super) pixel_hash: String,
    pub(super) root_record_hash: String,
    pub(super) accessibility_snapshot_hash: String,
    pub(super) pass_receipts: Vec<Receipt>,
    pub(super) host: HostPair,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Receipt {
    pub(super) root_identity: String,
    pub(super) frame_serial: u64,
    pub(super) presentation_revision: u64,
    pub(super) state_revision: u64,
    pub(super) record_hash: String,
    pub(super) paint_plan_hash: String,
    pub(super) accessibility_snapshot_hash: String,
    pub(super) correlation_fingerprint: String,
    pub(super) event_batch_fingerprint: String,
    pub(super) event_cardinality: usize,
    pub(super) consumed_once: bool,
}
