# 文書タブグループ Reorder 設計 第1版

## 実装後の検証状態 (2026-10-22)

以下の設計本文は実装前の判断記録として保持する。現在は非公開hostの
`text_document_registry/groups/reorder.rs`へモデルを実装し、17件の回帰定義を追加した。
独立レビューで検出した明示import不足は修正済みで、再レビューはP0-P3なし。
formatter/diff検査は通過したが、追加分のRust実行・正式AST・strict Clippyは未完了。
直近の全host実行は追加前の393件中391成功・2件失敗で、失敗fixtureは修正後の再検証待ち。
出力先消失と観測不成功で中断した後続枠を、この17件の成功として扱わない。
checksum計測・cleanup・workspace SAVE・KUC入力との結合も別の未完作業である。
部分モデルの実装を、タブグループ全機能・全OS・v0.1.0公開の達成とは報告しない。

## 結論と範囲

設計のみ。モデル指定は **GPT-6.1 Sol / High**。独立reviewへ渡す第1版であり、
実装承認・型検査・runtime・UI・全OS・リリース成功を主張しない。
KLE branchは`release/v0.1.0`、読取時HEADは`075efd8a47fd789f5a4cd2e7bdf225f2afae28fc`。
KatanAは固定`4f6a6287c650a38633c7baeb544a92e739c68567`のGit blobだけを読む。

| 所有者 | 責務 | 禁止する持込み |
| --- | --- | --- |
| KUC | tab表示、drag lifecycle、ghost、座標、drop points、hit test、可視slot解決 | KatanAのaction型・FS運用 |
| KLE core | UI非依存の編集・履歴 | app文書一覧、group、reorder、pin、workspace保存 |
| 非公開Storybook host | registry、group、reorderの状態遷移、opaque値の意味binding、外側保存調整 | UI/helper・計測・描画のコピー、編集engineの再実装 |
| adapter / launcher | 既存opaque接続 / 起動と証跡 | 別の文書store、独自drag resolver |

既存`tools/kle-storybook-host/Cargo.toml:1-9`は`publish=false`。
registry childのgroupsへ後日モデルを追加する想定だが、今回はコードを一切変更しない。
groups preparationは別agentが編集中であり、読取snapshotを前提にするだけで編集しない。
KRR優先を維持し、他thread連絡・停止、Cargo、重い検査、cache整理は実施しない。

## Source Spans

以下のS番号を各節の根拠とする。全KatanA pathの接頭辞は`crates/katana-ui/src/`。
行番号はcheckoutの現在値でなく上記固定commitの1-based行番号である。
保存済みblob識別子と読取時host hashはacceptanceの`source-evidence.md`に記録する。

| ID | 固定source pathとspan | 確定したこと |
| --- | --- | --- |
| S1 | `app/action/process_reorder.rs:6-20` | 分岐、同位置範囲外panic、計測→cleanup→save |
| S2 | `app/action/process_reorder.rs:23-71` | 別位置、demo早期復帰、三値group、挿入補正、stable pin sort、active Path再選択 |
| S3 | `app/action/process_reorder.rs:74-110` | 同位置はdemo特例なし、三値group、sort、active |
| S4 | `views/top_bar/tab_bar/drag.rs:14-45` | 可視slot→物理index、左右隣接memberのFIRST group |
| S5 | `views/top_bar/tab_bar/drag.rs:48-106` | virtualはungroup、隣接移動の抑制、必要時だけ同位置action |
| S6 | `views/top_bar/tab_bar/tab_item/drag.rs:7-43`、`views/top_bar/tab_drag.rs:6-51` | index付きghost memory、drag stoppedの入力 |
| S7 | `views/top_bar/tab_bar/items.rs:19-67` | pinned→group順→ungrouped、各docは物理列順、重複表示可能 |
| S8 | `views/top_bar/tab_bar/tab_item/mod.rs:37-44,90-94,155-162` | collapsedは非表示、demoはclickのみ、他はdrag可 |
| S9 | `views/top_bar/tab_bar/strip_renderer.rs:39-64`、`views/top_bar/tab_bar/mod.rs:95-110` | 同snapshotの有効idxからrect/source、drag解決後closeが優先 |
| S10 | `views/top_bar/logic.rs:7-39,43-59` | drop points、距離同値は先勝ち、旧helperのNone group |
| S11 | `state/document.rs:118-133,159-183` | active get、lossy cleanup、id demo、大小文字を補正しないprefix判定 |
| S12 | `app/workspace/manage.rs:109-188`、`app/workspace/mod.rs:116-118` | settings先行、virtualを除く保存tab、raw active index、V2 groups保存 |
| S13 | `preview_pane/diagram_cache/store.rs:122-124` | 計測hookはchecksum再計算でなくmetric発行 |
| S14 | `app_action_types.rs:118-122`、`app/action/dispatch_secondary.rs:35-39` | `Option<Option<String>>`をそのままhandlerへ渡す |

