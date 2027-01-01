# v0.1.0 収集入力の審査と実行結果

2026-12-29 JST、KLE #41。対象は `release/v0.1.0` の作業ツリー。実行条件の承認と公開の承認は別。
実測ログの基点は `tmp/acceptance/resume-20261120/sdk-parts-1227/`。
12/29: `../kle-1229/review2.log`。KUC方針と回帰3、CIの4 workflow・2 action、Cargo.toml/lock、診断README・recipeの計13変更。追加・削除・順序差0。995入力＋承認1、承認SHA256 `4676b72c65df5968462e7e4ebe287ae7ab0e7d2a8ff7dc9bfa029c4bed6dce7b`。レビュー用の順序付き一覧 `078d5ef01f6f6cd5683015adcac1786e5cd239c577c8eb2092d8ca6055afed46`。実行用 `packed` のSHA256 `d74699f5f43a5703df474a180e250afee240250b3d18dbc3cd4ebcde7d175aab` は `../kle-1229/mac-native/collection.json` の収集前後に一致。対象承認は実行合格を意味しない。
## 実行用の原本

- 収集・封印・fixture は同一バイトを使用する。controller 配下の入口と各部品を別々に照合し、
  宣言順に復元した全体をさらに従来のSHAで照合。旧runは原本照合専用。実装の .inc、.py.data、.sh.data、*-capture.data も検査。
- `frame_guard.py` は要求・封印・メタデータ・公開判定、`measure.py` は計測と結果、
  `owned_control.py` は子の管理、二つのrunは環境・上限・監督を分離。
  分割前6ファイルは `git show c9ab2b7f:<path>` と復元バイトを比較し、Python compile または bash -n 成功。
- 既存の164原本と例外扱いが既に決まっていた9パスは不変。155件と承認済み遷移11件、分割表30件を照合。
  未知の入力、シンボリックリンク、欠落、部品差し替え、異なる呼出元SHAは許可しない。
- 仮想フレームの旧ダミー入力で25件が失敗したため、実際の部品を渡すよう変更した。
  再検証46件成功: `runs/partition-1798321515089899000`。
- 受入70、MSRV90、resolver126の全286件成功: `runs/partition-1798321734902025000`。
  クラス別に17モジュールへ251件を移動。ASTの定義、実収集、イベント結合に同じ双方向表を適用。
  モジュールの識別には物理パス、クラスには既存IDを使う。継承・動的生成による検査の追加は許さない。

## 承認した入力

- 照合前の `collection-admission.json` SHA256: `4d455252edd2ff5ab94e4da9d25b57d5a4d7058bb637037cc753e39f5e55e63e`。
  元673件のうち531件は不変、142件変更、319件追加、削除0。現行992件は
  `json.dumps({path: sha256}, sort_keys=True).encode()` のSHA256
  `94ce66c0da0d9fddd939efd8596d91401ee735019388ad99b397c832a9742df5` に固定。
  登録後のファイルSHA256: `a589a531667bcb071004c749dd160a4acd9927dfbb1fc6b35a07d5b078c392e9`。
  実行時の一覧再生成は行わない。変更時は再審査が必要。
- 起動処理の独立AST分類で未登録206、変更98のテスト配下Pythonを抽出。関数内の呼び出しと初期化時の呼び出しを区別。
  固定SDK部品の認証後の実行、所有プロセスfixtureのローカルIPC読込、builder読込、
  bootstrapの標準ライブラリ、callbackの型・コード表を確認。候補抽出件数は成功や失敗の件数ではない。
- 分割前1,968件中、旧callback30とreporter63は同一メソッドを一対一照合。
  残りの既存ID、正負OS条件を維持し、原本保持の負例5件を追加。通常1,954、専用main19、計1,973、OSペア5,234。
  文書対象1,926件は分類と必須OSを照合。現行定義行に1,325件更新。行番号はIDに含めない。
- 変更した既存subTestはAST文脈104箇所、portable resourcesの4箇所に generation-receipts.inc の拒否例追加、
  D2公開条件1箇所に義務追加。旧入力の削除なし。明示ケースは静的推定値を実行結果に代用しない。
