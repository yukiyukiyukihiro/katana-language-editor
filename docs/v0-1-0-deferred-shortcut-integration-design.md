# ショートカット配送と確定frameの接続

## 確認済みの欠落

registry KUC 0.6.0にglobal action投影とroot経由の確定後配送がある一方、
KLEのLeaseFactoryはglobal actionを登録せず、adapterは描画中に通常配送する。
primary+F回帰は最初の検索表示前で失敗し、二度目のCloseには到達していない。
KUC #136のforced-discard入力消失と、このKLEの未接続を混同しない。

固定KatanA `4f6a6287c650a38633c7baeb544a92e739c68567` ではprimary+Fが
ToggleDocSearch、primary+SがSaveDocumentに対応する。検索開始はfocus要求と結果更新、
終了は一致結果の消去、Saveはactive文書のdirty判定と保存失敗通知を伴う。
この意味処理は既存KLE処理を再利用し、キーの独自監視では再実装しない。

KUCのglobal action投影は現状、可視menuの追加を必須にする。空labelでも最低28pxの
triggerが残る。余分なtoolbar、透明描画、空labelで隠す回避はしない。
shortcut-onlyの公開契約はKUC #138に分離し、公開版の採用まで通常画面へ追加menuを導入しない。
KUC 0.6.1は空グループ名と検索表示設定を提供するが、このshortcut-only契約は提供しない。

## 所有境界

- KUC: key/modifier/focus/IME判定、menu/widget、実root、pass確定、nonceと配送認可。
- egui adapter: 同じKUC rootでの描画と確定後転送をつなぐだけ。KLE固有commandを解釈しない。
- launcher: egui依存を持つ既存のcomposition境界。KUCの投影とopaque targetを組み立てる。
- private host: scoped targetからFind/Save意図へ対応付け、実State・検索・IO・journalを扱う。
- KLE core: 再利用可能な編集意味処理。汎用UI部品やraw入力parserを追加しない。

private hostへeguiの通常依存を追加しない。KUC内部参照、入力再生成、nonce/receiptの偽造、
既存の同期show APIの破壊的変更、generic UIのKLE側実装は禁止する。

## 実装単位A1: 未配送frameの封印

既存APIを維持した追加のopt-in入口をegui adapterに設ける。
入力を伴わない明示的なlease同期を追加し、callerがContext前にproviderの投影を準備できるようにする。
同期済みの同じKUC rootをprovider再呼出しなしで描画し、未配送の非Clone所有者を返す。
任意のKUC frameを受け取る公開constructor、frame差替え、receipt setterを提供しない。
所有者はegui::Uiを保持せず、Context全体の終了後まで移動できる。

配送入口は所有者を消費し、元のretained rootの公開
`forward_global_events_once` と既存forwarderを使用する。
成功した実KUC receiptだけから既存binding receiptを作る。
UI state、キー処理、domain action、Context完了の任意boolをadapterへ追加しない。
この所有者は未配送であることだけを表し、Context終了の証明ではない。
KUC 0.6はglobal eventを含むframeだけに確定監視を行い、通常frameは描画中にも配送できる。
従ってcallerは実Context終了後に配送するという呼出契約を守る必要があり、adapter単体が
通常frameの早期配送を拒否するとは主張しない。これは#137の入力消失とは別の呼出順序である。

別root、より新しいframe、失効した同期、global破棄pass、二重消費、root破棄を回帰する。
KUCが拒否する根拠とadapterの所有権を区別し、追加の認可状態が必要なら事前に設計へ追記する。
既存guardを迂回して成功させず、public APIの不足があれば未解決として保持する。
所有者を破棄した経路は配送しない。失敗後に同じ所有者を再利用できない。
globalを含むframeの確定前拒否は実KUCの既存guardで検証する。
通常frameのContext終了前不変は単位A2の実行順序で検証し、KUCに存在しないguardを追加しない。

この単位はRootBindingだけに閉じず、既存providerとEguiTextCommandSurfaceEditorから到達可能にする。
既存の描画中配送、before-input観測、artifact、selection/dialog APIは互換維持する。
通常画面・observed historyの既定経路はこの単位だけでは切り替えない。

## 実装単位A2: 実行順序の所有者

