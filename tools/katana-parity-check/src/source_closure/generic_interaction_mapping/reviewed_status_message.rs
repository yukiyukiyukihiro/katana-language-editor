use serde::Serialize;

use super::source_range::{SourceRange, ranges};
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidate;

const REQUIREMENT: &str = "status.message-severity";
const STATUS: &str = "crates/katana-ui/src/views/top_bar/status_bar.rs";
const STATUS_SHA: &str = "sha256:0d6b6328533cd82a41b9370b2b407dd063ad78d3b6a48e82177f1c3472ba2496";
const FRAME: &str = "crates/katana-ui/src/views/app_frame/ui.rs";
const FRAME_SHA: &str = "sha256:1be493e979d2910485bcbd27aedec6949f451500a1be8b81100555adfe9a8be1";

const URL_BRANCHES: &[(&str, usize, usize)] = &[
    ("demo_language_command", 102, 108),
    ("virtual_document_navigation", 110, 116),
    ("relative_document_navigation", 118, 127),
];

const STATUS_BRANCHES: &[(&str, usize, usize)] = &[
    ("ready_without_status", 32, 36),
    ("error_with_theme_and_fallback", 39, 52),
    ("warning", 53, 55),
    ("success", 56, 59),
    ("info", 60, 62),
    ("ready_without_icon", 63, 63),
    ("message_and_optional_icon_rendering", 66, 70),
];
const FRAME_BRANCHES: &[(&str, usize, usize)] = &[
    ("layout_status_and_settings_error_override", 25, 30),
    ("status_projection", 58, 70),
];

#[derive(Serialize)]
pub(super) struct StatusMessageSource {
    requirement_id: &'static str,
    source_ranges: Vec<SourceRange>,
    unrelated_frame_url_source_ranges: Vec<SourceRange>,
    runtime_verified: bool,
}

pub(super) fn inspect(
    candidates: &[StructuredLeafCandidate],
    sources: &[(&str, &str, &str)],
) -> Result<StatusMessageSource, String> {
    if candidates
        .iter()
        .any(|candidate| candidate.requirement_binding.requirement_id == REQUIREMENT)
    {
        return Err("status presentation has an unrelated action candidate".into());
    }
    let mut source_ranges = ranges(sources, FRAME, FRAME_SHA, FRAME_BRANCHES)?;
    source_ranges.extend(ranges(sources, STATUS, STATUS_SHA, STATUS_BRANCHES)?);
    Ok(StatusMessageSource {
        requirement_id: REQUIREMENT,
        source_ranges,
        unrelated_frame_url_source_ranges: ranges(sources, FRAME, FRAME_SHA, URL_BRANCHES)?,
        runtime_verified: false,
    })
}

#[cfg(test)]
mod tests {
    use super::{FRAME, FRAME_BRANCHES, FRAME_SHA, ranges};

    #[test]
    fn a_reported_digest_cannot_replace_the_fixed_status_source_bytes() {
        let altered = "fn fake_status_projection() {}";
        assert!(
            ranges(
                &[(FRAME, FRAME_SHA, altered)],
                FRAME,
                FRAME_SHA,
                FRAME_BRANCHES
            )
            .is_err()
        );
    }
}
