# Functional Storybook Host Boundary

## 判断対象

汎用UIは全てKUCに置く。初期のStorybookはKUC scenario sessionの表示と
opaque transportの受領だけであり、文書編集・検索・置換・undoの効果を持つhostではなかった。
現在は独立hostと単一Workspace ownerへの実接続を実装・再検証中だが、完全互換や
現sourceの全体動作は未検証である。表示用session、sourceの存在、dispatch件数を、
機能完成の証拠として使わない。

2026-10-20のユーザー回答により、独立demo hostと、KLE本体に置く再利用可能な
Markdown編集・検索/置換・undoロジックの両方が承認された。hostへの分離は
アプリ固有の文書状態と接続処理を指し、再利用する編集アルゴリズムをhostへ
複製することではない。本節と後述の所有表が以前のopaque-only設計に優先する。

## 単体closeの受付と適用（2026-10-27）

同一更新内の全体採用順は[タブ操作の採用順](v0-1-0-tab-action-arbitration.md)を正本とする。
個別操作を一枠へ受け付けたことを、原本の全phase互換の完成へ昇格しない。

`RequestClose`も既存の`PendingTabAction`一枠へ受け付ける。文書・保存・dirty確認要求は
受付時に変更せず、次のUI更新で既存`request_close_document`へ一回委譲する。
受付したrecord UUIDを適用時の現在slotへ解決し、消失・同path再生成は別文書へ転用せず拒否する。
これはpinで採用した対象寿命保護と同じ境界であり、独自UI状態を追加しない。

アプリ操作の待機枠と、未保存文書の確認tokenを持つ`pending_close_confirm`は別責務である。
両者を統合せず、既存のpinned・dirty設定・確認token・保存report・失敗を維持する。
`CloseQueued`は受付記録であり、元`Close`reportの成功・失敗とは区別する。
bulk close、描画phase全体の優先順位、実root入力回帰、Rustの実行検証は本項で完了しない。

### 一括closeの設計

Others/Left/Right/Allも同じアプリ操作の一枠へ受け付け、既存bulk ownerを次UI更新で呼ぶ。
原本`process_tabs.rs`の各操作は適用時の文書列を使い、pinnedを残し、dirty確認を迂回して
履歴・active・group cleanup・保存を更新する。要求時の対象文書集合へ変更せず、この意味を維持する。
相対操作は基準record UUIDも保持し、適用時にその現在slotを使う。基準消失・同path再生成は
別recordに転用せず拒否する（単体close/pinと同じ追加interleaving保護）。Allは基準recordを持たない。
元の直接owner APIのinvalid index等の挙動は変えない。受付記録と適用後の元Close reportは分ける。
新しいUI・dirty確認・保存経路を作らず、受理順の一枠競合と全描画phase優先順位の完成は区別する。

## 公開APIで確認した接続

KUC 0.4.2の`EguiTextCommandSurfaceHostProjectionEncoder`は、hostが所有する
presentation/styleをopaque tokenへ変換する公開APIである。KLEがそのtokenを
復号・再構築する必要はない。

`EguiTextCommandSurfaceHostProjectionLease::new`はtokenと
`KucRootEffectRouter`を受け取る。routerの`KucRootEventBatchContext`は現在rootの
revision/correlationとtyped text/toolbar/floating/search/context eventsを公開する。
hostは`KucOpaqueHostEffectBatch::from_handler`へone-shot効果を渡せる。
このAPIが存在するため、現在のno-op dispatcherから直ちにKUC機能不足と断定しない。

`SourceAddressProjectionLease`も`text_command_surface`からpublic re-exportされ、
`lease.with_source_address(...)`でrootへ接続できる。private module内の古い
「unwired」コメントだけからconsumer利用不能と結論しない。公開constructorと
root retainを外部consumerで検査し、表示/入力のruntime検証とは区別する。

## 公開APIの結合実験（2026-10-20）

`tmp/functional-host-api-spike/`で、公開KUC 0.4.2の実UIからKLEのopaque
one-shot transport、host効果、次frameの実AccessKit値まで結合した。
Rust 1.99.0で9テスト、strict Clippy、fmt checkを実行し、全件成功した。
実行ログは`tmp/functional-host-api-spike/verification-undo.log`に保存した。検索なしprojectionでの
Unavailableは自己設定による結果であり、KUCの機能不足とは扱わない。

- 文書への文字入力と次frameの本文値の完全一致。
- 検索欄の実focus/文字入力からhostのquery更新。本文は変化しない。
- KUCの単体/全件置換ボタンをopaque locatorのpointer継続で押し、
  `日本語⭐️ / 日本語⭐️ / ☆`がそれぞれ`置換⭐️ / 日本語⭐️ / ☆`、
  `置換⭐️ / 置換⭐️ / ☆`へ更新されることと、次frameの本文値の一致。
- 各置換で履歴に元本文が一件だけ記録されること。KUCのundo toolbar buttonを
  opaque locatorで一回押すと原文と空の履歴へ復元され、次frameの本文値も一致すること。
- 読取専用の置換ボタンがDisabledで、host文書/履歴が変化しないこと。
- stale lease、同一frameの再消費の拒否。

これはsynthetic egui RawInputによるAPI実験であり、OS実IME、色glyphの
pixel検査、正式Storybook、全検索option、現在一致位置の単体置換を証明しない。
読取専用は置換ボタンだけの検査であり、編集全般の読取専用保証には使わない。
試作の単体置換は最初のliteral一致だけであり、正式仕様と混同しない。
試作packageは非公開で、productionの所有判断とAST監査対象への組入れは未完了である。

### 選択位置通知の未達（2026-10-20）

後続の選択位置検査で、hostが入力byte数からcaretを補完している実装を見つけ、
その補完を除去した。補完を含んだ旧10件成功を、KUC通知だけによる位置保持の
合格証拠には使わない。補完なしでは`日本語⭐️`のbyte 3へ`⭐️`を入力して本文が
`日⭐️本語⭐️`になっても、hostのcaretは期待の9ではなく3に残った。
実KUC rootのイベントはTextInput→EmojiInput→Changeで、後続SelectionChangedがない。
KUC-onlyの公開TextSurfaceで内部stateが9..9になることとは区別する。
正しいcaretの期待値を変更して緑にせず、失敗exit 101を
`tmp/functional-host-api-spike/verification-selection-no-local-math.log`へ保存した。

