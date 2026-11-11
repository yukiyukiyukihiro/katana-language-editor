# Workspace Navigation Coordinator Design

## 結論と作業範囲

次の最小実装は、非公開 `kle-storybook-host` 内の **UIを持たないtext-only outer-action coordinator** とする。
既存 `TextDocumentRegistry` に文書の保持・読取・再利用を委譲し、検索結果選択の
filename gate、modal状態、文書別view-mode、source-line要求の順序だけを追加する。
`LeaseProvider.host` の差替え、既存rootへの文書切替接続、scroll描画はこの単位へ含めない。

本書は2026-10-22の事前設計であり、実装開始・動作成功・全互換・公開の証拠ではない。
初稿はHigh親レビュー待ちとして提出し、後述の親レビューで最小単位だけを実装対象にした。
Rust/build/test、他チャット連絡、KRR停止要求、全cache cleanup、新worktree、stashは実行しない。
後述のUI接続・全OS条件を削除したり、unsupportedを成功fallbackへ置き換えたりしない。

## 読み合わせた根拠

先行設計は `docs/v0-1-0-workspace-result-navigation-design.md` と
`docs/v0-1-0-functional-storybook-host-design.md`。以下のKLE記述は作業ツリーの読取結果であり、
既存の未コミット変更を含む。HEADだけをこれらの実装証拠として扱わない。

### 固定KatanA

参照repoは `/Users/hiroyuki_furuno/works/private/katana`、固定commitは
`4f6a6287c650a38633c7baeb544a92e739c68567`。
以下は各pathを `git show <commit>:<path>` で読み、checkoutの現在値と区別して確認した。
表のpathはこの固定commitのrepo相対pathである。

| ID | 固定sourceと行 | 確定した事実 |
| --- | --- | --- |
| F1 | `crates/katana-ui/src/views/modals/search_tabs/filename_tab.rs:99-110` | clickかつ `path.exists()` の場合だけ `SelectDocument`。falseではactionなし |
| F2 | `crates/katana-ui/src/views/modals/search_tabs/md_tab.rs:91-116` | 表示は `line_number + 1`、actionは元の `line_number`。exists gateなし。`start_col..end_col` をbyte_rangeへ渡す |
| F3 | `crates/katana-core/src/search/mod.rs:54-71` | `content.lines().enumerate()` の0-based line。regex一致のstart/endは行snippet内UTF-8 byte offset |
| F4 | `crates/katana-ui/src/app/action/dispatch.rs:35-41` | `SelectDocumentAndJump` の `byte_range: _` を捨て、path/lineだけをhandlerへ渡す |
| F5 | `crates/katana-ui/src/app/action/process_document.rs:148-167` | selectの後にmodalを閉じる。jumpはその時点のactiveがPreviewOnlyならCodeOnly化し、最後に `scroll_to_line=Some(line)` |
| F6 | `crates/katana-ui/src/app/document.rs:19-119` | raw PathBuf一致の既存文書をactivate。新規load失敗はerror statusとreturnで旧active保持。handlerへ成功値を返さない。成功時のみpath switch reset等 |
| F7 | `crates/katana-ui/src/app/document_scroll.rs:9-13`、`crates/katana-ui/src/state/scroll.rs:39-67` | active raw pathが変わるとscroll/TOCをreset。通常target/TOC target/last lineも消える。同pathにはこのresetなし |
| F8 | `crates/katana-ui/src/views/panels/editor/logic_scroll.rs:13-70` | TOC優先で早期return/Top。通常はlast比較、**lastを更新してから**行解決、Center。ここではtargetをclearしない |
| F9 | `crates/katana-ui/src/views/panels/editor/utils.rs:29-43` | lineは0-based。LFごとに加算。EOFの行も有効。範囲外だけNone。戻り値はUnicode char indexでbyteではない |
| F10 | `crates/katana-ui/src/app_state.rs:135-152`、`crates/katana-ui/src/state/app_state_impl.rs:6-30` | 文書別view-mode、未設定/activeなしのgetterはPreviewOnly。activeなしのsetterは無変更。仮想LinterDocsはPreviewOnly固定 |
| F11 | `crates/katana-ui/src/app/image_document.rs:17-48,87-96` | image reference、binaryの空buffer、unloaded文書のreplacementは別経路。text readだけで同等にはならない |
| F12 | `crates/katana-core/src/workspace/mod.rs:6-8,62-89` | imageはpng/jpg/jpeg/gif/webp/bmp/svg、binary documentはpdf/docx/xlsx/pptxの大小文字非区別判定 |
| F13 | `crates/katana-ui/src/app/action/process_helpers.rs:36-67` | 文書内Next/Prevは `last_scroll_to_line=None` を明示後に通常targetを設定する。workspace jumpとはこのresetの有無が異なる |
| F14 | `crates/katana-ui/src/shell_ui/mod.rs:104-129` | 通常ui frameはmain panels/modals/file dialog後、通常targetとTOC targetをNoneにする。lastは消さない。main panelsがfalseの早期returnはこの終端処理へ到達しない |
| F15 | `crates/katana-ui/src/views/layout/split.rs:68-84`、`crates/katana-ui/src/views/panels/preview/side_panel_toc_ops.rs:4-13` | PreviewOnlyはpreview処理後に通常targetを消費。TOC clickは通常/TOC/lastを消してから必要なTOC targetを設定 |

