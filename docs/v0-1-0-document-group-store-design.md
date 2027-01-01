# 文書タブグループ保存処理: 採用設計

親は2026-10-22に下記v2全文とsource-facts-v2および独立v2-reviewを読了し、非公開hostのI1実装を採用した。設計時点の未実装表記は歴史として保持する。実行検証・本番loader・I2-I6の完了を意味しない。

独立reviewのP3も採用する。数値保持保証はcallerが供給したValue以降に限る。raw JSONの任意精度・重複key・parse情報損失はI6のload adapterでlossless保持または明示拒否を実現するまで未完。今はユーザー設定へ接続しない。非対象値をstore側で変更しない。

原典は4f6a6287c650a38633c7baeb544a92e739c68567。主要根拠はapp/workspace/manage.rs:109-188、app/types.rs:5-20、platform settings/workspace repositoryである。

---

# Document Group Coordinator 限定事前設計 v2

結論: 独立reviewのP1全1件・P2全2件を採用する。初段はcaller所有の完全かつ権威あるsettings/global JSONを受け、許可された3パス以外を全て保持する非公開hostのsnapshot/FS save-only境界とする。schema受付失敗とSAVE途中IO失敗を分離し、group/V2はraw直接typed serdeで検査する。実装許可はなく、全実装stepは未実装である。

## 1. 版・範囲・根拠

- v1の`design.md`、`source-spans.md`、`report.md`は不変保持。本書はv2の正本。v1の曖昧な「既存JSON境界値」「serialize Err到達性未確認」は本書の確定契約に置き換える。
- 指定review `tmp/acceptance/document-group-coordinator-design-review-20261022/review.md` 全97行を読了。採用対応はreport-v2.mdへ記録する。
- 原典はKatanA `4f6a6287c650a38633c7baeb544a92e739c68567` のGit object。key/型/default/保存順は新規`source-facts-v2.md`のF1-F10。操作の既存詳細spanはv1 `source-spans.md`のS1-S15に対応する。
- 書込みは指定artifactdirの新規v2文書だけ。実source/依存/Cargo/compile/重検査/KRR/他thread/cache/Git mutationなし。実FSテストのfixture作成・実行も今回行わない。
- coreは汎用文書編集、非公開hostはapp FS/group store、KUCは汎用UI/inline未確定入力/focus/IME/menu/geometry/drag。KUC stateやwidgetをhostへコピーしない。第二registryも作らない。

## 2. 最小APIとcallerの完全性責務 [P1採用]

### 2.1 完全文書を保持する契約

**caller提供JSON方式を採用する。** callerは、今回の保存先に対応する既存settings文書全体と既存global文書全体を所有し、他writerと競合せず、各入力が完全かつ現在の権威ある文書であることを保証する。storeはその全JSON値を保持し、部分DTOから文書を組み立てない。

初段のcallerは実FSテストfixtureの所有者のみ。全内容を自分で作成した実ファイルを全体readしてsnapshotとし、その全文とValueが一致することを検査して供給する。本番のapp adapter/load/migrationは未実装であり、ユーザーの既存設定への接続は禁止する。存在しない設定の初期化も初段範囲外。

`Value`のobject検査やフィールド列挙だけでは完全性・鮮度・権威性は判定できない。構造検証はstore側、完全性と出所・排他所有はcaller側の別責務である。callerの申告を自動証明と呼ばない。不正な完全性申告は契約違反であり、部分文書と完全文書が同じshapeならstoreだけでは区別不能。この限界を隠す`complete=true`だけの成功判定にしない。

提案signature(未実装・非公開host限定):

```rust
struct PersistentDocument { raw_path: PathBuf, pinned: bool }
struct RegistryPersistentSnapshot {
    documents: Vec<PersistentDocument>,
    raw_active_index: Option<usize>,
}
impl TextDocumentRegistry {
    pub(crate) fn persistent_snapshot(&self) -> RegistryPersistentSnapshot;
}
impl CallerOwnedDocuments {
    // 完全性はcallerの事前条件、戻り値が検査するのは本書の構造契約のみ。
    fn try_from_complete_documents(
        settings: serde_json::Value,
        global: serde_json::Value,
    ) -> Result<Self, DocumentAdmissionError>;
}
impl AppGroupStore {
    fn save_workspace_attempt(
        &self,
        snapshot: &RegistryPersistentSnapshot,
        groups: &TextTabGroups,
        documents: &mut CallerOwnedDocuments,
        workspace: &WorkspaceSaveInput,
        settings_save_error: &mut Option<String>,
    ) -> WorkspaceSaveReport;
}
```

