# Functional Storybook Host 統一設計

## 結論と固定条件

対話・check・motionを、既存の`WorkspaceLifecycle -> WorkspaceLeaseProvider -> InjectedProjection -> KLE egui adapter -> KUC retained root`へ統一する。host/providerはrun中に作り直さず、アプリ更新のfence、root表示、one-shot dispatch、実効果の検査を共通化する。媒体出力だけを既存opaque writerへの分岐にする。constructor名の変更だけではP1を閉じない。

今回は**DESIGN+PLAN ONLY**。書込みはこの`DESIGN.md`と同directoryの`tasks.md`のみ。source・Cargo・lock・既存仕様・hook台帳は変更しない。Cargo/build/nativeは実行していない。次はmain review、その後に実装する。同一host契約を実装するためのユーザー再承認は追加しない。

一次情報は[承認済み所有表](/Users/hiroyuki_furuno/works/private/katana-language-editor/docs/v0-1-0-functional-storybook-host-design.md:94)、[同一surface要件](/Users/hiroyuki_furuno/works/private/katana-language-editor/docs/v0-1-0-editor-requirements.md:50)、[受理済み監査](/Users/hiroyuki_furuno/works/private/katana-language-editor/tmp/acceptance/editor-boundary-callpath-audit-20261024/REVIEW.md)。対象は全editorのままであり、配線の先行batchをMVP例外・parity合格・公開許可にはしない。

- KUC: 全UI、font/emoji/IME、座標、grapheme caret、hit test、AccessKit、汎用入力継続とopaque描画媒体。
- UI-free KLE core: Markdown・検索/置換transaction・履歴・検証済み論理UTF-8 byte範囲。
- 独立host: 実FSworkspace、本文/revision/選択、core instance、保存とcommand wiring、read-only観測。
- adapter: opaque retain/synchronize/show/forward。launcher: 入力手順・run制御・媒体出力。launcher/adapterに第二の本文・検索・履歴storeを作らない。
- KDV参照は後述の限定読取りのみ。KDV/KRRの編集・実行・cache操作、他chat、新worktree/new agentは使わない。

## 現在の不整合

[main.rs](/Users/hiroyuki_furuno/works/private/katana-language-editor/tools/kle-storybook/src/main.rs:45)の対話は`window/native::create -> StorybookHost::functional_workspace`、check/motionは`StorybookHost::new -> for_scenario(WorkspaceTabs)`である。[motion途中](/Users/hiroyuki_furuno/works/private/katana-language-editor/tools/kle-storybook/src/search_motion_sequence.rs:54)にも`*host = StorybookHost::for_scenario(...)`がある。

[window更新](/Users/hiroyuki_furuno/works/private/katana-language-editor/tools/kle-storybook/src/window.rs:71)だけが`AppUpdateFence::claim -> begin_workspace_update`を実施し、[headless check](/Users/hiroyuki_furuno/works/private/katana-language-editor/tools/kle-storybook/src/host_runtime.rs:24)はmodeを使わずdefault入力の単frame表示である。現在の[forwarder](/Users/hiroyuki_furuno/works/private/katana-language-editor/tools/kle-storybook/src/root_dispatch_evidence.rs:116)は既に`transport.dispatch_once(self)`を呼び、KUC既定のopaque effect消費へ到達する。新dispatch engineは不要だが、receiptだけでは本文変更を証明できない。

## KDVから参照する既存パターン

限定して読んだのは`tools/kdv-storybook`のmain、window構築、headless/live artifact入口、render入口、viewer projectionとCanvas再exportである。KDVの全modeの同値性や完成状態を監査したものではない。

| 参照元 | 今回再利用する構造 | コピーしないもの |
| --- | --- | --- |
| [KDV main](/Users/hiroyuki_furuno/works/private/katana-document-viewer/tools/kdv-storybook/src/main.rs:115)と[StorybookWindow::new](/Users/hiroyuki_furuno/works/private/katana-document-viewer/tools/kdv-storybook/src/window.rs:109) | app-owned hostを構築してからmode別の実行入口へ渡す構造。KLEでは既存functional workspace factoryへ集約する。 | KDVのfixture選択、viewer検索・scroll・media/preview状態。 |
| [KDV live artifact](/Users/hiroyuki_furuno/works/private/katana-document-viewer/tools/kdv-storybook/src/window_loop.rs:112) | 同じhostに操作を適用し、状態変化を検査してから再描画・媒体化する順序。KLEではownerの実編集結果を照合する。 | KDVのdark toggle座標、pointer構築、描画selection、cache運用、待機loop。 |
| [KDV render入口](/Users/hiroyuki_furuno/works/private/katana-document-viewer/tools/kdv-storybook/src/window_render.rs:8)、[Canvas再export](/Users/hiroyuki_furuno/works/private/katana-document-viewer/tools/kdv-storybook/src/canvas.rs:1) | 表示・媒体で既存の共通描画境界を使う原則。KLEでは既存KUC full-rootとopaque writerをそのまま使う。 | KDV canvas/cache/overlay実装の移植。KLEにcanvasやrendererを追加しない。 |