F6には祖先directory展開、preview更新、diagnostics、workspace保存、active tab scrollもある。
本単位はこれらを実装しない。既存loaded text hostの再利用だけを全DocumentOps互換と称さない。

### 現在の独立host

| ID | 作業ツリーsource | 既存の実体と不足 |
| --- | --- | --- |
| H1 | `tools/kle-storybook-host/src/text_document_registry.rs:4-74` | ActivationはOpened/Reused/Missing。private Vec/raw path/active。既存なら同じhostを再利用し、新規のみwith_file。失敗時にregistry不変 |
| H2 | `tools/kle-storybook-host/src/host.rs`、`storage_host.rs`、`storage.rs` | hostはRc-backed State、selection/revision/dirty/history/read_onlyを保持。新規fileはcanonicalize後read_to_string。文書identityのraw pathとは別 |
| H3 | `tools/kle-storybook-host/src/provider.rs:10-32,47-62`、`host.rs::allocate_projection_revision` | providerは単一hostのclone。projection revisionは文書ごとのState内で増える。editorもprovider cloneを保持 |
| H4 | `tools/kle-storybook-host/src/projection.rs:26-85` | root/text_state_idは固定 `kle.storybook.document`。scroll_requestは既存 `search_navigation.pending()` を直接投影 |
| H5 | `tools/kle-storybook-host/src/search_navigation.rs:8-49`、`search_navigation_tests.rs` | 文書内検索はByteRange/Nearest、単調sequence、clearでpendingだけ解除。workspace line jumpとは別単位 |
| H6 | `tools/kle-storybook-host/src/text_lifecycle.rs:5-27` | ScrollRequestAcknowledgedは通知として受理するだけ。workspace token照合/完了管理なし。Rejectedはこの通知分類にない |
| H7 | `tools/kle-storybook-host/src/workspace_content.rs:12-17,94-101`、`crates/katana-language-editor/src/search/workspace_content/query.rs::search_text` | hitはpath/0-based line_index/snippet内byte_range。文書全体のbyte範囲ではない |
| H8 | `crates/katana-language-editor-egui/src/host_projection_provider.rs:46-86`、`kuc_root_binding.rs::new/show_synchronized_frame` | providerとretained opaque rootを一組として保持し、新leaseを同rootへ同期する。registry切替だけではこの組は切り替わらない |
| H9 | `tools/kle-storybook-host/src/host.rs::with_document`、`storage_host.rs::from_storage` | with_documentのclipboardはdisabled。with_fileはそのhostのstorageだけを設定するので、新registry文書のclipboard portは未接続 |

registryの実FS/保持回帰sourceは `text_document_registry/{lifecycle,disk,failures,checkpoint}.rs` に存在する。
今回はこれらを実行していない。既存テストの存在と今回の合格結果を混同しない。

## 次の最小API

以下は非公開host内の追加候補名と契約であり、公開core/adapterのAPI変更案ではない。
最初の実装は `workspace_navigation_coordinator` moduleのhost stateと実FS unitに限る。
registryのloader、編集engine、履歴を複製しない。registry全体のmutable getterも公開しない。

