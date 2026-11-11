## ADDED Requirements

### Requirement: Text文書registryは既存bufferと編集履歴を保持しなければならない

The independent nonpublished host MUST retain already loaded text document
hosts by raw PathBuf identity and preserve their state when reactivated.
詳細は`docs/v0-1-0-workspace-result-navigation-design.md`の第一実装単位に従う。

#### Scenario: 既存loaded textをdisk再読取なしでactivateする

- **WHEN** raw PathBufが既存recordに一致する
- **THEN** 同じRc-backed hostをactivateし、未保存text/selection/revision/dirty/undo/redo/read_onlyを保持する
- **AND** disk変更・削除又は新しいread_only引数で既存stateを置換しない

#### Scenario: 新規read失敗とfilename exists gateを区別する

- **WHEN** 新規textを選択するかfilename resultの選択を試みる
- **THEN** 読取成功後だけ挿入順でhostを追加し、失敗は元のtyped HostErrorで既存registryを変更しない
- **AND** filenameのexists=falseはMissing/actionなしとし、generic activationの既存deleted path reuseと区別する
- **AND** raw registry keyと既存storageのcanonical保存先を混同しない
- **AND** このtext単位の成功をbinary/viewer/close/tab UI/modal/view-mode/scroll/実入力の完了にしない

### Requirement: 文書pinと最近閉じた文書のmetadataは独立hostが保持しなければならない

The independent nonpublished host MUST preserve the fixed pin ordering and
bounded recently-closed document metadata without implementing generic UI.
詳細は`docs/v0-1-0-document-tab-metadata-design.md`に従う。

#### Scenario: Pin toggleは安定順とactive raw pathを保持する

- **WHEN** loaded textの有効indexのpinをtoggleする
- **THEN** pinを反転しpin群を先頭へ安定sortし、旧active raw pathと同じRc hostを保持する
- **AND** 編集状態とdisk bytes、最近閉じたqueueを変更しない
- **AND** invalid indexや既存再activationはpinとqueueを変更しない

#### Scenario: Force closeは削除時のraw pathとpinを重複を残して記録する

- **WHEN** 明示force closeが有効recordを削除する
- **THEN** 固定active index規則を維持し、削除時のraw pathとpinをqueue末尾へ追加する
- **AND** 最大10件で先頭を除き、同じpathの重複を統合しない
- **AND** oldest順列挙、newest pop、clearを区別し、invalid closeはmetadataも不変である
- **AND** popだけでロード、pin復元、保存、UI又はrestore workflowの完了を主張しない

### Requirement: 閉じたtextの復元は固定したpopとpin代入の順序を保持しなければならない

The independent nonpublished host MUST restore closed text through its existing
registry without duplicating editing, storage or generic UI behavior.
詳細は`docs/v0-1-0-document-restore-text-design.md`に従う。

#### Scenario: 復元は一件だけを先にpopし失敗時も戻さない

- **WHEN** queueが非空でrestoreする
- **THEN** newest一件だけをpopし、activate_textのOpened/Reused又は元のtyped failureを返す
- **AND** 失敗時は旧loaded stateを保持し、消費済みentryを戻したり同呼出しで次へ再試行しない
- **AND** wrapperはattempted raw path、sourceは既存の内部I/O pathと実エラーを保持する

#### Scenario: 復元は既存Path同値とpin代入と安定順を維持する

- **WHEN** 同じPath equalityの文書が既にloadedである
- **THEN** 現在のRcと編集状態とraw綴りを保持し、保存されていたpinだけを代入する
- **AND** pin先頭へ安定sortし、その時点のactive pathを維持する
- **AND** 新規loadだけはread_only引数を適用し、dirty bufferや旧historyをqueueから復元しない
- **AND** このtext単位を外側保存、preview、scroll、KUC root寿命、全file kind又は実入力の完了にしない

### Requirement: 文書の一括Closeは操作別のpinとactiveと履歴を保持しなければならない

非公開hostは固定KatanAのother/all/right/leftの文書操作をMUST踏襲する。
UI部品、dirty確認、KUC rootの状態をこの文書所有操作へ持ち込んではならない。
閉じた文書は元順のraw pathとpinで既存上限10 queueへ逐次追加し、
残存文書のRcと編集状態および全disk内容を変更してはならない。
外側のgroup/workspace保存/preview cleanupは独立した未完の結合条件として保持する。

