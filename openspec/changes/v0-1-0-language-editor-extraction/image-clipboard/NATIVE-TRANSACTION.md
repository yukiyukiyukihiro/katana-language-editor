# 画像Pasteの本番transaction検証

## 不変条件と対象

KatanA全機能、generic KUC UI、三OS実IME/色付きVS16 emoji、source-leaf/実効果/媒体の
同一run結合、全gate、公開/採用/整理のDoDは変更しない。
本batchは実system clipboardから同じStorybook app/root/owner/transactionへの画像Pasteを
検証する。eguiの入力eventを与える契約検査であり、OSキー配送や三OSIMEの証明ではない。
UI/core/商用host/依存関係は変更しない。payload注入、mock、別commit engineを作らない。

## 既存基盤の再利用

- macOS限定の既存qualified app testと、既存RUNNER_TEMPの排他lock/grantを使用する。
  `native-copy`、既存test ID、Copy34回は既存契約識別子として維持する。
  同testが新たに画像Pasteを検査することをchild schemaと本書のworkflow説明に明記する。
  Copy receiptを画像の証拠へ読み替えるのではない。
- 既存AppEvidenceをv2へ上げ、画像case集合を必須化する。v1を受理するfallbackは禁止。
  lock schema/排他条件/checkout SHA/run id/attempt/token/65536-byte上限は維持する。
  新test domain/新SDK/別のCI資格・checkout信頼規則は増やさない。
- Copyのfixture・34frame・summaryをそのまま検証した後、同grantで画像専用fixtureを
  caseごとに作る。Copy summaryに別ownerのframeを加算しない。
- generic UI/root/AX focus/one-shot receipt/実診断consumerは既存Fixtureを使う。
  settingsを渡せるprivate test constructorを追加し、既存newの挙動は維持する。
  公開owner viewのsettings/documents/document stateを読取り、private Stateは触らない。
- 元画像は既存hostのJPEG fixtureをinclude_bytesで再利用する。実fixture内へ書き、
  file URLを実pbcopyで設定してpbpasteで一致確認後、KUCへPasteを入力する。
  URLの値で画像を直接hostへ渡さず、実clipboardの読取りとファイル取得を通す。

## 必須case

固定順序は`insert`、`undo-conflict`、`publish-failure`。各caseは独立した実FS workspace。
共通ingestはdirectory=`images`、name=`fixed`、mkdir=trueとopaque追加field。
汎用settingsのopaque値はbefore/afterの実owner viewで比較する。
既存documentの内容はabc、AX focus後のSelectAllは実KUC入力で行う。

1. insert: Pasteにより本文が固定literal `![](images/fixed.jpg)`、caretはその末尾、
   revisionはbefore+1、undoはbefore+1、redo0、dirty=true、read_only=false。
   asset bytesは独立した元JPEGと完全一致、元document fileはabcのまま。
   caller-owned設定のdirectory/nameが実配送されることを出力pathで検証する。
2. undo-conflict: 同frameのPaste→Command+Zで実候補への画像挿入とUndoを起こし、
   OperationRejected(ImageAsset(ConflictingBatch))だけを期待する。
   current/document/historyはbeforeと同一、asset/temporaryは未作成。
   任意の不正offsetをKUCが発行した証明とは呼ばない。
3. publish-failure: 既存assetはold、通常permissionは書込み可能のままuchgを設定。
   親directoryへの実write/syncが通る条件でPasteし、
   OperationRejected(ImageAsset(Io{path=asset,kind=PermissionDenied}))だけを期待する。
   current/history/document file/旧asset bytesとidentity/entries不変、temporary0を検証。
   既存unitで通った実uchgの条件を使い、readonly事前拒否を代用しない。
   既存frame helperのassert panic時も属性を解除する。catch_unwindで解除を先行し、
   解除失敗を隠さず、元失敗と併記する。fixture外のpathやsystem設定は操作しない。

## 画像専用child record

