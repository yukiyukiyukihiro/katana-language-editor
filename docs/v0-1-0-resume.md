# KLE v0.1.0 再開手順

**2026-12-30: [公開作業一覧](../openspec/changes/v0-1-0-language-editor-extraction/release-execution-queue.md) のC4・C5から継続。**
`release/v0.1.0-candidate` で同一候補の分岐・流入辺・profileから実行義務と補助根拠を区別する。
旧枝とDraft #16は保存し、新しいDraftで公開前検査とレビューを実施する。
旧診断の空profileは対象外の証明にならない。A1の分割と比較用3 lockの更新は完了済み。
全件parity検査はソースとlockを固定して `rtk proxy just parity-verify-local` を使い、
登録済みの失敗を同じ実行ファイルで先に再現する。下記の中断記録は過去の経緯。

2026-11-21、ユーザー指示により `release/v0.1.0` で中断。これはローカルの保存地点であり、
v0.1.0 の公開候補承認ではない。作業範囲は [OpenSpec タスク](../openspec/changes/v0-1-0-language-editor-extraction/tasks.md) と
[公開準備状況](v0-1-0-release-readiness.md) を参照。古い記録の KatanA 実ホスト E2E は、最新指示に従い公開後の #336 とする。

## 2026-12-19 依存更新

### 公開 KUC 0.8.4 への更新

