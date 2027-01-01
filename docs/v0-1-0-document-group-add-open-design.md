# 文書タブグループ追加・逐次オープン: 採用設計

Phase Bの詳細実装境界も固定する。以下の補足は既存loaded-only helperの原典成功同等性を拡大せず、direct APIの限定実装を定める。

# Phase B: direct DocumentOps選択の実装契約

前提正本はadoption-v2.md(追加原典照合を含む)、元design.md、独立review M0-M5/T1-T6。AのRecordContent::{Unloaded,Text}/private Recordを利用する。Bは直接Foreground/Backgroundだけ、Cのqueue/add/directrestore、Eの実app/reference/KUCは別で未完のまま。

## 固定する境界

- registry新child moduleにFIRST inspect、明示slot選択、requested-path-aware direct materializeの小さいcrate-private境界を置く。Record/records/activeをpubへ拡張しない。同期呼出し間でreorder/close/並行writerを挟まない。有効slot判定を省略せず、予測不能な不一致はtyped failureとして伝える。fallback/panicなし。
- inspectはslot/content種別の読取だけ。hostを複製/再構築せず、view借用を解放してからmutation。materializeはactiveに関与せず、要求PathがslotのPathと同値であることを検査し、完全host構築成功後にだけraw_path/contentを交換する。pin/順序/recentは保持。Textなら全不変。失敗なら全不変。legacy materializeはAのstored-path契約を変えない。
- nav新childにpublicな非UI型SelectionIntent::{Foreground,Background}とTextAccessPolicy{read_only}、借用DocumentOpenContextを置く。contextは既存groups/store/CallerOwnedDocuments/settings error slotとmutable同一WorkspaceSaveInputを借り、policyを保持する。意図とreadonlyをbool1個へ混同しない。
- `select_document(path, intent, context)`は結果と実施したappend SAVEのOptionを返す。具体型名はrepo調和で選ぶが、OpenedText/ReusedText/AppendedUnloaded/BackgroundExisting/RetainedUnloaded(error)/RetainedVirtualUnloaded/ForegroundLoadFailed(error)/Unsupported(kind)と予測不能な内部slot不一致を区別する。失敗をsuccessに丸めず、errorを文字列化して失わない。
- 追加SAVEを持つのは実新規appendだけ。I1 storeをそのまま1回呼び、返却Resultをreportに保持する。body saveをしない。store失敗でregistry/active/expandedをrollbackしない。既存/lazy/失敗には追加SAVEなし。

## 実際に適用する状態

Foregroundは祖先をraw parent順でworkspace.expandedへ追加(空Path除外)→FIRST検索。既存は明示select→Path変化時scroll_to_line clear→必要なlazy実試行。lazy失敗でもactiveはUnloaded/hostNone、jump clearを戻さない。既存Textはreadonly逆policyやdisk変更/削除でも完全再利用。

未登録Foregroundは適切なtext実load成功までappend/active/jumpを変えず、成功時だけappend/active/jump clear/SAVE。load失敗は旧active/jumpを維持し祖先だけ残す。image/binary/reference/virtualの未対応はtyped unavailable/Unsupportedとし、原典成功同等とは称さない。拡張子だけでmissingをload成功へ変えない。

BackgroundはFIRSTならno-op、未登録はAのappend_unloadedでhost構築/source-bodyIO/存在判定/active/expanded/jump/modal変更なし→append SAVE。records非空/activeNoneは合法。view_modes/search_modalは直接選択で変更しない。

## 実効果を偽装しない

host-owned scroll_to_lineとworkspace.expandedは実変更・実検証する。preview/split/diagnostics/scroll-to-active-tab/TOC/global doc-search/実KUC leaseは未接続であり、reportには必要時unavailable(または明示未完欄)を保持する。appliedという手書きtraceやfakecallback sinkで完了しない。I6の実owner接続が要る条件をBの成功へ代用しない。

## 回帰の範囲

D09-D19のhost条件、T2/T3/T6のdirect条件、raw plain/dot両方向成功/失敗/loaded不変/FIRST他slot不変を実FSで定義する。完全caller JSONのSAVE/unknown保持/skip/IO失敗継続、全既存hostのRc/effect/selection/history/readonly/dirty/saved/pending/storage/projection/search、source bytes、recent/rawactive/pinを維持する。source-body非loadは静的到達確認とmissing/invalidbytesの背景成功→foreground失敗の実FS対照を併用。all slot比較をfilter_map/zipで縮めない。

queue/add/directrestoreの受入はCへ残す。原典のdiagnostic/cache/UIの成功をB単体のreceiptから推論しない。実装候補はignored tmpだけ、正式source/設定は親統合後に全gateで再検証する。KRRの停止/資源要求はしない。

---

2026-10-22、親が全design/D01-D32と独立reviewを読了し、R1/R2の補足を含めて採用した。設計時点の『今回は実装しない』記述は履歴であり、以後の実装開始を禁止するものではない。実装・実行検証・公開の成功を意味しない。

## 追加原典照合: 復元UIとlegacy host API

### direct lazy成功時のraw spelling

固定document.rs→image_document.rs replacement_for_unloaded→FilesystemService.load_document→Document::newを親が全文照合した。direct選択のUnloaded→Text成功は要求pathのDocument全体で置換するので、Path同値でもOsStr表記が異なるA/./Aではraw_pathも要求表記へ更新する。pinは旧値、slot/active/recent/他slotは維持。既存Text再利用・失敗・legacy materializeはraw不変。この条件をD08/D12等の一般的なraw保持文より優先する。Bでplain/dot両方向成功、失敗保持、loaded不変、FIRST他slot不変を実FS検証する。group member文字列の修正、新append、追加SAVEはしない。

固定process_tabs.rsのhandle_action_restore_closed_documentを親が全文再確認した。下記legacy restore_last_text契約は現host API保全だけに適用し、KatanA復元UIの完全踏襲の根拠にはしない。UIはrecent pop→direct Foreground→存在する同raw Path FIRSTへ保存pin適用(保持されたUnloadedも含む)→stable pin sort/現active Path FIRST再解決→最終SAVEとする。新規load失敗でもsort/最終SAVEを行い、recent空だけ無処理。新規append成功ならappend SAVE+最終SAVEの2回、既存/lazy失敗/新規失敗なら最終SAVE1回。typed errorで外側を早期returnしない。phaseAのlegacy T4とは別に、phaseC/Eでdirect復元の成功・保持失敗・pin両値・新規失敗・空recent・逐次SAVEを実FS検証するまでUI復元同等性は未完。この補足を矛盾する一般化より優先する。

# I4 採用設計 v2 と段階計画

