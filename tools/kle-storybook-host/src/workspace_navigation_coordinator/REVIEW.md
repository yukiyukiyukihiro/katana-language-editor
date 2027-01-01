# 独立source review・限定修復

2026-10-22、session `01a1611e-130b-7a20-a5dc-f1e5bbfb5698`。

## 固定した範囲とDoD

- 対象は `workspace_navigation_coordinator.rs` とその子directoryだけ。
- 親修正版設計、host-control末尾の新Requirement、tasksのstate-coordinatorを照合する。
- 最小text-only state unitの順序、typed I/O、raw path、Rc、編集状態・履歴、mode表、
  modal、未消費line要求、既知unsupportedをsource reviewする。
- Rust/build/Cargo/test/Clippy/AST、他chat、KRR停止、VM/Docker/cache操作、worktree、
  stash、commit/pushを行わない。fmt/diffとsource読取だけを検証証拠にする。
- UI接続、座標、KUC state clone、FS検索matcher、enum文字列fallbackを追加しない。
  未承認のscroll arbiter、root再生成を実装しない。

## 修復記録

- [/] P2: RegistrySnapshotのfilename選択がmodal/line targetを書き換えていた。
  private coordinator.registryの既存activate_textで保持hostだけを往復し、旧activeへ戻す。
  検査前後のactive Rcとouter全体を比較し、deleted inactive hostの専用回帰を追加した。
- [/] P2: 失敗時の全文書Rc/state、mode全表、ファイルbytes、activeなしの観測が不足。
  registry保持と意図されたouter効果を別の検査へ分け、actual I/Oの独立採取を維持した。
- [/] P2: testを含む長い関数と逆向きRange literalsが品質ゲート上のリスク。
  責務別に分割し、同じ端点のRange値を構築する。allowや期待値の緩和は追加しない。

## 残検証

- [x] 最終source照合、回帰定義件数、最大file/function、fmt実exit、diff実exitを回収した。
- 型、実FS、Clippy、ASTは今回未検証のまま親へ引き渡す。
- filename gate後の削除raceは決定的な実行証拠なし。production fault hookは追加しない。
- cleanup helperはOk/ResultErrの両方で明示closeするsourceだが、既存registryの
  cleanupfailure回帰をcoordinatorの合格数へ加算しない。
- 終了hook台帳への絶対path apply_patchはguard-out-of-cwdで拒否された。
  許可設定を変更したり別経路で迂回したりせず、この記録を残す。

## 最終所見と証跡

P0/P1のsource指摘はなし。上記P2は修復済み。設計変更の提案は不要。
商用処理の意味変更・test専用商用getter/setter・lib.rs変更はない。
親が既に修復したtyped kind、Default、raw non-UTF8 path、Unix限定Rc importも再確認した。

固定KatanA `4f6a6287c650a38633c7baeb544a92e739c68567` のfilename_tab、dispatch、
process_document、document、workspace/mod、app_state、state/app_state_implを
readonly git showで照合した。filename単一exists gate、無gate Markdown、byte_range破棄、
失敗後のmodal close・実activeのmode fallback・line保存、raw path identityと再利用に矛盾なし。
production sourceにwidget/座標/KUC state clone/FS検索matcher重複/enum文字列fallbackなし。
registry loader、DocumentState、storageのactual canonicalize/read_to_stringとの委譲境界を確認した。

| 設計条件 | 回帰sourceでの観測 |
| --- | --- |
| C1 | 初期状態、Opened/Reused/Missing、raw path/count、modal/mode/line |
| C2/C7 | 編集2回・undo後のredo保持、往復のRc/DocumentState全比較、実redo定義、readonly維持、disk bytes |
| C3 | disk変更後の再読込なし、deleted filename Missing対Markdown Reused、outer効果と旧active |
| C4/C5 | directory/未知拡張子の無効UTF-8/missing、両route・全active mode・activeなし、typed error詳細 |
| C6 | 同canonical fileの別raw alias、挿入順、異なるRc、両host状態 |
| C8/C9 | 日本語/emoji snippet、逆向き/上限byte、line 0/1/EOF/空行/CRLF/usize上限の未消費要求 |
| C10 | same path維持、path switch reset後の新line、成功switchの全mode組合せ、失敗時の旧line |
| C11 | 11拡張子の小文字/大文字22パターン、両route・全mode・activeなし、mixed-case、仮想path、NUL text許可 |
| C12 | sourceの単一gateを確認。gate後raceの決定的実行証拠なし、未検証 |

回帰はcoordinator専用19定義（共通18、Unix限定1）。今回追加4定義であり、
22拡張子パターンやmode表の展開数、既存registry cleanup4件を独立pass数へ加算しない。
実行合格数は未取得。19という数字をテスト成功数とは扱わない。

- Rustfmt editとcheck: `rustfmt --edition 2024 [--check] tools/kle-storybook-host/src/workspace_navigation_coordinator.rs`、各実exit 0。
- 通常のscoped `git diff --check`: 実exit 0。ただし全対象がuntrackedのため、この結果だけでは不足。
- 全19対象fileの `git diff --no-index --check /dev/null <file>`: 各実exit 1、diagnosticなし。
  exit 1は新規内容の差分ありを示す。0へ読み替えず、whitespace異常なしと区別する。
- 最大Rust file 167行、最大function 27行（root moduleのactivate_text、117行目から）。
  改行済みsourceの行数集計でありAST検査ではない。source目視でnestは3以内。
- Git観測: stash 0、既存release/v0.1.0はorigin比ahead 3、worktreeは本checkoutのみ。
  masterはcheckoutされていない。既存の別scope未コミット差分を保全し、同期やGit変更はしない。

型検査、Rust unit、実FS、Clippy、正式ASTはすべて未実行。
全互換、UI、scroll、全OSの成功を主張しない。次は親の承認済みRust検証枠で結果を回収する。