- 登録済み42件の418固定ベクトルと動的6グループを照合し、実行42件・604観測・失敗/skipなし。
  `runs/partition-1798322753888794000` に実行引数・ログ・実exitあり。
  未実施だった `test_original_test_and_fixture_bytes_preserved` を含む。

## 同層の再検証

- 最初の governance は174件中23件失敗。22件はsandbox内のGit署名で終了128、1件は
  DeadlineCollectionFixtureへの `definition_paths.py` 同梱漏れ。検査本体終了1。
  群終了のps確認が拒否されていたラッパーだけを子0件・cwd・親PID・引数照合後に回収（137）。
  通常環境の同層検査でこの23件を含む24件成功。今後も実プロセスを確認できる環境で実行する。
- 現候補のB1不正nonce検査は単独で終了1。開始2977954.428386625、Popen復帰2977954.443971083、
  期限2977954.928386625、接続なし、importマーカーなし、read 0、終了時ソケット閉鎖。
  同時期の別計測では標準ライブラリimportのみで実時間1.595秒・CPU0.315秒。実検査の所要時間とは区別する。
  cold起動、0.5秒、EOF、一次例外・note、回収を一つの検査で維持する。
  失敗層の解消まで重い全体検査を再投入しない。三OSの実入力・D2・公開可否とは別。

## 承認後の照合（12月27日）

- `just governance-test` は事前2件、全174件、行数3,934件・違反0、終了0。
  `governance-approval.log` SHA256 `0e63e6be7cde9af0b9a31f1755162de7299eb10ccf6464d6c167f295abdda93e`。
  この件数はRustのdispatch結合追加前。
- 実探索の通常1,954件を承認済みの定義へ結合。収集前後の入力一致。文書1,926件・146ファイルの
  行位置、OS割当の差分0。resolverの静的な実行対象はmacOS 166、Windows 97、Linux 162。
  三OSでの実行結果や通常全件合格としては使わない。
- 追加SDK32件・303イベント、失敗・skip 0、終了0。 `runs/partition-1798322970424282000`。
  全32件で観測数一致。全条件がJSONの22件は引数も比較一致。残り10件は意味名を含むため、
  件数だけで引数の同一性を主張しない。
- `just native-ime-runner-admission` は登録0、macOS・Windows・Linuxともready/busy/offline各0、
  終了1。未実施の実入力・描画・同一runの結合を静的なOS割当やローカル成功で代替しない。

## 追加審査と正式な通常実行

- 追加32件のうち意味名のある10件を原本と比較。`test_checksum_malformed_extra_or_missing_key_rejected`
  の第2例は `{"files": inventory}` であり、欠落するのは `package`。固定原本は変更しない。
  policyの意味名を修正し、`files` だけを除外する別の負例を全OSに追加。正常→欠落→正常の同一archiveを使用。
  初回の追加負例と旧負例は2件とも成功。新規1・変更2・削除0、入力一覧SHA256
  `70a6d07a59891d9a90908cefab68639e52307a3a13d7be26e53389e82dd8943c`。
  承認ファイル `8ba30922c9dcf6c81cd865c4a51d8f002495d109c558965857dba54a9ae279c7`。
- この候補の `join63.log` は通常1,955件、文書1,927件・147ファイル、実定義位置/OS差分0。
  `b164.log` 不正nonceの0.5秒単独再現1件、`b265.log` 関連18件、`paths66.log` 実収集・所有権・
  パス・profile・inventory等67件が成功。CPU負荷低下時の測定であり、期限やcold条件を変更していない。
- `isolated-approved-checksum.log` は事前2件成功、通常実行の専用グループ選択で終了1。
  最小再現は `runner_platform.tracked_link_unit.domain(Path.cwd())`。
  分割済みの入口単体を旧SHAと比較していた。旧原本のSHA256
  `aedb3371978859464e660deadd090e65913a95a9673b7bacf45e5de47b9a2690` はそのまま、
  入口と補助4件の各SHAを照合してから照合用に復元。元23件と追加21件の和集合、重複なしを要求。
  改変拒否等33件成功。通常と同順の専用グループ分割（静的）はmacOS/Linux各44、Windows対象外。