hostの読取対象は以下。並行変更され得るため実装開始時には再読込が必要である。

| ID | KLE live source span | 接続上の意味 |
| --- | --- | --- |
| H1 | `tools/kle-storybook-host/src/text_document_registry.rs:35-58,69-92` | private Record/raw Path、raw active、active_path/get、通常loadはPath同値を再利用 |
| H2 | `tools/kle-storybook-host/src/text_document_registry/groups/mod.rs:11-44` | 独立groups値、5field、順序付きmembers、demo id |
| H3 | `tools/kle-storybook-host/src/text_document_registry/groups/cleanup.rs:6-18` | lossy open集合によるcleanupが既存 |
| H4 | `tools/kle-storybook-host/src/text_document_registry/pin.rs:17-28` | sort helperは呼出し時点のactive_pathを捕捉する |
| H5 | `tools/kle-storybook-host/src/text_document_registry/groups/preparation.rs:6-49,60-69` | create/addのFIRST unpinはsortしない。非整列pin列を排除できない |
| H6 | `tools/kle-storybook-host/src/projection.rs:119-157`、`effects.rs:20-51` | 現行text leaseのrevision/projection検査。reorder targetの実装証明ではない |

## UI Admission と正規 Domain

固定sourceのdocument tab経路はS6→S8/S9→S4/S5→S14→S1。
旧`TopBarOps::resolve_drag_drop`は固定`katana-ui/src`の参照検索では定義とtestだけであり、
実document resolverをこの旧helperへ置き換えない。hostへどちらのUI helperもコピーしない。

新鮮で自己整合した同一snapshotでは、sourceは実際に表示したdocの`from < len`。
可視rectの各indexも`< len`、drop slotは`0..=rect_count`である。
末尾以外の`to`はその可視rectの物理index、末尾だけ`len`。
従って正規domainは`from < len && to <= len`であり、`from==to>=len`は含まれない。
これはsource上の導出であって、遅延入力まで安全というruntime主張ではない。

| 条件 | 固定UIでの入力/結果 | host境界 |
| --- | --- | --- |
| 空rect列 | drop pointなし、actionなし | handler・cleanup・saveを呼ばない |
| collapsed groupの非pin member | TabItemがNone、rect/sourceなし | hidden tabを勝手にdrop slotへ戻さない |
| demo raw prefix | clickのみ、通常drag開始不可 | direct modelのdemo分岐とは別 |
| pinned source | drag可 | pin固定フラグは変更せずsortする |
| virtual非demo source | drag可、group入力を`Some(None)`へ強制 | UI意図の変換。直接modelの`None`とは区別 |
| `src != to && src+1 != to` | 別位置action | `to`は削除前の挿入slot |
| `to==src`又は`to==src+1`、新groupに未所属 | `from=to=src`のaction | 同位置でもgroup/sortを実行 |
| 同じ条件、ungroup意図でいずれかに所属 | 同位置action | 全groupから除去 |
| 同group所属済み/既ungrouped/外側None | actionなし | direct APIの同位置処理と同一視しない |
| 左右両docが複数groupを共有 | group列でFIRSTを選ぶ | demo groupもresolverでは除外されない |
| 先頭/末尾、又は左右共通groupなし | `Some(None)` | 中間にheaderが見えても別の推測をしない |