KDVのviewer stateと、KLEの編集本文・方向付きbyte選択・revision・dirty・検索置換・Undo/Redoは異なる意味論である。KDVの色切替や表示成功をeditor入力成功へ読み替えない。「同じhostを操作して結果を描画する」構造の再利用であり、KDVコードや編集アルゴリズムのコピーではない。

## 公開KUC 0.4.4 APIの確認結果

以下は既存registry `/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.4`の実sourceを読んだ結果。`text_command_surface.rs`の再exportとactive module宣言を辿った。コンパイル実証・最新上流状態の確認ではない。未来のAPIを利用可能として扱わない。

### 実host入力へ採用するAPI

[locator.rs](/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.4/src/egui/text_command_surface/interaction_locator/locator.rs:107)、[click.rs](/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.4/src/egui/text_command_surface/interaction_locator/click.rs:79)、[continuations.rs](/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.4/src/egui/text_command_surface/interaction_locator/continuations.rs:11)で確認した実シグネチャ:

```rust
// KucInteractionSelector
pub fn new(action_identity: impl Into<String>, action_class: KucInteractionActionClass) -> Self;
// KucInteractionLocator
pub fn begin_click(&self, selector: KucInteractionSelector)
    -> Result<KucOpaqueClickContinuation, KucInteractionLocatorError>;
pub fn begin_text_focus(&self)
    -> Result<KucOpaqueTextSelectionContinuation, KucTextSelectionContinuationError>;
pub fn begin_text_selection(&self)
    -> Result<KucOpaqueTextSelectionContinuation, KucTextSelectionContinuationError>;
pub fn request(&self, selector: KucInteractionSelector)
    -> Result<KucOpaqueInteractionRequest, KucInteractionLocatorError>;
pub fn request_context_open(&self)
    -> Result<KucOpaqueInteractionRequest, KucInteractionLocatorError>;
pub fn queue_request(&self, request: KucOpaqueInteractionRequest, input: &mut egui::RawInput)
    -> Result<(), KucInteractionRequestError>;
// KucOpaqueClickContinuation
pub fn apply_to_raw_input_once(&mut self, input: &mut egui::RawInput)
    -> Result<(), KucOpaqueClickContinuationError>;
pub fn advance(self, locator: &KucInteractionLocator)
    -> Result<Option<Self>, KucOpaqueClickContinuationError>;
// KucOpaqueTextSelectionContinuation: 同じ2操作で、errorはKucTextSelectionContinuationError
```

clickはAim/Press/Release、本文focus/selectionはKUC所有の複数frame pointer traceである。`begin_text_focus`も単なるfocus setterではなくdragを含む。直後の選択値を勝手に予想せず、必要ならfocus成立後に実`egui::Event::Key(Command+A)`を送り、KUC通知から全選択を受ける。期待値のbyte計算は検査側のみで行い、入力caretへ注入しない。

継続はroot identityと**直後のroot frame serial**を検査する。Missing/Disabled/Hidden/Ambiguous/Duplicate、RootMismatch/Stale/FrameDiscontinuity/NotApplied等は失敗として残す。固定座標、nonce逆引き、AccessKit geometry再計算、内部stateの書換えへfallbackしない。`request`の一括press/releaseは公開されているが、通常clickはframeを分ける`begin_click`を優先する。

検索はhost所有の`search` commandをToolbar classでclickし、queryのTextInput targetをfocusして実`egui::Event::Text`を送る。KUCが発行するcontrol identityは`{state_id}:replace-one`/`replace-all`等であり、hostのstate IDと結び付け、見えていないtargetを列挙順や座標で推測しない。[control生成](/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.4/src/egui/command_chrome_search_controls.rs:203)

