# Exact Branch Execution / Support Relations

## 対象と境界

既存File6の認証済みtyped programを、既存branch scopeの実siteへ接続する。
既存collapse_relation/collapse_stageは再利用し、汎用分類engineや別要件台帳を作らない。
最初の対象はfile.open_file_current_workspaceの実call chainと、同file内のexactな
cfg(test) module/test/for siteである。source-onlyのprivate checker変更であり、
汎用UIはKUC、中立編集ロジックはKLE、文書状態とI/Oは非公開hostの責務を維持する。

原T2 unbound7659、structured182、tab22/未評価160、参照8/12site、
全identity/順序/hash/理由とhistorical10集合を保持する。160を全mapper未対応数としない。
新leafが既存182に無ければ旧集合を膨らませず、このcutではOpenを保持する。

## 認証と分類

- 元のvalidated_source_bytesと同じfresh検証一回から、sourceとbranch siteの
  sealed private borrowed viewを作る。異なるcatalog/source/bytes/branchesの流用を拒否する。
  SDK/FS/nonce/root/全sourceの元検査順序と回数を変えない。追加の二重検証だけを避ける。
- 同operationで全再導出したchecked CDを保持し、JSONのproofをauthorityとしてparseしない。
  private関係は非Serializeで、外部constructor/Default/Deserializeを設けない。
- 列の単位を推測しない。scopeと同じnative syn Spanから元UTF-8 byte rangeを導出し、
  CDのspan_domain/bytes/owner/kind/raw/file/excerpt SHAへexactに結ぶ。丸め・0/1補正はしない。
- path/symbolは候補の入口だけとし、各node/guard/元call chainとrequirement occurrenceの
  完全identityを結合する。method全体や未知の枝を一括supportへ分類しない。
- 認証したinput/effect経路でも実行証拠が無ければExecutionRequired。
  拒否・workspace None・cancelを無効果supportへ落とさない。
- exact test補助はTestSourceSupportOpenで、要件リンク不足を隠さない。
  source上のtest存在は、実行・実入力・効果の証明ではない。
- 未reviewの枝は元raw locator付きOpenを保持する。実行完了フラグを発行しない。

## 実入口

canonical reference contextから同じsealed viewをSourceParentsへ借用し、assembleで
全raw recordの関係を導出する。source_completeness_with_referenceはfinal bindingと
parent tuple、元raw全field/順序、再構成全row/資格の一致を実際にrequireする。

旧require_binding/require_bytes/require_sdk、全global incomplete拒否を維持する。
wire v2/v11、pretty+LF、Registration旧4field、HostEffect v1/NoHostは変更しない。
親hashと二重binding照合は必要な比較を削らず保持する。共有は同一immutable入力の
純AST/index/chain計算だけとし、認証/受理/Errのcacheを作らない。

## 実装と検証順序

1. private view/tokenとFileCurrentのexact接続を、既存ownerへ最小差分で実装する。
2. 元16テストを保持し、CD新helperへ直接到達する4対照を追加する。
   genuine positive後のcall欠落/byte view欠落/foreign node/foreign guardを拒否する。
   旧family再構成が先に拒否する対照だけで、新helperの正しさを主張しない。
3. sealed viewの正例後、4入力の各同値clone、同先頭の短いslice、NotCapturedの
   6対照をprivate unit1件で実require_inputsへ渡し、全て拒否する。
4. genuine baselineのFileCurrent6 siteとtest-for1 siteの実raw membershipを照合する。
   未成立ならそのまま失敗を回収し、skip/別枝/架空ID/期待値の縮小で救済しない。
5. workspace厳格lint/正式AST、旧1308 IDと新21 IDの完全なcompiler列挙を照合する。
   1329件は実列挙前の予定値であり、実行成功ではない。
6. genuine positive-first、新21件、元上位正負/14改変、collapse attach/select、
   HostEffect v1/NoHost、SDK fresh、全wire/raw/counter/historical10集合を検証する。
7. 最終全PCは全targetを失敗時打切りなしで回収し、完全な前後source SHAを照合する。
   同cold起動/import/readiness 0.5秒、coverage、三OS実入力/media、正式公開前gateは別途維持する。

