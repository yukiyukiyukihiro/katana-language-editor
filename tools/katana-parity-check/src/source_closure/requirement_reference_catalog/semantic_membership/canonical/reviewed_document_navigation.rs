use super::{
    admission_witness::CaptureWitnessEvidence,
    reviewed_source_ranges::{self, RangePin, ReviewedRange},
};

pub(super) fn capture(witness: &CaptureWitnessEvidence) -> Vec<ReviewedRange> {
    reviewed_source_ranges::capture(witness, RANGES)
}

const TAB_ITEM: (&str, &str) = (
    "crates/katana-ui/src/views/top_bar/tab_bar/tab_item/mod.rs",
    "sha256:05a53219940337651d5c337210fe05ecc8fc17b6114996292db27871e5df3c83",
);
const DISPATCH: (&str, &str) = (
    "crates/katana-ui/src/app/action/dispatch_secondary.rs",
    "sha256:ec1e95d3233b8f5454c408dc59b533d214923ed58f1e85abb2abcdf7a80ce315",
);
const TAB_ACTION: (&str, &str) = (
    "crates/katana-ui/src/app/action/process_tabs.rs",
    "sha256:91cd1cdc2936b85cf045d8d7740010211a1a8c43fd101bde698ff14a868d82ff",
);
const TAB_INDEX: (&str, &str) = (
    "crates/katana-ui/src/shell_logic/utils.rs",
    "sha256:53b92b1bd0e3549ff95658f76d6cf80749e039fb0dacdaba77acc72539794811",
);
const DOCUMENT_ACTION: (&str, &str) = (
    "crates/katana-ui/src/app/action/process_document.rs",
    "sha256:db321433bc6083cf1040223c88fccf2d9b0460e1b522189ca3418bf5266ea408",
);
const DOCUMENT_STATE: (&str, &str) = (
    "crates/katana-ui/src/state/document.rs",
    "sha256:5034f63efa9d46f9a4837416d8029f5413fcb15b9260ae0c5110d6955ad1e37b",
);
const APP_STATE: (&str, &str) = (
    "crates/katana-ui/src/app_state.rs",
    "sha256:73e4ac553005116cd83b8f68577c8afd285a9cbf62bc3271f38a471826784541",
);
const DOCUMENT: (&str, &str) = (
    "crates/katana-ui/src/app/document.rs",
    "sha256:8893a8dec351261e5663e331b084808afe42c207f5d389326bba0e0022b8043f",
);
const SCROLL: (&str, &str) = (
    "crates/katana-ui/src/app/document_scroll.rs",
    "sha256:251a32507fceba6b7e54bfee2f6d74420b59bc4a294ab8154d2baf7fcec28c0f",
);
const IMAGE_DOCUMENT: (&str, &str) = (
    "crates/katana-ui/src/app/image_document.rs",
    "sha256:627b80a54c1747cb3fc0f5ecb522b6918811b266ebdb5aa2f3f235bc6c2c5e99",
);
const TEXT_EDIT: (&str, &str) = (
    "crates/katana-ui/src/views/panels/editor/text_edit.rs",
    "sha256:e7de8b50b6026e9bd1b02018c95c7b2d5a42be0319f00c3b5d19b294e0b2bf71",
);
const EDITOR_UNDO: (&str, &str) = (
    "crates/katana-ui/src/editor_undo.rs",
    "sha256:9e573837425331981c042df5bbddf564c17aa2f8e59b4a745fda95d1716a83ed",
);

