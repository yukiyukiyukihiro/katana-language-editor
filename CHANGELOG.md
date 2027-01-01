# Changelog

## 0.1.0（未公開）

### 公開対象

- `katana-language-editor` は UI に依存しない編集ライブラリです。
  `LanguageEditor` で本文、カーソル、編集イベントを扱います。
  Markdown 編集、文書検索、現在の一致の置換、一括置換、Undo・Redo を提供します。
- `katana-language-editor-egui` は egui と KatanA UI Core（KUC）を使うホスト向けの接続層です。
  `KucRootBinding` と `EguiTextCommandSurfaceEditor` が入力と処理結果を中継します。

### 導入時の注意

- 両クレートの Rust 最低バージョンは 1.95.0 で、Edition は 2024 です。UI を使わない場合は本体だけを使用できます。
- egui を使う場合は本体と接続層を同じ版に揃えます。
  既存のホストで同じ入力を独自に転送している場合は、二重処理を避けるため転送経路を一本化します。
- 文書の選択、設定の反映、保存、OS への入出力はホスト側で扱います。
  文字描画、IME、座標判定は KUC が担当します。
- Floem 版、検証用の Storybook とそのホストはこの配布に含みません。
  KatanA 本体への組み込みは別工程です。

[設計と所有境界](docs/v0-1-0-functional-storybook-host-design.md) · [公開準備状況](docs/v0-1-0-release-readiness.md)