親は原design.md全節/D01-D32、固定source-facts、独立reviewのR1/R2・M0-M5・T1-T6を読了し、P2を全採用する。design.mdはv1履歴として変更しない。本v2、元design.md、独立reviewの具体migration inventoryを実装正本とする。矛盾時は本v2とreviewの明示契約を優先する。KRRの進展や人間への選好確認を前提にしない。

## R1: 完全な表現移行

- RecordContent::{Unloaded, Text(FunctionalEditorHost)}、Recordのraw_path/content/is_pinnedを唯一の状態とする。第二registry、fake/default host、Deref/panic互換層、Optionhostとloaded boolの重複は禁止。
- review M0のregistry内30file、registry本体、nav/tests/admission_nonutf8.rsの計32fileを開始時に再棚卸しする。保存済みcaptureのhostは別型なので機械置換しない。registry_snapshot.rsはloaded専用のまま維持し、混在検査にはactivate/materializeを呼ぶ検査器を流用しない。
- 既存実hostをTextで包むだけとし、clone共有/非共有、raw非UTF8/dot/parent alias、無効raw activeを全維持する。全既存test名・case・loop・cfg・assertを残し、loaded-only helperは明示Text matchでErr伝播する。Unloadedをfilter_map/zipで検査から消さない。必要なhelperはtest-onlyで、製品をテスト都合に変更しない。
- 混在比較は全slot数・tag・rawOsStr・pin・rawactive・recentを非侵襲に比較する。Textはstate/effect Rcと全state、Unloadedはhostなし/不変を確認。暗黙activate/loadなし。閉鎖後external hostの履歴往復も保持する。

## R2: legacy と direct の分離

| 入口 | 確定契約 |
| --- | --- |
| legacy activate_text + Text | Reused、FIRST activeへ、Rc/history/readonly/storage/search不変 |
| legacy + Unloaded load成功 | 同slotだけTextへ交換、Reused、pin/rawpath/順序維持後active更新 |
| legacy + Unloaded load失敗 | 原HostError、content/pin/順序/旧rawactive保持、SAVEなし |
| legacy + 未登録失敗 | 既存どおりappend/active変更なし |
| direct Foreground + 既存Unloaded | 祖先展開→FIRST active→異Path時host-owned scroll_to_line clear→load。失敗でもactiveはplaceholder/hostNone、RetainedUnloaded、SAVEなし |
| direct + 新規失敗 | 祖先展開のみ残し、旧active/jumpを保持、残FIFOは落とさない |
| filename missing | 既存loaded/Unloadedがあっても旧Missing早期return、modal維持 |
| restore + 既存Unloaded | recentをpop→legacy materialize。成功だけsaved pin適用→既存sort。失敗も既存sort/原TextRestoreError、recentを戻さない |

materializeは完全host構築と成功時content交換だけを担い、active変更は入口側が所有する。activePathSome/hostNoneとrecords非空/activeNoneは合法。既存wrapperのmodal/CodeOnly/jump契約は変えない。

## 実装計画

1. **A: Record表現+全既存fixture一体移行。** registry本体/小隣接module、M0の全32fileを分類して移行。既存loaded不変、Unloaded非侵襲snapshot、legacy成功/失敗/recovery、restore/pin/close/group/reorderとの混在回帰を追加。機械検索値だけをDoDにしない。
2. **B: 直接文書選択。** 原designのForeground/Backgroundとread_only policyを分離。T2/T3/T6、D09-D19を実FS/全stateで検査。host-owned jump clearはH条件とし、実UI待ちへ逃がさない。
3. **C: add/SAVE/FIFO。** prepare_add再利用→SAVE0→先頭実試行→失敗でも残全件元順enqueue→1poll1背景placeholder。D01-D08/D20-D24、T4を逐次完全JSONで検査。各新appendだけ追加SAVE、lazy/reuseに追加SAVEなし。
4. **D: host部分の全体再検証。** 全既存loaded suite/新mixed suite/全host/strict Clippy/AST/coverage/MSRV。cfg(test)移行をworkspace checkだけで済ませない。閾値/coverage/source対象を下げない。
5. **E/I6: 実app/reference/KUC接続。** 原design D25-D32のA条件を残す。preview/split/diagnostics/実leaseをreceiptのunavailableからsuccessへ丸めない。固定providerから同一registry実所有へ接続するまで全Storybook同等性は未完。KatanA#336は公開後でありこの開始条件ではない。

T1-T6とM3の全mixed状態は独立review原文どおり必須とする。pin/close/reorderアルゴリズムは移行で変更しない。I2/I3新実装を重複しない。

## 現時点

v6実行枠の間は正式source/docs/tasks/manifests/lock固定。Aの実装候補はignored tmpにのみ作り、全体回収後にレビューして統合する。正式docsへの本設計反映も固定解除後に行う。設計採用・候補作成はコンパイル/実FS合格/公開成功ではない。KRRへの停止/資源要求/他repo編集なし。

---

## 採用した詳細契約・完全移行計画

## 修正後に固定する API 契約

| 入口 / 状態 | 結果と状態 |
| --- | --- |
| legacy activate_text / 既存 Text | Reused。既存 state/effect Rc、read_only、storage、history/search を再利用。active を FIRST へ変更 |
| legacy activate_text / 既存 Unloaded、load成功 | 同じ slot のみ Text へ置換して active にする。既存 slot なので Reused。現在 pin/raw path/順序保持。新 host の read_only は今回の policy |
| legacy activate_text / 既存 Unloaded、load失敗 | 原 HostError。content/pin/順序/旧 raw active を保持。成功に丸めず SAVE なし |
| legacy activate_text / 未登録、load失敗 | 現契約どおり append/active変更なし。原 HostError |
| direct Foreground / 既存 Unloaded | 祖先展開→FIRST active→path-change reset→load。失敗でも active はその slot、host=None、warning/RetainedUnloaded。旧 activeへ戻さず、SAVE なし |
| activate_filename / select_filename の missing | 既存 loaded/Unloaded の有無にかかわらず従来の早期 Missing。後者は modal 維持 |
| select_filename の実試行 / markdown hit | 既存 wrapper の error/modal/CodeOnly/jump 契約を保持。直接 select_document に無条件合流させない |
| restore_last_text / recent と同pathの Unloadedが既存 | recentをpop→上記 legacy activate_text。成功なら saved pin 適用→既存sort。失敗なら pin非適用、既存sort、原 HostError付き TextRestoreError。recentを戻さない |

純粋な load/materialize は「完全な host を作って成功時だけ content を交換」までに限定する。どの入口がいつ active を更新するかは loader の責務にしない。`active_path=Some(path), active_host=None` と `records非空, active=None` はともに合法で、empty registry と区別する。