const RANGES: &[RangePin] = &[
    RangePin {
        role: "tab_pointer_activates_only_inactive_tab",
        path: TAB_ITEM.0,
        file_sha256: TAB_ITEM.1,
        first_line: 112,
        last_line: 114,
        excerpt_sha256: "sha256:32305ec333f4049e8c08c598063aa3beab4ad1ca13bd05d064d336c2a66bfaf3",
    },
    RangePin {
        role: "tab_keyboard_dispatch",
        path: DISPATCH.0,
        file_sha256: DISPATCH.1,
        first_line: 134,
        last_line: 135,
        excerpt_sha256: "sha256:6991d4174bdf57e831978b2d4f2217c2834c21b872e12d313700f9d44b11f7c0",
    },
    RangePin {
        role: "tab_keyboard_navigation_guards_and_target",
        path: TAB_ACTION.0,
        file_sha256: TAB_ACTION.1,
        first_line: 170,
        last_line: 191,
        excerpt_sha256: "sha256:472c1a0332672623702e301641507d57c1556cc4919aedee9fea64923dc79a43",
    },
    RangePin {
        role: "tab_wraparound_index",
        path: TAB_INDEX.0,
        file_sha256: TAB_INDEX.1,
        first_line: 33,
        last_line: 48,
        excerpt_sha256: "sha256:de7e625121c4c0d76413326de45c1196a980a2cef53b93ddf43831729a18fd81",
    },
    RangePin {
        role: "tab_host_select_document",
        path: DOCUMENT_ACTION.0,
        file_sha256: DOCUMENT_ACTION.1,
        first_line: 148,
        last_line: 153,
        excerpt_sha256: "sha256:d8395505f4344d9a74bf2d35eeac406f59c9ecb44338e3a4f7aaee6e27987229",
    },
    RangePin {
        role: "tab_active_document_state",
        path: DOCUMENT_STATE.0,
        file_sha256: DOCUMENT_STATE.1,
        first_line: 83,
        last_line: 86,
        excerpt_sha256: "sha256:2ff5d9872237a2952679624f13689f9949181d23426d0c80120b52309198aae0",
    },
    RangePin {
        role: "tab_active_document_read_and_write",
        path: APP_STATE.0,
        file_sha256: APP_STATE.1,
        first_line: 94,
        last_line: 104,
        excerpt_sha256: "sha256:fa87ea62dbbaecd5e15cf5f0d4ddf7a928bbea4b7aafed8d9c699ac66a067598",
    },
    RangePin {
        role: "tab_existing_loaded_or_unloaded_document",
        path: DOCUMENT.0,
        file_sha256: DOCUMENT.1,
        first_line: 19,
        last_line: 67,
        excerpt_sha256: "sha256:809269256abb86ecd7985ab2559199b25c467b92ea8200bb9278c444b203e367",
    },
    RangePin {
        role: "tab_new_or_background_document",
        path: DOCUMENT.0,
        file_sha256: DOCUMENT.1,
        first_line: 74,
        last_line: 113,
        excerpt_sha256: "sha256:90d9245aa66ee3a861a849d40df7138117339b3148ad308fcf3a477f094bb27a",
    },
    RangePin {
        role: "tab_selection_resets_scroll_on_raw_path_change",
        path: SCROLL.0,
        file_sha256: SCROLL.1,
        first_line: 8,
        last_line: 15,
        excerpt_sha256: "sha256:ea0a077a0f5b2ee64ad0079b5d2148430a3ec693235596fb0247c97f10d0e74c",
    },
    RangePin {
        role: "tab_document_loading_kind",
        path: IMAGE_DOCUMENT.0,
        file_sha256: IMAGE_DOCUMENT.1,
        first_line: 17,
        last_line: 28,
        excerpt_sha256: "sha256:0233fa21681c35f09c7a1f8b38c88e365dfcd3959c5717b21a7efda3aa63af21",
    },
    RangePin {
        role: "tab_unloaded_document_replacement",
        path: IMAGE_DOCUMENT.0,
        file_sha256: IMAGE_DOCUMENT.1,
        first_line: 30,
        last_line: 48,
        excerpt_sha256: "sha256:aa6b5d16650b4c0167b24b6a75b020f744429625f5eb0d42e7a4c79b8549e11b",
    },
    RangePin {
        role: "tab_image_vs_binary_reference_buffer",
        path: IMAGE_DOCUMENT.0,
        file_sha256: IMAGE_DOCUMENT.1,
        first_line: 87,
        last_line: 97,
        excerpt_sha256: "sha256:b35b70e45f58948b2bf898f87414f628ff1f8fdbc233a6912b56b3fae6ef32d1",
    },
    RangePin {
        role: "tab_retained_editor_identity",
        path: TEXT_EDIT.0,
        file_sha256: TEXT_EDIT.1,
        first_line: 38,
        last_line: 58,
        excerpt_sha256: "sha256:45d6a46d5b1f7a333a0ba6ce9fc54edc3a109e291a7c022bcb0a776d07741e9a",
    },
    RangePin {
        role: "tab_undo_identity_is_workspace_and_document_scoped",
        path: EDITOR_UNDO.0,
        file_sha256: EDITOR_UNDO.1,
        first_line: 8,
        last_line: 16,
        excerpt_sha256: "sha256:03c9cc71d5bb316f1adedf9b2144d9fcde83d2a9dd53e279b13937818e758461",
    },
    RangePin {
        role: "tab_host_undo_uses_retained_id",
        path: EDITOR_UNDO.0,
        file_sha256: EDITOR_UNDO.1,
        first_line: 21,
        last_line: 41,
        excerpt_sha256: "sha256:821fca43f13b3c10d89190e83139f98edc637f81b9ab26ad3737461ecd4eb221",
    },
];

#[cfg(test)]
mod tests {
    #[test]
    fn fixed_document_navigation_sources_match_pinned_ranges() -> Result<(), String> {
        super::reviewed_source_ranges::verify_fixed_ranges(super::RANGES)
    }
}
