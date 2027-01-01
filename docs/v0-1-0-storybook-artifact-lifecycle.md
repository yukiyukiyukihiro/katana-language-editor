# Storybook検査生成物の寿命

## 問題

2026-10-29、`tools/kle-storybook/target`が61,075,576KiBまで増え、空きは約4GiBだった。
`tests/test_artifact.rs`が各検査の画像等を一意な永続ディレクトリへ書き、所有者による
後片付けをしないことが原因である。ここはCargo targetではなくCACHEDIR.TAGもない。
Cargo用の安全判定を偽のtagで通してはならない。

## 所有境界

- 検査内だけで使う生成物は各検査の`tempfile::TempDir`が所有し、検査終了時に解放する。
- 通常CLIの明示出力、公開用artifact、`tmp/acceptance`の証跡はこの寿命へ巻き込まない。
- 対象は KLE の検査専用ディレクトリに限る。

## 旧生成物の整理

専用の `scripts/cleanup_storybook_test_artifacts.py` は固定した自repoの`tools/kle-storybook/target/storybook-contract-tests`
だけを扱う。現検査の四種のprefixとPID/連番又はPID/時刻/連番に対応する旧生成
ディレクトリだけを対象とし、接尾辞なしの旧名も保持する。
7日以内の更新、稼働中PID、未知の名前は保持する。symlinkや通常ファイルを生成物として
削除せず、候補のidentityとディレクトリ配下の更新時刻を確認してから再生成可能な内容を
解放する。`--apply`なしでは変更しない。選定と結果は自repoのacceptanceへ保存する。

削除前に親descriptorへ束縛してUUID付きprivate名へatomic renameし、元のinode・内容・
更新時刻と再照合する。通常の生成元が元の名前へ新規作成した内容は消さない。
変化を検出した場合はprivate名の内容を保持し、元の名前への上書き復元もしない。
対象には生きている生成元がなく、通常writerが未知のprivate名へ書き込まないことを
前提とする。同UIDの悪意ある書換えに対するsecurity境界とはしない。
rename/削除のintentはfsyncしたjournalへ先に書き、失敗時はattemptedと部分削除の可能性、
private保存先を明記する。removedは正常終了分だけとし、実行中断を成功へ変換しない。
再検証で拒否した候補は`--keep-name`で明示的に保持したまま、残りの候補だけ再計画できる。
この指定は削除対象を減らすだけであり、拒否した対象を条件緩和して再試行する入口にしない。

## 検証

実ファイルでdry-run不変、対象のみ解放、未知/新しい内容/稼働PIDの保持、symlink拒否を
検査する。Rustの生成物所有者もdrop後のディレクトリ不在を検査する。既存の四つの
実描画検査は削除せず、同じassertを維持する。媒体を手動で見ることを正しさの根拠にしない。