## 有界な完全移行計画

### M0: 開始時 inventory を固定する

下表は live snapshot の全 `.host\\b` 該当ファイル。基準ディレクトリは `tools/kle-storybook-host/src/text_document_registry/`。件数は「該当行数」である。既存テストの名前、case/table/loop、cfg(unix) を削除・縮小しない。

| 相対ファイル | 該当行 |
| --- | --- |
| `bulk_close/history.rs` | 6 |
| `bulk_close/identity_unix.rs` | 1 |
| `bulk_close/identity.rs` | 2 |
| `bulk_close/pin.rs` | 1 |
| `bulk_close/queue.rs` | 3 |
| `bulk_close/support.rs` | 6 |
| `checkpoint.rs` | 7 |
| `close/invalid.rs` | 1 |
| `close/matrix.rs` | 4 |
| `close/retained.rs` | 3 |
| `groups/tests/close/identity.rs` | 1 |
| `groups/tests/close/restore.rs` | 7 |
| `groups/tests/close/state.rs` | 7 |
| `groups/tests/path_references_unix.rs` | 2 |
| `groups/tests/path_values.rs` | 1 |
| `groups/tests/preparation_identity.rs` | 4 |
| `groups/tests/preparation_paths.rs` | 1 |
| `groups/tests/preparation_state.rs` | 10 |
| `groups/tests/preparation.rs` | 10 |
| `groups/tests/reorder_paths.rs` | 4 |
| `groups/tests/reorder_state_branches.rs` | 1 |
| `groups/tests/reorder_state.rs` | 8 |
| `groups/tests/support.rs` | 11 |
| `metadata/pin.rs` | 1 |
| `persistent_snapshot/tests/host_state.rs` | 10 |
| `persistent_snapshot/tests/support.rs` | 9 |
| `restore/path_identity_unix.rs` | 2 |
| `restore/pin_order.rs` | 4 |
| `restore/support.rs` | 5 |

直接 Record 構築も独立に追う。上表には含まれない `persistent_snapshot/tests/non_utf8.rs` も必須で、registry 配下の要移行候補は合計30ファイル。

| 直接構築箇所 | 維持する性質 |
| --- | --- |
| bulk_close/identity.rs:81 | 同一 file の別 slot は独立した host Rc。dot と parent alias の既存 oracle |
| persistent_snapshot/tests/non_utf8.rs:12 | raw 非UTF8 path と backing host path が異なる fixture、無効 raw active を無補正 |
| persistent_snapshot/tests/support.rs:60,67 | virtual と duplicate raw path。意図的に同じ host Rc を clone する fixture |
| groups/tests/preparation.rs:122 | diskを必要としない既存 with_document fixture を Text として維持 |
| groups/tests/preparation_identity.rs:21 | Path同値の異なる raw spelling ごとに異なる host/effect Rc |
| groups/tests/close/identity.rs:39 | dot alias、FIRST 復元、既存 close/restore の差異 |

製品側の `text_document_registry.rs` の Record 定義/active_host/新規構築、registry外 `workspace_navigation_coordinator/tests/admission_nonutf8.rs` も追う。計32ファイルが表現変更の静的確認対象。さらに `workspace_navigation_coordinator/tests/registry_snapshot.rs` は混在 fixture へ再利用する場合の検査器見直し対象であり、単なる型エラー件数には含めない。provider/projection の `self.host` は別型の所有フィールドで、置換対象ではない。

再検索はこの host 範囲の `.host\\b`、`Record\\s*\\{`、`host:`/shorthand assignment を組み合わせ、各 hit を Record / 保存済み loaded capture / 無関係な owner に分類する。上記数字は親の並行統合で変わり得るため、実装直前に差分だけ再確認する。全 source の一括 host→content 置換は禁止。

### M1: representation と loaded-only fixture を一体で移行する

1. 製品は `RecordContent::{Unloaded, Text(FunctionalEditorHost)}`、`Record { raw_path, content, is_pinned }`。既存実 host はそのまま Text で包む。host を再構築・再loadしない。
2. active_host は Text のみ Some。panic/Deref、fake/default host、`Option<host> + is_loaded` は不要。
3. loaded-only テストは `match &record.content` で Text を確認して既存 host assertion に渡す。局所 test-only 関数が必要なら Result<&FunctionalEditorHost, テストエラー> とし、Unloaded を説明付き Err にする。infallible compatibility wrapper、production test都合API、型の Deref 実装を作らない。
4. 保存済み `Saved.host` / `HostCapture.host` は loaded capture なら FunctionalEditorHost のままでよい。これらまで機械的に enum 化しない。Record 参照側だけ明示的に取り出す。
5. 既存直接 constructor の clone共有/非共有を上表どおり保存する。構築 API を activate_text に置換して dedup/active/load を混入させない。raw path から host を作り直さない。
6. 全既存 loaded fixture を残し、比較値や loop範囲を変えずコンパイルへ持っていく。field名を `host: RecordContent` に留めても呼出し契約は変わるため、この移行は省略できない。

### M2: 混在 fixture の検査器を非侵襲にする

- 旧 loaded-only capture は strict Text のまま残す。Unloadedを既存 fixture へ混ぜて既存 assertions を条件付き省略する変更はしない。
- D24など混在ケースは test-only の captured payload を Unloaded/Text に分け、slot数、payload tag、raw OsStr、pin、raw active、recent を全 slot で検査する。Text同士は現行の全 Rc/状態 assertion、Unloaded同士は hostなし/同状態を検査し、variant変化は明示的に失敗させる。
- `filter_map(Text)`、`zip` で不足要素を黙って切ることは禁止。比較前に総数一致を確認する。意図した操作以外で host を materialize/activate しない。
- 現 `RegistrySnapshot::assert_registered_hosts` の activate loop は既存 loaded-only テスト専用として残すか、既存 narrow fixture 導線を使う非侵襲比較へ移す。mixedケースで再利用禁止。「activeなしなら空」は mixed oracle に持ち込まない。
- checkpoint の fs::read は既存 loaded fixture の検証として維持する。missing placeholder用は「不存在」、invalid bytes用は実bytesを別途照合し、検査補助のreadと製品のsource-body loadを混同しない。

### M3: 新しい状態の最小回帰を追加する

既存 suite を全維持したうえで D11/D15/D24 に次を追加する。I2/I3 の動作を作り直さず、既存操作と既存期待順序のまま payload保全を検査する。

