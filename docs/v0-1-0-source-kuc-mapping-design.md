# KLE v0.1.0 Source-to-KUC Mapping Design

## Decision

`katana-parity-check` owns the mapping from an authenticated KatanA source leaf
to a generic KUC consumer-artifact stage.  The mapping is neither a KLE widget
implementation nor a KUC extension.  It is a versioned, checked-in semantic
input which is accepted only when it matches the canonical source candidate
exactly.

KLE does not infer an interaction class from an `AppAction` name, source text,
or a Storybook fixture.  An absent, duplicate, stale, or partially populated
mapping leaves the source leaf unresolved and prevents the producer workflow
from running.

## Mapping Input

The source-closure tool will read a `generic-interaction-mapping-v2` document.
Each entry binds exactly one `source_candidate_fingerprint` and repeats its
immutable source identity:

- requirement origin span;
- exactly one source branch ID;
- exactly one action-origin ID;
- required profile IDs;
- a published KUC generic interaction class;
- KUC component family, public KLE show signature, opaque-transit class;
- visible path, state preconditions, and declared effect kind.
- one or more immutable semantic-evidence references.  At least one reference
  must repeat the candidate's source path, source SHA-256, branch ID, branch
  span, and branch excerpt SHA-256.

The mapping has no KatanA payload, document text, Markdown syntax, URL, path,
coordinates, raw input, renderer callback, glyph policy, or font configuration.
It names no final KUC stage ID: KUC V2 issues that ID at execution time.  The
canonical `storybook_stage_id` is instead derived as
`kuc-stage:<source_candidate_fingerprint>`, then replaced only by the KUC-issued
stage ID during the evidence join.

## Validation

Before a mapping can enrich `LeafStatusRecord`, the tool must prove all of the
following:

1. The mapping schema is exactly `generic-interaction-mapping-v2`.
2. The mapping's source candidate, requirement span, branch, action origin, and
   profile set exactly match one canonical structured candidate.
3. Every canonical candidate has one mapping and no mapping targets an unknown
   candidate.
4. A candidate identity and its declared Storybook placeholder occur only
   once. Several requirement bindings or source construction/dispatch routes
   may legitimately refer to the same branch/action pair; they retain their
   distinct authenticated candidate identities and must each be covered.
5. Every mapping has a source-hash and branch-span-matched semantic-evidence
   reference.  A prose rationale, action name, or fixture name alone is not
   evidence.
6. All semantic fields are nonempty and do not use `unresolved:` or placeholder
   values.  Interaction classes are accepted only from the published KUC V2
   allowlist that the KLE producer already validates.
7. `declared_effect_kind` is one of `kuc_retained_ui_effect`,
   `in_process_host_effect`, or `native_external_host_effect`; a host effect
   remains `downstream_required` for KatanA #336.

Failure of any condition is a source-closure failure.  There is no partial
mapping, default interaction, or fixture-stage reuse mode.

## Producer and Join

`source-closure emit-consumer-plan` reads the immutable leaf manifest, source
closure, branch catalog, and mapping together. It revalidates canonical binding
and the complete mapping before selecting one canonical profile. It writes
only the producer wire schema, run ID, exact source-closure file SHA-256,
source-derived profile fingerprint, profile ID, source leaf IDs, and their
verified interaction classes, and refuses to overwrite an existing plan. An enriched
leaf manifest alone is not an authority for an interaction: the verified
mapping remains required at both plan generation and the later evidence join.

After source materialization succeeds, the tool derives one profile-local
`kle.consumer-artifact-plan.v1` from verified mappings.  It passes the exact
leaf IDs and mapped generic interaction classes to the KLE producer.  KUC alone
creates numbered PNGs, frame/accessibility/unicode evidence, receipts, and
stage IDs.

The producer reserves each profile output directory exclusively. An existing
directory is never reused. It creates the evidence manifest only after every
stage succeeds; partial stage files without that manifest are not join inputs.

On each matching OS, use `just source-closure-consumer-profile SOURCE_ARTIFACTS
MAPPING PROFILE_ID PLAN OUTPUT` with the same explicit
`SOURCE_CLOSURE_RUN_ID`. The plan parent must exist, and the plan file and
artifact directory must not exist. This emits the verified plan, runs the KUC
producer, and validates its output against the same source and mapping.
Then use `just source-closure-consumer-join SOURCE_ARTIFACTS MAPPING MACOS
WINDOWS LINUX OUTPUT` with the same run ID to join the three profile outputs.
These entrypoints require a reviewed total mapping; they do not generate one
or establish native IME or downstream host acceptance.

The pre-parity CI mapping-input artifact includes the annotation catalog and
all six materialized source files needed to reconstruct and join the evidence.
This artifact is for mapping review and production inputs only. It is not the
assembled artifact uploaded after release parity validation.

### CI Execution Order

1. Materialize the canonical source files once, from all three source profiles.
   Upload the mapping-review inputs before requiring a reviewed mapping, so a
   missing mapping does not hide its source candidates.
2. Require the checked-in total mapping from the same KLE commit. Validate it
   with the canonical inputs before scheduling the three consumer jobs. A
   missing or rejected mapping must fail release admission, not skip it.
3. On each matching runner, download the same immutable source files, run
   plan generation, the registry-backed Storybook producer, and profile
   validation. Upload only the successfully validated profile directory.
4. Require all three successful profile jobs before joining. Download one
   artifact per expected OS from this workflow attempt; reject missing,
   duplicated, or previous-attempt evidence. The join must still validate the
   run identity and source/mapping binding independently of artifact names.
5. Validate the joined output with the existing `kle-release` gate before
   publishing the assembled artifact. Keep mapping-review artifacts and
   failed or partial producer output outside the release evidence path.

Use the original source bytes throughout. Do not regenerate a source file on
a producer runner, overlay partial output on the canonical input directory, or
replace native input evidence or downstream host E2E with this workflow.