- [KUC #240](https://github.com/HiroyukiFuruno/katana-ui-core/issues/240) の修正を含む
  [公開 KUC 0.8.4](https://crates.io/crates/katana-ui-core/0.8.4) と Markdown linter 0.20.4 へ更新。
  Cargo・CI のタグ・公開検査の期待値を揃えた。0.8.3 の結果は以下に履歴として残す。
- `KATANA_REPO` を設定せず `just update` が成功。互換制約内で他の lockfile 更新はなかった。
  固定 KatanA 比較の egui と Floem の固定リビジョンは変更していない。
- 公開版で KUC root の `tab_rename_start_contract` 3件と KLE Storybook host の
  `root_membership::retained_rename` 4件が成功。等価な再投影後の通知1件、日本語・
  VS16付きの星、空名からの再入力、再起動後の保存状態を再検証した。合成入力の回帰であり、
  公開用の実IME証跡には使用しない。

### 0.8.3 での確認履歴

- 公開 KUC `0.8.3`、egui/eframe `0.38.1`、chrono `0.4.46`、tracing `0.1.45`、
  tracing-subscriber `0.3.24`、tar `0.4.47` を採用。workspace の推移依存を
  現行制約内で更新した。KUC registry pin、参照する CI タグ、公開時の検証を同じ版に揃えた。
- 固定 KatanA の比較検証に使う egui ファミリー `0.36.1` と、独立した参照用 lockfile は変更しない。
  Floem の Git 固定は `b6a1d586e05706021fdc3cf774dc9fb3b8eee9d0` に更新した。
  macOS では引き続き Floem から wgpu/metal 経由で `block 0.1.6` が解決される。
- workspace の型検査、KUC の対象回帰 7 件、KUC 公開用機能検査、公開設定の Rust 契約検査
  168 件をローカルで回収。KUC の単体診断は KLE の実入力・三OS の正式証跡を意味しない。
  正規実行記録への結合、三OS 実IME、D2、正式な公開検証は別に残る。
- 再確認の `just update` は `KATANA_REPO` を設定せずに終了0。直接依存の互換・非互換の
  更新候補と推移依存を確認し、manifest と lockfile に追加差分なし。公開 KUC の最新は
  `0.8.3`、Floem の既定ブランチ先端は採用済み固定と一致。比較用の egui ファミリー 5 crate と、
  Floem の依存経路で `crypto-common 0.1.7` が厳密固定する `generic-array 0.14.7` は維持した。

### タブ改名の再検証

- KUC `0.8.3` で KLE の通常投影を再実行し、改名開始通知の到達を確認した。
  連続変更だけは未合格。日本語入力時の AccessKit は `Group日本語` を返すため、
  入力欄まで文字は届くが、直前の Select All は維持されていない。
  元の回帰でも、KLE owner は適用予定フレームの後も `Group` を保持していた。
  外部変更・削除、確定済み開始通知、古い開始通知の拒否は同じ再検証で 3 件成功。
- KatanA 固定原本 `4f6a6287` の `group_header_popup.rs:34-51,84-101` は変更時に発行し、
  Enter と focus 喪失で閉じる。現在の KatanA master の挙動をこの要件と取り違えない。
  KUC の `tab_strip_retained/lease_state/overlay.rs` は対象を保った再投影でも
  rename draft を作り直し、保留中の変更を消去する。KLE 側で保存順や整合性検査を緩めない。
  `cargo test --locked -p kle-kuc-contract-check --test tab_rename_start_contract` の
  対照では公開 KUC root に同じ Text イベントを入れ、どちらも入力パスの AccessKit は
  `Group!`。直後の同一投影の再発行なしでは次パスで表示を保持し RenameGroup 1 件、
  再発行ありでは表示が `Group` に戻り 0 件。
  既存の開始通知テスト 2 件も成功。この診断は既知の通知欠落を再現するもので、KLE の受入合格ではない。
  上流の修正条件は、同一対象・同一投影の更新で編集中の選択と確定済み変更を保持し、
  実際に変更・無効化された投影の古い通知は引き続き拒否すること。
  開始通知の #209 とは別に [KUC #240](https://github.com/HiroyukiFuruno/katana-ui-core/issues/240)
  で追跡し、修正版の公開後に同じ KLE 連続改名テストを再実行する。
- 一括クローズ4種は KUC `0.8.3` の Storybook で新規採取した。
  `tmp/acceptance/resume-20261120/kle-bulk-close-kuc083-buvppW/` の
  `capture.log` は4種のローカル実行が終了0、`binding.log` は各4ソース範囲・16ファイルの
  固定原本照合が終了0。`canonical-binding-final.log` は固定SDKの正規leaf IDへの結合が4操作とも
  成功し、別操作との誤結合12通りを拒否した。閉じたプレビュー機能の未提供は残り、
  ローカル合成入力は三OSの実IMEや正式な実行証跡に数えない。
- 公開側では `origin/master=f791bdc3` との試験マージが release-preflight、release、
  test-and-build、lefthook の 4 ファイルで競合した。作業ブランチは未マージ。
  Linux の依存導入と文書検証を統合しても、release PR の全検査・三OS/D2・出所照合、
  および既存の Git フックは保持する。単なる二枝間差分をマージ時の削除と誤認しない。

### 公開作業の再開

- `origin/master=f791bdc3` の4競合を解消。LinuxのFloem依存導入と文書分類を取り込み、
  文書検査は独立したworkflowへ分離した。必須チェック名、無条件のD2、必須coverage、
  pre-pushのIssue・依存検査と隔離Linux検査を維持した。
- `tmp/acceptance/resume-20261120/` の `master-merge-release-gate.log` は168件、
  `master-merge-ast.log` は8件成功。文書・開発ツール15件、ガバナンス94件、
  対象バージョン、公開対象2 crateのライセンスと未公開の確認も成功。
- `master-merge-wrong-pid.log` と `master-merge-wrong-pid-raw/` は、既知の誤PID
  単独ケースが元の0.5秒条件で通過し、子・パイプ・workerが回収された証跡。
  収集全件の過去の失敗はこの結果で置き換えない。
- KUC `0.8.3` が引き続き最新で、#240はOpen。GitHub APIでKLEのself-hosted runnerは0台。
  KLEの三OS実IME証跡とD2 Native Copy受領書は別物であり、合成入力や単独検査を公開前の
  代用にしない。リリースブランチのpush、PR必須チェック、公開は未実施。

実IME runnerの構成は `native-ime-acceptance.yml` に合わせる。各OSのログイン済み専用デスクトップで、
`KLE_NATIVE_IME_DRIVER` に実行ファイルの絶対パスを設定する。公開側の保護されたリポジトリ変数
`KLE_NATIVE_IME_DRIVER_SHA256_MACOS`、`KLE_NATIVE_IME_DRIVER_SHA256_WINDOWS`、
`KLE_NATIVE_IME_DRIVER_SHA256_LINUX` は、当該実行ファイルの承認済みSHA-256を指す。
ドライバーはアプリPIDに対するOS入力、独立した入力記録、同一フレームのKUC証跡と検証期待値を扱い、
既に稼働するOS入力サービスを使う。別のアプリを起動して測った描画や、共有コンソールへの設定変更は代用しない。
採取と検証は同じ公開runの自動ジョブで行い、本人による操作を合格条件にしない。

## 2026-12-07 再開

- ユーザーの中断指示で、一括クローズ4種の正規候補照合を追加した地点で作業を止める。
  `bind-bulk-close-candidate` は検証済み leaf manifest・source closure・branch catalog と
  既存の `bind-bulk-close-diagnostic` の出力を受け取る。レビュー済みの操作生成・dispatchと
  正規投影から候補IDを求め、採取物の原本ハッシュと照合する。出力は診断専用。
  次の検査は固定SDKから生成された候補と、`target/acceptance/kle-bulk-close-local-HZ2Ysg`
  の4ケースを照合し、別候補・別ケース・改変された原本を拒否すること。
  テスト側の固定入力は既存の `semantic_membership::canonical::tests::OpenFixture`
  から manifest、source bytes、branch catalog を取得できる。テスト用profileは公開証跡に含めない。
  その後、正式収集では検証済みplanから期待IDを導出し、Hostedのrun/job/artifact認証と
  全profile一致を先に確認する。ローカル診断を実行記録へ昇格しない。三OS実IME・D2は別途未完。
- タブグループの既定媒体検査 `just JOBS=1 tab-group-media-evidence` は6件を採取し、全件の
  入力・適用・安定フレームと固定原本との照合を完了（`current-tab-group-media-formal.log`、終了0）。
  同位置移動へ解除のアクション生成位置を結び付ける対照は旧コードで失敗、固定原本のファイル・
  SHA・生成範囲を要求した後は候補選択と受理の10件が成功した。ローカルの合成入力でありHosted証跡ではない。
- Hostedの解除では、私有の採取記録に候補、profile、run/attempt、候補SHA、媒体のハッシュを保存する。
  検証前とアップロード用のバイト列確定時に照合する。ローカルの契約テスト40件が成功。
  Hosted移動の接続と `HEAD:docs/v0-1-0-generic-interaction-mapping.json` の全候補分は未完了。
- 空名継続の最小回帰は未合格。現行公開KUCでは初回から同じAccessKit IDの入力欄を公開するが、
  KLEの実投影では開始要求が無入力8フレーム続けても消えず、開始確定に到達していない。
  `current-tab-group-rename-frame-diagnostic.log` はその観測のみで、改名成功ではない。
  KUCの公開full rootだけでも、初回lease保持は通知1回、同一対象のlease再投影は通知0回と再現。
  `current-tab-group-kuc-public-root-rename.log` と [KUC #209](https://github.com/HiroyukiFuruno/katana-ui-core/issues/209) を参照。
- crates.io と [KUC Release](https://github.com/HiroyukiFuruno/katana-ui-core/releases/tag/v0.7.8) で
  `0.7.8` を確認。Release の三 OS ツールは、KLE 自身の実入力受入証跡ではない。
  KLE workspace は registry の KUC `0.7.8` とフレームワーク `0.38.0` を使い、
  `just update` で互換範囲の推移依存を更新した。Git オブジェクト監査用の gix も更新した。
  固定 KatanA の参照テストだけはソース原本に対応する `0.36.1` を維持する。
- `hosted-ungroup-normal-unit-2/tests.log:1672` の正式 Python 本体は 1,622 件中 2 件失敗。
  失敗した EOF と資源回収の 2 ID は 12 月 7 日に既存の 0.5 秒期限で再実行し、2 件とも成功した。
  正式本体の全件合格に読み替えない。HostEffect 集中検査 39 件は同日に成功した。
- `#142` の FileTree は `0.7.8` に含まれる。KUC の行 ID・メニュー ID は操作対象の識別だけに使う。
  Storybook host は既存の探索スナップショットからディレクトリと Markdown を解決し、最終パスの
  同一入力で確定した選択だけを既存の保留入口へ渡す。破棄パス、不明 ID、空ディレクトリ、
  Demo グループ、古い group projection は保留操作を上書きしない。実行経路で保存と開く順番を
  検証するまでは、owner 直呼びのテストや合成入力の媒体を公開証跡としない。
- Floem の固定 revision は 12 月 7 日時点の upstream HEAD と一致。
  [KLE #15](https://github.com/HiroyukiFuruno/katana-language-editor/issues/15) と
  [Floem #1086](https://github.com/lapce/floem/issues/1086) は open。検査の無効化は行わない。
  `cargo tree --locked --target aarch64-apple-darwin -i block@0.1.6` で Floem からの依存を確認した。
- `kuc-078-app-stack-eight-exact.log` は、保持 root をヒープに移した修正後、以前スタックで落ちた
  8 ID をすべて操作の検証まで回収した。1 件合格、7 件失敗（終了 101）。見出し 3 件、整形・保存 2 件、
  および正式モードの対照 1 件は `InvalidObservation`、残り 1 件は同一入力内の Text/Undo/Text。
  ツールバーから検索を開く別試験は `kuc-078-keyboard-search-exact.log` で合格した。
  この回収結果は、旧バイナリで回した 24 ID の受領書に混ぜない。
- FileTree は公開 root を実際に複数 pass 描画し、途中 pass だけに選択の結果が出る現象を再現した。
  [KUC #206](https://github.com/HiroyukiFuruno/katana-ui-core/issues/206) に確定 pass の期待動作を記載。
  `kuc-078-host-focused-final.log` のディスク探索・ディレクトリグループ保存は 7 件成功したが、
  途中 pass の結果を KLE で適用せず、ファイルツリーからの GUI 操作まで通ったとは扱わない。
- `kuc-078-isolated-runner-test.log` は正式 Python 本体 1,622 件中 1 件が失敗（終了 1）。
  残る `test_previous_profile_receives_all_events_during_real_timeout` の単独再現は、事後時刻診断を加えた
  同じ 0.5 秒条件で成功。失敗時の起動・import・応答到達時刻を記録し、正式全件の合格とは区別する。
  `kuc-078-collector-process-recheck.log` は同モジュールの 6 件中 3 件が失敗。失敗時は
  起動計時から `Popen` まで 66–132 ms、子の import marker 未到達、応答 0 bytes。
  期限や回収条件は未変更。正式全件を先に繰り返さず、同じ cold 起動の最小ケースで再計測する。
  ファイル列挙中の重複確認と、`find_spec` が必要としない抽象基底クラスの読み込みを除いた後、
  同じ冷起動の6件、隔離の11件が通った。`kuc-078-isolated-runner-formal-recheck.log` は正式終了0。
  本体1,622件で失敗・エラー・スキップ0、後続の補助検査も回収済み。macOSのPython検査に限る。
- `kuc-078-governance-pinned-recheck.log` のガバナンス検査は 92 件全件成功。旧 `=0.6.1` と
  非固定 `0.7.8`、path 置換を拒否する条件を維持し、公開版 fixture と収集指紋だけを更新した。
- `kuc-078-shortcut-history-exact.log` は、公開 KUC shortcut-only 投影から確定フレームの通知を受ける
  `Primary+F` と既存ツールバーの 2 件が成功。同じビルドの見出し後Undoは失敗し、フレーム16の
  入力前後とも `Unfocused` だった。KUC 単体で ContextMenu → Toolbar Undo を行った
  `kuc-078-public-undo-rollback-split.log` では同フレーム10で入力前のみ観測があり、
  Storybook と同じ前後欠落はまだ再現していない。証跡不足を過去の選択データで代用しない。
- `kuc-078-search-multipass-final.log` は検索開閉、query 入力、discard 後の一度だけの切替、
  置換後のディスク保持の 4 件成功。`kuc-078-shortcut-ast-final.log` は AST 8 件、
  `kuc-078-storybook-clippy-recheck.log` は Storybook 2 パッケージの厳格 Clippy が成功。
  独立したディスク探索・グループ作成 1 件も `kuc-078-directory-group-clippy-replay.log` で再確認した。
- `kuc-078-public-ordered-history-prefix.log` は KUC 単体の切り分け。前置文字だけ異なる 2 入力で、
  AccessKit の本文は異なるが、外部Undo通知は操作・フレーム・位置が同じだった。
  [KUC #207](https://github.com/HiroyukiFuruno/katana-ui-core/issues/207) は前置編集の境界だけを依頼。
  通知へ `None` を返す診断なので、正しい Undo を証明したものではない。
- `kuc-078-source-roles-exact.log` は固定ソース参照と権限の 5 件すべて成功（5,931.45 秒）。
  8参照・12辺の役割分離、embedded/SDK 両入口の変異拒否、未承認 selection の公開拒否を回収した。
  この回帰は実行パスから媒体を発行せず、三OSの実績には含めない。
- 単独Undo/Redoのみ、真正な同一フレームの入力前選択と `Unfocused` の入力後を区別する。
  通常編集と同一入力内の編集・履歴混在には前後の選択を引き続き要求する。
  `kuc-078-isolated-undo-replay.log` は日本語IME後の実復元と拒否対照が成功（3/4）。
  `kuc-078-isolated-undo-app-replay.log` はコンテキスト整形・保存・Undoと検索が成功（2/3）。
  浮動ツールバーの見出し後Undoは入力前後とも `Unfocused` で失敗。別のIME選択復元は
  `kuc-078-ime-idle-checkpoint.log` で復元直後は一致し、次の無入力描画で不一致と確定した。
  `kuc-078-restore-idle-public.log` は投影再同期なしのKUC単体でも同じ不一致を再現。
  [KUC #208](https://github.com/HiroyukiFuruno/katana-ui-core/issues/208) は次フレームでの選択保持を依頼。
- `consumer_artifact_runner.rs` の `FullTextCommandSurfaceScenarioSession::new_consumer_artifact()` は
  fixture の描画で、三OSで実行しても KLE のネイティブ入力の証明にはならない。KUC 0.7.8 の
  [公開ツール](https://github.com/HiroyukiFuruno/katana-ui-core/releases/tag/v0.7.8) も独自ウィンドウを開く。
  KLE の確定フレームの KUC Unicode 観測と媒体を、信頼された実行元が取得した同じウィンドウ・
  同じ run の入力原本に結合する。receipt と同じ経路から持ってきた digest で自己証明しない。
- `native-acceptance` を有効にした Storybook の実ウィンドウに、受動的な収集経路を追加。
  `--interactive --workspace-path <絶対パス>` に `document.md`（内容は `☆` のみ）を与え、
  `KLE_STORYBOOK_NATIVE_IME_CAPTURE_DIR` には未作成の絶対パスを指定する。`--frames` は併用しない。
  `KLE_STORYBOOK_NATIVE_IME_CHALLENGE` は実行元が今回の起動用に発行した64桁の小文字16進数とし、
  実行元は観測上の process ID と起動時の値を入力原本側で照合する。
  入力フックはイベントを注入せず、最小化中の再配信も描画されるまで計上しない。IME 確定の最終フレームに
  KUC の転送 receipt と同一フレームの計測・hit test・AccessKit・PNG を結び付ける。
  `window-observation.json` はローカル観測であり、三OSの正式な来歴・認証、同じ run の OS 入力原本、
  正式 D2 receipt の代替ではない。`kuc-078-native-evidence-final-exact.log` の6件は、実KUC描画と拒否対照の
  ローカル検査。公式の `d2-native-receipt-check` は現在の同一 run の受領書がなく不合格。
- Markdown 操作が成功した後だけ、KUC の一度限りのフォーカス要求で本文へ戻す。Undo/Redo 自体は
  過去の選択観測を使わない。`kuc-078-floating-toolbar-history-recheck.log` の浮動ツールバー履歴26件が成功。
- 未読込・非対応文書で本文内検索を準備しないようにし、旧ウィンドウ回帰の `MissingActiveHost` 3件を
  `kuc-078-native-readonly-minimal-replay.log` で同じテストIDを再実行して回収した（3/3成功）。
  修正後の個別結果とは別に、`kuc-078-window-lifecycle-after-readonly.log` の macOS ウィンドウ回帰58件と
  `kuc-078-readonly-keyboard-search-recheck.log` のキーボード検索8件を全件回収した。
  macOSの隔離環境を要求する `native_copy` はこの回帰の対象外。三OSの実入力証跡は未取得。

## 2026-11-28 再開後の回収

- `branch-cut1-full-resume-20261127/full-audit.json`: 全1,329 IDを回収、1,327件成功・2件失敗・
  欠落/追加/重複/スキップ0、2,965入力の前後一致。Cargo実終了101。全件合格ではない。
- `both-exact-replays.log`: 失敗2件は修正後の同一バイナリで2件とも成功。FileCommandsの固定役割と
  12辺・14改変の条件、およびconsumerの`reviewed_selection_absent`と1回デコードを維持した。
  修正後の全件走行は別工程。古い成否と混ぜない。
- [ローカル全件検証の入口](../scripts/diagnostics/README.md) を追加した。旧実行・中断・既知失敗を引き継ぎ、
  同じソース・lock・バイナリでのexact再現が前提。旧実行を登録し、重複起動の拒否も実行して確認した。
  `just parity-status` の `legacy-collected` は旧receiptが揃ったという意味で、全件合格ではない。

## 検証済みと未検証

- 中断前の `branch-cut1-pause-static-final/` で書式、厳格 lint、正式 AST、linter と
  ワークフローの変異対照 7 件を確認。整形後に長さ上限を超えた 2 テストは、同じ ID・
  入力・拒否条件を保持してヘルパーに分けた。失敗した整形直後の検査もログに保持した。
- PC のコンパイラ列挙は 1,329 件（従来 1,308 件を全保持、新規 21 件、欠落・重複 0）。
  全件の実行結果ではない。`tmp/acceptance/resume-20261120/branch-cut1-static-6/pc_domain.log` に集合比較を記録。
- `branch-cut1-execution-1/`: fixed SDK と embedded 両方で実行必須 6 箇所とテスト補助 1 箇所を区別。
  分岐 15/16、直接 CD 対照 0/4、sealed scope view 1/1。失敗 5 件は別ログに保持。
  `branch-cut1-fixture-replay-1/` で同じ 5 ID がすべて成功。前後の 2,964 入力は一致。
  未結合 raw 7,659 件、候補 182 件、タブ分割 22/160 の母集合と拒否条件は維持。
- App 通常 432/446、Host 単体 1,454/1,463 が最後に回収した結果。残る失敗を KUC 側の
  公開契約と KLE 側で対応可能なものに分ける。KUC #137・#160 等は再開時に公開版と照合する。
- `isolated-history-observation-1/`: workspaceの単独Undoだけに真正なBeforeInputを使う実験で、
  観測2件と正式ASTは成功したが、既存Formatテストは変更せず実行して失敗（exit 101）。
  先行の `InvalidObservation` を越えた後、KUC復元とUIロールバックの両方が
  `Unavailable(Unfocused)` になった。差分は不採用。KUC #160の公開経路なしで
  観測ガードを単独で外さず、実復元とロールバックまで再検証する。
- Floem 経由の `block 0.1.6` の将来互換性警告は未解決。厳格 Clippy 合格とは別の公開ゲート。
- 同一の cold 起動・import・応答判定を 0.5 秒以内に収める条件は変更しない。
  `admission-rebind-normal-unit-1/tests.log` で正式 Python 検証を再実行し終了0。
  本体1,613件は失敗・エラー・スキップなし、後続cleanup/builder/resolver/relevant-git/tracked-link/sdk-aliasも完了。
  これはmacOSの結果であり、Windows/Linuxの正式実行、Rust全件検査、三OS実入力を証明しない。
  正式コレクション登録をレビュー済みの現物へ更新した。14件のhash差し替え・10件追加、
  611件不変・削除なし。ポリシー1,951件と診断の登録33件は別の対象であり、ポリシーは変更していない。
  起動時の再生成はしない。モジュール初期化・import・テスト登録をレビューした単位だけ固定する。

以下の証跡ディレクトリ名は `tmp/acceptance/resume-20261120/` 相対。これらのログはローカルに保持し、Git へ含めない。

## 再開順序

1. `git status --short --branch`、`git stash list`、`git worktree list` で保存地点を確認。
   `release/v0.1.0` の既存 checkout を使い、別 worktree は作らない。公開版 KUC と公開警告の解消状況は再確認する。
   依存コミットの参照先 #21 は旧 KAL v0.5.4 の証跡なので、push 前に今回の v0.5.5 に対応する検証・Issue 記録を照合する。
   検証対象ソースを変更した後は、正式Python検証やCIを起動する前に収集の入口だけを先に通す。

   ```sh
   rtk proxy env PYTHONPATH=scripts/testing python3 -B -c 'from pathlib import Path; from runner_platform.collection_admission import admission; print(len(admission(Path.cwd())))'
   ```

   これは正式検証が使う登録チェックと同じで、テストは起動しない。不一致ならレビュー対象を
   特定し、意図した差分のみを認証した後に同じ入口を通す。成功しても正式テストの代わりにはしない。
2. 次の全 PC は打ち切りなしで実行する。失敗箇所ごとの修正と再現を先に確認し、KRRを妨げず、
   KLE専用の検証領域で低優先度・1ジョブで動かす。

   ```sh
   cd /Users/hiroyuki_furuno/works/private/katana-language-editor
   rtk proxy just parity-status
   rtk proxy just parity-verify-local
   ```

   旧ドライバー `verify-branch-cut1-full.sh` は既存証跡を読むために保持し、直接再実行しない。
   新入口のrawログ・列挙・再現・タイミングは `tmp/verification/parity/` に保存する。
   固定ソースで全IDの不足・追加・重複・失敗を照合し、例外や測定期限を緩めない。
3. 既存の候補診断で未結合分岐を分類し、真正実行が必要な枝とソース補助を区別する。
   `three-os-current-static-audit/review.md` と `host-effect-final-intake-design/design.md` は次の設計候補。
   現在の公開 join は KUC 内で完結する証跡向けで、collapse の HostEffect 診断は別経路。
   診断結果を公開証跡にせず、同一 root の入力・効果・settled 媒体を一葉で認証し、全 leaf/profile の完全性は別に検証する。
   reviewed catalogの折りたたみ候補1行は、呼出し側の捕捉bytesと固定アクション経路から
   照合する。実行結果は発行しない。`active-collapse-reviewed-mapping-2/` の固定SDK回帰は
   改変・重複拒否を含め成功。公開用の `docs/v0-1-0-generic-interaction-mapping.json` は
   全件分が必要であり、この1行からは作らない。
   `reviewed-catalog-census-1/case.log` では固定SDKの182候補のIDを照合し、46件の
   reviewed行と136件の未マップを回収した。未マップ最多はタブ操作28件。
   カタログはテスト用profile（外部UI入力の原本なし）で生成しており、実入力・公開の件数ではない。
   診断行のclickはEnterで、検索次候補のpreview移動はeditor移動だけで代用しない。
   `collapse-document-real-2/` では、同じ実Storybook操作から両ファイルのディスク原本と
   active文書の観測を別ディレクトリに採取した。追加採取は診断限定で
   `KLE_TAB_GROUP_DOCUMENT_EVIDENCE_DIR` を指定した場合のみ保存し、旧ZIPには含めない。
   同変数を指定した `just tab-group-media-evidence` は既存の媒体・ソース結合検査後に
   補足とフレームを照合する。検証済みのローカル原本を再読取する場合は、
   `python3 -B scripts/testing/host_effect_collapse_document.py <媒体ディレクトリ> <補足ディレクトリ>`。
   Hosted診断で本文原本を回収する場合は、`kle-host-effect.yml` の
   `evidence_format=collapse-document-v1` と post-run の `--require-collapse-document` を組み合わせる。
   三OSすべてで認証済みZIP内の原本が必要。旧形式の既定動作と正式公開ゲートは変更しない。
   `group-transfer-five-case-ci-1/` では、既存4件にクロスグループ移動を加えた5件を
   実Storybook rootから採取した。各3フレームと固定ソース結合を検証し、同位置で所属を
   移す操作の保存成功が1回であることを確認した。品質CIでも5件目を必須とするが、
   ローカル合成入力は三OS実行の結果ではない。
   `same-slot-ungroup-six-case-1/` で同位置のグループ解除を6件目として実Storybook rootから
   採取した。先頭のアクティブタブだけがグループから外れ、タブ順・本文・選択と
   他の文書を保持し、保存がちょうど1回成功した。未所属だった場合は別の実操作で
   保存なしを確認した。初回は固定ソースのマーカー不一致で終了1。
   `same-slot-ungroup-replay-2/` で固定SDKの `Some(None)` 分岐・同位置アクション・
   dispatch・所属解除ハンドラーと結合し、原本6件の検証を回収した。
   同じログの旧マーカー期待の負例の失敗は保存し、公開合格とは数えない。
   `same-slot-ungroup-final-4/test.log` は終了0。正式AST8件、未所属対照1件、新規採取6件、
   フレーム検証と固定ソース結合の生成・再検証、受理62件、CI契約10件を回収した。
   ガバナンスは継承環境変数を異常値にして92件成功。収集マニフェストの変更はレビュー済み4件のみ。
   品質CIには6件目を必須として配線したが、Hosted実行と三OS実IMEは未検証。
   `ungroup-host-effect-diagnostic-2/test.log` は終了0。検証済みplanの候補ID・分岐ID・構築位置から
   移動と解除を選び、既存の同一rootのソース・媒体再構築後に対応する証跡だけを受理する。
   上位6件・フレーム受理67件・正式AST8件と、両ケースの保存済み実フレームを再検証した。
   この診断は実行認証ではない。解除のHosted採取・公開用の同一run結合は別に残る。
   `select-host-effect-stage --case` は正規planを再構築し、移動または解除の
   どちらかに対応する一意なin-process stageだけを選ぶ。診断受理と同じ分岐照合を使い、
   nativeのみ・重複・非正規leafを拒否する。従来のcollapse入口は維持。
   `host-effect-stage-select-1/test.log` は終了0、選択・受理・CLI13件と正式AST8件。
   Hosted producer/post-runへの接続と実ジョブの回収は未完了。
   KUC 0.6.1 の公開root AccessKit参照は
   digestのみであり、KLEで独自に直列化したツリーをその原本として代用しない。
4. 三OSの日本語実IME、正確な色付き `⭐️`（U+2B50 U+FE0F）、計測、hit test、AccessKit、
   同一 run の媒体と出所を揃え、既存の正式公開前検査を通す。KUC に汎用 UI、KLE に中立編集、
   非公開 Storybook host に文書状態と I/O を置く境界は維持。Draft PR #16 のレビュー・必須チェックを経て公開する。

### 次の依存更新と全Rust検証

- KUC v0.7.0候補はPR #163、確認した公開版は0.6.1。依存先に未公開のpath/gitを設定しない。
  registry公開後、直接依存は最新安定版への移行を評価し、推移依存はその制約内の最新版に更新する。
  API差分は内部の接続で吸収し、旧版専用の互換層は残さない。
  KUCとeguiを直接扱う接続の版整合は汎用APIから分けて確認し、既知のHost/Appの失敗を元の実経路で再現する。
  Cargo manifest/lock以外に、KUC checkoutが `source-closure.yml` の3箇所、
  `source-closure-generation.yml` の2箇所、`kle-host-effect.yml`・
  `release-preflight.yml`・`release.yml` 各1箇所にある。
  `kuc_release_set.py` の承認版とRustの公開・品質CI契約も同時に照合する。
  Git SDKの固定試験原本に含まれる同じ番号は置換対象ではない。
  `rtk proxy just kuc-upgrade-replay tmp/acceptance/kuc-upgrade-<candidate>` で
  [固定26 ID](v0-1-0-kuc-upgrade-replays.json) を確認する。出力先は毎回未作成の専用ディレクトリにする。
  v2では、従来の24件に実際の `functional_editor` バイナリでのShift+Enterと通常キー編集
  （Home直後のDeleteを含む）を追加。3バイナリの同一性と各件の終了結果を記録し、
  未実行・欠落・失敗がある状態で長時間の全件検査やpushを再試行しない。
  Host 10 IDは `host-full-after-notification-1/tests.log` と `boundary-repair-1/host_all.log` の
  和集合（修正済みの旧IMEケースを対照として保持）。App 14 IDは
  `app-full-after-notification-1/tests.log` と `app-after-dependency-1/tests.log` の失敗集合が一致した結果。
  正確なIDが消失・失敗・skipなら回収して修正する。旧native除外1件は三OS実入力の別義務で、
  この限定検査の成功を全体・native・公開前検査に代用しない。
  `kuc-upgrade-baseline-061-1/result.json`: KUC 0.6.1で24件を各1回実行。
  Host 1成功・9失敗、App 14失敗、欠落・実行基盤エラーなし。失敗23件の実終了コードは101、
  入口の実終了コードは1。ソース・lock・両バイナリの前後hash一致。成功した旧IMEは元から回復済みの対照。
  このbaselineから候補版の合格を推定せず、新しい出力先で同じ24件を再実行する。
  検索2件の起点は異なる。ツールバーで開いた直後のqueryフォーカスはKUC #130、
  本文の `Primary+F` が表示切替に届かないのはKUC #138のshortcut-only公開経路を使う。
  KLEに生キー監視や可視メニューを足さず、公開版を用いて両経路をそのまま再検証する。
- 旧Rust失敗2件の再現は合計3656.10秒だった。次のsource/lock固定後は既存の専用入口で再現してから全件を回す。
  調査で同じbranch catalogの正規化を反復している経路を確認した。最適化する場合も再利用できるのは
  同じ不変入力から生成した正規bytesのみ。外部bytes比較、embedded/SDKの両入口、14改変、
  consumerの拒否理由とデコード回数、期限は維持し、同一条件の測定前に高速化を主張しない。