型は全て新規提案であり、既存公開KUC APIではない。`CallerOwnedDocuments`は全体Valueをprivateに保持し、呼出し後にcallerが更新済み文書全体を回収できる。SAVEはregistry可変参照/callbackを受け取らない。snapshotは元列/raw Path/pin/raw activeのみで、本文/Rc/history/KUC状態を含めない。group値は現`TextTabGroups`を借用する。

### 2.2 更新許可パスを閉じる

| 文書 | 書換え可能パス | それ以外 |
| --- | --- | --- |
| settings | `/workspace/open_tabs`、`/workspace/active_tab_idx` | workspaceの他全key、workspace外の全key、未知のobject/array/nullを含む全値・構造を保持 |
| global | 登録root文字列がopen_workspace_tabsに一致する場合のみ`/active_workspace` | persisted/histories/open_workspace_tabs、未知深層を含む全値・構造を保持。不一致なら文書全体不変 |

workspace object自体の置換、部分structをserializeして全fileを上書き、既知fieldだけの再構築、unknownを捨てるtyped AppSettings往復、unknownを`extra`へ移動する処理は禁止。正常保存は全JSON値をpretty serializeするためbytes/key順/空白は変わり得るが、許可パス以外のJSON値は厳密一致する。数値を丸めたり、配列をsort/dedupしたり、nullを欠落へ変換しない。空object/空array/非対象keyの存在自体も保持する。

原典AppSettings/GlobalWorkspaceStateのtyped deserializeはunknown keyを保持するfield/flattenがなく、unknownが落ち得る。原典WorkspaceSettingsの`enable_drawio_mount`にはskip_serializingもある。v2の**任意unknown・非対象leaf保持はデータ消失を防ぐhost設定boundaryの明示的拡張**であり、原典の全settings serializeと完全同一とは称さない。同keyが入力にあればenable_drawio_mountも非対象として保持する。更新する3パスの意味・保存順・IO失敗継続は原典から維持する。group/V2 wireはこの拡張の対象ではない。

### 2.3 構造受付とdefaultの区別

原典serdeの欠落/default規則はsource-facts-v2.mdの表に固定した。初段はdefault補完adapterを作らないため、次の**明示keyを持つ形式だけ**を受け付ける限定境界とする。

- settings rootはobject、workspaceは存在するobject、open_tabsは存在するarray<string>、active_tab_idxは存在しnullまたは当該targetのusize範囲内非負整数。
- global rootはobject、persisted/histories/open_workspace_tabsはそれぞれ存在するarray<string>、active_workspaceは存在しstringまたはnull。
- 既知の受付パスでobject/array/element/nullability/usize範囲が不正なら`DocumentAdmissionError::InvalidShape`。欠落なら`MissingExplicitField`。この検査は完全AppSettings schema validatorではなく、保存境界が読む/書く部分のvalidatorである。その他のleafはopaqueに保持し、schema認定しない。
- 原典でworkspace欠落やglobal field欠落がdefaultで読めても、初段では明示形式外として拒否する。原典JSONが不正だとは言わない。sparse/defaulted入力を本番で展開するadapterは後続DoD。default値を勝手にmaterializeしてSAVE成功へ進まない。
- partial DTO/不明出所の入力はcaller事前条件を満たさないので渡してはならない。初段fixtureは全文read-backで出所を検査する。明示keyを欠くpartial入力は上記errorとなる。明示keyだけ揃えたpartial値の完全性は型検査で検出できないため、caller検査で供給を禁止する。
- ValueはJSONの重複key履歴を保持しない。settings/globalの受付はcaller所有の一意keyのJSON意味値を前提にする。raw既存設定のparse失敗/曖昧な重複key/未知schemaの解決は後続adapter課題であり、失敗したloadを空/default JSONに変えて保存する経路は禁止する。