全7659のsource assessment、参照、mapping、input/effect/profile/nativeの残差は別々に保持する。
この限定cutで全source閉包やrelease成功とはしない。KatanA #336は公開後の別件のままとする。

## FileCommands の dispatch 投影（12/27）

- 6つの登録と各呼出先・二次dispatchへのfallback・継続を検査した同じCDから、
  検証済みmatch armのパターン全体と本体を取得する。識別子の位置で代用しない。
  共有armに含まれる別アクションの入力・効果まで成立したとは扱わない。
- 一次4組と二次2組のdispatchは、別要件のファイル単位の参照で全てT2に既結合。
  例は `preview.slideshow-hover-highlight` と `view.command-toggle-split`。
  認証済みscope全体へ12箇所を照合し、未結合への混入・T2の欠落・位置と抜粋の相違を拒否する。
  元のraw件数・順序・内容を変えず、別の非公開表でFileCommandsの出現とExecutionRequiredを結ぶ。
  `verify-295.log` では一次8件をrawと予想し、実測6件に対して14件を要求して失敗。
  6件と12件の独立照合に加え、各siteの欠落、別の出現、位置と本文の改変、同じ関数を呼ぶ別armを検査する。
- FileCurrentの旧6箇所、テスト補助1箇所は独立に維持する。
  入口の照合と、handler内のguard・terminal・host effectの全件検証を区別する。

- `sdk-parts-1227/retry-311.log`：固定SDK・埋め込みの両入力で6コマンドの
  パターンと本体12箇所が一致。欠落・別の出現・位置と本文の改変・別armを拒否。
  KAL 7+1件、関連25件（D2等を含む）が成功。対象21ファイルは
  `sha311.log` と再照合済み。方法変更による時間短縮の主張はしない。

## 現ワークスペースのファイル選択（12/27）

- `file_open.rs` の検証済み `pick_file` と `file_result` を使う。
  CDの呼出し連鎖、継続、原本、型付き所有者、親arm、byte位置を同じ判定に渡す。
  `raw318.log` の旧診断は対象位置を調べるためだけに使用。分母は現行T2と異なる。
- 条件・then・returnの3箇所（157〜161行）、Picked・現在の操作・Cancelled・Unavailableの
  各パターンと本体8箇所（174〜187行）。利用不可だけが代替ダイアログを予約し、取消は空のまま。
  新規workspaceと既定処理の4箇所（175・181行）は現workspaceの実行義務に含めない。
- `sdk-parts-1227/lint-dialog-334.log` の `current_file_dialog_only_binds_guard_and_current_outcomes`
  で固定SDKと埋め込みの行が一致。取消本体の欠落・重複・本文改変を拒否した。
  raw全7,659件の順序・内容を変えず、実入力が必要な6+11箇所とテスト補助1箇所を区別。
  上記dispatch 12箇所は既結合の別集合。実入力の完了数や正規mappingの完了数ではない。
- `file_current` 経由の `file_temporary`（57〜64行）は無効ファイルと親ディレクトリなしの
  同一本文のreturnをif/let-elseの親・呼出元で分離。新規workspace直接呼出しやdropは代用不可。
  `temporary-342.log` で両原本の6箇所と欠落・重複・改変拒否を照合。実行義務23、補助1、入口12。
- `a9c27b19` でworkspace_resultの各patternと本文の6箇所をT2に結合。181行Pickedは
  handle_open_explorer、182行Cancelledは無操作、183行Unavailableはpending設定後pick_directory。
  workspace_armsを共有し、dialog_childで対象guard直下の式を限定。byte位置まで両原本で照合。
  `workspace-358.log` で欠落・入替・異なる本文を拒否。既結合の入口12と合計18。
  rawの実行義務23・補助1とは集計を分け、三OSでの実入力済みとはしない。

## 追加の結合対象と同一位置の分岐（12/28）

