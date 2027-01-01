# Functional Motion Host 作業計画

## R1: 独立実装の継続条件（2026-10-24）

人間の「検証待ちでも進められる実装を続ける」という指示とB1の実測結果を踏まえ、
「B1全件成功までB2を候補に留める」という作業順だけを更新する。B1の共通経路は
実コンパイル済みで、既知の失敗はidentity期待、selection continuation、native資格へ
分離できた。B2の入力・効果検査を追加することと、これらの修復は独立して進められる。

- [x] B1の全差分、型・正式AST、141件の失敗内訳、pending期待訂正後の個別成功をmainが回収した。
- [x] B2は全差分レビューと原本hash照合後にactualへ採用し、同じ実hostへの入力と文書効果を実測した。`boundary-integration-functional2-frame/PARENT-RESULT.md`で37件中35pass/2failを回収。これはB2全件受入の完了ではない。
- [ ] 同じsourceを検証中に編集しない。B1契約修復とB2採用は書込み・検証区間を分ける。
- [ ] B1の既知失敗、B2全case、B3媒体、B4三OS等の最終DoDは一切免除しない。

根拠のない「queryからTab一回でreplacementへ移る」は仕様に追加しない。
公開focus観測で実keyboard到達を測り、AX経路とTab経路の結果を混同しない。
非空置換・regex置換の実入力要件はそのまま保持する。R0/B1の未完了項目を完了へ変更せず、
この節より古い「全件成功まで候補のみ」という作業順の記述だけを本節で置き換える。

## 今回の状態

- [x] 受理済みP1監査と最新のfull editor/same-workspace/KUC所有条件を再確認した。
- [x] KUC 0.4.4の実公開locator/continuation/motion/writerシグネチャ、既存frame/dispatch/fenceを読んだ。Cargo実行なし。
- [x] 許可されたKDV Storybook構築・同host操作後のartifactパターンを限定読取りし、コピーしないviewer意味論をDESIGNへ分離した。
- [x] 指定directoryのDESIGN.mdと本tasks.mdへ設計・計画を固定した。
- [x] R0: mainが所有境界、既存closed-frame/forwarder API、実経路とscenario差替え、全case保持、上流依存の分離をレビューした。B1の限定実装を承認。P1全体の修復・入力/媒体・公開の完了ではない。

当初の設計作成段階では2文書だけを作成した。その後R0を経てB1の15 source pathを実装し、mainが全差分と原本・現物hashを確認した。実コンパイル・正式AST/fmtは通過。旧cutのStorybook141件は128pass/13failで、参照版に基づくpending期待訂正後の当該1件は実passした。B1全件・native CI資格の受入は未達のまま。R1に従ってB2の27pathをレビュー・hash照合後にactualへ採用し、実入力37件中35pass/2failを回収した。追加Markdown制御29件は別の現cutで全pass。B3の14pathも照合し、同closed-frameのPNG+manifest3組を実生成したが、CommitのMissingFinalSelectionで最終媒体は未達。同じhost契約の実施について新たな人間承認を要求しない。

## DoR / 不変条件

- 起点は現在の`release/v0.1.0` working tree。master編集、新worktree、stash作成、他chat調整、KDV/KUC/KRR編集はしない。既存差分を読み直し、勝手に上書き・巻き戻ししない。
- full editor、KUC全UI所有、source-leaf、全既存case、macOS/Windows/Linux、native IME/emoji/媒体の要件は不変。
- 物理一次情報: 本tasks、DESIGN、docsの承認済み境界、受理済みREVIEW。実装前・圧縮後は再読する。
- KUC #88/97/101/108と追加API制約は別の依存行に置く。runner配線は待たずに進めるが、依存caseをskip/ignore/成功へ変更しない。
- sourceの意味を保つ小batchに分ける。複数ファイル一括置換・削除は行わない。各batchはmain差分レビューと検査結果回収まで終えてから次へ進む。

## 書込み範囲（将来の実装）

repo rootは`/Users/hiroyuki_furuno/works/private/katana-language-editor`。以下は今turnの編集許可ではなく、main review後の計画範囲。