`try_from_complete_documents`の失敗は**SAVE開始前**の受付失敗で、IOゼロ、stage attemptゼロ、input/既存files/registry/settings_save_error不変。settingsとglobalの受付は両方ここで済ませる。有効なdocumentsを受けるSAVEの途中にglobal schema検査を挿入しない。no workspace/tempでも受付前提は同じで、受理済みSAVEでは必ずsettings先行になる。この受付制約を原典SAVEの途中failureと混ぜない。

## 3. SAVEのliteral順序と非中断

| 順 | 実処理 | 結果と継続 |
| --- | --- | --- |
| 1 | snapshotの元列path.display文字列からcase-sensitive `Katana://` prefixだけを除いてopen_tabs。raw active indexをそのまま取得 | exists/canonicalize/pin sort/index補正なし |
| 2 | caller settings全体の許可2leafだけ更新 → pretty serialize → settings親mkdir → settings実write | 成功時settings_save_error clear。serialize/IO失敗はsettings_save_error保持/更新と同段error記録・error/warn。後段成功でerrorを消さない。メモリ更新を戻さず次へ |
| 3 | workspace rootなし / temporary(rootのPath membership由来の事実)ならreturn | settings試行済み。global/V2はメモリ・bytes・存在状態すべて不変。unlinkなし |
| 4 | root.displayがglobal.open_workspace_tabsに一致する時だけactive_workspace更新 → 必要ならglobal親mkdir → 全globalをpretty serialize → 実write | 不一致なら文書/write不変。失敗warnと段階error、メモリ更新非rollback、次へ |
| 5 | root.to_string_lossyからFNV key、expandedをdisplay StringのHashSetへ | offset14695981039346656037、prime1099511628211、u64 wrapping、末尾slash/backslash1文字だけ除去、zero padなし小文字hex |
| 6 | typed V2(version=2、元列順filtered tabs(path,pin)、unfiltered active_path、expanded集合、groups全件)をcompact serialize | 通常有効な固定wireからResult Errは非到達。防御Err branchはwarn、V2Writeなし(節6) |
| 7 | settings親/workspaces/{key}.jsonの親mkdir → 実write | IO失敗はwarn/段階errorのみ、先行settings/globalやmodelを戻さずreturn |

V2保存先はglobal保存先の親ではない。設定既定config discovery、load/migration、atomic write/backup/fsync/transaction/retryは初段に足さない。原典Json repositoriesはmkdir+fs::write。本文storage/atomic.rsは流用しない。

reportは少なくともSettingsSerialize/SettingsPrepareDir/SettingsWrite、WorkspaceDecision、GlobalPrepareDir/GlobalSerialize/GlobalWriteまたはskip、V2Serialize/V2PrepareDir/V2Writeを区別する。settingsはserialize後にmkdir、globalは必要なmkdir後にserializeというrepository内順序も維持する。受理前エラーは別型、SAVE中errorはreport内に蓄積し、その保存先の残り段だけをskipして次の保存先へ進む。`?`でSAVE全体を止めない。実処理開始/結果の観測を記録し、架空traceやmtimeだけで順序成立としない。

## 4. fixture全文と保持oracle

以下は**将来の実FS回帰で作る全ファイル内容**であり、今回実FS fixtureを作成・実行した証拠ではない。実app全settings schemaの移植fixtureではなく、callerが所有するこのtest文書全体を表す。省略記号・部分DTOを含めない。theme/editor/future等の非対象schemaをsource AppSettingsと同一とは認定しない。

### 4.1 Settings before 全文

```json
{
  "version": "fixture-owned",
  "workspace": {
    "last_workspace": "/keep",
    "open_tabs": ["old"],
    "active_tab_idx": 0,
    "ignored_directories": ["keep"],
    "max_depth": 7,
    "visible_extensions": ["md"],
    "extensionless_excludes": ["keep"],
    "restore_session": true,
    "open_workspace_in_tabs": false,
    "enable_drawio_mount": false,
    "future_workspace": {"nested": [null, {"s": "keep", "n": 17}], "empty": {}}
  },
  "theme": {"future_theme": {"palette": ["keep", null]}},
  "editor": {"future_editor": [false, [], {"keep": null}]},
  "extra": [{"key": "keep", "value": "unchanged"}],
  "future_root": {"arr": [1, null, {"deep": [true, "keep"]}]}
}
```

