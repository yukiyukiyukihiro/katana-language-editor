# 文書タブ一括Closeの事前設計

## 一次情報と境界

固定KatanA `4f6a6287c650a38633c7baeb544a92e739c68567` の
`crates/katana-ui/src/app/action/process_tabs.rs` にある4 handlerを基準とする。
UIなしの文書所有操作を非公開 `kle-storybook-host::TextDocumentRegistry` に追加する。
KLE core、KUC、KatanAは変更しない。汎用UIや確認dialogはこのhostへ実装しない。

この4操作は固定実装でdirty確認を呼ばず、対象外の非pin文書を取り除く。
通常の単一Closeの確認待ちと混同せず、同じforce_closeの反復でも代用しない。

## APIと正確な状態遷移

- `close_other_text(index)`: 範囲外indexは全状態不変。範囲内ではindexが指す
  raw PathとPath equalityで一致する文書、およびpin文書を元順のまま残す。
  対象の残存位置をactiveにする。通常はpath重複なしだが、固定コード同様に
  同じPathが複数あれば最後の一致位置を採る。canonical化しない。
- `close_all_text()`: pin文書だけを元順で残す。残りが空ならactive=None。
  非空で旧activeがSomeならSome(0)、旧active=NoneならNoneを維持する。
  旧activeのpath維持ではない。
- `close_right_text(index)`: 元indexが `i <= index` またはpinなら残す。
  旧activeが有効な文書なら、そのPathを残存から再検索する。なければ
  `Some(min(index, remaining_len.saturating_sub(1)))` にする。
  旧activeがNoneまたは無効なら旧値をそのまま維持する。
  範囲外indexも早期returnせず、固定handlerどおり処理する。
- `close_left_text(index)`: 元indexが `i >= index` またはpinなら残す。
  旧activeが有効なら、そのPathの残存位置、なければSome(0)にする。
  旧activeが無効/Noneなら旧値を維持する。範囲外indexでは全非pin文書が閉じ得る。
  残存空でSome(0)になる固定動作をNoneへ「修正」しない。

全操作で閉じた文書は元の左から右の順に `(raw_path, is_pinned)` を
既存の上限10 FIFO queueへ追加する。既存queueの順と重複を維持し、1件ごとの
evictionを行う。pin文書は閉じないので新規追加のpinはfalseとなる。
返却値は持たず、paths/active/recently_closedの既存観測APIから確認する。
有効activeのPath equality再検索は最初の一致を採る。

## 保持する状態と未完の外側効果

移動するRecordは同じhost/Rc、DocumentState、selection、revision、dirty、
undo/redo、readonly、raw OsStr、pinを保持する。閉じたhostを外部Rcが保持していても
その内容を書き換えない。disk読み書き、存在確認、保存、削除を行わない。
処理途中のtemporary Vecは文書のmoveだけに使い、閉じた文書を再loadしない。

固定handlerのgroup cleanup・workspace保存は4操作すべて、handler内のpreview cleanupは
all/right/leftだけにある。ただし実メニューが通る `app/action/mod.rs:97-112` の
`process_action` は全操作でdispatch後に同じcleanupを呼ぶ。したがってOthersも対象となる。
同:82-94は文書タブに残るraw Pathだけを文書プレビューと文書に紐付くURLタブの両方に残す。
その後、アクティブ文書が未ロードまたはプレビューを持たなければ再選択し、閉じた文書のdiff reviewも確認する。

Storybookのqueued actionでは4操作すべてで未提供のプレビュー効果を明示する。
将来の実装では非公開hostが文書単位のプレビュー・URL資源のライフサイクルを管理し、
描画・汎用UIをKLEに持ち込まない。残る文書の既存資源は保持し、削除済みパスへの
遅延描画を再採用しない。残存アクティブの再選択と実URLプレビューを確認するまでは
未提供フラグを外さない。新しい空キャッシュを作るだけでは受入としない。
今回のAPIはそれらを実装したとは主張せず、成功receiptやUI完了証拠を生成しない。
KUC rootのactivation epoch、late batch、IME/focus、scrollの接続も未完のまま維持する。

## 回帰と実装順

1. この設計を独立High source reviewし、指摘を採否・修復してからコードを変更する。
2. 既存47回帰とassertionを保持し、4操作を独立テストmoduleで追加する。
3. 元順 `[A,B,C,D]` の全16pin mask、active NoneとSome(0..=4)/Some(MAX)、index 0..=4 と
   usize::MAXを組み合わせる。期待値はproduction helperの再利用や同じpredicateの
   test内再実装で作らず、少なくとも各操作のliteralな代表表・境界表を一次oracleにする。
   全maskの補足invariantとliteral期待を区別し、実行件数を偽らない。
