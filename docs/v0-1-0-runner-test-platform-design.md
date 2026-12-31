# v0.1.0 Runner Test Platform 事前設計

## 結論と承認境界

**Darwin generic ownershipの拒否は正しく、修正対象はテストの責務分類・collection・実行証跡の結合である。単なるOS別間引きは採用しない。** Linuxの全positiveを維持し、Windows Job Object、Darwinの起動前拒否、macOS限定LOCAL private probesをそれぞれ本来のOSで必須実行し、全ID unionとOS別必須coverageの両方をfail-closedで検証する。

**2026-10-22 親判断を反映したrevision C**: ordinary unit-test / local pre-pushはnative全義務を検査し、remote CIや無関係なforeign-OS backendの成功を待たない。`cross_os_complete=false`を明示し、全OS完了・release成功とは呼ばない。全156 bodyと全有効OS pairのmandatory unionはCIと既存最終公開gateで必須とし、旧Rust/診断/coverage/authoring/governance/native UI 3OS義務を削らない。初稿Section 5の「通常入口にも同source CI全OS receipt必須」はユーザーDoDではなく、push -> CIの循環を新設する過剰制約だったため撤回する。

これは親High最終review用の設計修復であり、実装承認、current sourceでの合格、CI設定変更、公開可否の承認ではない。既存の赤い入口を緑と読み替えない。A/Bは歴史仮説であり現行候補ではない。実装開始条件はSection 9の親High最終reviewとする。

今回のrepo内書込は既存の本ファイルの改訂だけ。source / Justfile / workflow / 設定 / tests / 親tasksは編集しない。Rust / Cargo / test実行、Docker / VM、他repo、他chat調整、KRR停止、cache cleanup、新worktree、stashは行わない。既存dirty差分の復元・stage・commitは行わない。

## 1. 観測範囲と再現の一次証拠

2026-10-22 JST、対象repoは /Users/hiroyuki_furuno/works/private/katana-language-editor。
HEADは075efd8a47fd789f5a4cd2e7bdf225f2afae28fc、branchはrelease/v0.1.0、追跡refにahead 3 / behind 0。stash 0、worktreeはこのcheckoutだけ。master refはbe313bf428fc5577813701e42bd18303c69cad71で未checkout。したがって「master worktree clean」を別checkoutで検査したとは言わない。多数の既存変更・未追跡sourceを一次情報として読んだ。履歴HEADだけでは今回のsource snapshotを識別できない。

本調査はローカルファイル・保存ログの読取とPython ASTによる静的列挙のみ。テストmoduleのimport、unittest collectionの実行、テスト本体、just、Cargo、Docker、SSH、VMコマンドは実行していない。以下の件数は静的定義数と過去の実行結果を明確に分ける。

### 1.1 正確な再現条件と原因

保存された再現コマンドは、repo rootにおける次のもの。**今回再実行したコマンドではない。**

~~~sh
nice -n19 env PYTHONDONTWRITEBYTECODE=1 just isolated-runner-test
~~~

[retry1.exit.json](../tmp/acceptance/workspace-content-python-entrypoint-20261022-retry1.exit.json)には実exit 1、stdout 0 bytes、stderr 42,668 bytes、captured_at=2026-10-21T22:53:58.672284+00:00を記録。
[retry1.log](../tmp/acceptance/workspace-content-python-entrypoint-20261022-retry1.log)は110 tests / 17.263s / failures=15 / errors=2。tracebackのPythonはmacOSの3.14.3、Bashは /opt/homebrew/bin/bash。末尾にJustfile:239の実exit 1がある。

原因の呼出し列は次のとおり。