### 4.2 Global before 全文

```json
{
  "persisted": ["/keep", "a", "a"],
  "histories": ["/old", "/keep"],
  "open_workspace_tabs": ["a", "/keep"],
  "active_workspace": "/keep",
  "future_global": {"nested": [null, {"history": [false, "keep"]}], "empty": []}
}
```

### 4.3 Settings after 全文

snapshot元列は`[A(false), Katana://Guide(true), B(true)]`、raw activeはSome(1)、rootは`a`。afterの手書き期待値は次の全文。実装のpatch関数で期待値を生成しない。

```json
{
  "version": "fixture-owned",
  "workspace": {
    "last_workspace": "/keep",
    "open_tabs": ["A", "B"],
    "active_tab_idx": 1,
    "ignored_directories": ["keep"],
    "max_depth": 7,
    "visible_extensions": ["md"],
    "extensionless_excludes": ["keep"],
    "restore_session": true,
    "open_workspace_in_tabs": false,
    "enable_drawio_mount": false,
    "future_workspace": {"nested": [null, {"s": "keep", "n": 17}], "empty": {}}
  },
  "theme": {"future_theme": {"palette": ["keep", null]}},
  "editor": {"future_editor": [false, [], {"keep": null}]},
  "extra": [{"key": "keep", "value": "unchanged"}],
  "future_root": {"arr": [1, null, {"deep": [true, "keep"]}]}
}
```

### 4.4 Global after 全文

```json
{
  "persisted": ["/keep", "a", "a"],
  "histories": ["/old", "/keep"],
  "open_workspace_tabs": ["a", "/keep"],
  "active_workspace": "a",
  "future_global": {"nested": [null, {"history": [false, "keep"]}], "empty": []}
}
```

### 4.5 全leaf oracleと実FSを結ぶ

1. 実tempdir内のsettings/globalへbefore全文を書き、callerが全ファイルbytesをreadしてparseする。既存FS全文Value == caller before Value == 手書きbefore期待値を検査する。以後writerはfixture callerのみ。テストが検査する出所保証を、Valueの完全性判定機能とは呼ばない。
2. beforeを独立に保持してdocumentsへ所有権を渡す。受付成功は型/shapeだけの判定。snapshot生成とSAVEは本文を編集せず、registry/KUCのmutable callbackを持たない。
3. SAVE後、実FSを全体read-back。成功fileのValue == 手書きafter全文 == callerが回収するafter全文。before/afterの許可3パス以外を、path/key存在/全object/配列順・重複/null/空containerを含め構造的に完全一致比較する。許可パスをマスクした全文比較と上記手書き期待の両方を使う。
4. IO失敗段ではメモリだけがafterへ更新され得る。非対象leafは必ずbeforeと一致。失敗write先のbytes保持は原典fs::writeにatomic保証がないので一般保証にせず、directory衝突のfixtureではdirectoryが残ることを検査する。先行成功fileは実read-backし後段も実IOを行う。
5. no workspace/tempではglobal全Valueとglobal/V2のsentinel bytes・存在状態がbeforeと完全一致。global登録不一致ではglobalも同様に完全不変、V2だけは保存する。対象file未存在のskip例も存在しないままであることを確認する。
6. partial入力oracle: caller全read snapshotからtheme/editor/future_rootを落とした候補は既存FS全文と不一致となり供給を拒否する。例えば`{"workspace":{"open_tabs":[],"active_tab_idx":null}}`は受付shapeを満たしても、このfixtureの完全文書ではないためcaller側で拒否する。workspace/対象leafを欠くsettingsやpersisted/historiesを欠くglobal2field partialは受付の明示key不足でもErr。後者のErrをもって全てのpartialを検出可能とはしない。

## 5. group/V2 raw typed serde [P2採用]

settings/globalの保持用Value経路と、group/V2のstrict deserialize経路を混ぜない。groupは現host `TextTabGroup`のderive Serialize/custom Deserializeをそのまま再利用する。新V2は原典と同じfield順/型/default属性で、groupsをVec<TextTabGroup>にする。新V2型は未作成・未compile。製品load入口を初段へ追加しない。

