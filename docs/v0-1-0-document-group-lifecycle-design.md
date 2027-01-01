# 文書タブグループの状態とLifecycle

## 一次情報と所有境界

固定KatanA `4f6a6287c650a38633c7baeb544a92e739c68567` の
`crates/katana-ui/src/app/action/process_groups.rs`、
`process_group_lifecycle.rs`、`dispatch_tertiary.rs` と
`crates/katana-ui/src/state/document.rs` を一次情報とする。
実checkoutの最新挙動や、一般的なtab実装から期待値を補わない。

非公開Storybook hostへUIを持たない `TextTabGroup` / `TextTabGroups` を置く。
KLE core/adapterにはgroup名・member・色・順序・popup状態を追加しない。
KUCだけが表示・popup・swatch・IME draft・focusを所有する。
hostのgroup状態と既存 `TextDocumentRegistry` は独立値として所有者が組み合わせる。
registryへ第二のgroupコピーやUI状態を埋め込まない。

## 今回の限定API

`TextTabGroup` はid/name/color_hex/collapsed/membersを持つhost値とする。
membersは固定実装どおり順序付き `Vec<String>` で重複を保持する。
memberとPathの照合は `to_string_lossy()` の文字列一致であり、Path equalityやcanonical化へ
変更しない。異なる非UTF-8 Pathが同じlossy文字列へ潰れる場合も勝手に分離しない。
idが正確に`demo`の場合だけdemoであり、表示nameがDemoでもsystem groupとは扱わない。

`TextTabGroups::new(Vec<TextTabGroup>)` はhost起動時の既取得snapshotを受け取る。
入力を並べ替え・dedup・空group削除・色検証しない。`groups()` はimmutable sliceを返す。
このAPIはserialization、旧color名migration、FS読込や復元完了の証明を提供しない。

- `rename(id, name)` / `recolor(id, color)`: 最初の一致だけを代入する。
  空文字・任意色文字列をsanitizeしない。demoもhandlerへ到達すれば変更する。
- `remove_member(path)`: lossy文字列一致のmemberを全groupから全件取り除き、
  その後空groupを全件削除する。存在しないmemberでも既存空groupは削除される。
  文書pin/active/queue/文書内容を変更しない。
- `ungroup(id)`: id一致groupを全件削除する。文書は閉じず、他groupも掃除しない。
- `cleanup_empty_groups(registry)`: 現在のopen文書のlossy文字列集合にないmemberを
  全groupから除去し、空groupを除去する。残る重複・元順は保持する。
  他のAPIで明記しない限り自動的には呼ばない。
- `toggle_collapse(id, registry)`: 最初の一致だけを反転し、新状態trueの場合だけ
  active調整する。旧active.unwrap_or(0)が有効かつgroup memberの場合、最初の
  非member文書index、なければNoneにする。旧Noneでもslot0に基づいて選択が変わり得る。
  旧Some(MAX)等が無効ならその値を維持する。expandはactiveを変更しない。
  未知idはgroup/registry全状態不変。demoの特別拒否をhandlerへ追加しない。
- `close_group(id, registry)`: 最初の一致groupのmembersを使い、対応する文書を
  pinを含め元順に閉じ、既存queueへraw Pathとpinを逐次追加する。force_closeの反復は禁止。
  membersが空または未知idなら文書/active/queueを変更しない。
  membersが非空なら、実際に閉じた文書が0でもactiveを再計算する。
  旧activeが有効なら旧PathとPath equalityで残存最初の一致、なければ残存最後を選ぶ。
  旧None/無効indexも残存最後、残存空ならNoneにする。
  最後にid一致groupを全件削除し、他groupのmember/空状態は維持する。

Recordの移動は同じhost/Rc、raw Path、pin、readonly、revision、selection、dirty、
undo/redoを保持する。閉じたものの外部Rcにも書き込まない。全APIはFSを触らない。
最近閉じたqueueの上限10/逐次eviction/重複保持は既存実装を再利用する。

## 未実装と混同しない外側効果

create/addのmember準備・unpin・不足文書open、group IDのclock生成、inline rename、
reorderの三値group指定、virtual/demo入力経路、workspace保存、preview cleanup、
KUC root投影/activation epoch/遅延batch拒否/IME/scrollは後続の未完taskである。
今回のmodelが存在することをUI機能やgroup family全体の完成と呼ばない。
固定handlerのsave順は後続host coordinatorで実装し、今回黙って省略済みにしない。
旧color名deserialize migrationも後続persistence境界で固定sourceと比較する。
未知idのno-opは今回のin-memory group/registryだけを指し、外側save省略を許可しない。
特に後続addはtarget検索より先に全groupからmemberを除きPath同値FIRST文書をunpinする。
unknown/demo targetでもprepare、save、不足文書openへ進む固定handler効果がある。
UI/opaque routeで到達前に拒否するleafと、handler到達後のleafを分けて検査する。
9.9e/11.0k5を単純なunknown/demo全状態no-opで実装してはならない。
後続migrationではcollapsed省略false、hex省略default、既知旧colorのhexに対する優先、
未知color時のhex維持を表で比較する。path rename時のlossy previous全一致置換、
member順序と重複保持も後続persistence/path-rename oracleへ含める。

## 回帰と実装順