**制約:** [locator targets](/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.4/src/egui/text_command_surface/interaction_locator/targets.rs:117)は検索queryを公開するが、replacement入力はこの経路で公開されない。`begin_search_trace()`も固定のpreedit/commitとnext/previous/closeであり、任意query/replacementを渡すAPIではない。独立に検証できる空文字replacement（既定値）の実One/All操作を先に実装する。非空replacement、任意regex置換入力は未達caseとして保持し、Tabで到達できると未検証のまま約束しない。公開の実入力到達経路が確認できなければKUC契約の不足として切り分け、別途handoffする。今回sibling編集やIssue変更はしない。

### そのままfunctional motionへ使わないAPI

[scenario/part3.rs](/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.4/src/egui/text_command_surface/scenario/part3.rs:14):

```rust
// FullTextCommandSurfaceMotionPlan
pub fn issue(requested_frames: usize) -> Result<Self, FullTextCommandSurfaceMotionPlanError>;
pub fn minimum_frame_count() -> usize;
pub fn frames(&self) -> &[FullTextCommandSurfaceMotionFrame];
// FullTextCommandSurfaceMotionFrame
pub const fn scenario_id(&self) -> FullTextCommandSurfaceScenarioId;
pub fn apply_to(&self, input: &mut egui::RawInput,
    continuation: &mut Option<KucOpaqueMotionContinuation>)
    -> Result<(), FullTextCommandSurfaceMotionPlanError>;
pub fn capture_continuation(&self, locator: &KucInteractionLocator,
    continuation: &mut Option<KucOpaqueMotionContinuation>)
    -> Result<(), FullTextCommandSurfaceMotionPlanError>;
```

frameにはscenario identityがあり、dropdown traceは`kuc.rich.block-code`/`kuc.generic-language-00`を固定参照する。hostの`code_block`/`code_rust`等と同じではない。新しい実host入力列は、既存launcherのsequence実装内でhost commandとKUC locatorを結ぶ小さな手順列にする。KUC catalogueを編集・再実装せず、旧catalogue検査は別名の「KUC component diagnostics」として残す。run途中の`*host = for_scenario`は全面禁止。

### Frameと既存媒体API

[KLE public editor](/Users/hiroyuki_furuno/works/private/katana-language-editor/crates/katana-language-editor-egui/src/root_editor.rs:101)の既存`show_with_closed_frame<Forwarder>(&mut self, ui: &mut egui::Ui, forwarder: &mut Forwarder)`は、`EguiTextCommandSurfaceHostRootFrame`と`KucRootBindingReceipt`を返し、opaque転送は既に一度実施する。launcher内部の`InjectedProjection`でこれを使う。公開KLE/KUC APIは増やさない。

[OpaqueRootArtifactReceiptWriter](/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.4/src/egui/opaque_motion_receipt.rs:77)、[sequence](/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.4/src/egui/opaque_motion_receipt.rs:104)、[motion writer](/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.4/src/egui/motion_artifact_writer/variable_viewport.rs:41):

```rust
pub fn write(&self, frame: &EguiTextCommandSurfaceHostRootFrame,
    output_dir: &std::path::Path, stage_id: &str)
    -> Result<OpaqueRootArtifactReceipt, OpaqueRootArtifactReceiptError>;
pub fn push(&mut self, stage_id: &str, receipt: OpaqueRootArtifactReceipt)
    -> Result<(), OpaqueMotionReceiptSequenceError>;
pub fn write_opaque_variable_viewport(&self, sequence: &OpaqueMotionReceiptSequence,
    output_dir: &std::path::Path)
    -> Result<VariableViewportMotionArtifact, VariableViewportMotionArtifactError>;
```

既存root receipt、PNG、GIF/MP4とmanifest/decoded-frame検証を再利用する。writerはexact VS16 star/color/hit testとIME preedit/commit、同frameの実AccessKit値を要求する。特に[既存semantic抽出](/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.4/src/egui/opaque_motion_receipt/semantic.rs:6)はcommit`入力`を検査する。実workspaceでその入力を実行して満たすのであり、scenario receiptの混入、synthetic receipt、writerの検査緩和はしない。配線batchの短いtraceでwriterが失敗するのは当然で、失敗を消す代替encoderを作らない。

## 統一後の構築とframe契約

### 構築

