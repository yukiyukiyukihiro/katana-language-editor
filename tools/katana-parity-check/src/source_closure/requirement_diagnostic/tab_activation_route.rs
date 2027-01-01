use super::reviewed_source::{RoutePin, SourcePin, required_source, verify_available_sources};
use crate::source_closure::structured_leaf_candidates::{
    StructuredLeafCandidate, StructuredLeafCandidatesReport,
};

const REQUIREMENT: &str = "document.tab-operation-family";
const HEADER: &str = "crates/katana-ui/src/views/top_bar/tab_bar/group_header.rs";
pub(in crate::source_closure) const NAV: &str = "crates/katana-ui/src/views/top_bar/tab_bar/nav.rs";
const TAB: &str = "crates/katana-ui/src/views/top_bar/tab_bar/tab_item/mod.rs";
const PRIMARY: &str = "crates/katana-ui/src/app/action/dispatch.rs";
const TERTIARY: &str = "crates/katana-ui/src/app/action/dispatch_tertiary.rs";
const LIFECYCLE: &str = "crates/katana-ui/src/app/action/process_group_lifecycle.rs";
const DOCUMENT: &str = "crates/katana-ui/src/app/action/process_document.rs";
const WRAP: &str = "crates/katana-ui/src/shell_logic/utils.rs";

pub(in crate::source_closure) const PREVIOUS_NAV_START: usize = 40;
pub(in crate::source_closure) const NEXT_NAV_START: usize = 72;
const SELECT_DISPATCH_LINE: usize = 35;

const SOURCES: &[SourcePin] = &[
    SourcePin {
        path: HEADER,
        sha256: "sha256:baaf648d4be2b4649af419df9c55ee4b6115ed9247176a65e12310bf0820af70",
        lines: &[
            (28, "if group_resp.clicked() {"),
            (
                29,
                "*tab_action = Some(AppAction::ToggleCollapseTabGroup(self.g.id.clone()));",
            ),
        ],
    },
    SourcePin {
        path: NAV,
        sha256: "sha256:1dd2bcce42d3423c24e7eee050f338855178d404e3c420a4eaf2a7de931f8bd4",
        lines: &[
            (
                42,
                "crate::shell_logic::utils::ShellUtils::prev_tab_index(idx, self.doc_count);",
            ),
            (43, "*tab_action = Some(AppAction::SelectDocument("),
            (
                74,
                "crate::shell_logic::utils::ShellUtils::next_tab_index(idx, self.doc_count);",
            ),
            (75, "*tab_action = Some(AppAction::SelectDocument("),
        ],
    },
    SourcePin {
        path: TAB,
        sha256: "sha256:05a53219940337651d5c337210fe05ecc8fc17b6114996292db27871e5df3c83",
        lines: &[
            (112, "if clicked_tab && !self.is_active {"),
            (
                113,
                "*tab_action = Some(AppAction::SelectDocument(self.doc.path.clone()));",
            ),
        ],
    },
    SourcePin {
        path: PRIMARY,
        sha256: "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc",
        lines: &[(
            35,
            "AppAction::SelectDocument(p) => self.handle_action_select_document(p),",
        )],
    },
    SourcePin {
        path: DOCUMENT,
        sha256: "sha256:db321433bc6083cf1040223c88fccf2d9b0460e1b522189ca3418bf5266ea408",
        lines: &[(149, "self.handle_select_document(p, true);")],
    },
    SourcePin {
        path: WRAP,
        sha256: "sha256:53b92b1bd0e3549ff95658f76d6cf80749e039fb0dacdaba77acc72539794811",
        lines: &[
            (37, "(idx + count - 1) % count"),
            (42, "if count == 0 { 0 } else { (idx + 1) % count }"),
        ],
    },
];

const ROUTES: &[RoutePin] = &[
    RoutePin {
        requirement: REQUIREMENT,
        action: "ToggleCollapseTabGroup",
        binding_path: HEADER,
        branch_lines: (28, 30),
        construction_lines: (29, 29),
        dispatch_path: TERTIARY,
        dispatch_lines: (109, 111),
    },
    selection(TAB, (112, 114), (113, 113)),
    selection(NAV, (PREVIOUS_NAV_START, 47), (43, 45)),
    selection(NAV, (NEXT_NAV_START, 79), (75, 77)),
];

const fn selection(
    path: &'static str,
    branch_lines: (usize, usize),
    construction_lines: (usize, usize),
) -> RoutePin {
    RoutePin {
        requirement: REQUIREMENT,
        action: "SelectDocument",
        binding_path: path,
        branch_lines,
        construction_lines,
        dispatch_path: PRIMARY,
        dispatch_lines: (SELECT_DISPATCH_LINE, SELECT_DISPATCH_LINE),
    }
}

pub(in crate::source_closure) fn reviewed_tab_activation_candidates<'a>(
    report: &'a StructuredLeafCandidatesReport,
    sources: &[(&str, &str, &str)],
) -> Result<Vec<&'a StructuredLeafCandidate>, String> {
    verify_available_sources(SOURCES, sources)?;
    super::toggle_collapse::verify(
        required_source(sources, TERTIARY)?,
        required_source(sources, LIFECYCLE)?,
    )?;
    ROUTES.iter().map(|route| route.candidate(report)).collect()
}
