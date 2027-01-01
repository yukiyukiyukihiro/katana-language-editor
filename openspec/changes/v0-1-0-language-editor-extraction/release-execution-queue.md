# KLE v0.1.0 公開作業一覧・再開地点

2027-01-01 JST。`release/v0.1.0-candidate` で続行。12/30〜1/1のログは `tmp/acceptance/resume-20261120/kle-1230/`。
**正式公開まで再開。KUCでの動作確認は通過点。** 比較用3 lockの許可待ちは解消。既知失敗の同一層での解消後に通常pushの全件検査を通し、候補SHAでC4・C5の経路と証跡を結合する。三OSのsource-closureとD2 Native CopyはGitHub標準環境、実IMEだけは専用環境で行う。C3の[134箇所](branch-execution-support.md#L103)は現行T2に存在。12/29の記録は `tmp/acceptance/resume-20261120/kle-1229/`。

## 12/31 公開候補の再開手順

- [x] `961b6966` 一括クローズを実収録し、`345cf602` で再試験の欠落判定を修正。`just parity-verify-local` は同じ1,394 ID（1,348＋46）、無視0、先行再試験3件も成功。原本 `tmp/verification/parity/f5e0a2b2d4b249c2afc609abafe78a38/`、`parityComparisonFinal.log`。これは lock `bd25250a` の結果で新lockや正式三OSの合格ではない。
- [x] `22fd1b9` D2のrustdoc結合・個別集計を分けて検証し、重複、欠落、別集計での相殺を拒否。Python 3.11で204件成功。`3aae6a6` は起動時の監視で同じコードの取得を削減。cold起動・既存profileへの全イベント転送・0.5秒内のframe/EOF・実回収を維持。失敗と再現条件は `timing1231.md`。
- [x] `6083815` 主lock `d6f1cd85` は15件更新、727件の依存辺は不変。直接40件中39件とCI用npm 2件は公開最新版。外部Action 7種62参照（install-action 2.91.13含む）を照合、actionlint成功。`boundedGov31.log` はガバナンス188、行数3,983違反0、診断115、通常1,639失敗・無視0、後続4実行も成功。
- [x] `candidate31.log` は同じ3ファイルのSHAを前後で固定。fmt、型、Clippy、KAL、core 165、egui 36、interface、下流診断、KUC契約41が成功。両package（90/39ファイル）、本体dry-run、文書80件、描画10枚成功。原本の再照合は `candidateReplay31.log`。17工程中、次のキーボードと公開阻害監査は失敗。
- [x] [KUC #276](https://github.com/yukiyukiyukihiro/katana-ui-core/pull/276) は必須7件成功でマージ。[v0.11.0](https://github.com/yukiyukiyukihiro/katana-ui-core/releases/tag/v0.11.0) のタグ・配布元 `758cd4e0`、非yank、checksumを照合。独立したregistry利用側でEnter・Shift+Enterが各1変更、送信なし（`kucFinalScope31.log`、`kucRealConsumer31.log`）。KLEの選択位置と実IMEは別検査。
- [x] KUCをcrates.ioの `=0.11.0` に更新。0.9.3と0.10.0は [前方削除](https://github.com/yukiyukiyukihiro/katana-ui-core/issues/274) と [Shift+Enter](https://github.com/yukiyukiyukihiro/katana-ui-core/issues/275) がmacOS・Linuxで失敗（`kbLinuxRepro.log`、`k10macActual.log`、`k10LinuxRepro.log`）。文書入力の `projection.rs` で送信無効と `EnterOrShiftEnter` を組み合わせ、選択は公開rootから受け取る。macOS `replay-0.11.0/result.json` はhost 10、app 14、editor 2がすべて成功。隔離Linux `kucKeyboardLinux11.log` でも同じ編集2件が成功。`kucProof11.log` で入力4,422件と実行体3件の前後一致を確認（本文書追記前、lock `c336fba0`）。
- [x] 版・機能の検証、旧版拒否19件、4参照更新、actionlint 9件、収集前2件、ガバナンス196件が成功。収集入力は9件更新、追加・削除なし。KUC更新後も4ターゲット×3構成で配布経路にFloemなし（`kucRealSet31.log`、`kucPolicyAfter31.log`、`kucActionsAll11.log`、`kucGovernance11.log`、`kucAd11.log`、`kucTrees11.log`）。正式CI・実IME・D2の証明には数えない。
- [x] 本人承認の配布境界は本体・eguiの2件。非公開Floemの将来互換警告はB6に分離。全体と全非Floem経路を同じ入口で検査する。`distribution31.log`：梱包・検証ビルド成功、同梱lock 67/229件にFloem・block・Git依存なし。`scopeCross31.log`：4ターゲット×3構成の全機能依存グラフ12件。macOSの全体だけblockあり。OS実行証明とは区別する。
- [x] `scopeGovernance31.log`：収集前2件、ガバナンス196件、200行検査3,986件で超過なし。`scopeAdmission31.log`：追加3・変更3・削除0、三OS割り当て5,246件は不変。`compatConsumer31.log`：実Cargoの既知警告、直後の正常判定、公開経路での同警告拒否を照合。単体のblockをテスト対象にした `compatProbe31.log` は開発用依存不足のため、利用側から再現した。
- [x] `5b1794a4` で `just JOBS=1 VERSION=v0.1.0 release-blocker-audit` を再実行、終了1（`kucAudit11.log`）。両crateの梱包と検証ビルド・本体dry-run成功。未公開4項目に加え、KUC利用側証跡の生成に必要な三OSのsource-closure原本がない。KUC版・Floem警告の判定では失敗していない。
- [x] 同候補の通常pushは送信前に終了1（`kucPush11.log`、`candidate-push-timing.md`）。Linuxの全4,050件成功、無視0。rustdoc 1.99.1 の一覧だけ時間行のない二集計を拒否。`d2ListRed11.log` で再現後、一覧のみソース位置・空行境界・各集計を検証。実行結果の時間行と件数、重複拒否は維持。`linuxProbe11.log` と `docsReplayGreen11.log` は同じLinuxで実行した80件・既存macOSの80件・拒否された一覧が一致（必須2件を含む）。正式な受領書ではない。
- [x] `57e565f` の通常pushはLinux 4,050件（比較1,348件）、文書80件、Python 204件に成功。次の比較用V8取得で送信前に終了1（`docsPush11.log`、`d2-push-timing.md`）。`v8Red11.log` で再現、準備時にlockの版とLinux CPU別の公式SHAを検証し、通信不可の実行時も再照合。`v8Green11.log` と `v8Oracle11.log` で単体ビルドと整形7＋履歴44＋本文等89件成功。
- [x] `v8After11.log` では末尾のStorybookで出力親がなく終了1。既定親のみレシピで作成。`motionBound11.log` で同一実行体の親なし拒否・10枚生成・上書き拒否を確認。`v8AfterGreen11.log` はKUC 41件、interface、下流診断、媒体生成と順序検査成功。詳細は `v8-after-timing.md`。収集入力は1,006件から1,007件へ、割当5,246件は不変、事前2件＋ガバナンス199件成功、3,987ファイルで200行超過0（`v8Ad11.log`、`v8Governance11.log`）。
- [x] `ebc1383` の隔離比較で1,336成功・12失敗、送信前終了1。`v8-timing.md`、`gateRed11.log` で12件を再現。V8準備と媒体出力先の旧文字列がRust側に残り、繰り返し現れる条件の先頭だけを変える負例も別の箇所を変えていた。実行はentrypoint.shとstorybook.just、独立した期待値は `scripts/governance/contracts/`。期待値を実装から生成しない。
- [x] Rust検査と `check-reviewed-references` の軽量検査が同じ承認原本を読む。通常pushと三OS CIの入口で旧手順・欠落・順序・出力先の違いをコンパイル前に拒否。`gateEntry11.log`、`gateEntryLinux11.log`、`gateFinalReplay11.log`（起動込み0.0276秒）。`gateFinal11.log` で同じ174件成功。KAL関数長の再設計後にKAL・Clippy、fmt、事前2件、ガバナンス204件、行数3,989件成功。入力1,012・割当5,246（`gateAd11.log`）。正式実行結果には数えない。
- [ ] 修正候補の通常push→新Draft→レビュー・三OSのCI→公開前監査を再実行。旧Draft #16の8件はローカル照合のみ（`prReviewMap.log`）。専用IMEは1/1 12:15の登録0台・driver SHA名0/3（`imeGatePool11.log`、`imeGateVars11.log`）。収集のみの結果は実行union、D2 Native Copy、#11の専用IME、同一runの証明を代替しない。

- [x] `verifyCompHost31.log` は公開判定174件と固定版Floemの信号経由の文書保持に成功。通常ビルドでの未使用依存警告に対し、シグナルの型と中立文書の接続をコンパイル時にも保証。`scopeFinalRust31.log` の通常ビルドは未使用警告なし、非Floemの全10経路で将来互換警告0件。KUC更新前の記録であり、最終候補のB6とは別。

## 過去の検証記録

- `6f7d3241` の通常pushは隔離Linuxで失敗、送信なし。`pcComparison1231.log` は同一1,347 IDで1,346成功・一括クローズ結合1件は別収録。Storybook 481成功・3失敗。`resume-linux.md` にイメージ・lock・最小再現を記載。
- `7fba1e9`: `linuxRepro.log` → `linuxConfirmed.log` で3件失敗→3件成功。全選択から末尾改行後22を確定して検索し、KUC #160以降の確定選択・focus復帰と二重復元の拒否を検査。`finalAstChecked.log` はRust全1,775件と整形成功。`finalGovernance.log` は収集前2件、ガバナンス188件、200行検査3,982件で違反なし。
- `5b9ab9d`: Action固定4箇所とLLVM計測を更新。`resumeGateEquivalence.log` で一般PR 26→26、公開PRとdispatchは重複分だけ除き61→35、固有コマンド減少0。公開前検査自体の合格とは区別する。
- `041aaa8`: C4の旧診断7,659分岐は `preAdoptC.log` で実行義務23、テスト補助116、未確定7,520。補助は実行に算入しない。正式三OSのprofileから再導出してC5を結合する。公開ゲート174件とClippyは個別成功。
- `72a0a143`: 許可された3 lockと主KMLを更新。`lockedSets.log`、`oracleVerify.log` で3件のlocked treeと履歴・整形・固定KatanA比較175件が成功。manifestの未使用依存警告は残る。比較元のKatanA・KDV・egui・旧KMLは据え置き。
- `1fb0f332`: 公開KUC 0.9.3・KAL 0.7.1の配布物、タグSHA、変更前後のソースを照合。`inventory093.log` のmacOS実収集は6プロセス正常終了、候補1,974、対象1,959、別OS割当3,278。同じ集合でsource・inventory・planの各digestを再導出。`admissionHead093.log` はコミット済み995入力と承認1件が一致。三OSの実行証明ではない。
- `cases093.log` で履歴・Undoの固定24件を同じ順に実行し、各run内のソース・lock・実行体不変。`verifyRetry.log` の限定1件、関連40件、コア165件、egui 36+1+18件も成功。KAL 1,774件、ガバナンス177件、行数3,968件超過0。`consumerTests.log` は119件、`d2selected.log` は実名指定の公開条件負例11件成功。
- `c80ef2be`: cfg所有範囲と分岐のvec復元を共通化。`verifyRetry.log` のPC選択76件に分割前22件と追加2件を含む（`splitRan.log`）。診断の空profileを実行対象なしとは扱わない。PC全件、C4・C5、D2受領、B6は別判定。
- `eabadfd`・`e46111b`: `hostSurface.log` のapp 25・host 37は、標準出力に診断が挟まる2件も含め `surfaceIDs.log` で全ID一致。追加のhost 78は `hostExtras.log`。確定前の改名、同一フレームの色変更、検索フォーカス、未読込文書、診断失敗を検証。コミットの13件は `surfaceCommit.log` でSHA一致。
- `ace5d50`・`22cc891`: `gateIds.log` で公開条件の全173 ID（1＋11＋161）一致。D2の環境、フレーム、入力の検査8件と同一バイナリの残る30件は `nativePolicy.log`・`workspaceCandidate.log`。旧名の拒否を含む。実IME受領書の発行ではない。
- `verifyRetry.log` の中立API・下流・KUC契約・機能検査は終了0。13シナリオ、app 18、functional_editor 23、行番号の対照3件が成功。比較用lockの更新後、Linux推移依存4件の更新前。
- `4b5e7940`: 主lockのLinux AccessKit経由4件だけを更新。`zbusTOMLFinal.log` は727パッケージの版・checksum以外の変更0。`zbusMetadata.log` はMSRV・配布元・両公開グラフを照合。`zHead.log` は995入力＋承認がGitと一致。`zbusJoin.log` はmacOSで候補1,974とOS割当5,237が不変。実行結果ではない。
- `56ce997`・`0059b1c`: `finalZ.log` でLinux対象のaccesskit_unix、fmt・KAL、フレーム74、公開判定173、ファイル送信2、両crateのpackageが成功。`casesZ.log` は依存変更前後の24 IDと順序が一致、各実行中のsource・lock・app・hostが不変。
- `prReviewMap.log` はDraft #16の未解決8件とテストを対応付けた。KDVの1件は12/29の結果。リモートのHEADは `3af8d35` のまま、旧Draftは保存し、新Draftのレビューでも回帰を照合。`poolZ.log` は専用登録0、driver SHA名0/3。`releaseInputsZ.log` の対象版とOpenSpec strictは終了0、現runのD2受領書がなく終了1。
- `finalZ.log` は本体の公開dry-run・未公開検査まで終了0。正式な `release-blocker-audit` は終了1。タグ・GitHub Release・両crate未公開の4件に加え、KUC consumerのsource-closure原本不足とB6。全公開前検査の成功ではない。 `timingZ.log` の監査は266.443秒。
- `07c10c6`: macOSの座標取得モジュールと再読取を修正。 `hostZ.log` は限定7件成功後、計測側が実行体パスを誤認。 `hostRetry.log` でCargoの実出力を採用し、限定7件と全lib 91件が同じ実行体で成功。 `admittedCommitZ.log` は承認込み996件をGitと照合。実窓やKatanA #336の検証とは別。
- `5fe11b1`: 固定SDK照合後の分岐判定を `inspect-source-candidates` に追加。 `pcZ.log` は原本から構築したテスト用profileで全7,659件のID・並びを照合。実行義務23、テスト補助1、根拠未確定7,635。入替・埋込だけの検証結果を拒否。未解決の内容は不変。正式な同一runの分類および実行を代替しない。
- `e98c8a4`・`20f4772`: `pcZ.log` は固定eguiと現行版の削除操作46件、入力と要件表57件に成功。 `liveIDsZ.log` で各ファイルのテスト名も比較。 `sizePC.log` は3,970件で200行超過0。旧静的一覧を現行の合格経路に戻さない。
- `e997cdc`・`9295811`・`63d40fa`・`6222b9e`・`30f1979`: `pcJoinEnd.log` で1,346件から選んだ名前解決・登録・操作候補等168件成功、要収録1件、要件診断79件成功。`proofInventory.log` の要件一覧10件は既実行の内数。`pcZ.log` の8工程は終了0、外側は読取専用コピーの回収で終了1。 `cleanupPC.log`・`cleanupProof.log` で専用領域の回収と最小再現を確認。`rust-verify` のTMPDIRを上書きせず、RUNNER_TEMPを同じTMPDIRにする。
- `48d23d9`: 分岐検査の1テスト内だけで検証済み参照を共有し、SDK不足時の拒否理由も検査。 `cmpPC.log` は同一コマンド・全1,346 ID・分岐3分類一致で301.212秒から257.188秒。
- `7a115706`・`f2a23c01`・`f187ee51`: 添字と行番号の不正表記を拒否し、旧タスク・旧一覧を分離。`idProof.log` で従来1,346 IDの削除0、添字の負例1件を追加、関連23件成功。`archivedTask.log` は独立した旧タスクの11件。旧一覧7件は静的照合だけで、実行数に含めない。
- D8 `pcReplay.log` の一括クローズ4操作で各16原本を取得。最初の結合は固定ソースとの対応が未生成で終了101。同一原本で `pcBinding.log` のemitとverifyを順に行い、同一IDの明示実行が成功。`mediaVerify.log`・`bulkProof.log` で12画像・8保存原本、16箇所、4候補、別操作12組の拒否を照合。正式な実IME・host証跡とは別。
- `47e8588`・`8c1a592`・`79b1866`・`a6160e5`・`51b0e98`・`ba8dac1` で残り64ファイルを責務別に収録。`pcProof.log` はfmt・KAL、選択124＋27＋7件、旧失敗2件の限定再現に成功。`proof158.log` で分割前後のID照合、`committedProof.log` で検査時とGitの1,066ファイル（収集995＋承認を含む）が一致。作業ツリーの行数検査は3,971件、違反0。
- `tmp/verification/parity/6751fd8eb6c44596ac5c571fafbbc4f4/` に検査時の入力と列挙、2件の再現原本と判定を保持。`f187ee51`＋当時の作業ツリー、lock `2b65c77d`、PC実行体 `3bf2e701`。全1,347＋46件は列挙であり全件実行ではない。正式検査では最終候補に対して再現から開始する。
- C4 [file_openの25箇所](branch-execution-support.md#L175) は `route25Aligned.log` で固定Gitと照合。旧診断を三OSの正規入力に昇格させない。`osProbeNice.log` は現行CLIで不正UTF-8、別OS名、空文字を全件拒否し、出力ファイルなし。Justfileから参照する4レシピが追跡対象で、内容も検査時点と一致。
- F3 `trailerPrefix.log` は `3af8d350..f187ee51` の397件中、`85933d7c`・`ac31dd3c` に `Downstream-Issue` なし。さらに `be313bf4..f791bdc3` の公開済みmaster 8件に `Issue` がなく、既存枝へのpush時に再検査される。`issuesNow.log` は13件すべてOPEN、必要な5件の依存情報あり。旧枝とDraftを保存する新候補、別作業25件の独立コミットとも承認済み。
- `historySigned.log`: 旧枝 `6389f222` と新候補 `826e327f` は同一ツリー。97件で署名・各ツリー・親の対応と順序・作成者・日時を照合し、本文差分は上記2件の `Downstream-Issue: #8` 追記のみ。旧SHAはこのログで候補に対応付ける。`7d7b06c7` は重複19件を照合した上でスキルとDraft手順の25件を分離。
- `remoteFinal.log` は12/30 06:40 JSTに登録0・3 OSともready 0、driver SHA変数0、Floem #1086はOPEN。Draft #16のHEADは未反映で競合、タグ・GitHub Release・両crateは404。
- `runners.log` と `stationVars.log` はKLE専用登録0台、リポジトリ変数のdriver SHA名0/3。手配は[KLE #11](https://github.com/yukiyukiyukihiro/katana-language-editor/issues/11#issuecomment-8121634524)で依頼済み。`issues093.log` のFloem HEAD 9e777069はwgpu 27.0。`sparsePublic.log` はタグ・Release・両crateの公開索引404。

## 初版候補の送信前検査

- `64e5966a` は候補名を初版に限定して解決。初回は履歴398件を通過後、Darwinの所有権検査で起動前に125（`pushCandidate.log`）。`b78fd4f` はpush単位で親子のGit入力が一致する場合のみ依存判定を共有。固定12件の差分0、32.719秒→13.490秒（`pushBefore.log` / `pushAfter.log`）。全398件中変更13件、指定漏れ0。毎回のIssueとlocked metadataは維持する。
- `b73f7d4` は起動済みColimaの同一作業ツリー上でLinuxの所有権検査を実行。別checkout・別HEAD・欠落・古い記録は拒否。固定KatanAでvalidate成功、参照なしで実失敗、いずれも回収確認（`ownedCandidate.log` / `linuxTransportReject.log`）。テスト用の実コンテナはネットワークなし、両ソース読取専用（`isolatedMounts.log`）。
- `pushLinux.log` はLinux arm64、image `0fd533af`、lock `2b65c77d` で `cargo check --workspace --locked` が101。eguiとFloemでFontconfigの動的ロードが不一致。最小再現 `cargo check --locked -p egui_system_font_provider -p fontique@0.14.0` は同じE0432。非公開のFloem接続部だけでLinuxの機能を揃え、lock `bd25250a` で同じ再現成功（`fontRepro.log` / `fontFixed.log`）。`just check-fontconfig` も実Linuxで成功。全workspace検査を置き換えず、B6のmacOS警告とは別に判定する。

- `4e5ee4c` の送信前検査はLinuxの参照照合で失敗し、送信前に終了1（`pushFonts.log`、`verification-timing.md`）。該当バイナリは成功1,345・失敗1・無視1。変更済みの `diagnostic.docs-request` と230参照を照合し、古いテスト用SHAを修正した。Rustと事前検査は同じ固定値を使う。正例2・負例6は `pinLive.log`、全域の200行検査3,978件違反0は `pinGov.log`。
- 同一Linux arm64イメージ `4b8b0781`・固定KatanA `4f6a6287`・lock `bd25250a` で失敗を再現後、同じ `reviewed_file_and_symbol_references_bind_without_claiming_execution` が成功（`roleRepro.log` / `pinLinux.log`）。テスト用4依存の最適化前後の試験本体は108.28秒→63.66秒（ビルド別、`profile-timing.md`）。全件再検査・送信は未実施。

- `699b9576` は折返し時の選択矩形を、切り取り前と後を区別して実描画と照合する。公開KUC 0.9.3・lock `bd25250a` で `kcFinalRoot.log` の入力1,760件不変、13シナリオ、Rust試験132回（重複除外127件）、macOS実窓2フレームすべて成功。起動は `just storybook`。三OSの実IME・D2受領書や公開判定ではない。
- 21:05 JSTの `kucReleaseStatus.log` ではKLE専用runner登録0、IMEドライバーのSHA変数0/3、Floem #1086 open、旧Draft #16のみ。候補の送信・レビュー、v0.1.0のタグとReleaseは未実施。

- `b3efa7b` に参照の事前検査とテスト用最適化、`67b771b` にKAL指摘後の注釈設定と描画判定の分離を記録。後者は検査器のみの変更。`kucAstFixed.log` はfmt・KAL全域（1,775件）、折返し実例（矩形127個、うち右端超過2個）、KUC契約15件、同パッケージの厳格Clippy、行番号・浮動操作の機能検査が終了0。変更後の再検査はこの範囲で、上の127件に加算しない。

## 分割・収集の再開地点

- `3a91befd` で入口・SHA・対応テスト4件をコミット。旧38件と追加検出した配布用原本1件を分割。`governance-351.log` で3,956件・ガバナンス177件成功。`a9c27b19` 時点の全3,957件・ステージ33件も200行超過0。最終候補・公開SHAは別途検査。 `sizeFinal.log` は3,962件・`indexSize.log` はC3の14件で超過0。
- [分割前の検査記録](release-quality-boundaries.md) と [収集対象のレビュー](release-collection-review.md) を分けて参照。
- `review2.log` で13入力を再審査。995入力＋承認1、追加・削除・順序差0。`macCollect.log` と `mac-native/collection.json` で現候補1,974 ID、5,237 OSペアのうちmacOSの1,959件・他OSの割当3,278件を照合。実行成功数ではない。
- `unitsFailure.log` の期限8件とGit読取1件を単独・同一層で再検証。`cold.log` ではimport中に期限超過、別診断 `cost.log` は子全体wall 0.671s、CPU 0.350s。Rustとの同時実行を避けてcold起動と0.5秒の条件を維持し `recheck.log` で成功。
- B3の後、旧原本と分割済み入口を誤って直接比較した失敗を修正。旧44件の集合・原本SHAを保持し、旧候補でmacOS実Git44件成功。更新後の候補はGit個別期限で2件の失敗を切り分け、同一実行で44件成功。
- C2 8参照はテスト補助6・TabDrag経路候補1・FileCommands::get起点1、共有辺4を含む12辺。旧候補の両入口・各辺欠落・異物・重複拒否は `sdk-parts-1227/profile-exact/source_reference_roundtrip_passes_both_upper_entries_before_tampering.log`。正規T2全件完了ではない。
- `sdk-parts-1227/rust-release-272.log` で公開対象・同梱LICENSE・D2方針4件・consumer20件成功。監査失敗のうち、重複したテスト補助の分離とinstall-action固定SHAの一致を修正し、`recheck-282.log` でファイル読込2件とD2配線等19件成功。続いて履歴テストの補助2件も専用ディレクトリに移設し、`verify-295.log` で履歴2件と全ターゲットのコンパイルが成功。`audit-313.log` でコンパイル・D2固定参照の失敗なし。正規source closure原本の欠落、B6、未公開のタグ・GitHub Release・2クレートで監査終了1。
- `audit-313.log` のClippy6件と `lint-dialog-330.log` の1件を修正。`lint-dialog-334.log` でfmt・KAL 7+1・全target全featureのClippyが終了0。Floem未使用警告は残る。原本1＋関連37＋検索17件成功、失敗・無視0。`perf-334.json` で従前25 IDを照合、`checksha338.log` で34ファイル不変。 現候補は `case2.log`、`case3.log`、`hash3.log`。fmt・KAL・Clippy成功、core 165・parity選択187件成功（1,156件は選択外）。
- 旧 `kuc-350.log` はKUC 0.9.1の10工程終了0。12/29の0.9.2で `case4.log` は最初の回帰24件中22件成功、2件失敗で終了1。`upgrade/result.json` のsource、lock、実行体は前後一致。`upgrade/test-19.stdout` と `test-21.stdout` は両方 `MixedEditAndHistory`（実exit 101）。後続工程の結果と分離。
- `ordered-upgrade/result.json` では23/24。19・21は成功、16の日本語置換で再描画中の `Stage(Mismatch)` を検出。時刻未指定時は推定時刻がpassごとに進むため、同じContext・viewport・frame・明示時刻で最初の選択と時刻を保持する。別のContextと別frameは同時刻でも拒否する。
- `frameRun.log` で16のexact 1/1、再描画・履歴の関連40/40、`frame-upgrade/result.json` で24/24（host 10、app 14）を順に確認。各工程終了0。`frameCompare.log` で3回のID・順序とlockが一致し、各回の前後でsourceと両実行体のSHAも一致。全Storybook・実IME・D2受領書の合格ではない。
- `f2832b2`: `verifyOrigin.log` でfmt・KAL（1,774件、5+2+1）・全target Clippy・egui 36+1+18件・分岐とprofile 19件・公開版・LICENSE・内部依存・package両方（90/39ファイル）の7工程終了0。Floem未使用・block将来互換性警告は残る。`case6.log` の境界契約は2/2。
- `originRun.log` の最終形でも同じ1+40件と固定24件が成功。`originCompare.log` は4回とも同一ID・順序・lock、各回のsource・実行体の前後一致。`originIndex.log` で修正26件と収集996件も照合。`parityStatusFinal.log` は旧2件の登録状態で、現候補の全PC・公開前検査は未合格。
- `f8651a8`: `admissionProof.log` のmacOS実収集前後と同じ995入力＋承認ファイル。旧HEADから不足309・内容差139と承認を収録し、`admissionCommitted.log` でGitオブジェクトの欠落・差分0。`governanceOrigin.log` は収集前検査2件、ガバナンス177件、3,968ファイルの行数検査成功。
- `pr16Esc.log` のGit・lock・KDV 15件と `workflowRun.log` のタグ・200行・KUC・IME・host・D2契約44件成功。Draft #16の未反映・未解決指摘とは分けて扱う。
- E1 `just native-ime-runner-admission`（`admissionNow.log`）登録0、3 OSともready 0、終了1。専用runnerと3種のdriver SHAの[手配を依頼済み](https://github.com/yukiyukiyukihiro/katana-language-editor/issues/11#issuecomment-8121634524)。実入力・同一run結合は未実施。
- B6 現lockのFloem b6a1d586 → wgpu 27.0.1 → wgpu-hal 27.0.4 → block 0.1.6（直接、metal 0.32.0経由の両方）。eframe 0.38.1のwgpu 30.0.2系とは異なる。12/27の公開HEAD [b560a8b2](https://github.com/lapce/floem/blob/b560a8b2ef615164c003e7ad892862b740efb1be/Cargo.toml)もwgpu 27.0指定（`b6-head-343.log`）。12/29の `floemReview.log` でも75118205は同じ指定、#1086はOPEN。警告ゼロの根拠にはならない。
KRR のプロセス、ジョブ、target、キャッシュは触らない。ビルドは親の `rust-verify`、nice 19、1ジョブ、KLE専用領域。重い検査は既知失敗の同層・同条件での限定成功後だけ。

## 作業の基準

- 実装基準 `4639920dfd53947fa6832179f40d63e9631a9863` ＋未コミットの作業ツリーが実体。HEAD単体は候補ではない。stash 0。masterは未使用・追跡先より8コミット後方。旧文書worktreeの管理情報2件はprunable。新規worktreeは禁止。
- この一覧の追加前は変更285・削除19・未追跡229ファイル。既存の `.agents` / `.codex` の変更6・削除19を独立コミットとし、製品・検査の変更に混ぜない。未採用の診断用文書、別ブランチ、tmpのパッチを公開物にしない。
- [KLE #41](https://github.com/yukiyukiyukihiro/katana-language-editor/issues/41) を使用し、既存 [Draft #16](https://github.com/yukiyukiyukihiro/katana-language-editor/pull/16) は保存。新候補で別のDraftを作る。公開、merge、pushは未実施。上流KUC待ちを理由にA〜Eを止めない。
- [境界と設計](release-quality-boundaries.md)を維持。KLE本体はUI非依存の編集・検索・置換・履歴、アダプターは変換、独立hostは文書・I/O・永続化。共通UI、入力、文字計測、絵文字、AccessKit、合成は公開KUC。別repoの実装は行わない。
- 全件の元指示は [tasks.md](tasks.md)。過去の判定ではなく、下記の実行順と最新ユーザー指示を優先。合格は対象source・lock・実行体・OS・run・attemptに限る。

- KLE #41、12/27。既知失敗2件は修正後に両方再現成功。計測の前後で1,385 ID・判定・lockが一致。 `profile.test.package.katana-parity-check` だけ最適化。ビルド込み2,769.02→2,161.50秒。 詳細は `sdk-parts-1227/report259.log` と `opt256.log`。全件実行や後続の収集変更の証明には流用しない。
- 実行元ID 1228390732 の現行名をIME・D2・host・公開処理で統一。旧名の固定による現行名の拒否は `red252.log` で再現。 現行名のみ受理し旧名と別repoを拒否（`green260.log`）。実IME・D2受領書の代替ではない。

## 回収済みの結果

基点は `tmp/acceptance/resume-20261120/`。以下は再開時に調査し直す必要のない限定結果。最終候補の合格証跡とは別。

|対象|最終回収結果|証跡（.log）|
|---|---|---|
|KAL 0.7.0|初回136診断（長さ79、エラー破棄52、深さ5）を修正、AST成功、linter 300件成功。後続変更あり|kal070-full-1226-replay2 / kal070-linter-unit-replay|
|KatanA原本照合|元78件＋改変拒否等1件成功。973.41秒→228.58秒。全PCではない|kal070-route-replay5 / kal070-route-replay6|
|公開経路|旧64失敗を修正し188件成功。シェル、オフライン実行、ヘルパー両方の改変拒否を含む|release-contracts-1226-replay2|
|Storybook host|診断ジャンプのE0282修正後、lib全1,503件成功、失敗・無視・除外0。実窓ではない|kal070-storybook-host-full1226-replay|
|SDK|差替え・消費・復元、原本、アダプター等225件成功。cfg分離後153件成功、16関数のASTと2入口一致|msrv-module-order1226-replay / generation-partition1226 / generation-both-entry-1226|
|観測元|42件中13件の同一補助ハッシュだけを更新。16件・288サブテスト・6動的グループ一致、改変拒否4件成功|join-layout-final1226 / join-support-rejection1226|
|CI|Actionlint、タグと行数の負例8件、D2契約163件合格。GitHub上の本実行とは別|actionlint-1226-replay / release-tags-size1226 / d2-contract-1226-replay3|
|旧結果（12/26）|全言語3,776件中38件が200行超、起動時間の限定再現は3件中1件失敗。各終了1|source-size-1226-pause / deadline-names3-1226|
|外部環境|GitHub APIの専用runner検査は登録0、三OSともready 0、終了1。KUCの不具合を意味しない|native-ime-pool-1226-recheck|

## A. 200行超の解消

基点は `scripts/testing/git_object_sdk/`。A1→A2→A3→A4→A5→A6→A7。目安150行、上限は物理200行。下記は分割開始時の全38件。

- [x] A1（1件）原本、依存元、出力、結合。
  - [x] `msrv_join.py`（452行）
- [x] A2（3件）受付と段階判定、Git対象範囲、フレーム構築。再開・封印・期限とパス同一性を保つ。
  - [x] `_resolver_git_scope.py`（448行）
  - [x] `acceptance.py`（452行）
  - [x] `resolver_frame_builder.py`（388行）
- [x] A3（6件）所有権、計測、起動、期限、回収、判定を区別。SDK10＋resolver5の厳密な構成、原本SHA、実行順、プロセス・資源上限を維持。
  - [x] `controller/frame_guard.py`（598行）
  - [x] `controller/measure.py`（593行）
  - [x] `controller/owned_control.py`（353行）
  - [x] `controller/resolver_guard.py`（1221行）
  - [x] `controller/resolver_run.sh`（421行）
  - [x] `controller/run.sh`（404行）
- [x] A4（1件）実ディレクトリの所有と借用・後始末を分離。authenticated_guardのAST参照と原本の同一バイト実行を壊さない。
  - [x] `prefixedsupport/normal_entry_fixtures.py`（241行）
- [x] A5（8件）入力作成・計測・改変の補助を分離。テスト本体、識別子、subTest、実際に差し替える関数と全負例を維持。
  - [x] `test_acceptance_adapter.py`（686行）
  - [x] `test_collector_adapter.py`（331行）
  - [x] `test_collector_raw_binding.py`（428行）
  - [x] `test_msrv_capture.py`（306行）
  - [x] `test_msrv_capture_v2.py`（522行）
  - [x] `test_msrv_repairs.py`（560行）
  - [x] `test_msrv_running_records.py`（215行）
  - [x] `test_msrv_verifier.py`（712行）
- [x] A6（13件）シナリオ別の原本・入力準備と照合を分ける。動的なテスト生成、無検証のID変更、件数合わせ禁止。
  - [x] `test_audit.py`（516行）全複製と監査入力の一致を検査し、関連147件が同じ期限内に成功。
  - [x] `test_dual_graph.py`（249行）
  - [x] `test_frame_builder.py`（337行）
  - [x] `test_frame_builder_repair.py`（296行）
  - [x] `test_git_alias_proof.py`（901行）分割済み。25件と、承認済み実checkoutが必要な最後の1件が成功。
  - [x] `test_git_v2.py`（505行）
  - [x] `test_git_v3.py`（412行）
  - [x] `test_relevant_git_scope.py`（441行）
  - [x] `test_resolver_capture_io.py`（279行）
  - [x] `test_resolver_guard.py`（1234行）
  - [x] `test_resolver_zexpiry.py`（230行）
  - [x] `test_tracked_links.py`（451行）
  - [x] `test_v2_repairs.py`（343行）
- [x] A7（6件）過去原本・対照。実行コードと同じ扱いで検出中。固定ハッシュ・バイト復元・欠落改変拒否が成立する設計を先に定める。拡張子変更や除外で解消しない。原本変更や例外は無断で行わない。
  - [x] `prefixedsupport/resources/normal-entry-v4/original-run.sh.data`（333行）
  - [x] `prefixedsupport/resources/relevant-git-v1/candidate/frame_builder.py.data`（322行）
  - [x] `prefixedsupport/resources/relevant-git-v1/candidate/resolver_guard.py.data`（1221行）
  - [x] `prefixedsupport/resources/relevant-git-v1/preimage/frame_builder.py.data`（322行）
  - [x] `prefixedsupport/resources/relevant-git-v1/preimage/resolver_guard.py.data`（1222行）
  - [x] `test_resources/v2-negative-control/generation.py`（229行）

- [x] A8 `sdk-parts-1227/split-evidence.json`。過去の承認済み遷移を保持。39件中36原本がバイト一致、残りは2ファイル41関数のAST（引数展開込み）とGit別名26件の移譲先・実行を照合。対象864件の論理ID・定義・引数・正負OS・入力を前後対応。SDK・収集・原本・候補の別検査は収集レビュー参照。
- [ ] A9 `source_size.py` の作業ツリーと `--staged`、コミット、PR、merge対象、公開SHAで違反0。200/201行、末尾改行なし、隠しパス、別言語、部分stage、読込不能の負例。後続の追加コードも同条件。 `4639920` はステージ検査と配線、4回帰（`guardReplay.log`・`guardLines.log`・`hooksConfig.log`）成功。

## B. 収集・依存・CI

- [x] B1 下の単独再現。cold起動から0.5秒内のnonce拒否、主例外TimeoutErrorと2つのnote、子の実回収と全pipe閉鎖を確認。起動前・Popen・import・接続・frame/EOF・終了を区別。予熱・期限変更・成功するまでの再試行は禁止。
- [x] B2 パス名共有後の通常・中間リンク・壊れたリンク・未登録・同長改変・親外・別OSパス、前profileの全イベント保存を検査。B1成功後にreadiness/process全18件、実収集と通常実行を同条件で通す。
- [x] B3 A後の全変更の静的テスト定義、通常/専用main、OS正負割当、subTest、動的観測、コールバック、追加・削除・重複、初期化を独立レビュー。旧1,968件は照合記録であり固定閾値にしない。policy・schema・文書・補助原本を同期し、承認対象のみ `collection-admission.json` に反映。実行時の自動再生成は禁止。
- [ ] B4 `collector-contract-preflight` → `isolated-runner-test` はmacOSで成功（旧 `governance-351.log`、更新後 `recheck.log` 終了0・711.168秒、実Git44件成功）。残りは三OSのnativeレポートとunion。必須ID×OS×入力の差分0、欠落・不正skip・別SHA・失敗を拒否。正式ログと実exitを保存。
- [ ] B5 `registryFinal.log` は11 manifestのregistry直接依存39件とnpm 2件で差分0（KML 0.21.2）。`actionsLive.log` で外部7種の固定SHAを照合し `actionlint.log` 成功。`depAudit093.log` は独立host・整形のlocked tree成功。主lockのzbus系4件の更新と収集承認を反映。最終候補で全体検査・受入を行う。通常更新はKATANA_REPO未設定。
- [ ] B6 公開候補ごとに `just release-compatibility-check`。全workspaceと全非Floemメンバー（KUC・ホストを含む）を検査し、後者は将来互換警告ゼロ。2026-12-31本人承認により、非公開Floemのみに由来するmacOSの `block 0.1.6` の既知警告だけは原文を記録し [Floem #1086](https://github.com/lapce/floem/issues/1086) で別途追跡。未解決・非推奨であり公開可としない。承認対象外の警告・依存混入・報告識別不能は公開拒否。
- [ ] B7 9 workflowとローカルactionの全参照が対象。checkout 7.0.1、upload-artifact 7.0.2、download-artifact 8.0.2、setup-python 7.1.0、rust-cache 2.9.3、install-action 2.91.12、rust-toolchainの固定SHAを採用し7種照合、actionlint成功（`actNew.log`、`actionlint.log`）。最終版との対応、権限、複合処理の実体、条件、artifact名/上書き、固定参照、同一run、失敗伝播をactionlint・契約負例・実CIで保証。

```sh
rtk proxy env PYTHONPATH=scripts/testing python3 -B -m unittest test_runner_platform_collection_readiness.CollectionReadinessTests.test_readiness_failure_keeps_exact_primary_evidence_notes
rtk proxy env PYTHONPATH=scripts/testing python3 -B -m unittest test_runner_platform_collection_readiness test_runner_platform_collection_process
```

12/29 の対象はworkspaceの11 manifest。registry 39名の照合差分6→0。`rootUpdate.log`、`rootFinal.log`、`afterDeps.log`。
更新候補は `cargo update --dry-run` でも確認した。Floemはバージョン文字列とgitリビジョンを区別する。
Actionは公開側の6つの安定版タグとrust-toolchain masterを照合した。差分と結果は収集対象のレビューへ記録。

## C. 要件とソースの完全性

A/Bの全体検査待ちにも実装可能。固定参照は KatanA `4f6a6287c650a38633c7baeb544a92e739c68567`。KatanAには書き込まない。

- [ ] C1 固定ソースからUI入口、入力、コマンド、guard、dispatch、handler、保存・失敗・無変更、外部依存、cfg/OSを再導出。逆に全要件から入口まで戻す。仕様の漏れ・実装欠落・補助根拠・未解決を分け、仕様に載っていない機能も追加する。既存表だけを正解にしない。
- [ ] C2 [8参照と12辺](../../../docs/v0-1-0-source-kuc-mapping-design.md#L378)を正式T2に保持。タブdragとテスト、task、置換2種、shortcut、layout、履歴検索について、補助6・経路候補2・共有transport4を別型で照合。宣言やテストを実行済みにしない。固定SDK/embeddedの同一性・SHA・span・欠落/入替拒否を正式入口でも証明。
- [ ] C3 [実行と補助の設計](branch-execution-support.md)。rawのFileCurrent 6（補助1は別）、ファイル選択11、一時workspace 6を両原本で照合。別集合のT2はFileCommands 6件のdispatch 12箇所とworkspace_result 6箇所の計18。`workspace-358.log` で分岐関連38・公開ゲート関連177件成功、`checksha358.log` で78入力不変。`proof2.log` と `case3.log` で追加134箇所を認証済み原本のhandler実行義務へ接続。実入力での各結果・保存・失敗検証は別。
- [ ] C4 `origins.log` で未結合の旧raw 7,659分岐のIDを再現。旧診断のprofileは空で現行の実行要否を決められない。実行必要、補助、未解決を理由付きで保存。構造候補182、既存タブ選択22、残り160は別集合。差分・欠落・重複・未評価を残したまま合格させない。数を達成率にしない。
- [ ] C5 正規の `docs/v0-1-0-generic-interaction-mapping.json` を全件分作成。source leafごとに要求profile、KUC stage、入力、期待状態、host effectまたはNoHostの根拠、execution ID、画像/動画を束縛。診断だけのcollapse、概算件数、自己申告IDを流用しない。
- [ ] C6 固定profileを三OSで採取し、provenance → assemble → validate → materialize。anchor/annotation/route/coverageを再生成し、元リビジョン、lock、外部APIと呼出辺、branch、親digestを独立照合。固定KatanAの挙動差とユーザー追加要件を別管理。

## D. エディターとStorybook

各項目で既存実装が条件を満たす場合は作り直さない。未結合の実入力・状態・媒体を追加し、不一致だけを修正。入口、正常・境界・無効・古い操作、次の無入力フレーム、永続状態まで同じ文書で検証する。

- [ ] D1 行番号、空行、折返し、現在行、水平・垂直スクロール、選択、語/行移動、複数行、Tab、改行、削除、読み取り専用、構文強調、通常/IME描画。入力ごとの基線・カーソル座標・行幅のずれを自動比較。
- [ ] D2 編集履歴：IME確定/取消、Text→Undo→Text、末尾Undo、Redo、書式変更後の履歴、idle選択、再入と失敗時rollback。任意callback偽成功・別root・テスト専用経路の旧P1を本番経路で否定。下記の「D2受領書」とは別。 `cargo test --locked -p kle-storybook --bin kle-storybook same_frame_text_undo_text -- --test-threads=1` で該当2件を再現。`functional_run_tests/timed_history.rs` の同じ入力は成功時c・選択1、拒否時a・選択1・後続Undoでseed。KUC #132/#207の境界ポートをworkspace・standaloneの本番経路へ接続。通知の前置部分を照合し候補に一度だけ適用、同じrootの配送・復元を検証後に確定。ポートなしのabc・拒否・後続Undoと、ポートありのc・Undo→Redo→追加入力を別々に検証。
- [ ] D3 Markdown浮動ツールバー：添付例と固定原本どおりの表示条件・順序・アイコン・アンカー・画面端・閉じ方。inline 4、structure 8、reference 2とコードブロック17種を選択有無、入力中、貼付け、Undo、再フォーカスで検証。
- [ ] D4 文書検索の範囲、表示文字/コード、大小文字、再検索、方向、巻戻り、0件、閉じる、フォーカスとショートカット。現在一致置換・全件置換は追加要件として別々に件数・選択・Undo・無効時不変を証明。ワークスペース検索と履歴は別経路。
- [ ] D5 コンテキストメニュー、外部クリック、古い通知、キーボード、コピー/切取/貼付け、画像選択・生画像・ファイルリスト・file URL・取消/拒否。実クリップボード、ファイル、副作用、相関ID、重複通知なしを検証。
- [ ] D6 文書の新規/開く/保存/別名保存/変更/破棄/再読込/復元、dirty closeの確認待ちと継続を区別。ツリー、状態欄、診断ジャンプ、パンくず、URLバー、コマンドの可用性・既定キー・失敗を含む。
- [ ] D7 タブの選択・閉鎖・復元・pin・並替え・drag、グループ作成/連続改名/空名/色/折畳み/移動/解除。再投影中の入力・選択、同位置移動、二重保存と古いメニュー拒否。3フレーム、文書原本、revision、保存回数、再起動を照合。
- [ ] D8 一括クローズ4種を独立記録化。維持/移動/閉鎖/確認待ちを区別し、閉じた文書のプレビューとURL資源のみ実所有者から解放。グループ間・位置変更・折畳みと合わせ、候補SHAの三OSアーカイブを取得し、正式記録へ結合。
- [ ] D9 CodeOnly/PreviewOnly/Splitの軸・順序・サイズ・復元・同期、目次・サイドツール・タスク・プレビュー・ブラウザ・更新・fullscreen/slideshow。KDV/KRRの境界、失敗、stale/missing、閉じる、Escapeを個別検証。
- [ ] D10 テーマ、i18n、フォント/余白、設定、アクセシビリティ、縮尺・resize。KUCの部品、プラットフォームフォント、アイコン、テキスト計測、hit test、最終合成へ統一。KLE/KDVの重複、egui代替描画、ローカル描画、fixture成功経路を公開判定から排除。
- [ ] D11 単一のfull-editorシナリオから操作可能なStorybook、実窓、非対話検証を駆動。`storybook-window-smoke`、`storybook-interaction-check`、`storybook-contract-check`、`storybook-emoji-evidence-check`、`storybook-motion-artifact-gate`。一続きの動画、フレーム番号付き画像、差分・checksum・入力ログ・失敗箇所を提出。静止画だけ、目視だけでは不可。

## E. 三OSの実行環境と証跡

E1はA〜Dと独立。未登録時もKLE側の作業は継続する。E2以降は候補が変われば無効な証跡を更新する。

- [ ] E1 実デスクトップを使えるKLE専用macOS・Windows・Linuxを確保。専用ラベル `self-hosted`＋OS＋`kle-native-ime`、日本語IME、カラーフォント、ローカル入力ドライバー、独立期待値、隔離された保存先を揃える。各実体のSHAを保護変数 `KLE_NATIVE_IME_DRIVER_SHA256_{MACOS,WINDOWS,LINUX}` に固定。`just native-ime-runner-admission` で3/3 ready。共有KRRやユーザーの作業画面は使用しない。
- [ ] E2 三OSで実際のKLE Storybookウィンドウを起動し、独立ドライバーから日本語の変換前・変換中・確定・取消と `⭐️`（U+2B50 U+FE0F）を入力。初期対照 `☆`、VS16欠落、単色、豆腐、文字化けを拒否。各OSで色付きglyph、幅、選択、カーソル、hit test、AccessKit、無入力時の保持を照合。
- [ ] E3 checkout SHA、workflow SHA、run/attempt、OS、profile、PID/窓、challenge、イベント順、root、確定frame、元入力、描画・動画のdigestを結合。認証済みAPIのjob/stepログ、artifact ID、ZIP digestから独立indexを作成。別run混入、改変、欠落、再利用、自己署名のみ、合成入力を拒否。
- [ ] E4 同じ認証済みsourceからKUCとKLE host-effect双方を生成。KUCの複数stage計画、各leafの実行前/適用後/安定後、文書・副作用、実行記録と媒体を一対一照合。全profileの積と欠落・重複・無関係な追加を検査。host入力を後段の結合成功に依存させない。
- [ ] E5 D2 Native Copyの起動・原本・実クリップボード・OS別結果を収集し、正規検証器で同一候補のD2受領書を発行。実IME、source closure、D2はそれぞれ独立に必須。ローカルの診断ZIP、別attemptの受領書では代用しない。

## F. 公開前検査・レビュー

- [ ] F1 A〜Dの既知失敗を同一層で解消後、変更前後のsource/lockを固定。`fmt-check`、`check-types`、`lint`、`ast-lint`、`governance-test`。KAL標準＋KLE境界・色・エラー伝播・深さ・長さ、Rust警告と将来互換性、OpenSpec・文書・ライセンスを全域で検査。B6の本人承認範囲外の例外や閾値緩和なし。
- [ ] F2 `rtk proxy just parity-verify-local` でPC全targetを打切りなしで実行し、実列挙IDと結果・source SHA・失敗原本を `tmp/verification/parity/` に保持。対象限定の188件や79件を全PC合格にしない。全workspace、oracle、KUC functional/contract、interface、downstream、Storybook、`unit-test`、`check`、`coverage`（既定64%以上）を通す。
- [ ] F3 登録済み依存関係のIssue、バージョン、[CHANGELOG](../../../CHANGELOG.md)、README/API、移行手順、公開内容、差分の自己レビュー。作業由来の変更のみ関心事ごとにstageし、indexそのものを検査。承認範囲内で `git commit -m`、依存変更は `Issue: #41` と `Downstream-Issue: #41` を付ける。hook迂回なし。無関係な差分は所有者と分離し、clean条件を偽らない。
- [ ] F4 旧 `packages-315.log` と `case5.log` の配布工程 で内部版照合・両crateのpackage検証（本体90、egui版39ファイル）・本体の公開dry-run・未公開確認は個別成功。`pre-push-check`、`release-preflight-check` で対象版・両crateのLICENSE/同梱物・内部依存・package・dry-run・未公開状態を照合。候補をrelease枝へ通常push。再検証対象は変更によって無効化された結果と必須の全体ゲート。RCは公開判定ではない。`releaseEndpoints.log` はタグ指定GitHub Release・両crateのHTTP 404。
- [ ] F5 候補枝から新Draftを作成し `@codex review` と自己レビュー、指摘取得、修正、各threadへのreply/resolve、P0/P1ゼロ再確認。P2/P3採否根拠を残す。最新SHAの必要CI・三OS正例・証跡を揃え、Ready化、required checks・レビュー再照合後に通常merge。未完の実行、skip、旧SHA緑を採用しない。 `remoteCandidate.log` の競合は旧3af8d350。ローカルは `baseAncestry.log` でorigin/masterを包含。

## G. 公開・完了・公開後

- [ ] G1 Release workflowの同じrunでsource-closure、D2、native-imeを検証し、`release-check` 内の `d2-native-receipt-check`、`release-verify`、`kle-release-parity-check`、公開状態検査を通す。一つでも失敗したらタグ作成前に停止して原因を修正。重複タグ・部分公開の安易な再実行禁止。
- [ ] G2 既存workflowで `v0.1.0` タグとGitHub Release、crates.ioの `katana-language-editor` → `katana-language-editor-egui` を公開。公開APIでタグSHA、Release URL、両版、非yank、checksumと依存を再取得し、新規利用側のregistry解決を確認。`release-completion-audit` の成功ログと公開URLを保存。
- [ ] G3 レビュー結果、証跡、動画とスクリーンショット、残差ゼロの対応表、公開URLをIssueと引継ぎへ付ける。対象Issueの完了条件を照合。失効したログ・再生成可能な専用生成物のみ整理。
- [ ] G4 branch-hygieneで公開物への包含と他作業の利用有無を照合。不要なlocal/remote release枝、無効なworktree管理情報を対象限定で整理。既定ブランチへswitchしff-only pull。stash 0、clean、追跡差分0と残ブランチの理由を記録。
- [ ] G5 **公開後の別件**：[KatanA #336](https://github.com/HiroyukiFuruno/KatanA/issues/336) へ公開版と対応表、移行資料を渡す。採用後に実ホストE2Eと `full-parity-check`（downstream-full）。KDV preset不足も必要なら別Issue。KLE公開条件に追加しない。

## 元タスクとの対応

[tasks.md](tasks.md) の中断時点の未チェック404行を、下記21節に重複なく収録。数字は元ファイルの行番号。旧版・過去の失敗・重複・公開後作業も含むので、404を残機能数や進捗率の分母にしない。
各節の範囲は作業の参照先。完了時は個々の元行ごとに実装・実行証跡または後継項目と根拠を記録し、節単位で一括完了にしない。

|元の節|行数|対応先|未チェック行|
|---|---:|---|---|
|[実IME証跡の公開候補への固定](tasks.md#L3)|3|B1–B4 / E|18、19、21|
|[タブグループ証跡の受け渡し](tasks.md#L25)|7|C5 / D7–D8 / E|44、71、75、78、87、88、89|
|[2026-11-28 再開後の回収](tasks.md#L91)|1|F1|107|
|[2026-11-20再開バッチ](tasks.md#L109)|18|B–F|111、125、142、151、162、179、192、210、216、229、252、269、273、278、280、284、286、288|
|[2026-10-26 KUC v0.5.0の採用と接続](tasks.md#L318)|93|A–F|320、389、432、445、454、465、484、492、498、514、517、523、536、539、573、656、662、670、675、696、731、738、791、812、815、817、819、821、824、826、828、830、1021、1033、1036、1038、1051、1053、1056、1058、1065、1067、1071、1076、1081、1087、1091、1097、1133、1141、1146、1152、1163、1173、1183、1194、1204、1212、1218、1226、1239、1248、1258、1273、1280、1285、1294、1299、1307、1314、1317、1326、1329、1333、1339、1348、1352、1356、1363、1371、1377、1380、1385、1390、1393、1402、1409、1413、1418、1425、1432、1437、1445|
|[2026-10-25 順序付きowner viewの接続](tasks.md#L1448)|2|D2 / D5–D8|1480、1493|
|[2026-10-25 依存関係の更新候補](tasks.md#L1549)|2|B5–B7|1553、1557|
|[2026-10-25 静的検査先行への是正](tasks.md#L1562)|3|A / F1|1574、1577、1580|
|[2026-10-25 実行結果（旧cutの履歴）](tasks.md#L1584)|3|A / B / F|1589、1595、1605|
|[2026-10-24 現行契約と検証閉包](tasks.md#L1610)|4|B–F|1626、1630、1635、1642|
|[2026-10-21 継続](tasks.md#L1647)|88|A–F|1653、1681、1682、1684、1685、1686、1689、1711、1756、1757、1758、1759、1760、1761、1762、1800、1801、1822、1860、1880、1894、1937、1938、1940、1941、1963、1983、1998、2005、2037、2190、2238、2243、2246、2252、2258、2262、2267、2275、2284、2290、2301、2312、2325、2339、2365、2489、2496、2517、2522、2527、2569、2613、2614、2615、2616、2623、2626、2627、2638、2649、2651、2654、2678、2685、2686、2687、2689、2691、2692、2695、2697、2698、2699、2700、2701、2705、2706、2707、2708、2709、2722、2726、2737、2749、2768、2769、2770|
|[2026-10-20 実装再開](tasks.md#L2777)|23|C–F|2780、2781、2785、2796、2811、2813、2814、2815、2816、2817、2819、2827、2828、2829、2833、2836、2842、2846、2847、2861、2862、2866、2867|
|[2026-10-03 KUC v0.4.1 再開](tasks.md#L2869)|3|B5 / D / E|2880、2881、2883|
|[2026-09-05 再開時の入口](tasks.md#L2885)|3|C–F|2937、2941、2957|
|[7. ast-lint 拡張: 色リテラル禁止ルール](tasks.md#L3050)|1|F1|3056|
|[9. KatanA editor 実装を移管する（KatanA full editor parity）](tasks.md#L3069)|5|D3–D10|3080、3081、3097、3098、3101|
|[10. KDV 型 Storybook live harness を実装する](tasks.md#L3105)|11|D / E|3112、3114、3117、3118、3119、3120、3121、3124、3130、3131、3132|
|[11. KUC 汎用 UI contract への寄せ込みを評価・実装する](tasks.md#L3178)|53|C–E|3181、3182、3183、3185、3186、3187、3189、3190、3191、3192、3193、3194、3195、3196、3197、3198、3199、3200、3201、3202、3204、3205、3209、3210、3211、3213、3215、3216、3219、3231、3232、3233、3234、3235、3236、3237、3238、3241、3244、3245、3246、3248、3249、3250、3251、3252、3253、3255、3256、3262、3264、3266、3267|
|[User Review Phase: boundary corrections](tasks.md#L3269)|6|D / E|3273、3274、3275、3278、3279、3284|
|[12. KatanA full editor parity audit / integration](tasks.md#L3289)|70|C–F / G|3291、3292、3293、3294、3295、3296、3297、3298、3299、3300、3301、3302、3303、3312、3313、3315、3316、3317、3318、3319、3320、3321、3323、3324、3325、3326、3333、3334、3335、3336、3337、3338、3339、3340、3341、3342、3343、3344、3345、3346、3347、3348、3349、3350、3351、3352、3353、3354、3355、3356、3357、3358、3359、3360、3361、3362、3363、3364、3369、3370、3371、3372、3373、3379、3381、3382、3383、3385、3386、3387|
|[13. v0.1.0 release](tasks.md#L3391)|5|A / F / G|3556、3557、3570、3572、3573|