`sdk-parts-1227/catalog-363.json` は旧run 42821196888の診断。現行T2の分母・受領書ではない。
固定KatanA 4f6a6287 の470ファイルと旧11,065件で、抜粋および
`branch_catalog/record.rs` のfile・symbol・span・kind・condition・incoming edgeに基づくIDが一致。
内側属性 `#![cfg(test)]` も照合。通常の本文とcfg述語を区別する。
位置だけでは10,634通り。kindとsymbolを加えてもcfgの50組は同じで、辺IDまで含めると重複0。
`clipboard.rs` のinit_arboard（147〜150行、旧edge:021385と021386）も2件として扱う。
旧IDをハードコードせず、現行の同じ認証済みscopeから派生した枝と辺を照合する。

`guards-361.json` の12メソッドはCDの本体SHAを照合し、下記の134箇所を特定。
`reject-364.json` は旧カタログと再照合し、位置、辺、種別、抜粋、分岐IDの改変と別辺への交換を
各134件拒否した補助診断。現行の正規入口での改変拒否や入力・描画の成功とは扱わない。

|CD program|対象数|照合する経路と結果|
|---|---:|---|
|primary|5|10行headlessの条件・予約・native呼出し、50行activeの有無と閉鎖。別のCloseDocument(idx)を混ぜない。|
|workspace_begin|4|既存workspaceを保存する条件と、旧読込tokenがある場合の中止。|
|workspace_finish|2|復元・適用後のpendingファイルを一度だけtake。Someだけ選択し、Noneで選択を作らない。|
|close_workspace|0|分岐なし。保存からworkspace・文書・グループ・検索の初期化までを別に検証する。|
|save|14|activeなし、未変更、仮想パス、保存失敗の終了を区別。成功時のHTML更新と診断更新を結ぶ。|
|select_document|32|親展開、既存・新規、画像置換、読込失敗、背景読込とactive、検索・表示・診断を区別。|
|close_document|9|確認設定・範囲・dirtyの短絡、pin拒否、確認待ちと強制閉鎖。|
|force_close|10|有効idxだけ除去し、グループ・履歴・診断・activeを更新。範囲外でも保存呼出しを落とさない。|
|restore|8|空履歴、再選択、pin再適用、並べ替え後のactive再検索、保存。|
|session_restore|12|復元無効、設定・旧cache移行、同一workspaceの旧タブと別workspaceの空復元。|
|session_apply|20|メンバー整理、空集合、active読込の成功・失敗と非active、表示更新、設定保存失敗。|
|persist|18|設定保存、workspaceなし・一時ルート、global保存、JSON変換と永続化失敗を別扱い。|

- close_document:189、restore:157、session_restore:45 は `if` と `logical_and` が同じ位置。
  `case3.log` で各位置から片方を抜く全6通りと、両種別の交換・条件・位置改変を拒否。
- document.rs:77 の `Ok(d) => d` は行番号と本文検索だけでは変数を識別できない。
  patternと本文を同じarm直下の異なる位置に束縛する。現行T2とrawの所属は旧runから推定しない。

## 12/29: 現行の結合と旧原本の照合

証跡は `tmp/acceptance/resume-20261120/kle-1229/`。同じ数字でも次の2つの母集団を混ぜない。

- `proof2.log`、`case3.log`（`9eee8bac`）: SDK・埋め込み両経路で、認証済みのCD、枝と流入辺、T2から再構築。
  上表134件は既結合134、raw 0。各操作に別々の入力・効果の検証義務を付ける。
  呼出し側の23件や補助1件は移動しない。動的検証の成功でも正式T2の発行でもない。
- `retro.log`: 旧 `current-source-binding-selection-audit.json` の未結合7,659件。
  359ファイル、(file, symbol) 1,085組。全抜粋SHA一致・重複IDなし。前記134件との交差は0。
- `roles49b.log`: うち `file_open.rs` の49件は固定版の各行範囲で抜粋が一意。
  ファイル、所有者、位置、種別、条件、流入辺から元IDを全件再現。
  cfgだけは属性全体の位置と正規化した述語を使う。テスト用のfor式と本体を一括認定しない。