#### Scenario: OtherとAllの選択先を区別する

- **WHEN** Otherで有効な対象indexを指定する、またはAllを実行する
- **THEN** Otherは対象Path同値の文書とpinを元順で保持して対象をactiveにする
- **AND** Allはpinのみ保持し、非空で旧activeがSomeなら先頭、NoneならNoneを保持する
- **AND** Otherの範囲外indexは全状態不変、Allの空残存はactive=Noneとする

#### Scenario: 左右Closeの範囲外とactive fallbackを踏襲する

- **WHEN** LeftまたはRightで有効index、範囲外indexまたはusize::MAXを指定する
- **THEN** 元indexの左右判定とpin保持を固定handlerどおり適用する
- **AND** 旧activeが有効なら残存Pathの最初の一致へ移し、なければLeftはSome(0)、Rightはindexを残存最終indexへclampしたSomeとする
- **AND** 旧activeがNoneまたは無効なら旧値を保持し、Leftの全閉じ後Some(0)をNoneへ正規化しない
- **AND** dirty/undo/redo/readonlyとraw OsStrを保持し、保存やdisk削除を行わない

### Requirement: タブグループの文書状態操作は固定handlerと一致しなければならない

非公開host MUST compose UI-free group state with TextDocumentRegistry, while
KUC owns the generic visible controls and draft/focus/popup lifecycle.
詳細は`docs/v0-1-0-document-group-lifecycle-design.md`に従う。
member照合は固定handlerのlossy path文字列一致を保持し、canonical Pathへ置換しない。
create/add/reorder/clock/inline rename/保存とKUC投影は、この限定modelとは別にMUST検証する。

#### Scenario: 最初の一致変更と全一致削除を区別する

- **WHEN** 重複idのgroupへrename/recolor/collapseまたはungroup/closeを適用する
- **THEN** 前者は最初の一致だけを変更し、後者は同じidのgroupを全て削除する
- **AND** Closeの対象membersは最初の一致から採り、他groupを自動掃除しない
- **AND** 名前と色をsanitizeせず、demoの表示上の操作制約をhandlerへ追加しない

#### Scenario: 折り畳みは旧Noneと無効activeを区別する

- **WHEN** groupが新たにcollapsedとなる
- **THEN** 旧active.unwrap_or(0)が有効かつmemberなら最初の非member文書又はNoneを選ぶ
- **AND** 無効なSome indexは維持し、expandと未知idではactiveを変更しない
- **AND** 旧Noneを常に不変と仮定せず、slot0がmemberの場合の遷移を固定sourceと比較する

#### Scenario: Group Closeはpinを含み元順の履歴を保持する

- **WHEN** 最初の一致groupのmembersが非空でCloseする
- **THEN** lossy一致文書をpin込みで閉じ、raw pathとpinを元順で上限10 queueへ逐次追加する
- **AND** 旧activeが有効なら残存Pathの最初の一致、それがなければ残存最後又はNoneを選ぶ
- **AND** 旧None又は無効indexでも残存最後又はNoneへ移す
- **AND** 非空membersがopen文書と交差しない場合もactiveを再計算するが、空membersでは再計算しない
- **AND** 閉/残存Rcの編集状態と全disk内容を変更せず、force_closeの反復で代用しない

#### Scenario: Member除去とopen文書cleanupを混同しない

- **WHEN** Remove Member又は明示的なCleanup Empty Groupsを実行する
- **THEN** 前者は指定lossy memberの全一致を除去し、後者はopen文書集合にないmemberを除去する
- **AND** いずれもその後空groupを除去し、残る重複と元順を保持する
- **AND** Ungroupは文書、pin、active、queueを変更せず、他groupのmemberも掃除しない

### Requirement: Group準備と保存値は固定handlerの順序と互換性を保持しなければならない

非公開host MUST implement the in-memory preparation defined in
`docs/v0-1-0-document-group-preparation-design.md` without creating UI or performing IO.
既存7操作・90test定義を保持し、clock/inline rename/save/open/実renameの外側結合を
このmodelの成功だけで完了にしてはならない。

#### Scenario: Createのmember除去とFIRST unpinはsortやactive補正を行わない