| API候補 | 入出力と意味 |
| --- | --- |
| `WorkspaceNavigationCoordinator::new()` | 空TextDocumentRegistry、modal閉、文書別mode表なし、line targetなしを作る。UI/provider/rootは作らない |
| `set_search_modal_open(open)` | workspace検索modalの意味状態だけを更新。既存文書内search_visibleやquery/historyは触らない |
| `set_active_view_mode(mode)` | PreviewOnly/CodeOnly/Splitのhost状態。activeなしは無変更。未設定文書の既定はPreviewOnly [F10] |
| `select_filename(path, read_only)` | filenameの存在gateを最初に評価。Missingはactionなし。gate通過後は下記のtext admissionとactivate_textを実行 |
| `select_markdown_hit(hit, read_only)` | hitのraw path/line_index/byte_rangeを受領。exists gateを足さずactivate_text。byte_rangeはselectionにもscrollにも使用しない |
| readonly getters / `active_host()` | active raw path、count、modal、active mode、line targetと既存host参照。host本文の複製storeを作らない |

選択の返却型は `Result<Activation, WorkspaceOpenError>` とし、before/afterの効果は
readonly getterで観測する。冗長なreportとpersistent error storeを二重に持たない。
`WorkspaceOpenError` は `Host { attempted_path, source: HostError }` と
`UnsupportedDocumentKind { path, kind }` を区別する。
**関数が返ったことはopen成功ではない**。Missingはgate非通過、Errは失敗として観測する。
loadのResultを `?` で直帰して外側効果を消すAPIにはしない。
型付き原error/path/sourceを保持し、表示用messageだけに潰さない。

### Text admissionと未対応

既存registryはtext専用であり、image/binary/viewer/placeholderの代用ではない。
coordinatorのhost側admissionでF12のimage/binaryと仮想 `Katana://` をUnsupportedにし、
既知のこれらをwith_fileへ流して、UTF-8で読めたからOpenedという成功を作らない。
その他の通常filesystem pathはtextとして実read_to_stringを試し、無効UTF-8等は実HostErrorにする。
これは任意binaryのMIME検出や全file kind対応の保証ではない。NUL等の新しいtext判定を黙って加えない。
placeholder/lazy loadは表現自体をこのregistryへ追加せず、明示的な未対応として残す [F11]。
Markdown hitの経路に新たな存在gate・行の有効性gateを置かない。

filenameのgateは固定UI側と同じouter-action前段に置く [F1]。
gateがtrueならadmission後 `registry.activate_text` を一度呼ぶ。
ここで `activate_filename` をさらに呼び二度のexists判定にしてrace時の失敗をMissingへ変えない。
既存registryの `activate_filename` APIは変更せず、coordinatorのgate回帰と別に保持する。

## 状態遷移とerror timing

coordinatorはregistry、raw path別modeの小さな表、workspace modal bool、
`scroll_to_line: Option<usize>`だけを保持する。typed errorは返却値が唯一所有する。
文書本文・undo/redo・selection・read_onlyは既存hostの唯一の実体を使う。
最初の単位にKUC token、UI rectangle、pixel offset、lease、KUC state cloneを持たせない。

action処理は同期的に次の順序を守る。

1. filenameだけ `path.exists()` を評価。falseならMissingで終了し、modal/mode/targetを含め全状態を維持 [F1]。
2. admission又は実registry activateの結果をいったん保持。Errでもここで関数をreturnしない。
3. 成功後の実active raw pathがbeforeと異なる場合だけ、通常line targetをreset [F6,F7]。
   既存文書のmodeは保持し、新規文書はPreviewOnly。load失敗/unsupported/同pathにはswitch resetなし。
4. emitted actionの外側処理としてworkspace modalを閉じる。query/results/historyや文書内検索を消さない [F5]。
5. Markdownだけ、その時点の**実active文書**がPreviewOnlyならCodeOnly化。
   CodeOnly/Splitは維持。activeなしはmode表を捏造しない [F5,F10]。
6. Markdownだけ、受領した0-based line_indexをそのまま `scroll_to_line=Some(line_index)` へ保存。
   activeなしでも要求値は保持する。ここで行数検査・byte変換・token発行・消費をしない [F5,F8]。
7. typed Err又はactivationを返す。新しいpersistent noticeや成功時のstatus解除policyは追加しない。
   F6の成功routeにはopen errorの明示解除がなく、status表示/期限管理は後段で固定sourceを別途照合する。