- 固定値参照の修正と回帰検査だけを再審査。新規1・変更1・削除0、入力一覧SHA256
  `a9d62972697b698c70d0943b4541f3b827fcae4a08d22f2666fefd16b7cf6ca6`。
  承認ファイル `cb8c8fd07fb095fd75c7bcdaa3a6f8a7ffd20f97c3373c6e413833bb5a2f4ab5`。
  macOS実Gitは `link-domain/tracked-link-result.json`、44件・完了ペア44・skip0、終了0。
- `isolated-link-replay.log` は通常スイート実行中に `test_guard_rejects_tampered_fixed_lock` が失敗。
  単独再現 `PYTHONPATH=scripts/testing python3 -B -m unittest git_object_sdk.test_normal_entry_fixture_lock.NormalEntryLockTests.test_guard_rejects_tampered_fixed_lock`
  は終了1。macOSの一時領域 /var から継承する別名が、対象Cargo.lockに到達する前に
  `controller_archive.regular` で拒否された。原本・検査側のリンク拒否は維持する。

## Rustの限定結果

- `dispatch-routes.log` は固定原本、`family::cd::branch_view` 5件成功、1,332件対象外。
  6コマンドの入口ごとに登録ID、variant、arm、MethodCallの親、二段目のfallbackを照合。
  CloseDocumentとCloseActiveDocumentの同じ本文のすり替え、経路欠落・重複、別SHAを拒否する。
  これは入口の結合であり、後続分岐の実行・補助を一括で確定しない。
- `fmt-ast-dispatch.log` はKALで終了101（コメント2件、関数長、公開関数）。
  arm検索を分離し、公開検査とsource closure共用のfingerprintをcrate直下へ移設。
  `fmt-ast-shared-digest.log` は同じ `fmt-check ast-lint` が終了0（7件、workspace 1件）。
  移設前のRust限定結果を移設後や全件の成功として使用しない。

- 移設後、更新したlockで `dispatch-lock-and-digest-replay.log` が終了0。
  登録6件の経路検証とSHA既知値の計2件成功、1,335件対象外。指定したcacheフィルタに合致する試験は0件。
  旧 `dispatch-lock-and-digest.log` の引数誤りは成功に含めない。

## 通常実行での失敗と同層の再現

- `isolated-link-replay.log` (SHA256 `a56ba019670fe54c96b4924ab981ccba69f6df848186fd6a897132a3a9054920`) は
  事前2件成功、通常1,636件で失敗2・エラー1、別枠のStorybookは初期化で停止、終了1。
  最後のcompleted pair不足は清掃9件が開始できなかった結果。resolverの実行成功を示さない。
- 実ディレクトリ所有者が生成した一時rootを正規化し、F4のテストIDを既存の定義元検索で照合。
  Storybook清掃のCLIとpackage importを分離。`min97.log`、`min112.log` の失敗後、
  `t126.log` は3モジュール13件成功。後述の境界変更後も `domain157.log` で
  正式なグループ実行の清掃9件・ビルダー17件成功。実行結果は `replay-157/`。
- wrong PIDは起動後0.5秒の期限を接続時点で約2.1ms超過。単独 `pid131.log` は成功したが
  `ready132.log` は18件中silent peer・主例外とnoteの2件失敗。別配布の同一CPython 3.14.3でも
  `min137.log` は3件中silent peerがimportマーカー前に失敗。標準ライブラリの切り分け値
  `probe136.log` は実時間0.443秒・CPU 0.238秒、collector全体の合格ではない。
  cold起動、絶対期限、nonce、PID、frame、EOF、子回収は変更せず、既知失敗を残した全件再投入は禁止。

## 依存と承認の差分