S7の表示順と物理順は異なる。例: docs=`[A,B,C,D]`、唯一のgroup members=`[D,B]`なら
可視doc indexは`[1,3,0,2]`、可視slot`[0,1,2,3,4]`の物理toは`[1,3,0,2,4]`。
members列順を表示順として使わない。group跨ぎの重複memberは同docの複数可視出現を許す。
collapsed groupはheaderが残ってもmember rectを作らない。
座標の数値計測、ghost補正、最短距離・同距離判定はKUC側の責務である。

### Opaque Target の Stale 判定

以下は新規接続に必要な契約であり、現行APIに既にあるとは主張しない。
KUCが発行/消費するopaque targetをhost側の意味bindingへ結び、受理前に一括検査する。

| 対象 | 必須binding / 拒否条件 |
| --- | --- |
| scope | host instance、workspace/root session、不一致は拒否 |
| snapshot | projection/activation epochとregistry/group topology世代。不一致・旧projectionは拒否 |
| source | 同一Recordインスタンスのslot。close→同Path再open、duplicate Path別Recordを拒否 |
| destination | 発行snapshotの挿入slotと可視出現、末尾ならそのsnapshotのlen。現在indexへ黙って再解釈しない |
| group | 発行時のgroup列・member・pin・collapsed状態に対応するopaque binding。削除/同ID再作成も失効 |
| consumption | 同batch二重適用、旧lease再利用、未知token、偽造indexを拒否 |

raw index、lossy Path文字列、group id単独をtokenの同一性にしない。
lenが同じでもopen/close/reorder/pin/unpin/group変更/renameでbindingに影響すれば失効させる。
active変更もactivation/projection epochに反映する。本文revisionだけではtopology staleを検出できない。
新projectionのたびに旧leaseを失効する保守的方式は可だが、実dragの継続を保証するAPIとの
結合は未確認であり、hostがghostや座標から復元して埋めない。
最終検査からmodel+cleanupまで再入・別mutationを許さない。
拒否時はregistry/group/queue不変、cleanup/save/計測を行わず、型付き拒否を返す。
fresh targetに対するunknown group idのdirect model動作をstale拒否へ置き換えない。

## 非公開 Model API の提案

提案signatureは`TextTabGroups::reorder_document(&mut self, registry: &mut TextDocumentRegistry,
from: usize, to: usize, new_group_id: Option<Option<String>>)
-> Result<TextReorderOutcome, TextReorderError>`。
これはUI/FSを持たないin-memory modelであり、数学的な不変値関数という意味ではない。
enum名は提案。外側None/Some(None)/Some(Some(id))をflattenしない。
registryの一般公開mutable records/active setterを増やさず、childから既存private stateを操作する。

**このAPIはS2/S3の状態遷移まで。cleanup・計測・saveは外側coordinatorに残す。**
既存cleanupを一度だけ呼ぶ順序を次節で固定する。単体APIだけの完了をhandler全体の完了にしない。

| len/from/to | 原典handler | model提案 | 外側tail |
| --- | --- | --- | --- |
| `4/1/4` | 別位置処理 | `Ok(MoveProcessed)` | 計測→cleanup→save |
| `4/1/1` | 同位置処理 | `Ok(SamePositionProcessed)` | 同上 |
| `4/1/2` | 別位置処理、同じslotへ再挿入 | `Ok(MoveProcessed)` | 同上。UIは通常抑制 |
| `4/4/0`、`4/0/5`、`0/0/1` | 両分岐をskip | `Ok(InvalidDifferentPositionSkipped)`、全model状態不変 | 同上。cleanupでgroupが変わり得る |
| `4/4/4`、`0/0/0`、`4/MAX/MAX` | S3でindex panic、tail未到達 | `Err(InvalidSamePosition { from, to, len })`、全状態不変 | 実行しない |
| 有効fromのdemo、別位置 | remove→元位置insert→早期return | `Ok(DemoMoveSkipped)` | 実行する |

同位置範囲外の型付きerrorは、**正規UI domain外の意図的な安全境界差異**である。
panicをコピーしない一方、「guardを足して全入力で完全互換」とも呼ばない。
別位置範囲外を一律error/no-tailへ変えない。MAXで`from+1`をmodelが計算する必要もない。
opaque admissionで先に拒否した入力には、このraw direct API表を適用しない。

### 確定した処理順