- Text(編集済み、readonly、effect errorあり) と Unloaded(実file/missing/invalid bytes) の混在。activeは loaded / Unloaded / None。既存の無効index fixtureも削除しない。
- pin sort、prepare_add FIRST unpin、snapshot、close各種、group collapse/close、reorder の保持・移動・削除で暗黙loadなし。閉じた placeholderも recent(path,pin) にだけ入り、pending FIFO は元規則のまま。
- state/effect Rc::ptr_eq、選択、undo/redo の実往復、read_only、dirty/saved/pending revision、storage baseline/pending/path、search query/results/navigation、projection revision、recent順序/pin、source bytes を保持。
- retained loadedの外部 cloneも処理後に編集/undo/redoできることを従来どおり確認する。closed hostの clone を検査していた fixtureも消さない。
- pin/close/reorder の状態数・期待 active 補正は既存 oracle を使う。Unloaded対応を理由に既存アルゴリズムを変更しない。

### M4: legacy と direct の契約差のテストを追加する

| ID | 必須回帰 |
| --- | --- |
| T1 | legacy activate_text: 既存Text→逆readonlyでもReused/Rc不変。Unloaded→成功はReused/同slot/pin保持、失敗は原typed error/旧active保持 |
| T2 | direct Foreground: 旧loadedにjump intentあり→別path Unloadedがmissing/実directory/invalid UTF8。activeはplaceholder、host=None、scroll_to_line=None。same Path再選択はresetしない |
| T3 | direct新規load失敗は旧active/jumpを保持。Background新規/既存もjump維持。filename Missingはmodal/active維持、実試行は従来close。markdownはerror後もCodeOnly/jump契約 |
| T4 | loaded Aをcloseしrecentに入れ、残pendingのAをbackground placeholderとしてappendしてからrestore。成功/失敗、saved pin true/false、他Text dirty、pending/recent順序を検査 |
| T5 | 混在 registry snapshotを検査するだけで、active/load/SAVE/queueが変わらない。active=Noneだがrecords非空、およびactive Unloadedでhost=Noneを許容 |
| T6 | lazy失敗→同じfileを修復→成功→外部disk変更→再選択。成功は一回だけ実loadし、その後は既存Textのstate/effect Rcと編集履歴を再利用。新append/追加SAVEなし |

T2/T3 の `scroll_to_line` はすでに coordinator が所有するため H として検査できる。実 scroll位置、TOC、preview、tab focus/lease の受入は D25/D27/D31 の A として別に残す。既存 private activate_text の成功条件を直接選択へコピーしない。

### M5: 実装後の既存品質ゲートを全て維持する

今回は実行しない。実装許可後に既存 Justfile の fmt-check/check-types/lint/ast-lint、unit-test/test、coverage を使用する。check-types は `check --workspace` のみなので、これだけでは `#[cfg(test)]` constructor/helper の移行完了を証明しない。unit-test の all-targets/all-features と doc test、lint の all-targets/all-features を省略しない。既存 coverage 閾値・検査対象・test数を下げず、ignore/cfg無効化/allowを足さない。重い検証の時期・資源配分は親の許可範囲に従い、KRR操作や別repo編集は発生させない。


---

## 元の詳細設計と受入条件

# I4: group add + SAVE + document open 設計

結論: 既存 `prepare_add` を再利用し、同じ registry に対する SAVE → 先頭の foreground 選択試行 → 残り FIFO enqueue → 1 poll 1 background placeholder append → 選択時 lazy load を非公開 host へ接続する。全件同期 load、filename 選択の流用、第二 registry、汎用 UI の複製は採用しない。

本書は実装前設計であり、実装許可・型成立・テスト成功・I4/I6 完了を意味しない。原典固定参照は KatanA `4f6a6287c650a38633c7baeb544a92e739c68567`。親 `source-facts.md` を最初に読み、その原文を保持した。行付き原典抜粋・現行 host 抜粋は同ディレクトリ `evidence.md` に保存する。

## 1. 範囲と完了の区別

- 今回の成果物は本書、`report.md`、根拠のみ。source / manifest / tasks / 正式 docs / 設定を書かず、Cargo・helper・重検査・KRR 操作・他チャット・委任・worktree 作成・stash を行わない。KRR が絶対優先であり、将来の検証もその資源を奪わない。
- 親が別途統合する I2 lifecycle と I3 reorder の操作・SAVE・checksum・cleanup を変更しない。I5 create / clock / inline rename も対象外。既存の I1 SAVE 契約を使い、変更しない。
- I4 の text host 実 dispatch と実 FS 回帰は KUC の未公開 UI 配送や KatanA #336 を前提にしない。限定 host を直接駆動して独立に実装・検証できる。
- 一方、text host 合格だけで reference 文書、preview/split/diagnostics、KUC UI、実 app 設定 loader、全 OS の同等性を宣言しない。これらの実接続が必要な行は節8で明示し、I6 へ接続する。広い外部課題を理由に I4 の独立部分全体を停止しない。
- 親 docs の I4/I6 未完記述と、実ファイルに既に存在する I1 / `group_lifecycle` を区別する。現物の存在は実行合格の証拠ではない。

## 2. 原典事実と現行との差

根拠 ID の F は固定 Git object、H は現 checkout の読取 snapshot。`evidence.md` にパスと行を掲載する。

| 根拠 | 確定事実 | 設計上の帰結 |
| --- | --- | --- |
| F1 process_groups:5-24,72-115 | lossy member 全除去、raw Path 同値 FIRST unpin、FIRST 非 demo target 追加、found 時だけ別 id の空 group 除去、SAVE、その後未 open 抽出 | unknown/demo/空/no-op でも SAVE と dispatch 判定まで進む |
| F2 process_document:148-177 | action 選択は modal close を追加するが open_multiple は DocumentOps を直接呼ぶ。先頭 true の戻り後に全残件を push_back | 先頭失敗で残りを落とさない。modal close を持ち込まない |
| F3 shell_ui_update:54-57 | poll ごとの pop_front は1件、false 選択の後 repaint | while/drain、1フレーム内の再 poll、worker 全件 load は不可 |
| F4 document:19-122 | true の祖先展開は lookup/load より前。既存 false は return。新規 false は new_empty。新規 append ごと SAVE | 初回 SAVE と append SAVE は別。失敗でも祖先展開は戻さない |
| F5 image_document:8-53 | 実在 image/binary は reference。未 loaded は成功時だけ置換し pin 継承、失敗は warn と元文書保持。Katana:// は lazy load skip | failed lazy load と新規 foreground failure を別 outcome にする |
| F6/F7 core Document / FS service | new_empty は空・clean・unloaded・unpinned・非 reference、load_document は read_to_string。missing を作成しない | 背景で with_file / exists / canonicalize / 本文 read を呼ばない |
| F8/F9 state / scroll | split は path ごと初回のみ設定。binary path の set_active_view_mode は「現在 active」に作用。scroll/TOC reset は Path が変わる時のみ | background binary が既存 active の mode に及ぼす効果も隠さない |
| F10 shell types | queue は KatanaApp の VecDeque<PathBuf> | tick は app owner の責務。UI widget / document host ごとには所有させない |
| F11 manage:109-188 | settings → root/temp 判定 → global → V2、IO失敗で後段継続 | SAVE の失敗を open 全体の rollback / 中断へ変えない |
| H1/H2 registry / prepare | Record.host は必須 FunctionalEditorHost。activate_text(path, read_only) は常に active を変え、new は同期 with_file。prepare の to_open は SAVE 前抽出 | 必須 host 表現を局所変更する。read_only を activate と解釈しない |
| H4 coordinator | select_filename は exists 早期 Missing、実試行後 modal close。image/binary/virtual admission は Unsupported | I4 から select_filename / select_markdown_hit を呼ばない |
| H5-H7 host/storage | Rc<RefCell<State>> に本文/history/search/storage。with_file は canonicalize + read_to_string。memory host は unconfigured storage | 空 memory host を「ロード済み placeholder」と偽らない |
| H8-H11 runtime | StorybookWindowApp → StorybookHost → InjectedProjection → LeaseProvider が単一 FunctionalEditorHost を保持。registry/coordinator への実接続・tick はない | API を追加するだけで runtime 接続済みとはしない |

