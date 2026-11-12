use std::path::Path;

use super::checkout::read_and_verify;
use super::reviewed_source::{RoutePin, SourceEvidence, inspect_sources};
use crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport;

mod entry;
mod response;
use entry::{DISPATCH, REQUEST, STATE, UI, VALIDATION};
use response::{BROWSER, DOCUMENT, RESPONSE};

#[derive(serde::Serialize)]
pub(super) struct SourceAddressDiagnostic {
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    requirement_id: &'static str,
    sources: Vec<SourceEvidence>,
    submit_candidate_fingerprint: String,
    routes: &'static [AddressRoute],
}

#[derive(serde::Serialize)]
struct AddressRoute {
    case: &'static str,
    source_spans: &'static [SourceSpan],
}

#[derive(serde::Serialize)]
struct SourceSpan {
    path: &'static str,
    first_line: usize,
    last_line: usize,
}

pub(super) fn audit(
    root: &Path,
    candidates: &StructuredLeafCandidatesReport,
) -> Result<SourceAddressDiagnostic, String> {
    let read = |path: &str| read_and_verify(root, path);
    let mut sources = inspect_sources(entry::SOURCES, read)?;
    sources.extend(inspect_sources(response::SOURCES, read)?);
    let submit = SUBMIT.candidate(candidates)?;
    Ok(SourceAddressDiagnostic {
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        requirement_id: SUBMIT.requirement,
        sources,
        submit_candidate_fingerprint: submit.identity_fingerprint.clone(),
        routes: ROUTES,
    })
}

const SUBMIT: RoutePin = RoutePin {
    requirement: "frame.source-address-family",
    action: "OpenUrl",
    binding_path: UI,
    branch_lines: (22, 24),
    construction_lines: (23, 23),
    dispatch_path: DISPATCH,
    dispatch_lines: (20, 20),
};

/* WHY: 入力・候補の表示、local file、非同期HTTPの結果は、それぞれ別の経路で状態を変える。 */
const ROUTES: &[AddressRoute] = &[
    AddressRoute {
        case: "address_edit_button_and_enter",
        source_spans: &[span(UI, 13, 24), span(DISPATCH, 20, 20)],
    },
    AddressRoute {
        case: "blank_submit_does_not_dispatch",
        source_spans: &[span(UI, 17, 24)],
    },
    AddressRoute {
        case: "history_visibility_and_selection",
        source_spans: &[span(UI, 26, 43), span(STATE, 154, 158)],
    },
    AddressRoute {
        case: "invalid_address_reports_error",
        source_spans: &[
            span(REQUEST, 12, 26),
            span(VALIDATION, 70, 92),
            span(DOCUMENT, 77, 82),
        ],
    },
    AddressRoute {
        case: "local_path_validation_and_file_errors",
        source_spans: &[
            span(VALIDATION, 27, 48),
            span(REQUEST, 28, 59),
            span(REQUEST, 68, 77),
        ],
    },
    AddressRoute {
        case: "local_document_dispatch",
        source_spans: &[span(REQUEST, 61, 67), span(STATE, 144, 147)],
    },
    AddressRoute {
        case: "local_html_source",
        source_spans: &[span(REQUEST, 68, 88), span(STATE, 80, 104)],
    },
    AddressRoute {
        case: "http_request_pending_and_repaint",
        source_spans: &[span(REQUEST, 91, 123), span(REQUEST, 140, 157)],
    },
    AddressRoute {
        case: "http_html_browser_session",
        source_spans: &[
            span(RESPONSE, 37, 53),
            span(RESPONSE, 68, 77),
            span(REQUEST, 129, 134),
            span(DOCUMENT, 13, 23),
            span(BROWSER, 94, 114),
            span(BROWSER, 152, 172),
        ],
    },
    AddressRoute {
        case: "http_binary_preview",
        source_spans: &[
            span(RESPONSE, 37, 53),
            span(DOCUMENT, 25, 75),
            span(STATE, 122, 143),
        ],
    },
    AddressRoute {
        case: "http_error_timeout_and_disconnect",
        source_spans: &[
            span(RESPONSE, 23, 35),
            span(REQUEST, 135, 164),
            span(DOCUMENT, 77, 94),
            span(STATE, 149, 152),
        ],
    },
];

const fn span(path: &'static str, first_line: usize, last_line: usize) -> SourceSpan {
    SourceSpan {
        path,
        first_line,
        last_line,
    }
}
