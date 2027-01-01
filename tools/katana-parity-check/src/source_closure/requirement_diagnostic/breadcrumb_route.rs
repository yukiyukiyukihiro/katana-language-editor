use std::path::Path;

use super::checkout::read_and_verify;
use super::reviewed_source::{SourceEvidence, inspect_sources};

mod pins;
use pins::{BREADCRUMB, DISPATCH, DOCUMENT, HANDLER, MENU, POPUP, RELATIVE, TOOLBAR, TREE};

#[derive(serde::Serialize)]
pub(super) struct BreadcrumbDiagnostic {
    requirement_id: &'static str,
    diagnostic_only: bool,
    execution_performed: bool,
    passing_claimed: bool,
    sources: Vec<SourceEvidence>,
    routes: &'static [BreadcrumbRoute],
}

#[derive(serde::Serialize)]
struct BreadcrumbRoute {
    case: &'static str,
    source_spans: &'static [SourceSpan],
}

#[derive(serde::Serialize)]
struct SourceSpan {
    path: &'static str,
    first_line: usize,
    last_line: usize,
}

pub(super) fn audit(root: &Path) -> Result<BreadcrumbDiagnostic, String> {
    Ok(BreadcrumbDiagnostic {
        requirement_id: "frame.breadcrumb-navigation-family",
        diagnostic_only: true,
        execution_performed: false,
        passing_claimed: false,
        sources: inspect_sources(pins::SOURCES, |path| read_and_verify(root, path))?,
        routes: ROUTES,
    })
}

/* WHY: ツールバーが省略する仮想文書と、ファイル名だけを表示する仮想文書を区別する。 */
const ROUTES: &[BreadcrumbRoute] = &[
    BreadcrumbRoute {
        case: "virtual_toolbar_hidden",
        source_spans: &[span(TOOLBAR, 47, 61), span(TOOLBAR, 85, 89)],
    },
    BreadcrumbRoute {
        case: "virtual_filename_label",
        source_spans: &[span(TOOLBAR, 47, 61), span(BREADCRUMB, 27, 36)],
    },
    BreadcrumbRoute {
        case: "no_workspace_passive_labels",
        source_spans: &[
            span(RELATIVE, 17, 23),
            span(BREADCRUMB, 38, 53),
            span(BREADCRUMB, 106, 111),
        ],
    },
    BreadcrumbRoute {
        case: "final_segment_passive_label",
        source_spans: &[span(BREADCRUMB, 55, 63)],
    },
    BreadcrumbRoute {
        case: "workspace_prefix_menu_and_empty_candidates",
        source_spans: &[
            span(BREADCRUMB, 55, 70),
            span(BREADCRUMB, 85, 103),
            span(POPUP, 19, 27),
            span(TREE, 57, 80),
            span(MENU, 16, 33),
        ],
    },
    BreadcrumbRoute {
        case: "nested_directory_menu",
        source_spans: &[span(POPUP, 11, 17), span(MENU, 19, 24)],
    },
    BreadcrumbRoute {
        case: "file_selection_dispatch_and_close",
        source_spans: &[
            span(MENU, 25, 30),
            span(BREADCRUMB, 95, 103),
            span(TOOLBAR, 106, 109),
            span(DISPATCH, 35, 35),
            span(HANDLER, 148, 153),
        ],
    },
    BreadcrumbRoute {
        case: "open_document_activation",
        source_spans: &[span(DOCUMENT, 37, 72)],
    },
    BreadcrumbRoute {
        case: "new_document_load_or_error",
        source_spans: &[span(DOCUMENT, 75, 119)],
    },
];

const fn span(path: &'static str, first_line: usize, last_line: usize) -> SourceSpan {
    SourceSpan {
        path,
        first_line,
        last_line,
    }
}