**非ロード保証の範囲:** background の Document/new_empty 経路は本文 storage を読まない。ただし原典は append 前に `full_refresh_preview(path, empty, ...)` も呼ぶ。F12 preview:94-102 → F13 DocumentSurfaceSource.local:21-44 は binary preview 用に canonicalize / read_bounded する。したがって「原典の全 preview/frame が全種類で disk IO ゼロ」は誤り。I4 text placeholder の source-body load ゼロと、非text preview の別 IO を分離し、後者の成功を今回発明しない。

## 3. 採用する最小構造

### 3.1 単一 registry の Record を明示状態へ

提案形（未実装、既存公開 KUC API ではない）:

```rust
enum RecordContent {
    Unloaded,
    Text(FunctionalEditorHost),
}
struct Record {
    raw_path: PathBuf,
    content: RecordContent,
    is_pinned: bool,
}
```

`Option<host> + is_loaded` の二重真偽値、placeholder 専用 Vec、第二 registry は作らない。Unloaded は空 buffer / clean / no text storage / no history / no pending save を意味し、FunctionalEditorHost::new や with_document でサンプル本文を作らない。非text reference 用の架空 host/renderer/成功 variant は今は追加しない。

- path / pin / raw active / recently_closed は現 Record / registry のまま。snapshot は content に関係なく元列の全 path/pin を採取し、placeholder も保存する。load 状態は wire に足さない。close / group / reorder のアルゴリズム変更なし。
- `active_path()` は active placeholder の path を返す。`active_host()` は Text のみ Some、Unloaded は None。以前の active host に fallback しない。open_count / paths は placeholder も含む。
- loaded 再選択は既存 host / state Rc / effect_error Rc / storage baseline / history を再生成せず再利用する。背景既存は content に触れない。pin 値の変更は prepare_add の FIRST unpin と明示 pin 操作だけ。
- lazy load は一時的な host を完全構築してから同じ Record の content だけ置換。raw_path・現在の pin・位置を保持する。失敗は content を変えず、clear / remove / default host への置換をしない。成功後は再選択しても再 load しない。
- 既存 `activate_text` 利用者には Unloaded をロード済み Reused と返す抜け道を残さない。共通の低位 materialize 処理を使い、失敗なら typed error を返して placeholder を保持する。DocumentOps 相当の coordinator 経路だけが、既存 placeholder failure 後も節4の activation 効果を継続する。既存 loaded の API 挙動は変えない。
- 既存 close/reorder/collapse が active を placeholder へ動かしても、暗黙 load はしない。描画/projection が host=None を明示処理する必要がある。親の操作実装には手を入れず、この新しい状態への互換回帰を追加する。

### 3.2 dispatch と runtime owner

`WorkspaceNavigationCoordinator` を registry と document-open FIFO の唯一の論理所有者にする。追加する queue は `VecDeque<PathBuf>` 1本、private。原典 shell 所有からの配置変更であり、挙動同等のための host 内集約と明記する。UI に queue の mutable handle を公開しない。

非公開 host 内の追加入口は次の3個に限定する（名前は提案、現存 API と称さない）:

1. `add_group_and_open(id, members, open_context)` : prepare → SAVE → foreground attempt → enqueue を直列実行。
2. `select_document(path, SelectionIntent::{Foreground, Background}, open_context)` : DocumentOps 相当。bool 誤読を避ける。foreground と host の `TextAccessPolicy { read_only }` は別概念。
3. `poll_pending_document_open(open_context)` : 1回だけ pop_front、Background 選択、結果と repaint 必要を返す。空なら無処理。

戻り値も曖昧な bool にしない。選択結果は `OpenedText / ReusedText / AppendedUnloaded / BackgroundExisting / RetainedUnloaded(error) / RetainedVirtualUnloaded / ForegroundLoadFailed(error) / Unsupported(kind)` を区別する提案とする。retained は active path を選択済みでも loaded success ではない。add report は `prepare後のto_open列 / SAVE0のResult / firstのOption<選択結果> / first append SAVEのOption<Result> / enqueueした元順列`、tick report は `poppedのOption<PathBuf> / 選択結果 / append SAVEのOption<Result> / repaint_required` を持つ。効果の unavailable は別欄で保持する。これは観測のためのreportであり、実処理の代替ではない。

`open_context` は既存 store / caller完全文書 / groups / settings error slot を借用し、同じ workspace 入力を **mutable** に借りて expanded_directories を更新する。I2 の `GroupLifecycleSave` を変更せず別の狭い借用引数として追加する。SAVE 前に registry の可変 borrow を解放し、非再入の同期処理とする。callback を AppGroupStore に足さない。

新 text の read_only は caller の明示 policy（通常 false）を使う。OS permissions から黙って変更しない。既存 loaded は呼出し policy で上書きしない。background は policy に関係なく編集 host を作らず、後の foreground 時に caller が供給する policy で実 load する。原典には read_only 引数自体がなく、この policy は現 host 契約であり activate の代替ではない。

実 app の所有点はまだない。I6 で window/app の host owner が coordinator / groups / 完全設定 / workspace を長寿命保持し、その owner が描画前の poll を1回呼び、pop 時は成功/no-op/失敗に関係なく repaint を要求する。子 widget・lease 構築・paint の再実行で poll しない。group action はその poll 後の action dispatch に置くため、今回 enqueue した残件を同じ poll 内で即消費しない。

