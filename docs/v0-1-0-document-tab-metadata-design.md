# Document Tab Metadata

## 境界と固定根拠

独立した非公開Storybook hostのTextDocumentRegistryへ、loaded textのpinと最近閉じた
文書のmetadataを追加する。UI-free KLE core、adapter、KUCへpathやtab一覧を置かない。
UI、未保存確認、実command配線、通常Close、再open dispatchはこの単位に含めない。

固定KatanA `4f6a6287c650a38633c7baeb544a92e739c68567` の次を親が読取済み。

- `app/action/process_tabs.rs::handle_action_toggle_pin`
- `app/action/process_tabs.rs::handle_action_restore_closed_document`（queue popと後続workflowの境界）
- `app/doc_close.rs::force_close_document`
- `state/app_state_impl.rs::push_recently_closed`
- `state/document.rs::DocumentState::MAX_RECENTLY_CLOSED_TABS`

pinは文書recordのboolで、ロード時false。toggleは有効indexだけ反転し、recordsを
`!is_pinned`で安定ソートする。activeは旧raw pathから再検索して保持する。
同一pin群の旧順序、同じRc host、全編集状態を維持する。既存activateは再利用の際に
pin/read_onlyを上書きしない。新規ロードの末尾追加を自動sortへ変更しない。

固定toggleにあるgroup membership除去、無効indexでも行うworkspace保存は担当外。
registryの無効indexはmetadata不変であり、外側副作用が無いという主張ではない。

force_closeの既存active index規則は変更せず、削除したraw pathと削除時のpinを
最近閉じたqueueの末尾へ追加する。最大10件で、追加前に10件なら先頭を1件除く。
重複pathをdeduplicateせず、pin付きの明示force closeも記録する。
invalid closeはqueueも変更しない。失われるdirty buffer/undoをqueueへ保存しない。

## 最小API

- `is_pinned(index: usize) -> Option<bool>`: invalidはNone。
- `toggle_pin(index: usize) -> Option<bool>`: 反転後のbool、invalidはNone。
- `recently_closed() -> impl Iterator<Item = (&Path, bool)>`: oldestからnewest。
- `pop_recently_closed() -> Option<(PathBuf, bool)>`: newestを消費するだけ。
- `clear_recently_closed()`: queueだけを空にする。

popは固定restore handlerの最初の状態遷移のみ。ロード、pin復元、sort、active維持、
保存まで成功したというAPIにしない。ロード失敗時にも固定handlerはpopを戻さないが、
その外側workflowの実装は別単位で行う。通常Closeへforce APIを直結しない。

## 実装と検証

sourceの独立High設計reviewを先に行う。許可後、registryのRecord/Defaultと
pin/recently_closedの小さい内部module、force_closeのqueue接続、既存test helperを使う
追加回帰だけを変更する。既存24回帰を削除/弱体化しない。

実temporary filesを用い、明示期待表でtoggleの順序/active/Rc、同群の安定順、invalid、
既存再activation、pinされた文書のforce closeを検査する。close/openを11回以上行い、
最大10、重複維持、pin情報、oldest順/pop LIFO/空pop/clear、raw path表現を検査する。
dirty/選択/revision/undo/redo/read_onlyとdisk bytesがmetadata操作で変わらないことを
既存core操作と実FSで確認する。期待値をproduction sort/queue計算の複製で作らない。

既存Checkpointもpin列とqueue全件を捕捉し、順序・pin・重複を比較する。
invalid toggle/close、failed activationと再activationでmetadataが黙って変化する退行を
拒否する。pin sort後にactiveより前/active自身/後をcloseする組合せでは、固定の
active index規則とqueueへの削除時pinを同時に確認する。単独sortと単独closeの成功で
この結合を代用しない。

fmt/型/実unit/AST/strict Clippyを必要とする。容量条件を下げず、Rust検査未実行の
sourceをpin/restoreの実入力合格へ昇格しない。KUC opaque rootの寿命、epoch、group、
diagnostics、persistence、preview cleanup、全file kindと実入力の残DoDを維持する。

状態: 独立High reviewでP0/P1なし。P2二件（Checkpoint metadata欠落、pin sort後closeの
結合回帰）とP3のrestore根拠を上へ取り込んだ。親はこの範囲のsource実装を承認した。
reviewは`tmp/acceptance/document-tab-metadata-design-review-20261022/review.md`。
型/実unit/AST/Clippy/実入力/公開は未完了である。
