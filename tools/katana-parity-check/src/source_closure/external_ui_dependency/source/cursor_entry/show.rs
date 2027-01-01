use super::{BUILDER, BUILDER_SHA256, CursorSourceSpan, Pin};

/* WHY: 描画経路の両方からフォーカス中の入力がカーソル処理へ届く位置を固定する。 */
pub(super) const PINS: &[Pin] = &[
    Pin {
        role: "show_definition",
        path: BUILDER,
        file_sha256: BUILDER_SHA256,
        first_line: 436,
        last_line: 436,
        excerpt_sha256: "sha256:aa772dec9bae323498c5d424ee18a15110300b97a9f4592296480d74f2fbc553",
    },
    Pin {
        role: "focused_event_callback",
        path: BUILDER,
        file_sha256: BUILDER_SHA256,
        first_line: 554,
        last_line: 582,
        excerpt_sha256: "sha256:ef5e1b4d6242ed7644dfb8296caa853d62676671c59df16c5c6ea3422d541c52",
    },
    Pin {
        role: "hint_galley_event_callback",
        path: BUILDER,
        file_sha256: BUILDER_SHA256,
        first_line: 643,
        last_line: 647,
        excerpt_sha256: "sha256:5fbd2cabe7c72f1e63e1aeb0daa1b2ae013676d5b3cfbd64a124db502a887b56",
    },
    Pin {
        role: "layout_galley_event_callback",
        path: BUILDER,
        file_sha256: BUILDER_SHA256,
        first_line: 663,
        last_line: 666,
        excerpt_sha256: "sha256:77542b9cc13834451bdf499c0bc95c67eb790be9dc0a4f4bb5de156bd9338e59",
    },
    Pin {
        role: "filtered_event_iteration",
        path: BUILDER,
        file_sha256: BUILDER_SHA256,
        first_line: 1081,
        last_line: 1095,
        excerpt_sha256: "sha256:487d9cefcf50d8c96e3b3217a1c70e886881a0a45869c801e902cc48aa2a4c2e",
    },
];

impl CursorSourceSpan {
    pub(in crate::source_closure) fn covers_transitive_call(spans: &[Self]) -> bool {
        [
            "show_definition",
            "focused_event_callback",
            "hint_galley_event_callback",
            "layout_galley_event_callback",
            "filtered_event_iteration",
            "cursor_receiver_type",
            "cursor_receiver_initialization",
            "cursor_invocation",
            "cursor_event_definition",
        ]
        .into_iter()
        .all(|role| {
            super::PINS
                .iter()
                .chain(PINS)
                .find(|pin| pin.role == role)
                .is_some_and(|pin| spans.contains(&Self::from_pin(pin, "egui")))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{super::reviewed_cursor_source, CursorSourceSpan};

    #[test]
    fn transitive_path_requires_each_authenticated_call_site() {
        let complete = reviewed_cursor_source();
        assert!(CursorSourceSpan::covers_transitive_call(&complete));
        for role in ["cursor_invocation", "layout_galley_event_callback"] {
            let mut altered = complete.clone();
            altered.retain(|span| span.role != role);
            assert!(!CursorSourceSpan::covers_transitive_call(&altered));
        }
    }
}