現在の LeaseProvider は固定 host clone を保持し続けるため、そのままでは active 切替を表示できない。I6 は同じ registry の active loaded host から lease を発行し、Unloaded/unsupported は明示状態にする。古い host を表示し続ける、placeholder に editable 空 text lease を発行する、receipt だけで active 配送成立とする実装は禁止。KLE core の公開 interface や KUC generic widget を I4 に複製しない。

## 4. literal 処理手順

### 4.1 add の1回の呼出し

1. caller が I1 の完全設定受付を済ませていることを前提に開始。不正 raw 入力は adapter で受付拒否し、add を呼ばない。部分 DTO から設定を再構築しない。
2. `groups.prepare_add(id, members, &mut registry)` をそのまま1回呼ぶ。lossy group membership と raw Path lookup は使い分ける。FIRST unpin 後の sort はしない。unknown/demo も先行除去/unpin を維持する。
3. **SAVE0 を必ず完了まで試行**。この時点では新規文書はまだ registry にない。IO error を report に保持し、後段も試行する。
4. 既存 prepare が返す to_open を使用。原典の SAVE 後抽出と同値なのは prepare から dispatch まで open 集合不変・SAVE 非再入・並行 writer なしの場合だけ。queue にあるだけの path は open とは数えない。この前提を破る非同期/callback 追加時には抽出位置を原典へ戻す設計再評価が必要。
5. to_open 空なら終了。非空なら先頭1件を Foreground で **実際に** 試行。成功 receipt の捏造、事前存在判定による Missing 化、失敗時に次件を繰り上げ active 化しない。
6. 新規 load error / Unsupported / SAVE error があっても、残りを全件、元順・重複そのまま既存 queue の末尾へ追加。戻り値は SAVE 結果・先頭結果・追加件数を別々に持つ集約 report とし、先頭の `?` で enqueue を飛ばさない。

有効な CallerOwnedDocuments は private Map の構造を維持するため、通常の SAVE 途中失敗は IO/serialize report 内にある。現 AppGroupStore::save の防御的 DocumentAdmissionError が返った場合も、開始後の処理を暗黙 rollback せず失敗として集約し残件 enqueue は実行する。その操作を成功と報告しない。これは受付前に不正入力を供給してよいという意味ではない。

### 4.2 Foreground (activate=true 相当)

1. path の祖先を raw Path の parent 順で workspace.expanded に追加、空 Path は入れない。成功/失敗/Unsupported に関係なく、lookup / load より前。canonicalize や workspace root への切り詰めなし。
2. raw Path 同値 FIRST があれば、先に raw active をそこへ変更し scroll-to-active-tab を要求。旧 Path と異なる時だけ document scroll / TOC reset を要求する。
3. 既存 Text は再 load しない。既存 Unloaded かつ非 Katana:// は実 text load を試す。成功時だけ content を置換し現在の pin を保持。失敗/現 host が非text Unsupported の場合は Unloaded を保持して warning outcome、active は戻さない。Katana:// の Unloaded は原典どおり lazy load skip、loaded success と呼ばない。
4. 既存経路は、保持した空 buffer を含む現在の source で preview refresh、文書形式なら現在 active を PreviewOnly、文書検索 open 時のみ matches refresh、RefreshDiagnostics 要求を行い return。**SAVE なし、split 再初期化なし**。lazy failure は新規 cannot-open status error へ置換しない。
5. FIRST がなければ適切な concrete loader を試す。現 text 範囲は FunctionalEditorHost::with_file。missing / directory / invalid UTF-8 等は typed error + cannot-open status 要求、append/active change/preview/split/診断/SAVE はしない。祖先展開は残る。存在しない file を空作成しない。
6. 新規 text load 成功は source で preview refresh → Record append(unpinned) → active を末尾へ → scroll/tab要求・Path変更時reset → 検索 open 時 matches refresh → split 初回初期化 → 文書形式なら active PreviewOnly → **SAVE_append** → RefreshDiagnostics 要求。新規 loaded の revision/selection 初期値は既存 FunctionalEditorHost の値であり、core Document の revision=0 まで同一とは主張しない。

### 4.3 Background (activate=false 相当) と tick

1. tick は queue が非空なら1件だけ pop。前から順に、他の既存 pending を追い越さない。
2. raw Path 同値 FIRST が既にあれば直ちに no-op。Text/Unloaded/dirty/read_only/削除済み disk のどれでも本文 IO・active変更・SAVE・refreshなし。ただし tick 自体の repaint は必要。
3. 未 open なら種類/存在で前払い reject せず Unloaded Record を1件作る。missing/image/binary/virtual も placeholder 自体は作れる。with_file/with_document/exists/canonicalize/source read はこの文書 storage 経路では呼ばない。
4. 原典の順序は空 source で preview refresh → append(unpinned) → active不変・祖先展開なし・tab scroll/resetなし・文書検索 matches不変 → path の split 初回初期化 → 文書形式なら **現在の active** を PreviewOnly → **SAVE_append** → RefreshDiagnostics 要求。background は一切効果がない、とは記述しない。
5. poll が pop したら repaint を要求。再 enqueue / 自動 retry / next foreground 繰上げ / queue dedup / 全件 drain はしない。

### 4.4 lazy load と失敗回復

placeholder を foreground 選択した時点の実 file 内容を読む。background enqueue/append 時点の内容を cache しない。load 成功時に新 host の実 storage baseline を確立する。失敗時も同じ Record・pin・raw path・位置・空状態を保持し、後で file を修復して同じ選択をすれば再試行できる。成功後の同一選択は実 file を再読せず dirty/history/selection を保持する。

この選択は open_multiple の直接 DocumentOps 経路では modal を閉じない。既存 filename 選択や markdown hit の UI action として選択された場合だけ、従来の wrapper が modal close / jump / CodeOnly を追加する。filename の missing 早期 return もその入口だけに残す。直接 DocumentOps なら既存 loaded の disk が消えても再利用できる。

## 5. SAVE と効果の境界

SAVE は workspace/settings の保存であり、本文 `State::prepare_save` / `flush_save` ではない。dirty 本文を自動保存せず source bytes を不変にする。group 全5field、空/duplicate group、member元順・重複を保存する。

成功/失敗を問わず SAVE invocation 数は `1 + 実際に新しく append した Record 数`。既存 Text / 既存 Unloaded 再選択、lazy 成功/失敗、background既存、空queue では追加 SAVE しない。IO 失敗後も当該 append と queue を戻さず、次 tick も通常どおり進む。追加の「最後にまとめて SAVE」は原典にない。