|旧原本の位置|件数|必要な入力・結果の区別|
|---|---:|---|
|45–51、57–63、157–160、174・178・183・184、216の式|24|現行対象の23義務と補助1に相当。旧IDで現行の証明は発行しない。|
|75–76、78–79、82、85|10|dropの絞り込み後0件はreturn。workspaceなしは先頭を一時workspaceで開き、2件目以降だけ順に保留。既存時は複数選択へ。|
|109、114–115、135–139|9|非ファイル時の短絡、拡張子の有無、変換不可、空拡張子設定、大文字小文字の無視、重複の除外と追加順。|
|175、181|4|Pickedの新規workspaceとその他のaction。patternと本文は別。既定の空処理を取消やUnavailableへ寄せない。|
|192、216の本体|2|テストモジュールのcfgとループ内の両assert。補助の候補に限り、呼出しや入力の成功とは扱わない。|

後半25件は現行の認証済み経路への結合が未完。旧診断から本番の実行要否を決めない。

### 旧診断の7,659件を固定版から再現

`origins.log` と `branch-origins.json`（SHA256 `2f33593932d4d7dd8b030c1326874931533306c56c2a46454a2f9a0a8c12d46e`）。
`reconstruct.cjs` は旧診断に記載された359ファイルのSHAを固定Gitオブジェクトと照合し、
文字単位の列、属性範囲、条件、所有者、種別、診断中の流入辺IDから全IDを再計算。
同じ抜粋が複数ある131件の別位置151通りと、各行の位置・条件・種別・所有者・辺IDの改変を拒否。
これは辺IDの整合であり、元の呼出し経路を認証したものではない。

- 旧診断のprofileは空。明示的な `cfg(test)` 114件と `workspace/tests.rs` の
  `document_extension_detection_is_shared_with_visible_files` 内の2件はテスト補助候補。
  残り7,543件にも実行要否を確定できるprofileなし。テストの実行・本番経路の除外を意味しない。
- 旧run 42821196888とは同一IDが0件。ファイル・所有者・行範囲・種別・条件で
  1候補7,556件、複数17件、cfgの空白差72件、同位置なし14件。別run由来のprofileで補わない。
- 正規の次段では同一候補のscopeから分岐と辺の両方を再構築し、実行義務・補助・未解決の根拠を個別に保存する。

### file_open の残る25箇所（12/30、旧診断の位置照合）

`kle-1230/route25Aligned.log` は上記原本の49箇所のうち、既存の23義務・1補助に含めなかった
25箇所を ordinal、ID、列範囲、流入辺まで照合した。原本の5ファイルは固定GitとSHA一致。
ID材料6項目の各改変150件、欠落・重複・別ordinal・位置交換100件を拒否。現行T2の資格は変更しない。

- **ドロップ10箇所**。固定 `shell_ui/shell_ui_update.rs:51` から `dropped_files.rs:10-14` へ。
  入力を絞り、空または予約済みなら予約しない。76行のnative actionによる上書きも区別する。
  `dispatch_secondary.rs:17-18` を経た `file_open.rs:74` で再度絞り、全件消失なら何もしない。
  workspaceなしなら一時ルート用の先頭だけを渡し、残りを順に積む。ありなら
  `process_document.rs:170-175` で先頭をactiveにし、残りを積む。両方とも
  `shell_ui_update.rs:54-55` で後続フレームに1件ずつ非activeで選択する。
- **ファイル判定9箇所**。109行の非ファイル短絡1、114-117行の拡張子分岐4、
  135-142行の追加と重複除外4。非UTF-8の拡張子は拡張子なしと同じ枝。
  空文字を候補に含める判定とダイアログでの空文字除去は別の結果になる。
- **受け側4箇所**。固定版の全Rustファイルで `PickOpenFileInNewWorkspace` の明示参照は
  定義1・match 3だけ。175行の新規用分岐を別variantの `OpenFileInNewWorkspace` で満たさない。
  181行の既定動作も取消と分ける。生成経路未確認は到達不能の証明ではない。
- **テスト補助候補2箇所**。192行のcfgと216行のループ本体はそれぞれ別の辺。
  検証済みの反復対象式で本体内の2つのassertの実行まで証明しない。