| 入力/実結果 | registry/active | modal | mode | line target |
| --- | --- | --- | --- | --- |
| filename exists=false（登録済みdeleted pathも含む） | 不変/Missing | 不変 | 不変 | 不変 |
| filename text Opened/Reused | 実activeへ | 閉 | 当該文書のmode/新規既定 | path変化時のみreset、jump追加なし |
| filename exists=true、実load失敗 | 全文書/旧active不変、Err | 閉 | 旧activeのまま | 以前のtargetを保持 |
| Markdown Opened/Reused | 実activeへ | 閉 | PreviewOnlyだけCodeOnly | 受領lineで上書き |
| Markdown load失敗、旧activeあり | 全文書/旧active不変、Err | 閉 | **旧active**のPreviewOnlyだけCodeOnly | 受領lineで上書き。旧activeへ作用予定 |
| Markdown load失敗、activeなし | 空のまま、Err | 閉 | getterはPreviewOnly、mode表不変 | 受領lineを保持、描画先なし |
| Unsupported（filenameのgate通過後/無gate Markdown） | activationしない、typed Err | 閉 | emitted actionがMarkdownなら上記外側規則 | 同じく外側規則。Opened/Reusedにはしない |

Unsupportedの拒否はtext-only制限であり、固定側のimage/binary成功経路とは未一致 [F11]。
外側効果を保持してもopen成功とはしない。filenameのexistsはTOCTOUを防ぐ保証ではなく、
gate後の削除/アクセス拒否はtyped load errorとして手順4以降まで進む。
load失敗時の「registry不変」と「coordinator全状態不変」は別である。

## Lineとbyteの固定意味

F2/F3/H7から、hitのlineは **0-based line_index**。画面の1-based Ln値をAPIへ戻さない。
byte_rangeはその検索時点のsnippet内UTF-8 byte範囲で、文書全体の位置・char列・glyphではない。
F4が捨てているため、逆向き/範囲外の値でもこのjump処理が本文selectionの検証エラーを作らない。
検索producer側の値検証と別であり、ここで範囲を補正・全文byte化してcaret/highlightを動かさない。
disk由来hitが未保存bufferとずれても再読込せず、保持bufferの同じlineへ要求する [F6,H1]。

F9の `line_to_char_index` をsourceから追跡した期待値は次のとおり。
これはテスト実行結果ではなく、後続回帰の独立した期待値である。

| buffer | 固定側の有効line -> char index | 無効line例 |
| --- | --- | --- |
| `""` | 0 -> 0 | 1 |
| `"A"` | 0 -> 0 | 1 |
| `"A\n"` | 0 -> 0、1 -> 2（末尾の空行/EOF） | 2 |
| `"\n\nZ"` | 0 -> 0、1 -> 1、2 -> 2 | 3 |
| `"A\n\n"` | 0 -> 0、1 -> 2、2 -> 3（EOF） | 3 |
| `"日\n本"` | 0 -> 0、1 -> 2（byte 4とは別） | 2 |
| `"A\r\nB"` | 0 -> 0、1 -> 3（LFで加算） | 2 |

search producerは `str::lines()` であり、末尾の空行は一般にhitにならない。
しかし保持bufferの削除/変更や外部要求でそのlineへ到達しうるため、jump受理時に
`lines().count()` で上限を作らない。固定側が有効とするEOF行を無効にしてはならない。

### Target維持と消費順序

最小単位はtargetを**予定として保存するだけ**で、行解決/消費を実装しない。
後段の固定互換な通常行消費は次の順序を必須とする [F8]。

1. TOC targetがあれば通常経路へ入らずTop相当を優先。通常lastは更新しない。
2. 通常targetと `last_scroll_to_line` が同じなら何もしない。
3. 異なれば **存在検査前に** `last_scroll_to_line=Some(target)`。
4. その後に行を解決。有効ならCenter要求、無効ならscrollしない。
5. handler内ではどちらでも `scroll_to_line` は保持。lastは「成功行」ではなく「試行済み行」。
6. その後、通常ui frameの終端で通常/TOC targetを消去し、lastは残す [F14]。
   無効行もこの消去対象。main panelsの早期returnではこの終端へ進まない。
   PreviewOnlyのpreview処理後消費、TOC clickでの事前clearも別の消費点 [F15]。