1. productionの対話/check/motionは同じworkspace path引数を共通factoryへ渡す。既定は既存`target/kle-storybook-workspace`。受入runは実TempDir内のworkspaceを同factoryへ渡す。seed・設定復元・active文書読取り・coordinator構築は既存`WorkspaceLifecycle::demo`へ任せる。
2. `assemble_workspace`の`workspace.provider()`からのみfunctional projectionを構築する。scenario providerと任意のBox projectionをfunctional入口へ渡せないよう、launcher内部のprivateなfunctional/diagnostic種別をconstructorで確定する。marker文字列や`workspace.is_some()`だけを合格根拠にしない。
3. workspace ownerとproviderが参照するRcは同じ。run中はそのhost、owner、projection、egui Context、AppUpdateFenceを保持する。mode変更・stage変更・媒体保存のために再構築しない。独立caseのfixture再準備は別runとして明示し、1本のmotionに別sessionを偽装しない。
4. CLIのworkspace path指定は既存argsへ限定追加する（現APIに存在するとは扱わない）。対話/check/motionで同じ規則。テストは実FS準備を行い、ユーザー既定workspaceの本文・設定を上書きしない。既存clipboard構成は変えず、clipboard非使用caseにMockを持ち込まない。

### 共通frame順序

`RawInput/native input -> AppUpdateFence::claim(cumulative_frame_nr) -> begin_workspace_update -> InjectedProjection -> editor.show_with_closed_frame -> StorybookGenericRootForwarder::dispatch_once -> host effect -> owner観測 -> 最終passの媒体出力`

- fenceをwindow専用状態から共通run状態へ移す。claimはpollより先に確定し、失敗しても同frame再pollしない。headlessも同じ`CentralPanel`/viewport構成、同じpoll/診断/Fault処理を通す。フレーム番号を独自counterで捏造しない。
- 描画と転送は各KUC root frameにつき一度。既存forwarderを再利用し、semantic eventsをlauncherで再dispatchしない。`Applied`通知だけでも編集成功としない。
- `AppUpdateFence`が保証するのはアプリpollであり、KUC入力・履歴・外部I/Oのmultipass確定保証ではない。root show/dispatchとapp pollを同じものとして二重防止したことにしない。
- headlessは`Context::run_ui`の最終結果に含まれるclosed frameだけを既存writerへ渡す。nativeは同じ共通passを描き、既存windowの終端・エラー所有を維持する。texture deltaの破棄はheadlessのみ。未確定passのreceiptで最終媒体/合格markerを作らない。
- **重要なAPI制約:** `show_with_closed_frame`は返る前にforward済みで、effectを最終passまで任意延期する公開APIではない。継続入力の`advance`はserial+1を要求する。discard/multipassでこの条件を満たせない、又は効果が二重確定する場合はcase失敗にする。serial補正、discard無効化、max_passes=1固定によるgate回避、二度目の意味処理省略は採らない。KUC #97の確定frame契約との結合が必要な部分は上流依存として残す。最終frame保存だけでeffectの二重実行も解決したとは言わない。
- one-shot closureの失敗、OwnerDropped/BindingChanged/OldProjection、I/O拒否は既存typed診断へ流す。終了codeと完了markerは同じ判定を使い、後続idle成功で失敗を消さない。

## 実効果の受入

既存`WorkspaceAppOwner::view().active`の`ActiveDocumentView::Text { path, state }`で本文・byte選択・revision・dirty・undo/redoを観測できる。検索状態は現在このviewにないため、必要なら**非公開host packageのread-only app view**を最小拡張する。query/options/result ranges/active index/errorを返し、操作method・mutable State・KUC座標は公開しない。launcherには継続的なraw文書storeを作らず、host所有の検証関数へ期待値を渡し、合否と既存診断を受ける。テストだけの都合でcore動作は変えない。