全回帰入力は`serde_json::from_str::<TextTabGroup>(raw)`および`from_str::<WorkspaceTabSessionV2>(raw)`へ直接渡す。Value/Map/from_valueを挟んでduplicate keyを消さない。groupのduplicate **id値/メンバー値**は許可、同じobject内の既知**key重複**はErrという別契約である。

単体の各raw Gを文字列のまま次のwrapperのGへ埋め、V2.groupsネストでも同じ結果を期待する。Gのparse→reserializeは行わない。

```text
{"version":2,"tabs":[],"active_path":null,"expanded_directories":[],"groups":[G]}
```

| raw G (全文) | 単体 / V2.groups期待 |
| --- | --- |
| `{"id":"i","name":"n","members":[]}` | color_hex="#4A90D9", collapsed=false |
| `{"id":"i","name":"n","members":[],"color_hex":null,"color":null}` | 同上 |
| `{"id":"i","name":"n","members":[],"color_hex":"arbitrary","color":"Red"}` | color_hex="#D94A4A"。既知legacy優先 |
| `{"id":"i","name":"n","members":[],"color_hex":"arbitrary","color":"red"}` | color_hex="arbitrary"。case/空白正規化なし |
| `{"id":"i","name":"n","members":[],"collapsed":null}` | Err |
| `{"id":"i","name":"n","members":[],"color_hex":123,"color":"Red"}` | Err。正当legacyで不正hex型を隠さない |
| `{"id":"i","name":"n","members":[],"color":123,"color_hex":"valid"}` | Err。逆方向も同じ |
| `{"id":"i","id":"i","name":"n","members":[]}` | 同値既知key重複Err |
| `{"id":"i","name":"n","members":[],"color_hex":null,"color_hex":null}` | null同値重複もErr |
| `{"id":"i","name":"n","members":[],"unknown":{"deep":[null,1]},"unknown":false}` | 受理、unknownは無視し再serializeに出さない |
| `{"name":"n","members":[]}` | required id欠落Err |
| `{"id":"i","members":[]}` | required name欠落Err |
| `{"id":"i","name":"n"}` | required members欠落Err |
| `{"id":"i","name":"n","members":[null]}` | Err |

追加の全known key重複oracleはid/name/members/collapsed/color_hex/colorの各keyを同値で2回入れたraw object。color_hex/colorはnull重複も検査。id/nameのnull/数値/bool、membersのnull/文字列/object/[1]、collapsedの"false"/0、colorのarray/hexのobjectも単体とV2.groupsでErr。これらは現wire_errorsの全literalをrawのまま再利用できる。

旧色oracleはBlue→#4A90D9、Red→#D94A4A、Green→#4AD97A、Yellow→#D9A04A、Purple→#9B59B6、Gold→#F1C40F、Teal→#1ABC9C、Grey/Gray→#95A5A6を各々hex欠落/null/任意値で比較する。unknown/空/blue/前後空白はhex優先、hexも欠落/nullならdefault。単体とV2.groupsで同じ結果とする。

Serialize単体はraw全文`{"id":"g","name":"","color_hex":"not-a-color","collapsed":false,"members":["b","a","b"]}`へ完全一致。roundtripだけでなく5key順/旧color非出力も別assertする。V2全体はtyped Deserializeの別oracleを持つ:

| raw V2 (全文) | 期待 |
| --- | --- |
| `{"version":2,"tabs":[]}` | active_path=None、expanded/groupsは空(default) |
| `{"version":2,"tabs":[],"active_path":null,"groups":[],"expanded_directories":["x","x"]}` | active=None、expanded集合={x} |
| `{"version":2,"version":2,"tabs":[]}` | 既知key重複Err。他の全既知keyでも同じ |
| `{"version":2,"tabs":[],"groups":null}` | Err |
| `{"version":2,"tabs":[],"expanded_directories":null}` | Err |
| `{"version":2,"tabs":[],"active_path":1}` | Err |
| `{"version":2,"tabs":[{"path":"A"}]}` | pinned必須欠落Err |
| `{"version":2,"tabs":[{"path":"A","pinned":false,"pinned":false}]}` | tab既知key重複Err |
| `{"version":2,"tabs":[],"future":{"nested":[null]}}` | 受理、unknown無視。旧V2 unknown保持は要求しない |