- `deps83.log` はworkspace 11 manifestの直接依存40名（registry 39、Floemはgit）。
  `update124.log` の通常更新でasync-trait 0.1.92 → 0.1.95、proc-macro2 1.0.109 → 1.0.112。
  Cargo.lock SHA256 `5a73f703cd78f0ea8f00ff71d6c788b19b5caf446ae7f001c00aded4517958b8`。
  比較用履歴とは別。独立lock・公開検査の完了とはしない。
- `actions80.log` と `act104.log` は9 workflow・6ローカルactionにある外部7種62参照と
  差分。taiki-e/install-actionの4参照を2.91.10の `fa9a24974447b01f323a039fb99616ba813a2037` に統一。
  actionlint 1.7.12成功。実CIの代替ではない。上記コード3件・lock・Actions 2件の承認は `adopt130.log`。
- `index143.log` は行数719件成功だが差分検査で末尾の空行30件を検出。
  Python 17件を整形。残り13件は境界の空行を次の部品へ移し、旧原本の終了処理は元ファイルに残した。
  復元した6件は再度 `git show c9ab2b7f:<path>` と完全一致。入口・部品・検証処理と
  42件中41件の補助SHA各2つを同期。418ベクトル不変。44入力の審査は `review153.log`、
  `adopt154.log`。実収集と静的配分は `join155.log`、`dry156.log`。
- `governance-admitted.log` は事前2件、試験176件成功後、Git上の移設前のfingerprint.rsが
  見つからず終了1。移設と宣言だけをindexへ反映し、同じ作業ツリー検査は3,938件超過0。
- `diag-admitted.log` は113件中、子の文字列スクリプトにexclusiveとRunのimportがなく1件失敗。
  診断用モジュール自身を別プロセスで起動し、実Cargo・実Git・排他・ソース固定付きの失敗再現を維持。
  `diagmin164.log` は当該1件成功。変更1件の再審査は `review165.log`、`adopt166.log`。
  入力一覧SHA256 `bda367812be4a929ab490821f41d6ef498614debb3b8974a1ef7903d9a4a645e`、
  承認ファイルSHA256 `c81a686749d8ff22039a0beb97ff4bb61ee0aae5edfff82d7b3669e88504103d`。

## 再承認後の検査（c81a6867）

- `diagnostic-governance-final.log` は診断113件、collector事前2件、ガバナンス176件と
  作業ツリー3,938件・200行超過0、終了0。`fmt-ast-lock.log` はfmtとKAL 7件＋workspace 1件成功。
  `stage170.log` は文書追記前の一時indexで759パス、diff --cached --check と対象719件の行数検査成功。
  実indexのハッシュはプレビュー前後で不変。commit・公開SHA判定ではない。
- `mac-native-174/collection.json` (SHA256 `1f66df8d18882e528a38cb77147c2f0939aa36846de111abcec67dc11b52417b`)。
  macOSで `collect_native` がdiscover＋専用mainの6子を起動し、実収集ID集合と要請集合が1,959件で一致。
  入力の前後SHA256 `0e6b0c4751d114b69977b38cf225b68dd56395d57388ef6962940084670370b0`。
  `collection_only=true`、`cross_os_complete=false`。実テストの成功数やIME受領書ではない。
- `resolver-172/resolver-result.json` で親子plan一致、166実行・166完了・skipなし。
  `git-domains-173/` の正式グループ実行で清掃9、builder17、実Git範囲40件成功。
  trackedは44件中 `ParentLinkFixtures.test_untracked_alias_prefix_cannot_be_eliminated` の
  ローカルcloneが3秒で期限切れ。単独で1.15秒、成功（`min175.log`）。
  `git-domains-176/` では直列44件中別の `TrackedLinkFixtures.test_intermediate_alias_chain_rejected` が
  想定したリンク拒否前にGit読取期限（1秒）で失敗。過去の成功や単独結果の合算で44件成功としない。