v2 envelopeは既存全fieldに`images`を追加する。imagesはschema、source_bytes、casesを持つ。
source_bytesはJPEG実bytes。新たな暗号/hash依存を追加せず、asset bytesも実値を記録する。
Python標準hashlibが独立fixture SHAと照合する。URI/clipboardの未知データは記録しない。
child上限を超えたら失敗し、上限拡大・case削減・Copy34回の削減で回避しない。

各caseは`NATIVE-SCHEMA.md`の閉じたfield集合を持ち、外部validatorで型/順序/独立期待値を検査する。

- case_id、clipboard_verified、relative source path。
- focus/selection/operation各frameのticket/passes/root identity/binding epochと実AX
  target/focused nodeを結び、順序と一致を確認する。実receiptのrevision/hashも保持する。
- before/afterの本文、byte selection anchor/focus、revision、read_only、dirty、undo/redo長。
- 実diagnostic outcomeをpattern matchして得たkind/variant/path/io_kindと実frame ticket、
  disposition、配送count/sinkへの実sample追記一致を確認する。
- document fileの実bytes前後、assetのrelative path/実bytes前後（不存在はnull）、
  before/afterのentries、既存assetのidentity保持とowned temporary残存0。
- 実ownerのingest/opaque値前後。公開失敗は実asset/parent modeと前後write/sync probe、
  immutable bit/解除後flagsも必須にし、readonly事前拒否と混同しない。

count/hash/booleanの変化だけをhost効果の証明にはしない。本文/選択/履歴/実bytesを照合する。
Copy rootと画像rootを同一と偽らず、各case内のfocus→操作のroot/binding一致を検査する。
diagnostic queueを検査側が先にdrainして配送の代行をせず、実consumerの配達記録を読む。

## 責務別batch

1. Rust test producer: native_copy.rs、native_copy/fixture.rs、receipt.rs、snapshot.rsの
   最小接続とnative_copy/image配下。既存Copy入力/34回/receipt検証を削らない。
   frame/diagnosticsの共通描画・queue検査とCopy成功条件はtest-onlyで分離し、
   画像拒否は保持されたKnownFailureのexact typed outcomeを照合する。
2. Python consumer: app_contract.pyのv2必須化、private画像validator、synthetic parser
   unit fixtureと陰性回帰。synthetic JSONはparser unit専用、native実測に流用しない。
3. 親: 両者のfield契約を一致させ、review済みadmissionの変更/追加pathだけを個別照合。
   新unitは既存vtwo命名に合わせ、app-python-unitsとSDK policyへ新IDだけを追加する。
   旧全ID/field/OS義務を保持し、portable parser unitは三OS必須のP分類を維持する。
   workflowの固定job名`D2 Native Copy`は外部証跡検証の識別子でもあるため維持する。
   このjobのA child v2はCopy34回に加えて画像三caseを必須にする。資格/runner/権限は変更しない。

実装開始前に独立Highでこの境界/schema/資格の再利用を審査する。
source writerを全員止めてからfmt/AST/型/厳格Clippy/既存Python gateを実行する。
qualified runner以外で環境を偽装してsystem clipboard testを起動しない。
実native CIが成功し画像v2が検証されるまで本番transaction受入は未完了。
画像source-leaf/三OS/media結合がない段階で全体互換や公開可能とは報告しない。

## タスク

- [x] 独立Highで設計を確認し、具体的指摘を解消する。Aquinas01a16d48-13a8-7bd2-ba66-0938c2d7c165の初回P1三件/P2一件を両設計書で修復し、最終再読でP0/P1なし。設計判定のみで実装・native成功とはしない。
- [ ] Rust producerとPython validatorを責務分離して実装し、親が統合する。
- [ ] admissionを個別審査し、正式静的/型/unit gateを回収する。
- [ ] qualified native CIで実画像transactionとv2 childを回収する。
- [ ] 全機能/三OS/媒体/公開の残gateを閉じる。
