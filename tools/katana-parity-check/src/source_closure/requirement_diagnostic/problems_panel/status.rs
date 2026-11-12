use std::path::Path;

use super::super::checkout::read_and_verify;
use super::super::reviewed_source::{SourceEvidence, inspect_sources};
use super::pins::{FRAME, STATE, STATUS};
use super::{RequirementSources, span};

mod pins;
use pins::{EXPORT, POLL};

#[derive(serde::Serialize)]
pub(super) struct StatusBarDiagnostic {
    sources: Vec<SourceEvidence>,
    requirements: &'static [RequirementSources],
}

pub(super) fn audit(root: &Path) -> Result<StatusBarDiagnostic, String> {
    Ok(StatusBarDiagnostic {
        sources: inspect_sources(pins::SOURCES, |path| read_and_verify(root, path))?,
        requirements: REQUIREMENTS,
    })
}

/* WHY: 表示が受け取る値と、アクティブ文書・エクスポートの生存状態を決める分岐を両方追う。 */
const REQUIREMENTS: &[RequirementSources] = &[
    RequirementSources {
        requirement_id: "status.message-severity",
        spans: &[
            span(FRAME, 25, 41),
            span(STATUS, 32, 70),
            span(POLL, 81, 110),
        ],
    },
    RequirementSources {
        requirement_id: "status.dirty-indicator",
        spans: &[
            span(FRAME, 32, 41),
            span(STATE, 90, 98),
            span(STATUS, 105, 115),
        ],
    },
    RequirementSources {
        requirement_id: "status.activity",
        spans: &[
            span(FRAME, 19, 23),
            span(STATUS, 93, 104),
            span(EXPORT, 98, 113),
            span(POLL, 56, 81),
        ],
    },
];