versionはu32のsource型で、saveは常に2を出力する。deserialize型単独へ原典にないversion==2判定を足さない。負数/非整数/範囲外version、誤型tabs/path/pin、expanded/groups内誤型もErr。HashSetは集合比較、Vecは元順・重複比較。

## 6. fixed wireのSerialize Result Err [P2採用]

今回の固定V2 wireはu32/String/bool/Option/Vec/HashSet<String>とderive SerializeのTextTabGroupだけで、custom失敗Serializeや非string map keyを含まない。**このwireをserde_json::to_stringで保存する限り、通常の有効入力から返却Result Errへ到達する経路はない。** OOM/panicはこのErrとは別。任意serializer一般の不可能証明ではなく、wire/serializer変更時は再評価する。

原典の防御分岐`Err => warn`は維持し、V2Writeを試行しないことを静的確認する。今回確認できたのは固定原典manage.rs:176-187と型/registry実装の静的事実のみ。将来host実装の防御branch静的確認は未実施、Err分岐実行/coverage測定済みでもない。実FS IO error試験とSerializeErrorはreport stageを分ける。fake Serializer、意図的Err型、商用コードへのfailure injection、coverage除外/迂回で到達実績を作らない。非到達入力探索を未完DoDとして延々と残さない。

## 7. 操作順序の継承と最小step

以下のSAVEは節3。未知idやmodel no-opでも外側SAVEを省略しない。EMPTYとopen集合によるCLEANUPを混同しない。v1詳細span対応は維持する。

| operation | literal順序 |
| --- | --- |
| create | clock group_timestamp_microsを1回取得しgroup_{i64} → 全lossy member除去 → Path同値FIRSTだけunpin → EMPTY全group → 新group末尾追加(collapsed=false) → KUC inline開始要求 → SAVE → 非空to_openだけopen_multiple |
| add | 全lossy member除去 → FIRST Path同値unpin → FIRST非demo targetへ追加 → found時だけtarget以外EMPTY → SAVE → 非空to_openだけopen_multiple。unknown/demoも先行処理/SAVE/openを続ける |
| rename/recolor | FIRST id一致のname/color_hexをそのまま置換 → SAVE。cleanup/pin/recent変更なし |
| ungroup | 全id一致group削除 → SAVE。文書を閉じず他group cleanupなし |
| remove | 全lossy一致member除去 → 全EMPTY → SAVE。pin/recent不変 |
| collapse | FIRST groupをtoggle → true化時だけraw active.unwrap_or(0)がmemberなら最初のgroup外へ(active外なしNone) → SAVE |
| close | FIRST members取得 → 非空時だけ旧active保存 → 元文書列順に該当をrecent(path,pin)へ(満杯ならfront pop→back push、max10)、他をkeep → keep代入/旧activeのFIRSTか末尾/空None → 全id一致group除去 → SAVE。pinned/dirtyも閉じ、本文save/他group cleanupなし |
| reorder document | 有効differentまたはsame model処理 → checksum-skip相当 → CLEANUP → SAVE。Ok demo skip/無効differentでも後段あり。現host InvalidSamePosition Errは後段ゼロで、固定source panicとは異なる |

reorderは三値group意図None不変/Some(None)除去/Some(Some(id))除去後非virtual・非pinned・非demo FIRST target追加、insertのto>from補正、stable pin sort、active旧Path FIRST復元を維持。pin値は変更しない。group自体の順序変更は別で未確認。

現prepareのto_open抽出はsave前で、固定原典はsave後。prepare→open dispatchまでopen集合不変、SAVE非再入という既採用条件下だけ同値とする。open_multipleは先頭select(first,true)→残り元順pending queue。全件同期activateへ置換せず、失敗/非text対応は未完とする。

| 実装単位 | 最小範囲 / 現状態 |
| --- | --- |
| [ ] I1 snapshot + FS save-only | private registry snapshot、caller完全文書の受付/保持、concrete実FS、typed V2、節4-6/8の回帰。KUC/inline/clock不要。本v2で仕様を固定、実装・実FS実行は未実施 |
| [ ] I2 lifecycle + SAVE | rename/recolor/ungroup/remove/collapse/close、unknown/空/no-op時もSAVE。I1後の別step |
| [ ] I3 reorder + SAVE | checksum-skip対応→cleanup→save、Ok skip/Err区別。checksum対応先未確認 |
| [ ] I4 add + SAVE + open | 実dispatch/pending queue/失敗処理のhost接続は未完 |
| [ ] I5 create + KUC inline | clock実取得・inline開始公開契約・失敗/cancel/配送順が未確認。勝手なfallback/rollback/無処理successなし |
| [ ] I6 実app完全設定接続/KUC UI | settings全schema adapter/load/migration/排他所有、registry所有点、公開意味的配送、inline/focus寿命、actual UI/全OS受入は未完 |

