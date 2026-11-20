# KLE v0.1.0 再開手順

2026-11-21、ユーザー指示により `release/v0.1.0` で中断。これはローカルの保存地点であり、
v0.1.0 の公開候補承認ではない。作業範囲は [OpenSpec タスク](../openspec/changes/v0-1-0-language-editor-extraction/tasks.md) と
[公開準備状況](v0-1-0-release-readiness.md) を参照。古い記録の KatanA 実ホスト E2E は、最新指示に従い公開後の #336 とする。

## 検証済みと未検証

- 中断前の `branch-cut1-pause-static-final/` で書式、厳格 lint、正式 AST、linter と
  ワークフローの変異対照 7 件を確認。整形後に長さ上限を超えた 2 テストは、同じ ID・
  入力・拒否条件を保持してヘルパーに分けた。失敗した整形直後の検査もログに保持した。
- PC のコンパイラ列挙は 1,329 件（従来 1,308 件を全保持、新規 21 件、欠落・重複 0）。
  全件の実行結果ではない。`tmp/acceptance/resume-20261120/branch-cut1-static-6/pc_domain.log` に集合比較を記録。
- `branch-cut1-execution-1/`: fixed SDK と embedded 両方で実行必須 6 箇所とテスト補助 1 箇所を区別。
  分岐 15/16、直接 CD 対照 0/4、sealed scope view 1/1。失敗 5 件は別ログに保持。
  `branch-cut1-fixture-replay-1/` で同じ 5 ID がすべて成功。前後の 2,964 入力は一致。
  未結合 raw 7,659 件、候補 182 件、タブ分割 22/160 の母集合と拒否条件は維持。
- App 通常 432/446、Host 単体 1,454/1,463 が最後に回収した結果。残る失敗を KUC 側の
  公開契約と KLE 側で対応可能なものに分ける。KUC #137・#160 等は再開時に公開版と照合する。
- Floem 経由の `block 0.1.6` の将来互換性警告は未解決。厳格 Clippy 合格とは別の公開ゲート。
- 同一の cold 起動・import・応答判定を 0.5 秒以内に収める条件は変更しない。
  正式 Python 検証は以前の `normal-unit-path-syntax-1/` で 1,613 件成功。次回も元の条件で回す。

以下の証跡ディレクトリ名は `tmp/acceptance/resume-20261120/` 相対。これらのログはローカルに保持し、Git へ含めない。

## 再開順序

1. `git status --short --branch`、`git stash list`、`git worktree list` で保存地点を確認。
   `release/v0.1.0` の既存 checkout を使い、別 worktree は作らない。公開版 KUC と公開警告の解消状況は再確認する。
   依存コミットの参照先 #21 は旧 KAL v0.5.4 の証跡なので、push 前に今回の v0.5.5 に対応する検証・Issue 記録を照合する。
2. 未実行の全 PC を打ち切りなしで実行する。KRR を止めず、KLE 専用の検証領域で低優先度・1 ジョブ。

   ```sh
   cd /Users/hiroyuki_furuno/works/private
   rtk proxy env CARGO_BUILD_JOBS=1 JOBS=1 RUSTFLAGS=-Dwarnings nice -n 19 just rust-verify /Users/hiroyuki_furuno/works/private/katana-language-editor rtk proxy cargo test --locked --no-fail-fast -p katana-parity-check --all-features -- --test-threads=1
   ```

   ローカルの検証ドライバー `verify-branch-cut1-full.sh` を使う場合、任意の新しい記録名を渡すと
   ログと前後 SHA を保存する。`audit-branch-cut1-full.cjs` へ結果ディレクトリと、同じソースでの `pc_list.log` を渡し、
   実行された ID の不足・追加・重複・失敗を確認する。例外や測定期限を緩めない。
3. 既存の候補診断で未結合分岐を分類し、真正実行が必要な枝とソース補助を区別する。
   `three-os-current-static-audit/review.md` と `host-effect-final-intake-design/design.md` は次の設計候補。
   現在の公開 join は KUC 内で完結する証跡向けで、collapse の HostEffect 診断は別経路。
   診断結果を公開証跡にせず、同一 root の入力・効果・settled 媒体を一葉で認証し、全 leaf/profile の完全性は別に検証する。
4. 三OSの日本語実IME、正確な色付き `⭐️`（U+2B50 U+FE0F）、計測、hit test、AccessKit、
   同一 run の媒体と出所を揃え、既存の正式公開前検査を通す。KUC に汎用 UI、KLE に中立編集、
   非公開 Storybook host に文書状態と I/O を置く境界は維持。Draft PR #16 のレビュー・必須チェックを経て公開する。