- **WHEN** host生成idと入力member列でgroup作成の準備をする
- **THEN** lossy文字列の全一致を全groupから除き、入力Pathごと最初のPath同値文書だけをunpinする
- **AND** 全既存空groupを削除してから入力値を無加工で持つ新groupを末尾へ追加する
- **AND** 新groupの空memberと重複id/memberを保持し、collapsedはfalseとする
- **AND** 文書元順、raw active、全Rc/文書値/effect/queueはpin変更以外不変とする

#### Scenario: Unknownとdemo Addでも前段の状態変更は取り消さない

- **WHEN** group追加の準備を正常id、unknown id、id demo又は表示名Demoの通常groupへ適用する
- **THEN** member除去とFIRST unpinはtarget検索より先に行う
- **AND** 非demoの最初のtargetがある場合だけextendし、target同id又は非空groupを保持する
- **AND** unknown/demoでは前段の変更と既存空groupを保持し、全状態no-opへ変えない
- **AND** 未open Path入力はPath equalityだけで全件先行抽出し、元順/raw Path/重複を返す
- **AND** FS存在確認、途中load、canonical化やkind判定を行わない

#### Scenario: 保存JSONの旧color優先と現行field順を別々に検証する

- **WHEN** group保存値をraw JSONからdeserializeし、現行値をserializeする
- **THEN** 必須id/name/membersとcollapsed省略false、Optional色の省略/nullを固定helperどおり扱う
- **AND** 既知旧colorは明示hexにも優先し、未知色はhex又はdefaultを維持してtrim/case補正しない
- **AND** 色の誤型は他方に有効色があってもErr、既知重複keyもErr、未知fieldは無視する
- **AND** serializeはid/name/color_hex/collapsed/membersの5key順をraw文字列の独立literalと一致させ、旧colorを出さない
- **AND** 無加工の空値/順/重複を保持し、往復試験だけでfield順の証明としない

#### Scenario: Member path置換を実renameと混同しない

- **WHEN** previousとnextのPathをgroup member参照へ適用する
- **THEN** previousのlossy文字列と一致する全memberをnextのlossy文字列へ置換する
- **AND** 他4field、順、重複、registry/diskは不変であり、Path equalityへ置き換えない
- **AND** tab view/split参照、実FS rename、保存、KUC投影の未完条件を保持する

#### Scenario: Saveの結果で後続Open判定を消さない

- **WHEN** 後続coordinatorが準備結果を実行する
- **THEN** Createはclock→prepare→inline rename→save試行→非空open、Addはprepare→save試行→非空openとする
- **AND** save失敗、workspace不在、temporary root、unknown/demo Add、to_open空でも固定sourceどおりsave試行と後続判定を扱う
- **AND** save試行は固定save handlerの呼出しであり、workspace不在/temporary rootの内部早期returnを消して余分なworkspace保存を追加しない
- **AND** prepareからdispatchまでopen集合を変更せず、workspace sessionを保存する分岐のsnapshotが変更後group/pinと未open集合を持つことを実証する

### Requirement: Workspace Markdown本文検索の更新条件と履歴を独立hostが保持しなければならない

The independent nonpublished host MUST orchestrate fixed Markdown workspace
search through the actual disk search API and UI-free QueryHistory.
詳細は`docs/v0-1-0-workspace-markdown-host-design.md`に従う。
KUCのkeyboard/focus/history cursor/draftと汎用UIをhostへ再実装してはならない。

#### Scenario: 同一keyのSubmitと履歴選択のrefreshを区別する

- **WHEN** query/全3flag/rootからなるkeyが一致する
- **THEN** 通常入力・履歴移動・Submit・Passiveは再検索しない
- **AND** recent-termのHistorySelectedだけは同一keyでも実diskを再検索する
- **AND** key不一致の空Passiveは状態を保持し、明示入力変更ならempty clearを評価する

#### Scenario: 実disk検索とraw query履歴を固定上限で更新する

- **WHEN** 非空queryとworkspaceでrefreshする
- **THEN** 同じhost workspace treeのFile候補を既存disk APIへ渡し、global50件で結果を得る
- **AND** raw queryをcore QueryHistoryへ上限10で記録し、不正regexと0件でも記録する
- **AND** 型付きRegex errorと実io::Error診断を消去せず、成功match又は固定側の診断と取り違えない
- **AND** trim-empty履歴拒否、raw完全一致dedupe、全byte rangeとVS16の意味を変更しない

