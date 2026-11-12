use super::{BUILDER, BUILDER_SHA256, CURSOR, CURSOR_SHA256};
use crate::source_closure::edge_model::{ExternalUiDirectSemanticEdge, SourceFileHash};

struct CursorCall {
    path: &'static str,
    location: &'static str,
    caller: &'static str,
    callee: &'static str,
    kind: &'static str,
}

const CALLS: &[CursorCall] = &[
    CursorCall {
        path: BUILDER,
        location: "1095:21-1095:65",
        caller: "events",
        callee: "CCursorRange::on_event",
        kind: "method_call",
    },
    CursorCall {
        path: CURSOR,
        location: "185:17-185:63",
        caller: "CCursorRange::on_event",
        callee: "CCursorRange::on_key_press",
        kind: "method_call",
    },
    CursorCall {
        path: CURSOR,
        location: "136:16-143:17",
        caller: "CCursorRange::on_key_press",
        callee: "move_single_cursor",
        kind: "call",
    },
    CursorCall {
        path: CURSOR,
        location: "153:16-160:17",
        caller: "CCursorRange::on_key_press",
        callee: "move_single_cursor",
        kind: "call",
    },
];

/* WHY: 固定版のカーソル範囲の型と配送先は、呼出元と定義の両方が一致した場合だけ確定できる。 */
pub(in crate::source_closure::external_ui_dependency::source) fn collect(
    files: &[SourceFileHash],
) -> Vec<ExternalUiDirectSemanticEdge> {
    if !matches_source(files, BUILDER, BUILDER_SHA256)
        || !matches_source(files, CURSOR, CURSOR_SHA256)
    {
        return Vec::new();
    }
    CALLS
        .iter()
        .map(|call| ExternalUiDirectSemanticEdge {
            from_symbol: call.caller.into(),
            kind: call.kind.into(),
            source_file: format!("egui/{}", call.path),
            span: format!("egui:{}:{}", call.path, call.location),
            target_symbol: call.callee.into(),
        })
        .collect()
}

fn matches_source(files: &[SourceFileHash], path: &str, hash: &str) -> bool {
    let qualified = format!("egui/{path}");
    files
        .iter()
        .any(|file| file.path == qualified && file.sha256 == hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_edges_require_both_fixed_sources() {
        let mut files = [
            SourceFileHash {
                path: format!("egui/{BUILDER}"),
                sha256: BUILDER_SHA256.into(),
            },
            SourceFileHash {
                path: format!("egui/{CURSOR}"),
                sha256: CURSOR_SHA256.into(),
            },
        ];
        assert!(collect(&files[..1]).is_empty());
        let edges = collect(&files);
        assert_eq!(edges.len(), 4);
        assert_eq!(edges[0].target_symbol, edges[1].from_symbol);
        assert_eq!(edges[1].target_symbol, edges[2].from_symbol);
        assert_ne!(edges[2].span, edges[3].span);
        files[0].sha256.clear();
        assert!(collect(&files).is_empty());
    }
}
