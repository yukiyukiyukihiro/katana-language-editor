pub(super) const REQUIREMENT: &str = "document.dirty-refresh";
pub(super) const DOCUMENT: &str = "crates/katana-ui/src/app/document.rs";
pub(super) const DOCUMENT_SHA: &str =
    "sha256:8893a8dec351261e5663e331b084808afe42c207f5d389326bba0e0022b8043f";
#[cfg(test)]
pub(super) const ROUTE_SHA: &str =
    "sha256:bcf1944a8e3fd3927a3c9029758764cf944a67925f421fd98bc64f033d3adb28";
pub(super) const CORE_DOCUMENT: &str = "crates/katana-core/src/document.rs";
pub(super) const CORE_DOCUMENT_SHA: &str =
    "sha256:9989d62a55f3149140a0faa5b9df8ca3618d6c90745c7769f5580e4484d6404c";

pub(super) struct Outcome {
    #[cfg(test)]
    pub(super) fingerprint: &'static str,
    #[cfg(test)]
    pub(super) branch_id: &'static str,
    pub(super) lines: (usize, usize),
    pub(super) excerpt: &'static str,
    pub(super) precondition: &'static str,
    pub(super) effect: &'static str,
}

pub(super) const OUTCOMES: &[Outcome; 2] = &[
    Outcome {
        #[cfg(test)]
        fingerprint: "sha256:e24d99fddc0d48b42d286f566e9e058f9985eae677d8c44acfa850a6d840daea",
        #[cfg(test)]
        branch_id: "branch:sha256:816fb5f6b7bb07c026fe392cb739d28ddce81e201e32441ca9c62ec8480e0db8",
        lines: (139, 148),
        excerpt: "sha256:3594c4af85792b61e9e25141a19fd02ec51d9bb5551224b700d0bd7712050f7d",
        precondition: "The active document content changed its revision and its path is not HTML",
        effect: "requests full_refresh_preview with resolved diagram concurrency; neither completed preview rendering nor a disk write is claimed",
    },
    Outcome {
        #[cfg(test)]
        fingerprint: "sha256:500c088047c82b0a16dde65ac42489fbd35e17b01ea2e9eeeaba8a8eb89c85c9",
        #[cfg(test)]
        branch_id: "branch:sha256:28160b1e494e8d8eacf62dc12af5109f903c82b45d0dc7f586b2c2d76843d421",
        lines: (150, 152),
        excerpt: "sha256:a29e228a1e94a2f232ab4d4a65226af73bdc2446ff84e8219061c07206f9da80",
        precondition: "The active document content changed its revision and document search is open",
        effect: "refreshes document search matches with the changed content; neither opening search nor an IME commit is claimed; no disk write or observed disk invariance is established",
    },
];

pub(super) const EXTRA_SOURCES: &[(&str, &str)] = &[
    (DOCUMENT, DOCUMENT_SHA),
    (
        "crates/katana-ui/src/views/panels/editor/ui.rs",
        "sha256:bd6d218e85f834017849b6c3c7534421f56aecc7e6dc179d3d55230fbfa2cab2",
    ),
    (
        "crates/katana-ui/src/shell_ui/shell_ui_update.rs",
        "sha256:3700bc4babe41aaa8e7dc3d1caaefef9761d31e2ead05ec8e7ad52cff71bab80",
    ),
];

pub(super) const EDITOR: &str = "crates/katana-ui/src/views/panels/editor/text_edit.rs";
pub(super) const EDITOR_SHA: &str =
    "sha256:e7de8b50b6026e9bd1b02018c95c7b2d5a42be0319f00c3b5d19b294e0b2bf71";
pub(super) const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch.rs";
pub(super) const DISPATCH_SHA: &str =
    "sha256:24f0a03a6ba9b83b0fd03b0c1b2f7bd5ef5e652c0e4fbe12ac09a0438dc1c5fc";
pub(super) const ROUTE_FACTS: [(&str, &str, &str); 4] = [
    (
        "crates/katana-ui/src/app_action_types.rs",
        "sha256:aa8ba0dd7834c1040c946675d89491262bcafbd2e73756a2eca2d27d1fba78e5",
        "katana:crates/katana-ui/src/app_action_types.rs:40:4-40:24",
    ),
    (
        EDITOR,
        EDITOR_SHA,
        "katana:crates/katana-ui/src/views/panels/editor/text_edit.rs:184:26-184:65",
    ),
    (
        DISPATCH,
        DISPATCH_SHA,
        "katana:crates/katana-ui/src/app/action/dispatch.rs:58:12-58:71",
    ),
    (
        DISPATCH,
        DISPATCH_SHA,
        "katana:crates/katana-ui/src/app/action/dispatch.rs:58:23-58:35",
    ),
];

type EditorBranchPin = (&'static str, (usize, usize), &'static str);

pub(super) const EDITOR_BRANCHES: &[EditorBranchPin] = &[
    (
        "if_else",
        (178, 185),
        "sha256:40c8c4126f7d0838c8adb63deceb05d5da02e5fd691263bfaa1e38004a9b0536",
    ),
    (
        "if_else",
        (183, 185),
        "sha256:1c571cc3a20f090632f023deff6efa5298866b74264b169c77aa03cf88b6194e",
    ),
    (
        "if_then",
        (183, 185),
        "sha256:4e9dde8bedcd27d9537a8ffb1ceceb388b3b6ab01a6d84074e14fba59f603f0c",
    ),
];

pub(super) const EDITOR_REQUIREMENTS: &[(&str, &str)] = &[
    ("clipboard.text-cut-selection", "text_edit.rs"),
    ("clipboard.text-paste", "text_edit.rs"),
    ("text.editable", EDITOR),
    ("text.ime-commit", "text_edit.rs"),
];
