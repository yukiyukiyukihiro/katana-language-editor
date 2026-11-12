use serde::Serialize;

use super::source_range::{SourceRange, ranges};
use crate::source_closure::{
    fingerprint::sha256_hex, structured_leaf_candidates::StructuredLeafCandidate,
};

const REQUIREMENT: &str = "status.message-severity";
const STATUS: &str = "crates/katana-ui/src/views/top_bar/status_bar.rs";
const STATUS_SHA: &str = "sha256:0d6b6328533cd82a41b9370b2b407dd063ad78d3b6a48e82177f1c3472ba2496";
const FRAME: &str = "crates/katana-ui/src/views/app_frame/ui.rs";
const FRAME_SHA: &str = "sha256:1be493e979d2910485bcbd27aedec6949f451500a1be8b81100555adfe9a8be1";

const URL_SOURCE_ROUTES: &[&str] = &[
    "sha256:241e23843dfc8c3cc774393c32b09b901ce987db0f6f6b4528e524dba89b8028",
    "sha256:5d83b03c63d655c9649fe9e9f9f98fa71516b38076ee97769c71b46f457a34c4",
    "sha256:73c514818e717d02907257d4f92b8574c880340d035b6603ef3be6097038a343",
    "sha256:97d839be8c65bc22eeded85b3c04ceb9a55cd8ad45370ac8c716f1776ef38ee4",
    "sha256:b14df863fc0663b40955a7cb67eae31a225443b500634dc432e2f148b87b0f7d",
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
const URL_INTERCEPTOR: std::ops::RangeInclusive<usize> = 84..=128;
const FRAME_BRANCHES: &[(&str, usize, usize)] = &[
    ("layout_status_and_settings_error_override", 25, 30),
    ("status_projection", 58, 70),
];

#[derive(Serialize)]
pub(super) struct StatusMessageSource {
    requirement_id: &'static str,
    source_ranges: Vec<SourceRange>,
    unrelated_url_action_candidates: Vec<String>,
    runtime_verified: bool,
}

pub(super) fn inspect(
    candidates: &[StructuredLeafCandidate],
    sources: &[(&str, &str, &str)],
) -> Result<StatusMessageSource, String> {
    let url_candidates = checked_url_candidates(candidates)?;
    let mut source_ranges = ranges(sources, FRAME, FRAME_SHA, FRAME_BRANCHES)?;
    source_ranges.extend(ranges(sources, STATUS, STATUS_SHA, STATUS_BRANCHES)?);
    Ok(StatusMessageSource {
        requirement_id: REQUIREMENT,
        source_ranges,
        unrelated_url_action_candidates: url_candidates,
        runtime_verified: false,
    })
}

fn checked_url_candidates(candidates: &[StructuredLeafCandidate]) -> Result<Vec<String>, String> {
    let mut url_sources = candidates
        .iter()
        .filter(|candidate| candidate.requirement_binding.requirement_id == REQUIREMENT)
        .map(url_candidate)
        .collect::<Result<Vec<_>, _>>()?;
    url_sources.sort_unstable();
    if !url_sources
        .iter()
        .map(|(pin, _)| pin.as_str())
        .eq(URL_SOURCE_ROUTES.iter().copied())
    {
        return Err("status message URL action candidate population differs".into());
    }
    let mut identities = url_sources
        .into_iter()
        .map(|(_, identity)| identity.to_owned())
        .collect::<Vec<_>>();
    identities.sort_unstable();
    Ok(identities)
}

/* WHY: 同じフレーム内の URL 操作を、表示専用ステータスの経路から区別する。 */
fn url_candidate(candidate: &StructuredLeafCandidate) -> Result<(String, &str), String> {
    let binding = &candidate.requirement_binding;
    if binding.source_path != FRAME
        || binding.source_sha256 != FRAME_SHA
        || !URL_INTERCEPTOR.contains(&binding.span_start_line)
        || !URL_INTERCEPTOR.contains(&binding.span_end_line)
        || binding.span_start_line > binding.span_end_line
        || !matches!(
            candidate.route.action_variant.as_str(),
            "SelectDocument" | "SwitchDemoLanguage"
        )
    {
        return Err("unexpected status message action candidate source".into());
    }
    Ok((
        source_route_digest(candidate)?,
        &candidate.identity_fingerprint,
    ))
}

/* WHY: 同じ構文の別要件への結び付けは、このURL経路の固定ソース証拠を変えない。 */
fn source_route_digest(candidate: &StructuredLeafCandidate) -> Result<String, String> {
    let route = &candidate.route;
    let bytes = serde_json::to_vec(&(
        &candidate.requirement_binding,
        &route.action_variant,
        &route.definition,
        &route.construction,
        &route.dispatch,
        &route.dispatch_variant_pattern,
        &route.branch_span_precision,
    ))
    .map_err(|error| error.to_string())?;
    Ok(sha256_hex(&bytes))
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
