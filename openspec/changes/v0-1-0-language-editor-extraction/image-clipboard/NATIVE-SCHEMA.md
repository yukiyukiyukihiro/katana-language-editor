# 画像child v2の固定field契約

`NATIVE-TRANSACTION.md`の実装・外部validator間の契約である。
本書の例示値をnative実測の代わりに書き出さない。型とkey集合は閉じる。
既存A envelopeはschema=`kle.d3.app-native-copy.frames.v2`、既存全fieldを保持し、
追加keyは`images`のみ。旧v1、画像省略、余分なkey、duplicate key、boolを整数として使う値を拒否する。

## Images

| key | 型と規則 |
| --- | --- |
| schema | `kle.d3.app-native-image.frames.v1` |
| source_bytes | 実JPEG bytesの整数array。各0..255、bool不可。独立SHA256は`41259c394f52dbd1d34e9c243cec332851a768d9a81ed827947709b83d1e9d6f`、長さ868 |
| cases | 3件、順序は`insert`, `undo-conflict`, `publish-failure` |

## Case

| key | 型と規則 |
| --- | --- |
| case_id | 上記の固定値 |
| source_path | relative literal `input.jpg` |
| clipboard_verified | 実seed/readback結果、true必須 |
| focus_frame | AX Focus後の実Frame、下記 |
| preparation | SelectAll後の実Frame、下記 |
| frame | Paste（又はPaste+Undo）の実Frame、下記 |
| before | 操作直前の実Document、下記 |
| after | 操作直後の実Document、下記 |
| effect | 実consumerの当該frame配送、下記 |
| files | 実FSの観測、下記 |
| settings | 実owner viewの観測、下記 |
| cleanup | `{immutable_during: uint|null, immutable_restored: uint|null, fixture_closed: bool}` |
| failure_condition | publish-failureだけ下記の実OS条件、他はnull |

cleanupのfixture_closedは明示TempDir close成功後にtrueとする。
publish-failureだけは実statのimmutable_duringにUF_IMMUTABLE bit2が必要、restoredは0。
それ以外は両flags=null（属性を測定したと偽らない）。

### Frame

閉じたkey集合: `ticket`, `passes`, `root_identity`, `presentation_revision`, `state_revision`,
`binding_epoch`, `consumed_once`, `event_cardinality`, `record_hash`, `accessibility_snapshot_hash`。
追加keyは`target_node`、`focused_node`（実AX node IDのu64）。両者は一致する。
整数はu64範囲（cardinalityは正）、consumed_once=true。root/hashは非空String。
KUC hashはopaque値として保持し、未公開algorithmや桁数をconsumer側で決めない。
focus_frame.ticket < preparation.ticket < frame.ticketとし、root_identity/binding_epoch/
target_node/focused_nodeは同case内の三段階で一致する。
rootのstate_revisionを文書revisionと同じだと仮定しない。
この有限native fixtureの画像三段階はpasses==1を要求し、最後のpassを操作passと
無条件に読み替えない。eguiのpass上限や入力処理を変更して1に揃えることは禁止。
実行で複数passとなった場合は失敗を保持し、操作passと実receiptの明示結合へ設計を拡張する。
既存Copyとfull Storybookの複数pass検査は削減・無効化しない。

### Document

閉じたkey集合: `text`, `anchor`, `focus`, `revision`, `read_only`, `dirty`, `undo_len`, `redo_len`。
textはString、anchor/focusはUTF-8 byte境界の整数、revision/履歴長はu64、flagsはbool。
beforeはabc、anchor0/focus3、read_only=false/dirty=false/undo_len0/redo_len0。
insertのafterは`![](images/fixed.jpg)`、anchor/focusはliteralのbyte長、revision=before+1、
dirty=true、undo_len1/redo_len0/read_only=false。拒否2caseはbeforeとafterが全field一致。

### Effect

閉じたkey集合: `kind`, `disposition`, `frame_ticket`, `outcome`,
`delivered_before`, `delivered_after`, `sink_before`, `sink_after`。
kindは順に`applied`, `image-conflict`, `image-permission-denied`。
dispositionは順に`observed`, `known-failure`, `known-failure`。
frame_ticketは実DiagnosticRecord::Effectのframe値で、frame.ticketと等しい。
outcomeは`{variant, path, io_kind}`。順に`{applied,null,null}`、
`{image-conflict,null,null}`、`{image-io,"images/fixed.jpg",permission-denied}`を要求する。
pathは実typed errorのpathをfixture rootから相対化して検査する。
delivered_after=before+1、sink_after>before、全数値u64。
実DiagnosticRecord::Effectのframe ticket一致とexact typed outcomeでkindを決める。
KnownFailureの保持は正常。Copyのassert_drainedを緩和せず、画像専用の検査入口では
同じrender/poll/receipt/consumerを用い、期待したKnownFailureとqueue空を確認する。
任意Err許容、notice消去、検査側のeffect drainによる代行は禁止。

### Files

閉じたkey集合: `document_path`, `document_before`, `document_after`, `asset_path`,
`asset_before`, `asset_after`, `entries_before`, `entries_after`, `asset_directory_before`,
`asset_directory_after`, `identity_before`, `identity_after`, `temporary_count`。
document_path=`a.md`、document bytesはいずれも[97,98,99]。
asset_path=`images/fixed.jpg`、bytesは整数array又は不存在null。
entriesはsink以外の実fileのrelative pathを再帰的に列挙したソート済unique array。
必ずa.md/input.jpgを含み、空directoryはasset_directoryのboolでも確認する。

- insert: asset_before=null、asset_after=source_bytes。entries_afterはbeforeへassetを一個追加した集合。
  directoryはfalse→true、identity_before=null/afterは実(dev,ino)二整数array。
- undo-conflict: assetは両方null、entries全一致、directoryは両方false、identity両方null。
- publish-failure: assetは両方[111,108,100]、entries全一致、directoryは両方true、identity前後一致。

temporary_countは実FS比較から求め、全case0必須。Rustでも全file bytesの差分を照合し、
insertの予定asset以外の変更や、拒否時の空images directoryの残存を拒否する。

### Failure Condition

閉じたkey集合: `asset_mode`, `parent_mode`, `parent_probe_before`, `parent_probe_after`。
実modeの型はu32。assetはregular file、parentはdirectory、両者のwrite bitが非0。
両probeは親への実write/syncと明示temporary close成功を表すtrue。
前後bytes/実dev+inoとcleanupの実immutable flagsも併せて検査する。
これらは失敗条件の証拠であり、内部persist到達を直接計測したtraceとは呼ばない。

### Settings

閉じたkey集合: `ingest_before`, `ingest_after`, `opaque_before`, `opaque_after`。
ingestはいずれも下記に完全一致。opaqueはいずれも[7,"keep"]。

```json
{"image_save_directory":"images","image_name_format":"fixed","create_directory_if_not_exists":true,"opaque":[1],"show_confirmation_dialog":{"opaque":true}}
```

## 検査の独立性

Pythonは上記literal/独立JPEG SHAから検証し、producerのafter値をexpectedへコピーしない。
既存Copy34件/全negative unitを維持し、新caseの各field欠落・型・値・順序・before/after
整合・disposition・画像改変・path改変・未知key/旧schemaを拒否するunitを追加する。
synthetic childはparser unit専用と明記し、実FS/実clipboard/実入力の代用にしない。
元65536-byte上限で全体serializeして検証する。サイズに収まらなければ失敗として設計へ戻す。
このrecordだけではsource-leaf/三OS/mediaの最終結合を閉じない。
