# katana-language-editor-floem

Floem 実装の骨組み crate（skeleton crate）です。`publish = false` の開発用であり、v0.1.0
の公開対象外・非推奨です。

v0.1.0 では、`katana-language-editor` の中立 API（neutral API）と `floem` の git 固定の依存関係（dependency）が同時にコンパイルできることだけを保証します。本実装は v0.2.x で追加します。macOSの固定依存で `wgpu27` → `wgpu-hal` → `block0.1.6` に static of uninhabited type の将来互換性警告が残るため、Floemを公開crateとして扱いません。

`floem` は crates.io 公開版ではなく、`https://github.com/lapce/floem` の特定コミット（commit）から取り込みます。
この警告は [Floem #1086](https://github.com/lapce/floem/issues/1086) で追跡し、上流で解消後に別途再評価します。過去の記録と実装は保持しますが、Floemの警告を合格扱いにはしません。