各 SAVE は I1 の settings → workspace decision → global → V2 と全 unknown leaf 保持、virtual filter・raw index・無補正を継承する。expanded 更新後の append SAVE には最新の同じ expanded 集合を渡す。foreground失敗/既存選択の祖先展開だけでは SAVE されないが、その後の background append SAVE に展開済み集合が入る。caller workspace を clone して古い expanded を保存しない。

preview / split / diagnostics / scroll-to-tab / TOC / workspace-wide doc search は現在の coordinator だけでは未実装。追加 field に「処理済み」と書くだけでは完了しない。選択の分岐結果には `applied / not-required / unavailable` を区別し、**unavailable を成功へ丸めない**。実 app adapter では上記順序の concrete owner に同期配送し、実状態/実処理結果で回収する。汎用 callback bus / mock effect sink を作って合格としない。

text host 単体で検査できるのは実 registry / FS / FIFO / pin / 本文 host / SAVE。文書内 search は既存 State の query/results を再利用し、新規 host の既存初期化以外で無条件 refresh_search しない（これは search_navigation を clear する）。原典の app-wide open search query の active source 切替は I6 の実検索所有点で検証する。per-document search が存在するだけでその同等性を主張しない。

## 6. 非text / reference / KUC を成功扱いしない

| 経路 | 固定原典 | 現 host と採用方針 |
| --- | --- | --- |
| 実在 image の新規 Foreground | is_reference=true、file URI Markdown buffer の Document | 現 admission は Unsupported。reference Text host を発明せず outcome を明示、残り enqueue 継続。実 reference adapter ができるまで同等性未達 |
| 実在 binary の新規 Foreground | is_reference=true、空 buffer、実 preview intake | Unsupported を success/empty text としない。preview 実入出力まで後続受入が必要 |
| image/binary の Background | new_empty を append。binary preview は別 IO、active modeへ副作用あり | registry placeholder / SAVE は独立実装可能。preview/mode効果未接続なら部分達成として記録 |
| image/binary placeholder 選択 | referenceへ置換成功時 pin継承。失敗なら旧placeholder保持してactive継続 | text decoderで画像bytesを無理に読む前に分類し、Unsupported+retain。reference完成後は同じ Record の payloadを置換する拡張とし、別 open registry にしない |
| Katana:// の選択 | 既存 Unloaded は reload skip。新規は load_or_create → FS load の分岐 | virtual生成成功を推測しない。現 admission Unsupported と固定 source の違いを記録 |
| KUC group action / placeholder UI | appの意味的配送と汎用UI所有は別 | 公開 payload / lease / focus 終端を確認した I6 で接続。座標/drag/menu/inline widget を host へコピーしない |

非text の不足は literal DoD の未達である。text-only 部分を明示して前進できるが「I4全経路完了」と言い換えない。KRR/KDV/KUC の修正・依存更新を本設計から開始せず、KatanA #336 や包括的 source closure を独立 text host 検査の前提にしない。

## 7. 将来の変更箇所と実装順（今回は変更しない）

| 順 | 最小単位 | 変更予定境界 / 検証 |
| --- | --- | --- |
| A | RecordContent と materialize | text_document_registry.rs と小さな隣接 module。snapshot/pin/close/reorder は content 非依存を維持。既存 loaded Rc 回帰と Unloaded host=None を先に固定 |
| B | 直接 document 選択 | coordinator 隣接 module に Foreground/Background、expanded 更新、typed outcome。既存 UI wrapper の missing/modal/jump を回帰。read_only を独立 policy 化 |
| C | add + SAVE + FIFO | coordinator 隣接 module と専用 tests。prepare_add を再利用、I1 store 無改変で各 append から保存。既存 lifecycle module と親 reorder 統合に触れない |
| D | host 部分実 FS 受入 | 節8の H 行を実行し、実 read-back と Rc を照合。新 fixture helper が必要なら既存 test fixture 内の小変更だけ。製品に mock/失敗注入を足さない |
| E | 実 app owner / reference / KUC 接続 | I6 の別実装として既存 provider の固定 host 所有から同じ registry へ接続し、A 行を回収。将来変更先を明記しただけで今回は edits / task更新しない |

実装時はリポジトリ既存の unit-test/test・fmt-check・lint・ast-lint・coverage 導線を使い、現在の閾値を維持する。対象 test の存在・正確なフィルタを実装後に確認してから実行する。今回は Justfile の定義読取だけで、これらのコマンドは実行していない。KRR資源優先とユーザーの実行許可範囲を守る。

## 8. literal 受入 DoD マトリクス（全行未実行）

H = 非公開 host へ直接 dispatch して独立に成立させる条件。A = 実 app/reference/KUC 所有点も必要な条件。全体 I4 同等性は関連 H/A の両方で判定し、H 合格を A 合格へ代用しない。各行で操作前/prepare後/SAVE0後/first後/各tick後/各lazy選択後を別 snapshot にする。