- `alias-178/alias/sdk-alias-result.json` は別名42件の実行・完了確認。入力の前後差分なし。
  `min180.log` は上のGit両失敗を1プロセスで再現し2件成功（3秒・1秒の条件不変）。
  最終候補でKLEの検査を重ねず実行した `cold181.log` はsilent peer、主例外とnote、wrong PIDの3件成功。
  続いて `ready182.log` はreadiness/process 18件成功。証跡は `final-cold/` と `final-readiness/`。
  0.5秒条件と実プロセス・全パイプの回収条件は維持。別負荷・正式通常実行の合格とは区別する。

- `git-group-183/tracked/tracked-link-result.json` は1回のグループ実行で44件成功、入力の前後一致。
- `just isolated-runner-test` 終了0、420.95秒。`isolated-final-candidate.log` SHA256
  `cb69f8dcab8d3f5c87bedd161655473cb5c62236517fc216f7bbdfa3a50d4f9b`。
  事前2件の後、通常1,636件、清掃9、builder17、resolver166、実Git範囲40、リンク44、別名42、
  Windows専用0（対象外）。macOS計1,954実行・skip0。専用main5件は上記実収集と区別。
  元の各結果JSONと照合（`normal202.log`）。過去の部分成功を合算した数値ではない。

## 公開監査と分岐の検証

- `guarded-continuations.log` は6コマンドのdispatch、継続先5辺の欠落・重複・所属変更、
  SHA256既知値を含む9件成功。実行が必要な分岐を実行済みへ変更しない。
- `release-target-audit.log` は初回v0.1.0を受理。監査は終了1。タグ、Release、両crateなし。
  `cargo run --locked -p kle-storybook -- --contract-preflight` はKUC 0.9.0の診断操作未対応、
  `cargo run --locked -p katana-parity-check -- --mode kle-release` はテストのimport、
  `cargo check --workspace --all-targets --locked` はさらにKeyとModifiersの二重importで失敗。
- `consumer-compile.log` はv1で対象scopeなしの診断操作を発行前に拒否、既存操作の往復を維持。
  Storybook契約シナリオ、consumer_artifact 20件、検査器のbin check、callback 2件成功。
  `cargo test --locked -p katana-parity-check --test egui_reference_delete -- --test-threads=1`
  は45/46、固定版の照合で終了101。実行版の期待値だけ0.38.0→0.38.1に同期。
  参照0.36.1を含め両配布物のSHA256をlockと照合（`egui222.log`）。
- `index221.log` の旧main 232行を、移設済みテストと同じindexで検査。元の61行と一致、
  main 171行、実index 4件合格（`msplit222.log`、`index223.log`）。

## 配布用実装と収集元の再承認（旧cc6593a1から2ae5a527へ）

- 235行の `normal_entry_fixtures.py.data` を認証65行と実行部168行に分離。2部品の同長改変を拒否、
  c9ab2b7fの原本10,790バイトと一致（`fixproof260.log`）。旧遷移のハッシュ検証専用オブジェクトと配布用実装を区別。
- Actions 51866905647/51866905498のrepositoryとhead_repository一致（`repo251.log`）。同一IDでも旧名は不可。
  6負例の参照19箇所と1関数のcontextを更新。5入力不変（`admission261.log` → `diff263.log`）。
- 追加1・変更20・削除0。1,974 ID・5,237ペア、42観測定義・418ベクトル。承認SHA256 `cc6593a182a41e7f5d06e6d70c8a5d19d6c6f6072a1e3a597122899f4081e0d2`。再比較差分0（`review265.log`）。
- ガバナンス177件、3,948実装の超過0。macOS実収集は6子で1,959件完全一致（`mac-native-238/collection.json`）。
- `isolated-data.log` は通常実行1,954件・skip 0、399.11秒。別グループ318件のID・必須ペア・subTest完了も照合。
  `normal270.log` と `join270.log`。文書1,927件・147ファイルの定義位置・正負OS差分0。三OS実行とは別。
- `split-evidence.json` SHA256 `09c98fa885314ae7d44fafd0febd1b53d918eec4e6bbbc3f8b4a86fe2ab1320d`。864 ID、文脈差64、意味名の修正1、欠落0。