Raw profiles, validated profiles, joined release evidence, and native host
layout transfers are named by both workflow run ID and attempt. A rerun must
include the upstream producers; rerunning only failed downstream jobs cannot
fall back to the previous attempt. The logical run ID embedded in the artifact
schemas remains unchanged.

The per-profile CI entrypoint is
`.github/actions/source-closure-consumer-profile/action.yml`. It requires an
explicit repository working directory, canonical source directory, reviewed
mapping, profile, run ID, and fresh plan and artifact paths. The caller owns
the download, attempt identity, upload, and job ordering; the action itself
does not publish evidence or satisfy the release gate.

The final join accepts a producer artifact only when its root/run provenance,
profile, leaf ID, interaction class, stage ID, frame ID, media hash, and
receipt are unique and match the enriched leaf manifest.  It then writes
`execution-record.json` and `storybook-artifacts.json` with an explicit
`execution_kind = kuc_consumer_artifact`.  This is KLE/KUC UI evidence only;
it cannot satisfy a KatanA host effect.  Host effects remain separately gated
by the downstream KatanA #336 record.

## Execution Record Boundary

Each canonical execution entry declares `execution_kind` as `katana_host` or
`kuc_consumer_artifact`. Existing records without the field are interpreted
as `katana_host`, preserving their stricter pre-publication rejection. Unknown
kinds are rejected during deserialization. RC artifacts continue to contain no
execution entries. KLE release artifacts may contain only consumer executions
with complete leaf/profile coverage; downstream full parity counts only host
executions and must never accept consumer stages as host-effect proof. The
separate source completeness and consumer evidence integrity gates still apply.

The reviewed mapping is keyed to stable source candidate identity and exact
source evidence, not to a CI run. The generated plans and execution records
remain bound to a particular run and source-closure snapshot. Reusing a
reviewed mapping for unchanged source facts does not authorize reuse of its
plans, receipts, or media from an earlier run.

### Direct Diagnostics Scope Transitions

`diagnostic.problems-scope-open-tabs` and
`diagnostic.problems-scope-active-tab` do not dispatch a KatanA `AppAction`.
At the fixed revision, `views/panels/problems/scope.rs:19-31` assigns the
scope only when the control changes, and `:49-54` selects one of the two
values. `app_state.rs:110-123` resolves the corresponding document paths;
an absent active document yields no paths. The status count uses the
selected scope only while the panel is open (`app_state.rs:125-133`) and
counts only diagnostics with official metadata (`state/diagnostics.rs:105-116`).
The count is a read of the selected paths, not a second input route.

The action-based V2 mapping must not use `ToggleProblemsPanel` to represent
either scope choice. A future canonical direct-transition representation
must authenticate the input guard, exact selected-value branch, state write,
and visible-path read against the fixed source. Keep the two choices distinct;
the same source identity must bind the KUC `ScopeSelected` event, selected
scope, drawn rows, status count, and AccessKit frame on the same root and run.
Require negative checks for cross-scope evidence substitution, an unchanged
control with no scope write, and a closed panel retaining the open-tabs
count. Verify that scope switches do not mutate the document or its undo
history. The existing source ranges and AccessKit scope test are partial
evidence; they do not make either scope a canonical V2 candidate.

