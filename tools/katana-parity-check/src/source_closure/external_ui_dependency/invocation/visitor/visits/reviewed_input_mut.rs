use super::EdgeVisitor;
use crate::source_closure::ast_resolution::span_to_text;
use proc_macro2::Span;

struct Callback {
    path: &'static str,
    sha256: &'static str,
    span: &'static str,
}

/* WHY: 固定ソースの貼り付け・スクロール・キー記録は、同じinput_mutを使うが
consume_shortcutの直接呼び出しではない。照合が外れたら元の監査を行う。 */
const NON_SHORTCUT_CALLBACKS: [Callback; 3] = [
    Callback {
        path: "crates/katana-ui/src/views/panels/editor/paste.rs",
        sha256: "78551824c079441eac8f91a7c122a6e3e5b7bdbff9f0a1d93d8e58dc36ed8944",
        span: "katana:crates/katana-ui/src/views/panels/editor/paste.rs:29:8-31:10",
    },
    Callback {
        path: "crates/katana-ui/src/views/diff_viewer/split_scroll.rs",
        sha256: "99ffff0aca5ef58404f5b6961ab1cedc700d951c42c1d62f86f06fa5ebfddaf9",
        span: "katana:crates/katana-ui/src/views/diff_viewer/split_scroll.rs:46:8-46:64",
    },
    Callback {
        path: "crates/katana-ui/src/settings/tabs/shortcuts/key_events.rs",
        sha256: "24fa1f45fc03cf29fa95380b80825fc17e3efd13353659e0039d6f2efa56b1f8",
        span: "katana:crates/katana-ui/src/settings/tabs/shortcuts/key_events.rs:13:8-50:10",
    },
];

pub(super) fn is_non_shortcut_callback(visitor: &EdgeVisitor, span: Span) -> bool {
    NON_SHORTCUT_CALLBACKS.iter().any(|callback| {
        visitor.file == callback.path
            && visitor.file_sha256 == callback.sha256
            && span_to_text(callback.path, &span) == callback.span
    })
}