別位置有効入力は、移動前active Pathをclone→Recordをremove→demoなら復元してreturn。
非demoはgroup処理→`actual_to = to > from ? to-1 : to`へinsert→stable pin sort→active再検索。
同位置有効入力は、移動前active Path/pin/raw Pathを取得→group処理→同じstable sort→再検索。
同位置のdemoもこの経路を通り、別位置demoのようにはreturnしない。[S2/S3]

`sort_by_key(|record| !record.is_pinned)`はpin=trueを先にする**stable** sort。
pinフラグ自体は変えない。group members順をsortしない。
H4の`sort_and_preserve_active()`を移動後にそのまま呼ぶと、旧raw active indexが別Recordを指す。
移動前Path捕捉と移動後FIRST再検索をreorder自身が保証する。既存pin APIの挙動は変更しない。
activeがNone/無効ならPathは得られず、sort後もraw active値をそのまま残す。
有効PathがあればPath equalityのFIRSTを選ぶ。同Path別Rcの元activeインスタンス維持ではない。

## Literal Tables

以下は手書きoracle。`A..D,X`は相互に異なる通常Path、`^`はpin、`MAX=usize::MAX`。
groupは`id:name:color:collapsed:[members]`の全5fieldと列順で比較する。
表でmembers以外を省略したgroupは`g:G:#112233:false`、`h:H:#445566:true`、
`demo:Demo:#808080:false`で固定し、操作で変更しない。
`X`はopenしていない。モデル直後とcleanup後は別assertにする。

### 三値 Group

初期docs=`[A,B,C]`、移動B、初期groups=`[g:[A,B,B,X], h:[B,C], demo:[B]]`。
同位置`1→1`又は通常非demoの別位置に共通するgroup遷移。[S2/S3/S11]

| new_group_id | model直後のgroups | cleanup後のgroups |
| --- | --- | --- |
| `None` | `[g:[A,B,B,X], h:[B,C], demo:[B]]` | `[g:[A,B,B], h:[B,C], demo:[B]]` |
| `Some(None)` | `[g:[A,X], h:[C], demo:[]]` | `[g:[A], h:[C]]` |
| `Some(Some("g"))` | `[g:[A,X,B], h:[C], demo:[]]` | `[g:[A,B], h:[C]]` |
| `Some(Some("missing"))` | `[g:[A,X], h:[C], demo:[]]` | `[g:[A], h:[C]]` |
| `Some(Some("demo"))` | `[g:[A,X], h:[C], demo:[]]` | `[g:[A], h:[C]]` |

外側Someなら、全groupから移動docのlossy文字列全一致を先に除去する。
通常非virtual・非pinかつ非demo targetが見つかった場合だけ、FIRST targetの末尾へ一つpush。
unknown/demo targetを全状態no-opの拒否にしてはならない。
重複id fixture `[g(G1):[B], g(G2):[C], h:[A,B]]`で`Some(Some("g"))`なら
model/cleanup後とも`[g(G1):[B], g(G2):[C], h:[A]]`。FIRSTだけへpushしSECONDのCは保持する。
表示nameがDemoでもid=`g`なら通常target。collapsed targetもhandlerでは拒否しない。

### Demo / Virtual / Pinned

初期groupsは`[g:[P], h:[C], e:[]]`、Pは移動Path、Cはopen通常Path。
`e`は空group。pin整列とactiveの変化は別表と組み合わせる。

| P / branch / intent | model直後 | cleanup後 |
| --- | --- | --- |
| 通常・非pin / 任意有効branch / `Some(Some("h"))` | `[g:[], h:[C,P], e:[]]` | `[h:[C,P]]` |
| 通常・pin / 任意有効branch / `Some(Some("h"))` | `[g:[], h:[C], e:[]]` | `[h:[C]]` |
| `Katana://Welcome.md` / 別位置又は同位置 / `Some(Some("h"))` | `[g:[], h:[C], e:[]]` | `[h:[C]]` |
| `Katana://Demo/a.md` / 別位置 / 同intent | `[g:[P], h:[C], e:[]]`、docs/active/pin順不変 | `[g:[P], h:[C]]` |
| `Katana://Demo/a.md` / 同位置 / 同intent | `[g:[], h:[C], e:[]]`、sort/active再検索あり | `[h:[C]]` |
| virtual/demo/pin / 同位置 / `None` | members不変、sort/active再検索あり | `[g:[P], h:[C]]` |

