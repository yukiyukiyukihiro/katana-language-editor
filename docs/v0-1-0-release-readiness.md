# KLE v0.1.0 Release Readiness

## 2026-12-31 現行の公開対象と互換性判定

**v0.1.0は未公開です。** 公開対象は `katana-language-editor` 本体と
`katana-language-editor-egui`（KUC経路）の2クレートです。`katana-language-editor-floem` は
既に `publish = false` の開発用crateで、非推奨・公開対象外として別途追跡します。

Floem単独では、macOSの固定依存で `wgpu27` → `wgpu-hal` → `block0.1.6` に至る
static of uninhabited type の将来互換性警告があり、[Floem #1086](https://github.com/lapce/floem/issues/1086)
で追跡中です。過去の記録と実装は保持しますが、Floemの警告を合格扱いにはしません。
上流解消後にFloemを別途再評価します。

公開前の `just release-compatibility-check` は全workspaceを対象に実行し、公開対象と全非Floem経路に
当該依存の警告がないことを確認します。Floem単独のこの既知警告以外に、未知の警告または検証失敗が
あれば不合格です。全体検査とFloemの警告報告は残し、実IME、D2、レビューおよびその他の公開ゲートは
変更しません。

## 2026-11-20の再開検証

**未公開。部分検査の成功を全機能・三OS受入の成功に置き換えない。**
最新ユーザーAGENTSの許可モデルへ移譲する。Sparkが起動不可のため実装はLuna、
複雑設計・レビューはTerraを使用する。

### 2026-11-21 中断時点

再開手順とログの位置は [v0.1.0 再開メモ](v0-1-0-resume.md) に記載する。

- `branch-cut1-static-6`: 厳格lint・正式AST・linterに合格。旧1308件を全保持し、
  新規21件を加えた1329件をコンパイラ出力で照合した。検査前後の2964入力は一致。
- `branch-cut1-execution-1`: 固定SDK/embedded正例で実行必須6箇所とテスト補助1箇所を
  区別した。16件中15件・sealed view対照1件が成功。検索経路の入力不足1件と、同文の
  returnを区別できなかった直接対照4件の失敗ログは保持する。
- `branch-cut1-fixture-replay-1`: 同じ失敗5 IDを修正後に再実行し全て成功した。
  検査前後の2964入力は一致。検索補助の母集合22/160と固定hash、真正6siteの条件を維持。
  全1329件の実行は未完了であり、三OS実入力・媒体結合の成功には数えない。
- 元の同一cold起動からimport・応答判定まで0.5秒以内の結合条件は維持する。
  v0.1.0は未公開。Storybookの残る通常テスト失敗、将来互換性警告、全PC、三OSの
  正規証跡と公開前検査は未完了。KatanA #336は公開後の別件。

### 最新の回収結果

- `file-family-static-4`: FileCommands全6件のAB/CD/EFをactiveへ統合し、workspace厳格lint・
  linter298単体/2結合・正式ASTが実0。全2929入力の前後SHAも一致した。
  compiler列挙は旧1262件を全保持し、新46件を加えた1308件に完全一致した。
  新規64/既存25以外のPC変更・削除はなく、既存診断helper・固定pin・合格済みfixtureを保持。
  統合後の可視性/Syn API/共通プロセス起動/定数名/型変換/let-chain修正は別cutで再検証した。
  この段階では新46件の動作や全PC・三OS・公開前検査の成功を主張しない。
- `app-after-dependency-1`: 更新後の通常446件は432成功/14失敗、1043.41秒、ignore0。
  native1件は既存の別必須工程で未合格。1680入力の前後SHA一致は実0。
  `failure-domain-audit.json`で前回と失敗14 IDが完全一致し、追加失敗/回復各0を確認した。
  正式通常入口を変更せず回収した結果であり、App全体やnativeの合格ではない。
- `boundary-policy-2`: workspace厳格lint、linter298単体/2結合、正式ASTが実0。
  全2865入力の検査前後SHA一致も実0。許可は正規KUC観測DTOと既知phaseに限定し、
  raw/closed/sealedの描画・偽alias・foreign・未知member・escape拒否を保持した。
  `boundary-repair-1`のHostは1454成功/9失敗、全1463件、205.31秒、ignore/filter各0。
  結合47/doc8件は全成功。直前cutから失敗9 IDの増減はなく、旧IMEの同root Undoは回復済み。
  新sealed IME/AX Undoの失敗は残る。正式全体・三OS・公開の成功ではない。
- `source-repairs-and-idle-1`: 元PC6失敗の同ID再実行が全成功し、解析21unit・旧typed2件・
  診断3件・profile6件・真正embedded/提供SDK正例後の全14改変拒否も成功した。
  compiler listingは1262件で、元1236件を全保持して追加26・欠落/重複0。
  上位検査2185.31秒は以前の2180.72秒に対する高速化を示していない。
  batch自体のlinter/AST/Host失敗は保存し、限定成功を全PC成功へ置換しない。
  FileCommands全6件の統合と、失敗時打切りなしの全PC再検証は未完了。
- `parity-full-source-1`: PC本体1190件中1184成功/6失敗、ignore/filter各0、11983.75秒。
  coreは単体165・結合9・doc43の217件が成功。2845入力の前後一致も実0。
  Cargoの失敗時打切りで未実行だった参照入力46件は、同一2845入力のまま別工程で全件成功。
  旧1122+46件の全IDを保持し、現在1190+46件への追加68・欠落/重複0を確認した。
  6失敗はNotCaptured親fixture、異なるprofile入力の比較、役割参照母集合の差、
  元の欠落anchor/scope/未結合理由の診断欠落3件。期待値を緩めず修復・再検証する。
  全PC成功、三OS、公開前検査の合格ではない。
- `normal-unit-path-syntax-1`: 正式main1613件成功、failure/error/skip各0、317.884秒。
  元の同一起動/import/readiness 0.5秒を維持し、後続cleanup9/builder17/resolver/
  relevant-git/tracked-link/sdk-aliasと626入力の前後一致も実0。旧1939割当を全保持して
  新12件のみ追加した。独立レビュー済みの純粋な文字列形式判定だけを有界再利用し、
  ファイル実体・hash・profile通知・回収は省略していない。
  直前の`normal-unit-formal-repairs-2`（1601件中2失敗）は過去の失敗として保持する。
- `host-full-after-notification-1`: 元のHost全件入口で1453成功・9失敗、全1462件、
  ignore/filter各0、215.24秒、1658入力の前後一致実0。
  `app-full-after-notification-1` は通常446件中432成功・14失敗、1131.65秒、ignore0、
  別義務native1件がfiltered。1658入力の前後一致実0。前回17失敗のうち媒体writer失敗後Undo・
  元I/O保全・pass間stale拒否の3件が成功し、新規失敗IDは0。nativeの未合格も保持する。
- 行番号二重通知2件とsubmenu AX欠落3件は公開KUC 0.6.1のソースと
  既存Open Issue #128/#129の内容へ対応した。別のpopup3件・IME後Undo1件も含め、
  全9件を単一の上流原因へ読み替えない。IME診断の実エラーはMissingObservation。
- 通知の限定23件、HostEffect検査167件、固定inventory wire関連41独立件、
  元の固定SDK保存診断4件、kle-linter単体272/結合2件はそれぞれ成功を回収済み。
  これらは別cutであり、現在の全workspace・正規三OS・公開前検査の合格ではない。
- 28直接依存の読み取り調査を回収。registry27件中25件に最新stableと一致するlock版があり、
  egui/eframe最新0.37は公開KUC 0.6.1の0.36系UI型と単独では接続できない。
  固定gitのFloemは現在のupstream HEADと一致。推移依存の全調査と移行後検証は別途必要。
- 公開済みの推移依存29件を既存update-safeで更新。727 packages中29 version変更・
  参照のみ3件・未レビュー変更/追加/削除各0、registry checksum一致、Cargo.toml不変を確認。
  更新後PC Clippyは成功したが、全workspace/Host/App/native検査の合格ではない。
- `source-reference-integration-4`: 厳格PC Clippyと真正embedded/SDK正例先行の上位検査1件
  （2180.72秒）、source由来profile正負2件が成功。元byte改変・空理由・12辺欠落・
  foreign/duplicate拒否を保持。populationは2成功/1失敗で、前後1418入力は一致。
  新testがfamily全50件と既存selectorの22件を混同したため、既存22/160とidentity集合SHAを
  変えずにpredicateを修正した。cut5でpopulation3・source profile2・固定dispatch pin1と
  PC Clippyが成功し、1418入力の前後一致も実0。全canonical/nativeは未合格。
- `sealed-ime-integration-3`: 287単体/2結合・正式AST・workspace厳格Clippyは実0。
  UFCS/alias/関数参照の拒否を追加し、旧idle全文を保持して新IME/AX検査を別IDで追加した。
  Host root15件は13成功/2失敗、2826入力の前後一致実0。元MissingObservationは未修復。
  新caseは日本語確定後の本文・選択・履歴1件・disk不変の検査後、Undoで失敗する。
  実観測は開始FocusedEditable/Someから失敗後の現在root Unfocused/Noneへ変化している。
  現在rootのBeforeInput viewをAfterInput証拠へ転用しない。KUC #160は読み取り再確認でOpen。
- workspace Clippyの成功はCargoの将来互換警告ゼロを意味しない。Floem経由の
  wgpu27/metal/block0.1.6にuninhabited staticの警告があり、既存公開前ゲートは未合格。
  公開済み修正を調査中で、警告抑制・対象除外・report削除では回避しない。

### 以前の追加回収

- `notification-host-source-cut-6`: check実0、通知19件・selection分類1件・idle2件・
  元のstale/media/io/Bold各1件成功。Host/app/core/Cargo全1654fileの検査前後一致も実0。
  元のincomplete検査はContractCheckのSaveHistory InvalidObservationで実101のまま。
  workspace lintはPC generation helperの寿命指定、ASTは責務規模と新規テストの描画重複で失敗。
  これらを修復中であり、全件合格・公開可能とはしない。
- Activeのworkflow限定検査は固定Python3.14.3で実261件成功・failure/error/skip各0。
  失敗したstructure検査を除外せず、不足していたRust helperを実装して同じ集合を再実行した。
  旧201件と新規portable60件を維持し、Windows実junctionは専用OS義務のまま保持する。
  正式cold全件・Windows実行・三OS証跡・collection admission更新は未完了。
- `workflow-active-rust-verify-1/2` はいずれもsource前後一致実0だが、コンパイル実101。
  寿命指定と型接続を修復して再検証する。まだRust全件成功やworkflow正式採用ではない。

以下は過去のcutの記録であり、その中の「最新」「実装中」は当該cut時点を指す。
現在の成否は上記の回収結果と後続の検証ログで判定する。

- `active-file-save-source-cut-4`: 統合後の通常11件・元SDK診断4件・多重度2件が成功し、
  厳格PC Clippy前後とRust/Cargo source2794fileの前後一致も実0。
  内部参照範囲の取り込み不足で失敗したcut1-3は保持した。全PC・保存実行・nativeの合格ではない。
- 通知だけの観測をlive stateへ先行確定する案は、設計レビューのP0指摘により採用しない。
  同一候補状態で通知と観測を一緒に準備・確定するprivate経路を実装中。
  元の本文編集・Undo/Redoの完全ペア、receipt、source、rollback条件は維持する。
- ランナー準備版の旧検証基盤3fileはactiveの修復済みbytesへ同期した。
  `host-workflow-complete-python-6` は元14module/201件を保持し、実261件成功・0失敗/error/skip。
  Mainも1933登録・旧1872割当完全保持・新規explicit6箇所の有限入力を再照合した。
  admissionやworkflowをまだactive採用しておらず、三OS実行証跡ではない。
- 保存処理SourceDraft `file-save-complete-verify-16` は厳格Clippy前後実0、
  通常11件・元の実SDK診断4件・親記録の多重度2件の17件が成功した。
  KAL component2のテストhelper347行指摘は責務分離で修復中。
  コピー元の旧baselineに別2指摘もあり、fixture全AST合格やactive統合とはしない。
- 最新限定cut `history-idle-verify-2` はcheck、idle新規2件、元の古い投影拒否、
  実Boldが成功した。媒体writer失敗後Undoと初期focus後のundo0は失敗が残る。
  厳格lintはoptional観測pairの型複雑度で失敗し、ASTも未合格。
  helperの成功を元の実経路の成功へ読み替えない。incomplete検査はContractCheckの
  SaveHistoryがInvalidObservationとなる実失敗を保持した。
- `terminal-rootguard-verify-11` はHost1441成功/8失敗、Storybook通常429成功/17失敗。
  Storybookの通常446件とは別にnative1件が必須分離されており、447件全成功ではない。
  このcutの厳格lint/ASTは成功したが、後続修正cutの合格へ流用しない。
- `host-workflow-complete-python-5/result.json` は261件成功、失敗・error・skip各0。
  旧14module/201件と準備版全Pythonの検査前後source不変を確認した。
  inventory1933行/620sourceは解析可能だが、active登録・Windows実行・三OS証跡は未完了。
- `terminal-rootguard-verify-10`: 厳格型検査実0、元の実Bold/Undo/Redoは1件成功。
  元の書式整形/UndoテストはInvalidObservationで失敗した。後続全件は未実行。
  入力列・期待値を変えないLLDB診断3では、復元要求のframe16が入力前
  FocusedEditable、入力後Unfocusedでsnapshot無しと観測された。
  phaseとframe番号は一致している。診断コマンド実0はテストの実101を覆さない。
  フォーカスやsnapshotの真正性をKLEで偽装せず、責務境界に沿って修復する。
- ファイル保存SourceDraft `file-save-complete-verify-8` は厳格Clippy実0・通常9件成功、
  診断4件は1成功/3失敗。SDK正例の親記録重複拒否を修正し、重複を削除しない
  多重度込みの完全比較と追加・欠落拒否を再検証中。activeには未統合。
- 統合済み文書更新処理の `active-source-verification-1` は厳格PC Clippy実0。
  文書更新10件・宣言6件・Direct-originガード7件・正式ASTは実行中。
  過去の1122件成功を、この統合後sourceの全件成功へ読み替えない。
- 最新の通常Python正式検査 `normal-unit-source-registered-attempt-1.log` は実0。
  主1535件は失敗・error・skip各0。cleanup/builder/resolver/relevant-Git/
  tracked-link/SDK-aliasの後続工程とsource admission再照合も完了した。
  同じcold起動・import・応答の0.5秒条件を維持した結果であり、過去の失敗ログは残す。
  これだけで過去の不安定要因を特定・解消したと主張しない。
- 最新rootguard `verify-7` はcheck/lint/ASTと限定15件が実0だったが、
  全Host1435成功/10失敗、全Storybook401成功/45失敗で実1。
  Direct Hostの既存2件は `direct-host-scope-verify-2` で修復を確認した。
  追加のUI拒否2件・origin2件も成功したが、productionの未使用helper警告が残り、
  全件と厳格gateの再合格は未完了である。
- prepared workflowのMain再検査 `host-workflow-complete-python-3/result.json` は
  241件成功、失敗・error・skip各0。旧14module/201件のsource不変を確認した。
  239件に追加した新testは2件であり、workerの244件という報告は採用しない。
  activeへの統合、Windows NTFS、三OS実行、公開証跡はまだ未完了。
- `pc-full-after-host-plan.log`: 親実0。PC全1122件と固定原本の参照入力46件が
  成功、0失敗・0ignore。後続のUI/native/公開条件の合格ではない。
- `terminal-rootguard-verify-2/exits.tsv`: 元の末尾Undo exact 2件は成功したが、
  workspace/standaloneの実入力テストでstack overflow、厳格lint/ASTで失敗した。
  `verify-3` は分割helperの寿命指定不足で型検査に失敗し、後続gateへ未到達。
  実rootのテスト保持・private Hostのdev専用counter fixture・寿命指定を修正し、
  `verify-4` で再検証中。stack上限・入力・期待結果は変更していない。
- `cold-start-performance-prepared/main-type-split-1/result.json`: 24件中23成功・
  1失敗、実1。8sourceの検査前後SHA一致。コードレビューP0/P1なしでも、
  同じcold起動から0.5秒以内の応答条件は未達である。
- 前提緩和の推奨を撤回した。cold起動・import・応答判定を別試験へ分けること、
  期限延長・warm child・skip・成功までの再試行では、この失敗を通さない。

| 対象 | 今回の実測結果 | 残る作業 |
| --- | --- | --- |
| 通常Python | `normal-unit-frozen-attempt-1.log` は実0、主1532件成功。その後の `normal-unit-after-thread-budget.log` は主1532件中8失敗、エラー・skip各0、全体実1。 | cold起動・import・応答判定を同じ0.5秒内で行う条件は、ユーザー回答により維持する。期限延長・試験の置換・再試行では通さず、処理負荷を修正する。 |
| host-effect plan | AST指摘の修正後、`host-effect-plan-after-ast-fix.log` は対象13件成功・0失敗・0ignore、厳格PC Clippy実0、親wrapper実0。検査前後の対象source SHAは一致。 | 限定component検査であり、真正4入力のCLI正常系・hosted実行・三OS受入ではない。 |
| 同frameの末尾Undo | `terminal-undo-p1-check-2.log` は型検査・既存exact 2件・親wrapperが実0。 | `terminal-undo-review-2.md` のP1は3件未解決。任意callbackの偽成功・別root投影・test-only経路をproductionの同一root guardで修正して再検証する。元の実経路の修復完了とはしない。 |
| 現行AST | `terminal-undo-format-ast.log` は整形実0、AST unit5件成功、integration2件失敗、親wrapper実1。rawは `terminal-undo-ast-full.log`。 | PC側3指摘は修正し上記Rustで検証したが、workspace ASTの再合格は未確認。Host/UIの境界・規模・定数の指摘も残る。 |
| 固定原本の候補選択 | `source-selection-and-preflight.log` でRust65件・AST8件成功。通常テストで182候補の集合保存と既存tab selector22件の一致を確認。 | 診断であり正式mappingではない。未評価160件と全件mapping、実入力・効果・媒体の結合を完成させる。 |
| Rust全体 | 初回は厳格Clippy2件で実101。修正後の `source-selection-and-preflight-after-clippy.log` はClippy・AST8件・parity全1119件・参照入力46件成功。原本監査も完了した。 | 同じ正式preflightはStorybook416成功・9失敗・0ignoreで実1。編集hostと後続gateは未実行。全体成功として扱わない。 |
| 要件の8参照 | 固定原本のSHA/span付き12辺へ対応付けた。支援6・経路候補2・共通transport4辺を区別する。 | 正式T2への埋込と原本からの再検証を実装中。共通transportを置換UIの実行証拠へ昇格させない。 |
| 公開依存 | regex1.13.2、uuid1.29.3、KAL0.5.5、rfd0.18.0、Floem1351ffbを候補採用しlock解決済み。KUC公開0.6.1との型整合のためegui/eframe0.36.2を維持。 | 全検査後に採用確定する。Floemのblock0.1.6警告は残り、抑制や品質基準の変更はしていない。 |
| KUC契約とKLE独立工程 | 2026-11-19T18:18Zの読取確認ではKUC #132・#138はOPEN。KUCを直接編集していない。 | KUC公開契約待ちとは別に、KLEの全件mapping・host-effect生成・同一run結合を進める。KatanA #336は公開後。 |

上記ログと固定原本の読取用seedは `tmp/acceptance/resume-20261120/` に保持する。
Rust出力は親workspaceの `just rust-verify` で実行終了時に回収し、検査ログとD2証跡は
その一時targetの外に保持する。KRRのプロセス・キャッシュ・作業条件は変更しない。
正式preflightの保持済みrawは `kle-d2.0WUki7SlJxyJ/raw/all.log`。検索2件、
履歴4件、discard2件、同一範囲の再選択1件が失敗した。末尾UndoはKLE側で修正する。
discardの旧通知は最終receiptだけでは認証できないため、KUC #137の公開契約待ちであり、
KLEで古い通知を再認証する案は撤回した。Undo後に入力が続く場合はKUC #132と分ける。
役割付き参照84出力パスの準備版は、出典の解決と実行証跡の照合を分離したが、
後者の認証・case結合・未展開scopeにP1が3件あり未統合。固定原本のsource証拠は残す。
hosted workflowの準備版も未統合。consumer-only joinの成功後にhost producerを置く
条件矛盾を解き、同一attemptの認証済みsourceから分岐する。既存公開gateは免除しない。

## 2026-11-11の検証状況

KLE v0.1.0 の GitHub Release と公開版の動作確認は未完了。PR #16 は Draft で、現行のローカル履歴をまだ反映していない。

| 対象 | 確認済み | 公開までに残る作業 |
| --- | --- | --- |
| KAL と公開依存 | 公開 KAL 0.5.4 で整形・AST検査が通過。KUC 0.6.1 を公開レジストリから固定して解決し、KLE の2パッケージをローカルで検証ビルドした。 | Floem の推移依存警告と KUC の公開契約の修正版を確認し、採用時に全検査を再実行する。 |
| タブ改名と保存 | 空名になった欄から続けて入力する #22 の2コミットをローカル履歴で確認。別の #11 回帰で保存と再起動後の復元も通過した。 | PR #16 への反映と三OSの実行証跡。 |
| ホストと Storybook | 境界検査264件、ホスト1430件、Storybook本体395件が通過。ホストの失敗8件は変更前にも再現し、Storybook本体では9件が失敗した。 | 検索起動・同一入力フレームの履歴・破棄パス・再選択を含む失敗の修正と、後続の統合検査。 |
| ソース対応 | 単一ファイルの略記と複数ファイル指定を、固定版 KatanA の認証済み原本へ結び付けた。 | ディレクトリ参照と型付き対応表を完成させ、三OSの同じ実行で入力と効果を照合する。 |
| 公開 | 既存 Draft に三OSの収集結果がある。 | 現行の差分で三OS実CIとレビューを通し、マージ後にタグ、GitHub Release、両パッケージの公開と公開版の動作を確認する。 |

## 2026-10-29の履歴

**公開条件は未達。KUC待ちを理由にKLE側の作業を停止しない。** 以下の旧snapshotを
現在の依存版・接続状況と混同しない。全機能踏襲、三OS実入力、正確なVS16 emoji、
同一runのsource/execution/media結合、全gate、レビュー・公開・整理の条件は維持する。

| 対象 | 実証済み | 残作業 |
| --- | --- | --- |
| 依存 | 公開KUC0.6.0を採用、通常update実0でKML0.20.0を候補採用。190で独立oracle三lockもresolver更新、固定KatanAのKML0.19.5と整形reference0.19.4は保持 | descriptorの限定更新と現sourceの全gate。解決成功だけで公開可としない |
| 検索と旧通知 | 159の検索14件は全成功。文書間の条件保持、旧文書Frame拒否後のAX値、投影前view、read-only拒否を含む | 原本全操作・全source leaf・実入力受入は未完 |
| メニュー | 通常rootの古い予約拒否と新session保持、旧四操作×新四操作の16組合せは実成功 | 外部属性変更時のpopup/draft整合と同passの遅延通知は失敗が残る。UIをKLEに複製しない |
| 古い操作の通知 | checked認可と型付き失効拒否へ分離。189で認可13・実root通知4・現在menu1・epoch1・app通知35が成功。内部異常はFatal、古い拒否は一回通知後に正規操作を継続 | 全機能・実入力受入へ拡大する。外部属性変更後の既存popup保持の失敗とは区別する |
| 通常Undo | 189の実root時刻指定2件でfocused idle後は成功、連続入力後は元本文seedではなくaへ戻る失敗を再現 | 既存core timelineと実opaque選択・確定frame・通常時計を接続する。単体timelineの成功で代替しない |
| 通常Python | 更新候補と固定旧fixtureの混入も修復し、通常入口実0。本体1496・cleanup9・builder17・独立166/40/44/42、元pin・期限・既存OS義務を維持 | Rustやnativeの受入には流用しない |
| Rust全体 | 189でAST正規2+再1とClippy実0。host全1334の歴史cohortは1322成功12失敗。現appは380件を実列挙 | 失敗修復と現sourceの全和集合・source/binary/実件数を照合。列挙を実行成功とせず、doc検査も残す |
| 公開 | 未実施。Draft PR16は未統合 | 残り実装、全必須検査、三OS/同一run結合、レビュー、CI、registry/Release、整理 |

この時点の実行根拠は`tmp/acceptance/kuc-v0.5.0-adoption-20261026/CURRENT-STATE.json`、
通常Pythonの成功記録は`normal-python-fixed-oracle-fixture-20261029.log`、Rustの部分成功・失敗は
`tmp/acceptance/current-tab-group-runtime-20261024/boundary-integration-staticfirst189-frame/`。
189は通常Undoの1件が失敗したため全体実1、postflight実0。190も依存解決stageは全0だが
意図した三lock更新でfreeze差分を検出した実4であり、いずれも全面受入の成功ではない。
KRRの保護制御は維持し、KRR停止・cache削除・制限緩和・他repo直接編集は行わない。
Floemの公開依存graph問題はKUCとは別の残条件であり、独立実装を止める理由にはしない。

## Historical Snapshot (2026-10-27)

**公開条件は未達。** KatanA全機能踏襲、KUC所有UI、三OS実IME/正確な色付きVS16 emoji、
source leafとexecution/mediaの同一run結合、全gate、Draftレビュー/CI/公開/整理を維持する。
KatanA #336の採用E2Eは公開後の別gateであり、公開前の循環待ちにはしない。

### 進める工程と実証済みの範囲

| 工程 | 現在 | 未完了の実作業 |
| --- | --- | --- |
| KUC待ち | #114-117の汎用タブ契約。最新0.5.1でもsrc1295件は0.5.0と同一 | 対応公開版から変更通知/色/drop/操作起点を接続。KLEにUIを複製しない |
| KLE依存 | egui/eframe0.36.2へ整合、KAL0.5.3/KML0.19.6保持、正式offline解決0 | 公開確認済みKUC0.5.1の正規resolver採用、更新後の全gate |
| KLE検索 | opaque dialog relay、filename入力/投影/元path対応表/明示cache clear、実owner前面選択への委譲をsource実装 | 追加Rust回帰の実行、共通modalの両mode、現行root認証/一回配送、launcher入力/結果/close配線 |
| 独立KLE工程 | タブ意味操作と待機枠、画像/検索/既存timeline等の接続をKUC待ちと区別 | 固定原本と残り実装の差を閉じ、全Rust/全操作/全source leafを検証 |
| 正式再検証 | static39でAST/Clippyの実失敗を回収し修復sourceを追加。通常運用52件と新update4件は成功 | 修復後のRust全gate。通常Pythonの旧argv期待1失敗を直し、入口から再実行中 |
| 最終受入・公開 | 未達。今回sourceに対応した三OS実入力・動画・公開物なし | 全必須gate、三OS/同一run媒体結合、Draft review/指摘解消/Ready/CI/merge、registry/Release、整理 |

`just update`は全packageの互換更新を明示し、非互換majorはrelease時に個別評価する。
今回の正式検査が見つけた旧`cargo upgrade -i`期待値は同じtest IDと実入口検査を保って
修正した。検査削除/skip/OS義務変更で通していない。根拠は
`tmp/acceptance/egui-compatible-resolution-20261027/`と
`tmp/acceptance/update-workflow-normal-20261027`、再実行logは`update-workflow-normal02-20261027`。
KUC0.5.1のchecksum/公開/API差分は`KUC051-PUBLICATION-REVIEW.md`へ分離し、
未採用版を採用済みとは呼ばない。KRR停止・lock解除・資源下限緩和は行わない。

### 公開KUCとKLE担当

| 区分 | 対象 | KLE側で先に進める範囲 |
| --- | --- | --- |
| KUC #88 CLOSED / KLE再検証 | 入力後の最終selection通知 | 公開0.5.0で実rootの入力回帰を再検証。通知を独自に補完しない |
| KUC #97 CLOSED / KLE接続 | opaque UI選択の保存・復元 | coreの既存timelineへopaque snapshotを接続。byte選択だけをUI状態の代替にしない |
| KUC #101 CLOSED / KLE接続 | root混在順序・操作終端 | 実ownerの順序列と公開typed proposalを結合。誤った順序の仮UIや成功no-opは追加しない |
| KUC #108 CLOSED / KLE再検証 | 長文texture上限 | 公開0.5.0で既存ガター2失敗を再検証。独自raster/分割textureをKLEへ実装しない |
| KUC #110 CLOSED / KLE再検証 | 検索query focus | hostのPrimary+F接続を実rootで再検証。KLEでfocus/geometryを再実装しない |
| KUC #111 CLOSED / KLE再検証 | 非操作status AX | 公開0.5.0で既存AX回帰を再検証。interactive化でAX欠落を回避しない |
| KUC #112 CLOSED / KLE接続 | ContextMenu表示直前の汎用enabled resolver | 既存画像probeを公開leaseへ接続。開閉状態の複製や閉時の常時clipboard照会は追加しない |
| KUC #114 OPEN / 公開API差 | group名の変更時通知/空名 | 原本は変更ごと保存、公開0.5はSubmit非空のみ。独自draftで迂回せず汎用policyを依頼。解除/close/paletteは独立して接続 |
| KUC #115 OPEN / 公開API差 | popup候補と独立したgroup表示色 | 原本の色marker/背景/所属tab色を汎用RGBAで投影する契約を依頼。palette保存とheader実描画の検証を分ける |
| KUC #116 OPEN / 公開API差 | 最近接挿入境界とghost anchor | 汎用drop policyの公開版を待つ。KLEへ独自geometry/drag captureを置かない |
| KUC #117 OPEN / 公開API差 | 同じ操作の発行起点 | menu closeと末尾closeを公開通知で区別し、原本の同更新内採用順へ結合する。内部route等から推測しない |
| KUC #120 OPEN / 公開操作policy | workspace検索queryの履歴上下移動とdraft復帰 | #99の結果行上下移動と別policyを依頼。query/options/履歴term/結果のhost接続は独立工程。UI cursor/draft/キー処理をKLEに複製しない |
| Floem #1086 / KLE #15待ち | 非optional WGPU27が解決するblock0.1.6の将来非互換 | 2026-10-27再照合で最新main1351ffbは採用済みpinと一致、lockの直接block/metal経路とも残存。patch/lint緩和/workspace除外で回避せず修正版を待つ。KUCとは別件 |
| KLE担当 | 依存更新、認証入力、source意味対応、原本照合、非UI回帰、リリース検査 | KUC公開待ちとは独立して実装・実行する。KUC待ちを全作業停止の根拠にしない |

KUC側の7IssueがCLOSEDであることを再取得した。公開とKLE側の接続・受入を区別する。
公開版採用後は同じ実rootで全操作・三OS実入力・同一run媒体を再検証する。
単体検証や旧runを最終受入へ昇格しない。

### 直前の差分と検証履歴

- group popupの解除/close/固定7色選択を公開KUC部品と既存ownerへ接続するsourceを追加。
  demo名の正負、7色/opaque target、同値、拒否、保存失敗を含む10件を追加し、実V2 JSONと
  文書ファイルの照合を補強した。tempdir外へ保存し得る失敗fixtureも修復。body未実行。
  最新whole format118b8d/diffは0。#114/#115のsource/API差は新規Issueとして依頼し、
  full機能・実root/三OS・公開の合格へ昇格していない。

- 2026-10-27: WorkspaceLeaseProviderの本文あり/空本文へKUC TabStripをmountするコードを追加。
  既存ownerの選択/close/bulk/pin/group開閉と、型付きreportのlauncher診断を接続した。
  UUID/raw targetとcorrelation/projection/navigation bindingを照合し、未提供操作は拒否する。
  host17件/launcher2件の回帰sourceを追加。公開AX boundsを使うroot pointer検査も含むが、
  Rust bodyは未実行。staticfirst32はfree1305636KiBで起動前拒否、source/lock前後一致0。
  最新whole format/diffは0だが、型/AST/Clippy/実UI/三OS合格へは昇格しない。
  drag/rename/recolor/group移動/restore/navigation/dirty確認とtimeline/dialogは未接続。

- 2026-10-26: KUC0.5.0のGitHub公開、非yankedの公式registry index、配布crate checksum
  6c911d99b3a2df380ca3c78d0b4f7aa2ca26f2c27a14f36be684e84719e76154を照合した。
  annotated tagのcommitとcrateのvcs_infoは00c897224b247828c8d01cf354f8d894baf34d6cで一致。
- exact依存、承認版helper、CI checkoutを0.5.0へ更新し、実metadata CLIでregistry依存を確認。
  公開設定governance48件は成功。旧版・未承認次版・current非exactの拒否も維持する。
- 全互換lock更新を実行。ordered-float5.5.1/resvg・usvg0.49/proc-macro-crate2.0.2を候補化。
  最後の更新はLinuxのglib-macros経由で旧toml系列を降格するため、全gate成功までは未検証。
  egui/eframe0.37はKUC0.36型境界のため据置き、Floem HEADは採用済み1351ffbのまま。
- editableのfloating表示を公開VisibleAtCaretへ接続し、caret/正逆範囲/readonlyの回帰を追加。
  新APIのContext resolverを非公開hostの公開leaseへ接続した。scope/revision/borrowを照合し、
  閉時にclipboardを初期化しない回帰を含め13件追加。新Rust実行・三OS・公開は未達。
- 新541入力の通常Python全入口run01は実exit0。1463/builder17/resolver166/relevant40/
  tracked44/alias42の計1772件を完走。digestは
  d632f37f2a61d7137f4b60d669fcd3c9f83e4d04d61f52d53929dc6736a65f49。
  明示review済み7descriptorのみ更新し、他533と原本164・OS義務・policyは保持した。
  ログは`tmp/acceptance/kuc-v0.5.0-adoption-20261026/normal-unit-run01.log`。
- 本文の`text_state_id`をhost生成時の安定UUIDへ分離した。clone/再投影/文書編集と履歴で
  同一、独立hostと空表示では別identity。単体3件を追加し、親reviewで非公開KUC API使用を
  除去した。全tab identityやopaque Undo配送の完了ではなく、Rust実行も未回収。
- 旧TOML据置きは`toml@0.8.2 --precise 0.8.23 --dry-run --offline`で実際の解決衝突を確認。
  proc-macro-crate2.0.2の`toml_datetime =0.6.3`/`toml_edit =0.20.2`と、候補toml0.8.23の
  `toml_datetime ^0.6.11`が衝突する。generic-arrayはcrypto-common0.1.7が`=0.14.7`を要求。
  `tmp/acceptance/kuc-v0.5.0-adoption-20261026/toml-latest-conflict.log`を保持し、lockは変えない。

以下は0.4.4以前の履歴であり、新しいmanifest/lockの合格へ流用しない。

- release script2本の旧KUC0.4.2固定が現manifest0.4.4を拒否する実不整合を再現し修復。
  承認済み0.4.4/feature/registry/consumer reqの共通helper、CLIとshell配線のgovernance48件、
  実workspace metadataが実成功。reviewed変更2/new2 descriptorだけadmission更新し、
  他536 descriptorとpolicy/OS義務/SDK pins/bindings/vectorを保持した。
- 通常全入口run08は541入力で実exit0。旧1463件/311.073秒、builder17、resolver166、
  relevant40、tracked44、alias42と親の最後の入力一致を完走。旧539入力の成功の流用ではない。
- Save/readonly notice修復後のstatic26は全静的検査/metadata/全postflight0。static27では
  host823成功/2失敗（KUC #108）、core138/結合9/doctest43成功を回収し、KLE notice失敗を解消。
  release checker追随後もstatic29/30の全静的stage/metadata/全postflight0、
  static30の公開処理6件/source-closure契約11件が成功。公開操作自体は未実行。
- 追随後のexactrelease1は同一source/target閉包で864 IDを列挙し、192件が完走。
  frame4でKRR側buildを検出して自身のみ停止し、残672件/全体未達をstrict collectorで確認。
  KRRには操作せず、検査条件を緩めない。この後の文書更新へ192件の成功を流用しない。
- checkerの旧cutは厳格collectorで384/864成功・残480。frame7のforeign cwd観測期限で
  自己停止し、途中62 okは不算入。公開script修復を先行したため旧cutを新sourceへ流用しない。
- KLE #15とupstream Floem #1086はlive OPEN。最新main1351ffb、block最新0.1.6、
  metal0.33もblock依存で、wgpu-hal27は直接blockに依存する。default feature削減だけでの
  解消は立証できない。KUC修正版だけで公開可能になると断定しない。

- 最適化後の通常Python全入口run07が実exit0。旧1463件/309.843秒、builder17、resolver166、
  relevant40、tracked44、alias42と親の最後の539入力一致を完走した。別runの成功の合算ではない。
  以前のrun03〜06の失敗ログは保持し、期限・判定条件は変更していない。

- staticfirst22の現cutでformat/AST/全workspace厳格Clippy/metadata/全postflightが実0。
  core138件・結合9件・doctest43件が成功し、hostは813成功/3失敗。追加13回帰と
  owner tab order6回帰は成功したが、ガター2件はKUC #108のtexture上限で失敗、readonly
  clean Saveのnotice/outcome1件は当時KLE側の失敗で、後続static27で修復と成功を回収した。
  この旧cutの結果を全体合格や公開可能とは扱わない。

- 未変更fileのSaveは固定原本のdirty先行guardへ合わせた。readonly fileでもSave提示を
  有効とし、clean commandは保存APIへ進まない。低位APIのReadOnly拒否と未接続memoryの
  typed errorは維持し、実file/外部変更/文書状態不変の回帰を追加した。whole format/diffは0、
  static27で実fileとnoticeの回帰は成功。virtual文書の保存やstatus全体の互換完了とは扱わない。
- clipboard commandの型不整合・画像消失の成功扱い・成立しないpending Copy fixtureを
  親レビューで修復した。semantic ContextMenu→batch→dispatcherを結合し、空batchの
  偽成功防止、pending内容保持、同batch Copyとのrollback、payload保持の回帰を追加。
  host限定のRust回帰はstatic27で成功。UIはまだdisabled、native陽性は未回収。
  native/実UI E2Eと称さない。
- 通常run06は旧1463件/363.663秒、builder17件/1.976秒、resolver166件が成功した後、
  relevant40件中1件が失敗して実exit1。tamper期待に対し既存Git read deadlineが先行した。
  その定義の個別再実行は1件/1.138秒/exit0だが、通常gateを成功にはしない。
- KUC 0.4.4の公式index再取得と7IssueのOPENを確認した。#112は公開rootの表示前resolverの
  依頼であり、依頼内容と実行可能な完了条件だけを記載。UI状態をKLEへ移す回避はしない。

- 読み取り専用context authoringの原本条件とhostの文書無変更処理を修復し、回帰を追加。
  staticfirst9では当時のwhole format/正式ASTが実0。Clippy前に外部pidの所在確認が
  期限内に終わらず自己停止し、snapshot/比較/lockは0、final sampleは1で全体未合格。
  この後のclipboard endpoint変更へAST成功を流用しない。
- 復元helperの認証context一項を修復後、個別alias42とtracked44が既存bounded入口・
  検証器・前後source一致まで実成功。通常run05は旧1463/builder17/resolverの成功後に
  relevant childが180秒で停止し実exit1。全体gate未達は維持し、期限を延長しない。
- clipboard画像context commandの先行実装範囲を既存hostだけに固定した。UIのenabled、
  native陽性、readonly asset副作用差は別の未達であり、command endpoint追加だけを
  root互換としない。host availabilityの未接続をKUC新API不足へ読み替えない。

- KUCと独立した既存入口でgovernance35件、diagnostic-probe41件が実成功。
  通常Python run01は新lockのadmission一行修復後に実exit0、旧suite1463/builder17/
  resolver166/relevant40/tracked44/alias42が成功し、認証入力535件の前後digestは一致した。
  原本164/263aliases/418vectorsの期待値は変更していない。Rust/UI/三OSの代用にはしない。
- metadata復元helperの同じchanges再走査を、小入力の反復回数8/期待1で実再現した。
  出力は一致しており、意味修正ではなく検証負荷の線形化を既存の修復認証方式で行った。
  後続run08では同一mapの再帰共用をassertする実bodyを含む全通常gateが成功。
- 順序付きowner viewの導出を実装した。既存文書/groupへのview内indexだけを
  持ち、原本のpinned/group/member/非所属順序を保持する。UIや第二storeは追加しない。
  KUC公開rootの混在順序・操作終端の不足を解消するものではなく、画面完成ではない。
  新規unit5件/実owner fixture1件はstatic27で成功し、format/正式AST/Clippyも0。
  ownerデータの限定結果であり、公開rootの操作互換や全gate合格とはしない。
- 依存更新のdry-runから互換パッチ4件をlockへ反映した候補は、取得・all-target/all-feature
  locked offline treeまで成功。build/test等は未回収であり、以前のlockの成功を流用しない。
  egui/eframe0.37、proc-macro-crate2.0.2の旧toml完全固定、generic-array0.14.9の
  crypto-common完全固定との競合は別評価として残す。最新版調査済みと全更新完了を混同しない。
- このsource変更前のstaticfirst2はformat/AST/厳格Clippy/metadataと全postflightが0、
  listing6は826/38 IDs取得と全postflightが0。同一共通sourceを親が検証した。
  exactstatic1はlaunchのPATH不足でbody前終了、fresh exactstatic2は容量下限未満で未開始。
  今回のsource変更後へ静的成功も旧742件も合算せず、再検証する。
- 旧cutのchecker unit/integrationは742/864件が完走した。残る64件と58件はKRR中断/
  600秒期限で未完であり、途中passは加算しない。両群の8件単位への分割は集合・
  command・guard保持を親が照合したが、そのcutのClippyは回帰helperのtype_complexityで
  失敗した。不要な第2戻り値をなくして修復済み、正式再検証はこれからである。
  旧742件を修復後のcurrent sourceの合格へ合算しない。以後static先行でcutを固定する。
- Cargo metadataのraw取得は成功したが、testable target閉包の親による判定は未回収。
  固定原本のUndoは文字範囲だけでなくegui0.36.1のh_posを含むCCursorRange全体を保持する。
  lock/archive/source一致まで再照合し、KUC opaque snapshotの依頼をbyte-only実装で回避しない。
- helper修復後の`boundary-integration-paritylisting4-frame`はformat/AST/両listing/
  全postflightが0。unit826/integration38の一覧であり、bodyの合格ではない。
  `boundary-integration-publicroots1-frame`は公開root6件中3成功/3失敗、format/AST/
  全postflightは0。tab-onlyと操作可能statusのadapter/full-rootが成功、混在tab順序と
  非操作statusのadapter/full-rootが失敗した。後者は指定AXラベル0件/期待1件で、
  hostを介さず再現した。依頼・受入条件はKUC #111、公開本文完全一致を取得した。
- 独立HighはP0/P1なし、P2のstatus hidden検査不足を共通assertへ追加した。
  追加後の実入口edition2024 formatは0、正式gate/runtimeは再回収が必要。
  失敗listing1/2/3は保持し、対象関数30行/file200行とmodule参照を規則準拠で修復した。
  新分割candidateの同一600秒枠再集約とpostflight parser不一致は親reviewで検出し未採用。
- `boundary-integration-searchhost1-frame`でhost検索acceleratorの追加17件が実成功。
  host全体は795成功/2失敗、doc2成功。残る2件は長文texture181x4095/上限2048。
  format/全postflightは0だが、新tab回帰helperの関数長AST違反101があり全gate未達。
- `boundary-integration-taborder3-frame`でtab-only陽性例は実成功、混在例は実失敗。
  原本期待Pinned/Group/Member/Tailに対し実表示Pinned/Tail/Group/Memberだった。
  公開AX boundsの水平順で検証し、KUC #101へ再現と修正後期待を追記した。
  公開本文の完全一致を再取得した。proposal終端の実操作を検証したとはしない。
- helperは全検査条件とtexture回収順を維持して短い関数へ分割した。単一format checkは0。
  修復後taborder4はKRR検出でpreflight停止2、fresh keyboard7はKRR検出で自身停止4。
  keyboard7の全postflightは0だがASTは中断、実rootキー検査は未実行。
  既存keyboard2等の結果を今回へ混ぜず、KRR側へ停止・調整要求は行っていない。
- 現source用paritylisting1の既存guard/format/AST/2 canonical listingを生成したが、
  prepare/launch/listing/bodyは未実施。履歴ID集合の分割候補を正式合格へ昇格しない。
- 置換選択は既存core primitiveを共用済みであり、重複実装せず、設計に残ったhuman回答待ちを
  除去した。論理選択のsource確認はKUC実入力・opaque snapshot・時間履歴の受入ではない。

### 最新判定と実行順序

以下の履歴件数を合算して完成率にしない。最新の全体合格は未取得である。

| 必須成果 | 現在の判定 | 次の実作業 |
| --- | --- | --- |
| 最新互換依存の採用 | KUC 0.4.4/gix-odb 0.87.0の宣言・CI・lockを更新。root全体のoffline解決724→726とmacOS metadata467読取りは成功。Git25 records/edgesは不変 | 最新online互換版の確認と更新後の型・MSRV・全gate |
| タブグループの状態操作 | KUC 0.4.4で現sourceのowner55件が実pass、source/lock/資源postflightも0 | 実UI接続と全操作の同一run検証 |
| タブグループの実UI接続 | 未達。公開KUC 0.4.4でもproposalのoperation/correlationはprivate、consume_for_portは値を返さない。KUC #101はOPEN | 公開終端の提供後、既存ownerへ接続。独自widgetやnonce逆引きでは補完しない |
| 境界分離・共通化 | 4編集経路は共通coreとKUC rootへ接続。独自描画・編集engineの複製は当該範囲で検出なし。全体監査は未完了 | 残経路/backendの監査と時間timeline接続 |
| 全機能・要件自体の完全性 | semantic StageBのsourceを採用したが現在cutの全Rust合格なし | 固定KatanA要件から実装・実効果・検証の残差を閉じる |
| full Storybook・三OS実入力 | 同じ実FS factory/provider/frame経路へ統一。通常Appのfresh run8は218件を完走し201pass/17fail。正式format/ASTと全postflightは0。実媒体PNG3組の旧採取はCommit失敗で動画なし | 17失敗を入力通知・focus・selection・status・媒体等へ分類し、KLE誤用とKUC契約不足を判別。qualified native CI・三OS・source-leaf媒体結合を回収 |
| レビュー・公開・整理 | 未完了 | 全必須gate後にDraft指摘対応、Ready、CI、merge、registry/Release確認、整理 |

### 今回の実検証と修復

- 通常App17失敗のうち検索3件を独立診断した。query focus開始/ArrowUp保持はgeneric
  KUC側の不足と区別し、hostのPrimary+F宣言・隣接typed通知pairの一度だけtoggle・
  shared open/closeを先行修復した。query/options/replacementとgutter pendingを保持し、
  closeでmatches/activeを消去する。新規unitは実KUC moleculeのpairを利用する。
  独立Highの具体的指摘0、format check0、旧28 testファイルとshadow transactionの
  不変を親が照合したが、新Rustのコンパイル・unit・実rootキー入力は未回収である。
- 正しいtab/group投影に先立ち、公開KUC rootだけのtab-only陽性controlと固定原本の
  pinned/group/member/tail順序回帰を追加した。失敗時のtexture回収と全要素の同一行条件を
  審査修復し、再レビュー指摘0。初回は計測timeout、次回は12GiB容量床を下回り、
  どちらもCargo前に終了した。mixed順序の実失敗を取得したとはまだ称さない。
- 指定済みclean-allと旧KLE cache2件の整理を実施したが、空き実測は6111792KiB、後続5266996KiBで
  12582912KiB床を満たさない。KLE専用targetのpackage別cargo cleanはCACHEDIR.TAG保護で
  拒否されsource前後一致、削除成功ではない。tagの偽装・削除迂回・下限緩和はしない。
  KRRや他作業を停止せず、source実装・独立レビュー・分割計画の検証を継続した。
- parity分割は標準libtestの複数exact filterを実listingで確認し、prefix176 job候補ではなく
  unit13 batch/integration1 batch（各64件以下）へ修正した。履歴826/38 IDの完全な和集合、
  canonical argv、generator/parser/listing SHA、11陰性自己検査を親が独立確認した。
  現sourceでの正式listing・全body・全postflightの集計成功は未取得のままである。
- `boundary-integration-lint17-frame`は正式format/ASTとworkspace全target・全featureの
  厳格Clippyを実exit0で完了した。source/lock/資源/process/groupのpostflightも全0。
  これは全機能・全Rust runtimeの合格ではない。
- 固定SDKの合成入力が更新後manifest/lockを混ぜていた不整合を修復し、旧source17と
  旧lockを既存の認証済み原本から構成する。product validator/guardは変更していない。
  純粋unitの存在判定も仮想FSへ正しく接続し、OUT自身/child拒否と元関数復帰を検査した。
- 正式Python全体run05は1463件中文書ID宣言1 failure、builder17件成功後、resolverの
  旧helper認証で失敗した。source/admission前後一致だが全体合格ではない。
  文書全集合の42 ID不足と現在helper認証を限定修復し、文書回帰1件、既存bounded子の
  resolver166件/relevant40件/tracked44件は実成功・source/admission前後一致を回収した。
- 固定SDK修復の接続と陰性検証を実行し、正式Python normal07を実exit0/506.175秒で
  回収した。旧1463件、builder17件、bounded resolver166/relevant40/tracked44/alias42が
  実成功。source/admission535件は実行前後で完全一致した。原本164は不変のまま、
  4修復だけ旧像/live新像/canonical diffを別認証する。全263 alias/418 binding vectorsを
  保持した。metadata作業の未整列・旧descriptor・文書改行消失は親が検出修復し、
  失敗normal06を保存した上で単体と全体を再実行した。Python成功をUI成功へ昇格しない。
- full parityは826 unit/38 integrationの全listingを取得したが、一括実行は600秒期限で
  gate124/親4。最終sampleも期限切れ1であり、途中passを成功へ補完しない。
  既存上限を維持する、完全なID集合の実行分割が残る。
- Storybook通常profileのrun7は空き容量floor割れで自身のみ停止しpostflight1。
  指定済みprivate直下just clean-allで3.7GiBを回収した。使用中cacheの安全拒否があり
  整理全体はexit1だったが、df available15761788KiBへ回復した。fresh run8を再開し、
  App201pass/17fail/ignored0/filtered1、472.82秒で実完走した。format/ASTと全postflight0。
  17件はMissingFinalSelection、検索focus/shortcut、SelectionNotEstablished、status/媒体
  等の実失敗であり、全部をKUC原因と断定しない。残るqualified nativeは別義務である。
- 実経路の独立監査で、ownerのtab/group状態がactive/empty両方のroot leaseへ未投影、
  core timelineが実host未接続と確認した。KUC公開proposal終端不足とは別のKLE残作業。
  毎leaseのtab保持状態再生成はsource上の懸念で、外部consumerの実測は未取得。
  固定Katanaの順序・空group・membershipを親が再照合し、未ロード文書のactiveを
  独自に抑制する案は原本根拠がないため不採用とした。UIや位置補完をKLEへ複製しない。
- KUC sparse registry indexの最新append版は非yankの0.4.4で、lock checksumとの一致を
  実確認した。他依存の最新互換版・MSRV・全gateの完了とはしない。

実記録は`tmp/acceptance/sdk-fixed-fixture-repair-20261024/`と
`tmp/acceptance/current-tab-group-runtime-20261024/`の各runに保存する。
異なるsource cutの成功や候補生成を、今回の全体成功として合算しない。

resolver attempt01はCargo起動前の容量走査で失敗した。初回sampleはexit124、
後続cleanupは比較不一致で最終exit4。対象targetと共有registryのdu実測は5.68秒で、
1秒の走査枠という前提は成立しない。失敗をKUCやCargo resolverの不具合としない。
証跡は`tmp/acceptance/dependency-owned-resolver-attempt-01/`と
`tmp/acceptance/resolver-attempt01-first-failure-20261024/REPORT.md`。
過去attemptの再利用、marker除去、KRR停止、検査期待値の緩和は行わない。

その後、別途明示採用した既存`just update-safe`のoffline依存解決は実exit0。
lock全差分を構造比較し、proc-macro-crate2.0.2のexact依存と新tomlの競合を
非変更dry-runで実再現した。対象gix3 archiveの取得とlocked/offline macOS metadataも
実exit0。宣言上のMSRV超過なしはコンパイル成功とは別である。
collection admissionはreview済みlock descriptor一件だけを更新し、他512件不変、
実admission514照合0。`tmp/acceptance/offline-dependency-resolution-20261024/`を参照。

current-tab-group-runtimeのfocused runはowner55件実pass/postflight0。
broader runはcore138+文書9+compile-fail43が実pass、host729件中727pass/2fail。
2件はKUC 0.4.4の長文texture181x4095に対するbackend上限2048の実失敗で、
既存KUC #108はOPEN。本文行数/上限/期待値を緩めず、KLE側で描画を代替しない。
その後のnative確認は観測失敗又は容量計測の時間切れでこちらだけを停止し、
parityの全件完了は未取得。D2固定参照基準の0.4.2残存を0.4.4へ修正し、
古いrefとmasterを拒否する回帰を含むrelease gate129件は実passした。
`tmp/acceptance/current-tab-group-runtime-20261024/`の各終端記録を参照する。

### 共通化修正後の実検証

- 画像の実FS失敗回帰を追加したimage4はhost780件中778pass/既知長文texture2fail、
  画像関連51件と文書2件、fmt/ASTが実pass、全postflight0。
  新規macOS uchg回帰は実writerの置換失敗時に旧bytes/identity/temp回収を同時検証した。
  本番transactionのcurrent/historyやowner設定/実clipboardの受入は引き続き未達。
  lint5はforeign PID5626のcwd観測timeout/liveness未証明でexit4、全postflight0。
  KRR検出とは断定せず、その後の実psで当該PIDの不存在を確認してから再準備する。
- 画像clipboardの取得/native fallbackとasset保存を独立hostへ接続し、coreの
  `MarkdownEditor::insert_image`と既存の単一transaction/flushを再利用した。
  image3実行ではhost779件中777pass/長文texture2fail、画像関連50件全pass、
  文書compile-fail2件・正式fmt/ASTも実0、source/lock/資源postflightは全0。
  macOSのJPEG/TIFF固定pixelとAppKit HEIC decodeを含むが、system clipboardからの
  本番owner設定配送・画像transaction・三OS/動画の受入を証明してはいない。
  直前image2は抽出修正のエラー型不一致E0271で失敗し、二層Resultを保つclosureへ
  一行修復後にimage3で回収した。lint3は画像cleanupの入れ子条件、修復後lint4は
  linter自身の型追跡の入れ子条件で失敗。両者とも規則緩和せずlet-chainへ修復し、
  次の全workspace Clippy合格は未取得。各runは終端・postflightを回収済み。
  `boundary-integration-image3-frame/PARENT-RESULT.md`と
  `image-clipboard-integration-20261024/TRANSACTION-REVIEW-DECISION.md`を参照。
- 検索キーの実root回帰8件を追加。2matchesでは方向逆転を検出できないため、
  3matchesの順/逆wrapへレビュー修正した。正式fmt/AST・型は通過。
  ArrowDownは実pass、ArrowUpは反復中の公開Find focus不一致で実failし、KUC #110へ再現・受入条件を渡した。
  83件実行は資源計測deadlineで中断、次のfocused実行もKRR検出で中断したため、
  8件全体・83件全体の合格はない。後続2回はKRR検出でstage起動前に拒否された。
  `tmp/acceptance/search-keyboard-regression-20261024/PARENT-REVIEW.md`と各親終端記録を参照。
- 最新cutのMarkdown制御29件は`boundary-integration-authoring1-frame`で全件実pass、
  正式fmt/ASTと全postflightも0。floating9件、code言語17件、context専用3件を
  実KUC入力→同FS ownerの独立本文/方向付き選択/履歴/dirty/disk→実Undo/Redoまで照合した。
  画像挿入・画像clipboard、全route/全selection組合せ、時間履歴は別の必須残作業。
- B3製品MotionArtifact入口の実行で、同じ実closed frameからOriginal/Selected/Preeditの
  PNG+manifest3組を既存KUC writerで採取した。CommitはKUC #88のtyped失敗で止まり、
  GIF/MP4・完了markerは生成していない。媒体/全Storybook合格とはしない。
  同時に始めた既存D2 ordinary app profileはKRR PID11086を検出してKLEだけ停止し、
  全体summary未取得。source/lock/資源postflightは0で回収済み。
- 最新B2の実機能検査`boundary-integration-functional2-frame`は37件中35pass/2fail、
  正式fmt/ASTと全source/lock/資源postflightは0。Bold/transaction Undo/Redo、検索移動、
  空/非空/regex置換（AXと実Tab）、保存/外部変更拒否/復旧を同じ実FS ownerで照合した。
  2failは通常typingとIME確定のtyped MissingFinalSelectionで、KUC #88の未達を保持する。
  初期caretの誤期待は固定KatanA/locked eguiの末尾初期化とscalar保持へ訂正済み。
  この37件は全Storybook・時間履歴・三OS・動画の合格ではない。
- 公開selection continuationの比較は同lease/毎frame同期とも5step転送成功後に
  SelectionNotEstablished、選択17..17のままで実failした。KUC #109へ再現・受入条件を
  Issueで渡し、sourceを直接変更していない。status AX欠落は既存KUC #92へ対応付けた。
  B3の同closed-frame媒体設計をmainレビューし、製品入口を含む14pathを実装・照合済み。
  上記PNG3組を実生成したが、実入力Commitと最終媒体の受入は未達である。
- 追加の契約検査`boundary-integration-contracts1-frame`は正式AST/fmtと現Storybook型を通過。
  独立identity回帰と実gutter/readonly配送/Save拒否復旧は実passした。24件全体は
  foreign cwd確認の0.5秒上限で停止し、全体成功ではない。KRR検出とも断定しない。
  status AX node欠落とtyped MissingFinalSelection、旧selection失敗は保持する。
  source/lock/資源postflightはすべて0で、当該process groupは終了済み。
- R1で独立作業の順序を見直し、B1の未達を残したままB2実入力・効果コード27pathを
  mainレビュー後にactualへ採用した。親の現物27SHA照合は一致。Saveは今回のtyped
  ExternalChangeのみ、Tabは実focus周期で判定し、一回到達や任意error許容を撤去した。
  採用後の型・AST・実入力結果は上記37件に記録した。採用自体を別の成功件数へ加算しない。
- 検証コードA/B計42pathを承認postimageどおり採用。実コンパイル後のparity単体824件・
  結合38件は変更前とID集合が一致した。全parityは530pass/0failの時点でKRRビルドを検出し、
  KLE側だけを停止した。完了summaryがないため全件成功とはしない。
- B1の同workspace/frame実装15pathと静的修正を採用。正式AST・fmtは実0。
  Storybookは141件を完走し128pass/13fail。pending1件は固定KatanA
  `4f6a6287c650a38633c7baeb544a92e739c68567`のbackground登録・foreground不変に
  期待を訂正し、追加の未ロード/disk不変照合付きで個別実pass。残る11件のidentity/selectionを
  KLE側の契約使用とKUC本体に切り分け中。native copy1件のGitHub hosted runner資格を
  ローカルで偽装せず、専用CIの実測を別の未達条件として保持する。
- 最新`boundary-integration-discardfix-frame`は正式AST/fmt/個別pending回帰と
  source/lock/資源postflightすべて0。これはfull Storybookの合格ではない。
- Git alias F2は独立High指摘0後、17path/source519をexact採用。実ツリーで既存bounded APIの
  42件・558subTest・6群各31memberが実pass、source519の前後digestも一致した。
  `tmp/acceptance/sdk-f2-actual-runtime-20261024/RESULT.md`。他OS/native/full releaseには昇格しない。
- 容量不足時は既存clean-allを直列実行し、KRR targetを保護して拒否を保持した。
  KLE通常target1.8GiBと使用中チェック付きuvキャッシュ整理で復旧し、12GiB床やその他の
  資源制約は変更していない。再実行時のKRR検出でもKLEだけを停止し、他作業は操作しない。
- component diagnosticsや未実行sourceをfunctional成功へ合算しない。B1契約修復と
  B2実入力検証を独立して進め、同じsourceの編集と実行検証だけは重ねない。

### 以下は過去cutの履歴

- 最新actualはnormal修復の統合High P0/P1ゼロ後、source470/policy1564。
  既存6path（分類書を含む）とhelper1件、明示admissionだけを更新した。
  policyは3context hash以外のID/引数/OS義務を保持。全470SHA一致、実critical30は0。
  初回71567は親diagnosticの検索path漏れでtest前に拒否。修正後のfresh7634は
  全1545/18分割/1275subtestが実0、別Rubyが全ID/raw/exit/現在470SHAを照合して0。
  親wrapper/全Rust/三OS/実エディター/公開へは昇格しない。
  `normal-platform-actual-adoption-20261024/PARENT-RESULT.md`と`EXPECTED-SOURCE-470.json`。
  下記469の成功と失敗は直前cutの履歴であり、470の合格へ流用しない。
- full18候補R1-R3は独立限定レビュー指摘0後、親が315file pinと実行前modeを確認。
  固定runtime catalog50195/materialize35048/比較68809/strict readback83455が実0。
  4source compile/256code path、全profile25104bytes SHAa523b611を別Rubyで再構築。
  liveD結合/strong witness生成閉鎖/元kernel8比較も別Rubyで照合した。
  image子は3/pending、A/B/body/Tiny/generator0、T0/G1/native/fullcapはfalse。
  `native-source-full18-fix-v2-20261024/PARENT-FULL18-RESULT.md`。
  候補をactualへ採用した意味でも、実入力・全機能・三OS・公開の合格でもない。
- 要件参照B1のraw PINを既存production retentionと既存testで共用する4source修正。
  親の逆構成は元3全文と一致、他19path不変、固定raw/gzip PIN保持、recursive fmt0。
  source-onlyであり型/Rust実test/Clippy/正式ASTとsemantic v5接続は未回収。
  `requirements-semantic-b1-pin-sharing-20261024/handoff.md`。
- resolver/controllerの審査済み26-fileをactualへ採用し、EOF/hashのみの修正後は
  source469/policy1564、旧1372値・旧1353 discoveryを維持した。全1545 discoveryは実0。
  通常1545一括は180秒で失敗し、先行した実Bash testエラーも保持している。
  retained-I/O診断はmacOS非対応Linux ownership backendの125を確認した。
  テスト除外や対応したふりをせず、OS契約と早期終了時のpipe回収を修復中。
  別collectorで実配置resolver child166は実0、親別Rubyは166 exact ID/425 OS義務組/
  53 subtest全成功/469 SHA前後一致を照合した。parent wrapper/全通常/三OSは未合格。
  `dependency-resolver-actual-adoption-20261024/separate-child166-yyevbbqo/`と
  同領域`runs/owned-shell-retained-io-1792794675207408000/`を参照。
  最新dfは40602420KiBで12GiB床を上回る。旧容量待ちを現在のblockerにしない。
  実Cargo resolver/依存graph更新/全Rust/native/公開はなお未達。
- PR16はliveでOPEN/Draft、remote head3af8d350、未解決review threadは8件。
  現在のsourceには各指摘への修正経路があるが、未push・未回収Rust検証を解決扱いしない。
  `pr16-current-review-followthrough-20261024/CURRENT-TRIAGE.md`へ指摘別のsourceと残検証を結んだ。
  各threadへの検証結果reply/resolve、P0/P1再確認、Ready/required checks/mergeは未実施。
- 145行/全候補の既存選択をprivate共通helperへ抽出し、既存SDK builderへ接続した。
  独立High P0/P1ゼロ、唯一P2の新test unwrap_errを同じErr完全一致へ修正。
  親の旧test全文再構成/残4source SHA不変/除外なしrecursive fmt/diffは実0。
  新回帰4件の実行、型/正式AST/Clippy、意味参照v5接続、全要件完全性は未達。
  requirements-semantic-stage-b-row-sharing-20261024/PARENT-SOURCE-ACCEPTANCE.md。
- 最新actualは共同pure閉包の独立High指摘0後に3helperを最適化し、admissionを含む4SHAだけ更新。
  source453/policy1372と残449SHAを保持、fresh normal session5369は全stage実0。
  CLI35352の6件と親独立Rubyも実0、全raw/ID/current453/source17/lease解除を照合した。
  直前の82588成功は旧453の証跡であり、現在cutの合格へ流用しない。
  元caps/buckets・新source/code費用・G/D/Q/native/T0未達は維持する。
- 直前のactualはKUC依存契約helper/testを独立High指摘0後に取り込み、source453・policy1372。
  session82588で新98件・既存governance35件・SDK646件・F4/inventory22件・collection11件、
  全discovery、前後strict/admission453が全0。CLI正常/拒否6件もsession62868で全0。
  親別Rubyは全raw/exit/ID・旧1274全値・SDK646・current453/source17を独立照合し0。
  release-kuc-contract-actual-adoption-20261024/PARENT-ADOPTION.md。正式native provenance、
  実producer、0.4.4 graph、hook切替、Rust/三OS/公開の完了ではない。
- 要件参照のStageAは独立設計High後にRust21file・2CLI・回帰test source10件を追加した。
  145要件と全候補・未解決を保持する独立SDK再構築診断で、意味/動作の合格ではない。
  初回codeHighのP1二件（未供給baseline/Windows負例path）と、元recursive fmtのmodule path
  失敗を修復。固定gzip9946500bytes・raw106048047bytesの独立全バイト照合、native path、
  明示module pathを追加し、除外なしrecursive fmt実0。test source14件、再HighのP0/P1は0。
  compile/AST/Rust tests/Windows実行は未回収であり、HOST gzip照合を代用しない。
- native env-v4のcompile-onlyはsession39261実0、4source/229 code path、materialize28236実0。
  親別Rubyが22296bytesの全profileをtemplate+実catalogへ照合し0。D1は40477実1、
  JSON比較へbytesを渡した親の不具合でlauncher起動前に停止した。新v5で2callsiteを修正、
  HOST18と実FD3の回帰を回収して限定High中。D1/T0/full18/105/native/fullcapは未完。
- v5のbytes修復は限定High後にcatalog80674/materialize25259/親全profile照合実0。
  D1の82712はHOST launcherのruntime読取りで空regular28件を拒否してexit1、image子は未起動。
  authenticated runtime DATAの空memberだけを許可するv6は限定High後、実HOST2100件の
  read-only検査を回収。最初のcatalogはdeployment dirが0755で0500条件に不適合のため
  image起動前に失敗した。親が消費markerを見落とした再呼出しもFileExistsで拒否された。
  両失敗を保持しmarker削除や上限増加は行わない。権限修復後の外側guardは実0だが、
  catalog成功ではない。新しい準備領域のbyte/mode差分を確認してから別途判定する。
- 依存更新controllerの候補v3は旧128+追加20 unitを通したが、独立Highで単発期限満了後の
  stderr出力が停止しないP1が残った。候補v4でその最終境界と単発消費回帰を修正中。
  通常配置の148件は候補として移植済みであり、actual採用やCI成功とは扱わない。
  空き2508436KiBは12GiB床未満で、Cargo resolver/build/testは起動していない。
- native v7は親による設定型の事前不備を修正後、catalog93873/materialize91679/別Rubyが実0。
  全profile22305bytes/SHA3f1f9c04を固定してD1 guardと90544が実0、image childは3/pendingで回収。
  別Rubyもraw/receipt/全origin/profile/FD・working root・環境・全false/zero条件を照合し0。
  `native-g1-d01-prepared-v7-20261024/PARENT-D1-RESULT.md`。Full18/T0/105/D2-D4/G1/
  全body/fullcap/三OS/公開へ昇格しない。前失敗と消費markerは保持、再実行はしていない。
- 直前のactualはowner独立stageを審査後に追加し、source444・policy1274。
  session42897でSDK646+checker3=649 unique、関連22、collection11、前後strict/
  明示admission444が全0。親別Rubyも旧645+新1の全ID/raw/current444/source17を
  独立照合して0、lease解除済み。tab-group-owned-stage-actual-20261024/PARENT-ADOPTION.md。
  ownerのRust実一件・全gate・依存更新・三OS・公開の成功ではない。
- 直前のactualはC1/Git/guard v5/通常fixture修復を採用し、source443・policy1273。
  session21883で通常SDK645+checker3=648 unique、F4/inventory22、collection11と
  明示admission443が全0。親が全raw/旧451+新194union/current SHA/source17を独立照合。
  source lease解除済み。採用/証跡はsdk-c1-normal-v5-actual-adoption-20261024/PARENT-ADOPTION.md。
- 配布runtimeのv4 startupはsession34529実0。全module/field保持の可逆転送で
  stdout56130/stderr30038、実子0/reap/上限超過なし、2100image/source/probe前後一致。
  親別Ruby読戻しも0、builtin名153/site6不在を実測した。G1/T0/全body/三OSの合格ではない。
- 以下の451/398/1079やv2-v4失敗は採用前の履歴として保持する。最新actualへ流用しない。
- normal-entry v4は通常CLIの分割実行でSDK645+checker3を回収したが、独立Highで
  既存attempt02との衝突P1、guardの認証raw再利用不足P2、部分mkdir cleanup P2を検出した。
  v5候補で修復中でありactualへ採用していない。現在のactual合格は下記451のまま。
- startup診断v2は子起動前のAPFS directory nlink同一性検査でexit1（spawned=false）。
  v3で可変nlinkを所有identityから分離し49unit/2100node照合後、親がruntimeを起動した。
  子はstdout65536超過で直接kill/reap(returncode=-9)、image/source/probe前後一致true。
  startup成功へ計上せず、全snapshot/fieldを保持した可逆intern形式のv4を修復中。
  上限増大や観測削除はしない。2失敗run/実exit/rawは保持する。
  抽出unitのdeadline修復49件は親が旧47+追加2の実raw/sourceを照合済みである。
- 追加のRunning parser/new18はHighでコードP0-P3ゼロの差分をactualへ採用した。
  監査wrapper修復後のattempt-audited451-225653で通常451/関連22/collection11/
  strict1079/actual admission398は全0。親がexact451ID/旧433+18union/source398/
  保護25/module7のbefore-after-currentを独立再照合してlease解除した。
  先行弱いwrapperのpassと監査失敗は履歴のまま保持する。旧失敗raw一部欠落P2も未解決。
- タブグループ複数member作成owner経路の回帰1件をactualへ追加し、fmt-check/diff-check0。
  コンパイル・実動作・正式ASTは未回収のため新しいhost合格件数には加算しない。
- KUC0.4.4は12:02:20Zにregistry/GitHubへ公開済みと確認した。RTL自然幅/copy修正で、
  actualはまだ0.4.3。新lock/contract/source17/graphへ再結合してから全gateを再検証する。
  KUC101/108はOPENであり、公開だけをUI課題の解消証拠にはしない。
- guard v5のhelper予算/復元回帰は限定High P0-P3ゼロ。collector接続C1の同bytes束縛は
  v2候補で624 unique（旧612+新12）を回収したが、独立Highで後段resumeの封印降格P1と
  sealツール/readback時点差P2を検出し採用不可とした。v3で修復し旧624+新6=630と
  最終readback exit0を回収、変更後sourceの限定HighはP0-P3ゼロ。
  ただし親が新test五本のRUN/ROOT/GUARD外部初期化依存を発見し、正式discovery用fixtureを
  v4候補で通常645+checker3を回収したが上記High指摘で採用保留、v5修復中。
  630を自律した標準起動の成功へ昇格せず、actualへは未採用。
  native budgetはv5 production/proofの限定High後、元raw5入力を戻したv6 fixtureについて
  親が全assert/27source同値と4/77/41 rawを照合し、次候補のbasisとして限定採用した。
  どれもactual heavyguard/MSRV成功の代替ではない。
- 生成provenanceのV3/G6設計Highは候補着手を条件付き許容し、ordinary inventory再計算の
  P予算不足と-Sに対するexact builtin159表不整合のP1二件を指摘した。原capを増やさず、
  重複AST解析を除くsource-bound import catalogとordinary全費用の再配賦を先に設計する。
  正常8owner/Tiny/全bodyの合格は未実施である。
- 検証用Pythonの固定artifactは抽出core High P0/P1未解決なしの後、実展開exit0。
  親の別検査もregular1926/link8/implicit directory166、全2100ノードのtype/hash/modeを
  照合してexit0。runtimeは後続v3診断で起動したがstdout超過で非成功終了、上記を参照。
  抽出unit runnerの捕捉可能deadline P2は49件の限定回帰で修復済みで、実展開には
  再利用していない。startup設計High後もG1/T0/issuer/全bodyは未完。
- SDK unit移植性は設計HighのP1四条件を採用し、実hostパス/ログ字句/URI/inventory/
  exclusive作成の候補を分離実装した。Mac旧451/新18は同SDKで別実行pass、469連続greenと
  Windows/Linux実FSは未回収。コードHigh中、Mac字句検査をWindows実FS成功へ換算しない。
- 最新依存の公式registry監査26 crateを回収した。lockと異なる候補はKUC0.4.4、
  egui/eframe0.37、gix-odb0.87。KUCがegui^0.36を公開UI型に使うため、egui系は0.36.2を
  保持する候補判断。gixはpack/zlibの互換major相当移行を評価する。resolver/推移更新は未実行。
- 公開KUC 0.4.3を採用し、他23版とprivate SDK hash/objectを更新済み。
  09:08:29Zの公開sparse indexでも非yanked最新0.4.3を確認した。
  root lock SHAは`236f4859f96c8c8bb3aa5464af5df3dfd2cf96e9b01b0fe6405e349a76069133`。
- v91のhost728件は726pass/2fail。2capture helperの51失敗は修復済み。
  host bins38/doc2とcore138+9+43も実pass、v93 linter190/標準AST2/workspaceAST1は実0。
  parity runtime、App全体、全workspace/coverage/MSRVを完了扱いしない。
- hostの残2件は公開KUCの長文texture上限panic。独立最小再現とKUC #108へ結合した。
  full-root tab/group操作のsemantic portはKUC #101で未完。09:08:29Zに両Issue OPENを確認。
  tab groupのdomain/hostテストを、KUC UI完全接続の成功へ昇格しない。
- SDKのlibrary target名照合、秘密値非保存、dual graph、fixed backend公開根拠を修復。
  actual SDK225件/55.743秒/実0を保持。後続callback追加後のinventory/policy853と
  source admission378は実0、分類/F4必須discovery/collection計5回帰も実0。
  続くverifier4source採用後はadmission382/853policyとF4/inventory全22件を実0回収した。
  producer3source採用後もadmission385/policy853、通常SDK225/F4-inventory22が実0。
  これらはMSRV実compileや三OSの代替ではない。
- SDK attempt-01はprepare0/launch2。free12,498,844KiBで12GiB床を84,068KiB下回り、
  Rust/metadata未開始。source/lock照合0、未生成output sealの照合1を保持する。
  KRR/共有cacheへの操作、床/予算/foreign判定の緩和、同attemptの再利用は行わない。
- 未記載MSRV11件をunknownのまま保持し、SDK normal/build閉包75 packageに対する
  exact1.95の加算的証明を事前設計。設計Highの残P0/P1なしは実装合格ではない。
  verifier実装で検出した正規Cargo誤拒否P1四件・不正型P2とregistry形式P1はv2で修復。
  独立High P0-P3ゼロ後actual4source採用、actual module/cacheを固定した候補入口150件0、
  actual通常SDK225件59.409秒0、保護330SHA前後一致を回収した。
  通常150testはv3 High新規P0-P3ゼロ後actualへ採用、1003policy/source395で通常375と
  F4-inventory分類22を全0回収。親がexact375ID/395SHA before-after-current/25保護pathを照合した。
  producerは例外時実exit記録/走査error拒否をv3修復し独立High残P0-P3ゼロ後、
  actual三libraryを採用。actual module originを固定した候補57件0/保護469SHA不変を回収。
  PGID probe前例外の1行修正も独立High P0-P3ゼロ後採用し、actual7moduleを固定した
  候補58件/通常SDK225/F4-inventory22/strict853-853-385を全0回収した。
  親は保護421SHAのbefore/after/現在一致を確認してfreeze leaseを解除した。
  通常58testもv2 High新規P0-P3ゼロ後、150を保持したunionとしてactualへ採用した。
  通常SDK433/F4-inventory分類22/strict1061-1061-source397は全0、exact433ID/58subsetと
  source397/25保護pathのbefore-after-current SHAを親が独立再照合してfreezeを解除した。
  explicit10siteのevent結合とP/LMWの未観測OS実証は未達のまま維持する。
  wholegroup回収/実guard接続/compileは未実施。quoted LF/backtick/Unicode-indentと
  重複しない通常case bindingを満たすparser v3候補は完全rootで再検証中。
  Gitproof v3はconfig漏洩防止/pure完全集合/分類を修復しHigh新規P0-P3ゼロ、actual接続は未実施。
  guard v3は残P1 helper読込み予算、native budget v3はsummary予約/usage会計P2二件で未採用。
  生成helper/B retained provenanceも未証明を保持し、旧controllerを再利用しない。
  通常callbackはWindows改行P1を
  生成bytes固定へ修復し独立HighコードP0/P1ゼロ後actual8path採用、通常41unitを実0回収。
  run-2はsource集合378/全SHA前後一致と旧812値/追加41ID一致も確認した。
  既存81bodyと全obligationのobserver接続設計、三OS実測は別途未完。
  配置unitをactual全body/三OS/公開成功にしない。
- PR #16はDraft、公開headは`3af8d350400beac9b4c020f4a34bcbc644dd333b`。
  review thread全59件をhasNextPage=falseまで読み、未解決8件を確認した。
  current sourceの修復/検証とpush後のreply/resolve、全CI/Ready/merge/公開は残っている。
- `KATANA_REPO`未設定のupdate dry-run回帰1件は実0。実依存更新の全gate完了とは区別する。

最新の細分化した継続記録はOpenSpec `tasks.md`と
`tmp/acceptance/tab-group-continuation-20261023.json`を参照する。
以下の10/22記録は履歴であり、最新sourceの合否に流用しない。

## Historical Snapshot (2026-10-22)

**公開条件は未達。** このsnapshotは現在のsourceに対する判定であり、後続の新sourceを
検証した証拠が追加されるまで有効とする。workspace-content searchはKLE neutral coreへ
実装され、実tempFSを使う11件のoracle回帰とsource-root regressionsを追加済みだが、
現sourceのコンパイル/runtime検証は未完了。

正式枠`tmp/acceptance/source-auth-clippy-types-gates-20261022/`はexit 4、39秒。
workspace fmt-check、正式AST 2件+補助1件、parity strict Clippyは成功。host Clippy中に
KRRのRust buildを検出して自身のstageをyieldし、host Clippyは未完了、後続unitと
11件のtempFS oracle回帰も未実行。postflightは成功し、snapshot/runner/root lock照合一致、
所有stage groupは空。全workspaceの品質gate成功とは扱わない。

上記正式枠は旧root lock `4eeba0a9…d633`に対応し、後続変更には対応しない。
private process oracle用に既存serdeの直接依存edgeだけを追加した現在のroot lockは
`e82619c593a7558fbf59848f03b8d90be21d737ab988731cd33b2a10702f9ecb`、
authoring oracle lockは
`82724ae748805337f6542eb290c0b8dcdc804d36cdee6a2270f921610a89f48f`。
oracleには固定filename collector比較で使う既存regexの直接edgeも追加した。
全package/version/checksumと無関係な依存edge不変を構造比較し、両graphの
locked/offline full metadataを実0で回収した。最新はparent-resultでroot/core/host/oracleの
6manifest/lockを前後照合し、2graphとも実0。worker retry1はhost manifestを含まない
5入力だったため、その不足を遡って補ったとは扱わない。最初のoracle metadataは未cacheの
diplomat-runtime0.16.1で実101、同crateだけ取得後のretry1は実0。lockの版は下げていない。
実crateを呼ぶ2binaryとstrict protocol38回帰はsource実装済みだが、Rust実行は未回収。
依存解決やtarget登録の成功をcompile・動作・三OS証明へ転用しない。
Rust 1.95は導入済みだが、MSRV buildは未実行であり合格とは扱わない。

非公開hostには候補限定disk検索と実tempFS14回帰を追加した。日本語VS16の範囲と
全文snippetの誤期待を修復し、High source review済みだが、型/unit/Clippy未検証。
文書stateとの差は保持snapshot対外部disk変更の検査であり、未保存編集の実入力やUIを
完了扱いしない。汎用検索モーダルの公開root接続はKUC #99へ依頼し、独立作業を継続する。

QueryHistoryのcore実装、unit4、doctest3（compile-fail2）、固定SearchHistoryとの24操作比較、
UI状態混入を拒否するAST回帰2もsource追加済み。事前設計/実装レビューのP0/P1は0だが、
Rustの型・実行・正式AST/Clippyは未回収。history instance/保存/記録タイミングはhost、
keyboard/focus/hover/popupはKUCという境界を維持する。

private process oracleは1040通常+24不正regexの実binary比較loopをsource実装した。
actualCargo来歴producerと外側owner/resource guardへの接続、2binary build、1064case実行は
未完了であり、Pythonのfixture/protocol/process単体をその成功へ昇格しない。
起動境界signalの回収・未join pipeの親close・receipt自己申告のP1を修正し、
Macの限定Pythonは、finite deadline修復後のparent fresh runで61件/skip0/実0、7.552秒。
18対象fileのpath/hashを実行直前直後で照合した。子SIGTERM準備待ちとcleanup割込みも
実handler/実cleanup開始へ同期し、単なる固定待機の延長で処理しない。
既存`just isolated-runner-test`はLinux ownershipをnative Macで扱えず失敗したという報告が
あり、retry1の実log/exit.jsonを回収した。110件/fail15/error2/実exit1であり、
新process単体の成功と区別する。入口全体の合格とは記録しない。

FilenameQuery、partial-invalid filterとcore6回帰/with_query4回帰、実公開collect_matchesの10定義と
1536比較行列を追加したが、Rustの型/実行は未回収。親reviewで誤期待と存在しない
Regex::escapeの使用を修復した。source rootsはnavigationの追加3fileを含む111file/4directory、
Universe SHA2ff87df27485d26f1d432510617579a78865009e5b1d9bb1e73dc6d55173ab2c。
既存145要件IDを維持し、SDKの9path実byte parse/各欠落拒否の回帰定義を補完したが未実行。
host cacheの事前reviewは入力前filter対入力後keyの世代差をP1とし、設計を修正して
再review後に実装した。host40定義はsource-onlyで、禁止メソッド/Windows fixture不一致の
実装review指摘を修復したが、正式AST/型/実行の成功ではない。
Markdown cache/historyのhostもshared snapshotへ接続し、44定義（Markdown42/shared tree2）を
追加した。High source reviewでP0/P1なし、同一空keyの通常trigger非再検索も補足したが、
実Rust検査は未回収。文書切替はraw path/Rc保持のtext registry sourceを追加し、
残るredoとreadonly、実IO error詳細、明示tempFS cleanupの不足をHigh修復した。
registry19回帰定義（Unix限定2/cleanup4）は実行前で、UIやjumpの完成ではない。
文書選択の外側処理も非公開hostへ実装し、coordinator専用19回帰定義を追加した。
独立High reviewでP2三件を修復し、source P0/P1なし。元typed IOを保持し、失敗後の
modal/mode/line効果を固定KatanAの順序へ合わせた。行解決・KUC描画は実装していない。
typed拒否が残るimage/binary/仮想pathを最終対応済みには数えず、Rust実行は未回収。
固定modalの挙動を黙って改善・単純化した実装へ置き換えない。

公開free function禁止/関数30行の既存規則に合わせ、disk公開APIを
WorkspaceContentSearch::search、private protocol公開APIを型のmethodへ整えた。
protocol38/host実FS14の定義を維持したがRust未実行。light checkはroot fmt/OpenSpec/diff0、
oracle fmt1のmod順を親が修復しretry1実0。/tmpへ誤出力されたworkerログは実bytesを
repo/tmpへcopy/cmpした。いずれもsource/profile/実行/mediaの全gate成功には転用しない。
registry修復後のfresh軽量検査は`workspace-search-registry-light-20261022/`で4項目の
実exit0を回収した。Rust source集合・全manifest/lock・OpenSpec changeの1033path/hashは
前後一致し、docs新設計と作業中Pythonは対象外である。Rust型/実行/AST/Clippyは含まない。

private producer/controllerのPython単体とLOCAL owned probesは
`oracle-producer-20261022/forced-20261022-095341/`で104件/7 suite/skip0/実exit0、
66入力前後一致。実11秒TERM待機後のKILL/-9と登録stage group空を回収した。
実guard/Cargo/1064比較、他OS/native UI、公開gateの完成へは昇格しない。
Linuxの正式既存Python入口は`workspace-python-linux-current-20261022/run-4/`で
137件/56.142秒、just/外側/postflight実exit0、107入力集合/hash一致、nice19だった。
採取wrapper失敗のrun1/2、preflight92のrun3は無効履歴として保持し、原wrapper未保全も訂正済み。
この成功はRust workspace全件、native Mac/WindowsやDocker lifecycleの合格ではない。

容量不足でsource更新と完了subagent archiveが一時失敗したが、source保全を確認し、
空き回復を観測後に同操作を再実行した。KRR cacheへの清掃や停止要求は行っていない。
KLE targetは不存在で、既存12GiB下限未満の間にRust検査を再実行/下限緩和しない。

以前のfixture-repair snapshotではparity 752件、core 102 unit/doc 43、format preparation
10件、format document 10件、固定format reference 7件が成功したが、それは旧sourceの結果で
あり、現在のworkspace-content/search/root regression sourceの合格を示さない。
crate公開、GitHub Release、PRレビュー/CI/mergeの完了もこの記録から推定しない。

## Historical Conclusion

2026-10-22: **公開条件は未達**。現在のregistry依存はKUC 0.4.2であり、
再利用する編集処理は承認済みのKLE neutral core、文書状態と接続は独立host、
UIはKUCという境界で実装を進めている。公開/tag/Releaseは全gate合格後に限る。
非公開の修正・検証・レビュー作業を上流待ちで一括停止しない。

### Historical Unverified Changes (2026-10-22)

source-onlyでSDK catalog生成/CLI認証、Format host準備とstale guard、path identity guardを追加・修正した。
親reviewでprivate reader公開範囲違反、未宣言tempfile、BTreeMap欠落、unused import、expect、line comment、
弱い偽造負例を修正し、既存FixtureBuilderを使用する。これらの新sourceは型/runtime/AST/Clippy未検証。
Format host準備は10回帰を定義しreadonly再レビュー指摘なしだが、保存・時間履歴・UI未接続。
path identity guardのnormal-missing/rejected区別とSDK logical key維持もsource-onlyで、High review中。
次のfresh frame `tmp/acceptance/sdk-catalog-format-gates-20261022/` は4 scriptsのみで未prepare/未実行。
予定6段階は正式AST、parity全件、format10限定、旧formatter reference、Clippy parity、Clippy host。
nice19/j1/offline Rust1.99.1/600秒/12GiB/+6GiB/rootlock固定。foreign Rust検出時に自身だけyieldする
controllerはbash -n/shellcheck passだがruntime未検証。現在他Rust activeのためKLE Cargo未開始。
KRRを優先し、停止要求・他chat送信は行わない。docs更新やrelease完了とは扱わない。

SDKの公開範囲/CLI認証はsource-only実装。KUC公式GitHub releaseとsparse indexの最新公開版は
2026-10-22 JST時点で0.4.2（crates API 403は証拠に不使用）。Issue20はOPEN、local green comment
6320796478は未push/未merge。KUC #97はOPEN/0 commentsでUI history依存を別途待つ。

同一packの復元上限は保存SDK sourceで伝播を確認したが、全RSS/mmap/cacheやpack外copyの
厳密な容量保証とはしない。実解決gix-packの版とchecksumが読解済みのものに一致するかも
metadata監査へ含めた。生成・CLI検証への独立authority接続、さらにrelease入口への伝播は
未完了であり、自己整合性だけの既存catalog検査を認証完了と呼ばない。

metadata/lock監査Aの修正fresh実行はexit1/記録12秒/postflight0。
verifier unit2件とmetadata resolve/lockedは成功し、SDK版/checksum/closureと
既存egui/KUC/KMLの監査errorsは空だが、推移依存13件の最低Rust版未記載で
status=pending_unknownとなり停止した。root lock SHAは`1914ac25`、34追加/0削除、
bstrとparityの依存edge以外は既存entry不変。A枠のNOTICE一覧とMSRV実行検査は未実行である。
初target0/free32,839,468→終target4/free32,821,388KiB、非lock source/runner前後一致と
PGID53835終了後group/Rust空を回収した。最低Rust版未記載は不整合と断定せず、
実ビルド等で補う。Rust1.95.0はlocal未導入で、1.99.1での検査をMSRV合格へ読み替えない。
最初の600秒helper/120秒指定不整合によるCargo前exit2の旧ログも保持する。
KUC/KCUの公開判断をKLE内部の非公開SDK監査の技術的依存にはしない。
KLE自身の未検証差分は既存の実行・公開gateを満たす必要があり、省略しない。
KUC新公開版の採用は別途registry公開確認後であり、現在の依存0.4.2を最新合格と主張しない。
PR #16はlive取得でもDraft/head `3af8d350`、未解決P1 4/P2 4。localの修正や検査を
push/reply/resolve済みと読み替えず、required CIの合格証明もまだ回収できていない。

### Historical Verified Snapshot (superseded for current source)

`tmp/acceptance/git-sdk-clippy-borrow-gates-20261022/`はexit0/126秒/postflight0。
unit670 pass/0 fail/ignored/filtered（98.67秒）、正式AST 2+既存補助repeat 1、strict Clippy全pass。
source/runner/rootlock前後一致。Gitstate SHA `245b9582f26936fa236e7d9013ca083b0add0eb575887439ff74ed48c7edf892`、
rootlock SHA `1914ac25...`。target/freeは1,895,956/29,992,088から1,990,852/29,817,572KiB。
owner PGID 47167終了後group空。Issue20 comment 6320796478はlocal greenの記録で、未push/未merge、IssueはOPEN。
このsnapshotより後に追加したSDK catalog/Format/path identity sourceの検証証拠ではない。

過去の`git-sdk-comment-style-gates-20261022/` strict Clippy失敗と
`git-sdk-tamper-fixture-gates-20261022/` AST失敗は履歴として保持し、上記最新判定と区別する。

`git-sdk-tamper-fixture-gates-20261022/`では全670 unitが0 fail/ignored/filteredで成功した。
改変blob/tree/commitの3件も実際のchecksum段階の拒否を確認。続くASTはコメント規約の
1件で停止し、全体exit101/149秒/postflight0、strict Clippyは未実行である。
rootlock/source/runner前後一致、PGID55750終了後group/Rust空を回収した。
意味不変のコメント修正後、別fresh枠で全3stageを再検証する。Issue20はOPEN。

SDK追加後の`git-sdk-borrowfix-gates-20261022/`はcompile成功、unit667 pass/3 fail、
実exit101/記録124秒/postflight0。3 failは全てSDK作成のreadonly objectへcopyする
fixture準備のPermission deniedで、改変拒否assertには未到達だった。返却bytesの
reader破棄後一致・固定lock認証・PACK/delta/上限拒否はこのsnapshotでpass。
source/runner/rootlock前後一致、PGID10766終了後group/Rust空を回収した。
AST/Clippyはfail-fastにより未実行。[Issue #20](https://github.com/HiroyukiFuruno/katana-language-editor/issues/20)はOPENのまま保持する。

追加の限定検証として、`tmp/acceptance/cleanup-sync-case-20261021/`の実Git同期回帰は
1件pass/outer exit0。古い追跡refと欠落tagから新commit/tagへ更新されることを検査し、
source4/runner2 SHA一致、root HEAD/ref不変、終了後の対象group空を回収した。
これはcleanup全体やPR指摘解決の証明ではなく、SDK追加分も依然未コンパイルである。

最新の`tmp/acceptance/reference-op-ref-gates-20261021/`はexit0/記録上136秒・
postflight0で、下記9stageをすべて完走した。正式AST 2+補助1、core102 unit/43 doctest、
固定history29/互換history28、parity649、strict Clippy 4対象が全passである。
不要な参照1文字を除去したsource31 snapshot`b56c85a3`とfull Gitstate`c77d4929`の
前後一致を回収した。初期target2,761,220/free26,776,492→最終target2,846,388/
free26,604,480KiB、du/df実0、限定Rust/group空。owner49650の追加FD観測は終了後で、
実行中FDの証明には使わない。この成功は全workspace・全機能・三OS・公開の合格ではない。

以下の101/339秒の記録は、それ以前の失敗snapshotの履歴として保持する。

`tmp/acceptance/family-type-path-clean-gates-20261021/`の以前の実行は実101/339秒・
postflight0。正式AST 2件と補助1件、core 102 unit/43 doctest、固定egui 0.36.1の
history 29件、互換0.36.2のhistory 28件は全passした。新selection primitiveと
日本語/VS16/ZWJ/CRLF等の実TextEdit対照9件はこのsnapshotで成功したが、
OS実入力・色glyph・host接続・三OSの検証ではない。

parityは648件中646 pass/2 failで、要件が参照する`app/doc_close.rs`の
source-universe欠落が共通原因。strict Clippy 4 stageは未実行である。
検証対象を除外せず、固定sourceに基づく台帳とmachine rootsの整合を修正する。
source27/full Gitstate/runner前後一致、target0→2,388,420KiB、
free33,285,740→30,808,288KiB、最終du/df成功と限定Rust/group空を回収した。
実行中/終了後のowner PID/PGID19203とFDのrawは同dirに保持する。

以降は過去snapshotの履歴であり、上記結果を未実行へ戻す根拠にはしない。
後続変更へ過去の成功を流用せず、全gate・公開は引き続き未達である。

### Earlier Historical Snapshots

- 最新sourceの正式ASTは実101/45秒・postflight0となり、2件が両failした（`tmp/acceptance/selection-reference-cold-resume-gates-20261021/ast-lint.log`）。数値定義・コメント・200行境界・public free functionの違反であり、後続8 stageのcore/history/parity/Clippyは未実行。旧0件/156 filteredの出力を合格へ加えない。source12・runner・全Git状態の前後一致、target0→457,016KiB/free30,936,844→30,484,100KiB・限定Rust/group残存0を回収し、枠を返却した。規則や期待値を緩めずsource-only修正中で、新snapshotでの再検証はまだ成功していない。
- 指摘箇所は定数化、manifest検証とscannerの責務分割、既存domain implへの移行、TextEdit対照の固定入力分離で修正した。親レビュー・rustfmt・diff-checkでは確認済みだが、新しい正式AST・型検査は未実行である。空行圧縮、allow/exclude、テスト削除では回避せず、15件のguard・19件の参照抽出・9件のTextEdit対照定義を維持して次の割当を待つ。
- process観測の制約: 旧`ps comm`のpath basename方式は、このhostで長いpathが省略されるため見逃し得る。確認した旧parity gateとclean-all直後のscanは0行だったが、これをglobalな不在証明として再利用しない。元ログ/実test exitは保持する。新しい観測は`ucomm`の実行名を使い、対象をcargo/rustc/rustdocとrunで指定した検査実行名へ限定する。単一時点の一覧を、未取得の過去時点・任意Rust app全般・子孫回収の証明へ拡大しない。`tmp/acceptance/seed-replace-gates-20261021/preflight-recovery.md`に訂正を記録した。
- その後の新sourceはまだ全gate未回収である。固定参照seedの最新macOS実Git 11件は全pass（実0/5秒・postflight0、`tmp/acceptance/seed-replace-fixed-gates-20261021/`）。helper/test/rootCargo/lock/runner前後一致、target不在、free34,109,356KiB、対象Python残存0。初回10 pass/1 fixture errorの旧ログは保持し、fixtureの自己参照を実在する別commitへ補正した。Windows/Linux・Docker・process所有の合格ではない。容量不足後の指定共通clean-allは実0、Rust cacheはcoldである。下記607件の成功をこれらの後続変更へ流用しない。
- 新しいprocess所有層は独立レビューでmacOSの未確認子孫を成功にするP1が見つかった。一般Darwin backend未対応時は子の起動前に125で拒否する安全修正を入れたが、macOS隔離runnerの対応完了ではない。既存26回帰、追加のnative契約と実lock競合窓回帰、実Docker検証は未実行であり、skipや期待値変更で成功へ変えない。
- 要件の意味参照設計は、独立source/lock authorityと独立候補選択のP1 2件を修正し、再レビューで設計P1なしとなった。参照出現の純粋抽出はsourceレビューで不具合を修正中、認証/全23行/5branchlessの解消とは別である。画像file I/Oは上書きscopeと非原子失敗記録の設計P1を解決してから着手し、UIの独自実装を追加しない。

- 固定KatanAのlockを実TOML解析するとegui/epaintは0.36.1であり、既存のhistory 19件は選択された0.36.2での結果だった。undoer/TextEdit builderの実sourceは両版で異なるため、過去の「固定egui 0.36.2」を固定lockの実行証明と扱わない。公開依存を戻さず、独立した0.36.1 familyの参照入口を追加して検証する。既存0.36.2の成功結果は互換比較として保持する。
- 固定版参照のmetadata-only検査は実0/3秒・postflight0で完了した（`tmp/acceptance/locked-history-metadata-20261021/verification.json`）。103 packagesの再解決は不変、UI family 5件の0.36.1/checksumが固定Git lockと一致し、新lock SHAは`fc3737ae7455dd2e316e50bf6b159eedc5bb9ed5e9f500af821e9d37a6a5205f`。compile/testや全native依存graphの同値性は未証明。検査枠は返却し、KUC preflight完了までCargo/Docker/cloneを開始しない。

- 最新freeze da264180の限定gateは、AST 2+再1、parity unit全607/0 fail/ignored/filtered、同package全target strict Clippy、固定clone監査、要件診断が成功した（実0/187秒・postflight0、`tmp/acceptance/parity-import-fix-gates-20261021/`、全source/4 shell入力前後一致/全Rust残存0）。cloneは固定HEADかつmode/content差なしで、診断後もclean。監視sample一回のdu一時file ENOENTは記録し、最終計測成功と区別する。
- 現行診断は要件145・source612・branch11,027、意味参照未分類23row、branchless参照5件、未結合branch8,337を示した。JSON SHA e407010f...はdiagnostic_onlyであり、分岐分類/実行/mediaの合格ではない。意味参照とbranchless宣言を正確に認証する設計、および隔離runnerへの固定KatanA source供給を独立して進める。完全互換・三OS実入力・公開は引き続き未達である。

- 分割/定数化後のASTは単独で実0/7秒、通常2+再1が全passした。後続の同freeze969eddeeもAST成功後、新cache回帰のimport誤りE0432でcompile停止した（実101/11秒・postflight0、`tmp/acceptance/parity-boundary-fix-gates-20261021/`）。全unit/Clippy/clone/要件診断は未実行であり、既存testと同じ正規module pathへ一行補正した新sourceで検証を続ける。

- 修正後の初回ASTは標準ruleでfailした（実101/5秒・postflight0、`tmp/acceptance/parity-contract-fix-gates-20261021/`）。追加後のテストfile 332行が既存上限300を超え、permission maskの名前付き定数も不足していた。workspace境界1件はpassしたが、600+unit/Clippy/新clone監査/要件診断は未開始。テストを削除せず凝集した5件の分離と定数化を行い、別snapshotで再検証する。

- 検証器unitは最新freeze411e1274で600件中590 pass/10 fail（実101/150秒、`tmp/acceptance/parity-unit-gates-20261021/`、postflight0/前後一致/全Rust残存0）。locked AST・隔離hook・Linux Xvfbの現行経路に対する監査追従と、要件source universeのmanifest hash更新が必要で、Clippyは未開始。実参照cloneにもsymlink先への権限変更によるmode差3件を発見したため、固定HEAD/bytesだけでcleanと扱わずsealと回帰を修正する。要件定義の完全性・三OS実行・公開の合格ではない。

- 公開KUC rootの太字/Undo/Redo/one-shotと保存操作を正式なUI testで各3件、計6件実行し全passした（`tmp/acceptance/formal-basic-save-20261021/`、実0/33秒・postflight0・freeze e7495328の前後一致・全Rust残存0）。実file保存後のUndo/Redoはdiskを変更せずdirtyを保持し、再保存でdiskが更新される。memory/readonly Saveと空Undoのdisabledも確認した。全60操作、時間履歴、native IME、色付きemoji、clipboard、三OSの合格ではない。

- 画像の2primitiveはcoreのMarkdown構文/選択置換と、独立hostのasset path計画へ分離して実装した。snapshot7589a88fではlinter156/AST2+再1/core98+42doc/host125/strict Clippy/history19が全pass、実0/50秒・postflight0・source/runner一致・全Rust残存0（`tmp/acceptance/image-primitives-gates-20261021/`）。新7/10件と誤root/srcを拒否する3回帰を含む。画像取得/asset保存/衝突・補償/実KUC picker接続は未完了であり、画像機能全体の完成ではない。

- 固定eguiの実TextEdit5件を既存14件と同じ独立入口へ追加し、補正snapshot11526cc4ではAST 2+再1・全19件・strict Clippyが全passした（実0/13秒、`tmp/acceptance/history-frame-api-gates-20261021/`、source/runner一致/postflight0/残存0）。focus喪失時にidle feedしないこと、stable前/後とbefore checkpointでUndo先が変わることを実widgetで確認した。host時間履歴接続、実Format保存失敗とKUC nativeの成功ではない。UI選択状態のopaque保存復元とframe観測は汎用契約として[KUC #97](https://github.com/HiroyukiFuruno/katana-ui-core/issues/97)へ依頼し、KLEにUI状態の複製を追加しない。

- 正式検索6件は5 pass/1 fail（実101/30秒、`tmp/acceptance/formal-search-20261021/`、source/runner一致/postflight0/残存0）。ReplaceOneの本文/revision/dirty/historyは一致するが、選択はformal期待26..26に対しcoreの挿入範囲13..18となった。固定KatanAの既存ReplaceTextは元char位置clampであり、検索欄置換は追加機能であるため、selection方針をhumanへ確認中。KUC障害と起票せず、期待値だけで成功へ変えない。後続ReplaceAllは未到達で、単体ReplaceAll等の成功5件を全経路の合格としない。

- headless navigation対照は実0件成功/1件失敗で、全選択後Leftが期待0..0ではなく14..14となった（`tmp/acceptance/history-navigation-control-20261021/`、実101/52秒・前後source一致/postflight 0/残存0）。本文・revision・dirtyは不変で、Down/Undoには未到達。公開0.4.2の基礎selection操作の差を[KUC #95](https://github.com/HiroyukiFuruno/katana-ui-core/issues/95)へ依頼し、重複#96は閉じた。KLEでUI位置を補正せず、他の独立した操作の検証を進める。

- 独立hostのFormat設定portを追加し、補正freeze e6a36dabのstrict host/reference Clippy、AST 2+再1、host 115件（設定10を含む）、旧KML参照7件が全passした。実0/13秒・postflight 0・前後source/runner一致・残存0（`tmp/acceptance/format-settings-clippy-20261021/`）。固定KatanA default assetの一致、設定優先順位/JSONC/Ignore/失敗記録と純粋Format接続を検査したが、context Formatは保存・時間履歴接続までdisabledであり、UI機能の完成ではない。

- 純粋Format追加後の凍結1109/195/root snapshotでは、旧KML 0.19.4参照4件、core 91 unitと42 doctest、履歴oracle14件が全passした（`tmp/acceptance/format-gates-20261021/`）。Bはその後ASTの正規Markdown整形API誤検知とfixture revision magic numberで実101/32秒、Clippy未実行。依存取得Aは実0/4秒、両postflight 0・SHA一致・残存0。KML 0.19.5のMD022移行fixtureは実比較を通過したが、全rule/host Format/保存/実UIまで検査したものではない。正規pathと命名の修正後は別snapshotで再検証する。host Formatはまだdisabledである。

- 補正snapshot1111/195/rootの実検査では、新metadata正負6件と上記の旧参照/core/履歴が全passし、workspace ASTもpassした。一方、標準ASTはhelperのsegment数3をmagic-numberとして拒否し、実101/15秒だった（`tmp/acceptance/format-ast-correction-20261021/`、postflight 0/SHA一致/残存0）。値を定数slice.len()へ統一した後の再検証とClippy3段は未完了である。

- segment定数化後のsnapshot1111/195/rootでは、正式AST 2件と重複workspace1件、metadata正負6、旧参照4、core 91 unit/42 doctest、履歴14、厳格core/reference/linter Clippyが全passした。実0/15秒・postflight 0・source/runner前後一致・残存0（`tmp/acceptance/format-metadata-count-20261021/`）。その後、独立hostの設定portと旧版default解決回帰を追加中であり、それらの新source/依存edgeと実保存/時間履歴/UIは未検証である。

- AST限定修正後の正負回帰13件、既存AST 2件と重複workspace検査1件、同実egui履歴oracle14件は全pass、linter厳格Clippyもexit 0となった。合計25秒、前後1099/188/root一致/postflight 0/残存0（`tmp/acceptance/static-regression-importfix-20261021/`）。KUC DTOの正規originだけを認め、偽装alias/shadow/同名union等の拒否を保持した。これは下記AST失敗の修正検証であり、入力ありUIや全workspace gateの合格には広げない。

- 追加後のcore＋adapterと履歴oracleの厳格Clippyはそれぞれexit 0だった。一方、既存AST gateはコメント形式、helperの公開範囲とnest、KUC設定DTOの独自描画判定でexit 101となった（`tmp/acceptance/static-gates-20261021/`、合計90秒、前後source一致/postflight 0/残存0）。検査の無効化や例外指定をせず修正中であり、全静的gate合格とは扱わない。

- 固定実eguiの履歴oracleは共有sourceを直接参照する独立入口で14件（参照11/差分3）全pass、0 failed/ignoredとなった。差分は7時間列、4x1296全探索、100超pointを含み、doc testは0件と区別する。Cargo実0/29秒、前後1097/188/root一致/postflight 0/残存0（`tmp/acceptance/history-oracle-20261021/`）。親/rootのlockと全authoring gateは維持した。これは状態機械の比較であり、host frame feedや実UI履歴復元の合格ではない。

- 時間履歴追加後のneutral coreは77 unitと42 doctests（通常5/compile-fail37）が全pass、0 failed/ignoredとなった。Rust 1.99.1/`-D warnings`/locked/offline/1 job、実exit 0/10秒、前後source一致/postflight 0/残存0（`tmp/acceptance/core-timeline-20261021/`）。これは時間履歴の専用unitを含むが、固定egui oracle・host接続・最新Clippy/AST・全UIの合格ではない。

- 最新の診断付き正式multipassは1 pass/1 fail、Cargo実101/9秒。具体的な拒否理由は`KUC text mutation did not include a final validated selection`で、実eventは`TextInput("ok")`/`Change("ok")`のみだった（`tmp/acceptance/formal-multipass-diagnostic-20261021/`、前後source一致/postflight 0/残存0）。公開0.4.2の既存KUC #88（現在OPEN）と一致する。KLEでcaretを推測したりselection検査を削除したりせず、この入力回帰は公開修正版へ更新して再検証する。空入力multipassのpassを入力ありや全機能の合格へ広げない。

- headless後始末の修正後も正式multipassは1 pass/1 fail、実exit 101、8秒だった。TexturesDelta panicは解消し、入力ありの本来の`Forward(Forwarder(OpaqueHostEffect))`を回収した。前後source一致・postflight 0・残存0（`tmp/acceptance/formal-multipass-cleanup-20261021/`）。hostが保持する具体的なerrorを検査側が隠しているため診断を補強し、根因を確認する。期待値の削除やKUC不具合の断定でこの失敗を解消扱いにしない。

- 閉じたframe修正後の実multipass二件は、空入力1件がpass、文字入力1件がheadless `TexturesDelta`未処理dropのpanicでfailとなった。Cargo実exit 101、180秒、1 passed/1 failed/0 ignored、前後1094/188/root SHA一致（`tmp/acceptance/formal-multipass-green-20261021/`）。directory名にかかわらずGREENではない。後観測のawk構文失敗は原ログを保持して式を修正し、Cargoを再実行せず残存0/postflight 0を確認した。結果処理前の画像更新情報の後始末を修正して本来の失敗を確認する必要があり、入力効果一回・最終locatorの合格は未確定である。

- 正式UIの強制再layoutは対象一件を実行し、`passes=2, receipts=1`でruntime REDとなった（wrapper 101、150秒、前後1094/188/root SHA一致、`tmp/acceptance/formal-multipass-red-20261021/`）。KLEのharness/薄いadapterへ閉じたKUC frameの保持と最終pass callbackのsource修正を行ったが、GREENは未回収である。下記host105件はその保存時点の成功であり、この後のadapter変更を検証済みとは扱わない。

- 検索修正後の最新host単体は、Rust 1.99.1/`-D warnings`/locked/offline/1 job、上限300秒の一回でwrapper実exit 0、105 passed/0 failed/0 ignoredとなった。`tmp/acceptance/host-gate-20261021/`に実ログと前後1094/115/root manifest/lock SHA一致を保存した。終了後のプロセス観測の自己一致エラーは別記録として保持し、Cargoの再試行はしていない。これにより下記86件以降のhost型・単体は更新されたが、時間履歴の単体/oracle、正式UI、三OS実入力、動画、全leaf検証と公開は未完了である。

- no-op修正前の固定KatanA Markdown比較は3 tests / 12,720 comparisons成功。最新coreへの再実行は未完了。
- 明示的snippet挿入を追加した後のneutral core unitは48 passed / 0 failed / 0 ignored（Rust 1.99.1、1 job）。新primitiveは画像取得やKUC入力後selection通知の実装ではない。
- no-op本文で選択だけ変わる際の余分なrevision/undoを修正した。回帰3件のRED後、公開DTO構築方針も修正し、timeline追加前のneutral coreは55 unit、41 doctests（通常4/compile-fail37）とstrict Clippyが成功した。ログとsource SHAは`tmp/acceptance/core-dto-20261020/`へ保存した。以降のtimeline、UIと固定reference全比較は再実行待ち。
- 独立hostの保存層production sourceをそのまま使う限定probeでは実temporary filesystemの8 unitとstrict Clippyが成功した。host effect pipelineと正式UI Saveの検証は未実施である。
- source-closure検査457件が成功。ただし全leafの意味分類、実execution/media結合と三OS受入は未完了。
- 独立hostの21 tests、strict Clippyとbuildが成功。正式UIの960幅操作検査と全workspace gateは修正後の結果回収が必要。
- 上記host 21件は旧構成の結果。最新sourceはreferenceどおりのfloating 12 trigger、flat context authoring 14/17 code、実ファイルSave、通常clipboard、空履歴no-opと拒否statusを接続した。最新host型/unitはRust 1.99.1/`-D warnings`/locked/offline/1 jobで実exit 0、86 passed/0 failed/0 ignored。親がlog/exitと対象source/lock SHAを`tmp/acceptance/latest-host-20261020/`へ回収した。60 authoring経路、Save/入力/実clipboardの正式UI回帰はsource段階であり、host unitをその実行成功へ昇格しない。個人環境の実clipboardを無保護に上書きする全体実行は行わない。
- dirtyは固定KatanAの更新経路に合わせ保存済みrevision基準へ修正した。過去の「Undoで元本文ならclean」「保存本文へのRedoでclean」という期待は互換性の証拠から除外する。最新hostの変更/復元/再Save/複数Save回帰は上記86件で成功した。固定Document oracleと正式UIの最新実行は未完了。
- 上記86件の後、固定DocSearchRefreshとの差を検出し、query/本文の再計算・保存indexでの巡回・stale拒否の4回帰、不正regex時のnavigation capability/同batch Enterの3回帰を追加した。これらは最新105件で成功した。修正前の実行REDは未回収のままとし、AST/Clippy/正式UIも別途残る。86件を現在sourceの合格へ流用しない。
- 検索移動のselection更新をKUCのannotation/scroll要求へ置換し、host型/unitは最新105件で成功した。正式UIのAX summary/scroll ack/idle/invalid regex回帰は未実行である。中立時間履歴`EditingTimeline`の本体はhostの依存として型検査されたが、専用unit・固定egui oracle・host接続は未完了。整形証跡と対象SHAは`tmp/acceptance/timeline-source-20261021/`に保存した。配布時の移植元許諾表記もpackage listでの確認が必要である。
- KUC #88（入力後selection）、#89（複数行AX）、#91（collapsed caret popup）、#92（非interactive status AX）の各修正版採用と再検査は未完了。
- native macOSで選択時popup/Boldと本文focus後undoを観測したが、focus復帰・空行表示・狭幅制御が未合格。動画の撮影は容量不足で失敗し、usableな動画は未検証。
- 下記の2026-09以前のdependency、gate件数、所有境界は履歴であり、現行状態として使わない。KatanA #336は引き続き公開後の別gateである。

## Historical Conclusion (2026-09-02)

As of 2026-09-02, KLE v0.1.0 is **not release-ready**. No release tag,
GitHub Release, crates.io publication, version bump, staging, commit, or push
is permitted while the local parity gates below remain open.

Historical baseline: As of 2026-08-14, KLE v0.1.0 is **not release-ready**.
The later local-gate progress recorded below does not change that release
conclusion while the fixed-host and three-profile blockers remain open.

Historical entries in this file that claimed a passing `release-check`, a
working Storybook motion artifact, cached font reuse in KLE, or a completed
KatanA downstream adapter are rejected as release evidence. They describe an
older partial/fallback path and do not satisfy the current full KatanA editor
parity, KUC-ownership, same-surface emoji, or actual-host-E2E requirements.

## Historical Update (2026-09-30)

`katana-ui-core@0.3.17` is the exact registry dependency in the current KLE
lockfile. `just check-types` and the macOS `just kuc-contract-check` consumer
contract pass without KLE-owned platform policy, font hash, raw input, or
renderer injection. This accepts only the generic KUC consumer contract.

KUC #66's Linux color-emoji expected-hash correction was published in `0.3.13`.
KUC #65 is closed: source-leaf inventory, fixture generation, and host E2E are
KLE responsibilities. The public `ConsumerArtifactPlanV1` in `0.3.17` remains
an exact ten-stage generic sequence, so it cannot issue distinct stages for the
larger fixed-KatanA source-leaf set. KLE rejects that mismatch; no local UI,
synthetic stage reuse, or unpublished KUC dependency is permitted.
The required generic multi-stage API is tracked in
[KUC Issue #79](https://github.com/HiroyukiFuruno/katana-ui-core/issues/79).

The canonical source-closure artifact still lacks leaf-correlated
`execution-record.json` and media records. Three-OS real-input evidence and
Floem Issue #15's future-incompatibility fix also remain outstanding. Therefore
KLE v0.1.0 is not release-ready.

The Release workflow invokes the reusable three-OS `source-closure` workflow
within its own run, downloads only that run's assembled artifact, and sets the
canonical artifact directory before `release-check`. This handoff is audited
statically; it is not evidence until the source-closure artifact itself passes.

## Historical Verified Facts (2026-09)

| Area | Current result | Evidence interpretation |
| --- | --- | --- |
| OpenSpec document consistency | `scripts/openspec validate v0-1-0-language-editor-extraction --strict` passes | document structure is valid only; it proves no implementation leaf |
| whitespace integrity | `git diff --check` passes | no whitespace error in the current KLE worktree; it proves no runtime behavior |
| KatanA reference | required fixed reference is `4f6a6287c650a38633c7baeb544a92e739c68567`; the live checkout is not evidence because it is at a different revision and contains unrelated local changes. A detached source tree produced the `macos-latest` capture on 2026-08-26. | KatanA remains read-only. Windows/Linux native captures, three-profile provenance/assembly, and actual KatanA host evidence are still required; the macOS source capture alone cannot satisfy any of them. |
| KatanA runtime adoption | on 2026-09-04, fixed-source `just katana-host-e2e-context-menu` passed 5 source-inventory tests and failed its host bridge test with `UnavailableBridge`: fixed `KatanaApp` exposes neither document bootstrap nor editor-target input, while editor/context-menu routing remains internal. | This is the expected pre-adoption state. KatanA #336 is a downstream task after final v0.1.0 publication. KLE must not fabricate a bridge or alter the read-only source. |
| source closure / parity checker | `cargo test -p katana-parity-check --locked -- --test-threads=1` passes 230 tests after RC/final mode separation. | `katana-parity-check --mode kle-release` requires source-derived KLE/KUC evidence and keeps every host result `downstream_required`; `--mode downstream-full` rejects that state until KatanA #336 records same-leaf host execution after publication. |
| AST lint | `just ast-lint` passes after splitting the KLE artifact relay and restoring strict Storybook contract boundaries | the rule still rejects KLE-owned text surfaces, presentation, selection fields and fallback codecs; test-only negative fixtures are excluded from production source scanning rather than accepted as production code |
| KUC generic quality gates | `katana-ui-core@0.3.17` is the current exact registry dependency. | KLE resolves it with the `egui` and `text-raster` features. KUC's generic contract is dependency evidence, not KLE release evidence. |
| Storybook unit/contract suite | `just check` on 2026-09-04 ran the KUC v0.3.5 46-frame motion test to completion: 1 passed, 31 filtered, 461.55s. Its workspace suite also passed 361 tests. | KLE must not replace the required one continuous full-plan video with segmented clips or a KLE-local compositor. This is KUC-consumer evidence only; it is not full-editor Storybook coverage. |
| KUC root contract | partial: `0.3.17` generic consumer passes on macOS; source-closure full-editor coverage is absent. | KUC owns the retained text-command root, raster/artifact writer, and physical selection continuation. The ten-stage plan does not establish a leaf-correlated KLE full-editor artifact. |
| KUC Unicode retained-root artifact | KUC #66's Linux expected-hash correction is published in `0.3.13`; KLE's current local acceptance is macOS only. | KLE still requires independently recorded Windows/Linux real-input, exact `⭐️` VS16 color-glyph, measurement, and hit-test evidence before publication. |
| KLE platform text / emoji | invalid as parity evidence | the current KLE checks only code-point retention, an identifier string containing `⭐️`, `egui::FullOutput.shapes`, and aggregate paint plans. None asserts the final opaque KUC-root pixel glyph, shared catalog identity, or KatanA-host effect for Japanese IME, exact color `⭐️` VS16, or ZWJ behavior |
| actual KatanA host E2E | fixed KatanA cannot execute KLE before it adopts the published final crate. | KatanA #336 must run physical host E2E against the exact final registry dependency after publication. KLE/KUC must not create a fake bridge or edit the read-only reference. |
| source analysis | incomplete | direct editor, preview, document-tab, diagnostics, and editor-frame breadcrumb/source-address seeds are documented, but the required `syn`-derived closure/branch catalog has not been generated |
| current fail-closed parity gate | `just check` keeps the advisory `katana-parity-check --mode rc`; `release-check` invokes `kle-release-parity-check`. Both reject missing canonical source-closure artifacts; `kle-release` requires source-derived three-OS leaf binding and distinct KUC stages. KUC #65 assigns source-leaf/fixture/host-E2E work to KLE, while the public v1 plan remains fixed to ten stages; [KUC #79](https://github.com/HiroyukiFuruno/katana-ui-core/issues/79) tracks the generic multi-stage API. `full-parity-check` remains a post-publication downstream host gate. | Local KUC/KLE test success cannot be promoted to release readiness until the three OS closure and leaf-correlated KUC evidence exist. |

## Historical Baseline Evidence

The following rows preserve the 2026-08-14 gate record. They are historical
failure evidence, not the current result of the commands above.

| Area | Historical result |
| --- | --- |
| source closure / parity checker | 2026-08-14 `cargo test -p katana-parity-check --locked` fails: `leaf_inventory_tests_rejections.rs` imports `leaf_inventory_entries` and `leaf_inventory_types` from an invalid sibling scope (`E0432`) |
| AST lint | `just ast-lint` fails in both `ast_linter_*` suites |
| KUC root contract | incomplete |
| KatanA downstream host E2E | required after final registry v0.1.0 publication |

## Invalid Artifacts

The previously named `target/acceptance/kle-storybook-motion-artifact.*`
files, counters such as `editor_egui_frame_rendered`, `font_emoji_loaded`, or
shape-count/jitter reports are not current v0.1.0 evidence. The same rejection
applies to the current KLE `colored_vs16` string predicate,
`egui::FullOutput.shapes` checks, and aggregate paint-plan checks. They may not
be shown as successful review material, included in a release checklist, or
used to justify publication because they can originate from a fallback renderer,
partial frame, local font path, Storybook-only state, or a glyph that is not
the requested VS16 color emoji.

The replacement artifact contract is defined in:

- `docs/v0-1-0-parity-manifest-schema.md`
- `docs/v0-1-0-editor-requirements.md`
- `docs/v0-1-0-kuc-text-command-root-design.md`
- `docs/v0-1-0-kuc-diagnostics-status-design.md`
- `docs/v0-1-0-external-host-e2e-design.md`

Only numbered PNGs, contact sheet, GIF, and MP4 produced from the same opaque
KUC root frames as the matched execution records may be review artifacts. They
remain supplementary: each stage also requires a source branch, public KLE
RawInput, KUC record/AccessKit proof and a class-appropriate declared effect.

## Current Release Preconditions (2026-10-20)

以下は承認済みの現行境界であり、後述の歴史的条件より優先する。
全機能互換、厳格検査、三OS実入力、正確な色付きVS16 emoji、動画と公開の
完了条件は変更しない。

1. 必要なKUC修正を含む全registry crateが先に公開され、cleanな外部解決でも
   同じ公開版を取得できること。現在の0.4.2という解決値だけで機能修正を承認しない。
2. KLE coreに再利用可能な編集・Markdown・検索/置換・履歴を置き、
   UI・glyph・計測・hit test・IME表示はすべてKUCに置くこと。
   独立した非公開hostは実文書状態・外部I/O・core/KUC接続だけを所有すること。
3. 要件定義そのものを固定sourceの到達経路・branch・branchless処理と照合し、
   未分類の要件やsource leafを除外せず、全要件の意味分類を完了すること。
4. 各leafで独立hostの実入力前後、実core効果、KUC同一rootのrecord/AX、
   必要な実ファイル効果を同一runへ結合すること。契約planや構築成功を編集実行へ
   昇格せず、unsupportedや欠落selectionを成功へ変換しないこと。
5. macOS/Windows/Linuxの実IME、日本語と正確な`U+2B50 U+FE0F`の色付きglyph、
   計測・hit test・AXとnative provenanceを実editor rootで検証すること。
   外部画像/clipboardは実取得・cancel・失敗・readonly・復元・実assetを検査すること。
6. 全仕様のStorybookで同じ操作とrecordに対応するKUC-owned PNG/GIF/MP4を生成し、
   hash・寸法・freshness・decode・frame内容と動作を自動検証すること。
   画面や動画はユーザーの判断材料であり、自動意味検証の代わりにしないこと。
7. 依存更新、fmt、strict Clippy、unit/IT/E2E、AST、coverage、参照oracle、
   source/consumer/media/release gateを緩和せず通し、Draft reviewの指摘を処理して
   P0/P1ゼロ、Ready、required CI、merge、GitHub/crates.io公開と整理を回収すること。
8. KatanA #336は公開後の採用・実ホストE2Eの別gateとし、KLE公開前の循環依存にしない。
   KLE独立hostの証拠をKatanA実ホストの証拠として流用しないこと。

現行のUndo時間grouping/選択とRedoの差、最新正式UI・oracle・全体gate、全source意味分類、
live stage/media結合、三OS実入力は未完了である。静的検査・限定probeの成功では公開しない。

## Historical Release Preconditions (2026-09)

以下は当時の条件を保存した履歴であり、現在の所有境界や公開順を指示しない。

Publication work may begin only after all conditions below are passing in the
same source/KLE/KUC/generator fingerprint set:

1. The KUC release that supplies every KLE-resolved direct and transitive
   `katana-ui-core*` dependency is published first, each required crate version
   is visible on crates.io, and a clean external KLE package resolution selects
   exactly that KUC release set. `katana-ui-core@0.3.17` satisfies the current
   registry-availability condition. KLE must not tag, create a GitHub Release, or publish either KLE crate
   before it verifies that exact resolved version.
2. KUC publishes and strictly tests the generic opaque TextSurface/CommandChrome/
   ContextMenu/TabStrip/BreadcrumbNavigator/SourceAddressBar/StatusStrip/
   DiagnosticsPanel/WorkspaceViewport/PreviewSideRail/OutlineNavigator root and
   shared platform font catalog.
3. KLE becomes an opaque consumer with no aggregate, local text/gutter/popup/
   glyph/compositor/fallback path.
4. The source-derived `syn` closure, action-origin catalog, decisive branch catalog and six joined
   manifests compile and fail closed for every mismatch.
5. Every source-derived and user-mandated leaf has a unique RawInput path,
   current KUC record/AccessKit node and a class-appropriate declared effect:
   host-effect leaves have a typed mapping and actual KatanA effect, while
   retained-UI leaves have a same-root transition and unchanged bootstrapped
   host observation. Required `Unsupported` outcomes are absent.
6. Native external image/clipboard leaves run unattended with the isolated
   driver, clipboard restoration and final KatanA asset/Markdown/no-mutation
   evidence.
7. Full-spec Storybook generates only KUC-root PNG/GIF/MP4 artifacts and
   validates their hashes, dimensions, freshness and decoded frame equality.
8. `cargo fmt`, warnings-denied clippy, workspace tests, strict AST lint,
   KUC contracts, parity checker, actual host E2E, Storybook artifact gate and
   coverage all pass without exclusions or relaxed assertions.
External publication checks are intentionally deferred. Passing a tag or
registry check before these local preconditions would not establish KatanA
editor parity.
