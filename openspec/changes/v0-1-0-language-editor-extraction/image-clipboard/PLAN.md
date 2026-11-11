# 画像clipboardの製品接続

## 不変の完了条件

v0.1.0全体のKatanA踏襲、KUC UI、full Storybook、source-leaf/実入力/三OS/媒体、全gateと公開/事後整理は変更しない。本batchだけの合格を公開可能とはしない。
UI-free coreの`MarkdownEditor::insert_image`、hostの`ImageAssetSettings`、既存の単一`apply_bound_batch`を再利用する。core/adapterへ画像bytes、native clipboard、path/FS/UUIDを入れない。

## 固定参照で確定した規則

参照SHAは`4f6a6287c650a38633c7baeb544a92e739c68567`。

- `crates/katana-ui/src/views/panels/editor/text_edit.rs`は、編集前focusとPaste/key Vで画像検出を先に行い、画像入力なら通常テキストを消費して画像アクションにする。非編集文書には画像アクションを実行しない。
- `app/action/clipboard_image.rs`はRGBA→最初の対応file list→最初の対応file URL→macOS画像fallbackの順で取得を試す。候補失敗は次候補へ進む。file list/URLは元bytesと対応拡張子を保持する。
- file URLは非空行をtrimし、`file://`、任意の先頭`localhost`を除き、percent decodeをlossy UTF-8化する。通常pasteの画像要求判定は全非空行が画像URLの場合、payload探索は最初の対応画像URL。両者を混同しない。
- `image_ingest.rs`の保存条件はactive documentと非空path。Markdown拡張子のみという追加制限を入れない。UUID v4、設定の保存先/名前/mkdir flagを使う。固定名collisionは正常な置換であり、no-clobberだけの仕様へ変更しない。
- `process_authoring.rs::handle_action_insert_raw_markdown`はreference/read-onlyを拒否し、方向付き選択のrangeを置換して挿入末尾へcaretを畳む。画像保存成功後の挿入は通常のbuffer更新経路へ進む。Undoで画像fileを削除する処理は当該経路にはない。
- macOSの参照fallbackはnative PNG変換とPNG/JPEG/TIFF取得を含む。arboard3.7.0のmacOS image取得はTIFFだけなので、画像featureの有効化だけを全fallback対応としない。

## 既存commit境界

`tmp/acceptance/image-clipboard-integration-20261024/STAGING-REVIEW.md`を親が回収した。
projection発行/closure構築はclipboard取得やasset書込みをしない。workspace guard、notice先行借用、revision/projection、selection、read-only検査後の既存paste処理で一回だけpayloadを取得する。
next Stateにimmutable payload/pending planを所有させ、core/history/search適用と全batch検証が成功した後の唯一のflushで公開する。公開後に失敗し得る追加処理を置かない。`FunctionalEditorHost::clone`は隔離trialではないので、そのcloneでcommitを試行しない。

## 実装batchと担当境界

1. 取得worker: `clipboard.rs`、新`image_clipboard.rs`とprivate配下だけ。`CapturedPaste::{Text(String),Image(ClipboardImagePayload)}`、payloadはowned bytes/extension。`ClipboardState::read_paste`を追加し、既存pending textのread-your-writesとdisabled/backendエラーを維持。取得候補とmacOS fallbackを実装し、画像失敗と画像なし/普通のtextを区別する。独自codec/UUID/parser/osascript temp-file SDKを作らない。
2. 接続worker: `host.rs`、`clipboard_effects.rs`、`storage.rs`、`effects/transaction.rs`、`image_asset_path.rs`、`workspace_owner/projection/scope.rs`と必要なprivate画像asset/settings/testsだけ。`read_paste`を既存pasteへ接続。設定とUUIDを固定し、core transactionを適用、pendingをnextに置く。workspace設定は実ownerのcaller-owned設定を使い、standaloneの既定/明示設定と混同しない。取得workerのpathは編集しない。
3. 親: root/host Cargo.toml、lib.rsのprivate module登録/必要なerror再export、依存lockの正規resolver更新、差分統合・review・正式検査。UI crate/coreの依存は増やさない。