| ID | 層 | fixture / 操作 | literal oracle |
| --- | --- | --- | --- |
| D01 | H | target複数同id、他group、全5field、existing pinned を含む add | lossy member全除去 → Path同値FIRST unpin → FIRST非demo target append、同id空group保持、他id空group除去。順序/重複/既存host不変 |
| D02 | H | unknown / demo id、空members、既存だけ | 先行除去/unpinを実行、foundでない時はpruneしない。SAVE0必須。未openがあればunknown/demoでもfirst+queue、空ならdispatchなし |
| D03 | H | [A(text new),B,C]、既存active X | SAVE0では[X]、first後[X,A] active=A、queue=[B,C]。その場でB/Cは開かず、SAVEは2回 |
| D04 | H | first missing / 実directory / invalid UTF-8、残[B,C] | SAVE0試行後、祖先展開、typed cannot-open error、appendせずactive=X、queue=[B,C]。first失敗を理由にenqueue中止/次件active化/rollbackしない |
| D05 | H | first成功、rest [B,B,C] | queue重複保持。tick1 B placeholder+SAVE、tick2 B既存no-op、tick3 C placeholder+SAVE。active=A。残件数3→2→1→0、空poll無処理 |
| D06 | H | first失敗 [bad,B,B]、または [bad,bad,B] | first失敗でも残全件FIFO。restのmissing badもplaceholderになる。append数だけSAVE。失敗pathをqueueから自動排除しない |
| D07 | H | 既存pending=[P,Q]へ add [A,B,C] | Aだけ即foreground、queue=[P,Q,B,C]。新規pendingを優先しない。別addのfirstはqueueより先に試行する原典挙動を維持 |
| D08 | H | to_open同Path重複 / dot spelling / parent alias / symlink / 非UTF8 | Path同値とraw OsStr保持、lossy membershipを別検査。dedup/canonical sortなし。disk同一でもPath非同値は別Record、storage canonical pathでraw keyを上書きしない |
| D09 | H | 背景 missing / invalid UTF-8 / text bytes を append | source-body load/exists/canonicalizeなしでUnloaded、空/clean/unpinned、host=None。active/expanded/search/modal/scroll不変。source fileを作成/変更しない |
| D10 | H | enqueue後に同pathを手動foregroundで開き、tick消費 | background existing はloaded/dirty/read_only/Unloadedいずれもno-op。新Record/再load/active change/追加SAVEなし、popとrepaintだけ |
| D11 | H | active=None の registry で background append | records非空でもactive=None/active_host=Noneのまま。SAVE raw active=null。勝手に最初のplaceholderをactiveにしない |
| D12 | H | placeholder作成後、disk内容をold→newに変更して選択 | 選択時newを実read、loaded hostを構築、Record位置/raw_path/pin保持、active変更、追加SAVEなし。再選択では再readしない |
| D13 | H | placeholderをpin後にlazy load失敗→実file修復→再選択 | failureで同Record/pin/空状態をretain、activeはplaceholder、host=None、warning。修復後実load成功、pin保持、queue/recent不変、SAVEなし |
| D14 | H | placeholder missing / directory / invalid UTF-8 lazy failure | 新規first errorと区別。activeを旧文書へ戻さず、空host成功にしない。path/祖先は保持。検索/preview等の後段要求はA行で検証 |
| D15 | H | existing loaded dirty、selection、undo/redo、saved/pending revision、storage pending/baseline、projection rev、effect slot | prepare/SAVE/backgroundで全状態とstate/effect Rc::ptr_eq保持。foreground再利用も本文/編集履歴/read_onlyを保持。source bytesの自動保存ゼロ |
| D16 | H | read_only既存へ逆policy、new read_only=true、background→lazy read_only=true | existing policy非上書き、新loadedのread_only=true、背景はhost未生成。lazy成功時にpolicy適用。activateとの混同なし、編集/saveは既存ReadOnly契約どおり拒否 |
| D17 | H | 既存loadedのdiskを削除し直接select / filename selectを比較 | DocumentOps直接は既存再利用、背景existingもno-op。filenameは従来Missing早期returnでmodal維持。入口間の差を消さない |
| D18 | H | modal openでadd first成功/失敗、tick、direct placeholder選択 | modalは全て維持。filename実試行は成功/失敗ともclose、filename missingは維持、markdown hitのCodeOnly/jumpは既存wrapperだけ |
| D19 | H | 深いpathのfirst成功/失敗/unsupported、背景同path | foregroundのみlookup前に全祖先追加、空Path除外、失敗時も非rollback。背景はexpanded不変。SAVE0には追加前、append SAVEには追加後集合 |
| D20 | H | 既存完全文書+未知深層値、group全5field、placeholder含む逐次SAVE | 各settings/global/V2を実read-back。許可3パス以外の全leaf/key/null/配列順を保持。V2 tabsにはUnloadedも含め、active raw index/pathを補正しない |
| D21 | H | [A,B,B,C]、既存reuse、empty、firstfail、lazyretry の各branch | SAVE回数は常に1+新append数。firstfailにappend SAVEなし、duplicate既存/lazyに追加なし。stage実記録と各file全文を対応付け、最後のread-backだけで中間SAVEを証明しない |
| D22 | H | settings/global/V2の実directory衝突・親通常file衝突 | I1の非中断順序、error slot保持/次回成功clearを継承。SAVE errorでもfirstとrest enqueue/tickを継続、source本文は不変。mock/permissionだけで代用しない |
| D23 | H | rootなし / temporary / global未登録、virtual placeholder混在 | settings先行、規定skip先のbytes/存在/Value不変。virtual tabs filterとunfiltered raw activeを継承、group memberは勝手にfilterしない |
| D24 | H | placeholderを既存pin/close/group snapshot/reorderへ渡す | 操作規則を変更せずcontent非依存で保持/移動/除去。implicit loadなし。親のI2/I3テストを再利用し、ここで別実装しない |
| D25 | A | 新規text foreground / loaded再利用 / lazy失敗 / backgroundを各1回 | previewの実path/source、split初回のみ、診断pending要求、scroll-to-tab/reset/TOCを原典順で観測。backgroundにもpreview/split/SAVE/診断があり、既存backgroundにはない |
| D26 | A | doc search open/closed、modal open/closed、dirty既存を切替 | 原典のactive source matches refreshはforegroundだけ。背景でquery/results/active_match/scrollを汚さない。global doc-searchとper-document Stateを混同しない |
| D27 | A | samePath再選択 / differentPath / firstfail / background | tab scrollはforeground既存/append成功、document scroll/TOC resetはPath変更だけ。新規load失敗は旧scroll維持。backgroundはscroll/tab active不変 |
| D28 | H+A | image/binary/virtualをfirstとrestへ配置、後にplaceholder選択 | HはUnsupported/Unloaded retainとqueue/SAVEを実検査。Aはreference flag/buffer/pin、preview実結果まで成立して初めて原典成功同等。Unsupportedを合格扱いしない |
| D29 | A | background binary、active text mode=Split/CodeOnly | 新placeholderをactiveにしないまま、原典どおり現在activeがPreviewOnlyになる。binary preview別IOはsource-body lazyloadと別に記録。activeなしならmode変更なし |
| D30 | A | actual app pollでqueue3件、複数描画pass/lease再構築 | 1 app poll=1 pop、pop後必ずrepaint、action後enqueue分は次pollから。window→owner→同registry→projectionが実接続、receiptやheadless呼出しだけで証明しない |
| D31 | A | activeがloaded→Unloaded(load失敗)→loadedへ変わる | stale host表示/空editable fallbackなし。projectionとfocus/leaseの寿命は実KUC契約で回収。unsupported UIを成功表示しない |
| D32 | H+A | 全branchを既存状態付き実FS fixtureで実行 | Hはtempdir実file、real errorとread-back、Rc比較、pending/recent/source bytes。Aは実adapter結果。mock FS/renderer、手書き成功trace、スクリーンショットだけの合格を禁止 |

H の「source-body readゼロ」は storage loader call の静的到達確認と、missing/invalid bytes が backgroundで成功し後の選択で初めてerrorになる実FS回帰を併用する。mtimeだけをread回数の証拠にしない。必要な回数観測は実FS経路の観測結果を用い、mock loader成功を使わない。SAVE順は具体stage結果と手書き中間期待JSONを結び、実装のserialize関数で期待値を作らない。

本書の完了条件は、固定原典と現hostの差が説明され、実装担当が上記境界・順序・失敗・受入を選好質問なしで着手できること。上記D01-D32の実行/実装完了とは厳密に別である。