| Batch | 主な既存source | 限定追加候補 / 目的 |
| --- | --- | --- |
| B1 構築とframe共通化 | `tools/kle-storybook/src/main.rs`, `args.rs`, `host_types_runtime/constructors.rs`, `host_types_runtime.rs`, `window.rs`, `window/native.rs`, `app_update_fence.rs`, `host_runtime.rs`, `root_runtime.rs`, `root_runtime_frame.rs`。入口変更に追従する`tests.rs`, `tests_host_projection.rs`, `args_tests.rs`を含む。 | `src/functional_run.rs`（privateなrun envelope、既存host/fenceの保持のみ）、`src/functional_run_tests.rs`。新SDKではない。 |
| B2 実入力と実効果 | `tools/kle-storybook/src/search_motion_sequence.rs`, `search_motion_sequence_frame.rs`, `host_workspace/mod.rs`, `root_runtime/domain_error.rs`、B1入口 | `src/functional_input.rs`, `src/functional_run_tests/`。必要な場合だけ`tools/kle-storybook-host/src/workspace_owner/view.rs`と関連view type/testsをread-only検索観測に拡張。 |
| B3 媒体と診断の分離 | `tools/kle-storybook/src/search_motion_manifest.rs`, `search_motion_sequence.rs`, `host_types.rs`, `tests.rs`, `tests_host_projection.rs`, `args_tests.rs`, `Justfile` | 既存diagnostic sequenceの明示的module分離が必要なら最小移動。SDK/provenance実装へ広げない。 |
| B4 全case結合・検証記録 | 上記test modules、既存`window/lifecycle_tests/`、対応する既存OpenSpec tasks / docsの実装状態だけ | 既存要件ID・期待値・source-leaf母集団は変更しない。追加のscopeが必要ならmainが境界を確認する。 |

公開coreのアルゴリズム、`crates/katana-language-editor-egui`の公開API、Cargo.toml/Cargo.lock、KUC/KDV/KRR sourceは本P1修正で変更しない。既存閉frame APIで足りない契約を新APIがあることにして実装しない。未解決の公開API不足は失敗caseとhandoffへ分離する。

## R0 Main Design Review

- [x] R0.1 4経路の所有、同一workspace/owner/provider/rootの保持、frame update/dispatch、媒体分岐をDESIGNと実sourceで照合した。
- [x] R0.2 既存closed-frame/forwarderと公開locator制約を確認した。非空replacementはlocatorにないだけで不可能と断定せず、B2で公開AccessKit Focus/実keyboard経路も検証する。座標・caret注入へfallbackしない。
- [x] R0.3 B1後も全case/source-leaf/三OS/媒体/履歴互換を必須に保持し、不完全なfunctional runは失敗にする。constructor統一をP1修復完了にしない。
- [x] R0.4 未対応`[ ]`、対応済みfeedback`[/]`、通常完了`[x]`を分ける。B1のみ実装へ進む。B2以降はB1の実差分と検証をmainが回収してから継続する。

## B1: 最初の独立実装batch

目的: upstream通知を偽造せずに、同じ実FSworkspaceを構築し、同じapp更新・root/forwarderへ到達させる。**typing完成やmotion完全合格をこのbatchのDoDにしない。**

### B1 Source Checkpoint (2026-10-24)

最新の人間指示によりR0承認済みB1だけを実装した。冒頭のDESIGN ONLYは前段の記録であり、B2以降の実装許可・完了へ読み替えない。

- [x] 編集前のsource全体原本、SHA-256、既存test source IDを`tmp/acceptance/functional-motion-b1-source-01a16bd4-20261024/PREIMAGES.json`と`preimages/`へ保存した。
- [x] 対話/check/motionに同じ`--workspace-path`と既存実FS factoryを配線し、共通passへfence/poll/既存closed-frame/forwarderを接続した。functional内にscenario再構築は追加していない。
- [x] 旧component check/motion/smokeを明示diagnostic CLIへ残し、functional check/motionは未実装caseのためtyped Incompleteを返すようにした。既存診断testの期待値は変更していない。
- [x] 実TempDir/factory/同owner/no-op/queue/terminal failure/実scenario拒否の回帰sourceを追加した。実行済みではない。
- [x] 書込み対象Rustファイルのみの直接rustfmtとその`--check`、限定`git diff --check`はexit 0。Cargo経由の正式fmt/AST/types/test/nativeは実行していない。
- [ ] mainがcheckpointのpre/post差分と保持test IDを回収し、既存入口で型・AST・host/UI回帰を実行する。以下B1項目とDoDの検証完了チェックは、その実証まで付けない。