別位置demoの`None`でもsortはしない。通常の別位置demoはUI非到達だがdirect modelで保持する。
`Katana://Demo/a.md`はdemo+virtual、`Katana://Welcome.md`はvirtualのみ。
`katana://Demo/a.md`、`Katana://demo/a.md`、`Katana://Demo`はdemo prefixに一致しない。
最後の二つはvirtualには一致する。URL decode、case fold、separator正規化はしない。

### 挿入と Pin Stable Sort

| 初期docs | from→to | insert後 | sort後 |
| --- | --- | --- | --- |
| `[A,B,C,D]` | `0→0` | removeしない | `[A,B,C,D]` |
| `[A,B,C,D]` | `0→1` | `[A,B,C,D]` | `[A,B,C,D]` |
| `[A,B,C,D]` | `0→2` | `[B,A,C,D]` | `[B,A,C,D]` |
| `[A,B,C,D]` | `0→4` | `[B,C,D,A]` | `[B,C,D,A]` |
| `[A,B,C,D]` | `3→0` | `[D,A,B,C]` | `[D,A,B,C]` |
| `[A,B,C,D]` | `1→3` | `[A,C,B,D]` | `[A,C,B,D]` |
| `[A,B,C,D]` | `2→1` | `[A,C,B,D]` | `[A,C,B,D]` |
| `[A,B^,C,D^]` | `0→4` | `[B^,C,D^,A]` | `[B^,D^,C,A]` |
| `[A,B^,C,D^]` | `1→1` | removeしない | `[B^,D^,A,C]` |
| `[A^,B^,C,D]` | `0→4` | `[B^,C,D,A^]` | `[B^,A^,C,D]` |
| `[A^,B^,C,D]` | `3→0` | `[D,A^,B^,C]` | `[A^,B^,D,C]` |

pin prefixを前提にfrom/toをclampしない。入力がH5によって非整列でも上表どおり処理する。

### Active None / Invalid / Duplicate Path

docs=`[A,B,C,D]`、非pin、`1→4`、group intent=None。

| 旧active | 新docs | 新active |
| --- | --- | --- |
| `None` | `[A,C,D,B]` | `None` |
| `0` | `[A,C,D,B]` | `0` |
| `1` | `[A,C,D,B]` | `3` |
| `2` | `[A,C,D,B]` | `1` |
| `3` | `[A,C,D,B]` | `2` |
| `4` | `[A,C,D,B]` | `4` |
| `MAX` | `[A,C,D,B]` | `MAX` |

| 追加fixture | 操作 | literal期待 |
| --- | --- | --- |
| `[A0,A1,B]`、A0/A1はPath同値別Rc、active=1 | `2→0` | `[B,A0,A1]`、active=1はA0へ再選択 |
| `[A0,A1,B]`、active=1 | `0→0` | docs不変、active=0へ再選択 |
| `[A,B^,C,D^]`、active=0 | `0→4` | `[B^,D^,C,A]`、active=3 |
| 同上、active=None/4/MAX | `0→4` | 同docs、activeはNone/4/MAXを各保持 |
| `[Demo,A^,B]`、active=0 | demo `0→3` | `[Demo,A^,B]`、active=0、sortなし |

通常のactivate_textはduplicate Pathを再利用するので、duplicateはtest-private Recordで作る。
Path equalityとraw表現assertを分離する。`/w/a`と`/w/./a`はPath同値でもOsStrは別。
activeは前者FIRSTになり得るが、group membershipはlossy文字列を区別する。
`/w/sub/../a`をcanonicalizeして`/w/a`へ統合しない。

### Lossy Collision と Cleanup

Unix raw bytes `p1=b"/w/a\xff.md"`、`p2=b"/w/a\xfe.md"`は異なるPath、
lossy文字列はいずれも`L="/w/a\uFFFD.md"`とする。docs=`[p1,p2,C]`。
実ファイル名としてこれらを作成することは前提にしない。

