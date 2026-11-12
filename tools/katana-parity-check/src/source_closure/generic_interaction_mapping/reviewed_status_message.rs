use serde::Serialize;

use super::super::fixed_source;

use crate::source_closure::{
    fingerprint::sha256_hex, structured_leaf_candidates::StructuredLeafCandidate,
};

const REQUIREMENT: &str = "status.message-severity";
const STATUS: &str = "crates/katana-ui/src/views/top_bar/status_bar.rs";
const STATUS_SHA: &str = "sha256:0d6b6328533cd82a41b9370b2b407dd063ad78d3b6a48e82177f1c3472ba2496";
const FRAME: &str = "crates/katana-ui/src/views/app_frame/ui.rs";
const FRAME_SHA: &str = "sha256:1be493e979d2910485bcbd27aedec6949f451500a1be8b81100555adfe9a8be1";

const URL_CANDIDATES: &[&str] = &[
    "sha256:2705bc77daa3a425190e7f333b580d30448b44a9ca1cff31cc034c8d37bd9a51",
    "sha256:61695e576c8dc51db638725ced07a5254fb69498aa5577e904950cef2c715922",
    "sha256:965684b10a2d24358ed51c80d278aa3c33f0db556ff9d265dd7d3ec3c4632eb2",
    "sha256:acb4805ce3db6d8290a6eef769162949f96231bce2fc661b508d7a960f063972",
    "sha256:db42843cbe3a8982c614c5a982848b1c49cd88c9a541a42ad1a6afdce98eeef4",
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

#[derive(Serialize)]
struct SourceRange {
    role: &'static str,
    source_path: &'static str,
    source_sha256: &'static str,
    start_line: usize,
    end_line: usize,
    source_excerpt_sha256: String,
}

pub(super) fn inspect(
    candidates: &[StructuredLeafCandidate],
    sources: &[(&str, &str, &str)],
) -> Result<StatusMessageSource, String> {
    let mut url_candidates = candidates
        .iter()
        .filter(|candidate| candidate.requirement_binding.requirement_id == REQUIREMENT)
        .map(url_candidate)
        .collect::<Result<Vec<_>, _>>()?;
    url_candidates.sort_unstable();
    if url_candidates != URL_CANDIDATES {
        return Err("status message URL action candidate population differs".into());
    }
    let mut source_ranges = ranges(sources, FRAME, FRAME_SHA, FRAME_BRANCHES)?;
    source_ranges.extend(ranges(sources, STATUS, STATUS_SHA, STATUS_BRANCHES)?);
    Ok(StatusMessageSource {
        requirement_id: REQUIREMENT,
        source_ranges,
        unrelated_url_action_candidates: url_candidates.into_iter().map(str::to_owned).collect(),
        runtime_verified: false,
    })
}

/* WHY: 同じフレーム内の URL 操作を、表示専用ステータスの経路から区別する。 */
fn url_candidate(candidate: &StructuredLeafCandidate) -> Result<&str, String> {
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
    Ok(&candidate.identity_fingerprint)
}

fn ranges(
    sources: &[(&str, &str, &str)],
    path: &'static str,
    sha: &'static str,
    spans: &[(&'static str, usize, usize)],
) -> Result<Vec<SourceRange>, String> {
    let lines = fixed_source(sources, path, sha)?
        .lines()
        .collect::<Vec<_>>();
    spans
        .iter()
        .map(|&(role, start, end)| {
            let excerpt = lines
                .get(start - 1..end)
                .ok_or_else(|| format!("status message source span missing: {path}:{start}"))?;
            Ok(SourceRange {
                role,
                source_path: path,
                source_sha256: sha,
                start_line: start,
                end_line: end,
                source_excerpt_sha256: sha256_hex(excerpt.join("\n").as_bytes()),
            })
        })
        .collect()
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