従って無効line Lの後に本文だけが増えてLが有効になっても、lastが同じ間は自動再試行しない。
workspaceの同path/同line再選択はlastをresetしない。文書内Next/Prevの明示reset [F13] を
workspaceへ転用しない。path switch時はtarget/last/TOCをresetしてから新jumpを設定する [F7]。
targetの保持をframeを越えた永久pendingと解釈しない。今回のUIなし単位にはframe終了処理がないので
保存後のtargetを観測するまでとし、F14/F15のframe lifecycle消費は後段の必須残条件とする。
KUC ack到着を理由にhandler前/途中でtargetをclearする設計へ変えない。
rect/char-index/座標計算をKLEへコピーせず、後段KUC接続の検証条件として固定する。

## 公開KUC 0.4.2の読取確認

registry source root（以下 `KUC042`）は
`/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.2`。
workspace `Cargo.toml:42` は `=0.4.2`、`Cargo.lock:3600-3603` はcrates.io sourceと
checksum `ad058bdba7893e82f89758817e62ee24ab6a5b494674a1488b61c2e354bf5a69` を記録する。
registry `.cargo_vcs_info.json` のsource SHAは `2a891ac60cd421216ee648d60148356490d599b0`。
sibling KUCの未公開sourceで置き換えず、以下の実registry sourceをreadonlyで確認した。

| ID | KUC042内path/行 | 利用可能な契約と制限 |
| --- | --- | --- |
| K1 | `src/text_surface/scroll_request_types.rs:6-69`、`scroll_request_value.rs::new`、`mod.rs:56-59` | LogicalRow/Center、opaque String token、Acknowledged/Rejected、LogicalRowNotFoundが公開される |
| K2 | `src/text_surface/surface_scroll.rs:39-79` | 同一last tokenならNone。bounds未準備なら消費しない。準備後は**target解決前にtokenを保存**。拒否もtoken消費済み。ackにbounds/offsetを返す |
| K3 | `src/text_surface/scroll_request.rs:9-17,56-85`、`layout_scroll.rs:14-19` | LogicalRowはline_boundsのlookup。見つからなければLogicalRowNotFound。Center計算とclampはKUCが所有 |
| K4 | `src/text_surface/layout.rs:26-44,173-188`、`src/text_raster/surface_layout.rs:9-26` | platform grapheme boundsのY座標ごとにboxを集約してenumerateするのでrow番号は0-based。sourceのLF行を直接enumerateしてはいない |
| K5 | `src/egui/text_surface/raster.rs::empty_layout/surface_spans` | empty用layoutに0-length grapheme boxを作る経路がある。これだけから全OSの空行/末尾改行行box保証は導けない |
| K6 | `src/text_surface/surface_controlled.rs:6-12,21-70`、`synchronization_identity_tests.rs` | state ID変更はinteraction stateを保持。presentation同期もscroll/IME等を保持し、本文変更時にboundsだけ無効化。ID差替えはswitch resetではない |
| K7 | `src/egui/text_surface/controlled_scroll.rs:16-45` | adapterがlayout後にrequestを解決し、ack/rejectedをTextSurfaceEventへ変換する |
| K8 | `src/egui/text_command_surface/host_root_process.rs:85-145` | 同rootでidentity変更は拒否。lease revisionはstrictly newerが必須。等しい/古いleaseはDuplicateLeaseとなる |

公開型としての接続可能範囲はLogicalRow/Center/token/ack/rejectまでである。
**LogicalRowの0-based番号とsource lineの0-based番号が、空行/末尾改行/折返しでも同じとは未証明**。
K4の段階で空行用graphemeが供給されなければ、行欠落だけでなく後続row番号の圧縮も起こりうる。
KUC側platform rasterからの行box対応は未検証であり、KLE側で座標補完・blank glyph挿入・
line->ByteRangeの代替を行わない。空行で契約が不足する場合は不足として保持する。

## 後段UI接続の別gate

ここからは**今回の最小実装には含まない必須残条件**である。source設計だけで接続完了にしない。

### Root switchingとrevision

H3/H4/H8/K6/K8により、provider.hostだけをBへ替えた同rootには、Aのretained状態と
Bの文書local revisionが衝突しうる。さらにeditorはprovider cloneを所有し、外の変数差替えで
既存editorのproviderまで更新されるとは限らない。text_state_idを変えるだけでもresetされない。

