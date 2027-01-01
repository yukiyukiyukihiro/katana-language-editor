<p align="center">
  <img src="assets/kle-icon.png" width="128" alt="katana-language-editor icon">
</p>

<h1 align="center">katana-language-editor</h1>

<p align="center">
  Vendor-neutral language editor library for
  <a href="https://github.com/HiroyukiFuruno/KatanA">KatanA</a>.
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <a href="https://github.com/yukiyukiyukihiro/katana-language-editor/actions/workflows/test-and-build.yml"><img src="https://github.com/yukiyukiyukihiro/katana-language-editor/actions/workflows/test-and-build.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/yukiyukiyukihiro/katana-language-editor/releases/latest"><img src="https://img.shields.io/github/v/release/yukiyukiyukihiro/katana-language-editor" alt="Latest Release"></a>
  <a href="https://crates.io/crates/katana-language-editor"><img src="https://img.shields.io/crates/v/katana-language-editor.svg" alt="crates.io"></a>
</p>

<p align="center">
  <a href="https://katana-series.katana-projects.org/series/language-editor/">Official website</a>
</p>

---

## Design

```text
katana-language-editor        UI非依存の契約・Markdown編集・検索/置換・undo/redo
katana-language-editor-egui   KUC full-editor rootへのopaque binding
katana-language-editor-floem  Floem実装の骨組み（固定Git依存）
tools/kle-storybook-host      非公開の文書状態・保存・OS入出力・core接続
tools/kle-storybook           KUC部品を使うlive Storybook（実装・検証中）
```

再利用する編集ロジックはKLE本体、アプリ固有の文書状態と入出力は独立hostが所有します。
UI部品、文字・emoji描画、IME、座標とhit testはKUCが所有し、KLEに描画の代替実装は置きません。
egui bindingはKUCの入力・効果を一度だけ中継します。

## Status

**v0.1.0は開発中・未公開です。KatanA editorの全機能互換と公開条件は未達です。**

要件、実装、検証結果を次の資料で管理します。構築成功や一部テストの成功を全機能対応とは扱いません。

- [要件定義](docs/v0-1-0-editor-requirements.md)
- [設計と所有境界](docs/v0-1-0-functional-storybook-host-design.md)
- [現在の公開準備状況](docs/v0-1-0-release-readiness.md)
- [未完了タスク](openspec/changes/v0-1-0-language-editor-extraction/tasks.md)

KatanAへの採用と実host E2Eは、KLE公開後の別工程です。Floemは現在固定Git版を使用しており、
公開対象は`katana-language-editor`本体と`katana-language-editor-egui`（KUC経路）です。
`katana-language-editor-floem`は`publish = false`の開発用crateとして保持します。macOSで
Floemから`wgpu27`、`wgpu-hal`、`block0.1.6`へ至るstatic of uninhabited typeの将来互換性警告が
残るため、Floemは非推奨・非公開です。警告は[Floem #1086](https://github.com/lapce/floem/issues/1086)
で追跡し、解消後に別途再評価します。過去のFloem検査記録と実装は保持しますが、公開合格とは扱いません。

## Development

```sh
just update
just storybook
```

通常の依存更新に`KATANA_REPO`は不要です。KatanA checkoutを実際に検査する専用コマンドだけが要求します。
Storybookは独立hostの専用demo文書を使用します。正式受入には自動検証と三OSの実入力証跡が必要です。

全件parity検証を再開するときは、`just parity-status` で前回の状態を確認し、
`just parity-verify-local` を使用します。既知の失敗を同じバイナリで先に再現する手順と、
中断済み実行・旧ログの引き継ぎは [ローカル全件検証](scripts/diagnostics/README.md) を参照してください。

## License

MIT
