# ローカル全件 parity 検証

再開時は先に `rtk proxy just parity-status` を確認する。全件の実行には
`rtk proxy just parity-verify-local` を使う。`cargo test` の手動直行や別セッションからの
同時起動ではなく、同じ実行入口で前回の失敗を回収する。

- KLE 専用の既存 `rust-verify` で低優先度・1 ジョブだけを使う。全件を重複起動せず、
  終了済みのビルド出力は既存の仕組みで回収する。KRR の出力やプロセスには触れない。
- `tmp/verification/parity/latest.json` と実行別ログは、次回の再検証に必要な証跡なので保持する。
  前回の既知失敗は、ハーネスと完全 ID を指定して先に再実行する。1 件でも失敗・消失・不一致なら
  全件を起動せず、該当する `replay-*.log` と実終了コードを確認する。
- 修正後の source・lock・テストバイナリを記録し、再現と全件の実行ファイルが同じことを確認する。
  未回収・中断・部分ログは合格にしない。観測できた失敗と中断したテストの ID を次回へ引き継ぎ、
  中断した ID を特定できない場合は、元のログを診断するまで全件を起動しない。
  終了コード 0 でも ignored があれば不合格。両ハーネスの原本・列挙・集計が整合する場合に限り、
  未実行 ID も次回の必須再試験に加える。再試験と全件検査のどちらも未実行は許容しない。
- 全件を実行した場合も、ハーネスごとの全 ID と集計を照合する。この結果はローカルの
  parity 検証であり、正式な公開手順、coverage、OS 実入力、0.5 秒の既存条件は変更しない。
- `timings.jsonl` に遅いテストを特定するための観測間隔を記録する。開始と完了を同じ読み取りで
  受け取った場合は `null` とし、ゼロ秒や合否とは扱わない。正式な合否には raw ログを使う。

仕組みの回帰は `rtk proxy just diagnostic-probe-test` に含まれる。

旧方式の全件実行がある checkout では、最初の起動より前に
`rtk proxy python3 -B scripts/diagnostics/parity_run.py register-legacy <結果ディレクトリ> <元のコンパイラ列挙ログ>`
で登録する。実行中なら、元の終了結果・ソース照合・全 ID が揃うまで新しい全件実行を拒否する。
状態表示も同じ旧ログ検査を実行する。回収済みの場合は `legacy-collected` と再実行する
完全 ID を表示し、終了結果・ソース照合・列挙が不完全なら理由を出して非ゼロで終了する。
`legacy-collected` は旧ログ確認の状態であり、新しい全件実行や再現の合格を示さない。

## コレクター起動の再現

リポジトリ直下で次のコマンドを実行すると、既知の失敗を含む6件を
既存の0.5秒の条件のまま直列で再実行する。

```sh
rtk proxy env PYTHONPATH=scripts/testing nice -n 19 python3 -B \
  scripts/diagnostics/collector_readiness_replay.py "tmp/verification/collector/$(rtk proxy date -u +%Y%m%dT%H%M%SZ)"
```

出力先は `tmp/` 内の新規ディレクトリに限る。既存の結果は上書きしない。
終了コード、ソース照合、子プロセスの回収記録を確認し、期限切れや記録欠落を成功と扱わない。
この診断は正式な公開検査や三OSの実IME受領書の代わりにはならない。