| 初期groups / 操作 | model直後 | cleanup後 |
| --- | --- | --- |
| `[g:[L,L,X], h:[C,L]]` / p1同位置、`Some(Some("g"))` | `[g:[X,L], h:[C]]` | `[g:[L], h:[C]]` |
| 同上 / p1同位置、`Some(None)` | `[g:[X], h:[C]]` | `[h:[C]]` |
| `[g:[L,L,X]]` / p1同位置、`None` | `[g:[L,L,X]]` | `[g:[L,L]]` |
| `[g:[L,L,X], e:[]]` / invalid別位置 | `[g:[L,L,X], e:[]]` | `[g:[L,L]]` |

member操作はp1/p2を分離できず、全一致が一緒に除去される。一方activeはPath equalityなので
p2 activeをp1へ変更しない。cleanupは残る一つのlossy open PathだけでもLを保持する。
重複memberをdedupせず、残存groupの全metadataと順序を保持する。

**2026-10-22追加指示**: parentがmacOSでraw non-UTF8名へのFS writeの
`EILSEQ / errno 92`を実測したとの報告を受領した。このsessionでは再実測しない。
回帰は正常名の実fileからhostをloadし、その後test-private `Record.raw_path`だけを
raw bytes Pathへ差し替えてpure modelを検査する。hostのstorage pathまで差し替えない。
実non-UTF8名の作成を要求せず、Linux限定・skipにしない。
Unix固有raw bytes fixtureはmacOS/Linuxの両方でこの方式を用い、Windowsでは
プラットフォーム固有表現の別fixtureを用意する。Windowsの非等値lossy衝突fixtureは未確定であり、
Unix bytesを無理に移植したり全OS確認済みとしたりしない。
別Heisenbergによる旧fixture修復には触れない。正常名fileの実bytes/存在は操作前後で検査する。

## 外側 Cleanup / Save の順序

新鮮なopaque入力の意味binding→モデルのbranch処理→原典の計測hook境界→
`cleanup_empty_groups(registry)`→workspace save試行、の順序を維持する。[S1/S12/S13]
モデルには計測hook、preview checksum、FS、workspace saveを持たせない。
KatanAのdiagram metric helperをhostへコピーしたり、dispatch件数からchecksum削減を称したりしない。
実計測接続は未確認/未実装の外側gateであり、この設計がapp全効果を完成させるものではない。

| 到達branch | model後のtail | 備考 |
| --- | --- | --- |
| move / same / adjacent raw入力 | 計測→cleanup→save各1回 | group intent=Noneでも省略しない |
| demo別位置skip | 同上 | skipはhandler全体returnではない |
| invalid別位置skip | 同上 | 既存stale member/空groupをcleanupする |
| 原典panic / model InvalidSamePosition | tailなし | panicとerrorの観測差異は維持して明示 |
| UI actionなし / stale admission拒否 | tailなし | handler到達前の入力 |

cleanupをgroup処理より先に呼ぶと、targetが一時的に空になる操作のFIRST/存在性が変わる。
後からsave成功時だけcleanupすることも禁止する。モデルがgroup remove_memberを流用して
途中で空groupを削除すると再追加先を失うため、既存membership APIをそのまま流用しない。

S12のsaveは、virtualを除くopen_tabsと**未補正のraw active index**をsettingsへ先に渡す。
settings失敗でもworkspace判定へ進み、workspaceなし/temporary rootはそこでreturnする。
V2 tabsはvirtualを除きpinを保持、active_pathは現在のactive_document由来でvirtualも排除しない。
groupsはcleanup後snapshotを保存する。active indexを非virtual列へ取り直す変更はしない。
save/serialize失敗をreorder rollback、後続open、dirty文書保存へ変換しない。
今回はsave実装・real persistence・失敗時経路の実行をしていない。

## 回帰計画と Review Gate

以下は**未実行のテスト計画**。期待値をproduction helperや同じsort/retain計算から生成しない。
通常fixtureは実tempFSの正常名fileからloadし、private stateが必要な箇所だけtest childで構成する。