#### Scenario: 空入力とworkspace離脱と外側clearを区別する

- **WHEN** empty refresh又は非空workspaceなしのrefreshが起きる
- **THEN** emptyは現在keyを保存し、非空workspaceなしはkeyをNoneへ戻し、両方report/validationをclearする
- **AND** historyは保持する。外側clearはkey/reportだけをclearしてhistory/validationを保持する
- **AND** FilenameとMarkdownはshared host snapshotを使用し、File treeの定義又は検索algorithmを重複実装しない
- **AND** unit/実FS回帰のsource追加だけでUI接続・文書jump・三OS媒体・公開を完了にしない

### Requirement: Filename検索の入力世代と結果cacheは独立hostが保持しなければならない

The independent nonpublished host MUST preserve the fixed filename modal's
pre-input filter snapshot and post-input parameter cache as separate values.
詳細は`docs/v0-1-0-filename-search-design.md`に従い、KUC UIやcoreへhost stateを移さない。

#### Scenario: Filter入力前のplanで変更後keyに対応する検索を行う

- **WHEN** query空・filter空からincludeへrsを入力するframeを処理する
- **THEN** 変更前の空compiled filterにより結果をclearし、変更後rsをcache keyへ保存する
- **AND** 次frameで同じkeyなら結果を再検索せず、当該frameのfilter診断だけを更新する
- **AND** その後query又はoptionsが変わったframeで初めてrs filterの結果へ再計算する

#### Scenario: Workspace離脱とtree変更を固定参照と同じ単位で扱う

- **WHEN** treeだけが変わるか、nonempty条件のままworkspaceが外れる
- **THEN** treeだけではcacheを無効化せず、workspaceなしのnonempty branchでは旧結果を保持する
- **AND** 再計算時はFileだけをDFS順にcoreへ渡し、重複/全拡張子/無上限/native pathを保持する
- **AND** FS走査・exists・文書open・UI接続と三OS入力は別途検証するまで完了にしない

#### Scenario: 外側のworkspace clearはmodalのworkspaceなしbranchと区別する

- **WHEN** 外側lifecycleが固定SearchStateのclear_workspace_scoped_resultsに対応する操作を呼ぶ
- **THEN** filename hostはkey/resultsだけをclearし、query/filterのplanと診断を保持する
- **AND** 次の同一入力でもkey未登録のため再評価し、暗黙のworkspaceなし操作へclearを追加しない
- **AND** この単位回帰を外側の本文検索cache/履歴/KUC入力までの結合成功と扱わない

### Requirement: 外部からスクロール制御を行える公開 API を提供しなければならない

`katana-language-editor` neutral crate は、host が editor を外部からスクロール制御するための `EditorScrollControl` trait を公開しなければならない（MUST）。最低限 `scroll_to_line(line: usize)` / `scroll_to_offset(offset: usize)` / `scroll_by_pixels(dx: f32, dy: f32)` / `scroll_into_view(range: Range)` / `visible_range() -> Range` を含む。

#### Scenario: host が editor を特定行までスクロールする

- **WHEN** host が `editor.scroll_to_line(42)` を呼ぶ
- **THEN** editor は行 42 が viewport に入るようにスクロールする
- **THEN** API は egui / Floem の実装型を引数に取らない（UI フレームワーク非依存）

#### Scenario: viewport 情報を取得する

- **WHEN** host が `editor.visible_range()` を呼ぶ
- **THEN** 現在表示中の `Range { start, end }`（行または文字オフセット）が返る
- **THEN** これは scroll synchronization の判断材料として host が使える

#### Scenario: gutter line click を host action として扱う

- **WHEN** editor gutter の行番号が click される
- **THEN** editor は `line_index` と表示用 `line_number` を分けた gutter line state を保持する
- **THEN** click は `ActivateGutterLine { line_index }` の `EditorActionRequest` として host に返る
- **THEN** host はこの action を preview/editor scroll synchronization に接続できる

#### Scenario: preview/editor scroll source と navigation intent を host action として扱う