1. [Justfile:229](../Justfile#L229)のunit-testはdiagnostic-probe-testとisolated-runner-testを前提とし、その後にworkspace全target/all-featuresとdocを検査する。
2. [Justfile:237](../Justfile#L237)のコメントは「invalid arguments」だが、実装はscripts/testing内の全test_*.pyをunittest discoverする。引数検査にとどまらず実process graphや新private probe関連unitも含む。
3. [test-and-build.yml:70](../.github/workflows/test-and-build.yml#L70)はmacos-latest / ubuntu-latest / windows-latestのmatrix。[同:146](../.github/workflows/test-and-build.yml#L146)でMac/Windowsはjust unit-test、LinuxはXvfb付きで同入口を呼ぶ。
4. [owned_process.py:39](../scripts/testing/isolated-linux/owned_process.py#L39)はPOSIXでowned_process_posix.OwnedGroupを選ぶ。[owned_process_posix.py:50](../scripts/testing/isolated-linux/owned_process_posix.py#L50)はLinux以外を**pipe/fork/command spawnより前**にRuntimeErrorで拒否する。
5. エラーは unsupported POSIX ownership backend: darwin; descendant ownership cannot be authenticated。[owned_process.py:50](../scripts/testing/isolated-linux/owned_process.py#L50)のpending recordが保持され、cleanup_complete=false、identity/command_pidなし、returncode=null、最終125となる。
6. 一方OwnedProcessTests全11メソッドとOwnedShellTestsのpositive 3メソッドは0/7/130/143や直接validatorの1/2、登録完了・reapを要求する。Darwinで125になるのはその成功契約との不一致であって、validatorや検索実装の失敗を示していない。
7. 15 failureはsubTest分を含む。normal_and_failed_commandsは0/7の2件、validation_failure_precedes_seed_cache_and_lockは1/2の2件。それ以外のpositive期待も上記unsupportedで失敗。2 errorは同じparent_pid_only_int_and_term_during_registered_waitのINT/TERM subTestで、終了済み親BashへのkillがCalledProcessErrorとなったもの（log:138-170）。125起因の早期終了と整合するが、そのraceの独立した新実測は今回していない。
8. 同log:47のNativeOwnershipPlatformTests.test_native_backend_is_verified_or_rejects_before_commandは成功している。つまりDarwin起動前拒否の負例は成立しながら、別のpositiveテストがLinux成功を要求している。

125はownership未確認の診断値であり正常なpositive結果の代替ではない。期待を一括125化しない。Darwin negativeは「125だけ」ではなく、marker未作成、registration=pending、cleanup_complete=false、identity/command_pid/identity.jsonなし、IPC.check拒否まで検査する。

### 1.2 過去のLinuxと限定Macはcurrent fullの代用ではない

| 保存証拠 | 読取で確認した結果 | 判定限界 |
| --- | --- | --- |
| [旧Linux Python](../tmp/acceptance/isolated-runner-python-linux-20261022/metadata.txt)、test.log | 52 tests、exit 1。just未導入でJustEntrypointTestsが失敗 | backend失敗でもcurrent成功でもない |
| [旧Linux run-2](../tmp/acceptance/isolated-runner-linux-just-20261022/run-2/metadata.txt)、test.log / exit-code.txt / hash-cmp-exit-code.txt | Ubuntu 24.04.4 aarch64、Python 3.12.3、just 1.59.0、52 tests / 46.662s / OK、実exit 0、22入力hash比較0 | 当時の19 Python/Bash入力等に対応。現在追加されたprivate oracle一式の成功ではない |
| [Mac限定61件](../tmp/acceptance/workspace-content-python-finite-parent-20261022.log)、対応json | 61 tests / 7.552s / OK | 限定leaf/protocol等の証拠。isolated-runner-test全体でもgeneric Darwin回収でもない |
| [current Linux run-4受入記録](../tmp/acceptance/workspace-python-linux-current-20261022/run-4/acceptance-record.txt) | 137 tests / 56.142s / OK、failure/error/skip summaryなし。just 0 / outer 0 / preflight 0 / postflight 0。frozen107入力のpath集合・SHA256前後一致、独立比較0 | 記録されたsourceのLinux Python discovery範囲の受入。全156 body、native M/W、CI配線、全runtime/公開の実証ではない。run-1/2/3は失敗・無効のまま保持し、特にrun-3はpreflight 92でtest未起動 |

これらの履歴52 / 61 / 110とrun-4の実測137は固定期待件数にしない。現在の静的定義は次節の156であり、単に156へ期待件数を変える設計でもない。run-4は保存された実受入記録の読取であり、今回の再実行や新しいruntime/CI承認ではない。

## 2. 実sourceに基づく責務分類

符号L=Linux、M=native macOS、W=native Windows Python。全分類は**提案する必須実行先**であり、実証済み対応OS一覧ではない。未実証のWindows symlink権限、Bash/MSYS path/console、just/Python可用性などはhard preflightまたは本体failureであり、失敗したからLへ落としてgreenにはしない。

| 分類 | 静的メソッド数 | 必須OS | 意味・実sourceと契約 |
| --- | ---: | --- | --- |
| P: portable parser/config/FS/tool/leaf unit | 114 | L,M,W | JSON/protocol/receipt/parser、実FS・Git・Bash引数/lock、直接childless leaf検査を含む。parserと実processの証拠は区別する。下記完全一覧で特定 |
| LW: generic ownership positive | 14 | L,W | OwnedProcessTests 11 + OwnedShellTestsの実phaseを必要とする3。Linuxではsubreaper付きinherited group、WindowsではJob Objectを実行。Darwin generic positiveは要求しないが、Darwin拒否Gを必須化 |
| X: POSIX primitive positive/negative | 8 | L,M | SIGALRM/setitimer、waitpid、FIFOに依存する既存テスト。Linux専用generic backendとは別。Windowsのunsupported要件をPOSIX成功で代用しない |
| G: native backend positive / unsupported negative | 1 | L,M,W | NativeOwnershipPlatformTests。Lはposix-session成功、Wはwindows-job成功、Mは起動前拒否。1 IDをOS別に意味付きで証明 |
| M: native LOCAL private controller probes | 19 | M | Darwin限定controllerのchannel/lineage/actual nice/registered timer/root回収。generic descendant containment、Docker、Cargo成功の証拠ではない |

合計156メソッド、定義を持つ29ファイル。test_*.pyのsupport専用2ファイルにはtestメソッドがない。Pは全て「純parser」とは呼ばない。ProcessInventoryParserTests 6件と同LiveTests 1件、実Git seed 11件、real Bash/lock、leaf subprocess等を同一の証拠種別に潰さない。

### 2.1 Linux positiveとWindows Job Object

[owned_process_posix.py:19](../scripts/testing/isolated-linux/owned_process_posix.py#L19)はPR_SET_CHILD_SUBREAPER、:29のanchorはsetsidと開始gate、:86のidentityはscope=inherited-process-group; no setsid/setpgid escape proof。leaderのPID再利用防止、TERM/KILL、wait/reap、group不存在を要求し、escaped adopted descendantが残れば不確実として失敗する。**Linuxであっても任意descendant containmentの証明ではない。**

[owned_process_windows.py:83](../scripts/testing/isolated-linux/owned_process_windows.py#L83)はKILL_ON_JOB_CLOSEを設定し、CreateProcessW suspended -> AssignProcessToJobObject -> ResumeThreadの順。失敗時はsuspended childをhandleで回収。QueryInformationJobObject.active==0とdirect child waitを必要とする。OwnedProcessTests.collectはidentity.kindがWでwindows-job、Lでposix-sessionであることを既に検査している。WをLinuxの同ID成功で代用しない。console BREAK、nested Job制約、handle close失敗等は新たなW実負例が必要。

LWのshell 3件はparent_pid_only_int_and_term_during_registered_wait、signal_pending_before_launch_registration_and_repeated_signal、validation_failure_precedes_seed_cache_and_lock。その他のShell 4件とAcquisitionRace 1件はgeneric child graphを起動しないためPとし、Macで動いた歴史もある。ファイル名だけでtest_owned_process*全体をLinux限定へ移さない。

### 2.2 逆方向のDarwin-onlyとdiscover欠落

[producer/platforms.py:16](../scripts/testing/workspace_content_oracle_producer/platforms.py#L16)のrequire_controller_platformはDarwin/POSIX/fcntl以外でUnsupportedPlatformError。private controllerのLinux/Windows positiveを「generic Linux runnerだから動く」と推測しない。

以下のplain mixinはmodule import時にunittest.TestCaseではない。guardを通った__main__内でのみLocal*クラスを定義する。

| file（scripts/testing/以下） | source mixin | 実行時クラス | 件数 |
| --- | --- | --- | ---: |
| test_workspace_content_oracle_controller_bootstrap.py:64,144 | BootstrapProbes | __main__.LocalBootstrapProbes | 4 |
| test_workspace_content_oracle_controller_forced_bootstrap.py:79,157 | ForcedBootstrapProbes | __main__.LocalForcedBootstrap | 1 |
| test_workspace_content_oracle_controller_ipc.py:12,99 | ControllerIPC | __main__.LocalControllerIPC | 9 |
| test_workspace_content_oracle_controller_registered_bootstrap.py:50,105 | RegisteredProbes | __main__.LocalRegisteredProbes | 3 |
| test_workspace_content_oracle_producer_io.py:43,75 | ProducerIO | __main__.LocalProducerIO | 2 |

したがって156はunittest discoverの実testsRunではない。静的構造上、通常discover候補137 + main-only19である（今回runtime collection未実行）。RegisteredProbesのshell syntax 1件も現在のmain-only契約を維持してMへ割り当てる。後でportableへ分離する場合もID aliasと実行証拠の連続性が必要。

この19件を必須unionへ含めるには、各scriptの__main__入口をnative Macで実行して全method結果を回収する。plain mixinをportable TestCaseへ一括変換しない。__main__.Local*を正規source IDへ変換する明示alias表を持ち、basename/末尾method名だけの曖昧な照合を禁じる。実実行せず「collectionできた」で満たさない。

[producer_portable.py:32](../scripts/testing/test_workspace_content_oracle_producer_portable.py#L32)はos.name/sys.platformとfcntl import条件をpatchする**unit負例**。本物のLinux/Windowsでcontroller起動拒否を観測した証明ではないため、将来のnative negativeを別IDで追加する。

### 2.3 既存skipは免除ではなく要移行項目

現sourceにskipUnlessが8メソッドある（完全一覧のX）。「現状skip0」ではない。指定したPOSIX OSでは本体を必須実行し、Windowsではunsupported primitiveの義務を別負例へ記録する。OS不適合をruntime skipへ投げて成功計上しない。

P/WにはsymlinkやBashを必要とする既存testもある。適切なWindows環境を用意できない場合はそのW gateが不成立であり、skip/権限不足の握り潰し、Linux結果の流用をしない。no-skip移行はrouting義務表と各OS実証が揃って初めて成立する。

## 3. 品質を狭めないCI契約

### 3.1 採用しない案

- Darwin許可、process-group fallback、同一user/0700だけでgeneric descendant回収を安全とする案。
- Mac/Windowsからisolated-runner-testを削除し、Linuxの全discoverがgreenなら既存3OS gate成功とする案。Mの19件、W Job Object、portable各OS、Darwin拒否が失われる。
- moduleのglob除外、skip/xfail/expectedFailure、continue-on-error、条件不一致jobのsuccess扱い、固定件数変更、125への一括期待変更。
- just unit-testから自OSで有効なbody/pairやnative workspace範囲を削る案、既存pre-push/check/coverageを外す案。revision Cのnative全義務と、全OS完了を装うsubset成功は区別する。
-「全IDのどこか1OSのpass」だけをunionとする案。L,W双方が必須の同IDにLだけあっても失敗しなければならない。

### 3.2 初稿A: no-skip完全union + OS-required coverage（歴史仮説・不採用）

以下は初稿の記録であり、通常unit-testのfull-union要求を含む配線は採用しない。義務pair表と非縮小条件だけをrevision Cへ継承する。将来実装する実行責務を、既存Test and Buildのnative Rust検査と分離した3OS runner実行jobに置くという構想だった。**既存3OS required checkの名前・Rust unit/doc/build/type/lint/AST/coverage/診断/governance/authoring比較の範囲は削除しない。** 現在の必須check契約はSection 3.4に記録する。

~~~text
歴史図: 初稿A。不採用。revision Cの実装仕様として使用禁止。
同一source/inventory/policy digest
  runner[L] = P(L) + LW(L) + X(L) + G(L) + private-controller-native-negative(L)
  runner[M] = P(M) + X(M) + G(M) + main-only19(M)
  runner[W] = P(W) + LW(W) + G(W) + private-controller-native-negative(W)
          |  全job実exit/collection/execution/cleanup証跡を回収
          v
  mandatory runner-full-union（always評価、欠落/中止/skipは失敗）
          |
          v
  既存 Test and Build [L,M,W]
    各native Rust/diagnostic等を変更前と同範囲で実行
    [撤回済み仮説] unit-testまでfull-unionを必須化（Cでは禁止）
~~~

runner jobsがunit-testを呼んで再帰する構成にしない。runner側は内部shard入口だけを呼ぶ。依存は一方向、runner-full-unionはproduct/native gatesへ依存しない。最後の全体required判定はnative3OSとunionの全成功を要求する。独立した他gateが落ちてもcollectorが早期終了して欠落を隠さないよう、runner内部のfail-fast無効・全結果回収を設計する。cancelされたrunは絶対に成功証拠へ昇格しない。

現分類では追加負例を除き必須pairは次のとおり。

| native runner | 必須source-method/OS pair数 |
| --- | ---: |
| L | 114 + 14 + 8 + 1 = 137 |
| M | 114 + 8 + 1 + 19 = 142 |
| W | 114 + 14 + 1 = 129 |
| 総pair / unique source method | 408 / 156 |

これは設計時点の整合確認値であり固定閾値ではない。新しいgate負例やnative controller拒否testsが増えれば集合から再算出する。Gの1件もL/W positiveとM negativeという3義務を持つ。XのWindows非適合についても新しいnative負例を必須化する。

**非縮小の採用条件**: 現行の有効な各test/OS義務をすべて継承する。Pは3OS、generic positiveはLとW、POSIX primitivesはLとM、generic unsupportedはM、private LOCALはMを消さない。旧52件は全てLで本体実行される。既存のruntime skipをpass証拠にせず、通常discover外19件も明示追加する。全156件のbodyが少なくとも1つの有効OSで実行されるだけでなく、408義務の各pairをすべて満たす。

初稿では「既存3OSの同一全一覧」を全native OSで全bodyを成功させる意味に解するなら案Bへ戻すとしていた。これはユーザーDoDではない。revision Cは全有効pairの維持を判定基準とし、未承認初稿から新しい義務を作らない。

### 3.3 初稿B: 同一完全一覧を各論理3OS gateで要求（歴史仮説・不採用）

以下は初稿の記録であり、local全OS receipt必須化を含めて撤回する。revision Cへの追加承認条件にはしない。

全OSのunit-testが同じU（全156 + 新規test）の実行完了を要求する厳密入口を維持する。各論理gateは自OS nativeの必須pairに加え、同一CI run/attemptのL/M/W専門jobのreceipt全体を必要とする。L専用bodyは必ずL、M専用bodyは必ずnative M、W Job Objectは必ずnative Wで動かし、受領済みの他OS結果を「このOSで実行した」とは記録しない。

3つの論理gateで同じ完全一覧を検証することと、同じtestを3回nativeに実行したことは別である。receiptの使い回しでnative coverageを捏造しない。共有unionを利用するか、各論理gate専用の3OS fan-outで重複実行するかは親reviewで選ぶ。後者ならrun-group IDごとに完全unionを要求する。

局所的subsetを単独でgreenとするより実行・artifact連携が増えるが、全入口が完全実行の欠落を非0で拒否できる。ローカルの通常just入口も完全union未取得なら失敗する。これは利便性低下を伴うため明示承認が必要。**物理的にも全bodyをnative全3OSで成功させることが不可変なら、許可/skip/fallback禁止の本scopeには成立する実装案がない。gateを緩めず設計判断待ちとする。**

### 3.4 revision C: native全義務とCI / 最終公開の完全unionを分離

#### 実required checksの一次証拠

[github-ci-contract.json](../tmp/acceptance/ci-required-checks-current-20261022/github-ci-contract.json)の`captured_at=2026-10-22T01:15:53.039Z`を読取。`default_branch_protection`は実exit 0 / HTTP 200、`required_status_checks.strict=true`、contextsとchecksの両方が次の**空白を含むexact名**で一致する。

- `Test and Build (macos-latest)`
- `Test and Build (ubuntu-latest)`
- `Test and Build (windows-latest)`
- `preflight`

`repository_rulesets_including_parents`も実exit 0 / HTTP 200 / body `[]`。403/404を設定なしと推論したのではない。rulesets空をbranch protection不在と解さない。保存時のPR #16 remote headは`3af8d350400beac9b4c020f4a34bcbc644dd333b`で、dirtyなlocal HEADとは別。保存check結果をcurrent sourceの合格に使わない。実装切替時にもread-onlyで契約を再照合し、4名・strictを変更/弱化せず、差異はhard errorにする。

#### 非循環DAGとrequired successへのhard AND

~~~text
local native unit-test / pre-push（remote receipt不要） -> push
  -> CI runner[L,M,W]（pure Pythonの内部入口、Rust/product gateを呼ばない）
       -> runner-full-union（if: always()、全3job/ID/pair/receiptを検証）
            -> product matrix[L,M,W]（if: always()、fail-fast: false）
                 first step: union.result != success なら即hard-fail
                 union artifactのrun/attempt/source/完全性を検証
                 従来native全Rust/診断/型/build/lint/AST/authoring/governance/coverage
  -> 既存preflight（従来のlocal品質・release-preflight義務をそのまま実行）

merge admission = current exact 4 checksの実success AND validated runner-full-union
final public release = 既存release-check -> kle-release-parity-check等の全義務
                       AND 同一公開対象sourceのvalidated runner-full-union
                       AND 既存native UI 3OS / lifecycle / 公開受入義務
~~~

runner jobは`unit-test` / `pre-push-check` / product matrix / final release gateを呼ばず、Python collector/executorだけを呼ぶ。実testが使う既存Bash/just/Git/process等は引き続き本物であり、pure PythonはRust build不要の制御層という意味。product内のunit-testはnative collectorだけを呼び、runner job・union・remote CIを再帰起動/待機しない。preflightもunionのproducerではなく、pre-pushからremoteへ戻る辺を作らない。

product jobの`needs: [runner-full-union]`だけでは不十分。現在の`test` jobにあるmerge-messageを理由にしたjob-level skip条件も継承せず、対象workflow起動時は3OSすべてを`if: ${{ always() }}`で評価する。checkoutやtool導入より前の無条件first stepで`needs.runner-full-union.result`を環境値として受け、文字列`success`以外（failure/cancelled/skipped/欠落）を実非0で拒否する。そのstepに`if: success()`、continue-on-error、成功force flagを設けない。union自身も全runner jobをneedsに持つalways評価で、job resultとartifactの両方を必須にする。

| 入力状態 | union / product required checkの必須結果 |
| --- | --- |
| runner1OSがfailure / cancelled / skipped / missing | unionは非成功、実行可能なproduct3OSのfirst stepは全て非0 |
| runner全successだが1 ID / pair / 個別record / postflight不足 | unionは非0、productは非0 |
| union自体がfailure / cancelled / skipped / missing | productはfirst stepで非0。job-level skipのrequired success扱いへ流さない |
| union success、productの旧gate1つ失敗、またはpreflight失敗 | 4 checksのAND不成立。runner greenで覆わない |
| workflow全体が中止/未起動、first step未到達 | 合格receiptを作らない。merge/release admissionは当該sourceの実successと全記録がないため拒否 |

新union名をbranch protectionへ追加したつもりで済ませず、**各`Test and Build (...)`のsuccessがunion successを含意する**ように配線する。`preflight`を代替/削除せず4件全てをANDする。preflightは別workflowなのでrunnerの同一run/attempt条件へ無理に混ぜず、required checkは同じ検査対象commitへ結ぶ。PR head SHAと実checkoutのmerge SHAを分離記録し、strict=trueの最新baseに対する実検査sourceを照合する。全体中止・skippedを成功扱いし得るUIだけに依存せず、merge/公開前に4件の最新`conclusion == success`と対応union artifactを検査する。古い成功run/別attempt/別sourceで代替しない。

既存workflowのpathsやevent条件によって必須検査が起動しない場合も免除にはしない。必要なrunと全記録が揃うまでmerge/公開不可であり、paths調整やイベント追加は将来配線単位のreview対象とする。今回はworkflowもbranch protectionも変更しない。

## 4. 同一test一覧と欠落検出ゲート

### 4.1 正規inventoryと義務集合

実装候補は標準Pythonによる小さな静的inventory/dispatch/receipt検証層。具体的な将来配置とAPIはSection 6に固定し、現在存在するsourceとは区別する。Rust/Cargoやprocess ownershipアルゴリズムの変更は不要。

正規source IDは repo-relative-file::definition-class.test_method。__main__ wrappersの継承methodは本書の明示aliasで正規化する。inventory rowはdefinition hash、class/method、runtime alias、分類、supported positive OS、unsupported negative OS、必須OS集合、subTest義務、collection modeを持つ。行番号は読取補助だけでidentityにしない。

### SDK分割後の定義位置

受入アダプター、MSRV検証、リゾルバーの既存IDは分割前の論理ファイル名を保つ。
表の行番号は現行の物理ファイルを指す。分割先は
[`definition_paths.py`](../scripts/testing/runner_platform/definition_paths.py) のクラス単位の対応に限定し、
表の `source_id` からは `definition_path(source_id)` で取得する。
収集時には実ファイル・クラス・メソッドから逆引きし、移動前の場所での再定義、別クラスの混入、
実行モジュール名や定義ハッシュの不一致を拒否する。クラスの失敗は論理ID、
モジュール初期化の失敗は実ファイルに結び付ける。テストを動的に生成しない。

~~~text
U = ASTで抽出した全test body + 明示された継承/dynamic/main-only testの正規ID
C_os = runtime loader/main入口から独立に観測した候補ID（import errorも検査結果）
D_os = C_osをreview済み必須pairへ照合した当該OSの実行対象ID
A_os = review済みpolicyから導出した必須ID/OS pair
E_os = 実startTest -> terminal result -> cleanup完了を観測したID/OS pair

domain(policy) == U
global_collected_source_ids == U
union_os(E_os.source_id) == U
全osについて E_os == A_os
全必須pairについて outcome == pass
~~~

revision Cでは上のglobal等式をCI union / 最終公開gateで評価する。ordinary native gateは共通Uとpolicyの完全性を検査したうえで`D_os == A_os.source_ids`、`E_os == A_os`と自OSの追加負例を検査し、`cross_os_complete=false`を必ず出す。C_osの未知ID、alias衝突、必須IDの不在を拒否してからD_osを作り、policyからD_osを捏造しない。foreign非割当IDには他OSの非空required pairを表示するが、そのOSの実行receiptをordinary gateの入力にしない。domain不足・未割当・未知IDはlocalでも拒否し、foreign pairの実行不足はglobal gateで拒否する。

各jobは共通U全一覧を同一digestで受け取り、自OSに必要な実行body集合と負例義務を別欄へ出す。非割当IDをunittest skipとして実行しない。非割当は他OSの必須body実行へ必ず対応付けられ、union collectorで欠落検出する。両者が揃わない分類は「除外」の言い換えなので採用不可。

静的listとruntime collectionは独立入力。定義だけ存在してdiscoverに入らない19件を静的表だけでpassにしない。現在のD_default=137見込みに加え、native Mのmain-only collectorから19件を回収する。将来のload_tests、TestCase継承、parameter生成、import alias、nested classをAST walkerが扱えないなら黙って無視せずcollection error。ASTのtop-levelメソッド個数だけをDoDにしない。

support専用test_*.py（controller_ipc_support / producer_support）はtests=0を明示し、module hashを依存inventoryへ含める。module追加・削除・rename、新しいtest method、main-only wrapperの削除、classがTestCaseでなくなる変更、module import failure、duplicate ID、別classの同名methodを全て差分として検出する。削除分は件数差ではなくID差としてreviewし、同数の別test追加で相殺しない。

### 4.2 no-skip完全実行の成立条件

- 実行対象のskip / expectedFailure / unexpectedSuccess / failure / error / collection errorは全てunion不成立。test開始だけ・result fileだけ・testsRunだけでは不足。
- main-only scriptは各methodとsubTestをstructured reporterで取得する。既存本文を移植せず、__main__ guardとLocal*定義を通る実入口を使う。テキストのOKだけをreceiptへ変換しない。
- positiveのassertion、exit期待、TERM/KILL/reap、不存在確認を変えない。SIGINT/TERM、0/7、source_argument True/False等のsubTest branchも義務にする。OS固有branchはnative pairで実行し、結果を他OSへ代入しない。
- 選択器が空、未知OS、未知分類、envによるtest名filter、取得失敗、job中止、timeout、実cleanup未確認は非0。必須tool不足もskipにしない。
- fresh inventoryはtest_*.pyだけでなく全import先・shell・fixture/template・Justfile/workflow・実行wrapper/reporter/policyをhashする。追加fileと削除fileを検出し、開始前と終了後でpath集合とbytesが一致する。
- 同一CI run ID / run attempt / source tree digest / inventory digest / policy digest / schema versionでartifactを結ぶ。HEAD一致だけではdirty/untracked差分を識別できない。異なるattemptや過去52件/61件のlogを混ぜない。
- runnerの実OS/architecture/Python/just/Bash/必要toolのpathとversion、実argv/cwd/envの許可部分、独立waitのexit、個別result、cleanup、artifact digestを含める。秘密は記録しない。
- receiptのharness postflightと被検査operationの診断値を区別する。例えばG(M)の正しい負例はoperation側`cleanup_complete=false`だが、test supervisorは実際に未起動/残存childなしを確認する。期待されたlock/診断fileの保持を消して成功にせず、harness側の未回収process/pipeを期待負例として免除しない。
- GitHub artifact転送時は期待job identity・run/attempt・digestを検証し、caller任意JSONや単なる環境変数をauthorityにしない。ローカルreceiptも同一userに対する改竄防止sandboxとは主張しない。
- full-unionは全依存jobの実成功を要求するalways評価の必須check。missing/cancelled/skipped jobやartifactなしをsuccessへ変換しない。実branch protection/merge gateとの配線確認は別の実装DoD。

## 5. revision Cの既存入口契約と全変更前義務mapping

初稿Section 5は撤回済み。以下は入口名の便宜的な意味変更ではなく、親が指定した「自OSで有効な全義務」と「CI / 公開の全OS義務」の分離である。成功force flag、古いreceipt、allow/skip/glob除外は導入しない。

| 入口 | 維持する意味 |
| --- | --- |
| isolated-runner-test | U全体とpolicy/aliasを検査し、自OSで有効な全内部component contract + unsupported negativeを実行。自OS必須pair不足は非0。foreign receipt不要、結果はnative限定で`cross_os_complete=false` |
| unit-test / test | diagnostic全件 + 上記native runner全義務 + native workspace全target/all-features/locked + doc/all-features/lockedをAND。現在のRust2経路のtarget/features/docを削らない |
| check / pre-push-check | 上記native全義務と既存の独立gate・clean検査をAND。remote CI receiptは要求しない。既存source-closure全OS artifact除外の非循環設計を維持するが、native contractや旧gateは除外しない |
| unit-test-isolated / pre-push-check-isolated | 既存Linux実行環境の全義務を維持し、native Mac/Windowsの証拠とは呼ばない。既知lifecycle条件を満たさずfull成功と主張しない。foreign receipt取得を新たな依存へ足さない |
| CI runner-full-union -> Test and Build 3OS + preflight | 全U bodyと全有効pairの個別実行証拠 + 旧4 checks。matrix first-step hard ANDを必須にし、local native結果だけでmerge不可 |
| release-check -> kle-release-parity-check等の既存公開入口 | 全OS runner unionを追加ANDし、既存source closure/native UI 3OS/依存公開/公開受入/lifecycle/品質gateは全維持。preflight/phase1/runner unionだけでは公開不可 |

将来のnative runner reportは`native_component_complete`だけを表し、`cross_os_complete=false`固定。CI union reportの`runner_union_complete=true`もrunner領域だけで、`release_success`を表さない。内部collection-only/診断結果はexecution receiptへ昇格しない。ordinary gateの成功は他OSでの実行や全releaseの成功を含意しないが、自OSで有効な義務を落として成功にはできない。

自OSの必要tool/backend不在は非0であり、自動Docker/VM、native fallback、他OS実行への付替えで埋めない。generic Darwinは本来unsupportedなのでLW positiveを125期待へ変更せず、G(M)の厳密拒否とM19本体を実行する。L/W positiveはそのままL/W必須。Darwinのforeign positive不成立をlocal native失敗理由にしない一方、L/W側の未実行をglobal gateで必ず拒否する。

入口検査では現Justfileの依存順だけでなく実到達性・failure伝播も確認する。既存[JustEntrypointTests](../scripts/testing/test_just_entrypoints.py#L12)はupdateのdry-runしか守っていないため、runner/union wiringを守るnegative regressionが新たに必要。

### 5.1 非縮小対応表（全義務はAND、代替関係ではない）

| 変更前またはユーザーDoDの義務 | ordinary native保持先 | CI / 最終公開保持先・欠落時の拒否 |
| --- | --- | --- |
| P 114 bodyのL/M/W各pair | 各OSのP全件、実FS/Git/Bash/leafを純parserへ置換しない | unionで342 pair。1OSの成功を他OSへ代入不可 |
| LW 14 bodyのL/W positive、旧Linux52全体 | L/Wで従来assert/exit/登録/TERM/KILL/reap全実行 | unionで28 pair。Mの125負例をpositiveの代用にしない |
| X 8 bodyのL/M + Windows未対応負例 | L/Mの全16 pair、Wは追加native unsupported負例 | Xの全pairとW負例IDをunion必須化。skip8を免除にしない |
| G 1 bodyのL/M/W | L/Wはnative ownership positive、Mは実起動前拒否 | 3 pairをOS別意味付きで検証。125だけでは不足 |
| M LOCAL main-only19 | Mで実guard/Local*経路と全19 body/subTest | unionで19 pair、通常discover外を静的一覧で補完しただけでは不足 |
| private controllerのL/W拒否 | L/Wで新規native負例、sys.platform patchを証拠にしない | 新規ID/pairもUへ加算し、既存portable unit負例を削らない |
| 全ID/alias/subTest/OS別必須pair/個別execution record | 共通Uの全IDに非空required pair、自OSD/E完全一致 | unique156 / pair408は診断基準値。集合一致 + 追加ID/pair + 前後hash + 生記録を必須化 |
| diagnostic + Rust unit/doc + native全target/features | unit-testの既存2 Rust経路とdiagnostic全件 | product各OSで従来範囲を再実行。runner job成功で代用不可 |
| type/build/fmt/lint/AST/coverage | 現Justfile/check/pre-push各依存と既存coverage入口 | productの既存OS条件・coverage閾値/範囲、preflight/release coverageを全維持 |
| authoring/reference/history/format比較、governance、hook/clean | check/pre-pushの既存依存を一切削らない | productとpreflightの従来比較/governance、公開gateの全義務をAND |
| KUC/interface/downstream/Storybook/motion/source closure | 現check/pre-pushの既存native gateを維持 | 公開gateの3OS leaf/stage/profile/effect/artifactを維持。runner receiptは代用不可 |
| 全native UI 3OS、実IME/日本語/色付きglyph/hit test/媒体と実効果 | 各nativeで可能な旧検査を維持、未達は未達のまま | 全3OSの既存最終受入を必須。Xvfb/parser/LOCAL成功で免除不可 |
| SSH/guest/Docker/daemon/worker/lease/resource/nice/cleanup | Section 8の未解決条件を維持、native routingで閉じない | 実負例・所有/不存在証明までfull unit/pre-push/release成功主張不可 |
| required checks / branch protection / 公開順序 | local pre-pushをpush後CIへ依存させない | exact4 checks + strict=true + union、既存依存公開/registry/公開後受入を全維持 |

137(L) / 142(M) / 129(W) = 408は付録Aの各IDに対応し、routing表は各IDの必須集合を空にできない。未割当のforeign IDも他OSの必須pairへ結ぶ。各receiptのglobal Uは同一、native EだけOS別とし、global union / pair coverage / execution recordsのどれか一つでもなければmerge/公開不可。

## 6. 最小独立implementation unitと具体API（今回実装禁止）

将来配置は`/Users/hiroyuki_furuno/works/private/katana-language-editor/scripts/testing/runner_platform/`。全testbody移動・大refactorは不要。新規制御層を小さく追加し、必要なmain-only5入口の末尾reporter接続と最終wiringを別単位にする。以下のファイル/APIは設計であり、まだ存在・動作・承認済みとは扱わない。

### Unit 1: 静的inventory + schema + negative unit（最初に着手可能）

**将来scope**: 新規`runner_platform/__init__.py`、`inventory.py`、`schema.json`、`policy.json`、`scripts/testing/test_runner_platform_inventory.py`のみ。既存test本文、Justfile、workflow、hook、Rust/ownership backendを変更せず、test moduleをimport/実行しない。

~~~text
build_inventory(root: Path) -> Inventory
validate_policy(inventory: Inventory, policy: Policy) -> RequiredPairs
plan_native(inventory: Inventory, policy: Policy, host_os: NativeOS) -> NativePlan
validate_schema(document: object, kind: DocumentKind) -> ValidationResult

Inventory: schema_version, source_manifest[{path,sha256}], source_digest,
           rows[{source_id,definition_hash,collection_mode,runtime_aliases,
                 required_os,positive_os,negative_os,subtest_obligations}]
NativePlan: inventory_digest, policy_digest, host_os, required_pairs,
            foreign_pairs, cross_os_complete=false
Diagnostic: kind=inventory_diagnostic, violations, cross_os_complete=false
~~~

標準`ast`/`json`/`hashlib`/`pathlib`だけで構成。schemaは未知field/enum/version、型不正、重複ID/alias/pair、空required_os、未知OS、root外/不正path、未解決継承/dynamic定義を拒否する。JSONの重複keyもdecode時に拒否する。class名だけで分類を推測せず、policyは全source IDにexplicitな非空required pairを要求し、追加/削除/renameを黙って受理しない。main-only aliasはSection 2.2の5経路をfile/class/method単位で固定する。support専用2fileの0 bodyは依存manifestに残す。

**tests**: 実temporary source treeのAST/JSON入力で、ID削除・同数入替・新method・alias衝突・Local*継承変更/入口消失・未解決dynamic/継承・unknown/空割当・pair重複・schema型/重複key・source追加/削除/bytes差を拒否する。新しいunit test自身のIDもpolicy/Uに追加し、156/408の固定件数assertは作らない。subTestの値/分岐が静的に決まらなければpolicyへ明示義務を記載し、後段の生eventと独立照合する。正例は構造妥当性だけを示し、手作りJSONでexecution/registry/exit/cleanup成功を認証しない。registry/exit/wait/cleanupはmockしない。

**DoR**: 親Highがrevision Cとこの独立scope/API/義務mappingを最終reviewし、P0/P1なしを確認してから別途実装へ進む。**DoD**: diagnosticとして全ID/必須pair/alias/manifestを列挙し、上記独立unitの正負結果を回収。`validate_schema`の成功は構造検査に限定し、pass receiptを出せない。ordinary/public gateをまだ変更せず、Unit 1完了をfullgate完成・runner実証・merge/release可とは呼ばない。

### Unit 2: native collector（Unit 1にだけ依存）

**将来scope**: 新規`runner_platform/native.py`、`reporter.py`とcollector自身のtest、main-only5fileの`__main__`末尾への最小reporter接続。body/assertion/backend guardは移動/変更しない。

~~~text
collect_native(plan: NativePlan) -> CollectionRecord
run_main_suite(module: ModuleType, mode: CollectOrExecute) -> None
CollectionRecord: kind=collection, host_os, inventory_digest, policy_digest,
                  candidate_ids, collected_source_ids, foreign_assignments,
                  runtime_aliases, import_errors,
                  cross_os_complete=false
~~~

通常TestCaseは実unittest loader、main-onlyは本物のscript/guard/Local*クラスを通し、末尾の`unittest.main`へ実reporterを渡すhelperを接続する。helperはregistryやexitをpatchせず、既存の実TestProgram/runnerとSystemExitを保持する。collect modeは本体非実行の診断に限定し、kind=collectionからpassを作れない。execute modeはUnit 3でのみreceiptを生成する。whole-module除外ではなく全候補を照合し、foreign IDには必須他OSpairを記録、自OSで有効なIDの欠落は失敗。

**実装着手条件**: Unit 1の集合/alias/schema設計と利用するsource APIをreview済みであること。未回収の他OS実測を、このcollectorを実装する前提にしない。依存単位の不具合が判明した場合は統合前に直す。**DoD/tests**: 実native collectorからD_osとaliasを独立回収し、import error/0件/重複/main-only欠落/動的差分を検出。mock collector/registryでcoverageを証明しない。M19は実Mac、W collectionは実Windowsで確認し、未観測OSを対応済み扱いしない。collect成功だけでは全body実行義務は未達。

### Unit 3: execution receipt（Unit 1/2に依存）

**将来scope**: 新規`runner_platform/execution.py`、`receipt.py`、`union.py`と各test、必要なnative unsupported負例の追加。既存156 body/assert/exit/cleanupはそのまま実行し、backendのDarwin guardを緩めない。

~~~text
execute_native(plan: NativePlan, collection: CollectionRecord,
               context: RunContext) -> NativeReceipt
verify_native(plan: NativePlan, receipt: NativeReceipt) -> ValidationResult
verify_union(inventory: Inventory, policy: Policy, context: CIRunContext,
             receipts: Sequence[NativeReceipt], jobs: Sequence[JobRecord]) -> UnionReceipt

NativeReceipt: kind=native_execution, run_id, attempt, tested_sha, pr_head_sha,
               job_identity, host_os, architecture, source/inventory/policy_digest,
               collection_digest, records[{source_id,os,subtests,start,terminal}],
               process_wait, harness_postflight, before/after_manifest, artifact_digest,
               native_component_complete, cross_os_complete=false
UnionReceipt: kind=ci_runner_union, run_id, attempt, tested_sha,
              source/inventory/policy_digest, validated_native_artifact_digests,
              collected_ids, executed_ids, required_pairs, executed_pairs,
              runner_union_complete, cross_os_complete
~~~

supervisorが実childを起動/waitし、実TestResultのstart/terminal/subTest/cleanupを記録する。自己申告JSON、exit0だけ、testsRunだけではpassへ昇格しない。失敗/skip/expectedFailure/中断/timeout/未回収は非成功で保持し、fail-fastで後続収集を消さない。unionはCI提供のjob identity/resultとartifact digestを別経路で照合し、同run/attempt/sourceのL/M/W全receipt、Uとpairの完全一致だけで`cross_os_complete=true`にできる。localはremote取得不要、unionを偽るflagは持たない。

**実装着手条件**: native collectionと実process監督の安全契約・APIをreview済みであり、未解決lifecycle範囲を混ぜない。受動的なvalidator/receipt実装まで全OS実測待ちにしない。危険なprocess起動は、そのOSで安全契約を確認するまで実行しない。**DoD/tests**: native real CLI/child/process/registration/exit/cleanupと実subTest結果を全OSで回収し、Section 7の欠落/改竄/中断/残存負例を実行。静的receipt改変をvalidatorの負例に使うのは可だが、mock registry/exit/cleanupを成功証明へ使わない。native単位合格は全OS unionや公開成功とは別。

### Unit 4: CI hardwiringと既存公開gateへの接続（Unit 1/2/3に依存）

**将来scope**: Justfileのnative入口接続、`test-and-build.yml`のrunner3OS -> mandatory union -> 既存product matrix、既存最終公開gateのunion追加AND、wiring/governanceの回帰test。branch protectionの4名/strict、既存preflight品質範囲、その他旧gateは変更/削減しない。release validator等の具体的な既存接続先は親がこの単位の差分scopeをreviewしてから変更する。

**実装着手条件**: Unit 1/2/3のsource契約と非循環DAGをreview済み、Section 5.1の全義務を保持し、実required contractを再照合すること。CIを作って取得する全OS証跡を、CIを作る前提にしてはならない。検証待ちの単位を完了にすることなく、Draft内で接続sourceと負例を実装できる。**本PRのReady/mergeと公開前のDoD/tests**: current全body/有効pair・schema/receipt負例を回収し、実CIでrunner failure/cancel/skip、union failure/cancel/skip/欠落、artifact不足、古いattempt、product旧gate failure、preflight failureを投入し、matrix first-step実非0とmerge/公開拒否を観測する。workflowテキスト/YAML検査は補助であり、それだけではskip穴を閉じたとは呼ばない。local pre-pushがremote artifactなしでnative全義務に到達し、product unit-testからrunner jobへ再帰しないことも実入口で検証する。

全単位を1つの大refactorへまとめない。Unit 1は承認後に単独実装・検証可能だが、その診断だけではordinary gateを置換しない。Unit 4までの実証と親reviewが揃う前に公開gateの成功や完了を認めない。旧義務を消す暫定配線も禁止する。一方、検証用Draftの接続sourceを実装することと、検証済みの新gateを採用してReady/merge/公開することは区別する。未実測を理由に独立した実装を停止する新しい承認条件は設けない。

## 7. 実装時に必須のnegative regressions

以下は**新規回帰の設計名**であり、既に存在するtest名/成功ログではない。

| 新規回帰シナリオ | 非成功または厳密拒否の条件 |
| --- | --- |
| inventory drop / same-count substitution | 1 ID削除、別ID追加で総数が同じでもU差を検出 |
| main-only disappear | Local* wrapper削除/クラス継承変更/収集経路欠落で19件欠落を検出 |
| collection error / duplicate / zero selection | import failure、alias衝突、未知分類、filter、0件shardを拒否 |
| per-OS coverage hole | U全体が揃ってもW Jobの1件やM privateの1件がなければ失敗 |
| skip / xfail / cancellation | skipped test/job、expectedFailure、途中中止、timeoutをpass receiptへ変換しない |
| stale/cross-attempt/source-drift | 旧52件log、別run/attempt、同HEAD別dirty bytes、追加file、source/template/policy途中変化を拒否 |
| forged receipt / missing postflight | 手作り成功JSON、cleanup_complete=false、独立wait/終了記録なし、未回収pipe/processを拒否 |
| ordinary native entry regression | remote receiptなしで全native unit/test/check/pre-push義務へ到達する。native pair/負例/旧gate不足は非0、`cross_os_complete=false`。foreign成功やCIを要求する循環を拒否 |
| required CI / public release regression | unionなしでmerge/公開不可。runner job -> unit-test再帰、productのjob-level skip、first-stepより前の条件付き成功、mandatory unionを欠いたworkflowを拒否 |
| required result propagation | 実runner/unionのfailure/cancel/skipped/欠落を各exact matrixのhard-failureへ伝播。旧product/preflight失敗や全体中止を成功扱いしない |
| generic native Darwin refusal | 実launcherにmarker command、125 + marker/identity未生成 + pending/cleanup未確認 + IPC.check拒否。Linux positiveの期待は変更しない |
| private controller native L/W refusal | mocked sys.platformではなく本物のL/W processで公開private入口を呼び、command/marker/phase作成より前に拒否。generic Windows Job成功とは独立 |
| POSIX primitive on W | 必要primitiveの未対応を実検出し、対象phaseの起動前拒否・副作用なしを検査。XのL/M本体実行も維持 |
| Windows Job failure boundaries | suspended assignment失敗、resume前取消し、console event失敗、active descendant残存、handle close失敗を実OSで検証し成功を捏造しない |
| unrelated process protection | Linux/Windowsの既存sentinel生存、Mで未登録/別root stageを停止しない。PIDだけの権限や任意JSONによるsignalを拒否 |

既存のOwnedIpcTests.test_forged_success_without_registration_retains_lock、
OwnedShellTests.test_uncertain_phase_retains_lock_and_ipc、
NativeOwnershipPlatformTests.test_native_backend_is_verified_or_rejects_before_command、
FinalizeUnits 2件、
LifecycleUnits.test_raw_json_never_grants_stage_signal_authority、
RegisteredProbes.test_forged_record_cannot_register_another_owned_roots_stageは残す。
unit parserのpatchとreal process probeを混同せず、IT/E2EのCLI mockを増やさない。

## 8. 本scopeで解決しない既知未解決

一次情報は[現tasks.mdのisolated-linux-lifecycle](../openspec/changes/v0-1-0-language-editor-extraction/tasks.md#L249)のHigh readonly review要約。別のisolated/runner lifecycle design文書が既にあるとは主張しない。

| 未解決 | 本platform routingで閉じない理由 |
| --- | --- |
| SSH切断/終了とguest残存 | SSH processのwaitはguest/daemonの取消し・不存在証明ではない |
| 外側2秒TERM/KILL 対 内側15秒CID登録 | 観測/登録より先に監督が失われ得る。runner-support.shのcollect_clientにも15秒がある。timeout値変更だけで解消しない |
| Docker daemon / builder / 実worker所有 | client Job/group回収はdaemon側buildの停止証明ではない。CID/image/endpoint/nonce照合、create/start分離、所有builder/workerの取消し・不存在確認が別途必要 |
| guest cache予算・実workload nice | host測定だけではguest resource/priorityを証明できない。LOCAL probe nice19はDocker builder実workerのnice証明ではない |
| lease失効後のphase開始 | 新phaseを禁止するguest監督方式の詳細・独立review・実負例が未完 |
| generic Darwin descendant recovery | POSIX PGID空、同一user、private channel、0700、registered timerの限定回収をgeneric escaped descendant回収へ拡張できない |

同tasksの「実Dockerの切断/遅延/誤identity負例が通るまでfull unit/pre-push成功と扱わない」を維持する。Linux Python旧52件の成功もこの条件の免除ではない。新scopeのunion greenはrunner testsの分類・完全実行の証拠に限定し、未解決lifecycleやrelease成功へ昇格しない。

[workspace-search-oracle-process-design](v0-1-0-workspace-search-oracle-process-design.md)も読み、childless leaf、Cargoは外側owner、仮結果とpostflight、release_evidence=falseの境界を維持する。新M probesのforced root KILL/registered PGID回収はその限定されたLOCAL事例であり、任意descendant/SSH/Dockerの安全性主張ではない。

native KUCの3OS実IME、日本語、U+2B50 U+FE0Fの正確な色付きglyph、計測/hit test、媒体と同一runの実効果は独立必須（[tasks.md:10](../openspec/changes/v0-1-0-language-editor-extraction/tasks.md#L10)、[release-readiness:368](v0-1-0-release-readiness.md#L368)）。portable parser、Python文字保持、VS16 byte range、Xvfb、LOCAL process成功で免除しない。

## 9. DoR / DoDと未検証リスク

### 本事前設計のDoD

- [x] 保存retry1の正確なcommand/exit/tracebackとsourceのguard/期待不一致を対応付けた。
- [x] 実source名・method名の全静的inventory、main-only19件、既存skip8件を分類した。
- [x] Linux positive全維持、Windows Job、portable3OS、Darwin negative、M LOCALを別義務へした。
- [x] 同一一覧/collection/実body union/OS-required pairの欠落検出、nativeと全OSの非0契約、負例を定義した。
- [x] lifecycle要約とnative KUC3OS要件を未解決/独立必須として維持した。
- [/] 親P1-1の修復案: 初稿A/Bのlocal receipt制約を撤回し、native全義務とpush後CI/final releaseのDAGへ分離した（Sections 3.4/5）。
- [/] 親P1-2の修復案: exact4 checks/strict/rulesets実証、matrix always + first-step hard-fail + 全体中止時admission拒否を設計した（Section 3.4）。
- [x] 全変更前義務mappingと、最初の独立Unit 1の具体API/scope/tests、後続3単位のDoR/DoDを固定した。
- [ ] 親High最終review。`[/]`は文書での指摘対応であり、親のresolve/承認や実装・CI実証完了ではない。

### 実装開始のDoR（今回はここを越えない）

- [ ] 親Highがrevision Cの循環/skip穴/非縮小mappingを最終reviewし、残P0/P1が0であることを確認する。
- [ ] Unit 1の5新規file/API/schema/negative unitだけを最初の独立scopeとして承認する。既存gate切替や全body移動を含めない。
- [ ] 開始時のfresh source/policy義務集合とrequired checks契約を照合し、旧snapshot件数や過去CIをcurrent合格に使わない。

### 将来実装を完了扱いするDoD

- [ ] revision Cと非縮小対応表が親High最終review済みで、全変更前義務に保持先がある。A/Bの再選択を条件にしない。
- [ ] fresh runtime collectionでU/alias/137+19見込みを照合し、動的/継承testも欠落しない。
- [ ] current sourceの全ID/全OS-required pairをno-skip実行し、独立exit・cleanup・source前後一致を回収した。
- [ ] 新negative regressions、既存positive/negativeが全成功し、件数だけの代替判定がない。
- [ ] ordinary native入口の全target/features/doc + 全有効component/unsupported negativeと旧pre-push独立gateを維持し、remote receiptなし・`cross_os_complete=false`・非再帰を実証した。
- [ ] exact4 checksとunionのhard AND配線、strict=true維持、失敗/skip/cancel/全体中止時のfail-closedを実CIとmerge/公開admissionで実証した。
- [ ] 既存最終公開gateへunionを追加ANDし、native UI 3OS/診断/coverage/authoring/governance等の全旧義務を維持した。Unit 1診断やrunner unionだけでfullgate完成としない。
- [ ] lifecycleに依存するfull unit/pre-pushの成功主張は別未解決taskの条件を満たしてから行う。

run-4のLinux Python discovery受入はSection 1.2の保存記録で確認した。それ以外の新collectorの独立照合、run-4後にsourceが変わった場合のLinux再検査、current native M19件の全実行、native Windows全pair、structured reporter/CI receipt/mandatory配線、環境のBash/just/gtimeout/Python/symlink要件、phase cancellationとresource上限の実挙動は未検証。Mac LOCALのgtimeout/coreutils、ps列、fcntl、niceはCI runnerに存在するとは仮定しない。テスト失敗時に約束したcoverageを削って環境問題を隠さない。

新しいrouting/reporter自体も信頼境界になる。テストと同じ誤分類を共有して検証器まで誤ることを防ぐため、独立AST差分・runtime collection・義務集合・raw execution結果を突き合わせる。これらをまだ実装・実証していない本書だけで品質矛盾が解消済みとは報告しない。

## 親レビュー: 原指摘とrevision Cの修復対応（親High最終review待ち）

2026-10-22の親reviewでは、OSごとの有効なbody義務をすべて残す方針と156定義の
診断inventoryは確認したが、案A/B全体の実装は承認していない。以下の原指摘を残し、revision Cの対応先を併記する。文書著者の判断だけで親reviewをresolveしない。

- P1: Section 5の通常unit-test/pre-pushへ同一sourceのCI全OS unionを必須化すると、
  push前にはそのCI runを生成できず、CI起動前pushと相互待ちになる。
  既存のpre-pushと公開前の全OS gateを区別し、検証範囲を保ちながら非循環の配線を
  確定するまで、既存公開入口の変更に進まない。便宜的成功flag/古いreceiptで迂回しない。
- P1: union依存jobがfailure/cancel時にskipされるだけでは、GitHubのrequired checkへ
  確実に非成功を伝えたことにならない。実required check名とalways評価のhard failureを
  照合し、失敗したunionを既存必須checkの成功へ変換できない配線が必要。
- P2: 静的156定義、通常discover137、main-only19の関係は診断snapshotである。
  collectionと個別実行結果の独立照合が済むまで、固定件数による完全性判定に使わない。

| 原指摘 | revision Cの修復 | 残す検証/停止点 |
| --- | --- | --- |
| P1-1 push前CI receipt循環 | Sections 3.4/5でlocal native -> push -> runner -> union -> productの一方向。preflight/localからunionへの待機辺はない | 親Highが非循環性/全義務mappingを確認後にUnit 1。実入口非再帰はUnit 4で実証 |
| P1-2 union failureをrequired successへ変換するskip穴 | exact4 checks/strictを固定。product always評価 + 最初のhard-fail、union全job/記録照合、4実successとunionのadmission AND | 実CIのfailure/cancel/skip/全体中止負例をUnit 4で回収するまで配線成立を主張しない |
| P2 固定件数による完全性誤認 | U/C/D/Eとalias/subTest/pairを独立照合。156/137/19/408はsnapshotで、新規負例/Unit 1のtestも集合へ加算 | Unit 1診断だけではcollection/body/全OS成功を主張しない |

設計上の循環とskip成功経路には上記修復を与えたが、親High最終reviewは未回収。もし実装候補がnative有効pairを削る、pre-pushをCIへ再依存させる、またはmatrix first-stepをskipできるなら、その根拠をP1として残し、native責務の復元/逆向き辺の除去/無条件hard-failへ修復する。旧公開gateを緩めてP1を消さない。

Linux既存入口のcurrent実行は後に`workspace-python-linux-current-20261022/run-4/`で
137件/実exit0/postflight0/107入力前後一致を回収した。これは上記CI設計の成立、
native Mac/Windows全義務や公開の証明ではない。失敗したrun1/2/3は成功へ混ぜない。

## 付録A. 完全静的inventory（設計snapshot）

以下の各表は scripts/testing/内の実fileとdefinition class。method名は実sourceそのもの。正規IDはfile::class.method、分類は2節に従う。Mのplain mixin以外は通常discover候補であり、実collection結果ではない。

inventory/snapshotの作り方はimportせず、ASTからtop-level classのtest_* methodを列挙。全78個のPython/shell/txt source/fixtureとJustfile/workflowを合わせた80入力について、sorted [repo-relative path, SHA256(bytes)] pairsをcompact ASCII JSON（separators=(',', ':')）化し、そのSHA256は
b1d2bc826a23db0e13b979879057eeb1761538d681778e2acf64cc021468da05。
これは今回の診断snapshot指紋であり、CI実行receiptではない。全文inventoryとruntime collectionの同等性は将来別検査する。


### scripts/testing/test_isolated_linux_arguments.py::IsolatedLinuxArgumentTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_entrypoint_creates_acceptance_directory_before_running_just (10) | P | L,M,W |
| test_d2_raw_log_survives_build_output_cleanup (22) | X | L,M |
| test_invalid_arguments_exit_before_side_effects (44) | P | L,M,W |
| test_valid_modes_require_docker_without_side_effects (71) | P | L,M,W |
| test_collect_client_reaps_exiting_child_without_finalization (85) | P | L,M,W |
| test_finish_client_preserves_uncertain_child_until_cleanup (108) | P | L,M,W |
| test_finish_client_clears_child_for_complete_cid (164) | P | L,M,W |

終了後のログ保持検査はPOSIXのファイル記述子に基づく掃除を実行する。
Windowsのskipを成功証跡には数えない。

### scripts/testing/test_isolated_reference_seed.py::IsolatedReferenceSeedTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_materializes_only_fixed_commit_and_verifies_seed (7) | P | L,M,W |
| test_replace_ref_does_not_change_fixed_seed_or_source_state (24) | P | L,M,W |
| test_validate_does_not_create_outputs (45) | P | L,M,W |
| test_invalid_schema_revision_and_source_do_not_create_destination (51) | P | L,M,W |
| test_existing_destination_and_symlink_are_preserved (67) | P | L,M,W |
| test_source_and_symlinked_source_destinations_are_rejected_unchanged (83) | P | L,M,W |
| test_user_template_environment_is_ignored (94) | P | L,M,W |
| test_verify_rejects_tampering_attached_head_and_remotes (121) | P | L,M,W |
| test_verify_rejects_untracked_ignored_and_alternates (133) | P | L,M,W |
| test_verify_rejects_gitfile_seed (150) | P | L,M,W |
| test_verify_rejects_replace_refs_and_grafts_symlink (156) | P | L,M,W |

functional-frame診断は任意のproducer/verifier実行ファイルを受け付けない。
既存controllerのsource freeze/600秒/nice19/jobs1/12GiB床/target成長6GiBの下で、
固定workspaceのCargo metadataと各対象binaryのCargo rustc出力を照合する。
最終compilerだけに毎回異なるmetadataを渡し、各compiler-artifactのfresh=falseと
build-finished成功を要求する。起動前後のhashとdev/ino/mode/size/mtime_ns/ctime_nsも
一致させる。trusted Cargo/toolchain・依存cache自体の暗号学的attestationではない。
producerのIncompleteとsynthetic診断限定を維持し、native/公開の証拠へ格上げしない。
実コンパイルは資源条件成立後に検証する。

### scripts/testing/test_functional_frame_build.py::BuildBindingTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_artifacts_reject_wrong_fields_and_arbitrary_binary (88) | P | L,M,W |
| test_binary_replacement_and_content_change_are_rejected (138) | P | L,M,W |
| test_duplicate_missing_failed_and_trailing_messages_are_rejected (109) | P | L,M,W |
| test_fresh_or_missing_fresh_artifacts_are_rejected (128) | P | L,M,W |
| test_metadata_rejects_wrong_package_membership_and_target (70) | P | L,M,W |
| test_nonregular_artifact_is_rejected (154) | P | L,M,W |
| test_old_cli_binary_arguments_are_rejected_before_build (161) | P | L,M,W |
| test_valid_metadata_and_artifacts_are_bound (54) | P | L,M,W |

### scripts/testing/test_functional_frame_intake_e2e.py::FunctionalFrameDriverTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_binding_epoch_requires_nonnegative_integer_and_equal_boundaries (68) | P | L,M,W |
| test_frame_ids_cannot_escape_the_media_directory (61) | P | L,M,W |
| test_nested_search_types_are_exact (84) | P | L,M,W |
| test_old_forwarding_schema_is_rejected_before_state (98) | P | L,M,W |
| test_path_spelling_does_not_replace_file_identity (16) | P | L,M,W |
| test_settled_state_rejects_extra_missing_and_nonobject_values (46) | P | L,M,W |
| test_settled_state_requires_exact_numeric_types (34) | P | L,M,W |
| test_transition_input_preimage_is_not_required_to_equal_settled_state (110) | P | L,M,W |
| test_wrong_settled_body_is_rejected (116) | P | L,M,W |

### scripts/testing/test_host_effect_github.py::ProducerAuthenticationTests

GitHub の応答を入力にした移植可能な単体検査。実際の hosted 実行を申告しない。

| test method (line) | class | required OS |
|---|---|---|
| test_returns_run_bound_artifact_after_log_id_and_zip_digest_verification (17) | P | LMW |
| test_rejects_wrong_run_attempt_candidate_or_workflow (76) | P | LMW |
| test_rejects_wrong_job_step_order_duplicates_and_profile (86) | P | LMW |
| test_rejects_missing_or_ambiguous_upload_proof (99) | P | LMW |
| test_rejects_mismatched_or_duplicate_artifact (117) | P | LMW |
| test_rejects_bad_zip_digest_and_unknown_profile (126) | P | LMW |
| test_verify_all_returns_all_fixed_profiles (133) | P | LMW |
| test_verify_all_rejects_missing_or_substituted_identity (146) | P | LMW |
| test_verify_all_rejects_duplicate_job_or_artifact_ids (163) | P | LMW |
| test_accepts_historic_legacy_pair_and_all_current_selections (41) | P | LMW |
| test_rejects_inexact_current_set_and_invalid_capture (61) | P | LMW |
| test_ungroup_rejects_collapse_document_supplement (68) | P | LMW |

### scripts/testing/test_host_effect_join.py::HostEffectJoinTests

| test method (line) | class | required OS |
|---|---|---|
| test_HEJ_001_accepts_exact_collapse_archive_and_rejects_unknown_member (112) | P | LMW |
| test_HEJ_002_builds_fixed_locked_rust_command (116) | P | LMW |
| test_HEJ_003_rejects_malformed_source_args (119) | P | LMW |
| test_HEJ_004_accepts_exact_markdown_jump_archive (122) | P | LMW |
| test_HEJ_005_rejects_missing_or_extra_markdown_jump_members (125) | P | LMW |
| test_HEJ_006_rejects_invalid_markdown_jump_index (128) | P | LMW |
| test_HEJ_007_rejects_duplicate_schema_in_both_orders (131) | P | LMW |
| test_HEJ_008_rejects_nested_duplicates_and_non_utf8 (141) | P | LMW |
| test_HEJ_009_rejects_mixed_and_unanimous_wrong_leaves_before_cargo (153) | P | LMW |
| test_HEJ_010_rejects_candidate_and_input_digest_mismatches_before_cargo (158) | P | LMW |
| test_HEJ_011_rejects_duplicate_binding_identity_before_cargo (167) | P | LMW |
| test_HEJ_012_requires_exact_keyword_only_expected_identity (170) | P | LMW |
| test_HEJ_013_returns_all_exact_matches_and_propagates_cargo_failure (183) | P | LMW |
| test_HEJ_014_rejects_unanimous_malformed_input_digests_before_cargo (188) | P | LMW |
| test_ungroup_shape_requires_explicit_selection_and_exact_member_set (77) | P | LMW |
| test_ungroup_index_rejects_other_schemas_native_claims_and_invalid_dimensions (94) | P | LMW |
| test_ungroup_join_checks_all_authenticated_formats_before_rust (100) | P | LMW |
| test_ungroup_join_keeps_the_fixed_rust_gate_and_original_bytes (109) | P | LMW |
| test_transfer_shape_requires_exact_fixture_layout_and_snapshot_diagnostic (62) | P | LMW |
| test_transfer_join_uses_rust_gate_and_keeps_diagnostic_only_groups_non_authoritative (74) | P | LMW |
| test_position_shape_is_transfer_base_without_cross_group_diagnostic (23) | P | LMW |
| test_position_join_uses_rust_gate_and_rejects_same_position_formats (44) | P | LMW |

### scripts/testing/test_just_entrypoints.py::JustEntrypointTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_update_dry_run_does_not_require_katana_repo (13) | P | L,M,W |

### scripts/testing/test_owned_process.py::OwnedProcessTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_normal_and_failed_commands_preserve_result (108) | LW | L,W |
| test_pending_stop_before_registration_prevents_command (118) | LW | L,W |
| test_stop_during_registration_is_not_lost (126) | LW | L,W |
| test_parent_only_signal_collects_stubborn_grandchildren (131) | LW | L,W |
| test_repeated_requests_and_unrelated_process_survive (143) | LW | L,W |
| test_leader_first_exit_still_collects_descendants (155) | LW | L,W |
| test_failed_leader_still_collects_descendants (158) | LW | L,W |
| test_child_first_exit_still_collects_grandchild (161) | LW | L,W |
| test_grandchild_first_exit (166) | LW | L,W |
| test_build_client_plugin_graph_has_separate_phase_identity (169) | LW | L,W |
| test_completed_real_phase_releases_lock_and_ipc (175) | LW | L,W |

### scripts/testing/test_owned_process_acquisition.py::OwnedAcquisitionRaceTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_signal_between_lock_mkdir_and_owner_write (84) | P | L,M,W |

### scripts/testing/test_owned_process_ipc.py::OwnedIpcTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_foreign_capability_cannot_request_or_dispose (25) | P | L,M,W |
| test_conflicting_lock_is_never_removed (30) | P | L,M,W |
| test_confirmed_empty_run_releases_own_lock_and_ipc (38) | P | L,M,W |
| test_uncertain_phase_retains_lock_and_diagnostics (44) | P | L,M,W |
| test_unknown_ipc_file_retains_lock (53) | P | L,M,W |
| test_replaced_lock_directory_is_not_removed (60) | P | L,M,W |
| test_incomplete_acquisition_does_not_authorize_removal (71) | P | L,M,W |
| test_forged_success_without_registration_retains_lock (78) | P | L,M,W |

### scripts/testing/test_owned_process_platform.py::NativeOwnershipPlatformTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_native_backend_is_verified_or_rejects_before_command (19) | G | L,M,W |

### scripts/testing/test_owned_process_shell.py::OwnedShellTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_parent_pid_only_int_and_term_during_registered_wait (13) | LW | L,W |
| test_signal_pending_before_launch_registration_and_repeated_signal (30) | LW | L,W |
| test_pending_signal_at_lock_acquisition_boundary (44) | P | L,M,W |
| test_signal_after_lock_ownership_before_next_phase (56) | P | L,M,W |
| test_conflicting_lock_plus_pending_signal_preserves_foreign_owner (63) | P | L,M,W |
| test_validation_failure_precedes_seed_cache_and_lock (76) | LW | L,W |
| test_uncertain_phase_retains_lock_and_ipc (119) | P | L,M,W |

### scripts/testing/test_process_inventory.py::ProcessInventoryParserTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_posix_name_and_spaces_are_read_from_ucomm (16) | P | L,M,W |
| test_posix_invalid_and_duplicate_pid_fail (21) | P | L,M,W |
| test_windows_headerless_csv_is_structurally_parsed (28) | P | L,M,W |
| test_windows_invalid_and_duplicate_rows_fail (35) | P | L,M,W |
| test_non_windows_scope_comparison_preserves_case (49) | P | L,M,W |
| test_scope_rejects_empty_paths_and_posix_names_over_ucomm_limit (54) | P | L,M,W |

### scripts/testing/test_process_inventory.py::ProcessInventoryLiveTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_collector_includes_this_python_pid (64) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_cases.py::WorkspaceContentOracleCasesTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_case_matrix_is_complete_deterministic_and_typed (22) | P | L,M,W |
| test_materialized_fixture_bytes_and_explicit_candidates (45) | P | L,M,W |
| test_request_is_strict_json_with_boolean_flags (71) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_cleanup.py::LeafProcessCleanupTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_cleanup_interruption_combines_original_and_still_reaps (17) | X | L,M |
| test_unjoined_worker_keeps_sole_pipe_close_ownership (49) | X | L,M |
| test_unwaited_real_child_reports_incomplete_without_parent_pipe_close (81) | X | L,M |

### scripts/testing/test_workspace_content_oracle_comparison.py::ComparisonTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_compares_exact_ranges_snippets_and_order_not_just_hit_counts (25) | P | L,M,W |
| test_does_not_normalize_or_deduplicate_matching_duplicate_results (40) | P | L,M,W |
| test_checks_missing_utf8_and_directory_diagnostics_independently (49) | P | L,M,W |
| test_empty_and_zero_queries_expect_no_read_diagnostics (62) | P | L,M,W |
| test_invalid_regex_is_typed_not_a_successful_empty_search (71) | P | L,M,W |
| test_checks_real_fixture_files_and_directory_mutations (80) | P | L,M,W |
| test_rejects_a_real_fixture_symlink_even_when_target_bytes_match (96) | P | L,M,W |
| test_rejects_unexpected_fifo_without_blocking_on_a_reader (105) | X | L,M |

### scripts/testing/test_workspace_content_oracle_controller.py::ControllerUnits

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_templates_have_exact_known_baseline_and_match_counts (18) | P | L,M,W |
| test_generated_sources_preserve_outer_checks (28) | P | L,M,W |
| test_generation_rejects_modified_script (48) | P | L,M,W |
| test_source_bound_modules_are_small_and_do_not_route_cargo_to_leaf (54) | P | L,M,W |
| test_all_owned_source_files_obey_200_line_limit (67) | P | L,M,W |
| test_render_rebinds_current_checkout_and_interpreter_with_explicit_anchors (76) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_controller_bootstrap.py::BootstrapProbes

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_actual_root_exit_is_observed_and_preserved_without_cleanup_claim (90) | M | M |
| test_callable_interrupt_reaps_owned_root_and_retains_incomplete_frame (99) | M | M |
| test_actual_owner_loss_refuses_new_payload_and_stops_only_registered_timer (111) | M | M |
| test_short_lived_root_exit_23_is_not_interruption (133) | M | M |

### scripts/testing/test_workspace_content_oracle_controller_finalize.py::FinalizeUnits

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_missing_outer_results_cannot_promote (16) | P | L,M,W |
| test_failed_postflight_and_remaining_group_cannot_promote (22) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_controller_forced_bootstrap.py::ForcedBootstrapProbes

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_real_forced_root_kill_reaps_and_recovers_only_registered_stage (95) | M | M |

### scripts/testing/test_workspace_content_oracle_controller_ipc.py::ControllerIPC

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_real_issuer_channel_lineage_and_actual_nice (20) | M | M |
| test_actual_gnu_timeout_stage_group_shape (33) | M | M |
| test_channel_wait_is_bounded_without_blocking_own_observer (39) | M | M |
| test_real_channel_eof_and_oversized_message_fail (51) | M | M |
| test_existing_context_cannot_be_reissued (61) | M | M |
| test_real_producer_rejects_wrong_environment_before_any_command (67) | M | M |
| test_issuer_rejects_changed_prepared_lock_without_releasing_stage (75) | M | M |
| test_real_issuer_rejects_reader_in_another_owned_group (83) | M | M |
| test_issuer_refuses_a_stale_original_deadline (92) | M | M |

### scripts/testing/test_workspace_content_oracle_controller_registered_bootstrap.py::RegisteredProbes

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_real_registered_stage_is_recovered_after_root_interrupt (56) | M | M |
| test_rendered_shell_syntax_without_running_the_guard (70) | M | M |
| test_forged_record_cannot_register_another_owned_roots_stage (77) | M | M |

### scripts/testing/test_workspace_content_oracle_fixture_lease.py::FixtureLeaseTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_removes_real_fixture_after_success (12) | P | L,M,W |
| test_keeps_original_failure_after_confirmed_cleanup (18) | P | L,M,W |
| test_retains_workspace_only_for_unconfirmed_leaf_ownership (28) | P | L,M,W |
| test_removes_workspace_when_leaf_error_confirms_ownership_released (41) | P | L,M,W |
| test_reports_real_cleanup_failure_together_with_original_failure (52) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_launch.py::LeafProcessLaunchTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_constructor_return_cancellation_is_owned_reaped_and_restored (19) | X | L,M |
| test_ignored_sigint_is_not_changed_by_launch_guard (57) | X | L,M |
| test_background_thread_is_rejected_before_process_creation (82) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_process.py::LeafProcessTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_unicode_echo_and_production_defaults (20) | P | L,M,W |
| test_explicit_nonzero_is_returned_not_hidden (28) | P | L,M,W |
| test_bad_stdin_process_error_is_explicit (33) | P | L,M,W |
| test_full_request_and_both_output_pipes_can_progress (38) | P | L,M,W |
| test_unread_stdin_times_out_and_writer_is_joined (47) | P | L,M,W |
| test_sleeping_child_times_out_and_is_reaped (51) | P | L,M,W |
| test_closed_pipes_do_not_skip_wait_deadline (57) | P | L,M,W |
| test_exact_small_caps_are_accepted (61) | P | L,M,W |
| test_reader_bounds_before_append_and_reports_real_closed_pipe (66) | P | L,M,W |
| test_each_overflow_wakes_before_child_exit_or_deadline (78) | P | L,M,W |
| test_both_pipes_overflow_without_deadlock (87) | P | L,M,W |
| test_broken_stdin_is_not_accepted_even_with_exit_zero (95) | P | L,M,W |
| test_launch_error_is_explicit (99) | P | L,M,W |
| test_invalid_arguments_reject_before_real_spawn (107) | P | L,M,W |
| test_expired_deadline_rejects_before_launch (130) | P | L,M,W |
| test_shell_metacharacters_are_literal_arguments (134) | P | L,M,W |
| test_ignored_terminate_is_killed_after_grace_and_reaped (142) | X | L,M |
| test_interruption_cleans_up_before_reraising (179) | X | L,M |

### scripts/testing/test_workspace_content_oracle_producer.py::ProducerUnits

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_metadata_selects_fixed_roles_only (26) | P | L,M,W |
| test_metadata_rejects_ambiguity_wrong_graph_target_and_manifest (30) | P | L,M,W |
| test_context_rejects_wrong_frame_nonce_pid_toolchain_and_deadline (46) | P | L,M,W |
| test_environment_rejects_actual_fixed_input_drift (57) | P | L,M,W |
| test_prepared_files_reject_lock_start_and_source_list_drift (66) | P | L,M,W |
| test_source_records_match_legacy_bytes_and_detect_new_files (84) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_producer_before_launch.py::CheckpointUnits

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_reference_refusal_never_launches_the_real_marker_child (30) | P | L,M,W |
| test_consumer_refusal_checks_again_after_reference_child (44) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_producer_io.py::ProducerIO

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_real_stdout_stderr_exit_and_inherited_group (46) | M | M |
| test_actual_timeout_requests_outer_owner_and_never_returns_success (63) | M | M |

### scripts/testing/test_workspace_content_oracle_producer_lifecycle.py::LifecycleUnits

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_success_cleanup_runs_after_child_cleanup_and_archives_only_unit_diagnostics (47) | P | L,M,W |
| test_failure_is_retained_as_unit_only_not_release_evidence (61) | P | L,M,W |
| test_raw_json_never_grants_stage_signal_authority (78) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_producer_portable.py::PortableAdmission

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_root_is_derived_from_real_module_checkout (19) | P | L,M,W |
| test_windows_condition_imports_without_fcntl_and_refuses_execution (32) | P | L,M,W |
| test_unfrozen_environment_is_rejected_including_empty_wrapper_values (48) | P | L,M,W |
| test_cargo_config_compiler_overrides_are_not_silently_erased (57) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_receipts.py::BuildReceiptTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_reconstructs_both_roles_from_independent_cargo_output (57) | P | L,M,W |
| test_rejects_old_run_source_lock_and_toolchain_receipts (62) | P | L,M,W |
| test_rejects_swapped_roles_or_same_executable_bytes (70) | P | L,M,W |
| test_rejects_binary_changes_even_when_receipt_fields_are_unchanged (81) | P | L,M,W |
| test_rejects_changed_receipt_fields_and_boolean_resource_values (86) | P | L,M,W |
| test_rejects_missing_or_multiple_matching_artifacts_and_nonzero_build (97) | P | L,M,W |
| test_rejects_wrong_manifest_source_target_or_artifact_location (108) | P | L,M,W |
| test_rejects_observed_invocation_drift_and_source_changes (120) | P | L,M,W |
| test_rejects_independent_failed_exit_despite_successful_cargo_json (130) | P | L,M,W |
| test_rejects_independent_post_build_source_drift_despite_receipt_claim (136) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_run.py::ComparisonAdmissionTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_invalid_deadline_is_rejected_before_receipt_validation (19) | P | L,M,W |
| test_overbudget_deadline_is_rejected_before_receipt_validation (26) | P | L,M,W |
| test_expired_deadline_is_rejected_before_receipt_validation (34) | P | L,M,W |
| test_noncallable_checkpoint_is_rejected_before_filesystem_and_receipts (41) | P | L,M,W |

### scripts/testing/test_workspace_content_oracle_wire.py::WorkspaceWireTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_valid_unicode_byte_range_and_preserves_order_duplicates (19) | P | L,M,W |
| test_valid_consumer_statuses (31) | P | L,M,W |
| test_rejects_structural_json_errors (38) | P | L,M,W |
| test_rejects_field_and_value_contract_violations (49) | P | L,M,W |
| test_rejects_unreadable_and_role_status_violations (68) | P | L,M,W |
| test_rejects_unsafe_or_unlisted_paths_and_limits (81) | P | L,M,W |
| test_rejects_each_non_integer_offset_and_unpaired_surrogate (95) | P | L,M,W |
| test_accepts_native_usize_max_instead_of_confusing_it_with_isize_max (108) | P | L,M,W |

### scripts/testing/test_registry_checksum_contract.py::RegistryChecksumContract

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_missing_files_key_rejected_with_intact_package (14) | P | L,M,W |

固定SDKの `test_checksum_malformed_extra_or_missing_key_rejected` は `files` だけが残る
`package` 欠落を含む。対になる `files` 欠落は独立した実ファイルで検査し、正常な同一原本で前後を挟む。

### scripts/testing/test_runner_platform_collection_readiness.py::CollectionReadinessTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_fragmented_frame_reassembles_with_original_deadline (18) | P | L,M,W |
| test_eof_without_frame_is_failure_after_real_reap (31) | P | L,M,W |
| test_partial_frame_eof_is_failure_after_real_reap (34) | P | L,M,W |
| test_wrong_nonce_is_failure_after_real_reap (37) | P | L,M,W |
| test_wrong_pid_is_failure_after_real_reap (40) | P | L,M,W |
| test_oversize_frame_is_failure_after_real_reap (43) | P | L,M,W |
| test_silent_peer_exhausts_single_total_readiness_budget (46) | P | L,M,W |
| test_valid_frame_is_rejected_when_acceptance_crosses_deadline (52) | P | L,M,W |
| test_stalled_sender_timeout_kills_and_reaps_actual_child (92) | P | L,M,W |
| test_expected_exception_mismatch_still_records_all_owned_resources (107) | P | L,M,W |
| test_callback_socket_error_preserves_unexpected_primary (116) | P | L,M,W |
| test_readiness_failure_keeps_exact_primary_evidence_notes (126) | P | L,M,W |

実プロセスの deadline、キャンセル、stream overflow、例外 notes と
profiler 転送・割込み時の所有権の6検査は
`test_runner_platform_collection_process.py` にある。既存の自己検査用
`own_modules` 契約に従い、文書表へ重複登録せず、policy の全件 P 分類を
inventory 検査で直接照合する。

### scripts/testing/test_runner_platform_normal_summary.py::OldSuiteSummaryTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_same_high_run_count_does_not_hide_failures (9) | P | L,M,W |
| test_error_is_unsuccessful (31) | P | L,M,W |
| test_unexpected_success_is_unsuccessful (40) | P | L,M,W |
| test_empty_and_non_failing_outcomes_are_successful (49) | P | L,M,W |

normal unit は旧スイートの直後に `normal-unit-old-suite-result` を出す。
`tests_run` は実行件数であり、成功の根拠ではない。`success` は当該
unittest result の判定を使う。全体の成功にはコマンドの正常終了も必要で、
後続の別スイートの `OK` で失敗を上書きしない。

### scripts/testing/test_runner_platform_collection_ownership.py::CollectionOwnershipHelperTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_shared_collect_guard_keeps_workspace_after_explicit_cleanups_helper_unit (131) | P | L,M,W |
| test_observed_guard_keeps_incomplete_error_and_workspace_helper_unit (142) | P | L,M,W |
| test_complete_typed_failure_does_not_retain_workspace_helper_unit (154) | P | L,M,W |
| test_parent_record_preserves_direct_import_and_runtime_annotations_helper_unit (21) | P | L,M,W |
| test_profile_arm_acquisition_cancellation_reclaims_only_owned_id_helper_unit (41) | P | L,M,W |
| test_restore_entry_callback_failure_preserves_primary_and_closes_listener_helper_unit (81) | P | L,M,W |

この3件の追加は純粋なhelper unit（P/LMW）のsource-byte review登録だけであり、実プロセスの
collection/runtime成功、native実行、または公開合格を意味しない。限定real collectionは24件中1件が
失敗し、正式full normalの1532件中8件の失敗は未解決である。source-byte registrationとruntime
acceptanceは別のAND条件であり、期限、分母、skip、required OS、既存subtest義務は変更しない。


#### 2026-10-22 event / resolver 追加登録

未変更build_inventoryの現行rowsだけからevent75・resolver34の109 IDを追加した。旧213 policy entryと旧表は保持し、全322 IDのdomainを検証する。Harvey提案のhashは使わない。これは登録・限定unit検証であり、native execution gateの成功ではない。

新109 IDは全てP（L,M,W）。codecはOS非依存のbytes/JSON入力、resolverはAST/実tempFS入力、auditは実tempFS collectionと構造eventの検査で、外側testにOS guardはない。EventJoinのmain=Trueはhost_osでmain-only対象を分け、他OSではforeign割当を検査する。fixture内のDarwin guardやplatform moduleへのimport言及を外側testのMac限定条件にしない。

### scripts/testing/test_runner_platform_event_audit.py::EventAuditTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_audit_events_and_violations_are_deeply_immutable (25) | P | L,M,W |
| test_freezing_rejects_unrepresentable_mutable_values (72) | P | L,M,W |
| test_malformed_input_and_join_failures_carry_raw_sha (54) | P | L,M,W |
| test_passive_modules_have_no_launch_or_test_runner_import (76) | P | L,M,W |
| test_public_apis_have_exact_five_arguments (66) | P | L,M,W |
| test_real_childless_collection_and_structural_events_return_none_only (13) | P | L,M,W |
| test_rejection_retains_entire_audit_and_sha (44) | P | L,M,W |

### scripts/testing/test_runner_platform_event_audit_join.py::EventJoinTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_candidate_hash_alias_method_and_skip_are_rejoined (50) | P | L,M,W |
| test_child_domain_duplicate_script_and_stream_digest_are_rejected (67) | P | L,M,W |
| test_collection_cannot_be_relabelled_as_execution_receipt (103) | P | L,M,W |
| test_current_policy_and_plan_are_recomputed_not_self_reported (30) | P | L,M,W |
| test_every_envelope_digest_os_and_python_are_bound (79) | P | L,M,W |
| test_missing_and_duplicate_collected_ids_are_rejected (23) | P | L,M,W |
| test_real_main_child_alias_is_required_only_on_native_os (92) | P | L,M,W |
| test_required_id_same_count_replacement_is_rejected (18) | P | L,M,W |
| test_source_drift_and_foreign_assignment_deletion_are_rejected (40) | P | L,M,W |
| test_unknown_and_duplicate_candidates_are_rejected (58) | P | L,M,W |

### scripts/testing/test_runner_platform_event_audit_lifecycle.py::EventLifecycleTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_all_parent_non_success_outcomes_conflict_with_pass (84) | P | L,M,W |
| test_cancellation_and_timeout_do_not_synthesize_stop (57) | P | L,M,W |
| test_class_module_runner_errors_preserve_missing_tests (66) | P | L,M,W |
| test_collected_foreign_id_is_never_a_native_skip_or_pass (111) | P | L,M,W |
| test_concurrent_different_native_sources_are_rejected (103) | P | L,M,W |
| test_duplicate_end_and_missing_end_are_semantic (49) | P | L,M,W |
| test_duplicate_start_stop_and_parent_pass_are_rejected (33) | P | L,M,W |
| test_harness_after_stop_and_unknown_skip_owner_remain_non_success (78) | P | L,M,W |
| test_multiple_identical_cleanup_errors_do_not_overwrite_failure (22) | P | L,M,W |
| test_outcomes_before_start_after_stop_and_end_are_not_discarded (40) | P | L,M,W |
| test_sequence_is_semantic_and_all_later_failures_are_preserved (11) | P | L,M,W |
| test_unknown_id_membership_is_semantic_not_malformed (95) | P | L,M,W |

### scripts/testing/test_runner_platform_event_audit_obligations.py::EventObligationTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_compound_bytes_and_float_never_gain_unproven_bindings (99) | P | L,M,W |
| test_duplicate_typed_case_is_not_collapsed_even_with_failure (43) | P | L,M,W |
| test_explicit_description_remains_binding_pending (90) | P | L,M,W |
| test_failed_subtest_without_parent_outcome_is_valid_failure_diagnostic (71) | P | L,M,W |
| test_identical_parameters_at_distinct_callsites_are_separate_obligations (52) | P | L,M,W |
| test_missing_case_is_a_violation_not_a_smaller_required_set (26) | P | L,M,W |
| test_none_is_not_its_display_string (37) | P | L,M,W |
| test_scalar_none_bool_integer_string_bind_exactly (20) | P | L,M,W |
| test_subtest_error_and_skip_never_admit_parent_pass (82) | P | L,M,W |
| test_subtest_when_no_obligation_exists_is_rejected (110) | P | L,M,W |
| test_true_and_integer_one_are_not_interchangeable (31) | P | L,M,W |
| test_unknown_callsite_and_wrong_context_are_retained_and_rejected (60) | P | L,M,W |

### scripts/testing/test_runner_platform_event_codec.py::EventCodecTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_duplicate_keys_rejected_with_raw_digest (43) | P | L,M,W |
| test_exact_sequence_type_and_closed_shape (54) | P | L,M,W |
| test_float_overflow_is_inventory_error_with_digest (101) | P | L,M,W |
| test_invalid_utf8_and_nonfinite_overflow_rejected (49) | P | L,M,W |
| test_sequence_semantics_are_left_to_audit (60) | P | L,M,W |
| test_source_id_is_syntax_checked_without_inventory_membership (69) | P | L,M,W |
| test_structural_envelope_is_returned_unmodified (37) | P | L,M,W |
| test_typed_int_digit_limit_excludes_sign (88) | P | L,M,W |
| test_typed_values_require_canonical_exact_types (77) | P | L,M,W |

### scripts/testing/test_runner_platform_event_codec_bounds.py::EventCodecBoundsTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_bytes_and_float_strings_obey_value_bound (95) | P | L,M,W |
| test_bytes_subclass_digest_does_not_invoke_callbacks (25) | P | L,M,W |
| test_callsite_and_owner_exact_text_limit (128) | P | L,M,W |
| test_decoded_node_limit_exact_and_overflow (66) | P | L,M,W |
| test_event_count_exact_limit_and_overflow (83) | P | L,M,W |
| test_identifier_text_bounds_and_nonempty_contract (104) | P | L,M,W |
| test_invalid_input_does_not_invoke_buffer_protocol (13) | P | L,M,W |
| test_json_depth_exact_limit_and_overflow (57) | P | L,M,W |
| test_node_count_includes_containers_keys_and_values (62) | P | L,M,W |
| test_object_key_limit_exact_and_overflow (78) | P | L,M,W |
| test_raw_bytes_type_and_exact_size_boundary (43) | P | L,M,W |
| test_required_callsite_owner_exception_type_are_nonempty (119) | P | L,M,W |
| test_typed_depth_root_is_one (90) | P | L,M,W |

### scripts/testing/test_runner_platform_event_codec_integer_bounds.py::EventCodecIntegerBoundsTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_257_and_4301_digit_signed_tokens_rejected_before_conversion (39) | P | L,M,W |
| test_negative_256_digit_token_reaches_nonnegative_sequence_check (31) | P | L,M,W |
| test_positive_256_digit_sequence_preserves_exact_type_and_order (22) | P | L,M,W |
| test_schema_version_tokens_share_bound_but_typed_int_strings_do_not (49) | P | L,M,W |
| test_wire_bound_is_below_interpreter_minimum_without_setting_changes (62) | P | L,M,W |

### scripts/testing/test_runner_platform_event_codec_values.py::EventCodecValueTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_callsite_and_owner_exact_text_limit (69) | P | L,M,W |
| test_duplicate_typed_dict_keys_and_all_event_enums (96) | P | L,M,W |
| test_empty_strings_and_typed_tags (76) | P | L,M,W |
| test_identifier_parameter_and_value_text_exact_bounds (30) | P | L,M,W |
| test_param_count_and_typed_item_bounds (13) | P | L,M,W |
| test_required_callsite_owner_exception_type_are_nonempty (60) | P | L,M,W |
| test_unhashable_enum_inputs_are_digest_bearing_inventory_errors (50) | P | L,M,W |

### scripts/testing/test_runner_platform_import_resolution.py::ImportResolutionTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_builtin_assignment_and_function_shadows (121) | P | L,M,W |
| test_builtin_import_shadow_is_resolved (117) | P | L,M,W |
| test_builtin_local_class_shadow_is_resolved (113) | P | L,M,W |
| test_current_event_class_declarations_without_importing_them (181) | P | L,M,W |
| test_cycles_fail_closed (86) | P | L,M,W |
| test_decorated_runnable_mro_rejected_before_launch (158) | P | L,M,W |
| test_dynamic_decorator_and_metaclass (163) | P | L,M,W |
| test_function_local_name_does_not_shadow_builtin (127) | P | L,M,W |
| test_helper_duplicate_class_symbol (137) | P | L,M,W |
| test_imported_zero_method_testcase (90) | P | L,M,W |
| test_inherited_test_requires_mapping (99) | P | L,M,W |
| test_known_imported_builtin_shadow_keeps_mro_checks (131) | P | L,M,W |
| test_local_helper_duplicate_class_symbol (142) | P | L,M,W |
| test_missing_module_and_missing_symbol (80) | P | L,M,W |
| test_module_package_precedence (54) | P | L,M,W |
| test_nested_bytes_is_passive (109) | P | L,M,W |
| test_nonrunnable_dataclass_is_passive (41) | P | L,M,W |
| test_package_constructor_wins_over_plain_module (71) | P | L,M,W |
| test_package_init_symbol (16) | P | L,M,W |
| test_package_testcase_wins_over_plain_module (60) | P | L,M,W |
| test_plain_dataclass_both_forms (35) | P | L,M,W |
| test_preparsed_trees_are_the_only_resolution_input (172) | P | L,M,W |
| test_relative_chain_and_explicit_import_alias (13) | P | L,M,W |
| test_relative_import_in_package_init (26) | P | L,M,W |
| test_relative_imported_zero_method_testcase (94) | P | L,M,W |
| test_relative_known_exception (31) | P | L,M,W |
| test_relative_mro_constructor_and_magic (152) | P | L,M,W |
| test_root_escape_and_empty_package (47) | P | L,M,W |
| test_two_level_relative_import (21) | P | L,M,W |
| test_unknown_base_without_methods (76) | P | L,M,W |
| test_unknown_nested_class_is_not_plain_fallback (168) | P | L,M,W |
| test_unknown_package_base_never_falls_back_to_module (66) | P | L,M,W |
| test_unshadowed_bytes_is_not_testcase (103) | P | L,M,W |
| test_unsupported_reexport_assignment_and_attribute (146) | P | L,M,W |

#### 追加subTestの証明限界

literalなcases/context_hash/callsiteは現行AST rowをそのまま保持した。静的に解けない6 callsiteは下記のsource branchをexplicitとして記載する。explicit記述はruntime parameterとの一致証明ではなく、obligation_binding_pendingのままである。literalでもcompound/floatを含む4 callsiteは現scalar binderでは認証できない。計10 callsiteを成功済み・fulfilledへ変換せず、schemaやbinderを拡張しない。

- `scripts/testing/test_runner_platform_event_codec.py::EventCodecTests.test_exact_sequence_type_and_closed_shape` / `0:self.subTest(event=event)` / literal / binding pending.
- `scripts/testing/test_runner_platform_event_codec.py::EventCodecTests.test_invalid_utf8_and_nonfinite_overflow_rejected` / `0:self.subTest(raw=raw[:12])` / explicit / binding pending.

  - BINDING_PENDING: raw[:12] from invalid UTF-8 b'\xff'
  - BINDING_PENDING: raw[:12] from encode(envelope())[:-1] plus nonfinite extra 1e999
- `scripts/testing/test_runner_platform_event_codec.py::EventCodecTests.test_sequence_semantics_are_left_to_audit` / `0:self.subTest(seq=seq)` / literal / binding pending.
- `scripts/testing/test_runner_platform_event_codec.py::EventCodecTests.test_typed_values_require_canonical_exact_types` / `0:self.subTest(bad=bad)` / literal / binding pending.
- `scripts/testing/test_runner_platform_event_codec_bounds.py::EventCodecBoundsTests.test_bytes_and_float_strings_obey_value_bound` / `0:self.subTest(kind=next(iter(params.values()))['type'])` / explicit / binding pending.

  - BINDING_PENDING: kind from over_bytes; blob hex length exceeds TEXT_BYTES
  - BINDING_PENDING: kind from over_float; nan text plus TEXT_BYTES spaces
- `scripts/testing/test_runner_platform_event_codec_bounds.py::EventCodecBoundsTests.test_identifier_text_bounds_and_nonempty_contract` / `0:self.subTest(field=value['python'][:4])` / explicit / binding pending.

  - BINDING_PENDING: field from python empty string
  - BINDING_PENDING: field from python string p repeated 4097 times
- `scripts/testing/test_runner_platform_event_codec_bounds.py::EventCodecBoundsTests.test_required_callsite_owner_exception_type_are_nonempty` / `0:self.subTest(kind=event['kind'])` / explicit / binding pending.

  - BINDING_PENDING: kind=subtest; empty callsite branch bad
  - BINDING_PENDING: kind=harness; empty owner branch harness
  - BINDING_PENDING: kind=harness; empty exception_type branch empty_exception
- `scripts/testing/test_runner_platform_event_codec_values.py::EventCodecValueTests.test_empty_strings_and_typed_tags` / `0:self.subTest(typed=typed)` / literal / binding pending.
- `scripts/testing/test_runner_platform_event_codec_values.py::EventCodecValueTests.test_required_callsite_owner_exception_type_are_nonempty` / `0:self.subTest(kind=event['kind'])` / explicit / binding pending.

  - BINDING_PENDING: kind=subtest; empty callsite branch bad
  - BINDING_PENDING: kind=harness; empty owner branch harness
  - BINDING_PENDING: kind=harness; empty exception_type branch empty_exception
- `scripts/testing/test_runner_platform_event_codec_values.py::EventCodecValueTests.test_unhashable_enum_inputs_are_digest_bearing_inventory_errors` / `0:self.subTest(raw=raw[:80])` / explicit / binding pending.

  - BINDING_PENDING: raw[:80] of envelope with event kind=[]
  - BINDING_PENDING: raw[:80] of envelope with end reason=[]
  - BINDING_PENDING: raw[:80] of envelope with typed value type=[]

## 付録B. 主要入力のbytes指紋

| repo-relative path | SHA256 |
| --- | --- |
| scripts/testing/isolated-linux/owned_process.py | aea752d6da0227d6df76eac74f7f176a7d614bc0be3d2b026ac80ed2f0f9413d |
| scripts/testing/isolated-linux/owned_process_posix.py | 79800c329b7f01e020acab2da0514e69251a901eeeb7c6a47c275df832ff77a1 |
| scripts/testing/isolated-linux/owned_process_windows.py | 0d18625471ee2e1421e015f8a71874c0944ea926247e26040a2cc384b148a3f7 |
| scripts/testing/test_owned_process.py | 0d5b7be5d241625a325fa63cae2f951e51c7473342f15e3375ad753e8fd0c305 |
| scripts/testing/workspace_content_oracle_producer/platforms.py | 06485aa009493598ac4fbfd73014bf3a8173c5db72fc501f0743b79843f2e1cd |
| Justfile | 76013feb0882eef047412f827d3a994247f390d0898ba7b1ed83c84dc8c0ffb4 |
| .github/workflows/test-and-build.yml | 83f9c2855f423b9f18822de2dc0309d5106d8e25ec7d6bf76ce124a02b1a2066 |

本書の静的確認では、全156 methodの記載漏れ0、分類合計156、義務pair408、入力80件の再hash差分0を確認した。再hash指紋は付録Aと一致した。これはtest本体/CI/ownershipの実行検証ではない。
### scripts/testing/test_d2_native_acceptance.py::NativeContractTests

D2 synthetic parser/validator units。CI/native OS成功を証明しない。各methodはsubTestなし。

| method (cases) | class | required OS |
| --- | --- | --- |
| test_frame_positive (14) | P | LMW |
| test_frame_boolean_integer_distinction (17) | P | LMW |
| test_frame_missing_extra_duplicate (20) | P | LMW |
| test_frame_count_order (23) | P | LMW |
| test_frame_value_mismatch (26) | P | LMW |
| test_inventory_preserves_target_identity (29) | P | LMW |
| test_inventory_collision (36) | P | LMW |
| test_inventory_missing_summary (43) | P | LMW |
| test_native_pass (48) | P | LMW |
| test_zero_match (52) | P | LMW |
| test_ignored (57) | P | LMW |
| test_failed (61) | P | LMW |
| test_wrong_id (65) | P | LMW |
| test_duplicate_ok (69) | P | LMW |
| test_missing_summary (74) | P | LMW |
| test_duplicate_summary (79) | P | LMW |
| test_nonzero_exit (84) | P | LMW |
| test_base_join (89) | P | LMW |
| test_base_missing (96) | P | LMW |
| test_supplement_collision (106) | P | LMW |
| test_qualification (115) | P | LMW |
| test_qualification_rejections (118) | P | LMW |
| test_run_identity (121) | P | LMW |
| test_job_steps (130) | P | LMW |
| test_job_skipped_missing (133) | P | LMW |
| test_job_hosted (136) | P | LMW |
| test_job_run_source (139) | P | LMW |
| test_artifact_identity (142) | P | LMW |
| test_artifact_forgery (145) | P | LMW |
| test_feature_policy (148) | P | LMW |
| test_commands (163) | P | LMW |
| test_unit_output (176) | P | LMW |
| test_receipt_source_hash (185) | P | LMW |
| test_archive_forged_bytes_and_paths (188) | P | LMW |
| test_verification_without_native_markers (191) | P | LMW |
| test_verification_rejects_wrong_context (194) | P | LMW |

## D2 driver v2 pure contract units

以下はsynthetic unit分類。実Cargo/docs/native/GitHub成功を意味しない。production admissionは親の統合後に別途再承認する。

### scripts/testing/test_d2_native_vtwo_partition.py::SupplementTests

| method (cases) | class | required OS |
| --- | --- | --- |
| test_pretty_plan_and_realistic_footer (14) | P | LMW |
| test_footer_failures_and_actual_exit (21) | P | LMW |
| test_linux_windows_required_and_absent (30) | P | LMW |
| test_mac_all_thirteen (38) | P | LMW |
| test_missing_required_and_absence_contamination (44) | P | LMW |
| test_closed_literal_schema (58) | P | LMW |
| test_cross_target_environment_rejected (77) | P | LMW |
| test_cross_target_config_rejected (103) | P | LMW |
| test_fixed_warning_denial_preserves_native_compile_context (84) | P | LMW |
| test_warning_denial_does_not_admit_other_compilation_flags (92) | P | LMW |
| test_unknown_compile_os_rejected (109) | P | LMW |

### scripts/testing/test_d2_native_vtwo_provenance.py::ProvenanceTests

| method (cases) | class | required OS |
| --- | --- | --- |
| test_pr_merge_and_api_trigger_are_distinct (91) | P | LMW |
| test_public_event_modes (102) | P | LMW |
| test_wrong_merge_ref_and_github_sha (110) | P | LMW |
| test_unknown_event_and_unmerged_closed (122) | P | LMW |
| test_exact_record_fields_and_scalar_types (131) | P | LMW |
| test_exact_event_snapshot_fields (143) | P | LMW |
| test_duplicate_event_and_record_json (155) | P | LMW |
| test_dispatch_inputs_not_projected (160) | P | LMW |

### scripts/testing/test_d2_native_vtwo_log.py::LogProofTests

| method (cases) | class | required OS |
| --- | --- | --- |
| test_exact_log_record_and_initial_body_bom (16) | P | LMW |
| test_missing_duplicate_and_failed_log (24) | P | LMW |
| test_wrong_step_job_and_command_echo (32) | P | LMW |
| test_old_attempt_wrong_merge_and_source_record (39) | P | LMW |
| test_malformed_tab_timestamp_and_noncanonical_json (48) | P | LMW |
| test_official_full_host_repo_command (55) | P | LMW |
| test_two_identity_job_and_artifact_binding (62) | P | LMW |
| test_provenance_step_order_missing_and_skipped (74) | P | LMW |
| test_authenticated_fixed_workflow_and_script_hash (88) | P | LMW |

### scripts/testing/test_d2_native_vtwo_docs.py::DocsContractTests

| method (cases) | class | required OS |
| --- | --- | --- |
| test_merged_and_individual_sections_keep_both_ids (23) | P | LMW |
| test_split_inventory_rejects_malformed_sections (32) | P | LMW |
| test_split_execution_rejects_malformed_sections (47) | P | LMW |
| test_two_fingerprints_owner_and_raw_ids (57) | P | LMW |
| test_one_or_both_fences_deleted (64) | P | LMW |
| test_regular_doc_or_wrong_owner_not_replacement (73) | P | LMW |
| test_two_wrong_ids_or_missing_one_rejected (80) | P | LMW |
| test_ignored_or_failed_doc_raw_rejected (88) | P | LMW |
| test_native_does_not_claim_doc_execution (98) | P | LMW |
| test_other_doctests_are_preserved (105) | P | LMW |

### scripts/testing/test_d2_native_vtwo_schema.py::ReceiptSchemaTests

| test method (line) | class | required OS |
| --- | --- | --- |
| test_source_and_receipt_unknown_keys_rejected (19) | P | LMW |
| test_process_record_unknown_fields_and_bool_exit (28) | P | LMW |
| test_compile_and_doc_boolean_integer_distinction (59) | P | LMW |
| test_in_job_provenance_without_remote_log (68) | P | LMW |
| test_source_file_and_function_limits (78) | P | LMW |
| test_candidate_policy_and_unit_domains (92) | P | LMW |
| test_projection_child_updates_current_closure (106) | P | LMW |

## D2 B v3 availability correction

This candidate supersedes only the provenance/receipt version assertions above:
checkout-provenance.v2 with marker KLE_D2_CHECKOUT_PROVENANCE_V2= and
acceptance.v3. The mandatory current HEAD/GITHUB_SHA/run/attempt/source/event_ref
core is separate from closed PR details state full/empty. Explicit null merge is
retained, not synthesized. Empty details confer no release qualification.
The shared checkout-provenance-contract.md in the v3 sidecar is authoritative
for exact keys and unchanged C publication boundaries; actual admission is not
updated by this source candidate.

All 76 v2 IDs (including the original36) remain, with unchanged test bodies.
The additional AvailabilityTests suite has 15 P-class IDs, each required on
Linux/macOS/Windows. The exact method inventory is generated into
d2_native/extra-python-units.json and runner_platform/policy.json, without
removing any previous policy row. Loop-case counts in method order are:
predicate-source=1, empty-fork=1, empty-merged=1, empty-envelope=3,
null-merge=4, contradictory-merge=1, core-rejections=5, partial-rejections=6,
malformed-fields=6, bad-envelope=8, snapshot-union=4, other-events=4,
same-run-log=7, receipt-substitution=3, version/raw-binding=3.
These are pure synthetic/static checks, not observed GitHub publication behavior.

## D08 driver regression overlay (synthetic only)

Combined95-relative source overlay. The original91 test bodies/fixtures are unchanged.
The following fixed25 P-class methods are required on Linux/macOS/Windows, each without subTest.
They consume synthetic raw bytes through actual Bv3 parser/replay/build_receipt/receipt.validate; no Cargo/native/API proof.
Independent D08 literals require Linux3/Darwin3/Windows0, never inferred from output.
Missing IDs are individually removed with consistent raw counts; unknown/foreign/wrong-binary/duplicate/non-ok/filtered-ID/count/exit failures stay fail-closed.
base-tests and coverage cover all3 compile contexts, native/component-base Darwin only.
Producer and consumer each reject every missing required ID across those modes, including rehashed raw records.
The native filtered summary remains legal; filtering a required D08 ID is rejected by exact listed/pass equality.
Production admission, Rust/Linux real-FS positives, macOS negatives and formal CI/native qualification are not produced.

| method | class | required OS |
| --- | --- | --- |
| test_independent_literal_table | P | LMW |
| test_linux_list_and_pass | P | LMW |
| test_darwin_list_and_pass | P | LMW |
| test_windows_list_and_pass | P | LMW |
| test_each_required_id_missing_from_list | P | LMW |
| test_each_required_id_missing_from_pass | P | LMW |
| test_wrong_os_ids | P | LMW |
| test_wrong_binary | P | LMW |
| test_unknown_os | P | LMW |
| test_unknown_id | P | LMW |
| test_duplicate_list_id | P | LMW |
| test_duplicate_pass_id | P | LMW |
| test_non_ok_pass | P | LMW |
| test_filtered_required_id | P | LMW |
| test_list_footer_count | P | LMW |
| test_result_count | P | LMW |
| test_nonzero_process_exit | P | LMW |
| test_producer_consumer_base_tests_all_os | P | LMW |
| test_producer_consumer_coverage_all_os | P | LMW |
| test_producer_consumer_native_and_component_base | P | LMW |
| test_producer_rejects_missing_evidence | P | LMW |
| test_consumer_rejects_missing_with_rehashed_records | P | LMW |
| test_consumer_rejects_source_table_drift | P | LMW |
| test_consumer_rejects_missing_process_proof | P | LMW |
| test_closed_unit_ids_and_policy | P | LMW |

## Static test-body runner inventory additions

The following exact static bodies are synthetic replay/unit obligations required on Linux, macOS, and Windows. P/LMW follows the current inventory policy; it does not assert native execution or native-positive evidence on any OS, nor does synthetic replay imply a Linux-positive result. The closed list is intentionally explicit.

### scripts/testing/test_d2_native_vtwo_availability.py::AvailabilityTests

| test_c_release_predicate_source_is_not_relaxed (35) | P | LMW |
| test_documented_empty_fork_proves_checkout_not_details (55) | P | LMW |
| test_empty_merged_ref_does_not_invent_release_qualification (64) | P | LMW |
| test_empty_pr_object_and_closed_envelope (71) | P | LMW |
| test_null_merge_is_explicit_not_head_or_checkout_fallback (79) | P | LMW |
| test_present_wrong_merge_never_uses_head_or_merge_or (89) | P | LMW |
| test_empty_core_still_rejects_wrong_sha_repo_run_attempt_ref (96) | P | LMW |
| test_partial_pr_is_not_downgraded_to_empty (103) | P | LMW |
| test_present_malformed_fields_are_rejected (112) | P | LMW |
| test_empty_envelope_rejects_bad_or_contradictory_fields (120) | P | LMW |
| test_snapshot_union_is_closed_and_core_ref_bound (128) | P | LMW |
| test_other_events_cannot_use_empty_pr_schema (139) | P | LMW |
| test_empty_log_must_match_current_run_attempt_source_and_bytes (148) | P | LMW |
| test_full_and_empty_receipts_cannot_be_substituted (159) | P | LMW |
| test_schema_version_and_raw_payload_binding (175) | P | LMW |

### scripts/testing/test_d2_native_vtwo_d08.py::D08ReplayTests

| test_independent_literal_table (11) | P | LMW |
| test_linux_list_and_pass (14) | P | LMW |
| test_darwin_list_and_pass (17) | P | LMW |
| test_windows_list_and_pass (20) | P | LMW |
| test_each_required_id_missing_from_list (23) | P | LMW |
| test_each_required_id_missing_from_pass (26) | P | LMW |
| test_wrong_os_ids (29) | P | LMW |
| test_wrong_binary (32) | P | LMW |
| test_unknown_os (35) | P | LMW |
| test_unknown_id (38) | P | LMW |
| test_duplicate_list_id (41) | P | LMW |
| test_duplicate_pass_id (44) | P | LMW |
| test_non_ok_pass (47) | P | LMW |
| test_filtered_required_id (50) | P | LMW |
| test_list_footer_count (53) | P | LMW |
| test_result_count (56) | P | LMW |
| test_nonzero_process_exit (59) | P | LMW |
| test_producer_consumer_base_tests_all_os (62) | P | LMW |
| test_producer_consumer_coverage_all_os (66) | P | LMW |
| test_producer_consumer_native_and_component_base (70) | P | LMW |
| test_producer_rejects_missing_evidence (73) | P | LMW |
| test_consumer_rejects_missing_with_rehashed_records (76) | P | LMW |
| test_consumer_rejects_source_table_drift (79) | P | LMW |
| test_consumer_rejects_missing_process_proof (82) | P | LMW |
| test_closed_unit_ids_and_policy (85) | P | LMW |

## 2026-10-23 追加sourceの分類

以下は実ASTと現policyへ追加した検査の分類であり、三OS実行成功の宣言ではない。
既存分類行・required OS・subTest義務は維持する。

### scripts/testing/git_object_sdk/test_audit.py::FixedSdkAuditTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_baseline_old_kuc_not_used_for_new_kuc (184) | P | LMW |
| test_f1_arbitrary_migrated_record_field_rejected (96) | P | LMW |
| test_f1_before_sdk_checksum_must_match_historical_published_identity (28) | P | LMW |
| test_f1_dangling_edge_rejected (40) | P | LMW |
| test_f1_fabricated_id_rejected (31) | P | LMW |
| test_f1_generation_nonzero_exit_rejected (64) | P | LMW |
| test_f1_generation_other_frame_rejected (67) | P | LMW |
| test_f1_generation_unlocked_command_rejected (58) | P | LMW |
| test_f1_generation_wrong_metadata_hash_rejected (55) | P | LMW |
| test_f1_generation_wrong_target_rejected (61) | P | LMW |
| test_f1_lock_identity_omitted_from_metadata_rejected (22) | P | LMW |
| test_f1_metadata_identity_not_in_lock_rejected (25) | P | LMW |
| test_f1_normal_edge_absent_from_lock_rejected (49) | P | LMW |
| test_f1_normal_edge_disguised_as_dev_rejected (52) | P | LMW |
| test_f1_normal_sdk_alias_must_match_declaration (34) | P | LMW |
| test_f1_omitted_required_sdk_normal_edge_rejected (46) | P | LMW |
| test_f1_root_sdk_cannot_become_optional_in_metadata (37) | P | LMW |
| test_f1_sdk_lock_command_edge_hidden_from_metadata_rejected (43) | P | LMW |
| test_f2_backend_checksum_disable_feature_rejected (90) | P | LMW |
| test_f2_backend_required_allocator_features_are_preserved (93) | P | LMW |
| test_f2_empty_hash_default_feature_is_not_blanket_denied (87) | P | LMW |
| test_f2_other_path_resolved_sha256_with_sha2_edge_rejected (73) | P | LMW |
| test_f2_pack_generate_streaming_cache_rejected (79) | P | LMW |
| test_f2_root_sha1_but_resolved_sha256_rejected (70) | P | LMW |
| test_f2_signature_command_feature_rejected (84) | P | LMW |
| test_f2_sirocco_backend_union_rejected (76) | P | LMW |
| test_f5_duplicate_contract_and_registry_nested_keys_are_not_last_wins (147) | P | LMW |
| test_f5_duplicate_metadata_package_id_both_orders_rejected (99) | P | LMW |
| test_f5_duplicate_node_id_rejected (104) | P | LMW |
| test_f5_duplicate_receipt_key_same_or_conflicting_both_orders (109) | P | LMW |
| test_f5_duplicate_sparse_record_rejected (120) | P | LMW |
| test_f5_raw_duplicate_metadata_resolve_rejected (117) | P | LMW |
| test_f5_raw_duplicate_receipt_rejected_by_disk_entry (114) | P | LMW |
| test_f5_sparse_duplicate_json_key_rejected (123) | P | LMW |
| test_f6_full_msrv_boundary_forms_pass (136) | P | LMW |
| test_f6_metadata_malformed_and_patch_above_msrv_rejected (126) | P | LMW |
| test_f6_sparse_boundary_forms_use_the_same_three_component_parser (141) | P | LMW |
| test_f6_sparse_malformed_and_patch_above_msrv_rejected (131) | P | LMW |
| test_f6_sparse_unknown_msrv_is_pending_not_malformed (155) | P | LMW |
| test_f6_unknown_msrv_remains_pending (152) | P | LMW |
| test_f7_contract_cannot_be_selected_from_cli (158) | P | LMW |
| test_f8_absolute_or_parent_report_rejected (173) | P | LMW |
| test_f8_existing_report_not_overwritten (164) | P | LMW |
| test_f8_frame_symlink_rejected (178) | P | LMW |
| test_f8_hardlink_report_preserves_target (170) | P | LMW |
| test_f8_input_changed_before_finalize_is_not_pass (181) | P | LMW |
| test_f8_report_input_collision_preserves_input (161) | P | LMW |
| test_f8_symlink_report_preserves_target (167) | P | LMW |
| test_fixed_saved_input_control_passes_without_running_sdk (19) | P | LMW |
| test_protected_kuc_checksum_change_rejected (187) | P | LMW |
| test_source17_changed_even_if_resealed_is_rejected (190) | P | LMW |
| test_unsealed_baseline_rejected (193) | P | LMW |
### scripts/testing/git_object_sdk/test_package_identity.py::MetadataPackageIdentityTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_actual_cargo_git_version_only_and_explicit_ids_are_valid (14) | P | LMW |
| test_actual_cargo_path_version_only_and_explicit_ids_are_valid (20) | P | LMW |
| test_elided_git_name_cannot_disagree_with_source_path (28) | P | LMW |
| test_git_revision_query_cannot_be_replaced_in_package_id (34) | P | LMW |

### scripts/testing/test_d2_native_acceptance.py::NativeContractTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_run_profile_rejections (124) | P | LMW |
| test_workflow_id_path_binding (127) | P | LMW |

### scripts/testing/test_d2_native_vtwo_app.py::NativeAppTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_boolean_round_count (105) | P | LMW |
| test_changed_binding (126) | P | LMW |
| test_changed_root (123) | P | LMW |
| test_closed_grant_identity (50) | P | LMW |
| test_consumed_false (129) | P | LMW |
| test_consumer_gap (135) | P | LMW |
| test_duplicate_key (76) | P | LMW |
| test_extra_field (67) | P | LMW |
| test_false_checks (141) | P | LMW |
| test_full_selection (114) | P | LMW |
| test_missing_field (70) | P | LMW |
| test_missing_round (108) | P | LMW |
| test_native_child_mode_and_session_identity (27) | P | LMW |
| test_nested_types_and_summary (144) | P | LMW |
| test_nonfinite (81) | P | LMW |
| test_oversize (86) | P | LMW |
| test_partial_selection (117) | P | LMW |
| test_positive_child (23) | P | LMW |
| test_positive_grant (42) | P | LMW |
| test_round_order (111) | P | LMW |
| test_sink_regression (138) | P | LMW |
| test_stale_sha (93) | P | LMW |
| test_stale_token (102) | P | LMW |
| test_summary_claimed_and_rendered_are_final_ticket_plus_one (153) | P | LMW |
| test_ticket_order (120) | P | LMW |
| test_unknown_schema (64) | P | LMW |
| test_wrong_attempt (99) | P | LMW |
| test_wrong_id (90) | P | LMW |
| test_wrong_run (96) | P | LMW |
| test_zero_events (132) | P | LMW |

### scripts/testing/test_d2_native_vtwo_cases.py::NativeCaseContractTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_filtered_count_matches_complete_target_inventory (16) | P | LMW |
| test_hyphen_cargo_target_is_not_underscore_alias (29) | P | LMW |

### scripts/testing/test_d2_native_vtwo_proof.py::NativeProofTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_artifact_both_children_exact_bytes (70) | P | LMW |
| test_both_cases_in_actual_step_marker (28) | P | LMW |
| test_changed_child_or_raw_in_marker (49) | P | LMW |
| test_fixed_source_proof_paths (122) | P | LMW |
| test_log_exit_and_noncanonical_json (62) | P | LMW |
| test_native_command_must_be_canonical_run_block (111) | P | LMW |
| test_new_exact_inventory_nonempty (130) | P | LMW |
| test_stale_log_identity (40) | P | LMW |
| test_workflow_and_golden (82) | P | LMW |
| test_wrong_step_job_missing_duplicate_marker (33) | P | LMW |

### scripts/testing/test_d2_native_vtwo_protocol.py::NativeProtocolTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_both_exact_commands (37) | P | LMW |
| test_both_skips_preserve_all_scopes (127) | P | LMW |
| test_child_shape_and_legacy_top (136) | P | LMW |
| test_default_feature_stays_forbidden (187) | P | LMW |
| test_exact_zero_ignored_or_other (99) | P | LMW |
| test_metadata_package_kind_source_and_collision (48) | P | LMW |
| test_metadata_required_in_replay (62) | P | LMW |
| test_missing_or_extra_partition (79) | P | LMW |
| test_native_case_missing_process (111) | P | LMW |
| test_native_not_ordinary (121) | P | LMW |
| test_no_native_in_other_modes (175) | P | LMW |
| test_old_schema_has_no_success_fallback (167) | P | LMW |
| test_ordinary_pair_partition (70) | P | LMW |
| test_same_basename_target_collision (87) | P | LMW |
| test_stale_child_and_digest (156) | P | LMW |
| test_two_case_roundtrip (29) | P | LMW |
| test_wrong_parent_run_attempt_sha (162) | P | LMW |
| test_zero_unit_or_partial_inventory_rejected (195) | P | LMW |

### scripts/testing/test_d2_native_vtwo_provenance.py::ProvenanceTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_official_reusable_workflow_api_shape (22) | P | LMW |
| test_qualified_reusable_path_rejections (68) | P | LMW |
| test_release_profile_accepts_native_and_source_closure (51) | P | LMW |
| test_reusable_source_hash_binding (60) | P | LMW |

### scripts/testing/test_f4_mandatory_discovery.py::MandatoryDiscoveryTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_policy_must_keep_every_sdk_id_and_obligation (43) | P | LMW |
| test_unittest_discover_finds_each_sdk_test_once_and_unskipped (30) | P | LMW |

### scripts/testing/test_runner_platform_native_reporter.py::NativeReporterTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_actual_success_deep_immutable_and_source_identity (11) | P | LMW |
| test_body_failure_teardown_and_lifo_duplicate_cleanup (29) | P | LMW |
| test_setup_error_does_not_run_body_or_teardown (42) | P | LMW |
| test_nested_same_line_nonascii_typed_order (51) | P | LMW |
| test_unused_helper_is_not_a_missing_callback (68) | P | LMW |
| test_nested_failure_does_not_synthesize_parent_outcome (76) | P | LMW |
| test_subtest_skip_and_outer_absence (84) | P | LMW |
| test_expected_failure_subtest_has_no_invented_notification (93) | P | LMW |
| test_unexpected_success_is_not_pass (101) | P | LMW |
| test_regular_skip_is_not_subtest_or_pass (107) | P | LMW |

### scripts/testing/test_runner_platform_native_reporter_owners.py::NativeReporterTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_class_setup_error_has_no_fake_start (8) | P | LMW |
| test_module_setup_error_has_module_owner (16) | P | LMW |
| test_class_setup_skip_is_harness_only (23) | P | LMW |
| test_module_setup_skip_is_harness_only (29) | P | LMW |
| test_same_named_classes_old_module_and_final_cleanup_owner (35) | P | LMW |
| test_module_cleanup_runs_all_but_notifies_first_only (48) | P | LMW |
| test_keyboard_interrupt_keeps_real_stop_without_finished (57) | P | LMW |
| test_existing_profile_rejected_without_replacement (64) | P | LMW |
| test_profile_removed_mid_body_stays_incomplete_after_restore (75) | P | LMW |
| test_class_setup_failure_still_records_lifo_class_cleanup (83) | P | LMW |
| test_forged_holder_callback_is_not_given_a_runner_owner (92) | P | LMW |

### scripts/testing/test_runner_platform_native_reporter_limits.py::NativeReporterTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_unknown_value_does_not_call_repr_str_iter_or_bytes (9) | P | LMW |
| test_cycle_rejected_shared_values_accepted (16) | P | LMW |
| test_param_mutation_at_callback_is_rejected (20) | P | LMW |
| test_detail_unsupported_exception_does_not_call_str (24) | P | LMW |
| test_detail_exact_and_one_over_text_boundary (32) | P | LMW |
| test_event_prefix_budget_does_not_finish_from_counts (40) | P | LMW |
| test_helper_and_pending_context_bounds (47) | P | LMW |
| test_constructor_bound (55) | P | LMW |
| test_diagnostic_overflow_is_explicit (60) | P | LMW |
| test_bytes_hex_exact_and_one_over (66) | P | LMW |
| test_typed_depth_and_items_bounds (73) | P | LMW |
| test_integer_snapshot_uses_no_safety_limit_override (79) | P | LMW |
| test_utf8_exact_and_one_over_before_encoding (86) | P | LMW |
| test_json_bytes_nodes_and_depth_budgets_preserve_prefix (93) | P | LMW |
| test_owner_frame_bound_rejects_without_runner_fallback (100) | P | LMW |
| test_byte_and_node_budget_exact_then_one_under (106) | P | LMW |
| test_params_key_count_and_typed_items_exact_then_one_over (114) | P | LMW |
| test_json_integer_limit_is_applied_to_real_event_sequence (121) | P | LMW |

### scripts/testing/test_runner_platform_native_reporter_binding.py::NativeReporterTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_unknown_alias_and_different_case_instance_rejected (13) | P | LMW |
| test_duplicate_leaf_missing_extra_binding_rejected_before_body (25) | P | LMW |
| test_foreign_and_plan_tampering_rejected (34) | P | LMW |
| test_unknown_suite_override_rejected (43) | P | LMW |
| test_run_override_rejected_before_body (47) | P | LMW |
| test_method_code_mutation_rejected (53) | P | LMW |
| test_source_hash_mutation_rejected_before_body (65) | P | LMW |
| test_subset_keeps_full_plan_and_returns_unobserved_native (72) | P | LMW |
| test_limits_cannot_relax_existing_bounds (81) | P | LMW |
| test_dynamic_method_descriptor_is_rejected_before_suite (87) | P | LMW |
| test_cross_source_mutation_at_start_does_not_run_new_body (100) | P | LMW |
| test_body_source_change_is_retained_as_non_success (113) | P | LMW |
| test_dynamic_setup_descriptor_and_case_iterator_refused (121) | P | LMW |
| test_plan_bool_integer_equality_is_not_canonical_equality (130) | P | LMW |
| test_actual_foreign_policy_source_cannot_enter_current_unit (139) | P | LMW |
| test_equal_but_not_identical_owner_handler_code_is_rejected (149) | P | LMW |

### scripts/testing/test_runner_platform_native_reporter_delivery.py::NativeReporterTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_real_audit_refusal_of_profile_restore_is_not_hidden (9) | P | LMW |
| test_real_super_callback_exception_preserves_incomplete_counts (29) | P | LMW |
| test_nested_observer_refuses_without_replacing_outer_profile (39) | P | LMW |
| test_actual_helper_from_another_method_is_not_guessed (50) | P | LMW |
| test_missing_exact_offset_map_rejects_actual_callback (57) | P | LMW |
| test_ambiguous_ast_span_rejects_actual_callback (62) | P | LMW |
| test_duplicate_real_callback_rejected_without_second_event (66) | P | LMW |
| test_unknown_chainmap_subclass_callback_is_rejected_no_items_hook (71) | P | LMW |
| test_ordered_dict_payload_and_none_snapshot (79) | P | LMW |
| test_unrelated_contextmanager_is_not_a_subtest_helper (88) | P | LMW |
| test_exact_event_limit_allows_finish_only_with_space_for_end (95) | P | LMW |
| test_actual_duration_avoids_test_display_hook (102) | P | LMW |
| test_source_manifest_addition_is_not_missed_by_postflight (108) | P | LMW |

### scripts/testing/test_runner_platform_native_reporter_audit.py::NativeReporterTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_main_only_alias_preserves_definition_owner_and_exact_runtime (10) | P | LMW |
| test_existing_collection_gate_still_rejects_declared_expected_failure (23) | P | LMW |
| test_complete_actual_events_remain_audit_inputs_not_receipts (35) | P | LMW |
| test_event_bytes_cost_matches_canonical_codec_encoding (44) | P | LMW |
| test_input_policy_mutation_is_not_rehashed_as_original_input (49) | P | LMW |

### scripts/testing/test_runner_platform_native_reporter_v2.py::NativeReporterV2Tests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_exact_exception_allowlist_never_invokes_metaclass_equality (127) | P | LMW |
| test_postflight_cycle_nan_and_unit_refreeze_keep_observation (140) | P | LMW |
| test_same_line_nested_lambda_cannot_replace_direct_method (45) | P | LMW |
| test_suite_instance_dispatch_refuses_bodyless_success (27) | P | LMW |
| test_super_retention_overflow_keeps_real_counts_once_and_prefix (62) | P | LMW |

### scripts/testing/test_runner_platform_native_reporter_v3.py::NativeReporterV3Tests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_all_six_result_buffer_replacements_refuse_finished (25) | P | LMW |
| test_snapshot_and_json_cost_unknown_metaclass_never_call_hooks (48) | P | LMW |
| test_stdlib_postflight_exception_keeps_prefix_counts_and_profile (73) | P | LMW |

## SDK dual graph追加検査

以下は本体へ追加した118定義の義務表である。実SDKや三OS成功の宣言ではない。
旧643 policy値と旧56 SDK定義の条件は保持する。

### scripts/testing/git_object_sdk/test_dual_graph.py::DualGraphTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_dg_different_frame_receipts_cannot_be_joined (169) | P | LMW |
| test_dg_different_run_receipts_cannot_be_joined (165) | P | LMW |
| test_dg_duplicate_target_edge_rejected (99) | P | LMW |
| test_dg_each_supported_target_has_a_bound_saved_input_fixture (196) | P | LMW |
| test_dg_extra_generation_field_rejected_not_ignored (146) | P | LMW |
| test_dg_frozen_controller_replacement_rejected (181) | P | LMW |
| test_dg_full_after_lock_hash_mismatch_rejected (177) | P | LMW |
| test_dg_full_all_features_does_not_replace_target_feature_policy (74) | P | LMW |
| test_dg_full_command_cannot_be_target_filtered (121) | P | LMW |
| test_dg_full_freeze_hash_mismatch_rejected (150) | P | LMW |
| test_dg_full_hash_mismatch_rejected (142) | P | LMW |
| test_dg_full_missing_edge_not_excused_by_target (56) | P | LMW |
| test_dg_full_missing_lock_identity_is_not_subset_acceptance (25) | P | LMW |
| test_dg_full_missing_resolve_node_rejected (37) | P | LMW |
| test_dg_full_non_sdk_lock_edge_cannot_be_hidden (61) | P | LMW |
| test_dg_full_nonzero_exit_rejected (134) | P | LMW |
| test_dg_full_only_node_feature_shape_not_hidden_by_target_filter (41) | P | LMW |
| test_dg_full_requires_all_features_and_no_invented_all_targets_option (125) | P | LMW |
| test_dg_full_source17_hash_mismatch_rejected (173) | P | LMW |
| test_dg_full_workspace_root_mismatch_rejected (189) | P | LMW |
| test_dg_missing_full_receipt_record_rejected (117) | P | LMW |
| test_dg_missing_full_saved_metadata_fails_closed (107) | P | LMW |
| test_dg_missing_target_saved_metadata_fails_closed (112) | P | LMW |
| test_dg_parent_selected_target_must_equal_both_receipts (185) | P | LMW |
| test_dg_success_schema_requires_both_roles_and_matches_runtime_field_set (158) | P | LMW |
| test_dg_target_additional_identity_rejected_even_after_hash_reseal (33) | P | LMW |
| test_dg_target_boolean_exit_not_zero (138) | P | LMW |
| test_dg_target_can_omit_unselected_lock_identity_only_with_complete_full_graph (21) | P | LMW |
| test_dg_target_command_cannot_be_full_command (130) | P | LMW |
| test_dg_target_feature_absent_from_full_is_rejected (79) | P | LMW |
| test_dg_target_hash_mismatch_rejected (161) | P | LMW |
| test_dg_target_missing_mandatory_sdk_edge_not_excused_by_full (51) | P | LMW |
| test_dg_target_missing_resolve_node_rejected (47) | P | LMW |
| test_dg_target_missing_sdk_identity_rejected_with_complete_full (29) | P | LMW |
| test_dg_target_package_source_declarations_must_match_full (95) | P | LMW |
| test_dg_target_sdk_feature_union_cannot_be_hidden_in_full (68) | P | LMW |
| test_dg_target_selection_hash_mismatch_rejected (154) | P | LMW |
| test_dg_three_os_targets_remain_fixed (193) | P | LMW |
| test_dg_unknown_target_msrv_remains_pending (84) | P | LMW |

### scripts/testing/git_object_sdk/test_feature_rules.py::FeatureRuleTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_v2_default_features_false_does_not_force_child_default (45) | P | LMW |
| test_v2_dep_activation_requires_optional_edge (32) | P | LMW |
| test_v2_inactive_declaration_does_not_force_features (50) | P | LMW |
| test_v2_renamed_optional_dependency_forwards_feature (37) | P | LMW |
| test_v2_strong_forward_requires_optional_edge (27) | P | LMW |
| test_v2_unknown_feature_rule_is_rejected (54) | P | LMW |
| test_v2_unknown_local_feature_not_hidden_in_enabled_union (59) | P | LMW |
| test_v2_weak_forward_does_not_activate_absent_optional_dependency (23) | P | LMW |

### scripts/testing/git_object_sdk/test_lock_sources.py::LockSourceTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_lock_git_edge_different_revision_query_rejected (22) | P | LMW |
| test_lock_git_edge_missing_or_malformed_resolved_commit_not_guessed (35) | P | LMW |
| test_lock_git_edge_omitted_commit_cannot_hide_multiple_commits (17) | P | LMW |
| test_lock_git_edge_omitted_commit_matches_one_exact_url_query_and_identity (14) | P | LMW |
| test_lock_git_edge_wrong_explicit_commit_not_stripped (26) | P | LMW |
| test_lock_git_edge_wrong_name_or_version_rejected (30) | P | LMW |

### scripts/testing/git_object_sdk/test_portable_resources.py::PortableResourcesTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_portable_resources_all_in_required_sources (18) | P | LMW |
| test_portable_resources_each_changed_rejected (42) | P | LMW |
| test_portable_resources_each_freeze_entry_omitted_rejected (56) | P | LMW |
| test_portable_resources_each_missing_rejected (30) | P | LMW |

### scripts/testing/git_object_sdk/test_v2_repairs.py::CfgTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_v2_cfg_exact_triple_not_substring (19) | P | LMW |
| test_v2_cfg_facts_not_inferred_from_triple (29) | P | LMW |
| test_v2_cfg_known_false_and_empty_operators (24) | P | LMW |
| test_v2_cfg_malformed_and_code_not_evaluated (44) | P | LMW |
| test_v2_cfg_missing_or_duplicate_facts_rejected (51) | P | LMW |
| test_v2_cfg_nested_and_trailing_comma (16) | P | LMW |
| test_v2_cfg_unknown_does_not_short_circuit_to_success (32) | P | LMW |

### scripts/testing/git_object_sdk/test_v2_repairs.py::RepairAuditTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_v2_cargo_config_context_refused (167) | P | LMW |
| test_v2_cargo_rustflags_context_refused_even_after_hash_reseal (164) | P | LMW |
| test_v2_cfg_output_change_rejected (159) | P | LMW |
| test_v2_cfg_receipt_binding_matrix (147) | P | LMW |
| test_v2_declaration_feature_missing_only_in_target_not_hidden_by_full (94) | P | LMW |
| test_v2_declaration_feature_removed_from_both_unions_still_rejected (98) | P | LMW |
| test_v2_default_and_declaration_positive_control (126) | P | LMW |
| test_v2_default_feature_propagation_is_required (102) | P | LMW |
| test_v2_default_local_feature_expansion_is_required (106) | P | LMW |
| test_v2_default_without_default_definition_is_noop (110) | P | LMW |
| test_v2_dependency_feature_forwarding_strong_required (114) | P | LMW |
| test_v2_dependency_feature_forwarding_weak_required_when_active (118) | P | LMW |
| test_v2_equal_bytes_distinct_entities_are_valid (141) | P | LMW |
| test_v2_full_conditional_kind_coverage_not_just_target_identity (88) | P | LMW |
| test_v2_hardlinked_full_target_rejected_even_with_valid_hashes (135) | P | LMW |
| test_v2_local_feature_expansion_required (122) | P | LMW |
| test_v2_sdk_build_dependency_feature_propagation_required (130) | P | LMW |
| test_v2_target_cfgunix_missing_build_rejected_with_full_intact (73) | P | LMW |
| test_v2_target_cfgunix_missing_normal_rejected_with_full_intact (69) | P | LMW |
| test_v2_target_exact_selected_triple_missing_build_rejected (77) | P | LMW |
| test_v2_target_missing_dep_kind_cannot_hide_conditional_requirement (81) | P | LMW |
| test_v2_unknown_cfg_rejected_even_if_edge_present (85) | P | LMW |

### scripts/testing/git_object_sdk/test_v2_repairs.py::SavedRealDeclarationTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_v2_real_gix_hash_sha1dc_std_missing_rejected (193) | P | LMW |
| test_v2_real_memmap2_cfgunix_libc_missing_rejected (177) | P | LMW |
| test_v2_real_memmap2_inactive_windows_can_omit_unix_libc (182) | P | LMW |
| test_v2_real_same_destination_keeps_unselected_dep_kinds (187) | P | LMW |
| test_v2_real_unknown_custom_cfg_is_explicitly_unproven (190) | P | LMW |
| test_v2_saved_unknown_msrv_eleven_remains_pending (196) | P | LMW |

### scripts/testing/git_object_sdk/test_v3_repairs.py::V3RepairTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_v3_binding_each_field_tamper_rejected_after_hash_reseal (104) | P | LMW |
| test_v3_context_hash_must_match_each_cfg_and_graph_record (125) | P | LMW |
| test_v3_context_unknown_structure_rejected (119) | P | LMW |
| test_v3_controller_operational_environment_accepted_and_sealed (74) | P | LMW |
| test_v3_customcfg_stays_rejected_on_each_triple (145) | P | LMW |
| test_v3_empty_legacy_context_cannot_claim_operational_proof (157) | P | LMW |
| test_v3_every_operational_value_tamper_rejected_after_hash_reseal (81) | P | LMW |
| test_v3_linux_literal_std_missing_rejected (59) | P | LMW |
| test_v3_literal_positive_controls_all_three (62) | P | LMW |
| test_v3_mac_literal_std_missing_rejected (53) | P | LMW |
| test_v3_operational_missing_extra_and_wrong_type_rejected (90) | P | LMW |
| test_v3_operational_relabelled_as_semantic_is_not_ignored (113) | P | LMW |
| test_v3_original_v2_accepts_literal_std_omission_all_three (161) | P | LMW |
| test_v3_original_v2_rejects_controller_fixed_environment (175) | P | LMW |
| test_v3_target467_full724_contract_unchanged (183) | P | LMW |
| test_v3_unknown_env_flags_and_config_fail_closed (135) | P | LMW |
| test_v3_windows_literal_std_missing_rejected (56) | P | LMW |

### scripts/testing/git_object_sdk/test_v4_cfg.py::AtomTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_v4_custom_value_exact_case_and_multiple_values (30) | P | LMW |
| test_v4_exact_custom_atoms_and_keyvalues_both_directions_three_triples (15) | P | LMW |
| test_v4_invalid_fact_names_and_duplicate_custom_facts_rejected (43) | P | LMW |
| test_v4_saved_target467_conditions_are_parseable_pure_data_only (48) | P | LMW |
| test_v4_unknown_operators_and_invalid_names_rejected_without_short_circuit (35) | P | LMW |

### scripts/testing/git_object_sdk/test_v4_cfg.py::BoundAtomTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_v4_custom_conditions_keep_target_feature_obligations_three_triples (107) | P | LMW |
| test_v4_custom_fact_cannot_bypass_unbound_context (126) | P | LMW |
| test_v4_custom_fact_cannot_bypass_unknown_flags_or_config (158) | P | LMW |
| test_v4_inactive_custom_does_not_weaken_fixed_sdk_closure (133) | P | LMW |

## SDK環境値の非保存回帰

未知環境値を読まず、キーと固定markerだけを保持して従来どおり拒否する。
下記11定義を既存761義務へ追加する。5入力の同型ラベルにはindexを加え、
3つの文字列入力も別caseとして保持する。三OS実行成功の宣言ではない。

### scripts/testing/git_object_sdk/test_context_redaction.py::ContextRedactionTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_unknown_prefixes_persist_only_keys_and_fixed_marker (61) | P | LMW |
| test_unknown_values_are_never_read_including_cargo_home (80) | P | LMW |
| test_unknown_value_changes_cannot_change_serialized_context_or_hash (92) | P | LMW |
| test_unrelated_environment_is_ignored_without_reading_values (103) | P | LMW |
| test_known_canonical_context_retains_all_13_values_and_binding (108) | P | LMW |
| test_every_operational_value_remains_exact_and_string_typed (118) | P | LMW |
| test_missing_and_extra_operational_fields_remain_rejected (127) | P | LMW |
| test_every_binding_field_and_equal_bool_integer_remain_rejected (139) | P | LMW |
| test_fixture_config_evidence_still_hashes_and_rejects (146) | P | LMW |
| test_unknown_cargo_home_never_becomes_a_config_evidence_path (156) | P | LMW |
| test_legacy_raw_unknown_context_is_still_rejected (166) | P | LMW |

## Cargo library target名の回帰

package名とlibrary target名の違いを正規の依存として照合する12定義を追加する。
旧772義務は維持し、rename優先・kind/条件/identity・feature要求の拒否を緩めない。
全三OSでの実行義務であり、ローカルunit成功を三OS成功へ転用しない。

### scripts/testing/git_object_sdk/test_library_names.py::LibraryNameTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_package_and_library_name_can_differ (21) | P | LMW |
| test_package_name_is_not_a_library_alias (25) | P | LMW |
| test_rename_overrides_library_name (29) | P | LMW |
| test_binary_target_cannot_supply_dependency_name (35) | P | LMW |
| test_custom_build_target_cannot_supply_dependency_name (39) | P | LMW |
| test_missing_targets_do_not_fall_back_to_package_name (44) | P | LMW |
| test_ambiguous_libraries_are_rejected (49) | P | LMW |
| test_proc_macro_is_a_library_dependency (54) | P | LMW |
| test_library_alias_does_not_hide_wrong_package (58) | P | LMW |
| test_library_alias_does_not_hide_wrong_kind (62) | P | LMW |
| test_library_alias_does_not_hide_wrong_target_condition (66) | P | LMW |
| test_feature_forwarding_uses_package_alias_and_library_edge (70) | P | LMW |
| test_mixed_library_binary_kinds_are_rejected (83) | P | LMW |
| test_non_string_kind_is_rejected (88) | P | LMW |
| test_invalid_other_target_is_not_silently_ignored (93) | P | LMW |
| test_library_name_is_not_normalized_to_rescue_invalid_metadata (98) | P | LMW |
| test_multiple_library_crate_types_are_supported (104) | P | LMW |

## SDK fresh attempt束縛の回帰

旧frameを再利用せず、新固定attemptの実frame・実repo・環境13値を結合する。
既存789義務に9定義を追加する。全三OSの義務を保持し、ローカル成功と区別する。

### scripts/testing/git_object_sdk/test_attempt_binding.py::AttemptBindingTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_exact_attempt_frame_and_operational_values (24) | P | LMW |
| test_old_frame_is_not_reusable (33) | P | LMW |
| test_other_attempt_is_not_arbitrarily_selected (38) | P | LMW |
| test_nested_frame_is_not_accepted (42) | P | LMW |
| test_relative_frame_is_not_accepted (46) | P | LMW |
| test_noncanonical_frame_is_not_normalized_into_acceptance (50) | P | LMW |
| test_symlink_frame_is_rejected (54) | P | LMW |
| test_both_rebased_paths_disagree_with_external_binding (62) | P | LMW |
| test_missing_frame_argument_has_no_legacy_fallback (71) | P | LMW |

## 固定backend公開根拠の回帰

既存baselineのzlib-rs0.6.8を公式index/archive/checksum/features/MSRVで固定する。
旧798義務へ14定義を追加する。missing featureの明示caseは固定contractの
`default,std,rust-allocator,c-allocator`の4個、extra featureのliteral caseは3個。
SDK hash/object以外のmigrationは許可せず、metadataの未知MSRV11も成功へ置き換えない。

### scripts/testing/git_object_sdk/test_backend_evidence.py::BackendEvidenceTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_new_fixed_selection_exact_backend_passes (25) | P | LMW |
| test_only_contract_identity_and_backend_data_change (30) | P | LMW |
| test_wrong_backend_checksum_even_on_both_sides_rejected (36) | P | LMW |
| test_old_fixed_contract_rejects_same_new_backend (42) | P | LMW |
| test_only_hash_object_migration_is_allowed (47) | P | LMW |
| test_before_backend_downgrade_is_not_grandfathered (54) | P | LMW |
| test_backend_extra_feature_each_rejected (66) | P | LMW |
| test_each_missing_backend_feature_rejected (75) | P | LMW |
| test_duplicate_backend_feature_rejected (84) | P | LMW |
| test_backend_archive_tamper_rejected (89) | P | LMW |
| test_backend_primary_snapshot_tamper_rejected (97) | P | LMW |
| test_backend_published_features_not_relaxed (105) | P | LMW |
| test_backend_published_msrv_is_fixed (111) | P | LMW |
| test_new_contract_bytes_must_match_literal_pin (117) | P | LMW |

## Native Callback通常配置追加 (2026-10-23)

独立Highを経て旧812値を維持し41 IDを追加する。UTF-8/LFをOS変換せず固定する。
P/LMWは必須先であり、候補41成功をactual81・三OS成功と呼ばない。
未解決subTestの4/32/6/5ケースは既存source-bound explicit義務を保持する。

### scripts/testing/test_runner_platform_callback.py::CallbackPortabilityTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_module_derived_root_is_cwd_independent (125) | P | LMW |
| test_fixture_generation_does_not_change_source_inventory (136) | P | LMW |
| test_exclusive_roots_and_invalid_prefix_refusal (148) | P | LMW |
| test_external_and_symlink_roots_refused (159) | P | LMW |
| test_no_generic_imports_or_package_fixture_output (167) | P | LMW |

### scripts/testing/test_runner_platform_callback.py::CallbackTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_01_outer_callback_inner_existing_observer (22) | P | LMW |
| test_00_fixture_source_bytes_are_utf8_lf (43) | P | LMW |
| test_02_forged_callbacks_helper_and_clone (66) | P | LMW |
| test_03_standard_skip_columns (74) | P | LMW |
| test_04_outcomes_and_all_six_retention_channels (85) | P | LMW |
| test_05_all_holder_error_skip_owner_columns (96) | P | LMW |

### scripts/testing/test_runner_platform_callback_profile.py::CallbackTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_06_unknown_profile_before_and_during_preserved (14) | P | LMW |
| test_07_retention_overflow_and_each_buffer_replacement (37) | P | LMW |
| test_08_unknown_closure_subtest_and_alias_refused_before_body (56) | P | LMW |
| test_09_distinct_result_reentry_refused (70) | P | LMW |
| test_10_placeholder_plan_is_not_shrunk (83) | P | LMW |
| test_11_recomputed_policy_plan_source_and_binding (97) | P | LMW |
| test_12_input_mutation_and_missing_notifications (110) | P | LMW |

### scripts/testing/test_runner_platform_callback_isolation.py::CallbackTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_13_inner_profile_removal_and_restore_refusal (13) | P | LMW |
| test_14_existing_nested_refusal_unchanged (61) | P | LMW |
| test_15_unknown_thread_super_exception_and_cpython_shape (80) | P | LMW |
| test_16_unknown_helper_binding_and_import_rejected (101) | P | LMW |
| test_17_unknown_profile_api_bindings_refused (113) | P | LMW |

### scripts/testing/test_runner_platform_callback_initial.py::CallbackTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_18_unreviewed_inner_source_refused_before_outer_body (13) | P | LMW |
| test_19_foreign_initial_cleanup_refused_before_body (27) | P | LMW |
| test_20_instance_helper_shadow_refused_before_body (55) | P | LMW |
| test_21_inner_initial_state_import_and_helpers_refused (67) | P | LMW |
| test_22_sealed_bundle_mutation_refused_at_bridge (94) | P | LMW |

### scripts/testing/test_runner_platform_callback_seal.py::CallbackTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_23_class_module_helpers_and_initial_flags_refused (16) | P | LMW |
| test_24_loader_compiled_source_mismatch_refused (42) | P | LMW |
| test_25_inner_bridge_requires_single_use_seal (52) | P | LMW |
| test_26_delegate_wrapper_refused_before_helper_and_body (71) | P | LMW |
| test_27_evil_channel_never_calls_meta_eq_hash (87) | P | LMW |
| test_28_other_policy_refused_before_body (97) | P | LMW |
| test_29_manual_no_outer_owner_cannot_issue_or_register (110) | P | LMW |
| test_30_module_callable_same_identity_code_refused (124) | P | LMW |

### scripts/testing/test_runner_platform_callback_ownership.py::CallbackTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_31_delegate_and_code_swap_at_bridge_refused_before_inner_body (16) | P | LMW |
| test_32_owner_current_nonce_and_expiry_are_required (45) | P | LMW |
| test_33_regular_outer_inner_after_rejections_and_lifecycle_teardown (85) | P | LMW |
| test_34_finite_module_callable_literal_inventory (108) | P | LMW |
| test_35_spoofed_current_without_real_outer_invocation_refused (137) | P | LMW |

# SDK MSRV pure-unit classification proposal

Candidate only. Production verifier remains native-macOS scoped; P/LMW is the proposed pure-unit classification, not cross-OS execution evidence.

150 original test methods/assertion bodies retained. Alias is bijective: test_repairs` -> test_msrv_repairs`. Literal subTest obligations are copied exactly.

### scripts/testing/git_object_sdk/test_msrv_repairs.py::CatalogDerivationTests

| test_name (line) | P | LMW |
|---|---|---|
| test_real_saved_graph_required75_none11_unchanged (186) | P | LMW |
| test_saved_graph_catalog_separate_from_required (188) | P | LMW |

### scripts/testing/git_object_sdk/test_msrv_repairs.py::RepairTests

| test_name (line) | P | LMW |
|---|---|---|
| test_empty_encoded_flags_normal_cargo_positive (17) | P | LMW |
| test_nonempty_encoded_flags_negative (20) | P | LMW |
| test_empty_wrappers_and_other_flags_still_negative (26) | P | LMW |
| test_relative_workspace_consumer_positive_preserves_original (32) | P | LMW |
| test_wrong_observed_cwd_negative (34) | P | LMW |
| test_missing_observed_cwd_negative (36) | P | LMW |
| test_relative_escape_and_traversal_negative (39) | P | LMW |
| test_relative_source_symlink_negative (44) | P | LMW |
| test_multiple_relative_inputs_negative (46) | P | LMW |
| test_test_without_crate_type_positive (48) | P | LMW |
| test_consumer_test_without_crate_type_positive (50) | P | LMW |
| test_test_cannot_replace_required_normal_library (52) | P | LMW |
| test_test_cannot_replace_required_normal_consumer (54) | P | LMW |
| test_normal_without_crate_type_negative (56) | P | LMW |
| test_uncatalogued_test_negative (58) | P | LMW |
| test_test_wrong_output_negative (60) | P | LMW |
| test_non_sdk_registry_buildscript_positive (62) | P | LMW |
| test_non_sdk_local_buildscript_positive (64) | P | LMW |
| test_non_sdk_git_buildscript_positive (66) | P | LMW |
| test_non_sdk_git_missing_source_before_negative (68) | P | LMW |
| test_non_sdk_git_incomplete_full_inventory_negative (70) | P | LMW |
| test_non_sdk_git_extra_source_negative (72) | P | LMW |
| test_non_sdk_git_source_symlink_negative (74) | P | LMW |
| test_non_sdk_git_changed_source_even_resealed_negative (76) | P | LMW |
| test_non_sdk_git_wrong_source_seal_negative (78) | P | LMW |
| test_ancillary_same_name_different_source_negative (80) | P | LMW |
| test_non_sdk_wrong_source_negative (82) | P | LMW |
| test_non_sdk_wrong_context_negative (84) | P | LMW |
| test_non_sdk_copy_wrong_hash_negative (86) | P | LMW |
| test_non_sdk_wrong_outdir_negative (88) | P | LMW |
| test_non_sdk_wrong_execution_env_negative (90) | P | LMW |
| test_non_sdk_missing_source_before_negative (92) | P | LMW |
| test_non_sdk_mutated_source_even_resealed_after_negative (94) | P | LMW |
| test_non_sdk_wrong_features_negative (96) | P | LMW |
| test_non_sdk_fresh_negative (98) | P | LMW |
| test_non_sdk_missing_run_negative (100) | P | LMW |
| test_non_sdk_missing_output_message_negative (102) | P | LMW |
| test_non_sdk_duplicate_artifact_negative (104) | P | LMW |
| test_non_sdk_missing_catalog_negative (106) | P | LMW |
| test_unmatched_rustc_negative (108) | P | LMW |
| test_unmatched_build_message_negative (110) | P | LMW |
| test_unobserved_catalog_adds_no_compile_obligation (112) | P | LMW |
| test_malformed_version_verbose_is_pending (115) | P | LMW |
| test_malformed_nested_capture_is_pending (124) | P | LMW |
| test_malformed_toolchain_members_and_cfg_pending (133) | P | LMW |
| test_required_checksum_physical_absence_positive (143) | P | LMW |
| test_ancillary_checksum_physical_absence_positive (145) | P | LMW |
| test_checksum_absence_not_synthesized (147) | P | LMW |
| test_checksum_absent_to_present_negative (149) | P | LMW |
| test_checksum_present_to_absent_negative (151) | P | LMW |
| test_checksum_mismatching_beforeafter_negative (153) | P | LMW |
| test_checksum_absence_dangling_symlink_negative (155) | P | LMW |
| test_checksum_present_malformed_and_mismatch_negative (158) | P | LMW |
| test_checksum_observation_malformed_negative (169) | P | LMW |
| test_checksum_missing_observation_negative (176) | P | LMW |
| test_checksum_extra_observation_negative (178) | P | LMW |
| test_absent_checksum_still_requires_archive_and_all_source_hashes (180) | P | LMW |
| test_ancillary_absent_checksum_still_requires_full_archive (182) | P | LMW |

### scripts/testing/git_object_sdk/test_msrv_verifier.py::BuildScriptTests

| test_name (line) | P | LMW |
|---|---|---|
| test_copy_name_conversion_distinct_outdir_two_contexts (26) | P | LMW |
| test_missing_running_not_cached_success (40) | P | LMW |
| test_wrong_buildscript_package_env (44) | P | LMW |
| test_cross_target_buildscript_env_is_pending (48) | P | LMW |
| test_missing_fourth_join_message_is_pending (52) | P | LMW |
| test_outdir_same_basename_elsewhere_rejected (56) | P | LMW |
| test_two_contexts_must_not_share_outdir (60) | P | LMW |
| test_copy_same_name_different_content_rejected (64) | P | LMW |
| test_build_name_not_rustc_crate_name (70) | P | LMW |
| test_duplicate_buildscript_message_rejected (74) | P | LMW |
| test_duplicate_buildscript_run_rejected (78) | P | LMW |

### scripts/testing/git_object_sdk/test_msrv_verifier.py::ParserTests

| test_name (line) | P | LMW |
|---|---|---|
| test_shlex_does_not_execute_shell (84) | P | LMW |
| test_bad_quote_and_duplicate_env (88) | P | LMW |
| test_feature_quote_preserved (93) | P | LMW |
| test_duplicate_identity_option_rejected (97) | P | LMW |

### scripts/testing/git_object_sdk/test_msrv_verifier.py::PlanTests

| test_name (line) | P | LMW |
|---|---|---|
| test_new_conditional_identity_obligation_is_derived (51) | P | LMW |
| test_unselected_consumer_is_rejected_before_check (59) | P | LMW |
| test_feature_gated_consumer_bin_is_rejected (66) | P | LMW |
| test_consumer_test_target_not_normal_bin (73) | P | LMW |
| test_missing_conditional_edge_is_not_dropped (80) | P | LMW |
| test_build_edge_and_proc_macro_are_host (87) | P | LMW |
| test_saved_scope_not_all467_compile_obligation (96) | P | LMW |

### scripts/testing/git_object_sdk/test_msrv_verifier.py::VerifierTests

| test_name (line) | P | LMW |
|---|---|---|
| test_normal_synthetic_join_does_not_rewrite_raw (28) | P | LMW |
| test_no_capture_is_pending (30) | P | LMW |
| test_raw_pass_has_no_compile_claim (32) | P | LMW |
| test_raw_ordinary_error_cannot_be_rescued (34) | P | LMW |
| test_raw_partial_failure_cannot_be_rescued (36) | P | LMW |
| test_raw_unknown_empty_exit1_is_not_permitted (38) | P | LMW |
| test_raw_exit2_cannot_be_rescued (40) | P | LMW |
| test_raw_boolean_false_is_not_integer_exit (42) | P | LMW |
| test_check_boolean_false_is_not_integer_exit (44) | P | LMW |
| test_nonmetadata_unknown_is_not_rescued (46) | P | LMW |
| test_known_msrv_violation_is_not_rescued (48) | P | LMW |
| test_changed_run_is_pending (50) | P | LMW |
| test_raw_wrong_run_is_failed (52) | P | LMW |
| test_wrong_plan_hash_is_pending (54) | P | LMW |
| test_check_nonzero_even_success_message (56) | P | LMW |
| test_fresh_cache_is_not_evidence (58) | P | LMW |
| test_wrong_identity (60) | P | LMW |
| test_wrong_source_identity (62) | P | LMW |
| test_wrong_target_source (64) | P | LMW |
| test_wrong_features (66) | P | LMW |
| test_split_feature_union_not_joined (68) | P | LMW |
| test_host_cannot_satisfy_target (70) | P | LMW |
| test_test_artifact_cannot_satisfy_library (72) | P | LMW |
| test_duplicate_artifact_is_ambiguous (74) | P | LMW |
| test_duplicate_invocation_is_ambiguous (76) | P | LMW |
| test_json_duplicate_rejected (78) | P | LMW |
| test_json_nonfinite_rejected (80) | P | LMW |
| test_malformed_artifact_target_is_pending_not_exception (82) | P | LMW |
| test_malformed_capture_is_pending_not_exception (84) | P | LMW |
| test_compiler_error_even_exit0_is_pending (86) | P | LMW |
| test_raw_json_duplicate_is_failed (88) | P | LMW |
| test_missing_required_output_is_pending (90) | P | LMW |
| test_extracted_source_inventory_cannot_omit_file (92) | P | LMW |
| test_duplicate_plan_unit_is_failed (94) | P | LMW |
| test_json_exponent_overflow_is_pending (96) | P | LMW |
| test_nonfinite_capture_field_is_pending (98) | P | LMW |
| test_conflicting_native_cfg_is_pending (100) | P | LMW |
| test_malformed_child_is_pending (102) | P | LMW |
| test_producer_observation_errors_are_pending (104) | P | LMW |
| test_raw_report_contract_mismatch_is_failed (106) | P | LMW |
| test_postflight_bound_freeze_changed_is_pending (108) | P | LMW |
| test_unknown_running_program_is_pending (110) | P | LMW |
| test_consumer_not_selected_is_failed (112) | P | LMW |
| test_consumer_normal_artifact_missing_is_pending (114) | P | LMW |
| test_consumer_normal_invocation_missing_is_pending (116) | P | LMW |
| test_consumer_test_only_cannot_substitute (118) | P | LMW |
| test_consumer_wrong_source_is_pending (120) | P | LMW |
| test_consumer_wrong_features_is_pending (122) | P | LMW |
| test_consumer_rustc_wrong_features_is_pending (124) | P | LMW |
| test_consumer_local_source_preflight_required (126) | P | LMW |
| test_consumer_root_manifest_preflight_required (128) | P | LMW |
| test_consumer_manifest_preflight_required (130) | P | LMW |
| test_consumer_local_source_changed_is_pending (132) | P | LMW |
| test_consumer_source_seal_mismatch_is_failed (134) | P | LMW |
| test_consumer_registry_archive_not_permitted (136) | P | LMW |
| test_nonfinal_build_finished_rejected (138) | P | LMW |
| test_truncated_jsonl_rejected (140) | P | LMW |
| test_raw_hash_mutation_rejected (142) | P | LMW |
| test_capture_hash_mutation_rejected (144) | P | LMW |
| test_output_replacement_rejected (146) | P | LMW |
| test_same_basename_elsewhere_not_output_join (148) | P | LMW |
| test_source_mutation_even_resealed_after_is_rejected (150) | P | LMW |
| test_archive_checksum_replacement_rejected (152) | P | LMW |
| test_symlink_output_rejected (154) | P | LMW |
| test_alternate_compiler_rejected (156) | P | LMW |
| test_other_compiler_version_rejected (158) | P | LMW |
| test_nonempty_child_not_rescued (160) | P | LMW |
| test_arbitrary_check_flag_rejected (162) | P | LMW |

### scripts/testing/git_object_sdk/test_msrv_capture.py::ContextTests
| test_mandatory_consumer_inputs_are_separate_from_registry_sources (24) | P | LMW |
| test_module_placement_and_default_home_are_not_user_pinned (33) | P | LMW |
| test_process_topology_accepts_outer_watcher_in_different_group (39) | P | LMW |
| test_no_cli_and_single_internal_process_boundary (56) | P | LMW |
| test_outer_guard_fails_closed_before_process_launch (59) | P | LMW |
| test_env_reads_no_inherited_values (64) | P | LMW |
| test_unknown_compiler_environment_is_rejected_without_value_read (72) | P | LMW |
| test_exact_versions (77) | P | LMW |
| test_fixed_check_argv (85) | P | LMW |
| test_binding (92) | P | LMW |
| test_bad_nonce_rejected_before_any_directory_access (99) | P | LMW |
| test_locator_rejects_alternate_without_execution (104) | P | LMW |

### scripts/testing/git_object_sdk/test_msrv_capture.py::FileTests
| test_relocated_actual_like_module_uses_replica_root (118) | P | LMW |
| test_path_and_hash (124) | P | LMW |
| test_exclusive_json (127) | P | LMW |
| test_json_strict (135) | P | LMW |
| test_caps (141) | P | LMW |
| test_tree_rejects_symlink (146) | P | LMW |
| test_source_inventory_observes_full_source_and_mutation (151) | P | LMW |
| test_unknown_extra_source_remains_untouched_and_pending (154) | P | LMW |
| test_entry_symlink_is_pending_without_repair_or_process (160) | P | LMW |
| test_artifact_outside_child_rejected (166) | P | LMW |
| test_artifact_source_output_observation (171) | P | LMW |
| test_artifact_malformed_json_is_rejected (177) | P | LMW |
| test_tiny_real_python_child_capture_not_compile_evidence (182) | X | LM |
| test_tiny_real_python_signal_exit_not_compile_evidence (185) | X | LM |

### scripts/testing/git_object_sdk/test_msrv_capture_v2.py::RepairTests
| test_tree_walk_error_callback_rejects_oserror (32) | P | LMW |
| test_spawned_checkpoint_failure_persists_direct_reap_evidence (35) | X | LM |
| test_getpgid_oserror_preserves_failure_provenance_and_reaps_child (38) | X | LM |
| test_checksum_absent_archive_matches (41) | P | LMW |
| test_optional_checksum_present_strict_and_change (44) | P | LMW |
| test_extra_extracted_file_rejected (47) | P | LMW |
| test_missing_extracted_file_rejected (50) | P | LMW |
| test_source_hash_change_rejected (53) | P | LMW |
| test_archive_hash_change_rejected (56) | P | LMW |
| test_checksum_symlink_is_not_absence (59) | P | LMW |
| test_checksum_malformed_extra_or_missing_key_rejected (62) | P | LMW |
| test_ancillary_registry_separate_before_after_and_required_unchanged (72) | P | LMW |
| test_ancillary_local_requires_full_freeze_and_correct_seal (75) | P | LMW |
| test_ps_old_start_new_end_and_reverse_rejected (78) | P | LMW |
| test_resource_all_receipts_and_raw_retained (86) | P | LMW |
| test_resource_missing_receipt_rejected (89) | P | LMW |
| test_resource_missing_initial_latest_foreign_rejected (92) | P | LMW |
| test_resource_missing_raw_rejected (101) | P | LMW |
| test_resource_changed_raw_or_identity_rejected (104) | P | LMW |
| test_resource_immutable_reuse_rejected (107) | P | LMW |
| test_nonce_issuance_receipt_required_and_bound (110) | P | LMW |
| test_guard_policy_real_timeout_names (117) | P | LMW |
| test_checksum_present_to_absent_and_absent_to_present_are_distinct (120) | P | LMW |
| test_git_inventory_walk_error_is_rejected (123) | P | LMW |
| test_git_ancillary_full_freeze_without_git_execution (126) | P | LMW |
| test_catalog_additional_required_target_source_must_be_in_archive (137) | P | LMW |
| test_archive_traversal_duplicate_and_symlink_rejected (140) | P | LMW |
| test_resource_nested_process_receipt_reaches_raw_and_missing_rejects (147) | P | LMW |
| test_receipt_descriptor_escape_and_missing_sha_rejected (150) | P | LMW |
| test_final_manifest_closure_and_missing_receipt_fail_closed (153) | P | LMW |
| test_confirmed_verifier_source_interface_registry_local_git (165) | P | LMW |
| test_confirmed_verifier_checksum_interface_present_and_phase_negatives (173) | P | LMW |

### scripts/testing/git_object_sdk/test_msrv_running_records.py::RunningRecordTests
| test_closing_backtick_allows_only_lf_or_input_end (99) | P | L,M,W |
| test_double_quoted_lf_backtick_and_escaped_quote_are_data (128) | P | L,M,W |
| test_invalid_multiline_outside_quotes_remains_rejected (48) | P | L,M,W |
| test_leading_indent_remains_accepted (87) | P | L,M,W |
| test_nonrunning_lines_are_scanned_without_suffix_materialization (149) | P | L,M,W |
| test_preserves_existing_program_flags_and_environment_rejections (164) | P | L,M,W |
| test_quote_outside_escaped_backtick_is_rejected (113) | P | L,M,W |
| test_quoted_cr_remains_explicitly_rejected (134) | P | L,M,W |
| test_quoted_running_text_stays_in_one_record (42) | P | L,M,W |
| test_record_count_exact_cap_is_accepted (153) | P | L,M,W |
| test_record_size_exact_cap_is_accepted (138) | P | L,M,W |
| test_rejects_bad_delimiters_eof_injection_crlf_nul_and_caps (53) | P | L,M,W |
| test_rejects_non_utf8_and_dangling_escape_at_eof (117) | P | L,M,W |
| test_rejects_total_input_and_record_count_caps (157) | P | L,M,W |
| test_running_marker_requires_exact_ascii_space_and_backtick (72) | P | L,M,W |
| test_saved_metadata_descriptions_synthetic_cargo_display_roundtrip (12) | P | L,M,W |
| test_stream_size_exact_cap_is_accepted (144) | P | L,M,W |
| test_unicode_leading_whitespace_remains_accepted (91) | P | L,M,W |
### scripts/testing/git_object_sdk/test_collector_raw_binding.py::RawBinding

| Method (line) | Class | OS |
| --- | --- | --- |
| test_collector_deadline_cannot_borrow_alternate_raw (181) | M | M |
| test_collector_map_sha_is_mandatory (175) | M | M |
| test_common_resource_authenticated_sample_and_process_raw (187) | M | M |
| test_deadline_stdout_cannot_replace_bootstrap_authority (163) | M | M |
| test_initial_unsealed_bootstrap_is_separate_phase (119) | M | M |
| test_later_reverify_missing_seal_never_uses_unsealed_bootstrap (169) | M | M |
| test_missing_sealed_bootstrap_entry_has_no_path_fallback (166) | M | M |
| test_real_git_pure_map_reauthenticated_before_deadline_use (184) | M | M |
| test_realfile_receipt_aba_all_four (147) | M | M |
| test_resume_invalid_files_map_rejects (45) | M | M |
| test_resume_missing_checkpoint_or_startup_entry_rejects (33) | M | M |
| test_resume_missing_seal_rejects_unsealed_records (27) | M | M |
| test_resume_realfile_process_descriptor_only_aba_rejects (54) | M | M |
| test_resume_snapshot_retirement_uses_one_map_for_both_records (51) | M | M |
| test_seal_snapshot_removal_cannot_downgrade_record_authentication (172) | M | M |
| test_sealed_bootstrap_record_tamper_rejected (160) | M | M |
| test_strict_authenticated_raw_rejects_duplicate_and_nonfinite (152) | M | M |
| test_unit_receipt_aba_all_four (142) | M | M |

### scripts/testing/git_object_sdk/test_acceptance_adapter.py::ClockTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_actual_ps_nonrecursive_raw (50) | M | M |
| test_atomic_ready_index_and_immutable_receipts (64) | M | M |
| test_both_wall_ends_and_duration (41) | M | M |
| test_expired_ps_never_spawns (59) | M | M |
| test_nonce_reuse_rejected_before_any_spawn (79) | M | M |
| test_other_frame_and_run_rejected_before_spawn (85) | M | M |
| test_partial_process_snapshot_rejected (90) | M | M |
| test_policy_names_equal_fixed_producer (73) | M | M |
| test_pure_topology_distinguishes_original_watcher_group (116) | M | M |
| test_pure_topology_foreign_run_and_ancestry (133) | M | M |
| test_pure_topology_pid_reuse_and_dead_leader (123) | M | M |
| test_sample_beginning_not_end_controls_freshness (37) | M | M |
| test_seconds_to_ns_floor (28) | M | M |
| test_unknown_group_and_leader_pid_reuse_rejected (96) | M | M |
| test_unknown_units_and_noncanonical_seconds (31) | M | M |

### scripts/testing/git_object_sdk/test_acceptance_adapter.py::ControllerTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_additive_source_seal_binds_original_root_and_git_maps (105) | M | M |
| test_controller_private_copy_exact_eight (55) | M | M |
| test_copied_root_fixed_attempt_mapping (52) | M | M |
| test_copied_root_guard_preserves_source17 (58) | M | M |
| test_frame_copy_mutation_rejected (61) | M | M |
| test_frozen_nice_gate (119) | M | M |
| test_incomplete_reap_explicit_pending_without_kill_authority (141) | M | M |
| test_no_new_group_or_wrapper_or_skip_entry (67) | M | M |
| test_original_limits_and_all_postflight_preserved (70) | M | M |
| test_owned_stage_parser_and_stage_order (159) | M | M |
| test_preissued_run_is_once_and_still_generation_bound (64) | M | M |
| test_producer_manifest_missing_receipts_rejected (76) | M | M |
| test_producer_manifest_nested_raw_omission_rejected (87) | M | M |
| test_producer_manifest_observation_order_and_nonce_rejected (94) | M | M |
| test_producer_manifest_transitive_raw_and_nonce_exact (83) | M | M |
| test_ready_precedes_cargo_and_no_additional_timeout_group (73) | M | M |
| test_reused_watcher_not_cleanup_authority (152) | M | M |
| test_saved_plan_75_11_and_smallvec_simultaneous_features (126) | M | M |

### scripts/testing/git_object_sdk/test_acceptance_adapter.py::FileTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_all_local_map_from_nul_and_native_hashes (122) | M | M |
| test_duplicate_conflicting_descriptor (74) | M | M |
| test_duplicate_json_rejected (32) | M | M |
| test_exclusive_write (47) | M | M |
| test_final_seal_no_self_cycle (54) | M | M |
| test_foreign_frame_receipt_rejected (91) | M | M |
| test_metadata_snapshot_does_not_replace_all_source (126) | M | M |
| test_missing_extra_and_mutated_seal (62) | M | M |
| test_nonfinite_json_rejected (36) | M | M |
| test_raw_bytes_hash (27) | M | M |
| test_source_duplicate_missing_extra_rejected (132) | M | M |
| test_source_inventory_os_error_is_not_silently_skipped (98) | M | M |
| test_source_nul_unsorted_duplicate_rejected (142) | M | M |
| test_symlink_rejected (40) | M | M |
| test_transitive_raw_closure_not_only_top_json (78) | M | M |
| test_unrelated_json_is_raw_source_not_descriptor (86) | M | M |

### scripts/testing/git_object_sdk/test_acceptance_adapter.py::GitTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_exact_pinned_object_and_complete_package_tree (43) | M | M |
| test_git_blob_bytes_mismatch (47) | M | M |
| test_git_executable_mode_mismatch (72) | M | M |
| test_git_extra_untracked_file_rejected (53) | M | M |
| test_git_missing_object_not_hash_receipt_success (84) | M | M |
| test_git_path_escape_rejected (78) | M | M |
| test_git_revision_or_object_tamper_rejected (59) | M | M |
| test_git_symlink_source_rejected (65) | M | M |

### scripts/testing/git_object_sdk/test_acceptance_adapter.py::RawTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_command_extension_rejected (119) | M | M |
| test_exit_matrix_rejected (57) | M | M |
| test_generic_error_not_pending (65) | M | M |
| test_incomplete_not_pending (72) | M | M |
| test_input_subset_not_trusted (87) | M | M |
| test_input_superset_not_trusted (94) | M | M |
| test_other_run_rejected (113) | M | M |
| test_pending_exact_unknown (49) | M | M |
| test_raw_and_source_tamper_rejected (101) | M | M |
| test_raw_pass_separate (53) | M | M |
| test_real_fixed_cli_exit_and_raw_bytes (125) | M | M |
| test_source_postflight_tamper (107) | M | M |
| test_unknown_matrices_rejected (78) | M | M |

### scripts/testing/git_object_sdk/test_collector_adapter.py::Integration

| Method (line) | Class | OS |
| --- | --- | --- |
| test_bootstrap_and_producer_directories_disjoint (105) | M | M |
| test_bootstrap_closure_rejects_partial_order_and_tamper (114) | M | M |
| test_exact10_controllers_audit_prepare_freeze (177) | M | M |
| test_fixed_entry_source_order_seal_precedes_audit (174) | M | M |
| test_ready_identity_exact_descriptor_and_producer_continuity (195) | M | M |
| test_real_collector_original_deadline_expires_no_success (83) | M | M |
| test_real_command_raw_view_admin_tamper_rejected (66) | M | M |
| test_real_full_verifier_deadline_mismatch_rejected (180) | M | M |
| test_real_local_git_full_reverify_map_exact_and_pure (40) | M | M |
| test_real_missing_receipt_not_primitive_success (58) | M | M |
| test_real_tiny_process_group_raw_exit_reap (91) | M | M |
| test_unit_collector_failure_never_pure_or_seals (150) | M | M |
| test_unit_full_pure_rejection_never_seals (165) | M | M |
| test_unit_order_no_initial_git_proof_required (136) | M | M |
| test_unit_post_resource_failure_never_pure (160) | M | M |
| test_unit_preflight_rejection_never_collects (140) | M | M |
| test_unit_primitive_or_partial_map_rejected (170) | M | M |
| test_unit_resource_rejection_never_collects (145) | M | M |
| test_unit_run_real_seal_binding_exists_before_audit (198) | M | M |
| test_unit_source_change_rejected_before_pure (155) | M | M |

### scripts/testing/git_object_sdk/test_git_v2.py::GitV2

| Method (line) | Class | OS |
| --- | --- | --- |
| test_admin_bool_size_not_integer_zero (101) | M | M |
| test_admin_unknown_attribute_rejected (98) | M | M |
| test_ancestor_caller_path_not_trusted (146) | M | M |
| test_ancestor_tree_missing_rejected (137) | M | M |
| test_blob_live_bytes_change_rejected (107) | M | M |
| test_cat_file_rejects_command_or_oid_injection (191) | M | M |
| test_descriptor_other_frame_rejected (122) | M | M |
| test_descriptor_outside_current_frame_rejected (119) | M | M |
| test_descriptor_symlink_rejected (125) | M | M |
| test_environment_allowlist_disables_fetch_and_config (188) | M | M |
| test_exclusive_frame_reuse_rejected (179) | M | M |
| test_expired_deadline_never_spawns (158) | M | M |
| test_external_object_alternates_pending_without_spawn (176) | M | M |
| test_fixture_injection_missing_binary_typed_pending (167) | M | M |
| test_fixture_injection_scope_not_production (173) | M | M |
| test_fixture_injection_wrong_binary_pin_rejected (164) | M | M |
| test_lock_exact_identity_required (143) | M | M |
| test_marker_added_after_absence_seal (92) | M | M |
| test_marker_directory_rejected (77) | M | M |
| test_marker_executable_rejected (71) | M | M |
| test_marker_mode_changed_even_without_execute (95) | M | M |
| test_marker_nested_untracked_not_exempt (80) | M | M |
| test_marker_nonempty_rejected (68) | M | M |
| test_marker_removed_post_collection (89) | M | M |
| test_marker_root_empty_added_to_source_set (62) | M | M |
| test_marker_subpackage_checkout_root_separate (65) | M | M |
| test_marker_symlink_rejected (74) | M | M |
| test_marker_tracked_nonempty_ordinary_blob (83) | M | M |
| test_marker_tracked_subpackage_and_root_admin_both (86) | M | M |
| test_missing_local_object_typed_pending_raw_preserved (155) | M | M |
| test_mode_live_execute_bit_change_rejected (110) | M | M |
| test_mode_live_nonexecute_bit_source_seal (113) | M | M |
| test_mode_tracked_executable_success (116) | M | M |
| test_object_missing_rejected (134) | M | M |
| test_object_oid_tamper_even_rehashed_descriptor (131) | M | M |
| test_object_raw_hash_tamper_rejected (128) | M | M |
| test_object_type_and_size_authentication (170) | M | M |
| test_production_fixed_entry_and_independent_verifier (45) | M | M |
| test_receipt_self_success_not_verifier_input (152) | M | M |
| test_schema_original_record_preserved (140) | M | M |
| test_stdout_bounded_before_object_admission (161) | M | M |
| test_tree_modes_and_duplicate_names_rejected (185) | M | M |
| test_unknown_untracked_file_rejected (104) | M | M |
| test_unrelated_package_not_required (149) | M | M |
| test_unsafe_or_deep_package_path_rejected (182) | M | M |

### scripts/testing/git_object_sdk/test_git_v3.py::GitV3

| Method (line) | Class | OS |
| --- | --- | --- |
| test_added_artifact_even_resealed_rejected (129) | M | M |
| test_added_empty_directory_rejected (132) | M | M |
| test_admin_missing_rejected (156) | M | M |
| test_bad_numeric_include_missing_object_raw_failure_no_leak (69) | M | M |
| test_bad_numeric_include_not_read_success (63) | M | M |
| test_bad_numeric_localconfig_missing_object_raw_failure_no_leak (66) | M | M |
| test_bad_numeric_localconfig_not_read_success (60) | M | M |
| test_binary_identity_tamper_rejected (165) | M | M |
| test_command_bool_success_resealed_rejected (114) | M | M |
| test_command_deadline_mismatch_resealed_rejected (153) | M | M |
| test_command_extra_directory_resealed_rejected (183) | M | M |
| test_command_false_success_resealed_rejected (111) | M | M |
| test_command_missing_rejected (105) | M | M |
| test_command_object_store_binding_resealed_rejected (150) | M | M |
| test_command_original_gitdir_not_admitted_resealed (147) | M | M |
| test_command_other_frame_descriptor_resealed_rejected (117) | M | M |
| test_command_unknown_field_resealed_rejected (108) | M | M |
| test_complete_domain_root_and_subpackage_marker (75) | M | M |
| test_empty_git_domain_is_pure_and_complete (171) | M | M |
| test_empty_git_domain_unknown_proof_schema_rejected (174) | M | M |
| test_multiple_package_view_domain_survives_json_sorting (177) | M | M |
| test_object_extra_file_resealed_rejected (159) | M | M |
| test_promisor_store_pending_without_git (162) | M | M |
| test_pure_no_spawn_write_and_same_complete_domain (72) | M | M |
| test_raw_stderr_missing_rejected (126) | M | M |
| test_raw_stderr_modified_rejected (123) | M | M |
| test_raw_stdout_modified_even_rehashed_rejected (120) | M | M |
| test_receipt_artifact_seal_rejected (96) | M | M |
| test_receipt_artifact_subset_rehashed_rejected (99) | M | M |
| test_receipt_bool_counts_rejected (93) | M | M |
| test_receipt_duplicate_key_rejected (84) | M | M |
| test_receipt_forged_status_rejected (87) | M | M |
| test_receipt_forged_success_cannot_authenticate_source (90) | M | M |
| test_receipt_missing_rejected (78) | M | M |
| test_receipt_self_cycle_rejected (102) | M | M |
| test_receipt_unknown_field_rejected (81) | M | M |
| test_unreachable_canonical_object_resealed_rejected (168) | M | M |
| test_view_config_changed_even_rehashed_rejected (135) | M | M |
| test_view_extra_file_resealed_rejected (141) | M | M |
| test_view_head_changed_rejected (138) | M | M |
| test_view_missing_file_rejected (180) | M | M |
| test_view_symlink_rejected (144) | M | M |




## 2026-10-24 KUC contract helper adoption proposal

旧分類・policy全値を維持する追加98件。synthetic parser/FS helper unitのP/LMW義務であり、3OS実行成功、実producer、Cargo、owned provenance、release承認を意味しない。adapter20件は実temporary FSを使う。symlink権限不足はWindowsでhard failureとし、OS不適合を理由に免除しない。native controller・signal・process-group操作は実行しない。

### scripts/testing/test_release_kuc_adapter.py::AdapterTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_binding_schema_and_boolean_integer_are_strict (61) | P | LMW |
| test_cli_shared_json_and_tsv_and_error_exit (183) | P | LMW |
| test_conflicting_descriptor_rejects (80) | P | LMW |
| test_context_strict_types_and_derived_values (120) | P | LMW |
| test_duplicate_nested_key_nonfinite_and_overflow_reject (113) | P | LMW |
| test_finite_command_plan_features_platform_and_no_profile_on_metadata (165) | P | LMW |
| test_fixed_contract_cannot_be_replaced_by_receipt_or_environment (42) | P | LMW |
| test_fixture_only_accepts_exact_raw_and_never_approves_release (16) | P | LMW |
| test_frame_escape_and_symlink_reject (154) | P | LMW |
| test_manifest_lock_inventory_and_exact_source_bytes (134) | P | LMW |
| test_metadata_duplicate_json_is_rejected_on_same_authenticated_raw (55) | P | LMW |
| test_metadata_root_must_be_actual_owned_cwd (147) | P | LMW |
| test_missing_or_extra_receipt_field_rejects (101) | P | LMW |
| test_one_authenticated_read_then_path_replacement_uses_same_bytes (23) | P | LMW |
| test_plan_no_unknown_fields_or_environment_compiler_redirect (177) | P | LMW |
| test_process_command_context_environment_exit_ownership_are_not_assertions (87) | P | LMW |
| test_process_unknown_field_and_missing_role_reject (66) | P | LMW |
| test_profile_requires_actual_matching_compiler_process (129) | P | LMW |
| test_raw_changed_before_read_rejects (37) | P | LMW |
| test_stale_or_reordered_compiler_receipt_rejects (75) | P | LMW |

### scripts/testing/test_release_kuc_contract.py::ContractTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_all_raw_sha_boundaries_and_inventory (55) | P | LMW |
| test_context_actual_mismatch (47) | P | LMW |
| test_context_strict_locked_full_types_and_unknown (38) | P | LMW |
| test_contract_duplicate_keys_nested_and_nonfinite (14) | P | LMW |
| test_contract_relative_manifest_path (65) | P | LMW |
| test_contract_strict_types_unknown_missing_fields (22) | P | LMW |
| test_dev_and_multiple_kind_target_edges_positive (163) | P | LMW |
| test_duplicate_toml_and_non_utf8 (107) | P | LMW |
| test_edge_duplicate_and_unexpected_extra (131) | P | LMW |
| test_edge_wrong_id_name_target_kind_and_empty_kinds (125) | P | LMW |
| test_explicit_default_features_and_optional_positive (186) | P | LMW |
| test_features_missing_extra_and_duplicates (150) | P | LMW |
| test_fixture_only_positive_all_consumers_rename_build_target (11) | P | LMW |
| test_inherited_source_and_package_override (90) | P | LMW |
| test_lock_exact_one_source_checksum_version (113) | P | LMW |
| test_manifest_direct_features_missing_extra_and_boolean (153) | P | LMW |
| test_metadata_boolean_flags_and_invalid_kinds_targets (172) | P | LMW |
| test_metadata_direct_features_and_declarations_all_consumers (138) | P | LMW |
| test_metadata_duplicate_json_key_and_raw_boundary_type (183) | P | LMW |
| test_metadata_package_identity_and_duplicates (116) | P | LMW |
| test_no_direct_consumer_rejected (159) | P | LMW |
| test_package_existence_alone_is_insufficient_for_every_consumer (119) | P | LMW |
| test_patch_and_replace_all_manifests_renamed_package (97) | P | LMW |
| test_release_mismatch (51) | P | LMW |
| test_replace_source_qualified_and_unrelated_fail_closed (190) | P | LMW |
| test_root_and_member_path_git_registry_unknown (79) | P | LMW |
| test_root_pin_and_all_consumer_pin_versions (73) | P | LMW |
| test_underscore_alias_positive (167) | P | LMW |
| test_workspace_inventory_resolve_and_node_duplicates (156) | P | LMW |

### scripts/testing/test_release_kuc_contract_v2.py::RepairTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_actual_three_consumer_shape_synthetic_only (12) | P | LMW |
| test_all_metadata_context_dimensions_exact (172) | P | LMW |
| test_authenticated_extra_still_requires_approved_union (32) | P | LMW |
| test_checkout_dependent_opaque_workspace_ids_can_relocate_consistently (152) | P | LMW |
| test_each_three_consumer_kuc_edge_required (110) | P | LMW |
| test_extra_cannot_be_authorized_by_union_alone (36) | P | LMW |
| test_extra_requires_manifest_pin_exact_declaration_and_union_together (42) | P | LMW |
| test_feature_map_duplicate_and_boolean_values_rejected (100) | P | LMW |
| test_forward_map_authenticated_but_unapproved_feature_rejected (73) | P | LMW |
| test_forward_map_manifest_tamper_without_new_sha_rejected (68) | P | LMW |
| test_forward_map_metadata_tamper_rejected (65) | P | LMW |
| test_forwarder_duplicate_and_extra_edge_kinds_rejected (93) | P | LMW |
| test_forwarder_feature_not_resolved_rejected (106) | P | LMW |
| test_forwarder_metadata_identity_flags_and_declaration_tamper_rejected (84) | P | LMW |
| test_manifest_extra_without_new_sha_rejected_even_if_union_approves (28) | P | LMW |
| test_missing_or_duplicate_forwarder_declaration_rejected (87) | P | LMW |
| test_missing_root_declaration_rejected (60) | P | LMW |
| test_old_global_metadata_sha_field_rejected (131) | P | LMW |
| test_partial_relocation_cannot_rebind_workspace_member (136) | P | LMW |
| test_raw_nonsemantic_field_changes_receipt_not_authority (159) | P | LMW |
| test_raw_serialization_is_not_a_contract_authority (143) | P | LMW |
| test_relocation_does_not_authorize_package_edge_or_context_tamper (166) | P | LMW |
| test_relocation_preserves_contract_and_changes_raw_sha_receipt (120) | P | LMW |
| test_required_features_cannot_be_deleted_from_entire_contract_and_graph (46) | P | LMW |
| test_required_features_cannot_be_omitted_by_direct_consumer (52) | P | LMW |
| test_root_features_remain_exact_even_when_union_allows_extra (56) | P | LMW |
| test_storybook_adapter_edge_tamper_rejected (90) | P | LMW |
| test_storybook_adapter_metadata_features_tamper_rejected (80) | P | LMW |
| test_storybook_extra_missing_or_added_in_metadata_rejected (22) | P | LMW |
| test_unknown_resolved_consumer_feature_rejected (116) | P | LMW |

### scripts/testing/test_release_kuc_contract_v3.py::ForwarderBidirectionalSetTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_duplicate_kind_and_unknown_kind_or_target_reject (90) | P | LMW |
| test_extra_alias_edge_is_rejected_while_valid_edge_remains (65) | P | LMW |
| test_inactive_extra_forwarder_declaration_is_rejected (79) | P | LMW |
| test_unrelated_consumer_edge_to_forwarder_is_rejected (72) | P | LMW |
| test_unrelated_dependency_and_registry_edge_remain_allowed (108) | P | LMW |

### scripts/testing/test_release_kuc_contract_v3.py::HistoricalPathMetadataContractTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_cargo_canonical_req_matches_bare_manifest_triple (39) | P | LMW |
| test_different_canonical_path_requirement_rejects (43) | P | LMW |
| test_unsupported_path_requirement_rejects_explicitly (48) | P | LMW |

### scripts/testing/test_release_kuc_contract_v3.py::PathRequirementTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_canonical_forms (10) | P | LMW |
| test_unsupported_forms_reject (23) | P | LMW |

### scripts/testing/test_release_kuc_contract_v5.py::RelevantForwarderTests

| method (line) | 分類 | OS |
| --- | --- | --- |
| test_empty_extra_edge_to_forwarder_cannot_evaporate (22) | P | LMW |
| test_empty_replacement_edge_rejects (62) | P | LMW |
| test_known_alias_redirect_to_registry_without_path_rejects (73) | P | LMW |
| test_known_alias_redirect_with_empty_kinds_rejects (33) | P | LMW |
| test_single_edge_with_distinct_approved_kinds_remains_valid (56) | P | LMW |
| test_split_edges_same_alias_target_disjoint_kinds_reject (39) | P | LMW |
| test_unrelated_alias_is_scoped_per_consumer (80) | P | LMW |
| test_valid_declaration_plus_known_alias_redirect_rejects (66) | P | LMW |
| test_valid_edge_plus_known_alias_redirect_cannot_hide (27) | P | LMW |


## Resolver Normal Unit Domain N1/N2 Candidate (2026-10-24)

旧Gのnative backend positive/unsupported negative L/M/Wは旧policy値のまま不変。
新resolver G65件だけがPOSIX FD/cache/filesystem/実HOST上限のLinux/macOS unit義務。
M4件はmacOS限定unit契約。いずれもnative所有権/E2Eの達成ではない。
旧148はP79/G65/M4、新v4追加18はP18、合計166=P97/G65/M4。
訂正は元real-limit IDのPからGへの1件のみ。固定値の同ID置換・別ID追加はない。
通常入口は全旧discoverを全OSで保持し、新領域だけをrequired_osでexact dispatchする。
not_requiredは成功ではない。必須pair未完了/skip/非0/timeoutは失敗する。
Windows新P97件はresource/nice/POSIX setupなし、Linux162件/macOS166件はbyte同一有限capture。
HOST: nice19 CPU/wall180 NOFILE256 FSIZE128MiB。通常CI/native実行は未承認。

| Source ID | Classification | Required OS |
| --- | --- | --- |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests.test_F3_absence_exit0_never_retry_candidate | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests.test_F3_actual_capture_boundary_rejects_after_reap_swap | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests.test_F3_after_wait_checkpoint_reports_immutable_window | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests.test_F3_before_wait_swap_allowed_but_retained_at_exit | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests.test_F3_closed_before_after_reap_and_candidate | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests.test_F3_different_bytes_after_exit_never_candidate | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests.test_F3_nonzero_closes_window_no_candidate | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests.test_F3_partial_exit0_never_candidate | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests.test_F3_same_bytes_new_inode_after_exit_rejected | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests.test_F3_swap_between_fd_read_and_path_identity | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests.test_F3_symlink_rejected | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests.test_F2_after_reap_exception_requests_owned_stop | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests.test_F2_before_spawn_exception_starts_nothing | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests.test_F2_escaped_group_no_cargo_kill | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests.test_F2_fixed_watcher_consumes_request_before_completion | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests.test_F2_legacy_default_capture_ast_unchanged | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests.test_F2_raw_descriptor_exception_requests_owned_stop | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests.test_F2_reap_interrupted_records_pending_not_success | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests.test_F2_spawned_checkpoint_exception_no_cargo_kill | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests.test_F2_stop_failure_still_reaps_no_direct_signal | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests.test_F2_wait_signal_exception_owned_stop_grace_reap | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests.test_F3_wait_boundary_before_save_and_checkpoint | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::AdditionalBoundaryTests.test_byte_identical_capture | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::AdditionalBoundaryTests.test_freeze_extra_approval_rejected | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::AdditionalBoundaryTests.test_host_limits_are_real_not_self_reported | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::AdditionalBoundaryTests.test_old_removed_record_may_be_yanked_but_not_adopted | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::AdditionalBoundaryTests.test_postimages_compile_without_bytecode_or_execution | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::AdditionalBoundaryTests.test_review_extra_command_rejected | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::AdditionalBoundaryTests.test_unknown_operation_and_options_rejected_before_process | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CollectionUnitDataTests.test_callable_collect_fixed_six_and_provisional_only | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CollectionUnitDataTests.test_exclusive_no_retry_same_frame | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CollectionUnitDataTests.test_nonzero_update_stops_before_fetch | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CommandsTests.test_boolean_is_not_integer | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CommandsTests.test_dual_metadata | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CommandsTests.test_env_no_proxy_wrapper_token | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CommandsTests.test_fetch_locked_online_only | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CommandsTests.test_fixed_six | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CommandsTests.test_fixed_values | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CommandsTests.test_limits_no_waiver | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CommandsTests.test_no_command_or_mode_or_approval_backdoor | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CommandsTests.test_update_whole_lock | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CommandsTests.test_valid_before_only_plan | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CompatibilityTests.test_no_legacy_sdk_call_or_fake_success | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CompatibilityTests.test_no_new_five_controller_timeout_engine | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CompatibilityTests.test_old_adapter_core_methods_unchanged | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CompatibilityTests.test_old_measure_core_unchanged | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CompatibilityTests.test_owned_lifecycle_and_limits_reused | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CompatibilityTests.test_sdk_bootstrap_branch_and_raw_shape_preserved | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CompatibilityTests.test_sdk_exact10_not_expanded | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::CompatibilityTests.test_shared_private_wait_body_ast_equal | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_added_removed_registry | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_duplicate_edge | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_fifth_registry_change_is_provisional_not_rejected | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_git_edges_change_rejected | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_git_rev_change_rejected | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_known_checksum_version_missing_duplicate | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_known_four_exact | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_official_record | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_other_registry_rejected | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_partial_invalid_lock | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_registry_edge_change_retained | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests.test_sparse_cache_parsing | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasureTests.test_combined_growth | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasureTests.test_decrease_cannot_offset_other_root_growth | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasureTests.test_floor_and_unknown_bool_rejected | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasureTests.test_initial_absence_zero_only | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasureTests.test_registry_only_over_cap | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasureTests.test_resolver_native_record_raw_binding | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasureTests.test_root_identity_swap_rejected | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasureTests.test_single_du_fixed_in_source | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasureTests.test_target_only_over_cap | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasureTests.test_two_roots_single_du_parser | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasurementBudgetTests.test_D1_du_df_same_original_single_ceiling | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasurementBudgetTests.test_D1_measurement_after_df_audit_still_bounded | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasurementBudgetTests.test_D1_measurement_audit_cannot_extend_after_du | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::MeasurementBudgetTests.test_D1_measurement_failure_write_not_success | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::NormalFixtureCompatibilityTests.test_new_loader_pin_self_consistency | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::NormalFixtureCompatibilityTests.test_old_fixture_bytes_and_graph_pins_unchanged | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::NormalFixtureCompatibilityTests.test_sdk_exact10_separate_resolver_exact5 | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::NormalFixtureCompatibilityTests.test_tampered_resolver_rejected | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::NormalFixtureCompatibilityTests.test_unknown_source_controller_rejected | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::OwnedHelperTests.test_F1_actual_owned_helper_raw_ignores_bad_cache | M | macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::OwnedHelperTests.test_F1_owned_helper_changed_rejected_before_exec | M | macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::OwnedHelperTests.test_F2_descendant_residual_is_pending_no_extra_kill | M | macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::OwnedHelperTests.test_F2_old_helper_stop_targets_only_original_timeout | M | macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ProcessUnitDataTests.test_nonzero_incomplete_wrong_command_env_cwd_group | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ProcessUnitDataTests.test_process_fixture_authentication_not_provenance | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ProcessUnitDataTests.test_real_capture_is_callable_fixed_path_not_fixture_executable | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_after_measurement_uses_original_deadline | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_audit_failure_not_success | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_auth_failure_does_not_execute_import | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_budget_before_auth_import_body_audit | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_cumulative_not_per_phase | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_exact_one_second_rejected | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_existing_mechanism_ast_identical | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_failure_write_does_not_reopen_budget | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_import_failure_does_not_publish | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_no_sdk_budget_import_or_second_call | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_once_start_no_extension | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_slow_audit_write_times_out | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_slow_body_times_out | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_slow_full_auth_times_out_before_import | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_slow_retained_import_times_out_before_body | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests.test_D1_stop_request_before_completion_and_publication | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::RawClosureTests.test_F1_all_authenticated_before_initializer | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::RawClosureTests.test_F1_cache_initializer | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::RawClosureTests.test_F1_owned_helper_cache | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::RawClosureTests.test_F1_preloaded_module_rejected | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::RawClosureTests.test_F1_real_adapter_relative_io_closure_uses_retained_raw | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::RawClosureTests.test_F1_retained_raw_not_second_path_import | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::RawClosureTests.test_F1_sdk_initializer | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::RawClosureTests.test_F1_timestamp_badpyc | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::RawClosureTests.test_F1_uncheckedhash_badpyc | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::RawClosureTests.test_F1_unreviewed_initializer_rejected | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_access_time_is_not_content_mutation | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_depth | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_descriptor_extra_key | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_descriptor_same_bytes | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_duplicate | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_exclusive_write | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_integer_overflow | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_json_byte_cap | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_nonfinite | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_nul | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_object_extra | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_parent_symlink | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests.test_symlink | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_cleanup_failed_never_resolved | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_finalized_full_summary_required | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_group_residual | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_group_scan_failure | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_postflight_failed | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_postflight_result_missing | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_ps_failure | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_success_dispatch_only_final_cleanup_success_branch | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_summary_component_missing | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_summary_duplicate_rejected | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_summary_missing | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests.test_F4_summary_save_failure | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::WindowTests.test_before_changed_rejected | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::WindowTests.test_before_only_no_after_contract | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::WindowTests.test_closed_invalid_window_rejected | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::WindowTests.test_config_created_rejected | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::WindowTests.test_fetch_metadata_lock_immutable | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::WindowTests.test_identical_bytes_different_inode_rejected | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::WindowTests.test_source_set_deleted_type_added | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::WindowTests.test_update_window_allows_partial_or_absent | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_guard.py::WindowTests.test_wrong_run_window_rejected | G | linux,macos |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_audit_failure_output_expires_at_original_deadline | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_auth_failure_output_expires_at_original_deadline | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_exact_deadline_has_no_error_output | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_expiry_after_measurement_skips_failure_output | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_expiry_cumulative_auth_import_body | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_expiry_during_audit_skips_failure_output | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_expiry_during_auth_skips_failure_output | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_expiry_during_body_skips_failure_output | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_expiry_during_retained_import_skips_failure_output | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_failure_format_expiry_has_no_output | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_import_failure_output_expires_at_original_deadline | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_negative_v3_error_output_expiry_escapes_boundary | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_negative_v3_exhausted_alarm_attempts_failure_output | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_outer_timeout_handler_is_only_immediate_nonzero_exit | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_predeadline_failure_keeps_nonzero_diagnostic | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_stub_consumes_before_exception_and_never_refires | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_stub_rejects_rearm_after_consumption | P | linux,macos,windows |
| scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests.test_D1_success_does_not_hard_exit_or_write | P | linux,macos,windows |


## Resolver and Normal Dispatcher Classification Rows (2026-10-24)

新resolverは既存のPOSIX filesystem/FD/cache/実HOST上限契約に従い、GをLinux/macOS positive、Windowsはrequired外とする。これは旧Gのnative backend unsupported-negative契約とは別domainである。旧Gは引き続きLinux/Windows positive、macOS negative。normal dispatcher 26件は既存の全OS discovery/policy契約に従う。分類とOSは現行policyの値を個別に照合した。

### scripts/testing/git_object_sdk/test_resolver_capture_io.py::BoundaryTests

| Test | Classification | OS |
| --- | --- | --- |
| test_F3_absence_exit0_never_retry_candidate (143) | G | L,M |
| test_F3_actual_capture_boundary_rejects_after_reap_swap (186) | G | L,M |
| test_F3_after_wait_checkpoint_reports_immutable_window (124) | G | L,M |
| test_F3_before_wait_swap_allowed_but_retained_at_exit (189) | G | L,M |
| test_F3_closed_before_after_reap_and_candidate (117) | G | L,M |
| test_F3_different_bytes_after_exit_never_candidate (136) | G | L,M |
| test_F3_nonzero_closes_window_no_candidate (158) | G | L,M |
| test_F3_partial_exit0_never_candidate (151) | G | L,M |
| test_F3_same_bytes_new_inode_after_exit_rejected (130) | G | L,M |
| test_F3_swap_between_fd_read_and_path_identity (164) | G | L,M |
| test_F3_symlink_rejected (180) | G | L,M |

### scripts/testing/git_object_sdk/test_resolver_capture_io.py::CaptureTests

| Test | Classification | OS |
| --- | --- | --- |
| test_F2_after_reap_exception_requests_owned_stop (78) | G | L,M |
| test_F2_before_spawn_exception_starts_nothing (73) | G | L,M |
| test_F2_escaped_group_no_cargo_kill (61) | G | L,M |
| test_F2_fixed_watcher_consumes_request_before_completion (101) | G | L,M |
| test_F2_legacy_default_capture_ast_unchanged (108) | G | L,M |
| test_F2_raw_descriptor_exception_requests_owned_stop (87) | G | L,M |
| test_F2_reap_interrupted_records_pending_not_success (92) | G | L,M |
| test_F2_spawned_checkpoint_exception_no_cargo_kill (43) | G | L,M |
| test_F2_stop_failure_still_reaps_no_direct_signal (66) | G | L,M |
| test_F2_wait_signal_exception_owned_stop_grace_reap (55) | G | L,M |
| test_F3_wait_boundary_before_save_and_checkpoint (104) | G | L,M |

### scripts/testing/git_object_sdk/test_resolver_guard.py::AdditionalBoundaryTests

| Test | Classification | OS |
| --- | --- | --- |
| test_byte_identical_capture (62) | P | L,M,W |
| test_freeze_extra_approval_rejected (50) | P | L,M,W |
| test_host_limits_are_real_not_self_reported (68) | G | L,M |
| test_old_removed_record_may_be_yanked_but_not_adopted (43) | P | L,M,W |
| test_postimages_compile_without_bytecode_or_execution (58) | P | L,M,W |
| test_review_extra_command_rejected (54) | P | L,M,W |
| test_unknown_operation_and_options_rejected_before_process (36) | P | L,M,W |

### scripts/testing/git_object_sdk/test_resolver_guard.py::CollectionUnitDataTests

| Test | Classification | OS |
| --- | --- | --- |
| test_callable_collect_fixed_six_and_provisional_only (102) | G | L,M |
| test_exclusive_no_retry_same_frame (120) | G | L,M |
| test_nonzero_update_stops_before_fetch (112) | G | L,M |

### scripts/testing/git_object_sdk/test_resolver_guard.py::CommandsTests

| Test | Classification | OS |
| --- | --- | --- |
| test_boolean_is_not_integer (102) | P | L,M,W |
| test_dual_metadata (65) | P | L,M,W |
| test_env_no_proxy_wrapper_token (108) | P | L,M,W |
| test_fetch_locked_online_only (59) | P | L,M,W |
| test_fixed_six (49) | P | L,M,W |
| test_fixed_values (87) | P | L,M,W |
| test_limits_no_waiver (94) | P | L,M,W |
| test_no_command_or_mode_or_approval_backdoor (80) | P | L,M,W |
| test_update_whole_lock (53) | P | L,M,W |
| test_valid_before_only_plan (75) | P | L,M,W |

### scripts/testing/git_object_sdk/test_resolver_guard.py::CompatibilityTests

| Test | Classification | OS |
| --- | --- | --- |
| test_no_legacy_sdk_call_or_fake_success (86) | P | L,M,W |
| test_no_new_five_controller_timeout_engine (94) | P | L,M,W |
| test_old_adapter_core_methods_unchanged (39) | P | L,M,W |
| test_old_measure_core_unchanged (47) | P | L,M,W |
| test_owned_lifecycle_and_limits_reused (75) | P | L,M,W |
| test_sdk_bootstrap_branch_and_raw_shape_preserved (61) | P | L,M,W |
| test_sdk_exact10_not_expanded (52) | P | L,M,W |
| test_shared_private_wait_body_ast_equal (68) | P | L,M,W |

### scripts/testing/git_object_sdk/test_resolver_guard.py::DiffTests

| Test | Classification | OS |
| --- | --- | --- |
| test_added_removed_registry (48) | P | L,M,W |
| test_duplicate_edge (88) | P | L,M,W |
| test_fifth_registry_change_is_provisional_not_rejected (42) | P | L,M,W |
| test_git_edges_change_rejected (65) | P | L,M,W |
| test_git_rev_change_rejected (59) | P | L,M,W |
| test_known_checksum_version_missing_duplicate (74) | P | L,M,W |
| test_known_four_exact (36) | P | L,M,W |
| test_official_record (97) | P | L,M,W |
| test_other_registry_rejected (70) | P | L,M,W |
| test_partial_invalid_lock (92) | P | L,M,W |
| test_registry_edge_change_retained (53) | P | L,M,W |
| test_sparse_cache_parsing (104) | P | L,M,W |

### scripts/testing/git_object_sdk/test_resolver_guard.py::MeasureTests

| Test | Classification | OS |
| --- | --- | --- |
| test_combined_growth (66) | P | L,M,W |
| test_decrease_cannot_offset_other_root_growth (69) | P | L,M,W |
| test_floor_and_unknown_bool_rejected (81) | P | L,M,W |
| test_initial_absence_zero_only (90) | P | L,M,W |
| test_registry_only_over_cap (73) | P | L,M,W |
| test_resolver_native_record_raw_binding (94) | P | L,M,W |
| test_root_identity_swap_rejected (86) | P | L,M,W |
| test_single_du_fixed_in_source (45) | P | L,M,W |
| test_target_only_over_cap (77) | P | L,M,W |
| test_two_roots_single_du_parser (37) | P | L,M,W |

### scripts/testing/git_object_sdk/test_resolver_guard.py::MeasurementBudgetTests

| Test | Classification | OS |
| --- | --- | --- |
| test_D1_du_df_same_original_single_ceiling (135) | P | L,M,W |
| test_D1_measurement_after_df_audit_still_bounded (143) | P | L,M,W |
| test_D1_measurement_audit_cannot_extend_after_du (139) | P | L,M,W |
| test_D1_measurement_failure_write_not_success (147) | P | L,M,W |

### scripts/testing/git_object_sdk/test_resolver_guard.py::NormalFixtureCompatibilityTests

| Test | Classification | OS |
| --- | --- | --- |
| test_new_loader_pin_self_consistency (146) | P | L,M,W |
| test_old_fixture_bytes_and_graph_pins_unchanged (137) | P | L,M,W |
| test_sdk_exact10_separate_resolver_exact5 (121) | P | L,M,W |
| test_tampered_resolver_rejected (132) | P | L,M,W |
| test_unknown_source_controller_rejected (127) | P | L,M,W |

### scripts/testing/git_object_sdk/test_resolver_guard.py::OwnedHelperTests

| Test | Classification | OS |
| --- | --- | --- |
| test_F1_actual_owned_helper_raw_ignores_bad_cache (52) | M | M |
| test_F1_owned_helper_changed_rejected_before_exec (57) | M | M |
| test_F2_descendant_residual_is_pending_no_extra_kill (75) | M | M |
| test_F2_old_helper_stop_targets_only_original_timeout (62) | M | M |

### scripts/testing/git_object_sdk/test_resolver_guard.py::ProcessUnitDataTests

| Test | Classification | OS |
| --- | --- | --- |
| test_nonzero_incomplete_wrong_command_env_cwd_group (91) | G | L,M |
| test_process_fixture_authentication_not_provenance (86) | G | L,M |
| test_real_capture_is_callable_fixed_path_not_fixture_executable (101) | G | L,M |

### scripts/testing/git_object_sdk/test_resolver_guard.py::PublicationBudgetTests

| Test | Classification | OS |
| --- | --- | --- |
| test_D1_after_measurement_uses_original_deadline (82) | P | L,M,W |
| test_D1_audit_failure_not_success (113) | P | L,M,W |
| test_D1_auth_failure_does_not_execute_import (103) | P | L,M,W |
| test_D1_budget_before_auth_import_body_audit (62) | P | L,M,W |
| test_D1_cumulative_not_per_phase (90) | P | L,M,W |
| test_D1_exact_one_second_rejected (94) | P | L,M,W |
| test_D1_existing_mechanism_ast_identical (132) | P | L,M,W |
| test_D1_failure_write_does_not_reopen_budget (117) | P | L,M,W |
| test_D1_import_failure_does_not_publish (108) | P | L,M,W |
| test_D1_no_sdk_budget_import_or_second_call (143) | P | L,M,W |
| test_D1_once_start_no_extension (98) | P | L,M,W |
| test_D1_slow_audit_write_times_out (86) | P | L,M,W |
| test_D1_slow_body_times_out (78) | P | L,M,W |
| test_D1_slow_full_auth_times_out_before_import (68) | P | L,M,W |
| test_D1_slow_retained_import_times_out_before_body (73) | P | L,M,W |
| test_D1_stop_request_before_completion_and_publication (150) | P | L,M,W |

### scripts/testing/git_object_sdk/test_resolver_guard.py::RawClosureTests

| Test | Classification | OS |
| --- | --- | --- |
| test_F1_all_authenticated_before_initializer (107) | G | L,M |
| test_F1_cache_initializer (98) | G | L,M |
| test_F1_owned_helper_cache (104) | G | L,M |
| test_F1_preloaded_module_rejected (118) | G | L,M |
| test_F1_real_adapter_relative_io_closure_uses_retained_raw (128) | G | L,M |
| test_F1_retained_raw_not_second_path_import (113) | G | L,M |
| test_F1_sdk_initializer (101) | G | L,M |
| test_F1_timestamp_badpyc (92) | G | L,M |
| test_F1_uncheckedhash_badpyc (95) | G | L,M |
| test_F1_unreviewed_initializer_rejected (123) | G | L,M |

### scripts/testing/git_object_sdk/test_resolver_guard.py::SchemaTests

| Test | Classification | OS |
| --- | --- | --- |
| test_access_time_is_not_content_mutation (87) | G | L,M |
| test_depth (45) | P | L,M,W |
| test_descriptor_extra_key (53) | P | L,M,W |
| test_descriptor_same_bytes (57) | G | L,M |
| test_duplicate (32) | P | L,M,W |
| test_exclusive_write (81) | G | L,M |
| test_integer_overflow (41) | P | L,M,W |
| test_json_byte_cap (49) | P | L,M,W |
| test_nonfinite (36) | P | L,M,W |
| test_nul (94) | P | L,M,W |
| test_object_extra (100) | P | L,M,W |
| test_parent_symlink (72) | G | L,M |
| test_symlink (65) | G | L,M |

### scripts/testing/git_object_sdk/test_resolver_guard.py::ShellTests

| Test | Classification | OS |
| --- | --- | --- |
| test_F4_cleanup_failed_never_resolved (98) | G | L,M |
| test_F4_finalized_full_summary_required (57) | G | L,M |
| test_F4_group_residual (110) | G | L,M |
| test_F4_group_scan_failure (67) | G | L,M |
| test_F4_postflight_failed (93) | G | L,M |
| test_F4_postflight_result_missing (87) | G | L,M |
| test_F4_ps_failure (60) | G | L,M |
| test_F4_success_dispatch_only_final_cleanup_success_branch (121) | G | L,M |
| test_F4_summary_component_missing (104) | G | L,M |
| test_F4_summary_duplicate_rejected (115) | G | L,M |
| test_F4_summary_missing (81) | G | L,M |
| test_F4_summary_save_failure (74) | G | L,M |

### scripts/testing/git_object_sdk/test_resolver_guard.py::WindowTests

| Test | Classification | OS |
| --- | --- | --- |
| test_before_changed_rejected (61) | G | L,M |
| test_before_only_no_after_contract (57) | G | L,M |
| test_closed_invalid_window_rejected (73) | G | L,M |
| test_config_created_rejected (125) | G | L,M |
| test_fetch_metadata_lock_immutable (94) | G | L,M |
| test_identical_bytes_different_inode_rejected (101) | G | L,M |
| test_source_set_deleted_type_added (109) | G | L,M |
| test_update_window_allows_partial_or_absent (66) | G | L,M |
| test_wrong_run_window_rejected (79) | G | L,M |

### scripts/testing/git_object_sdk/test_resolver_zexpiry.py::ExpiryBoundaryTests

| Test | Classification | OS |
| --- | --- | --- |
| test_D1_audit_failure_output_expires_at_original_deadline (124) | P | L,M,W |
| test_D1_auth_failure_output_expires_at_original_deadline (118) | P | L,M,W |
| test_D1_exact_deadline_has_no_error_output (115) | P | L,M,W |
| test_D1_expiry_after_measurement_skips_failure_output (106) | P | L,M,W |
| test_D1_expiry_cumulative_auth_import_body (112) | P | L,M,W |
| test_D1_expiry_during_audit_skips_failure_output (109) | P | L,M,W |
| test_D1_expiry_during_auth_skips_failure_output (97) | P | L,M,W |
| test_D1_expiry_during_body_skips_failure_output (103) | P | L,M,W |
| test_D1_expiry_during_retained_import_skips_failure_output (100) | P | L,M,W |
| test_D1_failure_format_expiry_has_no_output (127) | P | L,M,W |
| test_D1_import_failure_output_expires_at_original_deadline (121) | P | L,M,W |
| test_D1_negative_v3_error_output_expiry_escapes_boundary (185) | P | L,M,W |
| test_D1_negative_v3_exhausted_alarm_attempts_failure_output (179) | P | L,M,W |
| test_D1_outer_timeout_handler_is_only_immediate_nonzero_exit (163) | P | L,M,W |
| test_D1_predeadline_failure_keeps_nonzero_diagnostic (130) | P | L,M,W |
| test_D1_stub_consumes_before_exception_and_never_refires (142) | P | L,M,W |
| test_D1_stub_rejects_rearm_after_consumption (155) | P | L,M,W |
| test_D1_success_does_not_hard_exit_or_write (137) | P | L,M,W |

### scripts/testing/test_normal_unit_dispatch.py::NormalDispatchTests

| Test | Classification | OS |
| --- | --- | --- |
| test_all_three_os_keep_every_old_discovered_case (17) | P | L,M,W |
| test_capture_cap_failure_does_not_launch (139) | P | L,M,W |
| test_duplicate_completed_pair_is_fatal (80) | P | L,M,W |
| test_duplicate_discovered_id_is_fatal (44) | P | L,M,W |
| test_exact_completed_pair_domain_passes (93) | P | L,M,W |
| test_foreign_completed_pair_is_not_a_pass (86) | P | L,M,W |
| test_incomplete_or_skipped_execution_cannot_make_a_receipt (159) | P | L,M,W |
| test_linux_and_macos_execute_all_declared_pairs (30) | P | L,M,W |
| test_missing_completed_pair_is_fatal (75) | P | L,M,W |
| test_missing_discovered_id_is_fatal (39) | P | L,M,W |
| test_normal_entry_is_connected_without_native_changes (183) | P | L,M,W |
| test_only_original_limit_classification_changes_in_old148 (107) | P | L,M,W |
| test_policy_union_missing_is_fatal (54) | P | L,M,W |
| test_posix_cap_api_failure_prevents_exec (147) | P | L,M,W |
| test_posix_nonzero_propagates_and_capture_is_identical (131) | P | L,M,W |
| test_posix_setup_keeps_every_original_cap_before_exec (150) | P | L,M,W |
| test_posix_timeout_exit_is_not_success (153) | P | L,M,W |
| test_real_limit_case_has_no_fixed_value_override (97) | P | L,M,W |
| test_skip_or_expected_failure_declaration_is_fatal (67) | P | L,M,W |
| test_unknown_discovered_id_is_fatal (49) | P | L,M,W |
| test_unknown_os_is_fatal (35) | P | L,M,W |
| test_unknown_required_os_and_duplicate_pair_are_fatal (59) | P | L,M,W |
| test_windows_kill_failure_still_reaps_and_fails (173) | P | L,M,W |
| test_windows_launch_never_reads_posix_capture (116) | P | L,M,W |
| test_windows_runs_all_portable_and_no_foreign_setup (24) | P | L,M,W |
| test_windows_timeout_kills_and_reaps_only_own_child (128) | P | L,M,W |

# Relevant Git combined normal candidate

Candidate only; independent High and parent freeze required. No OS/native/release acceptance.

ALL3 v2: fixture initial reads authenticate portable raw bytes; production NOFOLLOW is unchanged.
Builder17 remains P13/X3/M1; no Windows execution is claimed.
Parent captures retained old724/source17 first, then adopts manifests and current admission.
Only after all writers finish, seal produces CURRENT-SOURCE.json outside the source closure,
binding freshly observed full source, current admission, and candidate-input-observation.
Seal and verify enforce physical exact15 and exact SDK/artifact paths, excluding only PIN-MANIFEST.json.
No legacy469 map is a current mandatory input. Historical old-lock/source17/v5 remain mandatory.
All closure and current-source checks precede attempt creation; real prepare was not run here.
Tracked internal aliases are separate parent work; base helper H and guard G remain unchanged.
Final helper/guard integration requires a new complete hashDAG, freeze, and independent High review.

### scripts/testing/git_object_sdk/test_frame_builder.py::ReviewSchema

| Test | Classification | OS |
| --- | --- | --- |
| test_duplicate_replacement_rejected (107) | P | L,M,W |
| test_every_parent_observation_required_key_and_unknown_key (41) | P | L,M,W |
| test_every_replacement_required_key (54) | P | L,M,W |
| test_every_top_level_required_key_and_unknown_key (30) | P | L,M,W |
| test_implementation_changed_and_controller_missing (89) | P | L,M,W |
| test_observation_semantic_mutations (76) | P | L,M,W |
| test_official_old_new_and_checksum_revalidated (99) | P | L,M,W |
| test_parent_builder_through_real_prepare_and_verify_in_memory_only (113) | X | L,M |
| test_real_validate_review_accepts_complete_schema (21) | P | L,M,W |
| test_semantic_mutations_rejected (65) | P | L,M,W |
### scripts/testing/git_object_sdk/test_frame_builder.py::Safety

| Test | Classification | OS |
| --- | --- | --- |
| test_builder_only_uses_prepare_and_verify_not_consumption_or_cargo (147) | P | L,M,W |
| test_fixed_absent_is_allowed_existing_and_dangling_symlink_rejected (129) | P | L,M,W |
| test_foreign_positive_and_unknown_yield_own (165) | P | L,M,W |
| test_limits_are_unchanged (157) | P | L,M,W |
| test_parent_preconditions_fail_before_any_mkdir (138) | X | L,M |
| test_real_tool_descriptors_and_runtime_hash_revalidation (119) | M | M |
| test_resource_failure_precedes_write (177) | X | L,M |
### scripts/testing/git_object_sdk/test_frame_builder_repair.py::ClosedWorldAndSource

| Test | Classification | OS |
| --- | --- | --- |
| test_added_artifact_after_seal_rejected (105) | P | L,M,W |
| test_added_bytecode_is_not_silently_excluded (111) | P | L,M,W |
| test_added_sdk_file_after_seal_rejected (87) | P | L,M,W |
| test_current_admission_tamper_rejected_even_when_source_is_rebound (159) | P | L,M,W |
| test_current_manifest_tamper_rejected (138) | P | L,M,W |
| test_current_source_tamper_rejected (153) | P | L,M,W |
| test_extra_controller_after_seal_rejected (76) | P | L,M,W |
| test_extra_controller_before_seal_rejected_without_output (70) | P | L,M,W |
| test_input_snapshot_tamper_rejected (147) | P | L,M,W |
| test_mismatched_admission_refused_at_seal (167) | P | L,M,W |
| test_missing_artifact_after_seal_rejected (117) | P | L,M,W |
| test_missing_controller_after_seal_rejected (99) | P | L,M,W |
| test_missing_controller_at_seal_rejected (82) | P | L,M,W |
| test_missing_sdk_file_after_seal_rejected (93) | P | L,M,W |
| test_modified_artifact_after_seal_rejected (129) | P | L,M,W |
| test_modified_sdk_after_seal_rejected (123) | P | L,M,W |
| test_old469_absent_current_manifest_is_fresh_and_non_circular (135) | P | L,M,W |
| test_rebound_current_manifest_still_requires_actual_source_match (144) | P | L,M,W |
| test_seal_verify_exact15_and_only_pin_manifest_excluded (60) | P | L,M,W |
| test_verification_precedes_attempt_mkdir_in_parent (173) | P | L,M,W |

### scripts/testing/git_object_sdk/test_frame_builder_repair.py::ParentBeforeAttempt

| Test | Classification | OS |
| --- | --- | --- |
| test_current_source_tamper_refuses_parent_before_any_mkdir (185) | X | L,M |

### scripts/testing/git_object_sdk/test_frame_builder_repair.py::PortableInitialInputs

| Test | Classification | OS |
| --- | --- | --- |
| test_initial_fixture_tamper_rejected_by_sha_authentication (30) | P | L,M,W |
| test_original_schema_setup_never_calls_initial_strict_read_or_load (17) | P | L,M,W |
| test_setup_and_initial_reader_have_no_posix_attribute_dependency (35) | P | L,M,W |

### scripts/testing/git_object_sdk/test_relevant_git_scope.py::PureUnitDoubles

| Test | Classification | OS |
| --- | --- | --- |
| test_builder_postimage_all_signature_callers_and_no_other_edits (159) | P | L,M,W |
| test_guard_loads_exact_pinned_library_raw_without_ambient_import (144) | X | L,M |
| test_guard_rejects_nonold_lock_before_loading_helper (141) | P | L,M,W |
| test_helper_load_budget_starts_before_retained_read_unit_double (150) | P | L,M,W |
| test_local_git_deadline_kills_and_reaps_only_owned_child_unit_double (153) | X | L,M |
| test_resource_limits_are_active (162) | X | L,M |
| test_root_old724_exact_four_git_sources_and_registry_resvg (125) | P | L,M,W |
| test_second_observation_change_is_fail_closed_unit_double (135) | P | L,M,W |
| test_streamed_stdout_and_stderr_cap_before_allocation_unit_double (138) | X | L,M |
| test_tampered_helper_rejected_before_compile_body_or_io_unit_double (147) | P | L,M,W |
| test_unchanged_guard_constants_functions_and_explicit_frozen_callers (156) | P | L,M,W |
| test_unsupported_or_mutable_revision_query_rejected (128) | P | L,M,W |

### scripts/testing/git_object_sdk/test_relevant_git_scope.py::RealGitFixtures

| Test | Classification | OS |
| --- | --- | --- |
| test_all_four_identities_and_registry_resvg_not_selected (37) | X | L,M |
| test_alternate_cycle_rejected (103) | X | L,M |
| test_alternate_escape_rejected (100) | X | L,M |
| test_commit_object_hash_tamper (76) | X | L,M |
| test_committed_symlink_cannot_be_substituted_with_regular_file (109) | X | L,M |
| test_config_include_and_promisor_rejected (94) | X | L,M |
| test_database_blob_object_tamper_rejected (82) | X | L,M |
| test_database_missing_selected_commit (73) | X | L,M |
| test_duplicate_cache_group_rejected (49) | X | L,M |
| test_duplicate_selected_commit_rejected (46) | X | L,M |
| test_file_tamper_between_observations_rejected (91) | X | L,M |
| test_frozen_inventory_detects_admin_and_untracked_changes (118) | X | L,M |
| test_gitfile_and_common_admin_are_authenticated (106) | X | L,M |
| test_missing_pointer_rejected (112) | X | L,M |
| test_missing_selected_commit (43) | X | L,M |
| test_missing_selected_group (115) | X | L,M |
| test_mutable_head_rejected (52) | X | L,M |
| test_other_revision_in_same_group_symlink_tree_never_opened (88) | X | L,M |
| test_real_git_output_cap_is_streamed (85) | X | L,M |
| test_selected_admin_symlink_rejected (67) | X | L,M |
| test_selected_checkout_symlink_rejected (64) | X | L,M |
| test_selected_directory_symlink_rejected (61) | X | L,M |
| test_selected_origin_identity_mismatch (70) | X | L,M |
| test_selected_source_symlink_rejected (58) | X | L,M |
| test_shared_object_store_is_authenticated (97) | X | L,M |
| test_tree_object_hash_tamper (79) | X | L,M |
| test_uncommitted_selected_source_tamper (55) | X | L,M |
| test_unrelated_source_and_directory_symlinks_never_opened (40) | X | L,M |

### scripts/testing/test_relevant_git_dispatch.py::RelevantDispatchTests

| Test | Classification | OS |
| --- | --- | --- |
| test_builder_durable_root_and_ignored_output_are_separate (121) | P | L,M,W |
| test_builder_macos_plan_retains_all_original_seventeen (148) | P | L,M,W |
| test_builder_windows_plan_excludes_posix_and_actual_tools (141) | P | L,M,W |
| test_capture_failure_propagates (107) | P | L,M,W |
| test_capture_identity_failure_never_launches (100) | P | L,M,W |
| test_duplicate_id_rejected (40) | P | L,M,W |
| test_duplicate_pair_rejected (79) | P | L,M,W |
| test_exact_pairs_pass (68) | P | L,M,W |
| test_expected_failure_rejected (63) | P | L,M,W |
| test_failed_child_rejected (93) | P | L,M,W |
| test_foreign_pair_is_not_pass (86) | P | L,M,W |
| test_missing_id_rejected (35) | P | L,M,W |
| test_missing_pair_rejected (72) | P | L,M,W |
| test_new_normal_modules_have_no_import_time_audit_resource_or_fixture (153) | P | L,M,W |
| test_skip_rejected (58) | P | L,M,W |
| test_split_preserves_old166_and_old_suite (17) | P | L,M,W |
| test_unsupported_os_rejected (45) | P | L,M,W |
| test_windows_launcher_never_reads_posix_capture (113) | P | L,M,W |
| test_windows_plan_is_eight_not_forty (28) | P | L,M,W |
| test_wrong_class_count_rejected (49) | P | L,M,W |

# Final combined tracked-link candidate

Candidate only; final independent High and actual adoption pending.

Sealed exactN retains the original23 name subset plus fixed additional definitions; authenticated normal40 fixtures, real Git, X/LM. Windows not required, never POSIX launch.

Old166/425, old40/88 and builder17/46 domains remain distinct; ALL3 repair24 remains additive.

Current H=678236dfa4a3629f6a0b79603cecc824fac95e596554550b5d2652b383c4f43f; G=5c11d31a88adf92689255c865f7abe184040618974e6feae94e99df4a2dfe482.

Historical old63 evidence means real51/pure12, not all real; superseded by parent-component correction.

Historical v5/data/graph/preimages are unchanged. Current v6/normal/builder pins form an acyclic DAG.

The CURRENT-SOURCE manifest is outside source closure; exact15 and full SDK/artifact seal remain mandatory.

### scripts/testing/git_object_sdk/test_tracked_links.py::ParentLinkFixtures

actual tiny Git and symlink mutation.

| Test | Classification | OS |
| --- | --- | --- |
| test_actual_untracked_directory_prefix_cannot_be_eliminated (147) | X | L,M |
| test_escape_then_reentry_still_rejected (159) | X | L,M |
| test_exact_root_boundary_directory_target (133) | X | L,M |
| test_exact_root_boundary_then_forward (136) | X | L,M |
| test_missing_prefix_cannot_be_lexically_eliminated (142) | X | L,M |
| test_one_above_root_rejected_at_each_depth (166) | X | L,M |
| test_parent_directory_target (127) | X | L,M |
| test_parent_executable_mode_tamper_rejected (184) | X | L,M |
| test_parent_files_license_and_readme (124) | X | L,M |
| test_parent_target_and_link_second_observation_identity (187) | X | L,M |
| test_parent_target_bytes_tamper_rejected (178) | X | L,M |
| test_parent_target_objects_authenticated_in_both_stores (192) | X | L,M |
| test_parent_tree_descendant_tamper_rejected (181) | X | L,M |
| test_popped_tracked_tree_alias_after_source_checks (175) | X | L,M |
| test_popped_tracked_tree_missing_after_source_checks (172) | X | L,M |
| test_regular_file_prefix_cannot_be_eliminated (156) | X | L,M |
| test_repeated_authenticated_push_pop (139) | X | L,M |
| test_sibling_code_two_parent_components (130) | X | L,M |
| test_tracked_alias_prefix_cannot_be_eliminated (150) | X | L,M |
| test_untracked_alias_prefix_cannot_be_eliminated (153) | X | L,M |

### scripts/testing/git_object_sdk/test_tracked_links.py::TrackedLinkFixtures

actual tiny Git and symlink mutation.

| Test | Classification | OS |
| --- | --- | --- |
| test_absolute_parent_admin_dot_and_empty_components_rejected (48) | X | L,M |
| test_admin_and_store_still_strict_before_alias (96) | X | L,M |
| test_alias_does_not_allow_untracked_link (93) | X | L,M |
| test_authorized_src_parent_target_has_full_proof (54) | X | L,M |
| test_committed_file_alias_target_bytes_not_waived (42) | X | L,M |
| test_committed_target_bytes_not_waived_by_tree_alias (39) | X | L,M |
| test_direct_chain_and_cycle_rejected (65) | X | L,M |
| test_executable_target_mode_still_authenticated (90) | X | L,M |
| test_generic_file_tree_and_nested_alias_records (28) | X | L,M |
| test_intermediate_alias_chain_rejected (70) | X | L,M |
| test_link_blob_must_match_raw_readlink (45) | X | L,M |
| test_link_blob_objects_authenticated_in_both_stores (101) | X | L,M |
| test_link_bytes_changed_between_observations (118) | X | L,M |
| test_link_identity_only_replacement_between_observations (106) | X | L,M |
| test_missing_actual_tracked_targets_rejected (82) | X | L,M |
| test_missing_and_untracked_targets_rejected (57) | X | L,M |
| test_missing_link_rejected (79) | X | L,M |
| test_target_bytes_changed_between_observations (115) | X | L,M |
| test_target_file_identity_only_replacement_between_observations (109) | X | L,M |
| test_target_substituted_with_symlink_rejected (73) | X | L,M |
| test_target_tree_identity_only_replacement_between_observations (112) | X | L,M |
| test_target_tree_substituted_with_outside_link_rejected (76) | X | L,M |
| test_tracked_tree_alias_cannot_be_substituted_with_directory (87) | X | L,M |
| test_untracked_tree_target_rejected (62) | X | L,M |

### scripts/testing/test_tracked_link_dispatch.py::TrackedDispatchTests

dispatcher contract unit, no real Git.

| Test | Classification | OS |
| --- | --- | --- |
| test_added_definition_is_selected_not_discarded (69) | P | L,M,W |
| test_completed_missing_extra_duplicate_foreign_rejected (99) | P | L,M,W |
| test_completed_pairs_exact (95) | P | L,M,W |
| test_discovery_no_fixture_resource_audit_or_inherited_tests (177) | P | L,M,W |
| test_duplicate_id_rejected (44) | P | L,M,W |
| test_exact23_x_lm_preserves_old_domains (15) | P | L,M,W |
| test_expected_failure_rejected (59) | P | L,M,W |
| test_extra_id_rejected (39) | P | L,M,W |
| test_missing_id_rejected (34) | P | L,M,W |
| test_policy_domain_cannot_be_widened (64) | P | L,M,W |
| test_posix_domain_launch_and_pair_verification (142) | P | L,M,W |
| test_posix_launch_uses_independent_module_and_result (148) | P | L,M,W |
| test_real_main_connects_new_domain (160) | P | L,M,W |
| test_real_main_routes_sealed_plan_on_posix_and_windows (169) | P | L,M,W |
| test_sealed_domain_tamper_rejected (90) | P | L,M,W |
| test_skip_rejected (54) | P | L,M,W |
| test_skip_result_rejected (116) | P | L,M,W |
| test_windows_all23_not_required (27) | P | L,M,W |
| test_windows_child_refuses_before_discovery (123) | P | L,M,W |
| test_windows_foreign_plan_refused_before_body (154) | P | L,M,W |
| test_windows_launcher_refuses_before_posix_capture (128) | P | L,M,W |
| test_windows_main_domain_records_not_required_without_launch (133) | P | L,M,W |
| test_wrong_exact_count_rejected (49) | P | L,M,W |

### scripts/testing/test_d2_native_vtwo_image.py::ImageContractTests

Portable pure-unit classification; these rows do not prove real input, native execution, or three-OS execution.

| Test | Classification | OS |
| --- | --- | --- |
| test_positive_vtwo_under_original_byte_limit_preserves_copy (34) | P | L,M,W |
| test_every_required_image_field_missing (43) | P | L,M,W |
| test_every_closed_image_object_rejects_extra_fields (56) | P | L,M,W |
| test_every_nonnullable_image_value_rejects_null_and_wrong_type (62) | P | L,M,W |
| test_every_image_integer_rejects_bool_negative_float_and_overflow (73) | P | L,M,W |
| test_every_image_boolean_rejects_opposite (80) | P | L,M,W |
| test_old_schema_missing_images_wrong_count_and_order (86) | P | L,M,W |
| test_duplicate_keys_nonfinite_and_original_size_limit (103) | P | L,M,W |
| test_source_digest_independent_even_if_asset_changed_together (113) | P | L,M,W |
| test_envelope_identity_stays_exact (121) | P | L,M,W |

### scripts/testing/test_d2_native_vtwo_image_semantics.py::ImageSemanticsTests

Portable pure-unit classification; these rows do not prove real input, native execution, or three-OS execution.

| Test | Classification | OS |
| --- | --- | --- |
| test_ax_focus_selection_operation_chain (20) | P | L,M,W |
| test_exact_typed_diagnostic_outcome_disposition_delivery (33) | P | L,M,W |
| test_exact_documents_selection_revision_and_history (46) | P | L,M,W |
| test_all_paths_bytes_entries_directories_identity_and_temporary (65) | P | L,M,W |
| test_failure_modes_flags_probes_cleanup_and_nullable_values (90) | P | L,M,W |
| test_exact_caller_settings_and_opaque_preservation (103) | P | L,M,W |
| test_opaque_hashes_independent_revisions_and_case_roots_are_not_overconstrained (112) | P | L,M,W |

### scripts/testing/git_object_sdk/test_git_alias_proof.py::AliasProofTests

Machine-updated declaration from the reviewed policy; not evidence of native execution on Linux, macOS, or Windows.

| Test | Classification | OS |
| --- | --- | --- |
| test_file_alias_parent_targets_complete_package (33) | M | M |
| test_tree_alias_proves_complete_target_subtree (36) | M | M |
| test_sibling_code_alias_requires_only_target_file_and_ancestors (46) | M | M |
| test_unused_checkout_subtrees_and_blobs_not_required (49) | M | M |
| test_required_target_ancestor_tree_missing_rejected (52) | M | M |
| test_all_commands_still_commit_or_tree_with_original_caps (55) | M | M |
| test_target_tree_reuse_deduplicates_needed_objects (60) | M | M |
| test_authenticated_forward_tree_then_parent_positive (63) | M | M |
| test_alias_hash_type_raw_or_identity_tamper_rejected (68) | M | M |
| test_target_file_or_tree_tamper_even_resealed_rejected (73) | M | M |
| test_lock_checkout_package_and_other_frame_binding_rejected (78) | M | M |
| test_escape_chain_cycle_missing_and_untracked_targets_rejected (83) | M | M |
| test_complete_package_and_reachable_alias_records_exact (95) | M | M |
| test_global_strict_paths_and_registry_symlinks_still_rejected (100) | M | M |
| test_pure_revalidation_no_spawn_write_and_two_observations (109) | M | M |
| test_original_test_and_fixture_bytes_preserved (112) | M | M |
### scripts/testing/git_object_sdk/test_git_alias_proof.py::AliasSchemaTests

Machine-updated declaration from the reviewed policy; not evidence of native execution on Linux, macOS, or Windows.

| Test | Classification | OS |
| --- | --- | --- |
| test_v2_proof_keeps_record_shape_and_commit_tree_objects_only (122) | P | L,M,W |
| test_alias_target_exact_types_unknown_duplicate_and_missing_fields (135) | P | L,M,W |
| test_raw_hex_and_blob_hash_are_not_target_content_hash (153) | P | L,M,W |
| test_parent_components_are_checked_before_cancellation (156) | P | L,M,W |
| test_invalid_relative_raw_targets_rejected (161) | P | L,M,W |
| test_canonical_json_roundtrip_and_version_boundaries (168) | P | L,M,W |
### scripts/testing/git_object_sdk/test_git_alias_proof.py::AliasAuthorityRegressionTests

Machine-updated declaration from the reviewed policy; not evidence of native execution on Linux, macOS, or Windows.

| Test | Classification | OS |
| --- | --- | --- |
| test_actual_entries_stop_at_first_unknown_package_or_target (181) | M | M |
| test_schema_valid_alias_authority_resealed_commit_and_live_reject (186) | M | M |
| test_schema_valid_tree_role_oid_and_target_subset_resealed_reject (191) | M | M |
| test_schema_valid_required_tree_proof_subset_resealed_reject (196) | M | M |
### scripts/testing/git_object_sdk/test_msrv_git_alias_join.py::AliasJoinTests

Machine-updated declaration from the reviewed policy; not evidence of native execution on Linux, macOS, or Windows.

| Test | Classification | OS |
| --- | --- | --- |
| test_source_observation_four_tuple_and_v2_git_variant (35) | M | M |
| test_package_root_is_not_checkout_and_external_files_have_no_parent_keys (38) | M | M |
| test_existing_files_maps_remain_strict_regular (41) | P | L,M,W |
| test_serialization_adds_no_generic_receipt_recursion_edge (52) | P | L,M,W |
| test_missing_required_target_or_alias_artifact_freeze_rejected (63) | M | M |
| test_ancillary_join_rederives_proof_not_submitted_expected_facts (68) | M | M |
| test_production_uses_fixed_v2_entries_no_legacy_fallback (73) | M | M |
| test_alias_and_target_rechecked_before_after_and_final (85) | M | M |
| test_old_plan_capture_receipt_and_registry_contracts_unchanged (92) | P | L,M,W |
| test_normal_required_pairs_and_subtests_complete (103) | P | L,M,W |

### scripts/testing/git_object_sdk/test_msrv_git_alias_join.py::AliasCallEdgeRegressionTests

Machine-updated declaration from the reviewed policy; not evidence of native execution on Linux, macOS, or Windows.

| Test | Classification | OS |
| --- | --- | --- |
| test_actual_check_frame_complete_freeze_final_exact_members (143) | M | M |
| test_actual_final_files_reauthenticates_live_alias_and_target (164) | M | M |
| test_final_files_keeps_capture_before_and_after_members (169) | M | M |
| test_state_verify_actual_join_retains_frame_and_authentication (174) | M | M |
| test_capture_actual_pre_post_calls_reject_mutation (179) | M | M |
| test_run_raw_accepted_without_capture_still_authenticates (185) | M | M |

## 認証済みfixture修復と固定原本

SDK aliasのoriginal164 inventoryは、過去の原本としてSHA
`354913594c6754fc881b1555a5ed533a5736ff3cd9a9cc08d32bb8be901cab20`を保持する。
必要なfixture修復を、原本の期待SHAを更新するだけで許可してはならない。

固定source17/旧lockの参照修復、scratchの安全な配置、in-memoryの存在確認修復、
現在ロードするhelper認証の計4件は、独立した`sdk-fixture-repair-v1`証明で扱う。
原本4 blob、レビューしたcanonical diff4 blob、別manifestの9 resourceを認証し、
原本inventoryとの一致、live新像のSHA/size、stdlibによるdiff再計算の完全一致を要求する。
原本inventory自体は変更しない。これは全164のlive bytesが過去と同一という保証ではなく、
正確にレビューした修復だけを分離し、その他の保持を維持する契約である。

既存保持caseのIDと164件の`subTest(relative)`を維持し、対象4件以外の検査と既存9件の
明示的な移行検査も維持する。未知の修復、scope外変更、原本・新像・diff・descriptorの
改ざんを拒否する。陰性assertを増やし、既存vectors/OS義務を削除しない。
manifest/source contextの更新は正確な旧新像を審査した場合だけ行い、blind refreshしない。
fixture修復証明はunitのsource整合性だけを対象とし、native/三OSUI/公開証明ではない。

## Storybook検査生成物の整理domain（2026-10-29）

新規のPOSIX cache管理9件だけをexact domainとして分け、既存の通常suite全体を
OS policyでfilterしない。Windowsでは9件をnot_requiredと記録し、成功実行やskipへ
数えない。純粋なdomain選別検査7件は三OSで必須とする。editorのnative三OS義務は不変。

### scripts/testing/test_storybook_artifact_cleanup.py::StorybookArtifactCleanupTests

| Test | Classification | OS |
| --- | --- | --- |
| test_dry_run_keeps_files_and_apply_removes_only_known_old_generated_directory (44) | X | L,M |
| test_recent_nested_file_and_active_pid_are_kept (59) | X | L,M |
| test_explicit_preservation_only_narrows_candidates (70) | X | L,M |
| test_exited_real_producer_legacy_and_timestamp_names_are_removed (79) | X | L,M |
| test_symlink_candidate_and_symlink_content_are_rejected_without_removal (88) | X | L,M |
| test_replacement_at_original_name_after_quarantine_is_preserved (104) | X | L,M |
| test_change_inside_quarantine_is_kept_without_deletion (118) | X | L,M |
| test_replacement_before_rename_is_quarantined_and_never_deleted (134) | X | L,M |
| test_failed_completion_journal_keeps_attempt_and_partial_evidence (152) | X | L,M |

### scripts/testing/test_storybook_cleanup_domain.py::StorybookCleanupDomainTests

| Test | Classification | OS |
| --- | --- | --- |
| test_exact9_and_old_cases_unchanged (44) | P | L,M,W |
| test_missing_domain_rejected (52) | P | L,M,W |
| test_extra_domain_rejected (57) | P | L,M,W |
| test_wrong_policy_rejected (62) | P | L,M,W |
| test_missing_discovery_rejected (67) | P | L,M,W |
| test_windows_not_required_without_body (72) | P | L,M,W |
| test_wrong_host_rejected (84) | P | L,M,W |

## collection childの準備・起動phase（2026-10-29）

通常のlaunchは認証前から同じ絶対期限を使う。実childのreadiness/reapを対象とする
検査は実認証を先に完了し、元の0.5秒を起動phaseへ渡す。準備済み入力も、実行直前に
contextのcanonical path/生bytes・OS/output条件と全source path/hashを再検証する。
600秒/30秒/0.5秒、既存のnotes・pipe/thread/process所有権検査を変更しない。
mock、再試行、skip、古いprepared値による認証省略は許可しない。

### scripts/testing/test_runner_platform_prepared_child.py::PreparedChildTests

| Test | Classification | OS |
| --- | --- | --- |
| test_prepared_rejects_changed_source (67) | P | L,M,W |
| test_prepared_rejects_added_and_deleted_source (72) | P | L,M,W |
| test_prepared_rejects_context_semantic_change (80) | P | L,M,W |
| test_prepared_rejects_context_raw_bytes_change (86) | P | L,M,W |
| test_prepared_rejects_source_symlink (93) | P | L,M,W |
| test_prepared_rejects_existing_output (100) | P | L,M,W |
| test_normal_expired_deadline_does_not_spawn (105) | P | L,M,W |
| test_prepared_and_normal_collect_equivalent_candidates (110) | P | L,M,W |

## 2026-10-29 固定authoring lockの回帰登録

固定旧fixtureと現在の依存候補を分離する二件は、実FSとbyte認証を扱うP単体検査である。native process観測は行わず、既存のM検査や他OS義務を変更しない。以下のL/M/Wは必須実行先であり、このmacOS実行だけで三OS成功とはしない。

### scripts/testing/git_object_sdk/test_normal_entry_fixture_lock.py::NormalEntryLockTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_guard_rejects_tampered_fixed_lock (29) | P | L,M,W |
| test_guard_uses_pinned_lock_not_current_checkout (17) | P | L,M,W |

## 2026-11-20 既存1937割当の欠落doc補完

既存分類・必須OS・finite subTestを変更せず、現sourceの不足65 IDだけを追記する。
Pは通常L/M/W必須。以下のsealed Windows NTFS exact1だけは、既存SOURCE_ID/ASSIGNMENTの
P/W契約を示す。unit/静的登録であり、三OS実行やnative/IME/公開成功の主張ではない。

### scripts/testing/d2_native/test_github_io_bounded.py::BoundedApiProcessTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_exception_path_reaps_real_child_and_closes_pipes (104) | P | L,M,W |
| test_large_stdout_terminates_child_without_pipe_deadlock (81) | P | L,M,W |
| test_normal_child_is_waited_and_pipes_are_closed (94) | P | L,M,W |
| test_windows_owned_handle_signaled_exit_query_pure_unit (45) | P | L,M,W |
| test_windows_owned_handle_timeout_unknown_and_error_fail_closed_pure_unit (60) | P | L,M,W |

### scripts/testing/d2_native/test_github_metadata_references.py::ReusableWorkflowReferenceTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_current_three_shape_requires_candidate_pin_on_every_reference (71) | P | L,M,W |
| test_legacy_release_shapes_keep_distinct_source_pins (58) | P | L,M,W |
| test_native_only_retains_independent_reusable_workflow_pin (36) | P | L,M,W |
| test_release_accepts_old_two_and_current_explicit_three_shape (47) | P | L,M,W |
| test_release_rejects_extra_duplicate_foreign_ref_and_candidate_mismatch (81) | P | L,M,W |
| test_release_requires_pinned_ime_reference_in_current_shape (104) | P | L,M,W |

### scripts/testing/test_kle_host_workflow.py::CanonicalInputTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_mapping_hash_uses_exact_checked_in_bytes (62) | P | L,M,W |
| test_only_the_four_inputs_reach_rust (32) | P | L,M,W |
| test_selector_rejects_noncanonical_and_unrelated_identity_fields (84) | P | L,M,W |

### scripts/testing/test_kle_host_workflow.py::ProducerCommandTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_exact_collapse_listing_only (95) | P | L,M,W |

### scripts/testing/test_kle_host_workflow.py::ReviewedReceiptTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_postrun_download_uses_the_shared_bounded_transfer_budget (132) | P | L,M,W |
| test_steps_must_be_successful_unique_and_ordered (120) | P | L,M,W |
| test_upload_is_attributed_to_exact_attempt_job_and_step (104) | P | L,M,W |

### scripts/testing/test_kle_host_workflow_fs.py::WorkspaceFilesystemTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_existing_output_is_rejected_before_capture (22) | P | L,M,W |
| test_linked_member_is_rejected_before_read (43) | P | L,M,W |
| test_regular_workspace_roots_and_files (13) | P | L,M,W |
| test_source_basename_cannot_redirect_creation (54) | P | L,M,W |
| test_symlinked_ancestor_is_rejected_without_writes (31) | P | L,M,W |
| test_windows_junction_ancestor_is_rejected_without_writes (62) | P | W |

### scripts/testing/test_kle_host_workflow_logs.py::RealGhFormatTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_both_consumers_accept_step_bom_and_ignore_ordinary_continuation (47) | P | L,M,W |
| test_both_consumers_reject_ambiguous_proofs (57) | P | L,M,W |
| test_retained_real_step_bom_and_continuations (35) | P | L,M,W |
| test_source_receipt_attribution_and_order (63) | P | L,M,W |

### scripts/testing/test_kle_host_workflow_source.py::ProducerOrderingTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_selector_failure_never_creates_host_output_or_captures (104) | P | L,M,W |
| test_source_failure_never_creates_host_output_or_captures (94) | P | L,M,W |
| test_verify_reselect_failure_never_reads_host_bytes (115) | P | L,M,W |

### scripts/testing/test_kle_host_workflow_source.py::SourceZipBoundaryTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_directory_traversal_duplicate_and_extra_zip_members_reject (37) | P | L,M,W |
| test_expanded_limit_rejects_zip_bomb_before_member_is_returned (62) | P | L,M,W |
| test_metadata_substitutions_reject (48) | P | L,M,W |
| test_raw_digest_and_exact_members_precede_canonical_consumption (28) | P | L,M,W |
| test_source_output_identity_failure_never_fetches_zip (72) | P | L,M,W |
| test_transfer_and_expanded_limits_are_distinct (57) | P | L,M,W |

### scripts/testing/test_kle_host_workflow_structure.py::SourceWorkflowStructureTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_both_callers_use_same_commit_source_only_generation (32) | P | L,M,W |
| test_consumer_only_publication_still_rejects_mixed_effects (69) | P | L,M,W |
| test_mixed_effect_source_can_reach_host_without_consumer_gate (59) | P | L,M,W |
| test_source_failure_stops_both_callers_and_preserves_postpub_layout (87) | P | L,M,W |
| test_source_input_guard_and_helper_share_the_same_fixed_contract (105) | P | L,M,W |
| test_source_outputs_bind_upload_id_raw_digest_and_attempt (135) | P | L,M,W |
| test_total_enrich_is_actual_and_retained_count_independent (45) | P | L,M,W |
| test_ungroup_selector_is_explicit_and_does_not_change_collapse_default (149) | P | L,M,W |
| test_ungroup_capture_owns_only_its_output_and_exact_claims (152) | P | L,M,W |
| test_drag_capture_rejects_missing_provenance_before_output_or_storybook (172) | P | L,M,W |
| test_ungroup_capture_provenance_starts_in_private_sibling_and_rejects_media_mismatch (179) | P | L,M,W |

### scripts/testing/test_windows_ntfs_domain.py::WindowsNtfsDomainTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_actual_nonwindows_child_and_standalone_refuse_before_admission (123) | P | L,M,W |
| test_child_admission_before_after_contract_pure_unit (139) | P | L,M,W |
| test_child_output_reuse_fails_closed_and_preserves_evidence_pure_unit (86) | P | L,M,W |
| test_child_output_separation_preserves_following_resolver_pure_unit (83) | P | L,M,W |
| test_duplicate_source_rejected (42) | P | L,M,W |
| test_exact1_extracts_only_new_source_and_preserves_remainder_identity_order (19) | P | L,M,W |
| test_macos_records_explicit_not_required_zero (68) | P | L,M,W |
| test_missing_source_rejected (47) | P | L,M,W |
| test_normal_main_splits_then_runs_the_windows_domain_before_dispatch (149) | P | L,M,W |
| test_real_discovery_split_preserves_ast_objects_and_order_without_running_bodies (135) | P | L,M,W |
| test_real_macos_child_refuses_before_source_discovery (77) | P | L,M,W |
| test_record_bool_float_and_wrong_counters_rejected (90) | P | L,M,W |
| test_record_incomplete_duplicate_foreign_completed_pairs_rejected (117) | P | L,M,W |
| test_record_native_or_e2e_promotion_rejected (114) | P | L,M,W |
| test_record_started_missing_duplicate_foreign_rejected (98) | P | L,M,W |
| test_record_subtests_dynamic_and_pending_rejected (108) | P | L,M,W |
| test_record_success_with_failures_or_errors_rejected (94) | P | L,M,W |
| test_skip_declaration_rejected (63) | P | L,M,W |
| test_source_hash_drift_rejected (58) | P | L,M,W |
| test_standalone_admission_before_after_contract_pure_unit (144) | P | L,M,W |
| test_wrong_id_rejected (32) | P | L,M,W |
| test_wrong_policy_rejected (53) | P | L,M,W |


## 2026-11-20 文書照合の回帰検査

一般Pの三OS義務と、既存sealed Windows NTFS一件の必須OS照合を検査する。
以下は単体検査の必須実行先であり、実Windowsやnative入力の成功を示すものではない。

### scripts/testing/test_runner_documentation_contract.py::DocumentationContractTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_portable_three_os_and_exact_sealed_ntfs_windows_are_accepted (35) | P | L,M,W |
| test_narrowed_portable_and_missing_or_extended_ntfs_are_rejected (42) | P | L,M,W |

### scripts/testing/test_runner_platform_path_syntax_memo.py::PathSyntaxMemoTests

| Method (line) | Class | OS |
| --- | --- | --- |
| test_fixed_path_corpus_matches_original_body_cold_warm_and_clear (17) | P | L,M,W |
| test_nonexact_string_types_preserve_return_or_exception_without_cache (28) | P | L,M,W |
| test_bool_only_entry_bound_and_eviction_preserve_results (37) | P | L,M,W |
| test_length_boundary_limits_retention_not_path_acceptance (51) | P | L,M,W |
| test_long_valid_invalid_and_unicode_strings_bypass_cache_without_length_limit (63) | P | L,M,W |
| test_unknown_strings_and_distinct_unicode_content_use_distinct_keys (76) | P | L,M,W |
| test_new_isolated_process_starts_with_empty_private_cache (90) | P | L,M,W |
| test_warmed_syntax_keeps_changed_added_removed_files_fresh (106) | P | L,M,W |
| test_warmed_file_directory_excluded_and_broken_symlinks_still_reject (126) | P | L,M,W |
| test_warmed_intermediate_directory_symlink_still_rejects (140) | P | L,M,W |
| test_warmed_named_input_nonfile_still_rejects (155) | P | L,M,W |
| test_warmed_invalid_escape_paths_never_become_accepted (165) | P | L,M,W |

## SDK 分割原本の改変・欠落検査

分割先の個々の入力と復元した原本を別々に検査する。以下は三OSで必要な静的定義であり、実行済みの証明ではない。

### scripts/testing/git_object_sdk/test_retained_sources.py::RetainedSourceTests

| 実method（定義行） | 分類 | 必須OS |
| --- | --- | --- |
| test_controller_rejects_changed_section_before_execution (40) | P | L,M,W |
| test_controller_requires_exact_inventory (50) | P | L,M,W |
| test_git_helper_rejects_each_changed_input_before_compilation (60) | P | L,M,W |
| test_builder_requires_both_member_and_original_digests (69) | P | L,M,W |
| test_both_git_versions_require_all_original_parts (80) | P | L,M,W |
