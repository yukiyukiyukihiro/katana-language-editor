# Katana Markdown authoring reference oracle

This standalone, non-publishable Cargo workspace compares the local KLE
`MarkdownEditor::transform` transaction result with the real
`katana-ui::MarkdownAuthoringOps::apply` implementation pinned at
`4f6a6287c650a38633c7baeb544a92e739c68567`. It also compares the KLE code
block info strings and ordering with `CodeBlockKind::all()` from that source.

Run `cargo test --locked` from this directory. The tests exercise all 14
operations, all 17 reference code block variants, exact output text and byte
selection, and every pair of valid UTF-8 boundaries in representative Unicode,
variation-selector, newline, CRLF, blank, and trailing-newline fixtures. The
reported case count covers valid-operation comparisons only. Invalid UTF-8
offset rejection and read-only rejection are separately checked against KLE's
own documented result; they are not sent to the reference API.

Scope: this is a source-level transformation oracle only. It does not assert
rendering, native editor, UI interaction, accessibility, or complete product
parity. The KatanA reference is test-only and is not a release dependency of
the KLE library.

The fixed source's egui-winit 0.36.1 patch is not installed: the selected
reference UI graph resolves registry egui-winit 0.36.2. This checker compares
the real authoring functions, not the original native window integration.

## Focused History Comparison

`just katana-history-oracle-check` from the repository root runs the separate
non-publishable workspace in `history/`. It directly includes the same
`undo_reference` and `timeline_differential` test source, using registry
egui `=0.36.2` and the local neutral KLE core without the KatanA UI graph.
Its own lockfile does not change either parent workspace's dependencies.

The fixed KatanA commit's actual lockfile resolves egui/epaint `0.36.1`, not
`0.36.2`. The existing `history/` result is a selected-version compatibility
comparison, not an execution against that locked identity. The additional
`just katana-locked-history-oracle-check` entry point in `history-locked/`
pins egui, epaint, ecolor, emath and default fonts to `0.36.1`, shares the same
19 scenario sources, and adds a family type/font identity test. It is also
required by the authoring gate. Its new lockfile and actual execution must be
verified separately; this is not the complete fixed native dependency graph.

The same entry point also includes `text_edit_history`: controlled-time tests
using the real pinned `TextEdit.show`, text events and Command-Z. These compare
focused and unfocused idle frames, early versus stable external text changes,
and explicit before checkpoints. Default fonts are enabled only in this
non-publishable reference test workspace so that the actual widget can run.
An external text assignment in these tests is not a filesystem failure or a
test of the KatanA Format controller. On 2026-10-21 the combined 19 tests,
strict Clippy and the repository AST checks passed; the source-bound logs are
in `tmp/acceptance/history-frame-api-gates-20261021/`. This does not establish
KLE host integration or the full parent oracle's current result.

This focused check supplements, rather than replaces, the full authoring
oracle above. It verifies history state-machine behavior and the pinned
TextEdit's local frame behavior, not KLE host frame integration, KUC rendering,
native input, or complete editor parity.