- **WHEN** editor または preview が同期 scroll の source になる
- **THEN** editor は `EditorScrollSource` と `EditorLogicalScrollPosition` を含む `SyncScroll` action を発火できる
- **WHEN** host が select-and-jump を要求する
- **THEN** editor は `SelectAndJump` request に `preview_only_fallback_view_mode = CodeOnly` を保持し、対象行を scroll target として保持する
- **AND** host は現在の view mode が PreviewOnly の場合だけ fallback view mode を適用し、Split / CodeOnly は維持する
- **WHEN** document search next/previous が対象行へ移動する
- **THEN** editor は `NavigateDocumentSearch` request に `reset_last_scroll_target` と `preview_scroll_fallback` を保持する
- **THEN** Storybook contract はこれらの navigation action callback を検証する

### Requirement: 外部から editor 書き込みを行える公開 API を提供しなければならない

`katana-language-editor` neutral crate は、host が editor の本文を外部から書き換えるための `EditorWriteAccess` trait を公開しなければならない（MUST）。最低限 `insert_at(pos, text)` / `replace_range(range, text)` / `set_text(text)` / `apply_batch(edits)` / `with_origin(tag) -> WriteHandle` を含む。

#### Scenario: host が定型テキストを挿入する

- **WHEN** host が `editor.insert_at(pos, "## TODO\n")` を呼ぶ
- **THEN** editor は指定位置にテキストを挿入する
- **THEN** 挿入は通常のユーザー編集と同じく history / autosave / diagnostics 配信パイプラインを通る

#### Scenario: バッチ書き込みは単一の undo unit になる

- **WHEN** host が `apply_batch(vec![edit1, edit2, edit3])` を呼ぶ
- **THEN** 3 つの編集は 1 つの undo unit にまとまる
- **THEN** `with_origin("kme-resolver")` 等の origin タグを付けると、後で host がその編集を識別できる

#### Scenario: 独立hostが編集結果をKatanA固有のdirty / refreshへ接続する

- **WHEN** host がKLE coreの編集transactionを適用する
- **THEN** coreは本文・論理選択・revisionを返し、hostがdirty、preview/search/diagnostics refreshを決定する
- **THEN** virtual documentのdirty方針はhostが保持し、coreへKatanA固有stateを持ち込まない
- **WHEN** host が external change を適用する
- **THEN** hostがworkspace/document scoped identityと外部更新の履歴方針を保持し、core履歴との不整合を明示的に解消する
- **WHEN** host が save 完了を通知する
- **THEN** hostがdirtyをclearし、必要なdiagnostics refreshを起動する

#### Scenario: 書き込み API は read-only モード時に拒否される

- **WHEN** editor が `read_only = true` の状態で `insert_at` を呼ぶ
- **THEN** `Result<_, EditorError::ReadOnly>` が返る

### Requirement: read-only / focus 制御 API を提供しなければならない

`katana-language-editor` neutral crate は、`EditorViewControl` trait を提供する（MUST）。最低限 `set_read_only(bool)` / `is_read_only()` / `focus()` / `blur()` / `is_focused()` を含む。

#### Scenario: host が viewer モードに切り替える

- **WHEN** host が `editor.set_read_only(true)` を呼ぶ
- **THEN** editor は以後のキー入力・書き込み API 呼び出しを拒否する
- **THEN** UI 上にカーソル選択は許可するが文字入力できない

### Requirement: undo / redo / selection / search / clipboard 公開 API を提供しなければならない

`katana-language-editor` neutral crate は、`EditorHistoryControl` / `EditorSelectionControl` / `EditorSearchControl` / `EditorClipboardControl` trait を提供する（MUST）。

#### Scenario: host が programmatic に undo する

- **WHEN** host が `editor.undo()` を呼ぶ
- **THEN** 直前の編集が取り消される
- **THEN** `can_undo()` の戻り値が更新される

#### Scenario: host が選択を programmatic に設定する

- **WHEN** host が `editor.set_selection(Selection { start, end })` を呼ぶ
- **THEN** caret と selection が指定位置に移動する

#### Scenario: authoring transform 後に pending cursor restore を適用する

- **WHEN** host が Markdown authoring などの外部 transform 後に `queue_cursor_restore(range)` を呼ぶ
- **THEN** editor は range を char-index selection として保持する
- **THEN** `apply_pending_cursor_restore()` または次の editor cycle で cursor / selection を復元し、selection change event を発火する

