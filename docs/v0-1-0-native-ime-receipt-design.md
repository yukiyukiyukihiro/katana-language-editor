# v0.1.0 実IME証跡とD2の境界

## 目的

macOS、Windows、LinuxのKLE Storybook実ウィンドウに対するOSの日本語IME入力と、
同じ確定フレームの `⭐️` (U+2B50 U+FE0F)、計測、hit test、AccessKit、描画を検証する。
既存のD2 Native Copy受領書はmacOS上のクリップボード受入を表す。三OSのIME証明に流用せず、
既存D2に対する公開条件も変更しない。KatanAの実ホストE2Eは公開後の#336とする。

## 証跡を発行する側

- 実行元は同一checkout、ビルド、workflow run/attempt、OSを記録し、ウィンドウ起動ごとに
  新しいchallengeを発行する。入力先のプロセスをOS側で確認し、実IMEの原本をアプリとは別に採取する。
- KLEはイベントを注入しない。確定したフレームにKUCの転送、計測、hit test、AccessKit、媒体を結び付ける。
  `window-observation.json` はこの観測だけを表し、OS由来の認定や実行元の認証は行わない。
- 実行元が発行した期待値のダイジェストは、観測や媒体を置くディレクトリとは別の認証経路で取得する。
  成果物の自己申告だけではoriginやダイジェストを信頼しない。OSや実行元が確認できない場合は失敗とする。

## 検証側

入力原本、ウィンドウ観測、KUCのnative artifact、媒体を、外部で確定した期待値に照合する。
OSごとに同じchallenge、プロセス、本文の確定イベント列、KUCの描画観測を要求する。
OS入力原本の各 `events` 要素には、採取側が観測時に付与した正の単調増加 `sequence` を記録する。
KUC成果物の `preedit_sequence` と `commit_sequence` は、原本に記録された最後の変換イベントと
最後の確定イベントをそれぞれ参照する。途中の番号は欠けてもよいが、番号を付け直して照合しない。
異なるOSの証跡の欠落、run/attemptの混在、本文・フレーム・PNG・マニフェストのすり替えは拒否する。

検証CLIの成功は提示された期待値に対する照合結果であり、その期待値を認証したりD2受領書を発行したりしない。
公開ゲートからの呼び出しには、認証済み実行元から期待値を取得する接続と、三OSの実入力実績が必要。
合成イベント、OS横断ビルド、KUC単体のウィンドウはKLEの実入力証跡に数えない。

```sh
cargo run --locked -p kle-storybook --features native-acceptance -- \
  --verify-native-ime "$candidate_directory" "$external_index" "$attested_index_sha256" \
  "$expected_checkout_sha" "$expected_run_id" "$expected_run_attempt"
```

`candidate_directory` には `macos`、`windows`、`linux` の3ディレクトリだけを置く。それぞれに
OS原本、KLEウィンドウ観測、KUC native artifactとその期待値、KUCのPNGとマニフェストを配置する。
`external_index` はこのディレクトリの外に置き、SHA-256は実行元の認証済み経路から取得する。
検証器はPNGをデコードし、寸法と画素のSHA-256もKUCの同一描画に照合する。
さらにKUCが返したhit testの矩形から `⭐️` と対照の `☆` の画素をそれぞれ読み、
観測のRGBA列と完全一致させる。PNG全体と切り出しのハッシュが別々に一致するだけでは受理しない。
checkout SHA・run ID・attempt は公開候補を選んだ呼び出し元から別に渡す。
ドライバーはKUC原本と期待値の `runner_id` に、採取ジョブの `RUNNER_NAME` を記録する。
公開側はこの値をZIP内の自己申告同士で比較するだけでなく、認証済みジョブAPIの `runner_name`
と完全一致させる。三OSのrunner分離はAPIの数値 `runner_id` で引き続き照合する。
参照: [GitHub Actionsの変数](https://docs.github.com/en/actions/reference/workflows-and-actions/variables)、
[Workflow jobs API](https://docs.github.com/en/rest/actions/workflow-jobs)。
検証器はindexの出所とは別に選んだ対象と照合し、一式として整合する過去runも拒否する。
indexからこの3値を読み戻して引数に使ってはいけない。引数照合自体は出所の認証ではない。

## 現在の実行環境

`just native-ime-runner-admission` はGitHubのKLEリポジトリのrunner一覧を読み取り専用で取得し、
`self-hosted`、OS標準ラベル、専用の `kle-native-ime` ラベルが揃った候補を確認する。
macOS・Windows・Linuxすべてにオンラインかつ空きの候補がなければ終了1。
API失敗や矛盾した登録情報は終了2。専用runnerに別用途のカスタムラベルを併記しない。
この結果はジョブ開始前の候補確認であり、ランナーの予約、デスクトップの排他、
実IMEの利用可能性や証跡の認証は保証しない。

KLEリポジトリ所有者の権限で確認した登録済みself-hosted runnerは0台。
`source-closure` の三OS matrixは実IMEの担当ではなく、既存の保護されたmacOS native jobは
公開後のKatanA実ホスト用である。共有のmacOSコンソールで入力ソースを変更しない。
公開runは、専用runnerを予約する前に、GitHub-hostedの設定検査でmacOS・Windows・Linuxの
ドライバーハッシュ登録を検査する。形式不正・未設定のOSがあれば専用matrixは起動しない。
この検査は登録値の形式だけを証明し、runnerの有無や各runnerに配置された実体は証明しない。
各専用runnerではStorybookをビルドする前に配置済みドライバーのバイト列を承認ハッシュと照合する。
採取時は別途、実行する専用コピーを同じハッシュへ照合し、事前検査後の差し替えを拒否する。
採取中はStorybookとドライバーの終了を同じ絶対期限で監視する。片方が異常終了した場合は
残りを回収し、両方が正常終了した場合にだけ原本を結合する。
実行段階ではKLE専用の各OSセッションを用意し、OSのIMEと対象ウィンドウへの入力を事前確認する。
公開に使う証跡は同一の公開候補SHAとrun/attemptに固定し、別のPRや過去runから転用しない。