以下は元の検証込みB1項目。source実装済みと実行検証済みを区別する。

- [ ] B1.1 まず既存main/native/check/motionの分岐を実行経路testへ固定する。source文字列検索だけでなく、実TempDirを渡した各modeのfactory生成結果・owner/active path/初期本文を検査する。
- [ ] B1.2 同一workspace factoryへ既定pathと明示pathを集約する。既存`.kle-demo`設定復元/非上書き/異常診断を再利用し、メモリ`functional()`や`for_scenario`をfunctional runnerの代替にしない。
- [ ] B1.3 privateなfunctional入口を`WorkspaceLifecycle::provider()`で生成したprojectionに限定する。既存の実KUC scenario providerがfunctional入口に入る負例を拒否する。名前/labelの変更だけで通さない。
- [ ] B1.4 `AppUpdateFence`を共通run状態へ移し、window/headlessの両方でclaim-before-pollを使う。frame regression、同frame再入、poll失敗後の再入、queueを複数frameで排出する既存回帰を保持する。
- [ ] B1.5 `InjectedProjection`の内部共通passを既存`show_with_closed_frame`と既存`StorybookGenericRootForwarder`へ結ぶ。window/check/motionで別のevent解釈・host mutation・forwarderを作らない。診断とterminal failureも共通経路。
- [ ] B1.6 同じrun中にhostをscenarioへ置換する経路をfunctional runnerから除く。旧scenario処理は明示diagnostic経路へ隔離して残す。motion内の`activate_scenario`を単にrenameして残さない。
- [ ] B1.6a 入口変更で影響する既存default/scenario検査は、このbatch内で実態どおりcomponent diagnosticへ分類し直し、検査内容を保持する。functional CLIは独立してIncompleteを返す回帰を追加する。B3完了まで旧diagnosticの成功をfunctional gate成功として使わない。
- [ ] B1.7 app pollのfenceとKUC root per-pass dispatchの保証を分ける。discard/multipassの再確定回帰を追加し、未解決なら失敗を記録する。max_passes固定、serial補正、callback二回目の意味処理無視で緑にしない。
- [ ] B1.8 実FS設定・本文のstartup/再open/no-op、同一owner接続、queue poll、fixture拒否の検査を回収する。RawInputからのKUC通知以外のselection/caret入力を一切追加していないことをmainが差分確認する。

### B1 DoD

- [ ] 実workspace構築とapp frame更新の経路が共通で、所有が変わっていない。
- [ ] B1の独立回帰と静的検査が通り、実行ログ・対象source・exitを記録した。
- [ ] 未実装の機能caseがあるfunctional check/motionは、完了markerや成功を返さず不完全として失敗する。constructor統一だけでP1全体をdoneにしない。
- [ ] main reviewを終え、次に実行可能なB2を進める。上流待ちを理由に独立B2作業を止めない。

## B2: 実入力列と実FSownerの効果