4. 右で閉じたactiveのfallback、左で範囲外の全閉じ+Some(0)、allのNone保持、
   otherの範囲外完全no-op、pinを残すactive移動を明示する。
5. queue既存8件+新規4件の逐次eviction/順/重複、raw dot/parentとUnix非UTF-8、
   dirty/逆選択/nonempty undo+redo/readonly/全Rc/disk保持を実FSで検査する。
6. 対象fmt、独立最終High review、型/unit/AST/strict Clippyを回収する。
   容量/KRRによる実行未着手をsource上の成功としない。UI実入力/全OS/公開は別gate。

ファイル200行以下・関数30行以下、既存error/cleanup規約を維持する。
allow/exclude/skip/Mockや検査値削減は追加しない。

### 独立した集合oracleの候補

productionは元Recordのmove、testはA/B/C/Dをbit0/1/2/3とする集合表で比較する。
index列 `[0,1,2,3,4,usize::MAX]` に対する非pinの残存maskは次のliteralとする。

| 操作 | 非pin残存maskのliteral配列 |
| --- | --- |
| other | `[1,2,4,8,15,15]` |
| all | `[0,0,0,0,0,0]` |
| right | `[1,3,7,15,15,15]` |
| left | `[15,14,12,8,0,0]` |

全16pin maskとの和集合から残存集合を照合し、元順の保持・queueは閉集合の
literal名順と照合する。other範囲外はqueue/active含む完全no-opを別途確認する。
activeの正解をproductionの探索helperで生成せず、各操作別のliteral遷移表と
全mask補足のpath identity検査を分ける。この候補も実装前review対象である。

## 独立High設計reviewの採用事項

`tmp/acceptance/document-bulk-close-design-review-20261022/review.md` のP1一件と
P2五件を全て採用する。上の集合表は採用可能と照合された。

- raw `registry.active` をprivate unitで直接比較する。Checkpointにもraw indexの
  保存・比較を加え、旧assertionを残す。production getterは作らない。
  空と1文書でNone/Some(0)/Some(MAX)のliteral表を別途検査する。
- 全pin mask fixtureはprivate Recordへpinを直接設定し、操作前のA/B/C/D順・pin・
  activeをassertする。toggleによるstable sortと混同しない。public toggleとの結合例は
  実際のsort後の順で別途literal検査する。
- Path重複の境界をprivate fixtureだけで作る。A0とA1は異なるRcでPath同値とし、
  A0=`root/./a`、A1=`root/a`のraw非等値も検査する。production生成APIを増やさない。
  元順A0/B/A1/Cでother(0)はA0/A1・active1、right(1)旧active2はA0/B・active0、
  right(MAX)とleft(0)の旧active2は全残存・active0、left(1)旧active0はB/A1/C・active1。
  parent aliasの非等値も対照にする。queueは各閉じた元slotのraw順と照合する。
- 期待残存slotと実Recordをzipし、件数・raw OsStr・pin・全Rc・全DocumentStateを確認する。
  閉じたものも外部Rcを保持して直後の状態を比較し、履歴を準備した全hostで実Redo/Undoの
  literal text/逆選択/revision/履歴長まで確認する。readonlyは残存と閉じた外部参照の両方で
  実拒否・状態不変を確認する。重い履歴の全matrix直積は不要。
- 各操作でload後の削除/外部書換えを、残す対象と閉じる対象に適用する。削除後に既存
  disk captureを呼ばず事前snapshotを使う。再作成/上書きせず元Rcで固定layout/queueに
  なることを実FSで検査する。bytesだけでstat/read不存在を証明せずsource reviewも残す。
- 旧queue8+新4の境界に加え、各操作で一度に11件以上閉じる長い列を設け、最新10件と
  pop逆順をliteralで固定する。旧queueは重複とpin true/false混在、旧要素が残る境界も検査する。

全4文書matrixはindex付き3操作 `3*16*6*7` とall `16*7` の計2128入力を予定する。
これは予定入力数で、test定義数や実行結果ではない。集合は4bitだけを扱い、allを
indexの数だけ重複実行しない。testはproductionのkeep predicate/min式/active helperを複製しない。
上の指摘を反映した限定source実装を親が承認する。実検査・独立最終reviewは未完のままである。