#### Scenario: clipboard backend を host が注入する

- **WHEN** host が `ClipboardBackend` trait の実装を `EditorConfig` に注入する
- **THEN** editor の programmatic cut / copy と headless text paste は host 提供 backend を経由する
- **THEN** editor は OS clipboard を直接触らない（テスタビリティ確保）

### Requirement: 検索置換後の論理選択は固定ReplaceTextを踏襲しなければならない

The core MUST preserve the fixed KatanA ReplaceText scalar-clamp selection contract for both replace-current and replace-all.

coreのreplace-current/allは、固定KatanAの外部全文置換と同じく変更前の各選択端点の
Unicode scalar位置を変更後本文のscalar数へclampし、有効なbyte選択へ変換する（MUST）。
挿入範囲選択や差分offset mapを既定として残さず、host/adapterへ計算を複製しない（MUST NOT）。
KUC所有のpreferredX/affinity/IME/UI履歴を中立coreへ移さない（MUST NOT）。

#### Scenario: 日本語を含む本文を短縮置換する

- **WHEN** currentまたはallの置換が本文を短縮し、旧選択端点が変更後scalar数を超える
- **THEN** 各端点は変更後本文の末尾へclampされ、逆方向を含む有効な論理選択となる
- **THEN** byte長の単純clampや挿入範囲への選択変更で代用しない

#### Scenario: 置換が本文と同値である

- **WHEN** currentまたはallが変更前と同じ本文を生成する
- **THEN** 本文・選択・revision・dirty・transaction履歴を不必要に変更しない
- **THEN** readonly/staleなど既存の拒否条件や実入力検証は省略しない

### Requirement: actual paste は controlled host resolution でなければならない

`katana-language-editor` MUST request actual UI paste as an
`EditorClipboardPasteRequest` event without reading the OS clipboard. The
request carries an opaque token, document identity, char-index `TextRange`, and
the requested `TextContent` snapshot.

#### Scenario: host が text paste を解決する

- **WHEN** KUC から editable な `ClipboardRequested(Paste)` が届く
- **THEN** KLE は本文を変更せず、token 付き `EditorClipboardPasteRequested` を一度だけ emit する
- **WHEN** host が同じ token の `Text` resolution を返す
- **THEN** editor は要求時 selection を一度だけ置換し、一つの content event を emit する

#### Scenario: host が image または失敗を解決する

- **WHEN** host が同じ token を `Image` として解決する
- **THEN** editor は本文を変更せず、`IngestClipboardImage` action request を一度だけ emit する
- **THEN** host は画像保存と Markdown 挿入後に `EditorDocumentUpdate::host_external_change` を適用する
- **WHEN** host が `NoPayload` または `Failed` として解決する
- **THEN** editor は本文、dirty state、content event を変更しない

#### Scenario: paste resolution が stale または重複する

- **WHEN** token、document identity、要求時 content snapshot、read-only 状態が一致しない、または token が既に解決済みである
- **THEN** editor は resolution を拒否し、本文、dirty state、content event、image action request を変更しない

### Requirement: diagnostics / decorations を host から注入できる sink を提供しなければならない

`katana-language-editor` neutral crate は、`EditorDiagnosticsSink` / `EditorDecorationsSink` trait を提供する（MUST）。LSP 風 diagnostics（range + severity + message + code）、inline decoration（text-range に対する装飾）、gutter marker（行に対するアイコン/色）、hover hint を host が push できる。

#### Scenario: host が KMM unresolved target を decoration で表示する

- **WHEN** host が KMM metadata sync 結果から unresolved target を取得し、editor に decoration を push する
- **THEN** editor は対応する行にマーカーを描画する
- **THEN** decoration は editor 内部状態と分離されており、host が任意に clear / replace できる

#### Scenario: host が診断 popup と fix/docs action を接続する

- **WHEN** host が `diagnostic_popup_for_gutter_line(line_number)` を呼ぶ
- **THEN** editor は該当 gutter line から診断 popup item を返す
- **THEN** fix、fix-all、docs は `EditorActionRequest` として host adapter に戻せる
- **THEN** linter 実行、差分 review、外部 docs 表示の実行責務は KatanA host 側に残る

### Requirement: accessibility（screen reader semantics, direction, reduced motion）を公開しなければならない