- FS準備: 実`document.md`に`日x本x\n⭐️ / ☆\n`と、分離確認用の第二文書を置く。通常bootstrapで読み込む。ファイル作成は入力fixtureの準備であって、操作後の文書state注入ではない。
- 上流待ちに依存しない配線case: 同じfactoryのowner/active path/初期本文、queued openの一frame一回poll、選択のみのKUC通知、no-op frame、fixture provider拒否、terminal error保持。これだけでfunctional check全体を成功にしない。
- 編集case: KUC focus trace -> 実Command+A -> floating `bold` -> `**日x本x\n⭐️ / ☆\n**` -> Undo -> 原文 -> Redo。独立した期待文字列・byte端点・revision遷移・stack状態を照合し、別文書とdiskはSave前に不変とする。KUC通知が不足したらfailであり、選択を手渡しして通さない。
- 検索case: Toolbar `search`、query targetのfocus、実Text(`x`)。本文/revisionは不変、matchesは2、Next/Previousはactiveとscroll requestの実結果を照合。既定replacement空文字のOneで`日本x\n⭐️ / ☆\n`、Allで`日本\n⭐️ / ☆\n`を別の明示runで検証する。各操作のUndo/Redo、選択保持、実Save後のdisk値まで照合する。期待値を同じSearchEngineで生成しない。
- 非空replacement入力、regex capture、read-only、invalid query、逆向き選択、no-match/no-op、長文、全authoring/context/dropdown、tab/group/navigation/preview等の既存caseは省略不可。最初のcase集合が通っても、未接続caseはfull release blockerのまま。
- 通常typing/IMEは`egui::Event::Text/Ime`だけを実rootへ送る。positiveテスト用の`TextSurfaceEvent::SelectionChanged`、`TextAreaEvent::Change`、core直接編集、host snapshot書換えはE2Eの入力にしない。KUC #88の入力後最終selectionを確認するまで全typing成功としない。

### 必須負例

| 負例 | 合格条件（負例を正しく拒否） |
| --- | --- |
| 既存の本物のKUC scenario providerをfunctional入口へ渡す | functional構築/起動が拒否され、component diagnosticsとしてしか実行できない。fake providerのMockを作らない。 |
| 実scenario rootのreceiptは出るがworkspace本文・履歴は変わらない | 同じ実FSownerとの期待差分不一致によりfunctional case失敗。receipt/hash/event数では救済しない。 |
| stale root/lease、継続の再利用、異root、serial不連続 | 公開typed errorを伝播し、hostを差し替えず、完成markerなし。 |
| Change後の最終selectionが実KUCから届かない | `MissingFinalSelection`とstate/disk no-commitを確認。期待caretを据置きへ変更して緑にしない。 |
| discard/multipassで同じ入力/Saveが複数確定する | 当該回帰は失敗。fence成功や最後のreceiptだけで一回実行と認定しない。 |
| 前runの媒体/receipt、case不足、writerのIME/emoji証拠不足 | 不完全runとして失敗。診断媒体は保存可だがfunctional/full-release完了markerは作らない。 |

## 上流依存と独立作業

Issueの現在のOPEN/CLOSEDはネット確認していない。以下はユーザーが維持した未解決契約・ローカル仕様に基づく分離で、上流修正済み/公開済みとは主張しない。

| 契約 | 依存する完了条件 | 待たずに実装できるもの |
| --- | --- | --- |
| KUC #88 | 実root本文typing/IME後の最終selection通知と継続入力。 | workspace factory統一、app poll/fence、既存dispatch共通化、通知欠落時の失敗保持、検索query/空置換の実経路調査。 |
| KUC #97 | opaque UI selection snapshot捕捉/復元、確定frame観測、時間timelineと希望水平位置/affinityを含むUndo互換。 | 既存transaction履歴を呼ぶrunner、view観測、時間履歴とは別のtransaction Undo回帰。 |
| KUC #101 | full-root tab/group proposalの公開semantic終端から既存ownerへ接続した実UI操作。 | 通常FSbootstrapとactive host接続、既存owner queueのframe更新。直接owner API呼出しは配線testでありtab UI合格ではない。 |
| KUC #108 | 既存長文/texture上限caseを本物のKUCで通す。 | 小文書でのrunner配線・error伝播・失敗marker防止。長文の行数・期待値は下げない。 |

任意replacement欄のlocator到達性とcontinuation/multipassは今回確認した追加の公開API制約であり、根拠なく特定Issueへ吸収したことにしない。独立実装を止めず、該当受入caseだけ未達として追跡する。

## 変更予定と完了の分離

具体的なfile/batch/commandは`tasks.md`を一次作業台帳にする。公開SDK・core編集意味論・Cargo・KUC/KDV sourceはP1配線修正の書込み対象外。追加はlauncher内の小さなrun/input/test moduleと、必要最小限のhost read-only viewに限定する。

P1配線修正の完了には同一factoryだけでなく、同じframe更新/dispatch、motion中のhost非置換、実FSownerの編集効果照合、fixture/no-effect負例、main reviewが必要。full releaseにはさらに既存全case/source-leaf/三OS/native IME/正確なemoji/media・全品質gateが必要。差分実装が先にmerge可能でも、欠落caseの免除や全typing/公開可の宣言はしない。
