# Collection Deadline Readiness

## 再現した不整合

`native-collection-unit2-20261022/run-12-qualified-package/`は44件中1失敗、
218入力前後一致、実exit1。正当なqualified packageの回帰は成功したが、既存の
0.5秒期限の負例で子のimport-enteredがまだ存在せず失敗した。nice19/KRR優先の
負荷条件で、起動とimportが0.5秒内に終わるというtestの前提が成立しなかった。
子のTimeoutError/実wait/pipe回収は行われた。この失敗を全件成功へ読み替えない。

目的は期限延長やmarker assertion削除ではなく、実importへの到達を同期してから
元の期限切れと所有直子回収を観測すること。production native/run_leafの期限、
signal契約、cleanup、実行範囲を変えない。source変更は専用test/helperだけに限る。

## 事前設計候補

実tempFS fixtureに加え、test親が127.0.0.1のephemeral portで専用listenerを所有する。
childはimport時にそのlistenerへ接続し、必要な故障条件の作成とimport-entered記録後に
nonce付きreadyを送信し、既存のEvent.waitへ入る。Mockや時計差替えは使わない。

初稿のPopen return内待機は独立High reviewで不採用とした。代入前区間を広げない。
Popen returnは実processの記録だけとし、待機は既存run_leafの最初のcheckpointの
profile call eventへ移す。直接callerとcode identity、実process identity、primary=None、
stdout/stderr/stdin/waitの4 worker起動済みを確認し、一回だけ試行する。
関数名文字列や行番号で判定せず、cleanup後のcheckpointを捕捉しない。
製品関数の置換・hook追加・sys.settrace・Thread.startの置換は行わない。

run_leafへ渡すD=開始monotonic+0.5は一度だけ作り変更しない。ready後に
now+0.5やmax(D,R)へ置換せず、signalでTimeoutErrorを生成しない。
観測待機中はmain threadの期限検出も意図的に遅れるため、0.5秒のhard wall time保証や
OS起動の遅さの証明と称さない。import到達後の元期限切れと回収という限定負例である。

readyの総上限R=同期開始monotonic+CHILD_SECONDSを一度だけ作り、accept/全recvへ
残時間を適用する。小さい上限付きframe、EOF/部分受信/nonce/PID照合を行い、誤接続を
無制限に再acceptしない。子のconnect/sendも有限とし、bind不能をskip/passへ変えない。
callback内の全失敗はtest-local stateへ保存してreturnし、assertや証跡I/Oを行わない。
profile/socketをfinallyで復元し、想定外primaryでもactualwait/pipeの観測へ進む。
元LeafCleanupErrorのcleanup_complete=Falseや保持対象をassertで上書きしない。
本物のleaf deadline exceeded由来とreadiness不成立を区別し、readiness診断で元の2notesを
変更しない。回収後にnonce/PID/marker/ready成立を別途assertする。

listener/acceptしたsocketは必ず閉じ、foreign process/groupへsignalを送らない。
主thread以外でrun_leafを実行せず、新たなwatcher threadや固定sleepは導入しない。
profileは以前の値へ戻し、観測自身の例外もprimary failureを隠さない。
成功時はimport-entered、ready nonce、actual PID/wait/全pipe、thread残存なしを確認する。
source driftによる二次証跡失敗の負例も、同じready同期を使って元の2notesを保持する。
portと独立readiness nonceはfixtureへ埋めてからreviewed/contextの順で固定し、既存context
schema/nonceを変更しない。子は故障条件とmarker作成後にready/PIDを送りsocketを閉じる。
観測開始/ready/D/期限例外/回収完了を別々に記録し、Event.wait内部命令の実行まで証明しない。

## 実装前の判断

独立High reviewで、Popenの代入前という危険境界、有限待機の失敗時回収、全OSの
loopback可用性と実test意味の妥当性を確認する。危険があるなら方式を修正してから
実装し、既存assertion/markerやbody義務を削除する代替にしない。

実装後は同じ既存44定義を維持し、前後source hashと実終了を回収する。
現行の失敗run11（親の不適合-X指定）とrun12（readiness失敗）は残す。
3OS・実body全体・CI・公開は別の未完了gateであり、限定44の成功では完了しない。

状態: High reviewのP1二/P2三を上へ反映した修正案。代入前案は不採用で、所有権確立後の
checkpoint同期を条件付き採用する。実装開始は親の別指示まで保留する。
reviewは`tmp/acceptance/collection-deadline-readiness-design-review-20261022/review.md`。