- [ ] B2.1 KUC `begin_text_focus/begin_text_selection/begin_click`、`apply_to_raw_input_once/advance`で入力列を構築する。current locator callback/閉frameの寿命を守り、continuationはroot frame直後だけに使う。
- [ ] B2.2 既存command catalogの`bold`/`undo`/`redo`/`search`/`code_block`等とKUC action classを対応させる。scenario固有`kuc.rich.*`を実hostの別名として使わない。
- [ ] B2.3 実FSの`日x本x\n⭐️ / ☆\n`を通常bootstrapで開き、KUC focus -> 実Command+A -> Bold -> Undo -> Redoを実行する。本文、方向付きselection、revision、dirty、stackを独立期待値で照合する。diskと第二文書はSave前に不変であることも検査する。
- [ ] B2.4 実検索欄で`x`を入力してmatches=2、query入力による本文/revision不変、Next/Previous、default空replacementの実One/All、そのUndo/Redoを検査する。検索観測が必要ならhost app viewをread-onlyに最小拡張し、期待値を同じcore engineで生成しない。
- [ ] B2.5 実Save actionを同じ入力経路で呼び、同じworkspaceのdisk全文と保存後Undo/Redoのdirtyを照合する。既存保存失敗/no-write/外部変更拒否の期待値を維持する。
- [ ] B2.6 既存本物のscenario rootを使い、receiptが生成されてもownerの実本文/履歴が変わらない負例を失敗とする。test用Mock provider、fake receipt、core直接編集をE2E効果の代用にしない。
- [ ] B2.7 invalid query/read-only/stale/異root/continuation再使用/Change後通知欠落をtyped failureとして残す。合成SelectionChangedによるhost unit positiveをKUC #88実root合格へ昇格しない。
- [ ] B2.8 非空replacement入力とregex captureの実UI到達性を公開APIで検証する。0.4.4ではqueryのみlocator公開である点を保ち、Tab到達を未検証のまま仮定しない。未到達は当該case未達であり、空置換への置換による免除にしない。

### B2 DoD

- [ ] 存在するreceiptだけでなく、同じownerの実編集効果を照合できる。
- [ ] 失敗caseを除去・skip・集約件数へ埋没させていない。KUC88/97等の依存により未達なら、理由/再現入力/期待値/実際値を記録する。
- [ ] core/adapterへ汎用UI・caret補完・file I/Oを追加していない。main reviewを終えてB3へ進む。

## B3: 同一root媒体とdiagnosticsの分離

- [ ] B3.1 対話と同じroot表示のclosed frameを最終passから採取する。既存opaque root writer -> receipt sequence -> opaque variable-viewport motion writerを再利用する。encoder/SDK/schemaを新設しない。
- [ ] B3.2 writerが要求するexact`⭐️`/`☆`、IME preedit/commit(`入力`)、AccessKit、viewport変更、decoded GIF/MP4整合を実host入力列で満たす。不足すれば媒体生成/完成判定は失敗。scenario receiptを足して埋めない。
- [ ] B3.3 既存の全KUC scenario catalogue/順序/非idle/provenance検査を明示component-diagnosticsとして保持する。旧テスト削除や単なるassert弱化をせず、functional受入とは異なるnamespace/outputへ結ぶ。
- [ ] B3.4 `args.rs`のmotion既定frame数（現在はKUC plan最小値の2倍）をfunctional手順へ正しく結び直す。既存catalogueの検証は残し、functional側は完全なcase/stage集合から必要frame数を導出し、不足指定はrejectする。idle/paddingで欠落caseを隠さない。
- [ ] B3.5 `run_check`のmode無視を解消し、Interaction/Contractで要求する実入力・実効果を実行する。既存consumer artifact実行器は再実装せず、scenario媒体をfunctional成功へ合算しない。
- [ ] B3.6 既存完了markerは全機能case/実効果/媒体writer成功後のみ確定する。前runのmarker/receipt/output混用、I/O失敗後の成功、部分runのfull表示を負例で拒否する。既存writerのoccupied-output拒否を維持する。
- [ ] B3.7 `Justfile`は既存recipeの責務と診断/functional判定の分離に限定して配線する。媒体/source-leaf/三OSを証明する別harnessは改変しない。

## B4: 全case維持と上流依存の回収