I1の受付は未来のcaller/admission APIだけを想定し、公開KUC APIを発明しない。Issue #101のparent reviewにあるpublic lease/port/collapsed(bool)の存在と、操作target/確定値/inlineの公開終端未確認を区別したままにする。FS初段の合格をI2-I6完了に使わない。

## 8. I1の実FS回帰DoD (すべて未実施)

| ID | literal受入条件 |
| --- | --- |
| T1 | 節4の既存FS全文→caller before→メモリafter/成功FS全文を手書き値で比較。許可3パス以外の全leaf・key存在・構造を保持。非対象valueの保持をAppSettings typed往復で壊さない |
| T2 | settings root=null/workspace=null/open_tabs=[1]/active_tab_idx=-1,"1",1.5/usize範囲外、global.histories=null/open_workspace_tabs=[null]/active_workspace=1は受付Err、IOゼロ、全入力/files/error slot不変。明示key欠落もErr。ただし原典default許容とは区別 |
| T3 | 不明出所partialはcallerが供給拒否。既存FSとの差を全文で検出。明示keyが揃ったpartialをValueだけで検出したと主張しない |
| T4 | settings pathを実directoryにし実write失敗。global/V2は実write/read-back成功、settings errorは後段成功でも保持。衝突directoryをfixture所有者が除いて再試行し、今度のsettings成功でerrorがclearする2回連続試験 |
| T5 | global pathを実directoryにしsettings成功→global失敗→V2実成功。globalメモリactive="a"維持、非対象leaf不変。V2 path実directory失敗では先行settings/globalをread-back、戻さない |
| T6 | 作成対象親要素を実通常fileにしmkdir失敗を実回収。対象段階IO errorと非中断を確認。settings/global/V2いずれもpermissionsだけやFSfake/mockで代用しない |
| T7 | no workspace/tempのglobal/V2、global不一致のglobalはsentinel bytes/存在状態/メモリ全値不変。存在しないskip先は未作成。settingsは常に先行試行 |
| T8 | raw active Some(1)でfiltered[A,B]なのにindex=1、V2 active=Katana://Guide。Some(99)はsettings99/V2null、Noneは両null。`katana://`と`Katana:/`はvirtual filterしない。Path同値重複位置もraw保持 |
| T9 | group空/demo/未open/重複id/memberの全5field/元順をV2へ。節5の単体とV2 raw direct typed全oracleを回収。unknown保持はsettings/globalだけで、group/V2ではignore |
| T10 | FNV literal: 空="cbf29ce484222325"、a/a末尾slash1個/backslash1個="af63dc4c8601ec8c"、a//="89bf907b54518f9"、a末尾backslash2個="89c2607b5456570"。別file到達先も実確認。dot/parent/Unicodeをnormalizeしない |
| T11 | 実stage記録と実file read-backで節3順序を結合検証。FS IO結果とV2Serialize防御branch静的確認を別記録。後者を実行/測定成功にしない |
| T12 | 本文bytes/dirty/history/selection/saved revision/pending save/projection revision/recent queue/Rc同一性を前後保持。SAVEはregistry/KUC可変callbackなし |

## 9. 次の独立reviewへ渡す判断点

- 本書とsource-facts-v2.md/report-v2.mdを対象に、P1/P2の仕様補記を独立reviewする。ここまでを実装開始許可としない。
- 実app全settings schema/adapter/load/migration、sparse入力対応、実ユーザー設定への接続/競合制御、実UI、KUC/inline/clock、後続operation、全OSの完了は未主張。
- v2では原典unknown脱落とhost保持拡張を区別し、Serialize Result Err非到達を固定した。型成立/実FS回帰/coverageは未compile・未実行のまま明示する。
