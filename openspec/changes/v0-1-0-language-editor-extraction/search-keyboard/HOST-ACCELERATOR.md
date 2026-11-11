# 文書検索acceleratorのhost責務

## 原本と既存契約

固定KatanA commit4f6a6287c650a38633c7baeb544a92e739c68567の
state/command_inventory/view_commands.rsはview.doc_searchへprimary+Fを割り当てる。
app/action/dispatch_secondary.rsのToggleDocSearchは閉→開で検索を更新し、開→閉で
matchesを消す。query自体は消さない。primary+Shift+Fのworkspace searchとは別である。
独立hostの既存Searchクリックは明示open、CloseRequestedはcloseを維持する。

検索の開閉・query/options/replacementはhost、genericなキー照合・focus・描画はKUC。
adapter/launcherにRawInput listenerやfocus/caret補完を追加しない。

## 診断と変更範囲

SEARCH-DIAGNOSIS.mdで、hostのSearch actionにaccelerator宣言がなく、受理後の
開閉意味論も常時openだった。一方、公開rootでの実キー配送とquery focusはKUC側の
別不足である。hostの修復だけで実Primary+F回帰が成功したとはしない。

1. hostの既存Search actionへKeyCombo::command_or_control("f")を宣言する。
2. KUCの公開moleculeが既存契約で発行する隣接pair
   AcceleratorTriggered(search,宣言済みcombo) → CommandActivated(search)を、
   同じbatch内の一つのtoggle要求として処理する。前者だけで状態を変えず、後者を
   二重適用しない。UIキーをhostで再検出せず、KUCが返すtyped originだけを利用する。
3. 孤立marker、別action、別combo、pairの分断を後続frameへ持ち越さない。
   plain activationは既存openのまま。他command/lifecycleの既存処理は変えない。
   正当な複数pairはそれぞれ一度処理し、単なるbatch内any判定で潰さない。
4. shared open/closeを既存SearchEventHandlerへ置く。closeは表示・pending search scroll・
   matches/activeを消し、query/options/replacementを保持する。gutter由来のscrollは
   SearchNavigationState::clearの既存所有区分を維持する。openは再検索へ戻す。
5. 文書本文、byte選択、revision、dirty、undo/redo、保存状態は不変。既存shadow transaction、
   revision/projection検査、one-shot配送、rollbackを変更しない。

## 実装計画

toolbar宣言、host toolbar batch reducer、既存command dispatcher、shared search handlerを
限定修正する。neutral coreやKUC UIを複製しない。既存search testsへ独立moduleを追加し、
新しい商品API、テスト用getter、エラー無視、skipを足さない。

## 検証

- KUCの実moleculeに宣言したactionを渡し、生成するpairとhostのopen/close/reopenを検査する。
  これはunit境界の検査であり、実OS/rootキー入力の成功とは呼ばない。
- toolbar plain openの冪等性、CloseRequestedとの状態一致、設定保持、matches消去と再構築。
- marker単独、別combo/action、分断、複数pairとplain activationの混在を区別する。
- 文書・選択・revision・dirty・履歴不変、stale/未知command時のtransaction rollbackを維持する。
- 既存host検索領域を再検証し、元のordinary App3件は期待・名前を維持する。
  公開KUCのgenericキー配送/focus修復と公開版採用後に、元の3件を実入力で通す。
- format/正式AST/strict Clippyを緩和せず、KRR優先の既存非競合controllerで実行する。

host部分のunit成功は全検索・full Storybook・三OS・公開の完了ではない。