取得の明示依存は既存lockのimage0.25.10（PNG/JPEG/TIFF）、uuid1.29.0（v4）、percent-encoding2.3.2、arboard3.7.0 image-data。macOS fallbackは既存lockのobjc2/objc2-foundation/objc2-app-kitの安全なclipboard/data APIだけをtarget依存で利用する。UI描画やunsafe FFIをhostに実装しない。
ファイル同一性は既存lockのsame-file1.0.6の実handleで照合する。Windowsで作成日時の一致や取得失敗None同士を同一性の代用にしない。取得できなければtyped失敗と残存pathを記録し、別物を削除しない。
各依存の必要性とMSRVを確認する。ここで使うselected版を未確認の「最新」と呼ばず、最終releaseの最新互換依存調査・再検証も別途必須とする。

## 原子性と検証

- 保存先planは既存設定をそのまま使い、暗黙のpath sanitizeやMarkdown限定を追加しない。既存画像置換は参照どおり可能にし、検証失敗では既存bytesを保持する。新規と既存のatomic publishは区別する。
- 画像とdocument Save/clipboard writeなど複数外部書込みは、現行mixed-write境界に従い副作用前にtyped拒否する。通常KatanAの単一画像アクションでは生じない複合batchを、暗黙に部分成功させない。空copyはwriteではない。
- 画像挿入後に同batchでUndo/別編集が相殺する場合、孤立画像をflushしない。実装は明示typed拒否とし、別batchの通常Undo/Redoは許可し、保存済み画像を消したり再取得したりしない。
- file/temp/dir作成は最終flushだけ。失敗時は今回の未公開temp/新規空directoryだけを回収し、cleanup失敗は元エラーと残存pathを保持する。既存directory/fileを削除しない。process crashの孤立回収は正常失敗のrollbackとは別問題として残す。
- 純RGBA encode/URL/file選択のtest、実TempDirでのpublish/設定/失敗/既存置換/rollback、実hostのselection/history/dirty/UndoRedo、stale/read-only/後続invalid/mixed拒否を追加する。直接host/helper testをKUC実入力E2Eとは呼ばない。
- system clipboardを変更するtestは既存qualified native入口へ接続し、実OS入力・実FSを使う。Mock/固定待機/環境偽装/任意error許容は追加しない。CI inventoryやsource-leaf/三OS受入へ追加するまでnative完全性は未達。
- source writerが全員凍結してから既存fmt/AST/types/lint/test入口を使う。KRRが動作中ならKLEだけ退避し、他chatへ停止/資源要求をしない。

## 台帳

- [x] 固定caller、取得優先順、保存適格性、raw挿入、選定依存/MSRVと既存commit hookを調査した。
- [x] 上記限定取得・接続・依存差分を実装し、親reviewで統合する。actual sourceのhost/native/FS境界を維持。レビューで指摘された本番transaction等の検証穴は次項とnative受入へ残す。
- [ ] 正式fmt/AST/型/host回帰/既存SDK admissionを回収する。
- [/] image3はfmt/AST/型/画像関連50件/文書2件が実pass、host全体779件は777pass/長文texture2fail。admission519のroot/lock pin二件のみを明示更新したが、最新cut全SDK/全Clippyの合格は未取得。lint3/4の入れ子条件を修復し再検証する。
- [x] macOSの実uchg条件でtemp書込み後のasset置換失敗を検証し、旧bytes/identity/temp回収を同時に照合する。image4の新規unit実pass、host780件中778pass/既知texture2fail、docs2/fmtAST/postflight成功。本番transaction/current/historyや三OSの代替証明にはしない。
- [ ] qualified nativeの実画像clipboard→KUC→同FS owner→asset/本文/historyを三OSで検証する。
- [ ] UI画像picker等の別必須経路、全体DoD、公開条件を閉じる。