後段の未承認候補は **active raw path変更ごとにprovider + editor/binding + 全KUC rootを新規retain** すること。
全「文書root」の切替対象にA->BだけでなくB->Aも含め、inactive rootは保持して再利用しない。
文書State/Rc/編集履歴はregistryに保持し、rootだけを捨てる。same pathにはこの再生成を行わない。
旧rootのfocus/IME/preedit/drag/scroll/token/toolbar/search/context/locator/未転送batch/opaque frameは
新rootへ持ち越さない。KUCが所有するopaqueなUI履歴を文書のEditingHistoryと混同しない。
加えて、新registry文書はclipboard disabledである [H9]。新docへの実clipboard port接続と
切替後のportの所有/破棄も後段で必要。readonly/dirty保持だけで実UI採用の完成とはしない。

これはopaqueな文書別UI選択状態・affinity/preferredX・UI履歴の保持を免除する設計ではない。
KUC #97の公開契約と固定側の寿命を別途検証し、root再生成だけで保持要件を消さない。
後段候補の新mountにはhost所有の単調mount epochと一意なroot/text state identityを設ける。
現H4の固定identityと発行経路の変更が必要なので、既存providerの接続可能性を宣言しない。
文書revision、文書local projection revision、mount epoch、KUC state revisionは別の値とする。
新rootは初期leaseをretainし、そのrootへの後続leaseだけstrictly newerとする。
同rootを継続する代案はworkspace-global lease revisionとKUCの明示reset契約の両方が必要であり、
counterだけglobal化してinteraction状態を残す案は採用しない。
overflowはmount/token/lease状態変更前にtyped error。後段mount失敗でも先に完了した
coordinatorのload/modal/mode/targetを成功巻戻しと称さず、MountFailedとして別に報告する。

### 一つのscroll slotと競合

現在H4はH5だけを投影する。workspace要求をさらに代入するだけでは接続しない。
後段hostの一つのarbiterから、1 frameにつきtext.scroll_requestを高々一件だけ生成する。

| 優先 | origin | target/alignment | 下位要求の扱い |
| --- | --- | --- | --- |
| 1 | TOC | LogicalRow/Start（固定Top相当） | workspaceを同frameで試行/消費しない [F8] |
| 2 | workspace result | source line対応を検証済みのLogicalRow/Center | その時点までの古い文書内検索pendingはSupersededとして失効 |
| 3 | document search | 既存ByteRange/Nearest | workspace lineへ変換しない。workspace targetがlastと同じで未試行要求なしなら、新しい文書内navigationを妨げない |

TOC>通常は固定根拠F8、workspace>古い文書内pendingは二つの現host経路を接続するための
**未承認の競合仮説**であり、固定側の同一scroll_to_line書込順と完全同等と称さない。
同frameで後から来た文書内Next/Prevがworkspace要求より新しい場合の実dispatch順を
別途解析するまで、この表を最終実装の優先順位として採用しない。
高優先終了後に古いByteRangeが再投影されて跳ね返らないよう、pendingの失効を実施する必要がある。
文書switchでも全文書に残るpending要求を新mountへ再生しない。query/active match/注釈データと
pending移動命令の寿命を分け、host編集履歴やByteRangeの意味を変更しない。
同frameで明示actionが複数来た順序はhost受領順でserial化し、同originは最後の値を採用する。
このarbiter・TOC producer・pending失効は未実装で、今回coordinatorのtarget保存から完了推定しない。
TOCに抑止された通常targetを次frameへ自動持越ししない。frame終端のclearとTOC clickの
事前clear [F14,F15] を守り、下位命令の遅延再生で固定側にないscrollを発生させない。

### Token、ack、無効行

後段tokenはorigin/mount epoch/単調sequenceを区別し、current active raw pathと発行時document
revisionにも関連付ける。発行前にoverflowを検査。同じ要求の再投影に新tokenを毎frame発行しない。
K2のdedupは直近一tokenとの比較であり、永久的な全token集合の重複排除ではない。