Contextを実行するlauncherが描画と配送を二段階にする。
既存`prepare_functional_pass`は描画中にopenのpollと保留tab操作を適用するため、この経路は再利用しない。
新しいprivate経路ではframe fenceを先にclaimし、既存の`begin_workspace_update`と
`advance_ui_pass`、明示lease同期をrun_ui開始前に一回だけ行う。失敗時は同frameで再試行しない。
準備後を描画前baselineとし、Context中に文書・選択・履歴・検索・workspace・notice・journal・
実fileが変わらないことを検証する。保留操作ありのケースも含め、保証を入力配送由来だけに狭めない。
媒体の既存before/afterは、準備による変化を失わないwhole-frame記録として準備前から取得する。
これを配送だけの因果証明には使わず、Context中不変のbaselineは準備後の実pass開始で別に取得する。
headless経路は実`Context::run_ui`中に各passの未配送frameと型付き結果を保持する。
各passは同期済みrootを描画するだけにし、provider同期やworkspace更新を繰り返さない。
全pass数と失敗を検査し、実run_uiが戻った後にだけ最後のframeを一回配送する。
先行passの失敗を最後の成功で上書きせず、破棄されたframeを再送しない。
外部callbackにはpending frameやforwarderを渡さず、完了bool/tokenを受け取らない。
RawInputはlauncherが既存どおり所有し、adapterへ新たな入力parserやContext loopを入れない。
既存の配送済みclosed-frame callbackは使用しない。StorybookProjectionとWorkspaceProjectionを通る
追加のprivate二段階経路を設け、実配送後にreceipt・dispatch evidence・診断を回収する。
既存のmedia/history/native経路はこれによって検証済みにはならない。
実Contextを所有する既存`input_observed_frame`からこの追加入口を使う。
媒体にも同じ最終frameと実配送receiptを渡すが、配送しないdiscard passのreceiptは生成しない。
既存forwarding V2の一件以上・重複拒否・最終record一致の検査は変更しない。
この接続を根拠に媒体・三OS・nativeの受入を省略することはない。

通常Textとglobal actionの双方で、run_ui内ではsource/IOが不変で、戻った後に一回だけ
適用されることを実Context/実KUC/実hostで検証する。正しい呼出順序を保証するのはこの所有者であり、
A1の所有権だけをlogical frame完了証明と呼ばない。#136/#137の入力消失を成功には読み替えない。

nativeはeframe 0.36.2の`App::ui`の中でContextを入れ子実行してはならない。
同版にはpost_rendering hookがないため、実`App::logic`とlogical frame番号の関係、
次のworkspace更新より前の配送、hidden/終了時flushを先に確認してから別に接続する。
独自end-pass pluginやKUCのSelectionCommit複製、任意の完了通知で代用しない。
headlessの成功をnative/media/通常履歴の完成には数えない。

### nativeの追加実装単位

公開eframe 0.36.2の`native/epi_integration.rs`は各passの`run_ui` callback内で
`App::logic`、`App::ui`を順に呼ぶ。従ってlogic自体をContext外のhookと呼ばない。
egui 0.36.2は`ContextImpl::end_pass`でroot viewportの`cumulative_pass_nr`を一回進め、
最終passの終了後にだけ`cumulative_frame_nr`を進める。設定上のmax_passesは完了証明に使わない。

nativeは実root Context、描画時frame番号、開始pass累積値、各pass indexと結果を保持する。
同frame内の再passでは再準備・配送をせず、結果を順序付きで蓄積する。
次のlogicの先頭でframe進行と実pass累積差分を照合し、全結果を検査して最後だけ配送する。
新しいworkspace更新・lease同期・root描画より必ず先に行い、先行失敗を最後の成功で隠さない。
最初のroot描画より前に準備を一回だけ行う。headlessのContext外準備とは別のnative境界であり、
nativeについてContext開始前不変を保証したと主張しない。準備後から描画終了までは副作用を配送しない。

hiddenの`run_logic`はpass/frameを進めない。直前のvisible frameが実際に完了している場合だけ
配送し、hidden tickを新たな完了証明や準備の契機にしない。新しいUI frameがなければrootを同期しない。
終了時は保持した同じContextの実frame進行・pass差分を再確認して最後の結果をflushする。
進行不明・regression・pass欠落/重複・別Context/root viewport・未回収エラーは配送せず、
既存の終了エラーslotへ元cause付きで残す。終了hookで失敗を捨てない。
このcoordinatorはprivate launcherの呼出順序だけを所有し、KUCのcommit/plugin/入力解釈を複製しない。