| ID | 検査内容 | 必須assert |
| --- | --- | --- |
| R01 | 三値group表、unknown/demo/nameDemo、duplicate id FIRST | model直後/cleanup後の全5field、列順、重複、metadata |
| R02 | demo別位置/同位置、virtual、pin × 三値 | docs/pin/active/groups、別位置demoはsortなし |
| R03 | 挿入表、端、隣接、全16pin maskの小列 | 元slot/Rc順序、pin stable性、pinフラグ不変 |
| R04 | active表、None/len/MAX、同位置sort | raw activeを直接比較。移動後helperの誤捕捉を検出 |
| R05 | duplicate Path別Rc、dot/parent alias | FIRST Path再選択と各OsStr/Rc維持を別assert |
| R06 | raw lossy collision表 | 正常名load→raw_pathだけ差替え。macOSで実nonUTF8 fileを作らない |
| R07 | len=0/1/4、from/to=len,len+1,MAX | invalid別位置のtailと同位置typed Err/no-tailを区別 |
| R08 | invalid/demo skip時、空group/stale/重複member | cleanupが全groupへ一度、missing Pathは除去、残重複保持 |
| R09 | dirty/readonly、逆選択、日本語/emoji、実Undo/Redo非空、effect error非空 | 全host/document Rc、revision/text/selection/history、error slot不変 |
| R10 | 最近閉じたqueueを非空で開始 | 順序/raw Path/pin不変、close/reopenしない |
| R11 | 正常名fileのload後削除/外部bytes変更 | reorderはFSに触らずdisk before/after一致。raw差替え元fileも同様 |
| R12 | fresh opaque→close/reopen同Path、同len別列、group同ID再作成、pin/collapse変更 | stale拒否、別Recordへ再targetしない、cleanup/saveなし |
| R13 | projection/root/activation更新、旧batch/二重消費、未知target | 型付き拒否、全状態不変、失効とdrag継続契約の整合 |
| R14 | 可視 `[1,3,0,2]`、collapsed/重複表示、両隣FIRST、no action | KUCの実入力/公開契約で意味入力を確認。host座標helperを作らない |
| R15 | 原典save順、virtual除外、raw active、失敗/no workspace/temporary | real persistence境界の観測。Mockやsave成功fixtureで代替しない |
| R16 | 固定sourceとのdirect oracle | 正規domainでdocs/groups/activeをliteral比較、domain外panicは独立観測 |

R16の同位置範囲外panic観測は将来隔離した原典oracleで行い、panicを本番modelへ移植しない。
R01-R11のsource追加だけでR12-R16やruntime/全family/全OSが通ったとはしない。
実装時には既存tests/assertを保持し、新childへ狭く追加する。UI helper・measurementをhostへ
複製しないこともsource/AST review対象にする。allow/exclude/Mock/skipでゲートを下げない。
独立設計review→必要修正→別途承認済み範囲でmodel実装→独立source review→正式検査の順。
既存`Justfile:48-64,251-256`の型/unit/AST/strict lint入口は将来の検証対象であり、今回は起動しない。

## 未確認・未実装

| 項目 | 現在の状態 | 次段階の完了条件 |
| --- | --- | --- |
| KUC tab/group opaque target API | 本設計で公開契約・実drag継続を確認していない | R12-R14のbinding/epoch/one-shotを既存APIで照合。足りなければgapを記録し、hostへUI移植しない |
| group preparation最終bytes | 他agent編集中のsnapshot読取のみ | 実装開始時にH1-H5を再読込、既存API/検証を壊さない |
| pure model/source | 未実装 | R01-R11、正規domain原典比較、invalid差異を明示 |
| metric / persistence coordinator | 未実装・未実測 | 上記tail順序とreal保存失敗/virtualケースを実経路で確認 |
| nonUTF8 FS errno92 | parentからの実測報告、本session再現なし | raw_path差替えでpure testし、FS作成可否と意味互換を混同しない |
| Windows lossy衝突 | fixture未確定 | Windows固有fixtureの期待を独立review、Unix skipで済ませない |
| 独立High review、Rust/UI/全OS受入 | 未回収/未実行 | 第1版をreviewへ渡し、実装前の指摘を処理する |

本依頼のDoDはこの物理設計、source spans、literal tables、境界と未解決の明示まで。
隣接全UIの追加調査を設計提出の前提にしない。実装・runtime claimは含めない。