`katana-language-editor` neutral crate は `EditorAccessibility` trait を提供し、host が role / label / direction (LTR/RTL) / reduced motion を制御できるようにする（MUST）。

#### Scenario: host が screen reader label を上書きする

- **WHEN** host が `editor.set_accessibility(AccessibilityConfig { label: "Document body", .. })` を渡す
- **THEN** 同一 KUC frame の OS accessibility tree に対象 label が反映される

### Requirement: v0.1.0 target API は Unsupported を返してはならない

`katana-language-editor-egui` は、上記の全 v0.1.0 target trait を KUC generic contract と host typed request に接続しなければならない（MUST）。precise pixel scroll offset、decoration overlay、clipboard request、AccessKit 統合等を `EditorError::Unsupported` に置換してはならない（MUST NOT）。OS clipboard/image acquisition と file IO は KatanA host に残し、KLE/KUC は token 付き request/result を扱う。

#### Scenario: host control is completed through the actual path

- **WHEN** host が `EditorDecorationsSink::push_inline(...)` を呼ぶ
- **THEN** KUC frame record、paint/accessibility artifact、typed editor event が更新される
- **THEN** unresolved KUC support は release blocker として fail-closed になり、fallback へ切り替わらない

### Requirement: Workspace結果選択の外側効果を非公開hostが保持しなければならない

非公開host MUST reuse TextDocumentRegistry for loaded text documents and keep
workspace modal meaning-state, per-raw-path view-mode and pending 0-based source-line
intent outside the neutral core and adapter. このstate-only実装 MUST NOT claim
KUC scroll実行、root切替、全file kind又は全OS受入の完了。

#### Scenario: filenameの存在gateを通過しない

- **WHEN** filename結果のpath.exists()がfalseである
- **THEN** Missingを返し、active/全文書/modal/mode/line要求を変更しない
- **THEN** gate通過時は二度目のexists判定を足さず、実text loadへ進む

#### Scenario: Markdown結果の読込が失敗する

- **WHEN** 無gateのMarkdown選択で実file loadが失敗する
- **THEN** registryと既存文書を保持し、元pathとtyped HostErrorを失わず返す
- **THEN** modalを閉じ、その時点の実activeがPreviewOnlyならCodeOnlyへ変える
- **THEN** activeなしでも受領line_indexをそのまま未消費要求へ保存する
- **THEN** snippet内byte_rangeをselection/全文byte位置へ転用せず、成功時status解除policyを捏造しない

#### Scenario: 文書切替と途中の未対応種別を区別する

- **WHEN** text選択が成功し、active raw pathが変わる
- **THEN** 古いline要求をresetし、既存文書のmodeと同じRcの編集状態/履歴を維持する
- **THEN** 新規textのmode既定はPreviewOnly、Markdown選択時だけ前述のmode/line効果を適用する
- **WHEN** この途中実装へimage/binary/仮想pathが届く
- **THEN** text成功へfallbackせずtyped UnsupportedDocumentKindを返すが、発行済みactionの外側効果は保持する
- **THEN** この明示拒否をv0.1.0 targetの対応済みとして数えず、最終release gateは未達のまま維持する

### Requirement: Format設定のI/Oは非公開hostが所有しなければならない

非公開demo host MUST own Format設定の選択・読込み。承認済みの編集意味論は中立core、
汎用UIはKUCが所有する。core/adapter MUST NOT implement 設定path探索やfile I/O。
設定選択は固定KatanAのworkspace json、
workspace jsonc、global、bundled defaultの優先順位に従う。

#### Scenario: selected configのload失敗を記録する

- **WHEN** workspace設定利用が有効で、優先されるjsonが壊れている
- **THEN** 固定KatanAのbundled defaultを使用し、拒否したpathと元のKML errorを保持する
- **THEN** 別のjsonc/globalを成功設定として採用せず、追加のparserを実装しない
- **THEN** 解決だけではFormatの保存・履歴・実UI操作を成功と報告しない

#### Scenario: Format設定利用が無効である

- **WHEN** hostのFormat設定enabledがfalseである
- **THEN** 設定file I/Oを行わず、Disabled originを返す
- **THEN** coreにはenabled=falseを渡し、設定を読込んだ成功記録を生成しない