後続logicの起動は入力の有無から推測せず、private hostの実配送準備で通知する。
provider単位の共有activityは準備時に一回resetし、再passではOR保持する。host routerが
実際に`Some(opaque effect)`を用意した場合、GlobalActionの実class件数、source-addressの
実submission件数、tab proposalとinline rename開始の両callback入口で通知する。
この通知はwakeup用途だけで、配送認可・revision・nonce・一回性の代用にはしない。
古いleaseからの通知は最大一回の余分な起動にしか使えず、古い操作を復活させない。

launcherはactivityあり又は描画失敗時にだけdrainのrepaintを要求する。
全class件数を一律に起動条件にすると`FocusRetained`等の観測だけでもloopするため採用しない。
空・observer-onlyの最後の描画packetは中立recordとして一件保持できるが、未反映の編集・
操作・通知エラーを残すこととは区別する。次入力又は終了時には同じguardで処理する。
原本の意味操作をidle移行前に一回反映する条件と、終了flushの条件は緩めない。
FocusedEditableからの時間履歴とcoreの観測wake時刻は別の未完接続であり、ここで完成扱いしない。

hostの公開接続は`WorkspaceLeaseProvider::reset_prepared_activity()`と
`prepared_activity() -> bool`とし、UI型・event再生成・Context終了tokenは持たせない。
汎用UIと描画時のキー解釈は引き続きKUCが所有する。

### 失敗frameの診断境界

pass集約の失敗でeffect記録の回収より先に戻ってはならない。
集約失敗を`AppDomainError::RootPasses(Box<PassFailure<AppDomainError>>)`として所有し、
成功時だけ未配送frameをforwardする。その後は両経路で一回だけeffect記録をdrainし、
既存diagnosticsの`complete`を通す。headlessもnativeも実際の`StorybookRootError`を保持する。
エラーの共有には既存terminalのArcを使い、非SendなRcをlifecycle errorへ追加しない。

元passエラーをprimary、同frameのhost記録をboundary、書込・flushの追加故障をsecondaryとして
既存モデルに残す。全失敗indexと元型を検査する読取accessorは集約結果だけに追加し、
成功frameは再配送しない。次入力の準備・pending openより前に既存terminalを再検出する。
hostのKnownFailure/Fatal分類をこの修正で変更しない。clock/Context不正のcoordinator拒否は
別の型付き障害であり、このpass失敗修復だけで全拒否経路を検証済みとは主張しない。

検証では実Contextの再pass、通常Text、global guard、連続frame、hidden相当run_logic、終了flush、
保留workspace操作、先行失敗、frame制限と既存lifecycle回帰を使う。実OSのeframe起動・媒体は
これらと別に回収し、headlessの手動hook呼出しを三OS nativeの成功に読み替えない。

## 実装単位B: 意図と文書effectの順序

固定原本の`shell_ui/shell_ui_update.rs:49-84`は、`handle_shortcuts`、`take_action`、
`process_action`をpanel描画より先に実行する。`shell_ui/mod.rs:107-114`の順序は
`poll_and_prepare`の後に`show_main_panels`である。`app/document.rs:156`のSaveは、
その時点でactiveかつdirtyの文書だけを保存し、保存失敗をstatusへ記録して戻る。
従って同frameの新しいTextより先にSaveを処理し、無変更なら書き込まない。
以前の「globalを予約しText/opaque成功後に保存する」という案は、原本と逆順なので不採用とする。

KUC transportの配送順GlobalAction、Text、他の子event、opaque effectはこの順序と整合する。
実Context終了を確認した後のglobal callbackで、元文書・scope・revision・nonce・owner借用を
検証し、既存のtyped意味処理とtransactionへつなぐ。キーの独自監視は追加しない。
既存`SearchEventHandler::toggle`とStateの保存準備・共通commit/外部IOを再利用し、
toolbarの文字列command又は架空のKUC UI eventへ変換する迂回をしない。
global Saveでdoc revisionを進めず、後続Textが同じ元projectionを通常認可できることを検証する。
保存失敗は原本どおり通知後に後続Textを処理できる既知失敗として扱い、内部障害は隠さない。