The registry KUC 0.8.4 producer uses toolbar command activation for its
`AccessibilityActivation` stage. That stage cannot supply a diagnostics
`ScopeSelected` witness, even if a separate root test can send the input.
[KUC #246](https://github.com/HiroyukiFuruno/katana-ui-core/issues/246) tracks
the missing generic artifact execution. KLE owns the fixed-source candidate
and the join to that witness, not the KUC input driver. Keep the mapping
unresolved until both sides can be verified together.

The current consumer-only join rejects any mapping that declares a host effect,
even when the mapping is otherwise total. A tab-group action that persists a
workspace must not be relabeled as a retained UI effect to pass this gate.
Completing that branch requires a separate, source-bound host effect record
alongside the KUC input and stage record. Storybook host regressions establish
local behavior; they are not native input provenance or KatanA #336 evidence.

For the first tab-group collapse host-effect record, capture the operation's
before/after owner projections, the applied save stage and outcome, and the
session bytes re-read after saving. Bind the observations to the queued,
applied, and settled frame identities, the reviewed source leaf, and the
producer run. The verifier must reject a mismatched owner transition, a failed
or missing save, a session snapshot inconsistent with the applied state, and
records swapped between frames or runs. The current diagnostic counts
successful writes; it does not establish those bindings. Even a consistent
record must not be promoted without authentic producer provenance, and
synthetic RawInput remains distinct from native input.

The local tab-group diagnostic copies the before/after workspace session
bytes read from storage without JSON reserialization and records their
digests in its effect record. The producer checks that the stored tab order,
pin flags, active path, and group fields match the live owner at both capture
points. Verification must parse the same bytes that it
hashes. This detects a mismatched snapshot within a
bundle; it does not authenticate the producer or defend against coordinated
replacement of both the snapshot and its digest.

### Tab-Group Mapping Review

Fixed KatanA revision: `4f6a6287c650a38633c7baeb544a92e739c68567`.
The common visible origin is `views/top_bar/tab_bar/group_header.rs:28-30`,
which emits `ToggleCollapseTabGroup` and reaches
`app/action/dispatch_tertiary.rs:109-111`. The handler in
`app/action/process_group_lifecycle.rs:52-69` toggles the flag and saves.
These are source review entries, not generated candidate IDs or a total
`generic-interaction-mapping-v2` document.

| Fixed source branch | Required host outcome | KLE evidence and remaining gap |
| --- | --- | --- |
| `process_group_lifecycle.rs:81-87`, nonmember found | Collapse and select the first nonmember in document order; save both effects. | `collapse_click_media_and_settled_save_share_storybook_run`: queued/applied/settled frames and exact saved transition. |
| `process_group_lifecycle.rs:81-87`, no nonmember | Collapse and clear the active selection; save both effects. | `storybook_root_all_member_collapse_emits_clear_active_media`: root and accessibility transition, exact saved state, and fresh reopen. |
| `process_group_lifecycle.rs:77-80`, active already outside group | Collapse, preserve the active path, and save the changed flag. | `storybook_root_collapse_preserves_outside_active_media`: source-bound diagnostic with queued/applied/settled PNG and accessibility evidence, unchanged active binding and document bytes, and only the collapsed flag changed in the saved workspace. Not native release evidence. |
| `process_group_lifecycle.rs:62-69`, expand | Expand without running the collapse selection helper; save the changed flag. | `storybook_root_expansion_emits_three_stage_media_and_snapshots` covers an active nonmember; `all_members_collapse_and_expand_keeps_no_active_selection_and_ax_body` covers no active tab, without retained expansion media for that case. |
| `process_group_lifecycle.rs:73-76`, active slot absent | The selection helper returns without changing the raw active slot. | Do not infer this branch from clear-active; require a source-reviewed reachability classification and its own evidence when reachable. |

The save-bearing rows require `in_process_host_effect`, not
`kuc_retained_ui_effect`. The retained Storybook bundles use synthetic
input, even though they exercise the real KUC root and filesystem. Do not use
them as native receipts or reuse one branch's stage for another. Popup rename
arbitration and workspace-tree dispatch depend on different KUC contracts
([#127](https://github.com/HiroyukiFuruno/katana-ui-core/issues/127) and
[#142](https://github.com/HiroyukiFuruno/katana-ui-core/issues/142)); neither
changes the fixed collapse paths above. KatanA #336 is post-publication and
does not gate KLE publication.

### 一括クローズの診断結合

`bind-bulk-close-diagnostic --case <case> --artifact-dir <dir> --operation <emit|verify>`
は、ローカルで採った固定3段階の媒体を、指定ケースのソース範囲と結び付ける。
有効なケースは `close-others`、`close-all`、`close-right`、`close-left` のみ。
ケース名・予約と適用の通知・保存前後のタブ順とactive・KUCの同一root・PNGの画素と
保存原本のハッシュを独立に照合する。残る同じ文書の本文や選択・履歴観測を
別のファイルから補完しない。出力済みの結合は上書きせず、検証時は原本から再計算する。

一括クローズの結合テストは、通常の全件実行でも専用の一時領域で実Storybookを起動し、
同一ソース・lock・固定SDKの4操作を収録して結合する。原本を保持して検査する場合の手順:

1. 空のディレクトリを作り、正規化した絶対パスを `KLE_BULK_CLOSE_CAPTURE_ROOT` に設定する。
   `KLE_BULK_CLOSE_{OTHERS,ALL,RIGHT,LEFT}_EVIDENCE_DIR` の4変数には、それぞれ配下の
   `close-others`、`close-all`、`close-right`、`close-left` を設定する。子ディレクトリは作らない。
2. `kle-storybook` の `storybook_actual_kuc_bulk_close_emits_four_independent_three_stage_media_cases`
   を1件実行する。各操作に入力・適用・安定の3段階と状態記録の計16ファイルを必要とする。
3. `katana-parity-check source-closure bind-bulk-close-diagnostic` に各操作の
   `--case` と `--artifact-dir` を渡し、4操作とも `--operation emit` を実行した後、
   同じ原本で `--operation verify` を実行する。一部でも失敗したら候補の検査へ進まない。
4. 4つの結合ファイルを含む同じルートで、下記の候補結合テストを明示実行する。
   収録直後に候補結合だけを実行しても、固定ソースとの結合がないため受理されない。

`bulk-close-source-binding.json` は固定ソースとの整合を示す診断であり、実行元の認証、
canonical leaf ID、三OS実IMEまたは正式な実行記録ではない。通常のfunctional intakeは
この診断を受け付けない。閉じたプレビューの処理をローカルのタブ結果から推定しない。

`bind-bulk-close-candidate` は、上記診断に加えて検証済みの leaf manifest・
source closure・branch catalog を必要とする。正規候補は固定原本のメニュー分岐、
構築と dispatch の三つの位置で一意に選び、採取物のソースハッシュに照合する。
出力の候補IDは診断用であり、同一実行の認証に代わるものではない。
ローカル結合検査 `bulk_close_fixed_candidates_bind_captured_storybook` は
`KLE_BULK_CLOSE_CAPTURE_ROOT` に4操作の採取ディレクトリを持つ絶対パスを指定し、
`katana-parity-check` の Rust テストとして `--exact <完全なテストID> --nocapture` で実行する。
指定先に採取物がなければ再収録せず失敗する。固定 SDK に基づいて一度だけ入力を検証し、
各操作の別々の候補と、他操作の候補を使った負例を照合する。

## Consumer Release Bundle

The new `kle.consumer-release-evidence.v1` bundle stores the run ID, the exact
source-closure SHA-256, the exact mapping SHA-256, and one record per canonical
profile with its fingerprint, reconstructed plan SHA-256, and producer evidence
file SHA-256. Mapping bytes are stored as `generic-interaction-mapping.json`;
profile artifacts are stored under `consumer/<canonical-profile-id>/`. These
paths are derived by the verifier rather than supplied by the bundle.

The release gate reconstructs every plan from the immutable canonical binding
and stored mapping, reruns profile intake, and compares all final leaf,
execution and Storybook fields with the reconstruction. A passing leaf retains
`downstream_required` host state and a null host execution ID. KUC stage IDs
must agree across the required profiles of a leaf. Media hashes in canonical
Storybook records use the existing `sha256:` prefix; producer hashes remain
the KUC lowercase hexadecimal form. Legacy before/after receipt records never
satisfy this consumer bundle contract.

Join output is built in a newly reserved staging directory beside the intended
destination. Source and mapping bytes are copied unchanged; only files accepted
by intake are copied from each profile. Intake is rerun against the copies and
the complete artifact validator must pass before publication. Existing output
is never replaced, and a failed join never publishes a partial destination.
Publication uses `renamore::rename_exclusive`, not a check followed by
`std::fs::rename`: the OS must enforce no replacement even if another writer
creates the destination after inspection. An unsupported atomic operation is
an error; the non-atomic fallback API is not used.
Unresolved source population, branch classification, native-input requirements,
or downstream host work are not satisfied by bundle assembly.

## Annotation Catalog

`source-closure emit-generic-annotation-catalog` derives a
`generic-interaction-annotation-catalog.v1` from the immutable leaf manifest,
source closure, and branch catalog.  Each catalog entry carries the candidate
identity plus source path/SHA, branch span, and excerpt hash required by the
mapping evidence.  It is a review input only: it contains no interaction class
or passing status and cannot be supplied to the KLE producer.  The command
reconstructs and validates canonical binding before it writes a new output, so
an artifact from another source closure cannot seed a mapping.

## Workflow Order

1. Capture the existing three profile source facts.
2. Materialize and validate the source closure plus total mapping.
3. Run the KLE/KUC producer matrix on macOS, Windows, and Linux.
4. Join and validate all profile artifacts, including copied media hashes.
5. Run optional post-publication KatanA native host E2E only after the join.

This order deliberately prevents a producer run from turning an unresolved
source candidate into an apparent passing editor feature.

## Source Review for Search History and File Shortcuts

Fixed KatanA revision: `4f6a6287c650a38633c7baeb544a92e739c68567`.

| Requirement | Fixed source | Reviewed behavior |
| --- | --- | --- |
| `workspace-search.markdown-history-family` | `crates/katana-ui/src/views/modals/search_tabs/md_tab.rs:129-148` | An empty query clears results. A missing workspace clears results and the saved parameters. With both inputs present, the search receives the case, word, regex and result-limit settings. |
| `workspace-search.markdown-history-family` | `crates/katana-ui/src/views/modals/search_tabs/md_tab.rs:149-153` | The search records the query with the history capacity when `remember` is true. |
| `workspace-search.markdown-history-family` | `crates/katana-ui/src/views/modals/search_tabs/md_tab.rs:45-80` | With an empty query and available history, clear resets the history and navigation, select sets the query and refreshes, and remove deletes the chosen term and resets navigation. |
| `workspace-search.markdown-history-family` | `crates/katana-core/src/workspace/types.rs:15-19` | `Workspace` is an auxiliary input declaration for the search. |
| `shortcut.command-inventory-family` | `crates/katana-ui/src/state/command_inventory/file_commands.rs:39-47` | `file.save` registers `SaveDocument` in the Global context. It is available when an active document index exists, with `primary+S` as its default binding. |
| `shortcut.command-inventory-family` | `crates/katana-ui/src/state/command_inventory/mod.rs:14-22` | The inventory combines 47 registrations from app, file, view, help and edit, in that order. |
| `shortcut.priority`, `shortcut.command-inventory-family` | `crates/katana-ui/src/shell_ui/shell_ui_shortcuts.rs:8-81` | Recording returns before matching. The router sorts by binding specificity, then checks context and availability. A custom binding replaces the defaults. The first consumed shortcut queues its registered action and ends the loop. |
| `shortcut.text-entry-reservation`, `shortcut.image-paste-exception` | `crates/katana-ui/src/shell_ui/shell_ui_shortcuts.rs:84-96` | Invalid bindings return before consumption. In the editor context, the router leaves reserved input to the editor before calling the egui consumer. The reservation rule leaves command+Shift+V without Alt eligible for command routing. |
| `shortcut.command-inventory-family` | `crates/katana-ui/src/shell_ui/shell_ui_update.rs:50-85` | The frame checks shortcuts before polling the native menu. A menu action other than `None` replaces the pending action. The frame takes that action, invalidates the relevant preview cache, and hands the same action to the processor. |
| `shortcut.command-inventory-family` | `crates/katana-ui/src/app/action/mod.rs:55-57,97-98`, `crates/katana-ui/src/app/action/dispatch.rs:7-77` | Taking the pending action resets it to `None`. The processor dispatches the supplied action first, and the `SaveDocument` match arm calls the save handler. |
| `shortcut.command-inventory-family` | `crates/katana-ui/src/app/document.rs:156-196` | Saving returns early without an active or dirty document. For a virtual document it only clears the dirty flag. The file-backed path calls the filesystem save operation, reports failure or success, and on success schedules HTML preview refresh when applicable and queues diagnostics. |
| `shortcut.command-inventory-family`, `workspace-search.modal-tabs` | `crates/katana-ui/src/state/command_inventory/view_commands.rs:66-94`, `crates/katana-ui/src/app/action/dispatch.rs:92,116`, `crates/katana-ui/src/app/action/dispatch_secondary.rs:89-104` | `primary+Shift+F` toggles the workspace search modal. `primary+F` is unavailable without an active document or for the three excluded virtual document types. The document-search action goes through the secondary dispatcher. It requests focus and queues a query refresh on open, and clears matches on close. |

The source audit links each of the 47 command registrations to its terminal action arm. Routes through the secondary and tertiary dispatchers include the forwarding arm at each preceding stage. Actual input and resulting effects still require the corresponding execution evidence.

The checker pins reviewed source references for cursor restoration, buffer updates, document search, reference-document editing, and shortcut routing. Each pin binds the requirement row, the exact occurrence, and every file digest in that occurrence. The reviewed file roles feed the semantic membership check. The total interaction mapping and same-run execution evidence remain required for release.

The checker retains all historical records in their original order. A historical source file record is marked preserved when exactly one current record has the same full digest, the historical record has no unresolved reasons, and the recorded incoming edges resolve to that file. Preservation establishes the source inventory entry. Branches, unresolved edges, and behavior evidence retain their own checks.

The membership view marks a bare comma or semicolon as a reference separator when it appears between two authenticated references with only horizontal whitespace between the tokens. The original occurrence, its byte span, and its initial diagnostic are retained. Punctuation in code spans and punctuation beside prose or an unauthenticated reference remain open.

The checker collects typed syntax evidence from every authenticated member of a file-set occurrence in source order. The evidence keeps the shared occurrence identity and each member's path and digest. A missing member or digest mismatch fails collection.

| Requirement | Fixed source | Reviewed behavior |
| --- | --- | --- |
| `shortcut.command-inventory-family` | `crates/katana-ui/src/state/command_inventory/edit_commands.rs:22-150`, `crates/katana-ui/src/app/action/dispatch_secondary.rs:53-54`, `crates/katana-ui/src/views/panels/editor/authoring.rs:14-76` | The 14 authoring registrations preserve their individual operation constructors and match arms. The code-block shortcut supplies `CodeBlockKind::Text`. |
| `context.reference-reject`, `text.cursor-restore` | `crates/katana-ui/src/app/action/process_authoring.rs:12-55` | The handler returns before mutation for a missing or reference document. It converts the stored character range to byte offsets, uses the end of the buffer when no range is stored, applies the transform through the normal buffer update, and queues the resulting character range for cursor restoration. |
| `text.cursor-restore` | `crates/katana-ui/src/views/panels/editor/authoring_utils.rs:7-49` | Inline wrapping selects the original text or the inserted placeholder. Heading prefixing returns a collapsed caret. |
| `text.cursor-restore` | `crates/katana-ui/src/views/app_frame/central_content.rs:120`, `crates/katana-ui/src/views/layout/split_horizontal.rs:141`, `crates/katana-ui/src/views/layout/split_vertical.rs:140`, `crates/katana-ui/src/views/panels/editor/ui.rs:112`, `crates/katana-ui/src/views/panels/editor/text_edit.rs:83-85`, `crates/katana-ui/src/views/panels/editor/logic.rs:6-26` | Single-pane and both split layouts take the queued range and forward it through `EditorContent` to the active `TextEdit`, which stores the range under its widget ID when state is available. |
| `document.dirty-refresh` | `crates/katana-core/src/document.rs:67-74`, `crates/katana-ui/src/app/document.rs:126-154` | A changed buffer sets the dirty flag and advances the revision. The host returns early for an unchanged revision. It refreshes non-HTML previews and open document search, then records the diagnostics update time. |

| Requirement | Fixed source | Reviewed behavior |
| --- | --- | --- |
| `search.open-focus`, `search.query-filter` | `crates/katana-ui/src/views/app_frame/tab_toolbar.rs:100-109`, `crates/katana-ui/src/views/top_bar/search.rs:59-65` | The toolbar renders the search bar while open. The input response goes to the search handler, and the toolbar queues any action returned by the bar. |
| `search.open-focus`, `search.escape-lost-focus-close`, `search.escape-focused-no-close` | `crates/katana-ui/src/views/top_bar/search_logic.rs:13-43` | The newly opened flag requests focus once. Enter and Shift+Enter select next and previous, and the arrow keys require input focus. An edited query takes precedence over navigation in the same frame. Escape closes only when the response reports lost focus. |
| `search.query-empty`, `search.query-filter`, `search.query-nonempty-no-result`, `search.editor-scroll` | `crates/katana-ui/src/app/action/process_helpers.rs:22-34`, `crates/katana-ui/src/app/doc_search.rs:7-12,28-79` | A query refresh reads the active document and resets the active match index. The matcher uses a case-insensitive literal query on Markdown text and code events, and returns sorted, unique character ranges. The query-change handler requests a scroll only when a first match exists. |
| `search.next-button`, `search.previous-button`, `search.navigation-no-match` | `crates/katana-ui/src/views/top_bar/search.rs:68-99`, `crates/katana-ui/src/app/doc_search.rs:82-120` | The buttons are enabled when matches exist. With an empty match list the navigation functions return without a target. |
| `search.next-wrap`, `search.previous-wrap`, `search.editor-scroll` | `crates/katana-ui/src/app/action/dispatch_secondary.rs:105-106`, `crates/katana-ui/src/app/action/process_helpers.rs:36-74`, `crates/katana-ui/src/app/doc_search.rs:82-120` | Next and previous wrap in opposite directions, select the matching character range, and queue its editor line and a preview scroll request. |
| `search.preview-scroll` | `crates/katana-ui/src/preview_pane/section_show/markdown/mod.rs:126-134`, `vendor/egui_commonmark_upstream/egui_commonmark/src/parsers/pulldown.rs:2096-2100`, `vendor/egui_commonmark_upstream/egui_commonmark_backend/src/misc.rs:424-438` | The Markdown viewer receives the active index and pending flag. The inline-text branch scrolls to the active cursor and the code-block branch scrolls to the active range rectangle. Each clears its local pending flag after requesting the scroll. |

The input and host effects still require same-attempt evidence. The table
records the source review for these routes and leaves the full inventory and
profile mapping subject to the release validator.

## 分岐を持たないソース参照の照合

固定 KatanA revision は `4f6a6287c650a38633c7baeb544a92e739c68567`。ソース監査で分岐を割り当てられなかった8参照を原本の該当範囲で照合した。

| 要件 | 固定ソース | ソースで確認した内容と残る検証 |
| --- | --- | --- |
| `document.tab-operation-family` | `crates/katana-ui/src/views/top_bar/tab_bar/tab_item/drag.rs:10-44` | タブのドラッグ開始と終了を共通処理に渡す。ドロップ判定と並べ替え結果は別の証跡で確認する。 |
| `document.tab-operation-family` | `crates/katana-ui/src/views/top_bar/tab_bar/tab_item_tests.rs:4-43` | 幅・閉じるボタンの表示・親の描画範囲を検査するテスト。製品経路の入力と効果は別に確認する。 |
| `preview.task-toggle-stale-or-missing` | `crates/katana-ui/src/app_action_types.rs:51-53` | `ToggleTaskList` の宣言。古い位置と対象がない場合の結果はハンドラーで確認する。 |
| `replace.all` | `crates/katana-ui/src/app_action_types.rs:41-44` | 単一範囲の置換を受ける宣言。固定KatanAに全件置換を発行するUIがあることは示さない。KLEの追加要件として、実入力で一致数と変更後の選択を確認する。 |
| `replace.current` | `crates/katana-ui/src/app_action_types.rs:41-44` | 同じ宣言と単一範囲ハンドラーはホスト側の根拠。現在の検索一致を指定するUIの発行経路とは別であり、KLEの追加要件として実入力と変更範囲を照合する。 |
| `shortcut.command-inventory-family` | `crates/katana-ui/src/state/command_inventory/file_commands.rs:9-67` | 6件のファイルコマンドを構成する。可用性条件と既定キーの登録から、最終的に実行されたコマンドへの接続を確認する。 |
| `view.layout-persistence` | `crates/katana-ui/tests/integration/editor/layout_persistence.rs:42-75` | 分割表示でプレビューが見えることを検査するテスト。再オープンとディスクからの復元をそれぞれ検証する。 |
| `workspace-search.markdown-history-family` | `crates/katana-core/src/workspace/types.rs:15-19` | `Workspace` はルートとツリーを渡すデータ宣言。本文検索や履歴の更新は呼び出し先で確認する。 |

この8参照では、宣言・テストの根拠が6件、実行経路の候補が2件ある。置換の2要件には、さらに `dispatch.rs` の `ReplaceText` 分岐と `document_edit.rs` の単一範囲ハンドラーをそれぞれ共有根拠として結ぶ。共有根拠4件を入力経路として数えない。固定KatanAの `katana-ui` 本番ソースにある `ReplaceText` の宣言とdispatchは、検索UIからの発行を証明しない。

正式な対応表では、補助参照と実行候補を別の型で保持する。実行候補へ結ぶ場合だけ、その入力から効果までを同じCI実行で検証する。KLEの現在一致・全件置換は別々の追加要件として残し、片方のUI操作や固定KatanAの共有ハンドラーの証跡をもう片方へ転用しない。

## タスク反転・レイアウト・タブ移動のソース照合

固定 revision は `4f6a6287c650a38633c7baeb544a92e739c68567`。

| 要件 | 固定ソース | ソースで確認した経路 |
| --- | --- | --- |
| `preview.task-toggle-stale-or-missing` | `crates/katana-ui/src/app/action/dispatch.rs:73-76` | タスク番号と新状態を反転処理に渡す。 |
| `preview.task-toggle-stale-or-missing` | `crates/katana-ui/src/app/action/mod.rs:59-79` | アクティブ文書なしは即終了。番号が範囲外なら警告し、有効範囲だけを置換して文書を変更済みにする。文書があればプレビューは更新する。 |
| `view.layout-persistence` | `crates/katana-ui/src/state/app_state_impl.rs:82-100` | アクティブ文書のパスに対応する分割方向を更新する。状態がなければ既定値から追加する。 |
| `view.layout-persistence` | `crates/katana-ui/src/app/workspace/open/session.rs:77-98` | セッションを解釈してタブのパスとピン、アクティブ位置、展開ディレクトリ、グループを復元する。 |
| `view.layout-persistence` | `crates/katana-ui/src/app/workspace/open/handlers.rs:65-72` | ワークスペースを開く時点でタブの表示モードと分割状態を消去する。 |
| `document.tab-operation-family` | `crates/katana-ui/src/views/top_bar/tab_drag.rs:14-30` | ポインターとドラッグ中の状態を確認し、ゴーストを描画して中央座標を一時保持する。 |
| `document.tab-operation-family` | `crates/katana-ui/src/views/top_bar/tab_drag.rs:39-47` | ドラッグ終了と保存済み座標の両方がある場合に、タブ番号と座標を返す。 |
| `document.tab-operation-family` | `crates/katana-ui/src/views/top_bar/tab_bar/mod.rs:95-108` | ドロップを解決して操作候補を設定し、閉じる要求があれば最終操作を置き換える。 |

タスク番号は現在の本文から引き直されるため、編集中に古くなった操作の拒否は別途、入力元の文書とリビジョンの組み合わせで検証する。セッション復元と分割状態の保存は別の経路として確認する。タブ移動ではゴースト表示、ドロップの決定、最終的な並び順を同じ操作の証跡で結ぶ。

実CIでは固定KatanAのCargo依存をlock指定で取得してからprovenanceを採取する。eguiの圧縮アーカイブは固定Cargo.lockのchecksumに照合し、同一runの証跡に含める。入力検証で原本SHAを検査し、ソース展開時にはSDKの固定Cargo.lockに結び付ける。

新しい採取入力では、検証済みの圧縮原本を展開して外部定義を抽出する。固定KatanA側の呼び出しは同じ入力が認証したGitソースを走査するため、採取後のCargoキャッシュの状態に依存しない。

固定eguiのアーカイブ原本とCargo.lockを採取入力のSHAに照合し、明示された依存シンボルの定義を要件行・出現箇所に結ぶ。SDKと埋込検査はいずれも原本から構文・所有者を再構築する。外部呼び出しと実行結果の検証は引き続き個別に必要となる。

同じ要件出現箇所で固定ファイルと外部定義が確認できる場合、呼び出しの完全修飾パスを構文から抽出し、呼び出しと包含関数の元バイトを候補に含める。定義だけを参照する要件や動的呼び出しから呼び出しの証跡を生成しない。

レビュー済み台帳には、編集可否とIME確定の参照箇所について、要件・出現・外部定義・呼び出しの完全なSHAを固定する。呼び出しが重複・欠落・変化した入力は台帳に採用できない。

要件の `path.rs:開始行-終了行` は、固定ソース上で両端を含む行範囲として照合する。ファイルSHAと元の改行を含む範囲のバイト位置・SHAを記録し、範囲外や改変を拒否する。行範囲の証跡には制御フローと実行結果の未確認状態を保持する。

ファイル名検索とMarkdown検索の行範囲は、固定ソース上の内側の選択分岐と外側の反復・条件分岐に照合する。アクションの列挙型定義・生成式・振り分けの原文とSHAを同じ要件出現に保持し、生成式が参照範囲と全分岐に含まれることを検査する。

`katana-parity-check source-closure inspect-reviewed-search-mapping --input <入力JSON> --katana-repo <固定KatanAのcheckout>` は、採取入力から検索の対応表を再構築する。固定ソースの列挙型定義・アクション生成・振り分けを、各分岐の構造化候補と照合する。一致した分岐には、KUCの選択ダイアログ、KLEの公開メソッド、ホストによる文書選択または行移動を記録する。

出力の `mapping_fragment` は `generic-interaction-mapping-v2` 形式。全候補数と未対応数を併記し、実行結果と合格状態は未確認として保持する。リリース用の対応表は全候補を含み、各対象OSでの実行結果を必要とする。

## ファイル名フィルターとMarkdown検索履歴

固定 KatanA revision は `4f6a6287c650a38633c7baeb544a92e739c68567`。

| 要件・操作 | 固定ソース | KLEホスト |
| --- | --- | --- |
| ファイル名フィルターを入力前の値から組み立てる | `crates/katana-ui/src/views/modals/search_tabs/filename_tab.rs:24-28` | `tools/kle-storybook-host/src/filename_search.rs:20-30` |
| クエリと有効なフィルターが空なら結果を消す | `crates/katana-ui/src/views/modals/search_tabs/filename_tab.rs:68-73` | `tools/kle-storybook-host/src/filename_search.rs:102-113` |
| ワークスペースがあれば条件を適用して結果を作り直す | `crates/katana-ui/src/views/modals/search_tabs/filename_tab.rs:74-86` | `tools/kle-storybook-host/src/filename_search.rs:114-118` |
| クエリが空のとき履歴を提示する | `crates/katana-ui/src/views/modals/search_tabs/md_tab.rs:45-64` | `tools/kle-storybook-host/src/workspace_markdown_dialog/projection.rs:55-68` |
| 履歴の語を選び、検索を実行する | `crates/katana-ui/src/views/modals/search_tabs/md_tab.rs:68-74` | `tools/kle-storybook-host/src/workspace_markdown_dialog/history/model.rs:101-111` |
| 履歴の語を削除する | `crates/katana-ui/src/views/modals/search_tabs/md_tab.rs:75-78` | `tools/kle-storybook-host/src/workspace_markdown_dialog/history/model.rs:113-116` |
| 履歴を消去する | `crates/katana-ui/src/views/modals/search_tabs/md_tab.rs:56-62` | `tools/kle-storybook-host/src/workspace_markdown_dialog/history/model.rs:117-120` |

macOSで公開 KUC 0.6.1 を使用したファイル名フィルター40件、Markdown検索履歴7件、履歴表示条件1件の自動テストを確認した。結果クリックから文書を選ぶ経路は別の要件に対応する。三OSでの同一run実入力の証跡は未取得。

CIは `stage-source-closure` で静的な照合を終えたソースを同一実行の `source-collection` に保存し、実行計画と入力証跡の収集に使用する。要件の未確認、ソースの未解決、継承した未解決項目があれば収集用の出力も拒否する。公開用の生成は実行証跡の判定を経て行う。

KUCが効果を保持する操作の公開判定では、同じ実行の三OSについて、対応表、プロファイルの識別子、実行記録、Storybookの証跡を元の成果物から再構築する。この照合が成功した場合に限り、収集時の未実行状態を解決する。ホストが効果を所有する操作には、対応するホストの実行証跡が必要となる。

検索タブ、置換、ショートカット、スクロール、レイアウト、タスク反転、文書とタブ操作の明示ソース参照を、固定Gitの元バイトと照合した。メソッド、構造体、列挙型の要素、テスト宣言はそれぞれ対応する型で記録する。置換アクションの宣言、表示操作と実行結果は、それぞれの証跡で判定する。

表示コマンド、表示モード、分割方向、ペイン順、スクロール同期、レイアウト保存の14要件では、明示された37件のファイル参照を固定ソースの原本に照合する。複数ファイルの参照は、順序と全ファイルのSHAが一致した場合に記録する。

ファイルだけを指定する参照は、要件原文、参照箇所、固定ファイルの順序とSHAを個別に照合する。対象は120要件の230参照と103ファイル。スクロール同期の `state/{scroll.rs,scroll_sync/mod.rs}` は、列挙順に両方のファイルを照合する。取得していない参照の確認は保留し、ファイルの照合結果を実行記録の代わりに使わない。

置換ハンドラーと文書切替時のスクロールリセットは、固定ソースから trait 宣言と対応する実装の両方を記録する。既存の置換経路の対応表を、新規の置換 UI や実行時ディスパッチの証明としては扱わない。

タブキーと貼り付けの要件にある `TextEdit::multiline` と `egui::Event::Paste` は、固定 Cargo.lock に合う egui 配布物から定義を照合する。この参照で確認する範囲は定義までとし、呼び出しや実入力の検証は引き続き別の証跡を要求する。

文書タブの要件にある `ImageDocumentOps::replacement_for_unloaded` は、同じ要件行が明示した `ImageDocumentOps::load_or_create` と同一ファイルの固定宣言に照合する。別の要件行やファイルに同名のメソッドがあっても候補に加えない。

IME、編集、貼り付け、履歴など14要件にある `egui::TextEdit` は、固定egui配布物内の公開型宣言に照合する。型を参照する要件に対しても、推移的な入力経路と実行結果の証跡を要求する。

要件原文の `locked … semantic dependency` は、参照先が固定レジストリ配布物の定義に照合済みの場合に限り、定義参照の修飾として記録する。元の語句と位置を保持し、依存先の入力経路と実行結果は引き続き別に検証する。

Shift+Tabの要件にある `EventFilter::matches` は、固定egui配布物内の実装に照合する。この実装は修飾キーを含むTab入力を同じ `self.tab` 分岐で判定する。既定値の構成と実入力の検証は独立の証跡を要求する。

外部定義の照合は、取得した定義が空でなく、すべての識別子が採用済みの対応表と重複なく一致した場合に完了とする。呼び出し経路、実行、継承した未解決項目の検査は独立して継続する。

Markdown検索履歴の要件では、固定 `Workspace` 型と `search_workspace` の引数を照合し、要件原文が示す検索処理への補助データとして記録する。検索を起動する入力経路は引き続き別に検証する。

`source-closure inspect-source-candidates --input <input> --katana-repo <repo>` は、採取済みの同一実行と固定Gitの検証結果から、要件・分岐・アクション候補および未結合の根拠を標準出力に記録する。公開可否や実行結果は判定せず、公開用のファイルは生成しない。

`kle.source-candidate-inspection.v4` の `branch_relations.parents` は固定SDKで再検証した同一のsource・branch・T2・T3・構造候補・意味参照を指す。`unbound` の各行は `source_candidates.unbound_branches` の同じordinal・branch_idに対応する。profile・条件はその原行、枝と流入辺の指紋は判定行に保持する。

- `execution_required`: 出現箇所、proof、期待するoutcomeに基づく実行義務。実行成功ではない。
- `test_source_support_open`: 対象箇所のproofがあるテスト補助。要件の完了や本番分岐の除外を意味しない。
- `unresolved_no_reviewed_relation`: 証明済みの関係がないため未解決。profileが空でも実行不要にはしない。

既結合の `bound_commands` と `bound_handlers` は未結合行とは別にbranch_idで保持する。診断を正式な入力、実行証明、または別runのprofileの補完には使わない。

TabとShift+Tabの出典説明は、固定の入力欄、呼び出し、依存ソースの既定値を照合できた行だけを説明句として認識する。対象キーの動作は別途実行して確認する。

旧分岐の記録は、固定ファイルのSHA、シンボル、範囲、分岐の種類と条件、抜粋のSHAが一意に一致する場合、現在の分岐位置へ結び直す。旧記録と未解決理由を保持し、実行や到達性の確認が必要な状態を維持する。

旧版のアクション経路の未解決記録は、記録全体と固定ファイルのSHAが一対一で一致する場合に、現行の診断位置を示す。重複や変更のある記録を自動で結び付けず、すべての旧記録を保持する。

候補一覧は、要件、ソース、アクション経路、対象OSが一致する候補のうち、外側と内側のソース範囲も示す。候補は全件保持し、範囲の包含だけで挙動の一致や実行済みを判定しない。

タブグループの名前変更と色変更は、ポップアップの変更条件、アクション発行、対象グループの更新、保存呼び出しを別々に照合する。同じフレーム内で複数の操作が競合する場合の動作は、独立した実行証跡で確認する。

分割表示のスクロール同期は、固定ソースの既定値と上書きの解決、クリックによる反転、変更時のアクション発行、ホストの上書き設定まで照合する。有効化と無効化を診断に別記し、KLEからの実行確認は引き続き必要とする。

通常の文書入力では、固定ソースの `response.changed()` から `AppAction::UpdateBuffer` を生成し、文書の更新ハンドラーへ渡す3分岐を対応表に記録する。`inspect-reviewed-text-edit-mapping` は各分岐の固定ソースとアクションを照合して調査用の対応表を出力する。画像貼り付けの3候補は、固定ソースの優先条件と画像処理ハンドラーを照合して別欄に出力する。通常の文書入力の対応件数には加えず、候補全体にも残す。

固定eguiのソースから、入力処理 `events` のIME所有条件と、`ImeEvent` のPreedit・Commit・DeleteSurroundingを受ける分岐を記録する。空文字や改行の拒否分岐も個別のソース位置を保持する。実IMEの入力、文字の描画、計測、ヒット判定には同一実行の証跡を要求する。

Tab・Shift+Tabのソース照合では、固定 `TextEdit::multiline` が `EventFilter.tab` に `false` を設定する箇所と、`EventFilter::matches` がTabキーをそのフィールドで判定する箇所を記録する。フォーカス移動の実行結果は実入力の証跡で確認する。

要件原文の `EventFilter { tab: false }` 2参照を、固定配布物の `TextEdit::multiline` 内にある構築式に照合する。配布物の検証が欠ける場合は、この構築式を採用しない。

Tabキーの要件では、同じ要件行が示す固定の `text_edit.rs` から `egui::TextEdit::multiline(buffer)` の呼び出しも照合する。他の要件行にある同名の呼び出しは、この要件の証跡に流用しない。

収集用のKUC実行計画は、対応表全体を検証したうえでKUCが効果を保持する操作だけを計画する。ホスト効果を含む場合、公開用の最終結合はホスト側の実行証跡が不足していれば拒否する。
