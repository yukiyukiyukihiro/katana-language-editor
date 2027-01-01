# Text Registry Force Close

## 対象と境界

非公開Storybook app hostのloaded text registryに、明示された強制closeの
最小状態遷移を追加する。UI-free KLE core、egui adapter、KUCには文書一覧やpathを
追加しない。通常Closeの未保存確認を迂回するcommand配線は作らない。

固定参照はKatanA `4f6a6287c650a38633c7baeb544a92e739c68567`の
`crates/katana-ui/src/app/doc_close.rs::DocCloseOps::force_close_document`。
親が固定Git objectを読取済み。ローカルKatanA checkoutのsourceは変更しない。
現行registryは新規文書をロード成功後だけ末尾追加し、再選択は同じRc hostを再利用する。

## 一次sourceの状態遷移

固定処理は有効indexだけでopen_documentsからremoveする。その後のactive indexは
「削除位置より後なら常に1を引く」という一般的なtab実装とは異なる。

1. 削除後に空ならactiveはNone。
2. 非空なら旧active（Noneの場合0）から、旧activeが削除indexと一致した場合だけ
   saturatingで1を引く。
3. そのindexを削除後の最終indexへclampする。

例: A/B/C/DでCがactiveのときBを閉じると、残りA/C/Dのindex 2、すなわちDがactive。
この結果をC維持へ修正しない。先頭activeの削除では新先頭、active中間の削除では前の文書、
最後のactiveの削除では新末尾へ移る。無効indexでは文書/activeは変更されない。

固定外側にはtab group membership除去、最近閉じたpath/pinの追加、diagnostics除去、
無効indexの場合も実行されるworkspace保存とpreview cleanupがある。
これらをregistryの削除成功へ偽装しない。この単位の担当外として後続host接続へ残す。

## 最小API

`TextDocumentRegistry::force_close(&mut self, index: usize) -> Option<PathBuf>`。

- 有効indexなら取り除いたraw pathを返し、上記のactive index遷移を行う。
- 無効indexならNone、全registry stateを維持する。非存在pathのI/O確認は不要。
- 本文/selection/history/revision/dirty/read_onlyを他文書へコピーしない。
- 保存、ファイル削除、canonicalize、reload、clipboard I/Oは実行しない。
- 返却pathは後続app hostが固定外側処理へ接続するための値であり、保存完了や
  通常Closeの未保存承認を表す成功receiptではない。
- `force`を明記し、通常UI actionやgeneric rootへこの単位では接続しない。

既存hostをcloneした外部consumerや古いKUC transportのRcはregistry削除後も生存し得る。
削除をactivation epoch検査・IME cancel・root破棄・外部I/O阻止の証明として扱わない。
opaque rootのinactive/close寿命はretained-root設計の未解決契約を維持する。

既存source universeのDirty-close confirmation reachability holdも維持する。
固定版のpending_close_confirmには現在可視rendererが見つかっておらず、force actionの
KLE root上の入力originも未証明である。通常未保存確認の「未完了」は新しいdialogを
作る許可ではない。このAPIを外へ配線するには実source上の到達経路を別途証明する。

## 実装範囲と検証

親High review後、registry本体の一methodと同じpackageのclose unitだけを追加する。
既存19回帰、実FS fixtureと明示cleanup、所有境界lintは維持する。通常Closeや
WorkspaceNavigationCoordinatorのdispatch、UI、recently closed store、pin/group/persistence、
unsupported image/binary/virtualの扱いは変更しない。

実temporary filesを4つ開き、public activationで各active位置を作る。全削除位置と
無効indexを、固定sourceから起こした明示期待表で検査する。期待値を同じ計算式で
再実装して比較しない。残存path順序、active raw path、同じRc host、実編集後の本文・
方向付き選択・revision・dirty・undo/redo・read_onlyとディスクbytes不変を観測する。
空/最後のclose、usize::MAX拒否、削除済みfileのclose、強制close後の新規reopenが
既存のdirty hostを再利用せず実diskを読み直すことも実FSで検査する。

この単位の検査はRust型/実unit/AST/strict Clippyで回収する。現在は容量とKRR優先の
保護条件によりRust枠を再試行しない。source追加やfmtだけで実close互換や全OS合格を
宣言しない。固定DocCloseOpsとの実source execution/media結合、上記外側効果と
通常未保存確認、実入力は引き続きv0.1.0の未完了DoDである。

状態: 独立High reviewでP0/P1なし。親は非公開registryの一methodと回帰の実装を承認した。
レビューは`tmp/acceptance/text-force-close-design-review-20261022/review.md`。
四文書の全active/close位置は同reviewの明示期待表を使用し、計算式を期待値へ複製しない。
外側close workflow、UI配線、動作合格・公開は承認/完了していない。