別文書、遅着、未知target、borrow競合では意味操作を実行しない。後続のText失敗を理由に、
原本では既に実行されたSaveを未実行へ読み替えない。副作用の順序は実fileの内容と
同frameのdirty/revision/selection/historyで検証する。KUC #132/#137の同batch履歴・
入力保持とfocused idleの問題は別のまま維持し、default/native/media finalizerを部分完成で有効化しない。
複数shortcut候補を同frameで検出した場合は、原本のcommand inventory優先順・先勝ちも照合し、
全通知を無条件に実行する経路を作らない。KUC138の公開版を採用するまで余分なmenuを付けない。

### B1: 登録から独立したtyped意味操作

private hostの`WorkspaceGlobalOperation::{Save, ToggleDocSearch}`と、
`WorkspaceLeaseProvider::prepare_global_operation(operation)`を先に実装する。
戻り値は既存KUCの一回消費型opaque effectであり、新たなnonceやUI eventを生成しない。
これはhost所有の意味操作APIであって、KUCからの入力起源を証明するものではない。
後続のglobal target登録は、真正KUCの認可後にだけこのeffectを消費する。
capture時にはIO、文書変更、検索変更、wakeup通知を実行しない。候補を用意しただけで
activityを立てるとidle loopになるため、実global通知と候補の存在を区別する。

`BatchOptions`のtyped operationを使い、空のdomain batchと既存guarded transaction、
候補state、workspace search session、journal、外部IO commitを共用する。
既存UI batchの構造体リテラルと通常操作の意味は維持し、文字列commandへは変換しない。
Saveは先行する独立commitであり、後続Textの失敗でも完了済みのIOを取り消さない。
無変更なら保存先・read-only判定より前にno-opとし、dirty virtualはIOせず保存済みrevisionを記録する。
dirty fileについては原本のSave自体がread-onlyを除外しない点を保持する。
通常編集のread-only保護と既存toolbarの契約は変更せず、共通の低水準保存準備・flushだけを再利用する。

保存失敗通知は同じ投影revisionの後続Text成功で消さない。providerが共有する保護値を
投影revisionへ束縛し、別lease・失効scope・次frameへ無条件に持ち越さない。
失敗は既存`OperationRejected`、内部障害は`Fault`として記録し、意味操作を保存先失敗だけで
全面中断する新driverを作らない。借用・binding・projection・編集revisionの検査はIO前に行う。

Findのavailabilityは原本のactive有無とWelcome/Guide/ChangeLog prefixだけに基づく。
未対応のunloaded又はhostなしactiveは、元から無効だったことにせず型付き不足として残す。
B1のloaded文書の意味操作が完成しても、それらの状態、候補先勝ち、query focus、公開KUCの
実登録・同root全channelの統合受入は別の未完タスクであり、v0.1.0の完了にはしない。

## 閉じたタブの復元

固定 KatanA の `state/command_inventory/file_commands.rs` にある
`file.restore_closed` は、閉じた履歴があれば active 文書がなくても
`primary+Shift+T` を受理する。最後のグループを閉じた場合も同じ条件であり、
Find/Save 用の文書単位の認可に載せない。
固定 KatanA の `app/action/process_group_lifecycle.rs` は raw タブ順で履歴へ積み、
`app/action/process_tabs.rs` は末尾を一件ずつ消費する。KLE は workspace の既存復元処理を
再利用する。グループ自体は復元せず、ファイルを再読込し、選択・履歴の消費・永続化を検査する。
文書ゼロの状態でのホスト復元が通っても、公開 KUC によるキー配送の代替にはしない。

## 検証と公開条件

1. 実Context・公開KUC root・本物のtransportを使い、A1の一回配送と各拒否経路、A2の
   Context終了前不変・終了後target一件を分けて検証する。偽frame/receiptは使わない。
2. 非Clone所有者の二回消費・任意構築をcompile-failで拒否し、従来のAPI正例も保持する。
3. Find開始・再押下Close・query focus、実file保存、同frame Text/Save、保存失敗、
   文書切替、borrow競合、stale、discard、再配送を実入力・実fileで検証する。
4. AST、厳格Clippy、既存doctest、全runtime/原本比較/native/media/公開gateを維持する。
   shortcut-onlyのKUC修正版は公開registryから採用し、path/git依存を残さない。

447のapp inventoryは444件、448-460の13cutは416件回収404成功12失敗。
461の編集統合28件はKRR優先停止で未回収であり、途中行を成功へ数えない。
この記録は修正前のcohortである。単位Aの実装・試験だけを完全互換・公開成功とは扱わない。