依頼と受入条件は[KUC #88](https://github.com/HiroyukiFuruno/katana-ui-core/issues/88)に
記載した。独自のcaret/range実装は正式KLEへ持ち込まない。この契約の不足を、
ソース分類、検索/置換経路、既存公開host APIの再利用調査まで停止する理由にはしない。

### 実KatanA処理への結合と複数行AccessKit（2026-10-20）

`tmp/katana-reference-api-probe/`で、実KUC toolbarへのpointer操作から実KLE
opaque transportを通し、固定KatanAの公開`MarkdownAuthoringOps::apply`を呼んだ。
日本語⭐️の全選択に対してBold/Italic/Strikethrough、Heading 1--3、Bullet/Numbered、
Rust code blockの9操作で本文とKatanAが返すbyte selectionの変化を確認した。
実装ソースやcursor演算は複製していない。結合testは12成功・1失敗であり、
code blockのAccessKit selectionの失敗を残す。既存caret回帰も1成功・1失敗で保持する。

その後、KLE/KatanAを通さない公開KUC adapterだけの3検査で、単一行のcontrolは
成功、hard改行のTextRun保持と改行直後のselectionは失敗した。本文
`A\n日本語⭐️\nZ`、byte selection `2..17`に対し、TextRunにLFがなく、anchorが
日本語行先頭でなく`A`の末尾index 1となった。TreeUpdate.nodesの列挙順は契約では
ないため、順序依存の比較を根拠にせず、改行数と参照node/offsetを検査した。

再現と受入条件は[KUC #89](https://github.com/HiroyukiFuruno/katana-ui-core/issues/89)へ
依頼した。根拠は公開0.4.2の実行とAccessKit 0.24.1のcharacter_lengths契約の
ローカルregistry原文であり、docs.rsへのブラウザ取得は失敗したため取得成功と扱わない。
実行ログは`tmp/katana-reference-api-probe/kuc-only-multiline-accesskit.log`に保存した。
正式Storybook・native IME・三OS証跡・全機能・公開合格には昇格しない。

## 承認された所有

| 所有者 | 責務 | 持たせないもの |
| --- | --- | --- |
| KUC | text area、行番号、toolbar/popup、検索・置換control、menu、scroll、font/emoji、計測、hit test、AccessKit | KatanA固有action名、ファイル運用 |
| KLE neutral core | UI非依存のMarkdown変換、検索/置換transaction、undo/redo、検証済み論理byte範囲と編集結果、型付き失敗 | KUC/egui型、UI部品、独自描画・座標計算、OS/file IO |
| KLE egui adapter | provider契約の利用、opaque lease retain/synchronize、root show、one-shot forwarding | 編集アルゴリズムの複製、文書store、widget、座標・caret補完 |
| 独立demo host | アプリ固有の文書・revision・選択の保管、KLE engineと履歴の保持、command binding、host projection | 編集アルゴリズムの複製、widget、paint、font policy、glyph fallback、汎用hit test |
| Storybook launcher | 実hostの起動、操作シナリオ、媒体・数値観測の保存 | 固定fixtureで成功を返すhost、dispatch数からの効果推定 |

demo hostは`publish=false`の独立packageに置き、KLE公開crateへ
混入させない。Storybook自身もraw文書stateを保持しない。KUCに汎用UIを置く境界は
維持し、既存AST規約の検査対象を新packageにも明示的に追加する。
ディレクトリ名で全検査を免除する実装は行わない。

### 2026-10-24 実経路監査と接続の残差

通常入力、Markdown、検索/置換、Undo/Redoの実呼出しを確認した範囲では、
hostはcoreのtransaction/search/historyを呼び、adapterはKUC rootのopaque転送を行う。

バッチ候補の検索移動journalは実状態と分離する。候補内で受理・除去したreceiptは
外部IO成功まで実journalへ反映せず、IO前に候補identityの照合とsession captureを済ませる。
成功後は文書、journal差分、workspace session、既存recoveryを非失敗経路で確定する。
既存portの遅着receiptは元journalへ残し、候補開始後の追加・除去を上書きしない。
これは既存の一つの文書effect batchの境界であり、別batchのIOを一括化するものではない。
この4経路で編集アルゴリズム・renderer/font/emoji/hit testの複製は見つからなかった。
全workspace・全backendの境界適合や、入力表示の正しさを証明した意味ではない。

当初の監査では、対話起動の`functional_workspace`に対し、motion/checkは
`for_scenario`経由の表示sessionを使用し、同一surface要件へのP1不適合だった。
これは旧sourceでの所見であり、現在の接続状況を示す記述ではない。

2026-10-24の現sourceでは`main.rs`の通常check/motionは`functional_host`から
実workspaceへ接続し、KUC scenarioによる部品診断は別入口へ分離されている。
当時の`run_functional_check`はframe観測後に明示的な`Incomplete`を返していた。
現在は契約診断caseも実行するが、通常motionを含めて全caseの受入完了は返さない。
接続の修復と全機能・媒体の受入は別である。
workspace/provider、確定frame更新、one-shot効果、独立した実結果検査が同じ経路に
結合されていることを検証し、rendererの共用やframe生成だけで合格にしない。
契約チェックの診断段階では、既存の実入力caseをケースごとの隔離された文書で実行する。
各caseの結果を識別できるようにし、表示に成功しただけのframeや失敗した操作を
合格へ読み替えない。全要件と同一runのnative証跡が揃うまでは終了コードを非ゼロにする。
元のworkspaceで編集caseを繰り返さず、既存のinteractive rootと効果処理を再利用する。
読み取り専用の置換拒否は専用policyで初期化したfixtureを使い、既存回帰と初期化を共有する。
タブグループ折りたたみの媒体検査はtest側のまま維持する。公開KUC locatorを介さず
Storybook CLIでAXノード探索と座標入力を再実装する経路は、境界検査を弱めず採用しない。
再展開の回帰では、同一Storybook rootに対する二度目の入力を確定し、閉じていた
memberが再表示されても、折りたたみ時に選んだグループ外の文書を維持する。
これは固定KatanAの `process_group_lifecycle.rs` が折りたたみ時にだけactiveを変え、
両方向でworkspaceを保存することに基づく。単なる表示切替でなく保存済み状態も照合する。
さらに新しいStorybook rootで同じworkspaceを開き、保存済みのグループ・member・active文書を
復元することと、二つの文書の内容が変わっていないことを検査する。
既存KUC scenarioの部品診断は実editor受入とは区別し、新しいrendererやSDKを作らない。

現在のhostはcoreのtransaction単位`EditingHistory`を使用し、既存の時間単位
`EditingTimeline`への接続はまだない。これを履歴engineの二重実装とはしないが、
KatanAの時間groupingやopaque UI選択snapshotの復元互換性は未達として保持する。
既存のKUC #97契約と本書のframe履歴設計に従い、byte選択だけの代用品で埋めない。

監査記録は`tmp/acceptance/editor-boundary-callpath-audit-20261024/REVIEW.md`。
これはsource監査であり、三OS入力・媒体・全機能の実行証跡ではない。

### Host status projection

独立hostは初期又は最後に正常保存したrevisionと現在revisionからdirty状態を持ち、
KUC公開`StatusDiagnosticsProjectionLease`へ投影する。KLE core/adapterは
dirty表示部品を持たず、KUCだけが描画とAccessKitを担当する。
固定KatanAのstatus実装と対応するdirty表示および状態messageを対象とし、
行/列/文字数をKatanA既存status項目とみなして追加しない。
未実装のexport活動やdiagnostics件数を架空の成功状態で埋めない。
memory文書の編集後/undo後と保存後undo/redoはいずれもdirtyを維持し、保存成功による解除と実KUC表示を別々に検査する。

## 編集とHostの実行契約

### 保存と独立hostの実ファイル

独立hostはアプリ固有の保存先と保存済み本文を保持する。公開coreとadapterは
file IOを持たない。`with_document`は従来どおりメモリ文書であり、保存port未接続を
成功扱いしない。実ファイルを開くhostはbaselineを読み、defaultのnative Storybookは
`target/kle-storybook-workspace/document.md`を使用する。初回のみ初期文書を作り、
既存のdemo文書は上書きせず再openする。constructorだけを保存動作の証拠にはしない。

Save commandはbatch内のその時点の本文をpending保存値として準備する。
全semantic処理が成功した後、同じ文書に対する最後のSave値だけを実ファイルへ
書き込む。未知command等でbatchが拒否された場合はfile IOを実行しない。
保存後に同batchで別編集があれば、その編集結果はdirtyのままにする。
Save自体は編集revisionやundo/redo履歴を増やさず、成功した要求時点の保存済みrevisionを更新する。

保存は同じdirectory内の一時ファイルへ書き、syncしてatomic persistする。
直前のdisk本文が保存baselineと異なる場合は外部変更として拒否し、上書きしない。
読取・書込・persistエラーは型付きで返し、host文書とbaselineを変更しない。
これはfilesystem全体のmulti-file transactionや他processとのCASを保証しない。
同一文書を複数processが同時保存する運用はこのdemo hostの契約に含めず、
実KatanAのfile coordinator採用は別のhost integrationで検証する。

実ファイルの保存結果、保存後undo/redoのdirty、外部変更拒否、read-only、
未知command後のno-write、Save後の編集、既存demo文書の非上書きを自動検証する。
unitは実temporary filesystemを使い、UI/E2Eでは実KUC Save操作と同じ保存先の内容を結合する。

保存の外部変更・IO拒否は、文書を保持したままKUC statusへ失敗を表示する。
要求を消費して拒否を表示したことと、保存が成功したことは区別する。
これらの既知のアプリ拒否でwindowを閉じず、自動受入はerror観測を保持する。
未通知selection・stale契約・未知command等は引き続きprotocol errorとして失敗させる。
失敗表示はUI lifecycle通知だけで消去せず、次の成功した編集又はcommandで解除する。
ただし固定referenceが早期returnするclean file Saveとreadonlyの既知Markdown操作は、
成功no-opとして既存通知を保持する。判定はeffect生成時でなく消費時の現Stateを使い、
standalone/workspaceで共通分類を使う。text編集や別の実commandを含むbatchの既存clear規則、
stale/owner/projection/borrow拒否と外部IO前のnotice borrow保護は変えない。

### 明示的な挿入transaction

画像取得の結果など、hostが明示的に要求するsnippet挿入は、neutral coreの
`EditTransaction::replace_selection(snapshot, inserted)`で現在の論理選択を置換する。
逆向き選択も正規化したbyte範囲を置換し、結果の選択は挿入末尾へ畳む。
snapshotは構築時にUTF-8境界を検証済みであり、read-only、revision overflow、
stale preimage、undo/redoは既存transaction/historyと同じ契約で扱う。
空のsnippetで空の選択を置換した場合は既存のno-op契約を維持する。

文書revisionとundo/redoは本文変更に対応させる。本文が同じで結果の論理選択だけが
変わるtransactionは選択を適用するが、revisionを増やさずundoを追加せずredoを消さない。
固定referenceの`katana-core/src/document.rs::update_buffer`と
`editor_undo.rs::record_external_change`も本文が同じ場合は更新/記録しない。
選択を変えたという理由だけで内容編集を捏造しない。

これは文書操作の結果selectionを定義するAPIであり、KUCのTextInput/IME通知から
欠けたselectionを推測するAPIではない。通常入力は引き続きKUCのChangeと最終
SelectionChangedを必須とする。hostは画像bytesの取得、保存先、保存の成功・失敗、
キャンセルを担当し、coreにはpathの探索、file/clipboard IO、UIを持たせない。
固定referenceの`process_authoring.rs::handle_action_insert_raw_markdown`と対応する
prefix/snippet/suffixの効果を独立した期待文字列で検査する。画像ボタンの表示だけや
このprimitive単体の成功を、画像取得・保存・KUC実操作の完了証拠にはしない。

### Context menuの接続

context menuはKUCの`ContextMenuPresentation`へhostがcommand catalogを投影する。
root順序は固定referenceのSave / Format / Edit / Ingest、Editは14操作、code submenuは
17種を維持する。描画、開閉、選択target、submenu、focus復帰、overflowはKUCに任せる。
選択されたsemantic commandはtoolbarと同じcore経路へ一回渡し、未知commandは失敗にする。
開閉、highlight、submenu、type-ahead、無効項目の拒否は文書編集ではない。

読み取り専用のcontext authoringはfloatingと区別する。固定referenceのcontextでは
inlineだけ非空選択を必要とし、構造・挿入・codeはreferenceでも有効である。
認識済みauthoringの配送は`handle_action_author_markdown`のreference guardと同じく
本文・選択・revision・履歴・diskを変えずに終了する。未知commandの拒否とcore/低位hostの
ReadOnly拒否は維持する。既知readonly操作は表示中noticeも保持し、操作IDはdispatcherと
共通のCommandCatalog lookupで解決する。Dropdownも既存のcode_block/action条件と同じ
operation集合に従い、未知IDをno-opとして隠さない。Save/Format/Ingestのcapabilityは
このauthoring規則と分離する。

保存は実ファイルに接続したhostで有効にし、memory文書ではdisabledにする。
Formatの表示条件はeditableかつpathの拡張子が`md`/`markdown`（大小文字非区別）であり、
pathを持たないmemory文書では表示しない。formatter・画像取得のportはまだ未接続のため、
該当項目をdisabledにし、操作済みのreceiptや成功結果を生成しない。
これは移行途中の正直なcapability表示であり、当該機能又はroot全体の互換合格ではない。
これらのport接続と実操作検証は公開前に必要であり、disabled項目を完成扱いしない。
right-click targetはKUC-owned UI値であり、hostはgrapheme/座標をbyte選択へ再計算しない。
authoring対象の論理選択はKUCのSelectionChangedからのみ受け取り、実入力検査で確認する。

### Floating authoring controls

hostは共通CommandCatalogからinline、見出し、list、挿入、code種別の操作記述を
KUC floating presentationへ渡す。全iconはKUC catalog、配置/anchor/clip/focus/
dismissalはKUC所有とし、hostにRectやcursorの画面位置を持たせない。
readonlyでは閉じ、選択が必要なinline操作だけをcollapsed caretで無効化する。
選択不要操作はcaretでも有効な記述とし、公開KUC 0.4.2がcaret表示を抑止する
既知差異はKUC #91の公開契約検査を失敗のまま維持する。
floatingのToolbar eventはprimaryと同じcore command経路へ一度だけ接続する。
Opened/Repositioned/Closed/FocusRetained/FocusReturnRequestedはKUCの保持する
UI lifecycle通知であり、host文書の編集として処理しない。
toolbarのdropdown開閉/focus/overflow/group開閉も既知のKUC lifecycleとして
受理し、文書や履歴を変更しない。accelerator通知は対応するCommandActivatedと
同じbatchに発生するため、文書編集はCommandActivatedだけで一度適用する。
未知のdropdown actionやcommandは型付き失敗のまま保持する。

常設primaryへ全Markdown操作を重複して並べない。固定referenceのauthoring配置に
合わせ、authoringはfloating、primaryはundo/redo/searchを接続する。primaryの
整理を、KUCの幅依存挙動そのものの合格や狭幅試験の免除として扱わない。
検索は初期状態で閉じ、Search操作で開き、Close要求で閉じる。query/options/
replacementはhostに保持して再open時にも維持し、非表示とデータ消去を区別する。
検索controlの表示文字列は短いcommand名・記号を使い、KUCのtooltipと
accessibility名には完全な意味を残す。独自SVG、画面幅計算、手動配置は追加しない。
表示はreferenceの短表記に合わせ、`Aa`/`W`/`.*`、方向記号`↑`/`↓`、閉じる記号`×`を
使う。これらのUnicode記号はreference準拠の短表記として導入し、意味の説明は
tooltipとaccessibility名に保持する。
狭幅960の実入力回帰を維持し、広幅1600への変更だけで失敗を消さない。

floatingの正確な構成はinline 4、heading 3、list/quote 3、code dropdown 1、
image 1の12 triggerとする。Link/Table/Horizontal ruleはcontext menuに置き、
追加のfloating triggerとして参考画面と異なる配置を固定しない。
imageはKUC Image iconを使用し、未接続の取得portはdisabledとして未達のまま残す。
core 30操作のUI回帰はfloating 10、context-only 3、code submenu 17を区別し、
別途contextから全30操作を通す。画像を含む全機能合格はこの30操作数とは別である。

### Search scopeと追加機能

KLE検索engineはSourceとMarkdownTextの両scopeを提供するが、KatanA互換の
Storybook hostはMarkdownTextを使用する。固定referenceの
`DocSearchOps::compute_matches`と同じparser option、`Event::Text|Code`の
元source範囲を検索し、URLやHTML属性を除外する。byte範囲はcoreの契約であり、
referenceのcharacter範囲と比較する場合はtest側で単位を明示して変換する。
case/whole-word/regexの有効な検索意味論と検索欄の置換操作は追加機能として検証し、
option値を読まない固定referenceの既存動作を踏襲した証拠とは区別する。

coreは呼び出し時に本文・論理byte選択・revision・read-onlyを受け取る。
IME preedit、commit通知、cancelはKUCのUI lifecycleであり、通知自体からhost本文を
組み立てない。hostはこれらを未対応errorにせず受理し、authoritativeなChangeと
その後の最終SelectionChangedだけを編集transactionへ適用する。commit文字列から
caretを補完することも禁止する。実IMEの証明は別のnative入力証跡が必要である。

通常キー、newline/focus移動、resize、scrollとfocus/scroll要求のackもKUCの
UI lifecycleとして受理し、通知だけで文書・選択・履歴を更新しない。
そのbatchにauthoritativeなChangeがあれば最終SelectionChangedを必須とする。
clipboard要求、gutter activation等のsemantic操作は
この通知分類へ含めず、未接続portを無処理成功で隠さない。
context target要求は接続したKUC menuのUI lifecycleとして受理するが、
値をhostの論理byte選択へ再解釈しない。
byte境界、範囲、revisionを検証し、不正入力は変更前に型付きerrorを返す。
編集結果は変更前後の本文と選択を含むtransactionとして返し、hostは一度だけ適用する。
undo/redoは本文だけでなく選択も復元し、外部更新・分岐後のredoを黙って再利用しない。
履歴が無い状態の通常Undo/Redo要求は、固定eguiの未実行結果と同様にhostのno-opとする。
coreの厳格な`EmptyHistory`だけを明示的に扱い、staleや未知errorをno-opへ変換しない。
編集transactionの適用は作成時の選択も照合する。一方、KUCから通知された通常の
選択移動だけでは現行transaction履歴を無効にしないが、これは以下の固定Undoerとの
互換性が未完了の暫定実装である。undo/redoは本文と履歴revisionを照合し、
記録時の選択を復元する。未通知のcaretを推定することとは明確に区別する。
論理範囲は文書操作の値であり、glyph/graphemeの座標、IME中のcaret、hit testを
coreが計算する許可ではない。検索はliteral/regex、大小文字、単語境界、方向・巡回、
現在一致への単体置換と全件置換を区別し、regexは既存libraryを使う。

検索再計算時のactive indexは固定`DocSearchRefresh`に合わせ、非空なら先頭、空なら
なしへresetする。現在の本文selectionと一致する検索結果を優先して選び直さない。
next/previousは保存したactive indexを基準に巡回し、選択だけの移動を理由に再計算しない。
本文変更・query/option変更の再計算と、navigation要求を区別する。
host unitで選択済みの後方一致、検索後の手動選択、本文変更時のresetを独立に検査する。
検索navigationでの固定hostのscroll/highlightと現hostの選択更新の差は別途未完了であり、
このindex修正だけを検索UIの完全互換と称さない。

検索UIの次段は、固定`process_helpers.rs`のstored active index/scroll要求と
`editor/decorations.rs::render_search_matches`の通常/active強調に合わせる。
navigationを本文selectionの更新で代用しない。公開KUCの
`TextSurfaceAnnotation`/`TextSurfaceAnnotationStyle::Fill`で全一致とactiveを投影し、
`TextSurfaceScrollRequest`の`ByteRange`で対象へのスクロールを依頼する方針とする。
byte rangeはcoreの検索結果から渡し、矩形・文字計測・scroll座標をhostが計算しない。
KUCの既存style値を注釈roleへ結ぶ宣言的dataに限り、独自palette/paint/widgetは追加しない。
本文spansやemoji markingを検索のために作り直さず、元のKUC文字描画経路を維持する。
query不一致/閉じる/不正query/本文変更で注釈が残らないこと、activeの一意性、
スクロールtokenの一回性、文書selection/本文/revision/historyの不変と実KUC描画を検査する。
これは公開APIを確認した設計であり、上記投影と描画・操作回帰はまだ未実装/未実行である。

hostは成功した検索navigationごとに単調な要求番号とpendingなKUC scroll requestを保持する。
番号のoverflowは状態変更前に型付きerrorとする。query/option/本文変更、invalid query、closeは
pending要求を解除するが番号は戻さず、同じ要求を再投影してもKUCのtoken一回性により
再スクロールしない。hostがacknowledgementの矩形やpixel offsetを再計算する必要はない。
強調範囲はrevisionが一致するcore検索結果から生成し、stale・未知の結果欠落・不正active indexは
拒否する。非表示/空結果/既知validation errorは新しい強調や移動を要求しない。
通常/activeの色値はKUCの既存standard styleから取得し、hostに色定数やfont policyを定義しない。
これらの接続はsource作業を先行し、index修正を含む最新型/unit/実KUC検査をまとめて回収する。
hostの原子的なbatch評価で履歴を複製しても、過去の全文bufferを件数分deep copyしては
ならない。coreの不変本文は共有所有にし、cloneによる本文共有と編集時の独立性を検査する。
全件置換は元の検索文脈を保ち、captureを一致ごとに全再走査せず、出力も一方向に組み立てる。
不正regexはcoreで型付きerrorとし、hostは予測可能な入力検証結果としてqueryとerrorを
保持する。KUCの既存の結果/検証presentationへ表示して置換を無効にし、文書・履歴を
変更せず、正しいqueryの再入力で復帰する。window終了やliteral検索へのfallbackで代用しない。
不正queryではKUCの既存navigation capabilityも無効にする。query変更とEnter/上下キーが
同じ入力batchに入る場合は、次のprojectionがまだ反映されていないため、hostも
「resultsなし・既知のquery validation errorあり」のnavigationだけをno-opとして受理する。
query/errorは保持し、本文・selection・revision・履歴を変えない。未知のresults欠落や
stale resultsをこの条件へ含めず、従来どおり型付きerrorとして拒否する。
Markdown全操作と17 code kindは固定KatanAの実処理を比較oracleにし、KatanAへの
Git/path依存を公開crateへ持ち込まない。個別caseの成功を全機能互換へ昇格しない。

比較oracleは`tools/katana-authoring-oracle`の非公開・独立workspaceに隔離する。
固定KatanA Git revisionの公開処理とKLE coreを同じ入力で実行し、全操作と全code kind、
日本語/VS16/LF/CRLF/空行の全有効byte境界の選択対で本文と結果選択を照合する。
そのGit依存とGUI依存はKLE公開crateの依存グラフへ入れない。

### Undo時間groupingの未完了差分

固定KatanA `4f6a628`の通常multilineはlockfile上egui 0.36.1のUndoerを使用する。
0.36.2は独立oracleの互換比較対象であり、固定版ではない。
根拠は`katana-ui/src/views/panels/editor/text_edit.rs`、`editor_undo.rs`、
locked eguiの`widgets/text_edit/builder.rs::events`と`util/undoer.rs`である。
親が実sourceを確認した段階であり、現coreの実装済み互換性を意味しない。

- 編集可能かつ本文TextEditにfocusがある場合、入力前後の両方で本文とcursor rangeの組を
  同じframe時刻でfeedする。根拠は固定egui 0.36.1の`builder.rs`の`handle_events`から
  `events`への条件付き呼出しである。互換0.36.2の行番号を固定sourceへ流用しない。
  条件を満たす入力なしframeもfeedするため、
  入力発生時だけ呼ぶ設計とは一致しない。一方、検索field/toolbarへfocusが移ったframe、
  readonly、非表示のeditorへhostが無条件feedする設計も採用しない。
- stable 1秒は同じflux状態が続いた分岐で評価し、auto-save 30秒はflux状態が
  変わった分岐で評価する。単に「30秒後に無条件保存」と読み替えない。
- 初回feedは基準pointを作る。上限100は編集回数でなく保存point数であり、
  `add_undo`の重複抑止・先頭除去とRedo時のpoint再追加まで比較する。
- 選択だけでも状態の組は変わる。Redo可否は現在状態と最後のpointの一致に依存し、
  feedによるRedo消去もある。現在のrevision-only検査を互換と扱わない。
- `DocumentEditOps::handle_replace_text`、format、diff review applyの外部変更は
  `EditorUndoOps::record_external_change`へ入り、本文同値ならskipし、異なる場合は
  before本文と参照cursorを即時`add_undo`する。after cursorは元rangeを文字数へ
  clampした値であり、Markdown変換の結果selectionや末尾caretと同じと推測しない。
- 通常の`handle_action_author_markdown`と`handle_action_insert_raw_markdown`は
  `handle_update_buffer`とpending cursorを使い、上記の即時checkpointは呼ばない。
  次のTextEdit入力前後feedへつながる経路と、format/lint置換/diffの経路を区別する。
  「Markdown操作は必ず一操作一checkpoint」とは分類しない。根拠は
  `app/action/process_authoring.rs`、`app/document.rs`と上記helperの全呼出し箇所である。

時間groupingと履歴状態機械は中立coreの責務、単調時刻・各frameの呼出し・
入力/外部commandの区別は独立hostの責務とする。UI型やOS時計をcoreへ持ち込まず、
KUCが通知した論理selectionだけを使う。参照cursorの折返しaffinity等とbyte rangeの
対応は未確定であり、文字数差や座標から欠落情報を推定して実装しない。

cursorの同値性もsourceに従う。固定epaintの`CCursor::eq`はindexのみを比較し、
`prefer_next_row`だけの変更はUndoerの別pointにならない。一方、固定eguiの
`CCursorRange`の導出PartialEqには`h_pos`が含まれる。保存pointには元cursor値が
保持されるため、同値性と復元時のUI状態の保持を区別し、byte範囲だけで完全一致を
断定しない。oracleのidentity回帰はこのsource契約を対象とするが、未実行である。

### 履歴だけの独立比較入口

時間履歴の差分回帰は現時点ではKatanA UI全体を依存するauthoring oracleにある。
UI graphを再構築せず同じ状態機械を比較するため、非公開の独立workspaceを
`tools/katana-authoring-oracle/history/`へ追加する。依存は中立KLE coreと固定
registry `egui =0.36.2`（default featuresなし）のみとし、KUC/eframe/KatanA UIを持たない。
新しいテスト入口は既存の`src/tests/undo_reference.rs`と
`src/tests/timeline_differential.rs`をpath moduleとして直接参照する。比較ロジックや
期待値をコピー・変更せず、既存の全authoring oracleとそのgateもそのまま維持する。
共有timeline moduleの子には明示pathを付け、別入口からの参照でも同じ子sourceを解決する。
moduleの配置指定以外は変更せず、formatterの子探索省略を成功条件にしない。
これはfocused回帰の追加入口であり、全体検査の置換や除外ではない。

新workspace自身のlockを生成してから、locked/offlineの実testを行う。依存treeに
KatanA UI/KUC/eframeが含まれないこと、同じsource hashを使うこと、固定Undoerの
baseline・identityとcoreの時間列/容量/Undo/Redo/全探索の実件数を確認する。
unitだけの自己整合性を参照同等性の証明にせず、oracle合格後にもhostへのframe feedと
実UI選択復元のgateを残す。Justfileには専用入口を追加し、既存full gateを弱めない。

復元の実操作回帰には`abcdef\nx\nabcdef`を使う。KUCの全選択から左移動で先頭へ戻り、
右6回と下移動で短い2行目のbyte 8へ移動する。フォーカス継続の初期frame後は時刻10.0
から単調に進め、11.0の下移動後、13.0の無入力frameで安定期間を経て
`?`を入力し、Undo後の本文とbyte 8の復元を確認してから下移動でbyte 15へ戻ることを
要求する。同じ長い行へ戻るための希望水平位置を、短い行末のbyte位置と混同しない。
時刻はRawInputの制御値であり実時間sleepを使わず、cursor/座標をhostへ直接注入しない。
Undoなしでbyte 8から下移動してbyte 15へ戻る対照ケースも同じ入力経路で検査する。
この回帰の実行前に、公開API調査だけでKUCの不具合又は全履歴復元の可否を断定しない。
失敗時は固定Undoer、frame feed、KUC通知/同期のどの差かを切り分け、UI状態をKLEへ
複製する修正は採用しない。byte選択が正しく戻った事実だけで完全互換とも判定しない。

実装前に固定Undoerと独立時刻列で比較する。初回、無入力、1秒の直前/一致、
30秒の直前/一致、継続入力、選択のみ、同値変更、外部変更、Undo中のRedo分岐、
100を超えるpoint、日本語/VS16を対象とし、本文・方向付きselection・可否を照合する。
同時刻の前後feedも含める。文書revisionとdirtyは本文変更時だけ更新し、
selection-only履歴を文書変更へ変換しない。実時間sleepで境界を偶然通さない。
この比較、host接続、正式UIの実行が揃うまで現transaction履歴の合格を
KatanAのUndo/Redo互換性へ昇格しない。
この検査は編集意味論の比較であり、KUC描画/実IMEや三OS媒体の証明には使わない。

#### 中立timelineの実装順序

#### Stateの単一履歴backendへの移行

private hostのState.historyは `Direct(HostHistory)` と `Observed(ObservedDocumentHistory)`
の排他的なownerへ移す。既定はDirectとし、既存直接操作の結果・エラー・countsを変えない。
外部clockと真正KUC snapshotを受けるhost portは候補State上でDirectを消費して移行し、
before/afterの全検証成功後だけ置換する。失敗時に実履歴・Redo・文書・通知・IOを変えない。
State cloneは一回の未確定候補に限り、恒久的な二つのtimelineは作らない。

Observedのraw編集は既存engineのPendingLiveへ進め、直接操作ごとのcheckpointを増やさない。
snapshotの無い状態をDirectへ降格せず、UI選択をfabricate/normalizeしない。表示用のcountsは
真正current又は明示的な未観測currentを基準にcoreの同じcounts policyで計算し、未観測点を
timelineへfeed/保存/復元planの到着点へ入れない。No-op取引は既存Pendingを消さず、
新たな未観測状態にも進めない。countsはsnapshot復元の認可には使わない。

ObservedのUndo/Redoは実engine planを候補Stateにだけ反映し、必要な真正UI snapshotを
candidateの一回復元待ちへ保持する。一般の即時effect driverは、復元待ちを検出したら
外部IO・State/session/journal/noticeのcommitより前に型付き拒否する。UIを無視して本文だけを
成功としない。同batchの後続編集や重複restoreは対応契約が揃うまで候補内で拒否する。
このbackendを通常Storybookで有効にするのは、candidate投影・実KUC復元・IO rollback・
finalizerを接続した後とする。公開host portを足したことを通常画面の完成へ数えない。

再観測の締切は同じState所有者から読み出す。host portは文書identity・root binding・
現在の真正観測と復元待ちを検証し、Observedでは既存engineの時刻APIだけを呼ぶ。
Directは外部観測をまだ開始していないため締切なしを返す。読取りで移行・feed・
checkpoint・時計取得・再描画要求・IOを実行しない。native/headlessの予約は後段で接続する。

#### 即時driverの準備と確定の分離

通常rootのfinalizer接続に先立ち、同じevent処理を使う非Cloneなprivate候補所有者へ
State clone/session install/journal fork/recovery計画/event適用/pending検査/journal準備/
session captureをまとめる。外部writeと実State/session/journal/recoveryの交換は確定側だけ。
準備の失敗や候補の放棄でそれらを交換しない。clipboard取得など既存event処理に含まれる
readまで無副作用とは主張しない。元のevent順序とエラーを維持する。

この段階の即時driverは、従来どおり実Stateの排他的borrowを準備からIO・確定まで保持する。
長期保持tokenを公開せず、再認可の無いframe越しの確定や候補lease発行には使わない。
IO成功後は既存の非失敗交換だけを行い、PendingHistoryRestoreを成功へ読み替えない。
候補投影/一回rebind permit/実UI restore/rollback/finalizerは別の未完工程とする。

検索sessionの候補は期待元値と候補値を所有する非Cloneな値へ分離する。
PreparedBatchには実sessionの可変参照を保持させず、確定先だけをSessionOwnerが借用する。
IO前に候補/確定先の種別と期待元値を検証し、不一致は型付きで拒否する。
成功時は実確定先と候補値を一緒に所有するPreparedSessionCommitを返し、IO後は非失敗で交換する。
値一致を文書/rootの認可に使わず、既存のsource/binding/projection guardを維持する。
既定driverは引き続き実State/sessionの借用を全工程で保持し、frame越しの公開を有効化しない。

#### UI復元準備用の文書候補投影

次にprivate hostへ、実文書を先に交換せずにKUC rootへ候補本文を同期する内部leaseを追加する。
callerが予約済みの単調なprojection番号を検証し、同じ文書identityを持つ独立State/noticeを
候補から作る。navigation journalは分離し、standalone/workspaceの通常投影準備やrecovery確定を
呼ばない。KUCの既存token/style/status生成を再利用し、描画・font・focus・hit testを複製しない。

このleaseは選択復元の同期専用であり、対話可能なpreview画面ではない。
document/selection-dialog batchの配送は型付きで拒否し、動的clipboard resolverも実処理を呼ばない。
rootの別global/dialog port全体を無効化したとは主張せず、入力の処理には絶対に使用しない。
既定leaseは変更せず、workspaceの全child lease、Source rebind permit、UI復元後のcommit/rollback、
finalizerは別工程のままにする。現在FocusedEditableでないrootへfocusを強制しない。

実KUC rootに候補を同期して真正snapshotを復元しても、実本文/履歴/notice/disk/非空journalが
交換されないことを回帰する。候補とsnapshotの本文不一致拒否、予約番号不一致拒否、当leaseの
document effect拒否も確認する。これは通常StorybookのUndo成功や実OS入力の証拠にはしない。

候補の生成入口はprivate demo hostの非Clone所有者に限定する。現在の実StateからUndo/Redo候補を
作り、真正な復元snapshotが必要な遷移だけを受け付ける。候補の検索派生値を再構築した後、
実hostのprojection番号を予約する。通常入力driverのPendingHistoryRestore拒否は変更しない。
候補lease発行前に元の文書identity、本文/選択/revision/read-only、予約projectionを照合する。
これは表示準備の失効検査であり、外部IOや履歴commitの認可には使用しない。
当所有者にcommit APIを付けず、実State/journal/sessionを確定するframe coordinatorとは分離する。

#### 真正復元と要求所有者の結合

文書確定側は、呼出し側が返したboolや任意のOkをUI復元の証明にしない。
egui adapterの既存PreparedUiSelectionRestoreへ、所有要求を復元する追加portを設ける。
要求はRc<KucUiSelectionRestoreRequest>で渡し、KUCの実restoreが成功した時だけ、
private constructorを持つ非CloneのRestoredUiSelectionを返す。元のrestore_onceは変更しない。
receiptは同じKucRootBindingの排他的借用と要求Rcを保持し、IO/状態確定が完了するまで
呼出し側がrootへ別の同期や入力を加えられないようにする。照合はsnapshotのEqではなく
発行した要求Rcの同一性で行う。snapshotのEqはroot/document identityを比較しないためである。
commit側は自分が発行した要求との一致とsource/stamp/projection/sessionの再検査を別々に行う。
receipt単独は文書commitの許可ではなく、別要求・別文書・別sourceへ流用しない。

既存の実KUC root/Context入力経路で、真正復元成功と同一要求の照合、別要求の不一致、
duplicate request拒否、foreign root拒否を回帰する。receiptの再利用と生存中のroot再借用は
compile-fail doctestで拒否する。KLEにselection/focus/IME/font/hit-testの実装は持ち込まない。

#### source借用中の候補同期

frame coordinatorは、文書候補の生成から真正UI復元とIO確定まで、実owner/Stateの排他借用を
維持する構成を優先する。通常providerを復元中に再呼出しすると同じownerを借り直すため、
adapterには呼出し側が準備したKUC leaseを同じ既存rootへ同期する追加入口を設ける。
これは既存show APIと同じopaque leaseの所有移動であり、新しいrootやUI実装を作らない。
既存provider経由の入口は変更せず、追加入口も同期だけではcommitを許可しない。

private hostの準備所有者は、staged effectの元scope/stamp/文書/編集番号を検査してから、
独立candidate/session/journalを作り、単調なprojectionを予約する。候補と元Stateの投影生成は
元sourceを借り直さず、隔離した表示hostから行う。Workspaceの全child leaseを欠落させない。
KUCへ戻す要求は準備所有者が発行してRcを保持し、受け取ったreceiptが同一要求か検査する。
実rootの復元失敗ではIOせず、IO失敗では元Stateを交換しない。どちらも元投影と真正before
snapshotへrollbackし、rollback失敗は元の失敗と区別したterminal errorにする。
保存済み外部ファイルを無根拠に巻き戻したとは報告しない。Applied通知は確定成功後だけに出す。

この接続は別の未完工程であり、候補表示や復元receiptだけで通常coordinatorを有効化しない。
discardされたpassのpending effect破棄、Context終了後のheadless finalizer、次frameのworkspace
更新より前のnative finalizer、終了時flush、安定観測timer、復元後の新しいmedia frameを実装する。

#### 観測済み単一履歴操作の確定接続

履歴用Workspace childを合成する際は、retained sessionのidentity/correlationだけでなく、
同じsessionの実配送portも発行revisionと凍結catalogへ更新する。文書Stateを借り直さず、
準備済みcatalogとsessionの既存weak owner/stampを使う。owner排他借用中に更新し、
候補失敗時はrollback合成でも同じ手順で単調revisionへ更新する。表示が残るだけでは不十分であり、
通常provider再同期なしでUndo/Redo・rollback後の実tab操作が適用されることを回帰する。

次の接続単位はprivate demo hostの`restore_history_with_ui(redo, binding, editor)`とする。
実Stateはhost自身のRefCellから直接借用し、候補準備、KUC同期、真正復元、確定またはrollbackが
終わるまでその排他借用を保持する。configured providerを復元中に呼び直さず、前節の明示lease
入口を使う。この入口は既に観測済みの単一Undo/Redo専用であり、複合input batchの代替ではない。
通常画面を有効化せず、Workspace owner/scopeの継続認可は次のcoordinatorで追加する。

表示専用所有者と確定入口は、独立State、journal fork、既存State.undo/redo、真正target snapshot、
検索派生値の更新、PreparedJournalCommitを作る同じ候補準備を使う。履歴policyを複製しない。
表示専用所有者はこのjournal commitを破棄し、従来どおりsourceを書き換えない。
確定入口は現在のbinding/観測を検査し、未消費raw入力やpending restoreを拒否してから候補を作る。
新しいprojectionは実Stateの単調なallocator規則に従って予約し、source再借用をせず隔離表示hostを
組み立てる。元の本文/履歴はこの段階では交換しない。

同じ既存rootへ候補を同期し、所有者が発行したRc requestの復元が成功したreceiptを受けてから、
候補のpending restoreを解除し、Stateとjournalを非失敗で確定する。receiptのroot借用はこの交換まで
保持する。この単一履歴入口は外部ファイルwriteを行わず、保存済みfileは変更しない。
同期/復元が失敗した場合は、source Stateから新しいleaseを作り、操作前に同じ実rootから採取した
真正before snapshotを復元する。元の失敗とrollback失敗は別の型付きvariantに保持し、rollbackが
失敗した経路を正常継続として扱わない。文書履歴の確定はどの失敗経路でも行わない。

実入力で作った観測履歴に対するUndo/Redoの本文・選択・counts、file不変、binding拒否、同一hostの
別実rootでの復元拒否とrollback、別文書rootによるterminal rollback拒否を検証する。
同一batch内のText→Undo→Textや通常/native finalizerの完成は、これらの成功とは分ける。

#### Workspace子投影を欠落させない履歴接続

実クリック回帰で、候補leaseが表示専用preview routerのまま残り、tab操作時の文書Blur通知を
OpaqueHostEffectとして拒否することを確認した。表示専用preview API自体は変更しない。
復元候補専用のlease組立では、表示token/statusを隔離candidateから作り、router/配送journal/
context resolverは既存の実source用factoryから生成する。実Stateを借り直さず、候補に準備した
revision/projection/journal viewとactual source Rc/noticeを使用する。Workspace scopeも実owner、
元binding stamp、新しい発行projectionへ結合し、通常のsource guardを省略しない。
候補のUI同期からState/journal確定までは実State RefMutと真正復元receiptのroot排他借用を保持し、
事前設定したsource配送先に入力できるのは確定又はrollback完了後だけとする。失敗時のrollbackも
実sourceの旧本文と新単調projectionに結合した通常配送先を構築する。previewの任意Okや
通知破棄へ切り替えず、既存router/clipboard/notice/IO方針を再利用する。

上記のdocument-only leaseをWorkspace rootへそのまま渡してはならない。KUC 0.6.0の通常同期は
省略されたtab stripをclearするため、復元成功後もrollback後もタブが消える。
汎用同期をKLEに複製せず、既存KUC child leaseを次の所有境界で合成する。

- hostの公開document-only入口は`EguiTextCommandSurfaceEditor<LeaseProvider>`だけを受ける。
  任意providerを扱う実処理はcrate内のcomposition付き入口へ限定し、公開の任意callbackにはしない。
- Workspaceの公開入口は`WorkspaceLeaseProvider::restore_history_with_ui`とし、実ownerのRefMutを
  準備から確定/rollbackまで保持する。現在のactive hostと文書bindingを使い、独立した任意hostを
  Workspaceの履歴確定先として指定させない。元staged effectのscope認可は後続coordinatorで加える。
- source Stateを排他借用する前に、現在の真正retained tab sessionから候補用/rollback用のowned
  child projection planを準備する。既存TabCatalog、session identity/correlation、IssuedDragCatalog、
  本物のLeasePortを再利用し、snapshot準備で既存sessionのrefresh/invalidateやrecovery確定を行わない。
- source借用中はprepared planからだけchild leaseを発行し、sourceを借り直さない。sourceの候補
  dirtyは投影データとしてactive tabへ反映する。projection番号はactualに発行した番号へowner側も
  単調に進め、unused rollback用の番号を先に予約しない。候補とrollbackのどちらも同じ全child
  composition経路を通す。現在のfunctional Workspaceの追加childはtab strip、文書statusは既存
  document leaseが所有する。今後slot追加時も通常/復元の両経路を同じcomposition定義で更新する。
- 同期準備のrootへ入力を流さない。確定後の正常なprovider同期より前の追加描画が必要な検査では、
  adapterから既存KUC rootのcurrent show/forwardをそのまま呼ぶ。新しいleaseを発行して欠落を隠さない。

回帰はUndo成功後と同一host別rootでの失敗/rollback後に、provider再同期なしで実KUC rootを描き、
AccessKitの文書tab buttonが残ることを検査する。描画/geometry/labelの汎用実装や偽のproposal portは
追加しない。document-onlyの限定成功をWorkspaceの成功として扱わない。

#### 通常staged batchの観測付きatomic確定

通常のtext/selection/authoring/search batchは、既存PreparedBatchとSessionCandidateを共用する。
High reviewで任意before/afterの公開packet constructorは別root/別frameを混入できるP1と確認したため、
採用しない。packetとpending effectのobserved消費入口はcrate内部へ限定する。公開入口は
StagedDocumentFrame自身を一回消費するshow_observedとし、その中で同じ実editorの
show_with_before_input_observerを一回だけ実行する。汎用UIやKUC観測の生成を複製しない。
private hostの通常依存へeguiを追加してはならない。既存ASTのmanifest境界を維持する。
UI引数の保持と実呼出しはegui adapterの非CloneなPreparedEditorFrameが所有し、実editor/UI/forwarder
を排他借用する。launcherだけがこの一回draw portを作り、hostのshow_observedへ所有移動する。
hostはそのopaque portのobserverを使って同一queueを入力前に検査し、egui::Uiを扱わない。
描画前にそのqueueへ既存effectがないことを確認し、戻り値のsealed ObservedStagedDocumentFrameは
そのqueue、真正before/closed frame/receipt/time/bindingを所有する。任意観測のsetter/constructor、
Clone、別effectへのpacket取出しは公開しない。consume時は同じqueueの実effectだけを一回確定し、
別providerのqueue・複数effect・discard無効観測はIO前に型付き拒否する。value Eqをidentityにしない。
新しい履歴policyや別のIO driverを作らず、候補Stateの準備工程へ真正before/after observationを
追加する。private hostが所有する入力観測値はtime/bindingとKUCの両observationを保持し、
最終消費時にsnapshotを取り出す。discard後の無効snapshotやpending raw入力はIO前に拒否する。
UI snapshotの任意Eqをsource認可にしない。既存scope stamp/projection/edit revisionのguardと
実owner/State/sessionの排他借用は準備からIO、非失敗確定まで維持する。

候補内で共有feed_candidateを使ってbeforeを観測し、presented raw文書を開始し、元の
apply_eventsでKUC通知を適用する。その候補のraw文書を一回取り出してafterを観測し、
全て成功した候補だけを既存PreparedBatch::commitへ渡す。history/本文/searchのどれかが失敗すれば
source/実session/journal/外部fileは変更しない。元の即時driverは互換維持する。
この入口もsource準備でPendingHistoryRestoreが出るbatchはIO前に拒否する。単一UI復元接続や
KUC #132の同一batch処理を迂回しない。default/native/media finalizerは別の未完工程とする。

actual Context入力と実staging effectで連続入力のcoalescingを確認し、無効観測/foreign binding/
旧source/IO拒否でsource・履歴・session・journal・fileが部分確定しないことを回帰する。
テスト用の偽snapshot、直接本文代入、no-op transport、provider再同期による修復は使わない。

#### discarded passの文書配送回帰

2026-10-30の公開KUC単体比較でも、非discardは変更1件、discard後の最終frameは変更0件で
入力が外部文書へ届かないことを確認した（KUC #137）。effectが0件であることや真正な最終
snapshotが取得できることだけを、論理frame全体の入力なし証明にしてはならない。
現段階のsealed ownerはNoEffectを拒否し、focused idleの安定時刻をsourceへ確定しない。
境界前後の入力なし実frameでもこの拒否と本文/履歴/file不変を回帰し、後続のidle経路は
全passの入力なしを証明する公開契約、実scope/revisionの封印、既存PreparedBatch経路が
揃ってから接続する。任意bool、空EventBatch、RawInputの再送で不足を迂回しない。

原因切分け用のpublic KUC presentation/encoder/router組立は製品のclosed test driverへ混入させない。
既存の独立`global-shortcut-probe-20261029`へtext multipass契約検査を置き、KLE製品は従来どおり
opaque portのみを使う。独立した二対照も保護controllerの必須stageへ残し、probeのmanifest/lock/
元global検査と新規text検査の全sourceをprepare時の不変manifestへ追加する。製品ASTの禁止型、
既存のSource閉包対象や閾値を緩めて独立reproを入れる方法は採らない。

通常finalizerの接続前に、実Contextで最初の描画後にrequest_discardを行う回帰を置く。
各passで実staging frameを開き、次のpassへ進む時に前のstaging frameを破棄する。
Context終了まで実文書/file/履歴は変更せず、破棄されたKUC UI snapshotは再利用できないこと、
最終passの真正snapshotだけが利用可能なことを確認する。Context完了後に最後の実effectだけを
消費し、一度だけ要求本文へ更新されることを検査する。入力の再送・fixture本文代入・固定wait・
最初のpassのeffect再利用で成功させない。失敗する場合もfinalizerを有効化せず実ログを保持する。

この入口は `prepare_history_preview(redo: bool, binding: HistoryBinding) -> Result<PreparedHistoryPreview, HostError>`
だけを公開する。準備前に同じ所有者の `history_next_stable_observation_time(binding)` でdocument/rootと
真正の観測履歴を検証し、元のdocument UUIDと完全な `DocumentSnapshot`、候補 `State`、予約projection、
真正の `KucUiSelectionSnapshot` を非Clone所有者へ保持する。cloneした候補でのみUndo/Redoを実行し、
`PendingHistoryRestore` とtarget snapshotが揃う遷移だけを受理する。Direct移動、no-op、target無しは
`History(MissingObservation)` とし、他の失敗は読み替えない。候補移動後には検索派生値を再構築してから、
実sourceのprojection revisionを予約する。

`issue_lease(&self, host)` はdocument identityと元snapshot全体を再照合し、本文変更、revision変更、
selection/read-onlyを含む他のsnapshot不一致を型付きで拒否する。既存のpreview lease発行が予約projectionも
照合する。これは表示準備用だけであり、commit、通常UIの有効化、IO、navigation recoveryを追加しない。

#### 検証中の書込み禁止

prepareからpostflight回収までは、生成先がignoredでも書込み担当の補助agentを動かさない。
入れ子patchの生成も書込み作業として扱い、担当を閉じてからfmt/prepare/launchする。
検証中の並行作業は親の読取りに限り、実装は検証の回収後に再開する。
source snapshotやGitstateに不一致があれば、その実行は合格に使わない。
検出差分を保全し、既知の正確なハッシュへ修復してから全保護条件で再実行する。
検索語: source-freeze、no writing agents、nested patch、postflight mismatch。

#### 文書effectの確定待ちキュー

通常履歴のfinalizer接続に先立ち、非公開hostの `WorkspaceEffectScope` に明示的な
frame限定stagingを追加する。既定の即時経路は変更しない。providerのcloneで共有する
登録slotから、一つの非Cloneなframe ownerを発行する。既存frameが開いていれば重複開始を拒否する。
そのframe向けに発行したscopeだけがbatchと元binding/projection/revisionおよびdeliveryを
一回移送し、受付時には本文・IO・journal・session・notice・Applied outcomeを変更しない。
順序付きの非Cloneなeffectをtakeで一回取り出す。各effectの明示consumeは元scopeを再検証して
既存の即時driverへ一度だけ渡す。元認可を現在対象へ付け替えない。複数batchを一つの
atomic取引へ統合しない。元scopeを再利用することで全既存command分類と失敗規約を保つ。

frame discard/owner放棄時はqueueを無効化し、保留deliveryをrejectする。既に発行した遅着scopeも
型付きで拒否し、即時経路へのfallbackを禁止する。閉じたframeからtake/consume/replayはできない。
実Workspace owner/lease/effectで未commit・take後一回適用・放棄・遅着・stale・borrow競合を検査する。
このopt-in基盤だけでは通常画面の履歴接続、最終pass判定、Undo UI復元、保存rollbackは完成しない。
通常経路の有効化は、それらを接続して既存全操作の回帰を検証した後に行う。

focused idleの再観測時刻はcore timelineが非変更APIで算出する。
`next_stable_observation_time` はfluxの実latest-changeと既存安定時間から保守的な
絶対時刻を返す。時計取得・repaint・UI型・checkpointの実行は行わない。
実時刻へ丸めた差が安定条件へ達しない場合は次の表現可能時刻を選び、有限値が
存在しなければ `InvalidTime` を返す。flux無しはNoneとし、呼出しそのものでは
履歴点・Redo・flux・最終受理時刻を変えない。実frameでのfeedとnative/headlessへの
接続は別途必要であり、時刻APIの実装だけを通常履歴の完成とは数えない。

先に`EditingTimeline<S: Clone + PartialEq>`をcoreへ追加する。payloadの意味・UI型・
時計取得を持たず、呼出し側が渡すstateの比較/保持と時刻によるcheckpointだけを担う。
既定の上限100 point、stable 1秒、変化中30秒、重複抑止、Undo/Redo分岐を固定版と
照合する。`feed_state(seconds, &state)`は同時刻を許可し、非有限・負・逆行時刻を
型付きエラーとして変更前に拒否する。`checkpoint`は外部変更のbefore point記録用とし、
その場でRedoを消すなど固定版にない効果を追加しない。Undo/Redoは空ならNoneとする。
既存transaction履歴のAPIやhost接続を同じ変更で置換しない。まずcore unitと実eguiを
使うoracleの同一時間列で比較し、その後に入力前後/idle frame、外部command、KUCから
受領するselectionの保持をhostへ接続する。revision/dirtyはtimeline payloadに混ぜず、
本文変更の効果として既存文書契約に従って扱う。比較・接続前のtimeline追加を
エディターのUndo互換性達成とは報告しない。

#### 実TextEditのframe参照とUI状態の所有

参照の版は固定Git sourceと選択された互換版を区別する。固定4f6a6287の実Cargo.lockは
egui/epaint 0.36.1、KML 0.19.4である。既存history/親oracleのegui 0.36.2は選択された
互換版であり、以下の既存19件の成功を固定lock 0.36.1の実行結果とは扱わない。
undoerの差はstd/core参照だけでも、TextEdit builderにはevent filter/最小サイズの変更が
あるため全体同値は推測しない。以前の「固定egui 0.36.2」という表記にはこの区別を適用する。

非公開の独立`history-locked/`入口を追加し、既存19件のsourceを複製せず直接共有して、
egui/epaint/ecolor/emath/default_fontsの0.36.1 familyで実行する。型の同一性回帰と
manifest/lockの固定版照合を維持し、0.36.2の既存入口も互換比較として残す。
これをauthoring品質gateと隔離prepareへ結合するが、公開KUC/egui依存は変更しない。
このfocused入口も完全な固定KatanA native graphや三OS入力の証明ではなく、他の
固定source/lock/profile/実行/media義務を除去しない。旧版は参照対象として意図的に保持する。

互換比較版egui 0.36.2の実`TextEdit::show`、制御時刻、文字入力とCommand-Zを使う5対照を
既存の独立履歴oracleへ追加した。正規`Context::run_ui`への補正後、全19件と標準AST/
厳格Clippyが成功した（`tmp/acceptance/history-frame-api-gates-20261021/`）。
stable前の外部本文変更は初期pointへ、focused idleでstableとなった後の変更と
明示before checkpoint付きの変更は直前本文へUndoした。unfocused idleではfluxが
安定pointへ進まないことも確認した。外部本文代入は実FS保存失敗の代用証明ではない。

この差を接続するための責務は次で固定する。

- 中立coreは既存`EditingTimeline<S>`の時刻・同値性・checkpoint・Undo/Redoを担う。
  UI型や希望水平位置/折返しaffinityの計算を追加しない。
- KUCは公開full-rootで入力前後のUI選択state、focus/編集可否による観測有効性と、
  UI選択stateをopaqueに保持/復元する契約を担う。discard/multipassの暫定stateを
  consumerが二重確定しない。既存APIを利用できる場合も公開root回帰で確認する。
- 非公開hostは本文とopaqueなUI選択snapshotを履歴payloadへ結び、確定frameの観測を
  coreへ渡す。本文のrevision/dirty/保存baselineと、UI状態の同値性を混ぜない。
- adapterはopaqueな契約のrelayに留め、UI stateの読取りやcaret/座標補完を持たない。

状態の同値性と復元要求の検証は分離する。同一UI状態を別frameで捕捉したsnapshotは
同値であり、emission ID、correlation、文書/projection revisionなどの配送metadataだけで
履歴のfluxを変化させない。snapshotは後続の復元要求にも再利用できる一方、同一の
復元要求は一回だけ実行する。異なるroot/文書や不正なsnapshotの拒否を維持し、
保存→移動→復元→移動→同snapshot再利用の実root回帰で確認する。

この汎用UI契約は[KUC #97](https://github.com/HiroyukiFuruno/katana-ui-core/issues/97)へ
依頼した。これはKUCへ編集engineを移す依頼でも、新たな不具合を実測済みとする報告でも
ない。#95のLeft対照の公開修正待ちと、検索欄置換の選択policy確認は別の検査条件である。
公開契約と実root回帰の確認前に、byte selectionだけの履歴を完全互換へ昇格しない。

2026-10-27の現行確認では#97はCLOSED、公開KUCは0.5.1であり、adapterに公開snapshot/restoreの
relayが存在する。上記は依頼時の履歴であり、現在のhost時間履歴接続を#97の公開待ちにはしない。
実rootの接続前回帰は`tools/kle-storybook/src/host_ui_selection_tests/ui_selection_adapter_tests/`
に置く。通常hostの`EditingHistory`は未置換であり、sourceの追加と実行合格を分ける。

接続前の回帰では公開adapterと実rootを使い、確定したopaque snapshotを既存の
`EditingTimeline`へ直接渡す。実キーボードによる選択移動後にsnapshotが変わり、
Undo/Redoで返ったsnapshotを公開restoreへ渡して同じUI状態へ戻ることを照合する。
同じ保存snapshotから新しいrequestを作って再利用し、別frameの配送metadataだけでは
意味上のsnapshotが変わらないことも確認する。UI内部のcaret/affinityを読み出さず、
本文の変更や偽snapshotを作らない。このfocused回帰はhostの履歴接続や本文Undo、
実IME、三OS、動画の同一run結合の代替ではなく、実行するまではsource追加と記録する。

次の接続前回帰では、同じ実rootとhostで本文変更も伴わせる。
日本語とVS16付き星を含む原文と、実入力後の本文を、それぞれKUCの確定snapshotと組にして
既存`EditingTimeline`へ保存する。timelineが返した値をhostへ直接代入せず、公開KUCの
Undo/Redoボタンを実opaque continuationで操作し、実host本文が対象値に戻ったことを先に
検査してから、その本文に対応するsnapshotを公開restoreへ渡す。次の実frameでUI状態を再観測し、
snapshotと本文の両方が一致することを要求する。revision/dirty/履歴も独立した期待値で検査する。
これはKUCのdocument bindingを検証する前提回帰であり、通常hostの時間feedや履歴実装を
二重管理へ変えたり、暫定の一操作一履歴を完全互換へ昇格したりするものではない。

#### 履歴payloadの所有権移行

直接操作用HostHistoryから観測付き履歴への移行は所有権を消費する型変換にする。
二つのundo配列を通常stateへ併設しない。coreには状態を消費変換するmap_statesだけを追加し、
points/redo/flux/last_timeを保持する。UI型、時計取得、文書/root判定はcoreへ追加しない。
変換に失敗した場合は元履歴を返せる型付き失敗を保持し、暗黙resetや履歴破棄をしない。

非公開hostの観測付きpayloadはrevisionを持たない実本文/方向付き選択と実KUC snapshotを持ち、
同値性から配送metadata/revision/内部point識別子を除く。既存Direct点の識別子だけを用い、
初回の実観測を現在点へ結ぶ。別の過去点へ同じUI情報を流用せず、余分なcheckpointも追加しない。
Direct由来の実before選択によるUndo/Redoを維持し、初回UI境界を無操作Undoで飛ばさない。

観測付き履歴の編集は型付き未観測のlive状態へ進め、真正after取得後にtime feedを行う。
raw入力本文とMarkdown command後のlive本文を分離する。両者が異なる場合、履歴feedはrawの
実UI対だけを対象とし、liveのUIが得られるまでchecked counts/履歴移動は観測不足を返す。
文書revisionはlive snapshotの認可に使い、raw pointの架空revisionを生成しない。
Undo/Redoは候補履歴・実EditTransactionの結果・必要な実UI snapshotを一つのplanとして返し、
通常Stateへ即座に代入しない。caller側のroot復元/IO/commitは後続coordinatorが担当する。
この観測付きengineを通常画面に接続するまでは、既存Stateの直接履歴を勝手に無効化しない。

#### 投影同期後・入力前の接続計画

公開KUC0.5.1のbefore observationとclosed frameのafter observationを用いる。
snapshotはFocusedEditableかつcommittedの時だけ存在し、before/after phaseとframe numberは
公開されている。clock/pass/discard値はこの型にはなく、入力所有者の既存Contextから渡す。
snapshotの等値だけではroot/document一致を証明できないため、所有者の文書identityと
KUCによるrestore検証を省略しない。opaque値の内部読み出しや架空snapshotは追加しない。
公開KUCのafter observationはon_end_passまでPENDINGであり、show/forward直後のcallback内では
snapshot()がNoneになる。closed observationを保持し、Context終了後などcommitを確認できる
境界で取得する。Noneをbefore snapshotやbyte範囲で補完しない。後続passでdiscardされた
observationも公開availability/snapshotで拒否する。時間履歴の結合時にはこの遅延と
同frame内のUndo/Redo効果の順序を実rootで検証し、未検証のまま上流API不足と断定しない。

現adapterのclosed frame callbackはforward完了後であり、入力前hookとして使わない。
また単独のui_selection_before_inputをprovider同期前に呼ぶと、外部で変わった本文と
古いretained投影の選択を組み合わせる危険がある。adapterに次の薄い入口を追加する。

1. providerの一回使用leaseを通常どおり発行し、同じKUC rootへ同期する。
2. 同期済みrootの公開before observationをcallerのfallible observerへそのまま渡す。
3. observerが成功した場合だけ、同じrootのshowと一回forwardを既存driverで実行する。
4. KUC closed frameと元receiptをそのまま返す。observer失敗とprovider/KUC/forward失敗は
   型で区別し、観測失敗を握り潰して本文変更を続行しない。

observer拒否時にも発行/同期済みleaseの消費は取り消さない。no-effectの対象は
show/入力forwardと文書の本文・選択・revision・dirty・履歴であり、投影revisionの発行自体を
「無変更」とは呼ばない。再試行は通常どおり新しい一回使用leaseを発行する。

既存の非artifact入口もobserverなしの同じ同期driverへ委譲し、rootの同期/描画/forwardを複製しない。
observerなしではKUCのbefore snapshotを作らず、従来経路に余分な本文snapshotコピーを加えない。
既存artifact入口はwrite失敗時にhost効果を実行しないためwrite-before-forwardを維持する。
時間履歴を媒体経路へ接続する際にもこの失敗順序を保持し、単にclosed-frame後のwriterへ
移動して通常画面と同じ経路になったとは扱わない。artifactへのobserver接続は未完として追跡する。
この追加はlease orchestrationであり、timelineや時計、focus/selectionの解釈、UI部品を
adapterに所有させるものではない。root binding、provider binding、editor facadeへ薄く中継する。

選択復元は、providerのlease発行とroot同期を行うprepareと、KUCへの復元要求を渡す
一回消費guardへ分割する。guardは同じrootの可変借用を保持し、clone・再同期・別描画を
挟めない。既存restore入口もprepare→guard消費へ委譲し、provider発行を重複しない。
prepare成功はsnapshotの復元成功ではなく、host commitや外部IOを許可するreceiptでもない。
callerはprepare後に所有者等の必要な借用を確保し、guardの実restore成功を外部IOより先に
確認する。失敗は元KUC型で返し、requestの一回性・文書/root/focus判定はKUCに残す。
この追加だけで候補文書の提供や通常履歴のatomic coordinatorが完成したとは扱わない。

artifact経路にも同じfallible before observerを追加する。同期→observer→KUC show→既存writer→
一回forwardの順とし、closed KUC frame、artifact receipt、binding receiptをそのまま返す。
observerの型付き失敗とprovider/KUC/writer/forwardの失敗は既存BeforeInputErrorで区別する。
observer拒否はshow/writer/host効果を実行せず、writer拒否はobserver後でもhost効果を実行しない。
既存artifact公開入口は共通driverへ委譲し、observerなしの経路で余分なUI観測を作らない。
このrelayを履歴engineや通常host接続の完成とはしない。実rootで成功時の入力前本文と
入力後本文、確定後のopaque observation、一回配送を照合し、拒否時の文書と出力先不変も検査する。

回帰は実host/provider/KUC rootを使い、同期後のbefore phase、入力前の本文、入力後の本文を
別々に検査する。observerのtyped失敗では本文/選択/revision/dirty/historyが変化しないことを
確認する。source契約検査だけをこの実root回帰の成功とは扱わない。

その後、非公開hostがbefore/after本文とopaque snapshotを既存EditingTimelineへ結合する。
provisional/discard snapshotは確定せず、provider同期と次pass/文書切替の順序も回帰する。
本文復元→同じproviderの投影同期→KUC選択restoreの順を維持する。typing/Markdownは通常の
時間feedへ、固定EditorUndoOps::record_external_changeを呼ぶ検索置換/format等はbeforeの
明示checkpointへ分ける。Markdown操作すべてに明示checkpointを足して互換としない。
hook単体の追加では通常hostの時間履歴接続や全Undo/Redo互換性は完了としない。

同一frameの入力順も固定oracleの対象に含める。実TextEditで初期空文書から`a`を入力し、
次のRawInput内の`Text("b")`とCommand-Zを順に処理する。安定前の2.1秒なら空文書へ戻り、
3.0秒のfocused idleで安定させた後の3.1秒なら`a`へ戻る。次frameのCommand-Shift-Zは
いずれも`ab`と対応するcursorへ戻ることを要求する。時刻・本文・cursor・focus・Undo/Redo
可否を独立期待値とし、実eguiの履歴をmockやcoreの自己比較へ置換しない。
`text_edit_history/same_frame.rs`を既存の固定0.36.1/互換0.36.2入口から共用する。
この回帰sourceは追加済みだが、Rust実行による成立確認はまだない。

上位adapterの`restore_ui_selection_once`は既にprovider lease取得→同じrootへの本文同期→
KUC restoreを行う。低位rootのrestoreだけを見て同期APIが不足すると判断せず、既存の
上位入口を使う。snapshot取得を理由に追加showや独自cursor復元を作らない。

#### 入力面の本文とhost効果後の本文の区別

時間履歴のafter payloadを単純にforward後のhost本文から作ってはならない。
KUCのTextArea Changeが通知した本文は同frameの入力面の値である一方、Markdown toolbar、
clipboard port、検索置換等のhost効果はUI描画後に本文を変更し得る。後者の新本文と、
変更前の入力面から作られたafter UI snapshotを組にするとKUCのDifferentDocument拒否になる。

非公開hostは、同期後・入力前に投影した実DocumentSnapshotを入力面の基準値として保持する。
text面のChangeとSelectionChangedだけでその観測値を更新し、clipboard/toolbar等のhost効果を
入力面のChangeとして補完しない。これはtyped KUC通知の観測であり、RawInputの再解釈、
描画、cursor/affinity/IME stateの再実装ではない。KUCの不透明な選択snapshotを後で結合する。
同じbatch内のhost commandや後続文書状態でこの観測値を上書きしない。

選択だけの観測値更新では本文をコピーしない。neutral DocumentSnapshotに、検証済みの
byte選択へ切り替えて本文Arc/revision/read-onlyを保持するwith_selection操作を追加し、
通常hostの選択変更と入力面観測で共用する。範囲外/UTF-8途中は従来同様typed拒否とし、
readonly文書での選択観測を本文編集へ変換しない。dirty/保存revisionと時間履歴pointの同値性も分離する。

実装は共有本文を保持するcore操作、hostの入力面観測、確定after UIとの結合、通常履歴の
単一ownerへの置換の順に行う。観測値の追加だけを時間groupingや全Undo/Redo互換性の完成とはしない。

入力面観測は非公開hostの明示的なbegin/take区間とする。通常経路はbeginするまで従来どおりで、
未回収のcaptureを再beginで上書きしない。beginは同期後の実host本文を保持し、成功passでは
closed frameと結合するためtakeし、失敗passでも自分がbeginしたcaptureだけを回収して破棄する。
begin自体が失敗した時は既存captureを奪わない。multipassでは各passで区間を閉じ、最初の
エラーを後続passの成功で上書きしない。afterの不透明observationはContext終了まで保持する。

通知の観測値は既存Stateのclone/成功commitと同じ境界で更新する。readonly/不正通知/外部IO失敗の
batchで本文やcaptureだけを部分公開しない。観測型が公開するのは通知された本文と論理選択だけで、
host revision/dirty/保存結果、root/native/run/sourceの証拠値を生成しない。
同frameのChange後にhost Undoが動くケースも、入力面の値とUndo後のhost本文を別々に保持する。

## 保存済みrevisionと未保存状態

固定referenceの`katana-core/src/document.rs::update_buffer`は本文変更のたびに
`is_dirty=true`とし、`katana-ui/src/app/document.rs::handle_update_buffer`は
本文一致を理由にdirtyを解除しない。従ってUndoで読み込み時の本文へ戻った場合や、
Save後にUndo/Redoして保存済み本文へ戻った場合もdirtyのままである。
この観測可能な挙動を、一般的なエディターの好みで本文比較へ変更しない。

独立hostは保存済みrevisionとSave要求時点のpending revisionを保持し、
`dirty = document_revision != saved_revision`で判定する。初期revisionはcleanとする。
Saveは全batch検証と実保存が成功した時だけ、要求時点のrevisionを保存済みにする。
その後の編集は同じbatch内でもdirtyを維持する。失敗時は保存済みrevisionも変更しない。
本文同一の選択操作/no-opはrevisionを進めないためdirty状態も変えない。
既にcleanな実ファイルSaveはreferenceどおり書込みを行わない。

固定`Document`実処理の変更→復元、保存→変更→復元を独立oracleに追加し、
host unitと実UIのdirty期待値をその根拠へ合わせる。本文や履歴の他の期待値は維持する。

### 全文置換時の論理位置primitive

Format等の全文置換で使う論理位置の保持は、coreの
`ByteSelection::preserve_character_indices(before, after)`へ分離する。
入力selectionはbeforeの既知のUTF-8 byte位置であり、まず通常のvalidateで検査する。
anchor/focusそれぞれのUnicode scalar indexを保持し、afterが短い場合だけ末尾へclampして
UTF-8 byte位置へ戻す。anchor/focusを独立に写像して反転させず、clampで両端が
一致する場合はcollapsedになる。CR/LF・VS16・ZWJを
graphemeへ独自正規化しない。本文/選択の保存、revision/history、I/OはこのAPIでは行わない。
借用strを走査するだけとし、全文の追加copyやKUC依存を導入しない。

これは既知の論理selectionに対する明示的なsemantic操作の結果計算であり、欠落した
KUC入力selectionを補完する経路には使用しない。UIのaffinity/優先列/座標/hit testや
opaque snapshot復元を代替しない。検索stripの置換後selectionも、固定referenceの
ReplaceTextと同じscalar位置保持・末尾clampを採用する。完全踏襲から確定するため
human回答待ちにはしない。現在の`search/replacement.rs`はこのprimitiveを共用している。
source上の接続を、検索strip実入力・最終選択通知・Undo復元の合格へ読み替えない。
独立期待値で日本語/VS16/ZWJ/CRLF、短縮/拡張/空、逆向き、不正UTF-8 offsetを検証し、
Format/hostへの接続と固定TextEditの比較は別gateとして回収する。

## Formatの実装前確認

現在のhostはMarkdown文書のFormatをdisabledで投影し、実行処理は未実装である。
固定referenceの`process_markdown_formatting.rs`と`markdown_formatting_bridge.rs`は
選択部分でなく文書全体を対象とし、有効な設定を読み、非layout ruleと危険な
multibyte MD013を無効にして`MarkdownLinter::fix`を一度呼ぶ。
KMLの`MarkdownFormatter::format_markdown`は追加の改行正規化と反復fixを行うため、
API名だけを理由にこれへ置換しない。変換と論理selectionの処理はcore、設定読込みと
保存は独立hostに置き、UIはKUCの既存commandを使用する。

変更なしは保存せずdiagnosticsを更新する。変更ありはopen bufferを更新してdirtyにし、
実保存が成功した後に外部before checkpointとpreview/search更新へ進む。
`FilesystemService::save_document`はwrite成功後にmark_cleanする。従って保存失敗時は
更新済みbufferとdirtyが残り、その経路の外部checkpointはまだ記録されない。
現hostの一括rollbackをそのまま流用できると仮定しない。通常Save失敗との区別、
時間履歴への接続、cursorの文字位置clampと未通知caret補完の禁止を先に検査する。
referenceのこの経路はbufferへ直接代入しており、Document::update_bufferのrevision更新と
同じとは仮定しない。これらはsourceで観測した順序であり、新実装の合格ではない。

固定KatanAのlockはKML 0.19.4だが、現在の隔離authoring oracle lockには0.19.5が入る。
既存authoring比較はFormatを対象にしていない。Formatの比較ではこの差を明示し、
元のdependency setの再現と最新互換版への移行検証を混同しない。未検証の0.19.5を
完全互換と断定せず、option/filter/no-op/error/保存失敗/履歴/Unicodeの独立期待値を先に置く。

### Format接続時の確定境界

2026-10-21のhost source確認では、`HostEffectApplier::apply_batch`がclone上で全操作と
外部IOを成功させてから元stateへ代入する。通常Saveの失敗rollbackは維持するが、
Formatの保存失敗へこの境界を流用しない。成功/失敗の表示だけを変更する対処では不十分である。

Formatの設定解決・変換・論理selection写像・revision上限の事前検証は、本文確定前に行う。
ここまでの失敗では本文/dirty/保存baseline/履歴を変更しない。変換なしの場合も、
保存処理へ進まず、既存のdiagnostics更新経路を使う。設定fallbackのoriginと元errorは保持する。

本文が変わる場合は、整形済み本文と既知selectionを先に文書へ反映する。この後の
実保存失敗は、更新済み本文とdirty、以前の保存baselineを残す別の結果である。
成功時だけ保存済みrevisionを確定し、参照元の順序に従ってbefore checkpointと
検索/preview更新へ進む。保存後の派生処理が失敗しても、実disk保存を未実行へ戻したり、
同じ保存を暗黙再試行したりしない。失敗段階と実際に確定済みの効果を区別する。

現hostの`EditingHistory::apply`は即時に一操作分を記録し、expected revisionを追跡する。
本文だけを先行更新してこの履歴を放置すると、後のUndoがstale revisionになるため、
それも許容しない。時間履歴への統合時は本文とUI snapshotを一つのpayloadとして扱い、
外部checkpointの遅延と通常のframe観測を区別する。保存失敗だけを理由に架空の
before checkpointや一操作一Undoを挿入しない。

KUC #97が必要なのはopaque UI snapshotの捕捉・復元と確定frame観測であり、
設定・変換・実保存のhost処理全体を待たせる条件ではない。ただし、byte selectionだけの
暫定履歴でFormatを完全互換として有効化しない。順序は、実FSを使う文書/保存の回帰、
時間履歴payload接続、公開KUC契約への接続、既存commandの有効化、実root回帰とする。

回帰では、変換前エラーの無変更、no-opの無保存、成功時のdisk/buffer/clean一致、
外部変更や実IO失敗時のformatted buffer/dirty保持とdisk非上書き、失敗時checkpointの
非追加、後続Undo/Redoのrevision整合、保存成功後の派生処理失敗を分ける。
日本語/VS16/CRLF/逆向きselection、通常Saveの既存rollback、同batch内の他入力や
外部書込みとの順序も検査する。並存効果の順序を未定義のままdispatcherへ追加しない。
この節は接続設計であり、host接続やこれらの回帰が実装・合格済みという記録ではない。

#### 準備結果の確定前照合

次の実装単位は、非公開hostの独立したfile documentである。`FormatDocument`が実fileから
snapshot/saved revision/既存StorageStateを所有し、既存FunctionalEditorHostのstateを
複製・並行管理しない。既存dispatcher/Format disabled/即時履歴は変更しない。
同じ可変borrowでprepare/candidate照合後、Changedの本文を先に確定する。
storageの作業copyで実保存し、成功時だけbaseline/saved revisionを採用する。
失敗ではformatted buffer/dirtyと旧baselineを保持し、pendingは捨てて暗黙再試行しない。
準備errorは無変更、Disabled/Noopは無保存。明示Saveだけが再保存を行う。
結果は準備拒否とbuffer確定後の保存失敗を型で区別し、設定origin/errorを保持する。
この文書ownerは後続の時間履歴/UI接続の部品であり、独立した別editorや互換履歴ではない。
実FSの成功/外部変更/readonly/directory置換/明示retry、日本語VS16/CRLF/逆選択を検査する。
既存の通常Save rollbackやbatch拒否を変えず、公開KLE/core/adapterへUI/IOを増やさない。

非公開hostの`FormatSettings::prepare`は設定origin/却下された設定の元errorと、
disabled/no-op/changedを持つ準備結果を返す。文書・保存・履歴は変更しない。
整形後の候補と準備元snapshotをprivateに保持し、候補の取得は
`FormatPreparation::candidate_for(current)`に限定する。read-only化、revision変更、
同revisionでの本文/方向付きselection変更を型付きで拒否し、no-opも照合を省略しない。
これは独立reviewのstale適用リスクを接続前に修正するための境界である。
host接続時には同一文書stateの可変borrow内で照合と本文確定を行い、照合後に別文書へ
再borrowして候補を代入しない。候補取得自体は保存・時間履歴・UI復元の完了ではない。
対象10回帰は追加済みだが、型/実テストの結果はまだ未回収である。

### Format純粋処理の実装境界

固定referenceの有効optionは、設定ファイル又はKatanA defaultから読み込んだ
`MarkdownLintConfig::to_lint_options()`へIgnore設定を適用したものである。
coreへ設定path/探索/読込みを持ち込まず、独立hostが解決済みoptionとenabledを渡す。
純粋な変換結果は全文と適用fix数とし、保存済みrevision、dirty、履歴、UI selectionの
復元まで成功したと解釈しない。readonlyの実行拒否とenabled=falseの無変更を区別する。

layout filterはfixed sourceと同じく既存options.rulesのentryを無効化する処理であり、
空のLintOptionsに全layout ruleを補完する別の処理へ勝手に置換しない。sparse/未知entryと
hostでのdefault解決をそれぞれ回帰へ含める。MD013はcode/heading/tableごとのflagと
line limitをDocumentContextで評価し、UTF-8境界が危険なときにだけ既存entryを無効化する。
単に日本語を含む文書すべてでMD013を止める近似は使わない。

公開KML最新版は調査時点で0.19.5である。`MarkdownLinter::fix`自体も内部で反復するため、
「一度呼ぶ」を「一修正passだけ」と解釈しない。KLEから追加のformatter正規化や独自反復を
足さず、固定0.19.4のsource/lockと0.19.5での実結果を区別して比較する。
同じ文字列の結果、空/CRLF/末尾改行、UnicodeとVS16、設定entryの分岐、
入力optionの非破壊性、エラーの伝播を純粋処理の受入とする。実保存失敗時のbuffer残存や
checkpointの時点は、その後のhost接続の受入として別に保持する。

#### FormatのMD013到達性と公開API

実registry sourceのKML 0.19.4と0.19.5のlayout集合はともに
MD005/007/012/022/030/031/032/047/058の9件で、MD013は含まれない。
従ってFormatではMD013 entryが存在すればlayout filterでdisabledとなり、存在しなければ
その後のUTF-8境界guardも直ちに戻る。上記のflag/limit/DocumentContext分岐は診断等の
別経路の責務であり、Formatで到達したと見せる架空の入力や追加変換を作らない。
純粋Formatにはこのguardの無効果を再実装せず、MD013がlayout集合に入らない契約と
設定が無効化される回帰を固定する。依存更新でこの前提が変われば検査で拒否して設計を再評価する。

中立coreは既存の`MarkdownEditor`に
`format(snapshot, enabled, effective_options)`を追加し、全文とapplied_fixesを返す。
readonlyは既存EditingErrorとして拒否し、editableでdisabledなら全文をそのまま返す。
引数optionsをcloneして既存entryのlayout filterを適用し、実MarkdownLinter::fixを一度呼ぶ。
DocumentSnapshotそのものの本文/selection/revisionは変更せず、保存/履歴は実行しない。
KML Errorを型付きで伝播し、実KMLのLintOptions/RuleConfigをMarkdown名前空間で
再exportして同等の設定モデルを重複実装しない。
依存は公開0.19.5、default featuresなしとし、KML sourceや他repoは編集しない。
この純粋処理のunit/旧版との比較後にhostの保存・checkpoint・KUC Format commandへ接続し、
それまではdisabledの画面機能を提供済みとは数えない。

#### KML 0.19.5のMD022移行

両版のformatter.rsは同一SHAだが、MD022のheading実装は同一ではない。
0.19.5は`include_front_matter=false`を新設し、front matter内や隣接行の扱いが変わる。
固定KatanAの0.19.4はこの設定を見ず、front matterも通常行と同じく評価する。
完全互換を維持するため、cloneした有効optionsのMD022にKMLの公開設定
`include_front_matter=true`を与えて旧意味論を再現する。独自heading parser/fixは実装しない。
MD022が存在しない場合は旧fix APIもenabled=trueを既定にするので、その既定値を保った
MD022 entryだけを移行目的で追加する。既存entryのenabledと他propertiesは保持する。
これは全layout entryの補完とは別の、公開最新版を採用するための明示的な互換設定である。

#### Markdown metadataとUI境界の静的識別

実AST gateで、KMLの`layout_lint_options`をUI layoutとする誤検知を回収した。
coreの禁止語集合や検査対象は維持する。外部crate namespaceを明示する絶対path
`::katana_markdown_linter::MarkdownFormatter::layout_lint_options`のみを、三segment完全一致、
全segmentのgeneric引数なしでMarkdown rule metadataとして識別する。その末尾名だけを
UI語彙の検査から分離し、呼出し引数、閉包、周辺item、他pathの巡回は維持する。
相対path、alias、同名local定義、別formatter、generic/追加segmentはこの識別を受けない。
`extern crate self`や別crateを正規root名へrenameする偽装も拒否する。
source内のlocal名は整形policyを表す名前にし、UI layoutの型/変数を許す汎用除外は作らない。
親reviewでsynのextern rename tuple型、parse失敗を成功扱いするtest helper、複数の負例を
まとめた単一assertによる見逃しを修正した。実行gateはこの差分の新snapshotで確認する。

例として`---\ntitle: Example\n---\n# Heading\nparagraph\n`は、閉じfront matterと
headingの間、およびheadingの後に空行が入る旧版の結果を要求する。
入力optionに新設定falseがあっても旧版は無視したので、互換処理内ではtrueとし、
呼出し元のoptions自体は変更しない。旧版実KMLと最新coreの両方で同じfixturesを検証し、
最新版の既定挙動をそのまま完全互換と呼ばない。

### 独立hostのFormat設定port

純粋処理の次に、非公開`kle-storybook-host`へ`FormatSettings`を置く。enabled、
workspace設定の利用可否、workspace root、global設定file、Ignore対象は呼出し側から
明示する。現在のユーザーHOMEやKatanA checkoutを検査時に探索・変更せず、
`KATANA_REPO`を実行時依存へ戻さない。UI部品や同等のconfig parserは作らず、
公開KMLの`MarkdownLintConfig::load/to_lint_options`を使用する。

設定利用がdisabledならfile IOせず、その事実を`Disabled`として返す。有効なら
workspace local利用時だけroot直下の`.markdownlint.json`、次いで`.markdownlint.jsonc`を
選び、どちらも存在しない場合又はworkspace local未利用時は存在するglobal fileを選ぶ。
文書親directoryの再帰探索、jsoncをjsonより優先する分岐は追加しない。

設定なし又は選択したfileのload失敗では、固定KatanA rootの`.markdownlint.json`に
由来するbundleを使う。壊れたworkspace jsonから別のjsonc/globalへ切り替える挙動ではない。
bundleはhostに置き、source revisionと由来を記録する。KML defaultのrawは
`{"default":true}`だけであり、KatanA bundleをこれへ置換しない。bundle自体のparse/validation
失敗は型付きエラーを返し、panic又はさらに別のdefaultへのfallbackを追加しない。
選択fileの失敗は元のpathとKML errorを結果に残す。成功origin、bundle使用、disabledを
区別し、黙って設定読込成功を報告しない。user fileにreferenceにない追加validationを課さない。

解決済みoptionsへIgnore entryだけをdisabledとして適用する。未知IDのIgnoreもentryに
残し、他のseverityやpropertiesを勝手に書換えない。enabledとoptionsの解決結果は純粋coreへ
渡す値であり、保存/dirty/history/UIの成功を意味しない。このport単体ではcontext Formatを
enabledへ変更せず、時間履歴・保存失敗の状態遷移を接続した後に実commandを有効化する。

実temporary filesystemでjson/jsonc/global/bundleの選択順、利用flag、workspaceなし、
壊れた選択fileのfallbackと元error保持、bundle設定値、Ignore、disabledを検査する。
同じbundleを旧KML 0.19.4で解決する独立referenceも追加し、最新KMLの自己整合性だけを
default互換性の根拠にしない。既存Format/AST/host/保存/三OSgateは除外しない。

## 通常テキストClipboardの接続契約

KUC 0.4.2の`ClipboardRequested`はoperationと方向付きbyte選択だけを通知する。
`Event::Paste`のpayloadはKUC adapterで消費され、本文を返すclipboard portはない。
これは未接続host I/Oであり、KUC #88の最終selection欠落と混同しない。
native demo hostだけが既存OS clipboard libraryを直接利用し、core/adapterには
OS clipboard、egui event解析、backend stateを持ち込まない。

### 個人環境を変更しない全件検査

ローカルの全件検査とpre-pushには、Docker上の使い捨てLinux実行環境を用意する。
同じ`just unit-test`又は`just pre-push-check`をprivate X11で実行し、実clipboardを
使うcaseを削除・ignore・mockへ置換しない。hostのDISPLAY/Wayland/XAUTHORITY/HOME、
pasteboard、Docker socket、host IPC/networkをコンテナへ渡さない。sourceと`.git`は
同じ所有UIDで読取専用にmountし、独立したCargo cache/targetとコンテナの一時HOMEだけを
書込み可能にする。root sourceをコピーして差分やclean検査を隠す経路は作らない。

Rust 1.99.1の公式multi-arch imageを確認済みdigestで固定し、just 1.59.0と既存CIと同じ
Lefthook 2.2.0を取得する。外部binaryは固定SHAで照合する。事前にmode/入力pathを検証し、
Dockerが利用できない場合も個人環境のclipboardへfallbackせず失敗する。pre-push hookは
隔離runnerから既存の全`pre-push-check`を呼び、既存のIssue/依存guardを先行させる。
新しいskip flagやCI環境変数による自己申告の安全判定は追加しない。

このLinux実行をmacOS/Windowsの検証やnative IMEの証明には使わない。三OS CIと
実editor rootのnative/media gateを維持する。source-onlyのrunner追加は未検証であり、
image build、source read-only/private displayの実検査と全件の結果回収後にのみ合格とする。

### 隔離環境の固定KatanA参照source

既存runnerはKLE source/target/cacheだけをmountするため、参照unitが必要とする
KatanA Git seedは別に供給する。これは検証用sourceの供給であり、KatanA本体の変更、
UI実装の持込み、公開crateのpath依存ではない。

- host専用の標準Python helperが既存root manifestをJSONとして読み、schemaと完全な
  固定commit IDを検証する。sourceは明示KATANA_REPO又は既定siblingをcanonicalizeし、
  Git rootと固定commit objectをread-onlyで確認する。通常just updateは要求しない。
- helperのvalidateは出力先を作らず、source欠落/wrong commitをDocker buildやcache作成前に
  拒否する。materializeも再検証し、run専用の未存在destinationだけを作る。
- run lock取得後、KLEのrun directoryへtemplateなしのGit repositoryを作り、検証済みの
  ローカルsourceから固定commitだけをfetchしてdetachedへ切り替える。元repoのbranch、
  worktree、index、working filesは変更せず、新managed worktreeも作らない。
- 元repoを直接bindせず、このsanitized seedを`/katana`へread-only mountし、
  containerのKATANA_REPOをそこへ固定する。ignored/untracked file、元Git config、
  user template/hooks、credentialをコピーしない。container内fixtureの一時cloneは維持する。
  `/workspace/tools/katana-parity-check`からの固定SDK既定pathも`/katana`になるため、
  mount先と明示KATANA_REPOを一致させる。SDKに環境fallbackや別mountへの探索を加えない。
  entrypointのmount/seed検査とrelease-gateの静的契約もこの同じpathを要求する。
  欠落や書込み可能なmount、SDK既定pathと異なる別名だけの配置は成功扱いしない。
- verifyはmanifestの固定commit、seedのHEAD/detached、tracked差分、untracked/ignored
  file不在、remote不在を検査する。source revision/treeと検証結果はseed外のrun記録へ残す。
  全Git読取りでreplace objectを無効にし、同じcommit IDから別treeを参照させない。
  元sourceのreplace refは変更せず無視し、seedではpacked/symbolicを含むreplace refと
  graft file/symlinkの混入自体を拒否する。元commit/treeの認証をseed内設定へ委ねない。
  失敗をskipや成功fallbackへ変えない。host側のsymlink先をchmodする封印は使わず、
  containerのread-only mountを実検査する。
- entrypointは固定mountのread-only性とseed整合性を検査してから、既存の全unit又は
  全pre-pushをprivate X11/offlineで実行する。元KLE sourceのread-only/clean検査、
  host clipboard/socket/HOME非接続、CID所有確認と割込みcleanupは弱めない。
- Git seed作成中の失敗は既存EXIT trapの終了状態へ伝播し、run所有の不明なpathを削除しない。
  参照seedと記録はrun内に保持し、再生成可能な検証出力として通常の整理対象にする。

実Gitの正負回帰は、固定commitとlive HEADの差、未保存/ignored fileやlocal configが
seedへ入らないこと、欠落source/commit/schema、既存destinationの非破壊、改変seedの拒否を
検査する。MockでGit/Dockerの成功を置き換えない。実Dockerではmount、固定HEAD、
完全なunit/pre-push、SIGINT/TERM時の子回収とlock解放を別途検査し、Python回帰だけで
隔離環境完成と扱わない。macOS/Windows/native IME/mediaへの昇格もしない。

#### 参照準備からのprocess所有

source validate、seed materialize、Docker buildのforeground実行は、親PIDだけへの
TERMで子/孫の回収を保証しない。validate前から所有stateとtrapを初期化し、これらを
標準Pythonのowned launcherによる非同期起動/登録/待機へ統一する。

- stateはphase、起動登録中/完了、保留signal、launcher PIDと所有group/job identity、
  lock未取得/取得中/所有済みだけを持つ。起動登録前のINT/TERMは保留し、PID/groupを
  確認してから処理する。所有確認のための一時IPCはseed/cache出力と分離し必ず回収する。
- POSIXは専用session/process group、Windowsは同等のJob Object等の所有保証で、
  launcherの子孫以外を停止しない。未検証platformを成功fallback又はskipへ変えない。
  process groupの不在は、setsid/setpgidで離脱した全子孫の不在証明にはしない。
  Linuxはsubreaperの養子残存も確認し、残存/不明なら失敗と診断保持にする。
  Darwinには同等の一般子孫確認backendがまだないため、現段階は子を起動する前に
  未対応として拒否する。この安全措置はmacOS runner対応の完成ではなく未完条件であり、
  既存26回帰の期待値変更やskip、三OS要件の削除で合格へ変えない。
  [Appleの公式header](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/sys/event.h)
  もNOTE_TRACK/NOTE_TRACKERR/NOTE_CHILDの10.5以降非対応を明記しているため、
  FreeBSDのkqueue追跡をDarwinの実装済み根拠にしない。
- 停止要求は所有群へTERM、期限後KILLへ進み、直接子waitと子孫不在を確認する。
  正常/失敗時も残存を検査し、終了codeと検査記録を保持する。PID再利用や
  登録不明なgroupへ推測でsignalを送らない。
- lock取得境界のINT/TERMも保留し、mkdir成否から所有を確定してから清掃する。
  未取得lockは清掃せず、他runのlockを削除しない。所有/回収が不確実なら失敗のまま
  lockと診断を保持し、cleanup成功を装わない。
- Docker runの既存CID/label所有確認、stop/wait、daemon側container回収は別に維持する。
  Docker buildのclient/plugin回収はprepare/testのcontainer回収と別caseで検証する。

回帰は実OSの子孫graphで、登録前後/待機中/lock取得境界へのINT/TERM、TERM無視、
連続signal、子/孫の先行終了を検査する。実Git fixtureと実Dockerの中断も別に回収し、
generic OS回帰をDocker成功へ広げない。単純なps観測や親waitだけでは完了としない。

lock競合窓の回帰は、手でlock_stateを設定するだけでは証明しない。
unit harnessのPython profilerで実`acquire`から実`write(owner.json)`へ入る直前を
観測し、mkdir済み/owner未作成を記録して親Bashへ実INT/TERMを送る。
関数/FS結果は差替えず、製品コードにtest専用待機やcallbackを追加しない。
実取得の続行、親trapの保留、所有記録の確定、lock/IPC回収と終了codeを検査する。
このunit観測を登録窓や実Docker中断まで検証したことにはしない。

hostは要求rangeをUTF-8検証し、現在snapshotの論理選択と一致することを検査する。
Copyは選択本文を一度書き出し、文書・履歴・dirtyを変えない。空選択は書かない。
Cutは編集可能な非空選択だけを削除transactionへ変換し、clipboard書込みが
成功する前には文書状態をcommitしない。Pasteは取得済み文字列をcoreの
`replace_selection`へ渡す。空文字列のPasteは選択範囲も削除しない。
日本語/VS16/ZWJと改行はそのまま保持し、未通知の入力caret補完には使わない。

semantic batchはclone上で全て検証し、Copy/Cutの書込みは最後に遅延する。
同じbatchのPasteが先行Copy/Cutの結果を読む場合は、そのpending値を用いる。
未知command、stale、read-only、不正境界で拒否されたbatchはclipboardへ書かない。
保存とclipboard書込みを同じbatchへ含める場合、複数の外部I/Oを原子的に成功したと
偽らないためflush前に型付きconflictで拒否する。この制限は公開前の未達項目として
残し、通常の単一操作回帰の成功で複合操作を合格へ昇格しない。
OS clipboard取得/書込み失敗や未接続portは本文・履歴を保持し、KUC statusへ
観測可能なhost I/O errorを出す。protocol errorを成功へ丸めない。

メモリhostの既定はclipboard未接続、native launcherは明示的にsystem portを有効にする。
unitは境界・readonly・未接続・no-op・batch拒否を検査し、IT/E2Eは実OS clipboardを
使用する。メモリclipboardやFake backendを実OS受入の代替にしない。
実OSでCopy→Paste/Cut→Undo/Redo、空/失敗、Unicode、三OS、同一rootのAXを
回収するまではClipboard parity完了と報告しない。画像貼り付けは別の取得契約である。

実clipboardを変更する回帰は、使い捨てのOS環境か、元の全format/itemの復元と
再照合を持つdriverで実行する。plain textだけの退避を完全復元と呼ばない。
Linux CIの全unit/ITとcoverageは、実X11のclipboardを持つ独立Xvfb内で実行する。
macOS/Windowsの既存hosted runnerは個人環境へ接続せず、その実行結果を回収する。
個人環境での無保護な全体実行は行わない。テストの削除・ignore・成功skipや、
環境変数での隔離自己申告は導入しない。CI環境の隔離はnative IMEの証明とは別である。

## KUC v0.5.0のcaret toolbar設定

固定`ToolbarPopup::should_show`は選択範囲の有無でなくcursorの存在を条件とする。
編集可能文書には公開`VisibleAtCaret`を投影し、選択なしでの表示もKUCへ委ねる。
readonlyでは`Closed`を維持する。本文focus、外側クリック、Escape、子menu保持や座標は
KUCが管理し、hostへpopup状態を追加しない。inlineの選択必須条件と12操作の順序は不変。

## KUC v0.5.0の表示直前Context解決

公開registry v0.5.0の`with_context_menu_enabled_resolver`へhostのcallbackを接続する。
メニュー開閉・入力・描画・AX・表示frameの記録はKUCに残し、KLEへ開閉状態を複製しない。
静的presentationの`ingest_clipboard`以外は与えられた有効状態をそのまま返し、外部IOしない。
該当項目だけ固定原本の`has_image_payload`に対応する既存clipboard probeを表示直前に行う。
原本の候補取得失敗=falseの規則は維持し、別の画像取得・fallback実装を追加しない。

callbackの実行時にstandaloneの文書revision/projection又はworkspaceのbinding/active host/
projectionを照合する。workspaceは既存のscope guardとowner借用を利用し、照合からIOまで
active交換を許さない。借用競合・失効scopeはKUCの型付きresolver errorへ返し、静的falseへ
隠さない。文書・履歴・asset・保存・clipboard書込みはcallbackで実行しない。
操作を選んだ後の効果は既存one-shot配送のままとし、操作時にも改めて画像を取得する。
UIのreadonly条件を新設して原本と変えず、hostの既存ReadOnly/未保存拒否を維持する。

検証は閉時/閉鎖frameの照会ゼロ、最初の表示frameで最新値、未知項目の不変とIOゼロ、
stale/borrow/workspace切替のIO前拒否、同じleaseのKUC描画・操作・AXへの解決結果反映を
分ける。単体callbackの成功を実OS clipboard陽性や三OS・全rootの合格にはしない。

## 画像取得の残設計

最初の独立実装は非公開hostのasset path計画だけとする。固定sourceの
`resolve_image_ingest_paths`に合わせ、文書親dir/設定dir/全`{uuid}`置換/拡張子を
組み合わせ、Markdown参照pathの区切りを`/`へ正規化する。既定の保存dir、名前format、
directory作成flagを保持し、file取得時の拡張子欠落/非Unicode時だけ`png`へ戻す。
大文字拡張子を勝手に小文字化せず、pathのencodeやsanitizeを追加しない。
path計画は書込み許可や文書状態の検証を代替せず、FS/UUID生成/本文操作/UIを実行しない。
Markdown画像構文と挿入transactionはcoreへ置き、hostのpath計画へ混ぜない。
coreの`MarkdownEditor::insert_image(snapshot, reference)`はhostが解決した参照文字列を
固定sourceどおり`![](reference)`とし、既存`EditTransaction::replace_selection`へ渡す。
文字列はURI/pathのOS変換・encode/sanitizeを行わず保持する。変換やfile取得はこのAPIの
契約ではない。readonlyを構築前に拒否し、stale/overflow/Undo/Redoは既存transactionの
検査を維持する。閉じた14 authoring操作setへpayload付きvariantを追加しない。
実default/設定変更/UUID複数置換/大文字/欠落と非Unicode拡張子/Unicode/
slash正規化をunitで固定する。asset保存、衝突、補償、readonly/stale、Undo/Redo、
KUC pickerとの接続は後続条件として残し、この計画APIの成功で完了扱いにしない。

固定reference `4f6a6287c650a38633c7baeb544a92e739c68567`の
`katana-ui/src/app/action/image_ingest.rs`とeditorの`paste.rs`を基準にする。
下記は到達したsourceの設計根拠であり、全branch又は画像機能の完成を意味しない。

- ファイル選択のcancelと読込失敗は本文を変えない。referenceはrfdのnative dialogを
  呼ぶが、KUC 0.4.2のFileTreeをnative pickerの実装済み証拠にしない。
  汎用picker/確認UIをhostやKLEへ独自実装せず、取得portのUI所有は実装前に確定する。
- 文書pathがない場合はassetを書かない。KLEではread-only/staleも外部書込み前に
  transactionの適用可否を確認する。referenceの黙ったreturnやasset先行書込みを、
  安全な原子的処理の証明として使わない。
- 保存先の既定は文書隣接`./asset/img`、名前は`{uuid}`と取得拡張子、directory作成はtrue。
  相対asset pathの区切りを`/`にして`![](path)`を挿入する。設定と一意名決定・bytes保存は
  host I/O、Markdown挿入はcore transaction、UIはKUCで分ける。
- clipboard取得のsource優先順はbitmap、対応拡張子のfile list、file URL、macOS
  pasteboard経路である。通常Pasteでも画像があれば専用取得へ進む経路があり、
  テキストPasteの成功をこの画像経路の合格にしない。明示Ingestも別caseとして残す。
- referenceには`show_confirmation_dialog`の既定trueがあるが、設定宣言だけから
  この経路で確認dialogが表示されるとは推測しない。実際の利用箇所と分岐を確認する。
- 本文Undo/Redoで参照assetを削除・再生成する契約は、参照sourceと実操作から確定する。
  元画像の破壊的な移動、無断上書き、失敗後の孤立assetを検証なしに許容しない。

native取得・cancel・readonly・未保存・保存失敗・本文/選択/履歴・実asset bytesとdigest、
KUCの実image/context/Paste操作を回収するまで、画像ボタンを有効にしただけで完了しない。

### 次段: hostの画像file I/O

固定`image_ingest.rs`の実保存は`std::fs::write`であり、固定名による衝突では既存assetを
上書きする。同一source/destinationも先に全bytesを読み、同じbytesを書き直す。
Undoは本文だけを戻し、asset削除やRedo時の再生成は行わない。
これらを未実装のまま安全な原子操作と呼ばず、実temporary filesystem回帰で固定する。

最初の接続は非公開hostのfile取得APIとし、native picker/clipboard画像/UUID生成を
完了扱いにしない。callerはexpected document revision、取得済みfile path、設定、
解決済みasset ID、明示的な既存assetの置換policyを渡す。
互換routeのpolicyはReplaceExistingとし、衝突拒否をKatana互換の成功に読み替えない。
FSはhost、Markdown構文とtransaction/historyはcore、picker/controlはKUCを維持する。

hostは現在stateの可変borrowを一回保持し、revision/read-only/文書pathを検査した後、
stateのshadowへ画像挿入transactionとsearch再計算を適用する。この段階の失敗は
source read/directory作成/asset書込みを行わない。asset成功後にshadowをcommitし、
途中で別の文書状態を再borrowして結果を適用しない。未知commandを含むbatchへ
このfile I/Oを混ぜず、現在のSave/clipboard複合I/O拒否を弱めない。

fileは全bytesを先に読み、設定がtrueならdirectoryを作成し、assetを書き込む。
falseではdirectoryを補完しない。read/create/writeのstageとpathを持つ型付きerrorを
返し、本文/selection/revision/history/dirtyはcommitしない。FS書込みはreference同様
失敗時にpartial fileを残す可能性があり、元asset保持/完全rollbackを約束しない。
この既知の非原子性を成功receiptや無変更扱いへ隠さない。

受入は実FSで新規/衝突上書き/同一source-destination、directory flag両値、Unicodeと
大文字拡張子、read失敗/destinationがdirectory/書込み拒否、readonly/stale/未保存の
書込み前拒否、本文/selection/revision/dirtyとUndo/Redo後asset保持を検査する。
本文documentそのものや別hostの管理対象fileを誤って上書きしないための境界と、
非原子失敗の記録形式は実装前reviewで確定する。これが確定するまでfile I/Oを実装しない。

## KUC表示設定DTOの境界検査

検索annotationの`TextSurfaceAnnotationPaint`は、KUCが所有するvisual roleとRGBAの
表示設定DTOであり、hostが描画を実装するものではない。名前の`Paint`だけで
独自rendererと判定せず、`katana_ui_core::egui::text_surface::TextSurfaceAnnotationPaint`
という正規の型originを確認して、型参照とその`new`構築だけを設定データと分類する。
widget/backend/methodとローカル定義の検査はそのまま維持する。

直接の正規import（as aliasを含む）から利用bindingを証明する。別crateの同名型、
ローカルstruct/type/enum/trait、genericや引数等による同名shadow、衝突import、
globや未解決re-exportは根拠にしない。完全なRust名前解決器を実装せず、曖昧な
bindingはファイル全体で保守的に拒否する。KUC namespace全体を許可したり、
basenameの例外、識別子の改名、skip/allowで独自描画を隠したりしない。
正規import/alias/Vec要素/完全修飾の正例と、shadow/偽装import/ローカル同名型/
他のKUC renderer/widget/backend/禁止methodの負例を追加してから既存AST gateを再実行する。

## 検索・選択ダイアログの接続境界

### 共通モーダル結合の事前設計

- private Storybook hostが両modeの確定入力、既存検索engine、表示した結果のopaque対応表を所有する。
  query draft、履歴cursor、focus、IME、widget、geometryはKUC所有を維持する。
- dialog revisionはdocument projection revisionと独立に単調増加させる。文書providerの毎frame同期で
  dialog対応表を再生成しない。launcherはdialog leaseを先に同期し、同じretained rootから
  返されたselection eventを、そのleaseと対になる対応表に一回だけ配送する。
- root routerはselection eventを捨てない。document batchとdialog batchを明示的に分離し、
  owner domain・navigation binding・root projectionの検証後に適用する。
  文書未選択でもglobal dialogは利用可能とし、text-only guardを流用しない。
- dialog batchは全eventのrevision、mode、option、表示済みtarget、operationを先行検証する。
  不正な末尾eventによる入力/履歴/文書の部分変更を禁止する。実IOの失敗とprotocol拒否を区別する。
- 正規入力は各modeの既存sessionへframe単位で渡す。結果選択は実ownerのforeground選択へ、
  Markdown結果は既存のselect_document_and_jumpへ委譲し、保存報告・readonly・失敗後の
  modal close/mode/line処理を捨てない。表示labelからpathやqueryを逆算しない。
- 空queryだけに履歴を添付する。履歴の上下キーとdraft復帰はKUC #120の責務であり、
  host側のキー監視や独自cursorで代替しない。
- 正負回帰は実filesystem・owner全状態・保存結果を検査し、両mode切替、未選択文書、
  stale lease、別owner、古いbinding、同frameの不正末尾、結果選択後の旧通知を含める。
  source追加・format成功をRust実行や実UI受入の成功へ読み替えない。

### 実ワークスペースとLauncherの接続

- filesystem走査は非公開hostだけに置き、固定platform scannerの既定値、除外名、拡張子、
  深度、cancel、in-memory directory保持、directory-first/natural順序を踏襲する。
  開いている文書だけを検索対象にする代替実装や、dotfileの一律除去を入れない。
  原本の子directory読取失敗/entry失敗の処理と、root読取失敗の返却を区別する。
  原本はdirectory symlinkも辿り、深度上限でcycleを打ち切る。これはworkspace外pathを
  隔離するsecurity sandboxではない。完全踏襲の本作業でsymlink拒否やentry失敗のfatal化へ
  仕様を変更しない。Unix実symlink/cycleと上限の回帰を置き、root失敗のtyped返却と区別する。
- hostがcaller所有settingsのworkspace区画をstructuredに読む。欠落fieldは原本defaultを用い、
  不正型はtyped configuration errorとする。設定全体を再serializeして書き換えない。
- launcherのworkspace projection wrapperは同じproviderのcloneを保持し、frame前にhostから
  取得したopaque dialog leaseをeditorの既存同期APIへ渡す。その後に文書rootを通常同期/描画する。
  launcherで検索・JSON解釈・入力監視・widget描画を実装しない。既存汎用traitへ成功no-opを足さない。
- dialog同期は内容が変わった時だけ行う。KUC0.5.xのretained同期は結果行選択を解除するため、
  文書rootの毎frame再投影と一緒にdialog leaseを更新してはならない。
  hostがquery/options/raw path・行/履歴/label/open/rootという投影入力の同値性を比較し、
  同じ入力ならleaseを発行せず、dialog revision/対応表を保持する。UI内部のselected/focusは読まない。
  changed-only同期でArrowDown→別frame Enterが実root上で文書選択に至る回帰を必須とする。
- 走査/configurationはbootstrap結果をdiagnostic boundaryへ移した後に開始する。
  走査失敗で既存bootstrapの保存/読取失敗reportを失わない。rootなしは検索workspaceなしとして扱う。
- providerを毎回作り直さず、dialog対応表とtyped結果FIFOを同じinstanceで維持する。
  launcherのdiagnostic consumerは元SelectionReportとbinding faultを最後まで消費し、
  missing pathと保存失敗を成功へ読み替えない。公開前に実filesystem/実root回帰で確認する。

公開KUC 0.5.0の`EguiTextCommandSurfaceHostRoot::synchronize_selection_dialog`を
利用する。内部rootの非公開methodだけを根拠に上流不足と判断しない。
KLE adapterのroot binding、provider binding、editor facadeへ同名の薄い中継を追加し、
`SelectionDialogProjectionLease`を所有権移動で一回渡す。返された変更有無と型付きerrorは
変更しない。dialog更新では文書providerを再同期せず、文書revisionや選択を変更しない。

dialogのwidget、draft、focus、描画、hit testはKUCだけが所有する。
検索条件、結果pathとの対応、実検索、履歴は非公開Storybook hostが所有し、
KLE adapterはpayloadの解釈・保存・再構築を行わない。まず公開APIの中継と
実rootを使う回帰を追加し、その後hostの既存検索状態へ結合する。
中継だけで検索機能やfull Storybookが完成したとは扱わない。

回帰では実KUC rootに有効lease、同revisionの再同期、古いrevisionの拒否を渡し、
文書providerへの追加アクセスがないことを検証する。入力eventと結果選択の実効果は
host結合の別テストとし、source文字列検査を実行成功の代替にしない。

## 実装計画

1. 承認済み所有をOpenSpecへ反映し、core、adapter、hostの検査scopeを明示する。
   名前変更やdirectory除外で旧lintを迂回せず、coreのUI禁止とadapterの意味処理禁止を回帰する。
2. 公開APIだけの小さな結合テストで、KUC入力、one-shot host効果、次revisionの
   lease同期までを通す。routerのcallback件数ではなく文書の変化を検査する。
3. 固定KatanAの要件ごとに、入力・前提state・command・文書効果・undo/redo・
   read-only拒否を実装する。検索、単体/全件置換、全Markdown補助を省略しない。
4. source leafとhostの操作・結果を結合し、全profileの現行runへ接続する。
   seed画像、古い媒体、別runのreceiptで補完しない。

## 自動受入

strict入力driverの`matches!`は、既知のstd macro起点を確認した上で、Synの
Expr/Pat/guardを全走査する。引数をopaqueとして許可せず、guard内のshadowも
binding数へ反映する。独自macro/import/std alias、壊れたpattern、value/guard内の
UI操作は正負回帰で拒否する。fieldなし・discriminantなしのenumに限り、起点の
shadowがない標準Clone/Copyのderiveを透明な値操作として検査する。custom derive、
struct/field付きenum、未知attributeは拒否し、driver属性や対象sourceを外さない。
Clone/Copy受入対象enum自体またはvariantへ追加attributeが付く場合も拒否する。
file先頭の`#![cfg(test)]`など既存driver grammarの許可は、この追加と混同しない。

実UI入力から最終文書・selection・dirty・history・検索結果を検証する。
単体/全件置換はUnicode境界、空query、no-match、read-only、stale revision、
複数一致、undo/redoを含める。Markdown補助は選択あり/なし、複数行、IME確定との
前後関係を含め、固定KatanAの意味と比較する。

日本語・正確な`⭐️`・色glyph・計測・hit test・AccessKitはKUCの記録を用い、
三OS実入力とsynthetic契約テストを区別する。動画/SSは判断用の補助資料であり、
自動受入を代替しない。KatanA #336は公開後の実host採用検証として別に扱う。

### 配送件数の独立照合

launcherのclass_dispatch_recordsをreceiptの件数から複製するだけでは、callbackへ
実際に渡された件数の検査にならない。generic forwarderは九つのtyped callbackで
payloadを解釈せずlenだけを記録し、閉じたreceiptの宣言と独立して照合する。
保存する件数は観測値を使い、receiptは順序と期待値にだけ使う。GlobalActionが空なら
receiptから省略される公開契約だけを扱い、空でもcallback自体の呼出しを要求する。
欠落・重複・不一致はtyped errorとし、推測したゼロで補完しない。
各forward開始時に前回receiptと観測を解除し、失敗した新transportへ旧証跡を流用しない。
source-address portやopaque host effectの適用成功、native入力の証明とは区別する。
pure metadata単体の正負回帰と、既存実rootを通るStorybook検査の両方を実行する。
StatusBar/DiagnosticsListの分類値はUI内部型ではなく、公開済みの閉じたreceipt enumである。
ASTは完全修飾された正確なenum variant二つだけを区別し、別prefix・別型・generic引数・
bare importと内部widget/state/eventの禁止は維持する。正負回帰を同時に実行する。
失敗時の旧receipt拒否は通常Storybook providerから実leaseを取得し、実filesystemの
directory read失敗をopaque effectへ結合して検査する。直接scenario routerで代替しない。
typed callbackの公開event型参照は、そのtrait実装の閉じた九methodに限る。
ASTは正規trait・Vec/event/Result/Error型・九methodの一意性と、各本文が
`self.callbacks.record(正確な分類, events.len()); Ok(())`の二文だけであることを検査する。
payload解釈・追加式・macro・別受信先・定数件数・誤分類・追加/欠落methodは拒否する。
これは公開event内部の一般許可ではなく、opaqueな件数観測器の構造検査である。
この受理は正規dispatcherファイルだけに限定し、現workspaceのforwarder fieldから
実CallbackTraceの標準Vec保存・recordの単純pushまで照合する。式内を含むattributeを
全拒否し、戻り値は絶対pathの標準Result::Okに限定する。別のsinkやローカルOkへの
置換は受理しない。記録先変更は検査器の再コンパイルを待たず現source検査で拒否する。

選択復元の実root検査でも、app側のrender helperは全passの結果を保持する。
記録0件・completed pass数不一致・いずれかのErrを拒否し、先行Errを後続Okで
上書きしない。全成功の時だけ最後のframeを返す。これは検査結果の集約であり、
KUC UI stateやhost文書の復元処理を代替するものではない。

#### 中立な履歴選択の復元

123の実root検査では、選択のみのUndoで保存したneutral範囲0..5に対してhostは0..0、
本文置換のRedoでは保存0..18に対してhostは24..24だった。両方とも公開opaque restoreの
直後は保存UI stateと同値で、次投影の後だけ不一致となった。KUCのcontrolled surfaceは
host投影のneutral選択が異なる時にそれを適用するため、opaque値だけの復元は不十分である。

private hostへ`HistorySelectionPoint`とcapture/restore APIを追加する。pointの生成元は
実hostの検証済みDocumentSnapshotであり、文書identity・本文・方向付きbyte選択を保持する。
等価性はその三者だけで、revision/dirty/配送metadataを履歴payloadの意味へ混ぜない。
callerは同じcommitted frameのopaque snapshotと組にして保持する。UI情報をpointへ展開しない。

復元時は別文書、callerの期待するcurrent revisionとの不一致、異なる本文、read-onlyを
変更前に拒否する。本文のUndo/Redoは先に既存の意味操作で完了させ、pointが保持する本文へ
一致した時だけneutral選択を戻す。本文/revision/dirty/transaction履歴/保存を変更せず、
その後に同providerの同期と公開opaque restoreを行う。opaque restoreの失敗とneutral操作は
別結果であり、まとめて成功やatomic rollbackと報告しない。全体history transactionへの
接続時には失敗処理と再認可を別途設計・検証する。

これはテスト専用の文書代入口でも第二履歴engineでもなく、既存coreの検証済みselection操作を
文書binding/revision付きで実hostへ接続する機能である。時間feed・通常Undo UIへの接続は
このAPIの単体/接続前回帰だけでは完了しない。単体では同値/逆向き選択/別文書同本文/
stale revision/本文変更/Undoで本文一致後/borrow conflict/read-onlyと副作用不変を検査する。
実rootの元Eqを弱めず、neutral point→opaque restore→複数の次frameでの同値性と、再利用時も
本文/revision/dirty/historyが変わらないことを照合する。

artifact拒否とimport済み通知の結合検査では、元IOのidentityを具体的なstd::io::Errorへの
downcastとthin pointerで照合する。dyn Error同士のwide pointerは同じ具体型でもcodegen unit間の
vtable複製により不一致となり得るため、identityの根拠としない。型違い/同文面の別IOの拒否、
元のerror source chain長、raw OS error、通知のack/保持、実FS拒否の検査は維持する。

#### 文書検索セッションのアプリ所有

固定revision `4f6a6287c650a38633c7baeb544a92e739c68567` の `state/search.rs` は
文書検索をアプリで一組保持する。`app/document.rs` は表示中の前面文書切替で再計算し、
`app/doc_search.rs` は一致位置を先頭へ戻す。背景openでは検索対象を交換しない。
この所有範囲を、文書ごとのprivate `State.search` に閉じた現状から修正する。
filename/workspace Markdown検索のmodal状態とは共有しない。

正本はprivate `WorkspaceAppOwner` の値所有セッションとし、query、表示状態、既存の
replacement/optionsを保持する。replacementと追加optionsは既存KLE要件であり、固定版に
存在する置換UIだとは主張しない。派生した結果・active index・navigation/scroll・validationは
対象文書/revisionに結び付け、前面bindingが変わった時だけ必要な検索を再計算する。
毎projectionの再計算で次/前の位置を先頭へ戻す実装にはしない。

`WorkspaceEffectScope` はownerの可変借用と既存binding/projection guardを外部IOより
先に確保する。文書Stateと正本候補はそれぞれ値cloneでstageし、現在のイベント適用順序・
revision/read-only/image batch検証・外部IOを維持する。失敗時は両候補を捨てる。
成功後は既に確保した借用先へ失敗しない代入で同時に確定し、IO後の再借用を加えない。
State cloneへ共有可変の検索正本を埋め込んで失敗batchの変更を漏出させない。

単独hostの所有検索状態はそのまま独立して扱う。workspace providerは正本の入力値と
現文書の派生結果だけをKUC presentationへ渡し、KLE側で入力欄・focus・描画を作らない。
古いAの通知をBの入力へ付け替えず、元のowner/domain/binding/projection/edit revision
拒否を維持する。closeボタン・Escapeとtoggleの差は固定sourceと既存eventを照合し、
今回の所有移行を理由に同一動作へ正規化しない。

受入はA→B→Aの条件保持と各本文での再計算・先頭一致、背景open不変、閉じた文書/別binding/
旧projection/旧revision通知の無副作用拒否、検索変更後の後続失敗batchの正本/文書両方不変、
read-onlyで検索可能・置換拒否、および既存単独hostの回帰とする。実装と検査結果が揃うまで
この設計追加を文書検索互換の完了として扱わない。