workspaceのlast lineは前節の固定順序で**行解決前**に更新し、ack成功後へ遅らせない。
KUCでLogicalRowNotFoundならtransportはRejected/試行済み、handler中のscroll_to_lineとlastは維持。
通常frame終端ではscroll_to_lineを消去し、lastだけ維持する [F14]。
同lineの自動再発行/EOFへのclamp/ByteRange fallbackを行わない。
KUCのrow解決拒否がF9で有効なsource lineに対して起きた場合は互換不一致を記録し、
単なる「source行が無効」という成功no-opへ分類しない。行対応gate未達のままUI出荷しない。
TOCのlast抑制規則をworkspaceから流用しない [F8]。

ack/rejectはmount/origin/tokenの一致を検査して**transportのin-flightだけを終端化**する。
ackのrect/pixel offsetをhostで再計算しない。source targetの消去clockはackではなくF14/F15。
旧mountのackはStaleMount、異なる現tokenはStaleToken、完了済みackはDuplicateAckとして
区別して記録し、別文書のpendingを解除しない。stale protocolを成功scrollとして数えない。
no active/mount未準備なら発行しない。bounds未準備でKUC結果なしの場合も、ackを捏造しない。
通常frameが終わったらsource targetを消去し、未解決transportを次frameへ自動再投影しない。
結果なしをNotResolvedThisFrameとして成功と区別し、すでに発行したtokenの相関記録だけを
遅着ackの検証用に保持する。frameに到達しないstate-only状態と実frame終端を混同しない。
H6は現在ackを一般通知として通すだけなので、後段は専用handlerを通知分類より先に置く必要がある。
Rejectedの専用処理も必要であり、UnsupportedEventを無処理成功に変更して済ませない。

## 実FS回帰と受入境界

次の実装承認後に実temporary directory/filesを使用する。IO mock、test専用商用setter、
固定成功receiptは使わない。次は**予定条件**であり、本設計作業では未実行。

| ID | 最小単位の回帰条件 | 観測する実結果 |
| --- | --- | --- |
| C1 | empty/filename open/Markdown open/再選択 | 実file bytesからのtext、raw path、count、Opened/Reused/Missing、modal/mode/target |
| C2 | Aをcoreで編集・undoしてredoありにし、B経由でAへ戻る | Rc identity、text/selection/revision/dirty/read_only/undo/redo保持、実redo効果。disk bytes不変 |
| C3 | 登録済みAをdisk変更又は削除、Bをactiveにしてfilename/Markdownで選択 | filename deletedはMissingでmodalもtargetも不変、無gate MarkdownはReused、再読込なし |
| C4 | 新規missing/実directory/無効UTF-8で両routeを実行 | filename missingだけgate終了。他は実StorageErrorのpath/sourceを保持、registry/全文書不変だがouter効果は表どおり |
| C5 | Markdown load失敗、旧active PreviewOnly/CodeOnly/Split/activeなし | modalは閉、modeは実activeにだけ適用、受領lineは全ケース保存、失敗targetの文書を捏造しない |
| C6 | raw alias/同canonical fileへの異なるraw path | raw identityとwith_fileのcanonical保存先を混同しない。挿入順と既存document保持 |
| C7 | 読取専用host、同じpathを異なるread_only指定で再利用 | 既存policyを変更しない。navigationによる本文/selection/revision/history変更なし |
| C8 | 日本語/emojiのsnippet、line 0/1、byte_rangeだけを変更した同hit | lineはそのまま保存、表示+1を逆流しない、selectionを移さず同じouter効果 |
| C9 | 先のEOF/空行/CRLF期待値表、usize上限等の無効line | 受理段でrange clamp/errorを足さずtarget保存。ここではscrollを成功扱いしない |
| C10 | same path/別path、既存line targetあり、filename失敗 | same/失敗ならtarget維持、成功switchならreset、Markdownならreset後に新line |
| C11 | ASCIIだけの実pdf/svg等、未知pathの無効UTF-8、仮想URI | 既知unsupportedをUTF-8 text成功にせずtyped拒否。未知の読取失敗を空文書fallbackにしない |
| C12 | filename gateと実read間の競合 | gate後load失敗はMissingではなくErr+modal閉。決定的なrace再現ができない場合は未検証を残し、production fault hookを足さない |

後段UI gateでは、実KUC root入力からhostと次frameまで同一runで別途検査する。

- Aの高いlease revisionからBの低いlocal revision、B->A、same path、同文面別pathでroot identity/
  mount epoch/strict revisionを検査。旧lease/旧frame/旧locator/旧ackの再利用を拒否する。
