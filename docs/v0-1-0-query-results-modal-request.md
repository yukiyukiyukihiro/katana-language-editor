# 汎用検索結果モーダルの公開root接続

依頼先: https://github.com/HiroyukiFuruno/katana-ui-core/issues/99 （OPEN、2026-10-22 JST起票）。
KUC sourceの編集権限やKLE全体の停止条件にはせず、独立実装は継続する。

## 確認した公開契約

対象はregistry KUC0.4.2。親が公開re-exportと以下の実sourceを再確認した。

- `egui/text_command_surface/types.rs`のpresentationはtext/toolbar/floating/search/context_menu。
  searchは単一CommandChromeSearchPresentationであり、mode/history/result rowsを持たない。
- `egui/text_command_surface/host_root/lease_api.rs`の公開付加leaseはsource_address/
  tab_strip/status_diagnostics/editor_viewport。汎用modal又はchild注入slotはない。
- `molecule`のModal/SearchBox、structuredのSearchControlStripの存在は、これらを
  opaque full-root内へ接続できることの証拠にはしない。

workerの「single surfaceの子として表現可能」「KLEがtab UI状態を保持」という推測は
採用しない。generic UI composition/保持/入力はKUC、query意味処理はcore、
workspace/FS/historyデータと結果bindingは独立host、adapter/launcherはopaque relayを維持する。
これは現在の公開契約の読解であり、実入力での再現完了ではない。
既存Issueはopen一覧とtitle/body検索で調べ、同じ汎用modal依頼は見つからなかった。

## 依頼本文

### 依頼

公開full-rootへ接続できる汎用の検索結果モーダルを提供してください。
既存のModal/SearchBox/SearchControlStrip等の組合せと描画・入力状態はKUC内に置きます。

- 呼出側から検索mode、query/options、任意のinclude/exclude入力、履歴、結果行を投影する。
- 結果行はhost-owned opaque target、表示label、任意の補助label/snippet/highlightを持つ。
  filesystem pathの解釈・検索処理・文書選択処理は呼出側に残す。
- mode切替、query/options/filter変更、検索要求、履歴選択/削除/消去、結果選択、closeを
  host routerへtyped eventとして返す。既存opaque one-shot forwardingを維持する。
- layout/scroll、focus/復帰、keyboard navigation、hover/選択、IME/emoji、AccessKitはKUCが所有する。

### 完了条件

1. 公開APIだけでmodeが2つある検索モーダルを既存full-rootへ接続できる。
   consumerによるegui widget、overlay描画、KUC private API利用は不要。
2. query/options/filter、履歴の選択/削除/消去、結果選択、closeがpointer/keyboard/
   AccessKit操作から対応するhost eventへ一回だけ届く。
3. mode別query保持、空履歴/空結果/未検索、disabled、close/reopen、stale/duplicate lease、
   focus復帰と狭幅overflowを自動検証し、拒否時にhost効果を起こさない。
4. 日本語・正確なVS16付き色emojiを既存KUC text raster経路で扱い、検索結果のsnippetと
   highlightが文字境界を壊さない。不正範囲は明示拒否する。
5. hostはopaque targetを受けて検索/文書効果を実行でき、consumer-safe root recordにも
   mode/query/history/result/closeの入力と同一rootの結果を結合できる。
6. 公開crateの外部consumer回帰、既存strict lint/AST/coverageを通し、registryへ公開する。

この依頼はUIの公開接続契約だけを対象とし、検索algorithm、FS走査、アプリ文書storeを
KUCへ移す依頼ではない。