- [ ] B4.1 現catalogueのResting/Selection/Find/Context/Readonly/ResizeScrollIme/NavigationInput/WorkspaceTabsと既存source-leafを、component diagnosticとfunctional実効果の対応表で照合する。同じ名前・件数だけで対応済みにしない。未対応行はfull release blocker。
- [ ] B4.2 既存の全authoring/context/dropdown、検索option/regex/nonempty replacement、clipboard/image/Format、診断/status、tab/group/navigation、preview/split等の期待値を維持する。今回runner変更で対象外になったことにしない。
- [ ] U88: 実KUC本文typing/IME後の最終selection通知、次入力、no-commit負例を回収する。実通知未達の間は全typing成功としない。
- [ ] U97: 確定frame観測/opaque UI snapshot、既存EditingTimelineの接続、時間grouping/idle、希望水平位置・affinity・復元後上下移動を回収する。transaction Undo成功とは別。
- [ ] U101: 公開tab/group semantic終端から既存ownerへの実UI結合を回収する。owner直接API回帰はこの代用ではない。
- [ ] U108: 既存長文/texture制限caseを本物のKUCで再実行する。行数縮小・pixel fallbackを禁止する。
- [ ] B4.3 macOS/Windows/Linux各profileの実native IME・正確な色emoji・input/measurement/hit test・execution/media同一run結合を既存工程で回収する。headless RawInputをOS IME完了とは呼ばない。
- [ ] B4.4 全既存品質gate/coverage/required caseを維持して実行する。missing/unavailableはfull release失敗でありMVP例外ではない。

## 検査コマンド（将来実行、今回は未実行）

cwdはrepo root。まず既存recipeを使う。現`Justfile`のrecipe本体を読んで選定した。各コマンドのstdout/stderr、exit、source/lock identityを既存の検査記録方式で回収する。固定sleep/timeout延長やMock E2Eは使わない。

### 各batchの局所検査

```sh
rtk proxy just fmt-check
rtk proxy just ast-lint
rtk proxy just lint
rtk proxy just storybook-interaction-check
rtk proxy just storybook-contract-check
```

`storybook-interaction-check`/`contract-check`は現在`cargo test -p kle-storybook --locked -- --test-threads=1`を実行する。新functional test moduleもこの既存対象に含め、独立suiteの実行漏れを作らない。host view変更batchでは既存workspace全体検査も必須。

### 実行入口の回帰

```sh
rtk proxy just storybook-window-smoke
rtk proxy cargo run --locked -p kle-storybook -- --interaction-check
rtk proxy just kuc-contract-check
rtk proxy just storybook-emoji-check
rtk proxy just storybook-motion-artifact-gate
```

既存window smokeは`--interactive --frames 2`のnative経路。CLI workspace path引数を追加した後、同じ実TempDirを対話/check/motionへ渡す結合testを既存`kle-storybook` test対象内で実施する（提案オプションを現在利用可能なAPIと混同しない）。motion outputはrun固有の新directory。診断用scenario suiteは残しつつ、functionalの失敗を診断成功で打ち消さない。

### 最終の既存gate

```sh
rtk proxy just unit-test
rtk proxy just coverage
rtk proxy just kuc-functional-release-check
rtk proxy just katana-locked-history-oracle-check
rtk proxy just check
rtk proxy just kle-release-parity-check
```

`unit-test`/coverageは既存native収集入口を維持する。`check`には既存参照oracleが含まれるため、実装段階でも当該sourceの読取り・実行許可と実環境を確認する。**今turnはKDVの参照sourceを読んだだけで、KDV/KRR processやcache操作はしない。** 三OS/source-leaf/mediaの正式実行は既存承認済み工程で行い、新しいSDK/provenance処理を作らない。現在コマンドが通るとは主張しない。

## 最終レビューと完了条件

- [ ] F1: mainが実差分・物理タスク・検査結果を読み直し、P0/P1を修正する。P2/P3は根拠付き採否、必要な場合だけユーザー判断へ分ける。
- [ ] F2: 同一workspace構築だけでなく、frame更新/dispatch、run中host非置換、実FSowner編集/検索置換/履歴、fixture/no-effect負例、同root媒体がすべて検証された場合のみP1修正完了とする。
- [ ] F3: 上流依存・case欠落・三OS/native/media未達が一つでも残ればfull release未達を維持する。P1配線の進展と全製品完成を分けて報告する。
- [ ] F4: commit/PR等を実施する場合は既存指示・skill・Draft review順序に従う。本設計作成だけでcommit/push/公開は実行しない。