1. この設計を独立High reviewし、P0/P1を修復してからsourceを実装する。
2. 既存registryの60test定義とassertionを保持し、新moduleだけへ回帰を追加する。
3. duplicate idのFIRST変更/ALL削除、同じnameの異なるid、demo、未知id、空group、
   空members/非空だがopenにないmembers、重複member、raw dot/parent/非UTF-8を検査する。
4. `[A,B,C,D]` でcollapseのactiveNone/A/B/C/D/無効/MAX、全member/空member/
   非連続memberとexpandをliteral表で確認する。期待値にproduction helperを使わない。
5. closeはpinを含め全16pin mask、valid/None/無効active、empty/unknown/非交差group、
   同Path別RcのFIRST再選択とlossy衝突、閉文書0でもactive変更を区別する。
6. queue既存8+4および一度に11以上を閉じる実例、閉/残存全Rc、readonly、dirty、
   nonempty undo/redo、逆選択、load後削除/外部書換えを実tempFSで確認する。
7. 対象fmt、独立最終High review、型/unit/AST/strict Clippyを実回収する。
   Rust未実行をsource成功から補わず、3OS/UI/evidence/公開のDoDも残す。

file200行/function30行以下。除外・allow・Mock・新しい検査迂回口は追加しない。

## 独立High設計reviewの採用事項

`document-group-lifecycle-design-review-20261022/review.md` のR1-R7を全採用する。
実装場所はregistry childの`text_document_registry/groups/`とし、独立値の所有は維持する。
registry rootのmodule宣言/re-export、host libのtype export、既存testsの新module登録だけ
接続差分を許可する。一般公開records/active setter、group複製、旧bulk操作の変更は禁止。

引数はrename/recolorが`(&mut self, id: &str, value: String)`、remove_memberが
`(&mut self, path: &Path)`、ungroupが`(&mut self, id: &str)`、cleanupが
`(&mut self, registry: &TextDocumentRegistry)`、collapse/closeが
`(&mut self, id: &str, registry: &mut TextDocumentRegistry)`で、返却は全て`()`とする。
constructorはVecを所有し、getterは`&[TextTabGroup]`、demo判定は`&self -> bool`。

member判定はlossy String equality、close後activeはPath equalityのFIRST、raw表現の
保持assertはOsStrと使い分ける。canonical化はどこにも使わない。
`[plain-A(Rc0), dot-A(Rc1), B]`で旧active1、memberがBなら残存Rc0/Rc1・active0。
同じ列でcollapseのmemberがplain-Aのみならdot-Aのactive1は維持する。
parent aliasのPath非同値とUnixの非UTF-8 loss衝突も別の回帰とする。

group snapshotは全5fieldを順序・重複込みで比較する。文書は元slotで追跡して、
閉/残存の両方のdocument Rcとeffect-error Rcを比較し、raw activeも直接assertする。
既存CheckpointのPath逆引きをduplicate fixtureの代わりにせず、削除後にdisk captureもしない。
nonempty undo/redoは長さだけでなく実Redo/Undo後のtext/逆選択/revisionまで比較する。
load後に外部変更したbytes/不存在をgroup操作が変更しないことを実FSで確認する。

closeの独立literal oracleは次を最低限含み、全16pin maskでもqueueの真のpinを比較する。
production helper/keep predicate/active計算を期待値生成へ使わない。

| 初期docs | FIRST members | 旧active | 残存元slot | 新active | queue追加 |
| --- | --- | --- | --- | --- | --- |
| A,B,C,D | 空 | None/MAX | 0,1,2,3 | 旧値 | なし |
| A,B,C,D | X | None/MAX | 0,1,2,3 | 3 | なし |
| A,B,C,D | B,D | 2/1/None/MAX | 0,2 | 1 | B,D |
| A,B,C,D | A,B,C,D | 任意 | 空 | None | A,B,C,D |
| A,B,C,D | B,B | 0 | 0,2,3 | 0 | B一回 |

同ID FIRST空/SECOND[A]では文書/active/queue不変で両groupだけ削除する。
FIRST[A]/SECOND[B]ならAだけ閉じて両groupを削除し、他IDの空group/A参照は維持する。
collapseではSECONDを全field不変とする。空registryのinvalid activeも確認し、
close非空membersだけはNoneへ補正し、close空membersとcollapseはinvalidを保持する。

collapseのmember[B,D]では旧`[None,0,1,2,3,4,MAX]`に対して
新`[None,0,0,2,0,4,MAX]`をliteral期待にする。全memberでは有効activeとNoneがNoneに
なり、無効4/MAXは維持する。expand/unknown/空memberでは全て旧値を維持する。

公開pin/close/restoreの結合はA,B,C,Dをload、Bをactive、Dをpinした
`[D,A,B,C]`/active2から始める。member[D,B] closeで`[A,C]`/active1、
queue追加`[(D,true),(B,false)]`。初期queue空から二回restoreすると
`[A,C,B]`/active2、次に`[D,A,C,B]`/active0となる。
旧閉Rcは外部保持・不変だが、新規restoreはdiskから別Rcであり、旧Rc復活と比較しない。
groupは復活せず他groupのstale memberも自動掃除しない。restoreのFS効果は別契約である。

以上の限定source実装を承認する。型/unit/AST/Clippyの実行、独立最終source review、
KUC/保存の結合と全family/全OS/公開は未完了である。
