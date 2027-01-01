# Replacement Selection Parity

## 確定した方針

2026-10-22のユーザー指摘を受け、完全踏襲から一意に決まる選択方針を選択肢として
質問したことを訂正する。ユーザー判断待ちは解除する。追加のreplace-current/allも
固定KatanA `ReplaceText` と同じ論理選択の方針へ統一し、挿入範囲選択や差分offset mapを
既定として残さない。新たなpolicy切替や二重の既定を増やさない。

固定revision: `4f6a6287c650a38633c7baeb544a92e739c68567`。
根拠は`app/action`の`DocumentEditOps::handle_replace_text`から
`editor_undo.rs::EditorUndoOps::record_external_change`および
`cursor_for_text` / `clamp_cursor`への実経路。親が固定Git objectを読取済み。
固定版eguiはlockfile上0.36.1、互換比較用0.36.2の結果とは区別する。

## 論理選択と所有境界

各端点について、変更前の有効byte offsetをUnicode scalar indexへ変換し、
変更後本文のscalar数へclampしてから変更後のbyte offsetへ変換する。
anchor/focusを独立に扱い、逆方向選択を保持する。検索一致や挿入範囲への追従ではない。
byte長だけのmin、差分位置mapping、grapheme単位のclampとは区別する。

既存coreの`ByteSelection::preserve_character_indices(before, after)`がこの計算を担当する。
SearchEngineのreplace-current/allはこのhelperを再利用し、アルゴリズムをhost/adapterへ
複製しない。公開signatureは変更せず、未公開v0.1.0の誤った意味契約とdoc/testsを直す。
新enumや互換選択モードは追加しない。

これは論理byte選択だけの修正である。KUC所有のpreferredX、affinity、composition、
native focus、UI履歴snapshotをcoreへ移さない。欠落したKUC入力eventの選択を補完する
用途にも使わない。三OS実入力・UI snapshot復元の不足は別の未完了条件のままである。

## 設計と実装順

1. core replacementの新本文生成後、上記helperで選択を決定する。使わなくなる内部
   selection_after/map_point等は削除し、別経路へ残して不一致を再発させない。
   無関係な公開error variantやsearch/regex/readonly/stale契約は削除・変更しない。
2. 公開APIの説明と既存core期待を固定方針へ合わせる。旧期待の機械的緩和ではなく、
   literalな識別例で挿入範囲選択・byte min・offset mapとの差を検査する。
3. hostの実search event→core transactionと同じ公開KUC rootの正式操作回帰へ接続する。
   host productionで選択値を上書きしない。従来失敗したcurrentの後のallまで検証する。
4. 既存locked実TextEdit選択比較を維持し、必要なケースを共有sourceへ加える。
   KatanA private helperのコピーを実KatanA実行と呼ばない。
5. 型/unit/AST/strict Clippy、core/host/formal入力回帰を正式保護枠で再検証する。
   現在の容量条件ではRust枠を繰り返し起動せず、source追加やfmtだけで合格にしない。

## 判別する回帰

- currentの非先頭一致、allの複数一致、同長/伸長/短縮、空選択と逆方向選択。
- 日本語、VS16付きstar、combining文字、LF/CRLF。旧端点が新byte長以内でも
  scalar clampと単純byte clampが異なる例を含める。
- zero-width/regex capture replacement、no matches、本文同値のcurrent/all。
- 実変更時のrevision/dirty/historyとundo/redo、同値時の本文/選択/revision/履歴不変。
- readonlyとstaleが従来どおり拒否され、無効rangeや欠落入力を成功へ補正しないこと。
- 実KUCのprojection/AX/host効果の一致。coreのみでnative三OS合格にしないこと。