- focus、IME/preedit、drag、scroll、menu/search/floatingのopaque状態をswitchで持ち越さず、
  文書のselection/undo/redo/dirtyだけは保持する。新root constructorだけではこの条件を満たしたとしない。
- 実FSの `""`、`"A\n"`、`"\n\nZ"`、`"A\n\n"`、CRLF、日本語/emoji、長行/狭幅について、
  F9のsource lineとKUC row/ack targetが一致することを数値検査。足りないline boxをKLEで合成しない。
- 無効lineの初回はlast更新後に拒否/scrollなし、同line再投影は再試行なし、本文増加だけでも再試行なし、
  文書switch後はreset、新しい有効要求はack。handler内のtarget保持と通常frame終端のtarget消去/
  last保持、早期return時の終端未到達、PreviewOnly/TOCの別消費点をそれぞれ検査する。
- TOC/Workspace/DocumentSearchの同時候補、古いByteRange失効、token再投影、reject消費、
  out-of-order/duplicate ack、mount失敗を独立に検査する。
- Windows/macOS/Linuxそれぞれ同一runのinput/host effect/root mount/scroll ack/AX/mediaを回収する。
  state-only test、source読取、画像単独は実UI受入・全OS成功・公開の代わりにしない。

UI非依存の実装承認後も、既存 `Justfile` のcheck-types/lint/ast-lint/fmt-check/unit-test導線を維持し、
新moduleを既存ownership/AST境界検査から除外しない。今回これらのRust導線は実行しない。

## 責務境界と残条件

| 所有者 | この設計で持つもの | 持たせないもの/未対応 |
| --- | --- | --- |
| KUC | modal/結果行/text/menu等のUI、layout/hit test/font/AX、scroll target解決/rect/offset/ack | アプリのpath IO、文書選択policy |
| TextDocumentRegistry + FunctionalEditorHost | raw identity、file load、文書State/Rc、編集履歴 | 全file kind成功fallback、outer modal/mode、workspace UI |
| 新coordinator | text-only action順序、modal意味状態、文書別mode、source-line要求、typed open failure | widget、paint、provider.host差替え、char/byte/rect変換、KUC token/lease switchingの初回実装 |
| 後段host統合 | mount lifecycle、単一scroll arbiter、token/ack照合、KUC projection | KUC内部stateのclone/改変、未公開KUC UIのコピー |
| KLE neutral core | 既存編集・検索の論理契約 | path/registry/modal/view-mode/IO/UI state |
| KLE adapter / launcher | 既存opaque forwarding / 実host起動と観測 | registry/storeの移設、座標補完、成功fixture |

本書の差分は「registryが文書を保持できる」から「選択actionの外側状態を正しい順序で予定する」まで。
実preview/view-modeの描画、close/tab UI、diagnostics等のF6残効果、image/binary/viewer/lazy placeholder、
仮想LinterDocs、新doc clipboard port、KUC結果modal公開root、root switching、row対応、
scroll arbiter/ack/frame終端消費、全OS受入は未完。
`PreviewOnly`という状態値の保存はpreview実装の証拠ではない。

## 親レビューへの引渡し

本設計のDoDはAPI、状態遷移、error timing、実FS回帰、責務境界、既存との差を
固定source/実registry sourceの根拠に結び付けて記載すること。実装DoDへすり替えない。

- [x] 最小単位をUIなしtext-only coordinatorへ限定し、既存registry/loader再利用を明記。
- [x] load失敗後のmodal/mode/line要求、filename gate、typed unsupported拒否を分離。
- [x] 0-based line/1-based表示/snippet byte、EOF/空行、存在検査前last更新/target維持を固定。
- [x] provider/root/revision/switch reset/opaque state/scroll競合/ackの不足と後段gateを明記。
- [x] 実FS回帰条件と後段全OS受入を区別。今回Rust/build/実装は行わない。
- [x] High親レビュー。state-only text coordinatorの範囲で固定routeと所有境界を確認。

親レビューで、根拠のない成功時status解除を削除し、typed errorの返却へ限定した。
root再生成とscroll arbiterは未承認候補へ戻し、KUC所有UI状態の保持要件を明示した。
実装対象はregistry再利用・filename gate・modal意味状態・文書別mode・未消費line要求だけ。
後段KUC接続、行解決、frame消費、全OS、status表示、画像/binaryを承認済みにしない。
