# Markdown検索履歴の接続設計

## 判定と境界

設計照合中。履歴キーのUI処理は公開KUC 0.6.0の
`query_arrow_key_policy` / `QueryHistoryNavigated`を使う。hostでキー、
cursor、draftを再実装しない。filenameには履歴を追加しない。
この文書だけで入力互換性や実装完了を主張しない。

## 原本を優先する制約

固定KatanA `4f6a6287c650a38633c7baeb544a92e739c68567`の
`crates/katana-ui/src/views/modals/search_tabs/md_tab.rs`を一次情報とする。
`history_changed`でも変更した検索条件を`refresh_results(..., true)`へ渡し、
検索履歴へraw queryを記録する。履歴クリックも強制再検索して記録する。
queryが空の場合だけ最近の検索行を描画する。workspace結果クリアではqueryと履歴を保持する。

2026-10-28の読取調査で提案された「navigation時だけrememberを止める」は、
この原本と既存`workspace_markdown_search/tests/triggers.rs`の契約に反するため採用しない。
KUC cursorの整合性を理由に、原本の履歴順更新を勝手に変更しない。
非空queryでの矢印移動を可能にするためだけに、履歴行を常時表示することも未承認である。

## 実装前に照合する点

- KUCがnavigationに使う履歴候補と表示する履歴行を分離できるか、公開APIと実rootで確定する。
- 原本の履歴順更新後、KUCのnavigation cursorとdraftがどの候補を参照するか比較する。
- mode/revision/target/valueの検証を同じ表示sessionへ結合し、未知・古い入力は全体を拒否する。
- 同値queryのcache維持と、履歴クリック時の強制再検索を既存engineのまま維持する。

変更はMarkdown dialog session/input/projectionと既存search engineの意味接続に限定する。
共有UIやOS入力をKLEへ足さない。現時点で新しいKUC不足は断定しない。

## 必須回帰

空/非空draft、Older/Newer往復、UnicodeとVS16、再検索による履歴順更新、
通常編集・選択・削除・clear・mode切替、workspaceクリア、同値queryとdisk変更を比較する。
stale/future revision、未知mode/target、不整合value、途中失敗でquery/options/results/historyを
部分適用しない。通常provider再同期を挟む実rootと固定原本の比較を、構造単体と区別する。
