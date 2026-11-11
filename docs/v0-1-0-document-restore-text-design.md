# Restore Closed Text

## 固定挙動と所有

非公開Storybook hostのloaded text registryに、最近閉じたtextの復元を追加する。
core/adapter/KUCにpath、文書一覧、pinを追加しない。UI/通常Close/未保存確認は作らない。
先行仕様は`v0-1-0-document-tab-metadata-design.md`と文書registry設計である。

親は固定KatanA `4f6a6287c650a38633c7baeb544a92e739c68567` の
`crates/katana-ui/src/app/action/process_tabs.rs::handle_action_restore_closed_document`
と`app/document.rs::DocumentOps::handle_select_document`を読取済み。
復元handlerは次の順であり、load結果を成功値として返さない。

1. recently_closed_tabsの末尾をpopする。空なら何もしない。
2. raw pathをactivate=trueでselectする。既存loaded textは同じ文書を再利用する。
   新規load失敗なら旧activeは維持されるが、popは巻き戻さない。
3. 同じraw pathの開いている文書があれば、popした時点のpinへ書き戻す。
4. pin先頭で安定sortし、その時点のactive raw pathを再検索して保持する。
5. workspaceを保存する。

この単位は1-4のloaded text処理だけを既存registryへ実装する。5と既存selectの
祖先directory展開、preview/search/diagnostics更新、split初期化、active tab scroll、
path変更時のglobal scroll/TOC reset、KUC root切替/epochは後続host接続へ残す。
実text処理を持つことはそれらの完了や全file kind対応の証拠ではない。

## APIと分離

`restore_last_text(read_only: bool) -> Result<Option<Activation>, TextRestoreError>`。
空queueはOk(None)、Opened/ReusedはOk(Some(...))、新規load失敗はErrである。
TextRestoreErrorはattempted raw pathと元HostErrorを保持し、表示文字列へ潰さない。
popしたpathのOsStr表現はwrapperへそのまま保持し、元HostErrorは標準Error::sourceへ
接続する。内部StorageErrorのpathはcanonicalize/readの既存契約のままで、wrapperの
attempted pathへ上書きしない。aliasやUnix symlinkのread失敗で両方のpathを検証する。
この型は非公開host package内だけに公開し、public KLE APIへ流出させない。
read_onlyは既存activate_textの契約に従い、新規loadだけへ適用する。

編集、disk read、dirty、selection、historyを再実装せず、必ず既存activate_textを使う。
pinを書き戻してから安定sortする。toggleと復元で同じ並べ替え処理を複製しないよう、
既存pin moduleへprivateなsort-and-preserve-active helperを一つ切り出す。
toggle時は既存の順序/結果を変えない。force_closeの特殊active index規則へこのhelperを
流用してはならない。pop_recently_closedだけのAPIも意味を変えず維持する。

Errでもqueueは消費済みである。失敗をEmpty又はOpenedへ変換せず、次回呼出しは
次の古いentryを試す。duplicate entryをまとめたり、消費済みentryを戻したりしない。
既に再openした同pathのentryを復元するときは、その現在のdirty/read_only/undo/redoと
同じRcを保持し、保存されていたpinだけを戻す。disk削除時も既存再利用にexists gateを足さない。
検索は既存Path equalityを使い、保存・観測のraw表現比較だけにOsStrを使う。
dot入りでcloseしたpathを異なるdot無し表現で再openしても、同値recordのpinを復元し、
再open時のrecord綴りを置換しない。逆向きと、Path equalityが異なるparent aliasも区別する。
後続host接続はErrでも固定handlerの保存等の外側効果を評価し、`?`で消してはならない。

## 実装前Reviewと回帰

独立High設計review後、registryの新restore内部module、error型/非公開host export、
pin helperの最小抽出、追加実FS回帰だけを実装する。既存38定義を維持し、期待値や
assertion/cleanupを弱めない。coordinator/launcher/adapter/公開core/依存は変更しない。

- 空queueはloaded文書/pin/active/dirty/history/diskを変更しない。
- pin付きdirty closeを復元すると新しいRcが実diskから作られ、旧dirty/historyは戻らない。
- 保存されたpinのtrue/falseと安定順、復元文書のactive raw pathを明示期待表で検査する。
- 既存同path再利用ではdisk変更/削除や新read_only指定で現在の文書状態を上書きしない。
- missing/無効UTF-8/directoryの実load失敗はtyped error/pathを保持し、queueだけを消費する。
- duplicate queueをLIFOで復元し、二回目は同じ新hostを再利用しつつ前entryのpinへ戻す。
- raw dot/parent alias、Unix非UTF-8 pathの表現をOsStrで比較する。
- 全残存Rc/方向付き選択/revision/dirty/非空undo+redo/read_onlyとdisk不変を実操作で観測する。
- oldest=[good false,bad true]を作りbadを削除する。初回Errはbadだけを消費し、
  二回目だけgoodをOpened、三回目はOk(None)とする。旧activeがSome/Noneの両方で検査する。
- 新規restoreのread_only false/true双方で初期selection/revision/clean/空履歴と新Rcを確認し、
  writableの実編集成功とreadonlyのtyped拒否・状態不変を検査する。
- pinのcurrent/saved全4組合せと、複数のpin/unpin群を含む明示期待順を検査する。
  同じpinの復元をtoggleへ置き換えず、群内順をclose前のindexへ戻さない。

fmt/型/実unit/AST/strict Clippyを必要とする。容量保護を下げてRustを起動せず、
sourceレビューや整形だけでrestore互換、UI実入力、全OS又は公開を合格にしない。

状態: 独立High reviewでP0/P1なし。P2三件（Path同値と表現、errorの二重path、
失敗を跨ぐ連続restore）とP3の新規read_only回帰を上へ取り込んだ。
親はloaded-text範囲の実装を承認した。reviewは
`tmp/acceptance/document-restore-text-design-review-20261022/review.md`。
外側効果・型/実unit/AST/Clippy/実入力/公開は未完了である。
