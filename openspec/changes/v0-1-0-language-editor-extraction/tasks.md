# Tasks: katana-language-editor v0.1.0

## 実IME証跡の公開候補への固定

- [x] 非公開Storybookの実IME照合CLIで、外部indexのダイジェストに加え、呼び出し元が独立に選んだcheckout SHA・run ID・attemptを必須にした。三OSで内部整合する証跡一式でも、期待値のいずれかが異なれば拒否する。合成入力と実KUC描画を使う照合回帰を含む8件が成功した（`native-ime-run-identity-test.log`）。この検査は実IME入力の出所を認証しない。
- [x] 専用ランナーを使う前の読み取り専用事前検査を追加した。三OSのOS・ラベル・空き状態とAPIページの完全性を検証し、別用途ラベルとの兼用を拒否する。ガバナンス101件が成功し、実GitHub APIでは登録0台で終了1となった（`native-ime-runner-admission-live.log`）。これは実入力の可否判定や公開受入ではない。
- [x] 候補run/attemptの認証済みGitHub APIから、三OSの専用ジョブと実行ステップを照合する入口を追加した。成功済み `release-preflight` の run `50413841741` も専用ジョブがなければ拒否する。APIのtrigger SHAは、PRのマージ候補checkout SHAや証跡原本を証明しない。
- [x] 専用ジョブの公式ログ、GitHubのworkflow参照SHA・アップロードID・ZIP digestを照合し、三OSの原本から外部indexを組み立てて既存Storybook検証器へ渡す入口を実装した。run `50413841741` は専用ジョブの欠落で入り口が拒否した。認証済み三OS正例は未取得。
- [x] 正式なRelease workflowでD2とは別に実IMEの同一run検証を必須化した。欠落はタグ作成・GitHub Release・crates.io公開の前で拒否する。
- [x] 非公開Storybookの `--verify-native-ime-platform` は実行OSと独立に指定した候補・run・attemptを照合し、公開側と同じ検証を通った原本のバイト列から公式ログmarkerを組み立てる。自己申告のmarkerを公開証跡として受ける経路は追加しない。
- [x] 三OS専用の採取workflowをReleaseへ接続した。Storybookを実ウィンドウとして起動し、承認ハッシュに一致する外部IMEドライバーの入力記録とアプリ側の描画をPID・challenge・候補・run/attemptで結合する。OS別検証に成功した原本だけをuploadする。D2は既存正規参照に固定のIME workflowを追加した形だけを許可する。
- [x] 専用採取matrixを起動する前に、GitHub-hostedのジョブで三OSのドライバーハッシュ設定を検査する。未設定と形式不正をOS別に報告し、ハッシュ値を出力しない。設定の形式チェックをrunnerの稼働や実IME証跡の確認とは区別する。
- [x] 各専用runnerで配置されたドライバーをビルド前に照合し、採取時に実行する別コピーも照合済み原本から生成する。公開証跡の検査では、各OSの配置照合とビルドの成功がAPI記録に含まれないrunを拒否する。
- [x] 採取中はStorybookと外部ドライバーを共通の絶対期限で監視し、先に失敗した側を報告して両方を回収する。片方だけの成功や期限切れで原本を結合しない。
- [x] KUC原本と期待値のrunner識別子を、認証済みGitHubジョブのrunner名と完全一致させる。別名で揃えた原本・期待値は、ZIPとログのハッシュが一致していても拒否する。三OS分離の数値runner ID照合は維持する。
- [x] 公開rootのPNGをデコードし、KUCが返した `⭐️` と対照 `☆` のhit test矩形から得る画素を、同一frameのRGBA観測と比較する。実KUC描画のPNGは変えず対照の切り出しと周辺ハッシュだけを再生成した候補を拒否する。合成入力の回帰を実IME証跡には数えない。
- [x] OS入力原本では番号付きの変換・確定列を要求し、KUC成果物の最後の変換・確定番号を原本へ照合する。欠番と分割確定を維持し、0・重複・逆順、原本不変のまま成果物の番号とダイジェストだけを変更した候補を拒否する。
- [ ] 三OSの専用ランナーを登録し、独立したOS入力記録・KUC期待値を出力するドライバーを配置する。三OS別のドライバーSHAを保護された設定に固定し、同じ公開候補runで実入力証跡を回収する。ローカルの合成入力を代用しない。
- [ ] KLE専用の三OS実行で証跡を採取し、認証済み経路から取得した外部indexと候補IDを使って正式な公開前検査へ接続する。D2 Native Copyと公開後のKatanA #336は別条件。
- [x] IME採取workflowの正規参照を、既存テストID・subTest条件を維持したまま三OS必須1件として登録した。`collector-contract-preflight` をガバナンス検査と正式収集の前に置き、登録ID・設計台帳・D2固定写しの不一致は全件起動前に拒否する。
- [ ] 現候補の正式収集を同じ0.5秒条件で合格させる。`after-native-policy-rebind-isolated-runner.log` は本体1,630件中8失敗。設計台帳と固定写しの2件は事前検査で修復確認済み。残り6件は収集タイミングで、代表4件はimport記録なし・フレーム読取0回で501〜503ms。限定12件の成功を全件の代用にせず、次の全件起動前に同じ層の再現と修復を確認する。
- [x] 子のcheckout importを、照合したバイト列をそのままコンパイルする形へ変更した。spec解決後の置換は拒否し、親子の原本台帳、有効な旧bytecodeの拒否、0.5秒の期限、子・pipe・workerの回収を維持する。`verified-loader-paired-comparison.jsonl` の交互16実測と `verified-loader-phase-diagnostic.jsonl` の診断4件は終了0だが、速度の上限改善や正式全件合格を示すものではない。診断の標準ライブラリ事前importは110〜116msで、次は実運用の起動条件に結び付けて調べる。
- [x] `main_only` の実行スクリプトにも同じ原本照合ローダーを使い、bootstrap の台帳解析とハッシュを同じ読み取り結果に結合した。macOSの実子で定義を収集し、テスト本体は未実行と確認。原本が異なる場合はコンパイル前に拒否する。正式収集の期限超過は別の未解決事項とする。

## タブグループ証跡の受け渡し

- [x] GitHubで認証した候補SHA・run/attempt・job/artifact情報と媒体原本を、固定Rust診断に
  成功した三OS分の組として保持する実装を追加した。既存CLIの表示・全profile照合・診断扱いは維持。
  関連単体37件とrunner区分1,951件の照合が成功。実GitHub runは未回収。
- [x] 既存タブグループ4ケースを実Storybook rootから実行し、保存前後・媒体・固定原本との
  結合を確認した。`collapse-intake-real-media-1/test.log` は終了0、3フレーム×4ケース。
  ローカルの合成入力は三OS実IMEや公開合格に数えない。
- [x] 折りたたみの入力前・適用後・安定後に、両文書のディスク原本と実ownerの
  本文・選択・編集revisionを採取した。入力側の `second.md` から `document.md` への正常な
  切替と、両ファイルの不変性を分けて検証した。`collapse-document-real-2/test.log` は既存
  4ケースと各媒体検証・固定ソース結合が終了0。旧診断ZIPとは別の補足に限る。
- [x] ローカル原本を媒体検査後に再照合する入口を追加。既存実行の補足を受理し、
  serialの違い、別root、未選択の文書を含むディスク原本の改変を拒否した。
  旧診断ZIP・公開受理条件は変更していない。
- [x] Hosted合成診断に別の明示形式 `collapse-document-v1` を追加。実行の形式選択、
  ZIPのメンバー集合、事後検証の指定が一致しない場合は受理しない。採取時の上書き防止
  claimを保持し、元のメンバー集合と必要な補足だけを別のアップロード用ディレクトリへ
  出力する。ローカルの実キャプチャで両形式のZIP往復を確認。GitHub上の実行は未回収。
- [ ] 後段で同一runのKUC・host証跡と全leaf/profileを照合し、必要なnative入力を結合する。
  診断結果だけでは最終受理を発行しない。KatanA #336は公開後の別件。
- [x] reviewed catalogの既存折りたたみ候補1行を、捕捉済みヘッダー・ディスパッチ・
  ハンドラーの固定SHAと正規分岐に照合してから置換する。別checkoutには依存しない。
  `active-collapse-reviewed-mapping-2/` の固定SDK回帰と正式ASTは終了0。
  この結果を公開用全件mappingや候補全体の統合検証の代わりにはしない。
- [x] 固定SDKとテスト用profileで既存の全カタログ生成入口を通し、182候補のIDと
  reviewed行の重複なしの対応を照合した。46 reviewed／136未マップ、最多はタブ操作28件。
  `reviewed-catalog-census-1/` のcensusと正式ASTは終了0。実行・合格・公開は主張しない。
- [x] クロスグループ移動を品質CIの必須媒体検査へ追加。旧4件を保持し、5件すべての
  3フレームと固定ソース結合、CI契約9件、ガバナンス91件、正式ASTをローカルで確認した。
  `group-transfer-five-case-ci-1/` を参照。Hosted三OSは別工程。
- [x] グループ解除を品質CIの必須6件目へ追加。実Storybook rootで同位置の所属解除・
  保存1回・順序/アクティブ文書/本文の維持と、未所属タブの保存なしを別々に確認。
  `same-slot-ungroup-final-4/` に新規採取6件、固定ソース結合、受理62件、CI契約10件、
  正式AST8件を回収。ガバナンス92件と収集登録の照合も成功。ローカルの合成入力であり、
  Hosted・実IMEを証明しない。
- [x] 同位置解除の媒体をin-processのHostEffect診断受理へ接続。検証済みplanが期待する
  固定候補・単一分岐・構築位置を先に確定し、移動との交差・誤ったanchor・native種別を拒否する。
  `ungroup-host-effect-diagnostic-2/test.log` は終了0。公開実行やHostedの成功には数えない。
- [x] 移動・解除の診断対象を正規planから一意に選択できるCLIを追加。媒体受理と分岐判定を共有し、
  native・重複・非正規IDを拒否する。`host-effect-stage-select-1/test.log` で対象13件と正式AST8件が成功。
- [x] 同位置のグループ移動と解除の候補選択に、固定KatanA原本のアクション生成箇所の照合を必須化した。
  旧実装で移動に解除側の生成位置を結び付ける対照が失敗することを再現し、修正後は10件が成功した。
- [x] Hostedの解除採取時に選択結果と媒体原本を結び付け、検証時とアップロード直前の候補・profile・runと比較する処理を追加した。
  複数の採取結果は混ぜず、旧形式は維持する。ローカル契約40件を回収したが、実Hosted runは未取得。
- [x] Hostedのグループ間移動を専用形式と媒体検査に接続する。ローカルStorybookの合成入力で採取・由来照合・Rust媒体検査を確認済み。正式なhosted証跡、実IME証跡とは区別する。
- [ ] GitHub上で候補コミットに固定したグループ間移動の三OS診断を実行し、認証済みアーカイブを回収する。
- [x] 位置が変わるタブ移動を、同位置の所属移動・解除とは別に検証した。固定 `drag.rs:60-65` の構築と `process_reorder.rs:24-69` の順序変更・所属変更・アクティブ文書維持に対応し、実Storybook rootへのポインター入力で、反映前後のタブ順、所属、本文、保存回数を確認した。最終ソースで関連10件・正式AST8件が成功。汎用入力・描画はKUCのままで、これはローカル合成入力の結果。
- [x] 位置が変わる移動の入力・適用・安定後を専用の媒体ケースとして採取し、ローカルで固定ソース5箇所・KUC stage・execution/media record 13ファイルを照合した。Storybook 10件、媒体受理70件、AST 8件が成功。実キャプチャへの同位置効果と本文の差し替えも拒否した。合成入力を実IME扱いしない。
- [x] 位置変更の専用ケースをGitHub採取・認証・回収の入口へ接続した。ローカルStorybookで採取した原本13件を固定ソースに結合し、形式・試行番号・媒体差し替えを拒否した。関連54件、静的テスト台帳照合、638パスの収集アドミッションが成功した。GitHub上の実行は未実施。
- [ ] 全件対応表を含む候補コミットで、位置変更の三OS診断を実行し、認証済みアーカイブを回収する。正規候補選択は構築位置・分岐ID・原本ハッシュを要求する。三OS実IMEとD2は別条件として維持する。
- [x] タブの配置が変わらないドロップを、固定 `drag.rs:60-67,74-107` で所属維持・未所属維持・所属先未確定の三分岐に区別した。条件・所属検索・戻り値・ガード・後続処理の改変を拒否する固定原本テスト6件を回収した。操作が発行されない分岐は成功した移動の候補に数えない。
- [x] 同じグループ内の隣接境界と、未所属の同位置をStorybookの実rootへのポインター入力で別々に検査した。開始・ドロップ後に順序、所属、本文、保存ファイルのバイト列と更新時刻を保持し、移動の適用通知がないことを確認した。最終ソースで2件・AST 8件・fmtが成功。ローカル合成入力であり、所属先未確定の実行や三OS実IMEの根拠にはしない。
- [ ] タブメニューの一括クローズ4種を独立した証跡にする。固定 `tab_context_menu.rs:47-62` の生成と `dispatch_secondary.rs:29-32` の分岐、既存 `public_menu_close_scopes_wait_for_advance_then_update_the_same_root` の入力・適用を結び付ける。各操作の保持タブ・active・閉じた履歴・保存を区別する。固定 `process_tabs.rs:5-95` の一括操作はピン留めを保持し、単独クローズのdirty確認は通らない。KUCの既存メニューとKLEのopaque転送はそのまま使い、KatanA実ホストは公開後の別件とする。
  - [x] 4種のローカルStorybookポインター入力・適用・安定後のPNGとforwardingを採取した。型付き予約・適用通知を同じフレームに照合し、適用前は保存原本不変、適用時にV2保存1回、安定後は再適用なしを確認した。4ケースの保存順・active・原本ハッシュは独立照合でも一致。ピン留め・履歴は既存のホスト回帰9件を別に回収した。
  - [x] 4種のローカル媒体を、それぞれ固定原本のメニュー生成・dispatch・処理・保存の4範囲へ照合した。12フレームと保存原本を操作ごとに16ファイルのハッシュへ固定し、別ケースのフレーム、保存順と診断申告の同時改変、ソース範囲の改変を拒否した。最終再照合・Rust 4件・AST 8件・fmtが成功（`bulk-close-fixed-binding-*-final.log`）。通常のfunctional intakeはこの診断を拒否する。
  - [x] `document.tab-operation-family` のレビュー済みメニュー経路から4操作分の正規候補IDを決め、固定SDKの分岐・候補・ローカル採取物を照合した。別操作の候補との結合12通りはすべて拒否した（`canonical-binding-final.log`、最終版終了0）。
  - [x] 固定 `app/action/mod.rs:82-112` の共通処理を正規候補の照合に追加した。Othersも含め、dispatch後に実行する文書プレビューと文書連動URLタブの掃除を、個別ハンドラ内の呼び出し有無と区別した。固定原本に成功し、掃除の呼び出しを削除した対照を拒否した。
  - [x] Storybookの予約済みメニュー操作4種がプレビュー処理の未提供を正しく報告するようにした。ホスト26件で、保存・履歴・ピン留め・再実行抑止・古くなった対象の拒否も確認した（`bulk-close-outer-host.log`）。
  - [x] `Close All` の実KUCルート回帰にピン留めありのケースを追加した。適用前の文書不変、同じレコードIDとパスの保持、閉じた非ピン留め文書の履歴順、適用後のAccessKitと再適用なしを検査する。表示資源の解放は別条件とする。
  - [x] 同じKUCルートの `Close All` から `Restore Closed Tab` を実行し、予約時は文書・履歴・原本を保持し、適用時だけ履歴末尾を1件選択して戻すことを検査する。ピン留めID、復元後の順序、残った履歴、保存報告、AccessKitを照合する。
  - [x] 固定 `app/action/mod.rs:98-112` と `app/document.rs:19-62` に沿って、一括クローズ後のアクティブ文書が未読込なら既存の選択経路で読み込む。実KUCルートから `Close Tabs to Left` を実行し、予約時の不変、同一タブID、変更されていない原本、日本語とVS16付きの星を含む本文のAccessKit表示を確認した。これはプレビュー・URL資源の解放や実IMEの証跡ではない。
  - [ ] 実際のプレビュー所有者に接続し、4操作について閉じた文書のプレビューとURL資源を解放する。残存文書の資源、遅延結果の失効、アクティブ文書の再選択を実処理で検証する。未提供診断は実行の成功に数えない。
  - [ ] 4種の証跡を正式な実行記録へ結合して三OSで検証する。ローカル診断はclosed preview処理や実IMEを証明しない。
- [ ] 継続改名を固定KatanAどおり変更時に反映し、同じ投影を更新しても選択と確定済み変更を保持する。KUC 0.8.3では開始通知は到達するが、入力後の同一対象の再投影で表示と通知が消えることをKUC単体の対照で再現した。[KUC #240](https://github.com/HiroyukiFuruno/katana-ui-core/issues/240) の修正版公開後、KLEの連続改名と古い通知を拒否する回帰を同じ入口で再実行する。

## 2026-11-28 再開後の回収

- [x] KUC更新前にHost/Appの既知回帰を完全IDで固定した。現行0.6.1の
  `kuc-upgrade-baseline-061-1/result.json` で24件の実行と生ログを回収した。
  Host 1成功/9失敗、App 14失敗。runnerの診断94件と収集登録638入力は通過。
  公開0.7.0取得後の同ID再検証、全Rust、三OS実入力、正式公開前検査は別工程。
- [x] 正式Python収集の登録を独立レビューと当該コミットの原本に照合した。14件更新・10件追加・
  611件不変、ポリシー1,951件と同一起動の0.5秒条件は維持。macOSの
  `admission-rebind-normal-unit-1/tests.log` で本体1,613件と後続domain検査を通過した。
- [/] 不要な全件検証を再起動しない入口を実装した。`just parity-verify-local` は既知失敗のexact再現と
  同一source/lock/binaryを確認し、未回収・原因不明の中断・重複を拒否する。正式ゲートは維持する。
  実Cargoの回帰と既存診断86件が成功し、旧実行の重複起動拒否も確認した。
- [x] 旧全PC1,329件を回収し、2件の失敗を修正後の同一バイナリで再検証した。
  `branch-cut1-full-resume-20261127/full-audit.json`: 1,327成功/2失敗、欠落・重複・skipなし。
  `both-exact-replays.log`: 2件成功。12辺と14改変、専用役割の正しい固定原本、公開形式bytes、
  `reviewed_selection_absent`とデコード1回を保持。旧全体失敗を合格に書き換えない。
- [ ] 変更がまとまった段階で現候補の全PCを正式に再実行する。実入力・媒体・三OS・公開は別工程。

## 2026-11-20再開バッチ

- [ ] 認証済みFileCurrent sourceと実branch/siteの限定接続を実装・検証する。
  設計はbranch-execution-support.md。原raw7659/182/22/160と旧拒否を維持する。
  private sealed view/checked CDを使い、元16件・直接対照4件・view対照1件を保持する。
  source認証を実行済みへ昇格せず、未知Open/ExecutionRequiredとglobal拒否を残す。
  旧1308 ID+予定21 IDの実列挙・正負・wire oracle・全PCを回収してから完了とする。
- [x] 全PCで発見した元の6失敗を、元の受入条件を保って個別に修復・再検証した。
  `parity-full-source-1`: 本体1190件中1184成功/6失敗、11983.75秒、ignore/filter各0。
  core217件成功、2845入力の前後一致実0。失敗時打切りで未実行の参照46件も別途全成功し、
  同一2845入力を再照合した。旧1168件のID全保持、現在1236件に追加68・欠落/重複0。
  NotCaptured親fixture、profile入力不一致、役割参照257/277の母集合差、元の欠落理由3件を
  個別に修復し、`source-repairs-and-idle-1`で元6 IDを全て再実行して成功した。
  役割参照は旧210 keyの包含と固定台帳230 keyの全一致を別々に検査し、期待errorは維持した。
  新解析21unit・旧typed2件・診断3件・profile6件・上位14改変の拒否も成功した。
  上位検査2185.31秒は以前の2180.72秒に対する高速化を示さず、性能採否は未完了。
- [ ] 修復後の全PCを全target・失敗時打切りなしで回収する。
  1262件のcompiler listingで元1236件を保持し、追加26・欠落/重複0を確認した。
  さらにFileCommands統合後の`file-family-static-4`で、旧1262件と新46件が1308件として
  完全一致した。旧ID欠落・新ID欠落・余分・重複は全て0で、列挙は実行成功ではない。
  元6件の個別成功を全PC成功へ読み替えず、FileCommands統合後の全母集合を再照合する。
- [x] 入力観測fixtureの境界違反と関数規模違反を修復し、正式静的検査を通した。
  `boundary-policy-2`: workspace厳格lint、linter298単体/2結合、正式ASTが実0、2865入力一致。
  生成/描画を許可せず正規KUC観測型とBefore/Afterだけを限定許可し、
  foreign/偽alias/未知member/widget/関数参照escapeおよび既存raw/closed/sealed拒否を保持した。
  新試験で観測DTOのproduction読取りを誤って禁止した入力は、既存Hostの責務に照合して
  同じ入力を正例へ移した。描画driverのproduction拒否は維持した。
- [x] source参照closureの限定検査を元の母集合で再検証した。
  `source-reference-integration-5`: source population3件・source由来profile2件・
  元の固定dispatch pin1件とPC Clippyが成功、1418入力の前後一致実0。
  元22件は既存4 selectorの一致集合でありfamily全50件ではない。
  集合SHAと182/22/160・raw8/7659・全理由を維持し、期待数は変更していない。
  上位embedded/SDK正例先行と14改変拒否はcut4で成功。全PCは別の必須未完工程。
- [ ] 旧IME回帰を残し、同rootで実入力・Undo/Redoを完了させる。
  `sealed-ime-integration-3` はworkspace厳格Clippy・287単体/2結合・正式ASTが実0、
  Host root15件は13成功/2失敗、2826入力の前後一致実0。旧MissingObservationは未修復。
  その後`source-repairs-and-idle-1`と`boundary-repair-1`で旧IMEの同root Undoを回復した。
  後者Host全1463件は1454成功/9失敗、結合47/doc8成功、2865入力一致。
  前者から失敗9 IDの増減はない。新sealed IME/AX Undoの失敗は残る。
  新caseは日本語確定後の本文/選択/履歴/ディスク検査後、UndoでInvalidHistoryObservation。
  診断の開始viewはFocusedEditable/Some、失敗後の現在rootはUnfocused/None。
  現在rootの読取値をAfterInput証拠と誤認せず、before-only偽装で回避しない。
- [ ] FileCommands全6件を登録・可用性・dispatch/guard・terminalまでsource由来で結合する。
  A+Bの43固定入力・6x7field・48可用性入力、C+Dの全6実経路、E/Fの
  canonical/提供SDK/final bytes接続をactiveへ統合した。新規64/既存25の範囲を照合した。
  `file-family-static-4`のworkspace厳格lint・linter298単体/2結合・正式ASTは実0、
  全2929入力の前後SHA一致。新20+17+9 unitの実行と元の全正負検査は未完了。
  Save単独・raw4・全6登録は別domainであり、既存33pin/47登録/母集合/理由を保持する。
  branchless登録を偽のbranch IDへ変換せず、source解決を実行/media/native成功へ昇格しない。
- [x] 依存更新後のStorybook通常検査を元の入口・全446件で回収した。
  `app-after-dependency-1`: 432成功/14失敗、1043.41秒、ignore0、1680入力の前後SHA一致。
  失敗14 IDは前回と同一で、追加失敗/回復各0。native1件は別必須工程として未合格。
  回収完了を不具合修復・App全体や公開ゲートの合格へ読み替えない。
- [x] 2026-12-31 本人承認の判定を実装：初版は本体・eguiとKUCを含む全非Floem経路の将来互換警告ゼロを守る。
  macOSで10メンバーの警告ゼロと公開判定の回帰174件を確認。公開候補でのB6・三OS CIの合格とは区別する。
  全体検査・警告出力は残し、非公開Floem限定の既知警告だけ#1086へ分離する。過去の上流待ち記録に優先。
  再評価は上流修正後。公開対象の追加は別判断とし、実IMEやD2の要件は維持する。
  workspace lintは実0だが、Floem→wgpu27→metal/block0.1.6にCargoの将来互換警告が残る。
  `workspace-future-incompatibilities-1.log` と依存逆引きを回収。公開依存の修正有無を確認し、
  警告抑制・feature除外・履歴削除で公開前ゲートを通さない。
- [x] 同一起動のcold読み込み・応答判定0.5秒を維持した正式Python全工程を回収した。
  `normal-unit-path-syntax-1/tests.log`: 正式main1613件、317.884秒、failure/error/skip各0。
  元の既存profile併用・不正frameの元例外証跡検査も成功。後続のcleanup9/builder17/
  resolver/relevant-git/tracked-link/sdk-aliasも成功し、全626入力の前後一致は実0。
  旧1939割当を完全保持して新12件だけ追加。純粋な文字列形式判定のみを有界再利用し、
  ファイル実体・hash・profile通知・回収を毎回維持する。期限延長・予熱・検査分離なし。
  直前の`normal-unit-formal-repairs-2`の1601件中2失敗は履歴として保持する。
  このcutの成功をRust・三OS・公開前検査全体の合格へ読み替えない。
- [x] Activeのworkflow限定検査を元の集合で成立させた。
  `active-workflow-cohort-261-rust-helper-rerun-3.14.3.log`: legacy201とportable60の実261件、
  failure/error/skip各0。失敗したstructure検査の除外は撤回し、不足していた
  `validate-total-mapping` のRust helper/module/command/usageを実装した。
  Rustコンパイル・正式cold全件・Windows実junction・三OS公開証跡の合格ではない。
- [ ] 通知履歴cut4の型接続不備と、実prepared処理の否定/rollback検査を修復する。
  `history-idle-verify-4/check.log`: `scope/owner.rs:17` でObservationModeとOptionの不一致、実101。
  runtimeテストは未到達。分類helper成功をtransaction原子性の証拠へ読み替えない。
- [x] UIに依存しない編集coreの独立Rust検査を実行・回収した。
  `core-independent-verify-1`: all-featuresで単体165・結合9・doc43件が成功、失敗/ignore/filter各0。
  core/Cargo全89fileのsource前後一致も実0。Host・native・全workspaceの合格へは読み替えない。
- [x] 保存処理SourceDraft統合後の限定active検査を完了した。
  verify16は通常11・元SDK診断4・多重度2件と厳格Clippy前後が成功。
  helper分離後KAL component3では追加SourceDraft指摘0、旧コピー元の別2指摘だけが残った。
  独立レビューP0/P1なしを回収し、30新規fileと診断envelopeをactiveへ統合した。
  統合した31fileは準備版とbytes完全一致。source_closureのmodule登録1行を追加した。
  内部参照の公開範囲も統合し、`active-file-save-source-cut-4` は17件・厳格Clippy前後・
  source before/after全2794file一致が実0。保存実行・全PC・canonical/native合格とはしない。
- [ ] idle履歴修復を元の実経路で成立させる。
  後続`notification-host-source-cut-6`で元media/io/Bold/stale各1件・通知19件・
  selection分類1件・idle2件が成功し、source1654file前後一致実0。
  元incompleteはSaveHistory InvalidObservationで実101。lint/AST修復と、
  未実施のfocused/read-only/外部IO rollback/selection-only実completion検証は残す。
  以下のcut2/3の失敗は過去の修復経過であり、cut6の成功や未対応を上書きしない。
  後続`history-idle-verify-3` は厳格Clippy実0。ASTはidle関数31行の責務分離指摘で失敗。
  現在点の同本文比較へ直しただけでは元のmedia/ioは失敗したため、実プロセス観測で
  pending/currentと正規入力効果の順序を追跡し、helper成功で代替しない。
  `history-idle-verify-2` はcheck・idle新規2件・元の古い投影拒否1件・実Bold1件成功。
  媒体writer失敗後Undoと初期focus後undo0は元入力のまま失敗した。
  helper成功を実経路の修復へ読み替えず、Body比較の選択範囲とIME commit経路を再解析する。
  厳格lintは追加したoptional観測pairの型複雑度で失敗し、ASTも未合格。
  incomplete検査の実失敗はContractCheck内SaveHistoryのInvalidObservationと確認した。
- [x] ランナー準備版をhelper分離後も元14module/201件を変えずに再検証した。
  `host-workflow-complete-python-5/result.json`: 実261件、失敗・error・skip各0。
  検査前後の旧sourceと準備版sourceは不変。inventoryは1933行/620sourceに解析できた。
  Windows実行・三OS・正式登録・active統合・公開証跡は未完了。
- [ ] KUC #160の公開修正を取り込んで、元の書式整形/Undo/Redoを再検証する。
  実frame16のbeforeはFocusedEditable、afterはUnfocused/snapshot無し。
  KUCの実復元も現在のUnfocusedを拒否し、投影同期はfocusを回復しない。
  before-onlyに変えるだけで直るという断定は撤回した。KLEでfocusやsnapshotを
  偽装せず、UI所有境界・真正receipt・rollbackを維持する。独立PC工程は継続する。
  https://github.com/HiroyukiFuruno/katana-ui-core/issues/160
- [ ] 最新cut10: check実0、実Boldの入力/Undo/Redo exact 1件成功。
  Format後UndoはInvalidObservation/StagedFrameClosedで失敗した。
  その有効性条件は外さず、元テストを変更しない実行時観測を進める。
  失敗後の全件・公開ゲートは未実行であり、合格扱いしない。
- [x] 同じcold起動/import/応答0.5秒を維持した正式Python全工程を回収した。
  `normal-unit-source-registered-attempt-1.log` は実0、主1535件/失敗・error・skip各0。
  後続domainと最後のsource admission再照合も成功。過去の失敗は保持し、
  この一回の成功を不安定要因の特定・恒久解消へ読み替えない。
- [x] strict7でClippy実0・文書更新10件/宣言6件成功の16pathをactive PCへ統合し、
  読取境界の補助module分離後の `active-source-verification-3` を実0で回収した。
  全strict PC・文書更新10件・宣言6件・Direct-origin7件・正式ASTが成功し、
  source before/afterも一致した。整形の全件checkも実0。
  現T2親IDの導出、供給SDK、guard/bodyの別証明を保ち、182/22/160は変えない。
- [ ] active全PC/正式source-closure/native結合の検査を完了する。
- [x] ファイル保存SourceDraftは、元13件と追加4件を同じ原本条件で成立させた。
  verify8は厳格Clippy実0・通常9件成功、診断4件中1成功/3失敗で実101。
  型ownerとmethod ownerの混同、および固定原本の複数行guardを捉えない試験fixtureを修正した。
  verify9で重複を消さない多重度比較と追加/欠落拒否2件は成功したが、正例は
  固定原本にないmodal条件で失敗した。verify10で条件を訂正後は、存在しないtrait実装を
  期待したowner解析で正例が失敗した。原本どおりのinherent implを検証するよう直し、
  元13件と新規modal/owner/多重度4件はverify16とactive cut4で実0。期待値緩和はしない。
  macroでの規模隠蔽は不採用。
  診断SourceDraftはactiveへ統合したが、canonical candidate/実行証拠ではない。
- [/] 旧指定の6.2移譲から、最新ユーザーAGENTSの許可モデルへ更新した。
  Spark起動はモデル不明で拒否されたため、実装は許可済みLuna、複雑設計・レビューはTerra。
- [x] 検証ランナーの期限・子プロセス回収・前profileへの通知と終了結果の報告を修正した。
  `a984e20`、`normal-unit-frozen-attempt-1.log` 実0、主1532件/0失敗/0skip。
- [x] 固定原本の候補選択を正式selectorと診断で共用化した。通常Rustテストで全182候補と
  tab22候補の集合保存・照合、改変拒否を検証した。Rust65件とAST8件成功。
- [x] 新しい型表記とテスト専用reader修正後の厳格Clippy・AST・原本監査を通した。
  `source-selection-and-preflight-after-clippy.log`、parity全1119件と参照入力46件成功。
- [x] host-effect planのAST指摘3件を修正し、対象13件と厳格PC Clippyを再検証した。
  `host-effect-plan-after-ast-fix.log` 親実0、対象sourceの検査前後SHA一致。三OS証拠ではない。
- [x] host-effect plan追加後のPC全件と固定原本参照入力を回収した。
  `pc-full-after-host-plan.log` 親実0、1122件/46件成功、0失敗/0ignore。
  UI/native/正式公開前検査の合格へ読み替えない。
- [ ] 既存の末尾Undo 2件は限定実0だが、再レビューのP1 3件を修正する。
  任意callbackを除き、production adapterが入力前観測・一回配送・復元まで同じrootを
  排他保持する。本番と元testで同じ入口を使い、真正receipt後だけhostが確定する。
  verify-7でcheck/lint/AST実0、既存末尾Undo2件とworkspace6・standalone5・
  rollback1・counter1件成功。全Hostは1435成功/10失敗、全Storybookは401成功/45失敗。
  一般HostのDirect操作を誤拒否する2件と実UIのMissingObservation等を修復中。
  限定成功を全件合格へ読み替えず、既存入力・期待結果・実root復元条件を維持する。
- [x] verify-7の正式AST・Clippy失敗を解消し、全workspaceで再合格した。
  `terminal-rootguard-verify-7/{exits.tsv,source-before.json,source-after.json}`。
  後続修正は別cutとして再検証する。全テストや公開ゲートの成功とはしない。
- [/] ユーザー回答により、cold起動からimport・応答判定まで同じ0.5秒という結合条件を維持する。
  試験の分離への置換・期限延長・skip・成功までの再試行はしない。
- [/] 前提緩和を「推奨」した是正: 失敗を通す都合で前提・対象範囲・分母・期限・
  証明粒度を変更する案を勧めない。数値が厳しいことは要件変更の根拠ではない。
  アンチパターンはcold 0.5秒の失敗を別々の試験へ置き換えて合格扱いにすること。
  正しくは同じ結合条件で負荷と原因を実測し、実装を修正し、同じ基準で再検証する。
  検索語: `前提を崩さない`, `受入条件の緩和禁止`, `same cold-start conjunction`。
- [ ] 登録済みの厳格runner正式全件を同じ条件で実行・回収する。
  `normal-unit-source-registered-attempt-1.log`、nice19、実行中の自分のRustビルドなし。
  前回の失敗を隠さず、起動・import・応答0.5秒を一つの結合条件として判定する。
- [x] 収集パスの各成分は毎回同じ順にリンク検査し、最後の実パス検査も維持したまま、中間の `Path` 生成だけを削減した。44件の実収集・回収検査と22件のソース改変・リンク検査を回収し、変更1ファイルの収集pinを更新した。
- [ ] 全件実行で再発した0.5秒未接続の時間差を切り分ける。実収集の限定検査結果と全件失敗を別に保持する。パス再検証の比較中央値は1回14.49msから13.06msで、全件失敗と限定成功の親側約81ms差はこの改善では説明できない。期限・cold起動・プロセス回収は変更しない。
  現行収集登録では単独exactでも同じ未接続を再現した（`position-admitted-cold-exact.log`、終了1、Popen後にreadiness 0 reads、import markerなし）。親側計測付きの別試行は約351msで準備完了したが、失敗時の子フェーズや原因は確定していない。正式全件を再起動しない。
  追加の失敗トレース `admission-parent-phases.json` では、起動前の2回の再照合が56.9msと57.5ms、起動前の2ファイルのfsyncは合計1ms未満だった。成功した子側計測 `bootstrap-child-timing/child-phase-probe.json` ではPopen復帰からbootstrapのmain入口まで約207–215ms。失敗時の子の位置は確定していない。2回の独立照合と0.5秒の結合条件を維持する。
- [x] 収集の各原本照合で、ハッシュとAST検査を同じバイト列に結び付け、Pythonファイルの読み直しを廃止した。対象は638パスのまま。独立比較 `admission-single-read-comparison.json` で同一パス・同一ハッシュ、単体照合中央値1771.64msから1318.32ms。静的解決と原本差し替え拒否35件が成功。正常cold起動0.5秒の不成立は別に保持する。
- [x] 不正なcache prefixを重いstdlib読込前に拒否する。正常起動時は同じstdlibと原本判定を維持する。最終収集ガード22件を回収し、失敗していた単独の実プロセステストは元の0.5秒条件で約372msに応答を受理した（`admission-prefix-cold-final-raw/`）。単独合格を全件合格に数えない。
- [ ] 現行の正式収集検査は未合格。`admission-snapshot-registered-formal.log` は終了1、本体1,629件中1件失敗、後続のSDK alias等は終了0。旧previous-profile単独IDは全件内で通過したが、`test_wrong_pid_is_failure_after_real_reap` がPID照合前に期限切れ。同一ソースの単独再現 `admission-wrong-pid-exact-raw/` でもreadiness 0 reads、502.7msで失敗、子・pipe・workerは回収完了。新しい全件起動はこの層の再現を解消するまで行わない。
  この失敗ではPopen復帰24.48ms、readiness開始28.68msだったため、前回previous-profileの親処理121msと同一原因とはいえない。期待例外の不一致でも従来の時刻・read数・所有権の診断が失われないよう検査ログへ残す。変更後の単独再検証は0.5秒のまま、約329msで不正PIDを拒否して全資源を回収した（`wrong-pid-detail-raw/`）。正式全件の失敗は置き換えない。
- [ ] `normal-unit-after-thread-budget.log` の主1532件中8失敗を処理負荷の改善で修復する。
  collectorの絶対期限・admission・実子プロセス/pipe/thread回収・既存profileを維持する。
  追加レビューのP1 3件に対し、監視ID取得中断・復元入口例外・構造検査の黙示省略を修正中。
  helper unit 5件実0は限定結果。新規2 IDの登録・独立レビュー・正式全件再検証は未完了。
- [ ] 正式公開前検査を通す。同じ実行はStorybook416成功・9失敗で実1。
  検索2・履歴4・discard2・同範囲再選択1を修復し、未実行の編集host・後続gateも回収する。
- [ ] 要件8参照・12根拠辺を役割付きで正式入力へ保持し、固定原本から再検証する。
  補助根拠と実行経路を混同せず、未解決参照や未評価候補を消して成功にしない。
- [ ] 全件mapping、canonical plan由来のhost-effect期待identity、三OSの正規入力・効果・
  媒体証跡を同一runで生成・結合し、正式ゲート・レビュー・公開・整理を完了する。

## 現行の判定基準

最新の検査結果と公開状態は [公開準備状況](../../../docs/v0-1-0-release-readiness.md) を参照する。

2026-10-20のユーザー回答と`docs/v0-1-0-functional-storybook-host-design.md`を
所有境界の一次情報とする。再利用する編集・Markdown・検索/置換・履歴はUIを持たない
KLE core、アプリ文書状態・外部I/O・接続は独立した非公開host、汎用UI部品・文字/emoji・
IME表示・計測・hit testはKUCである。旧taskのcore意味処理禁止やStorybook文書状態禁止を、
承認済みengine/独立hostを削除する条件として実行しない。adapter/launcherの責務制約は維持する。

全機能踏襲、要件定義自体の完全性検証、三OS実入力、正確な色付きVS16 emoji、
媒体と実効果の同一run結合、厳格gate、レビュー、公開と整理のDoDは変えない。
KatanA #336の採用・実ホストE2Eは公開後の別gateであり、KLE公開前の循環待ちに戻さない。
履歴の成功件数を最新sourceの合格へ流用せず、各ログと対象sourceの対応を確認する。

2026-10-22ユーザー是正: 完全踏襲から固定sourceで一意に決まる挙動を、好みの選択肢として
再質問しない。検索置換後の選択も固定ReplaceTextの元scalar位置clampへ統一する。
アンチパターンは挿入範囲選択と元位置維持をユーザーへ選ばせて停止すること。
正しくは固定source→設計/spec→core実装→host/正式入力の回帰で揃えること。
検索語: `完全踏襲`, `replacement selection parity`, `scalar clamp`, `方針再確認不要`。

- [/] 完全踏襲で確定する置換後選択を再質問した是正: user_input待ちを解除し、固定ReplaceText
  scalar clampを採用する。2026-10-25のsource再照合で`search/replacement.rs`が既存の
  `ByteSelection::preserve_character_indices`を共用し、current/all・Unicode・逆向き・
  clamp・Undo/Redoの回帰sourceがあることを確認した。設計書に残っていたhuman回答待ちを
  除去した。再実装はせず、現在cutの正式core検査と実root選択/履歴の受入を回収する。

## 2026-10-26 KUC v0.5.0の採用と接続

- [ ] global shortcut未登録と確定後配送の接続を、
  `docs/v0-1-0-deferred-shortcut-integration-design.md`の単位A1→A2→Bで実装する。
  A1はadapterの非Clone未配送frame、同一root一回転送、provider/public editorの
  到達性と実KUC正負/compile-failを検証し、既存APIを維持する。Context完了保証とは呼ばない。
  A2は実Contextを所有するlauncherで終了後だけ配送し、終了前source/IO不変を回帰する。
  nativeを入れ子Contextや独自pluginで迂回しない。BはFind/Saveを既存意味処理へ
  つなぎ、原本のSave→同frame Textの順序と文書/scope/revision/nonce/借用拒否を実fileで検証する。
  primaryFは初回Open未到達でありClose不具合と断定しない。KLEの登録不足とKUC136の
  discard欠陥を分離する。KUC138のshortcut-only公開API待ちで余分なmenuを導入せず、
  privatehostのegui通常依存・独自UI・raw入力再生成・既定履歴の部分有効化を禁止する。
  445の46工程と447-460の現在source回収416件を保管し、461の28件はKRR中断で未回収。
  2026-10-30: A1/A2 sourceを追加したが462は容量床で起動前実2、全48工程未実行。
  実Contextの2passから最終実receiptと媒体を結合する回帰を追加し、まだ成功扱いしない。
  独立Highでwhole-frameの準備前beforeと描画中不変baselineの用途を分離し、
  最終配送receipt一件が既存V2契約に反しないことを確認した。検査条件は変更しない。
  nativeは同設計の追加単位に従い、実frame進行と実pass累積差分を使う配送順序を実装中。
  次logic先頭の配送、hidden時の非準備、最終終了flush、先行失敗とcauseの回収を検証する。
  headless・手動lifecycle呼出し・媒体・三OS nativeはそれぞれ別の未完ゲートとして保持する。
  B1のtyped Save/Findをprivate hostの既存candidate/session/journal/IO commitへ接続した。
  captureは無副作用、消費時にbinding/projection/edit revisionを検査し、Save失敗noticeは
  同じprovider・projectionの後続Textによる消去から保護する。独立Highのsource reviewは
  具体的P0/P1なしだが、未コンパイル・未実行であり完了扱いしない。
  実fileのprepare破棄・IO失敗rollback・混在batch拒否・virtual不整合拒否と、
  memory/virtual Save、same-projectionの順序/notice/失効の回帰sourceを追加中。
  実KUCキー+Textと実root配送の結合回帰も別に追加し、直接host単体をキー操作受入へ流用しない。
  B2の通常画面shortcut-only登録は公開KUC #138待ちであり、余分なmenuで迂回しない。
  復元操作は固定原本の `file.restore_closed` に従い、履歴があれば active 文書なしでも
  `primary+Shift+T` を受理する。実KUC rootで最後のグループを閉じる回帰を追加し、
  文書ゼロからのhost復元、raw順の逆順で一件ずつ復元、再読込と永続化、グループ非再生成、
  履歴枯渇後の無変更を確認した。host復元の成功をキー配送や三OS受入には数えない。
  公開KUC 0.6.1へCargo・CIの参照をそろえ、空名の改名回帰を再検証した。KUC単独更新時の
  host全件は1407成功・8失敗（#127〜#129）。#138のキー配送契約は未提供。
  タブグループに対応する `context_menu` のfixtureで、三profileのleaf・stage・実行記録・
  媒体参照の結合とLinux欠落時の出力拒否を確認した。実OS操作や媒体の生成証明ではない。
  互換依存5件を追加更新した。KAL 0.5.5では構造違反366件を検出したため0.5.3を維持し、
  新版への移行では検査範囲を変えずに既存コードの責務分割を行う。
  KUC 0.6.1の検索表示APIへ固定原本の英語既定値と既存filter診断を投影した。実rootへの
  lease同期と表示ラベル変更時のrevision更新を検証したが、native入力・実描画の受入ではない。
  タブ折りたたみの実Storybook描画3frameを採取し、frame整合性と固定原本へのbindingを検証した。
  絵文字の検査名を修正し0件を拒否する。証跡検査2件は通過し、全体のContractCheckは未完で失敗した。
  463の検査profileへB1の三つの限定filterと同cut全host件数との照合を追加し計55工程にした。
  件数照合の負対照5件は実0だがRustテストの合格ではない。まだprepare/起動していない。
  既存just updateを実行しKML0.20.1、utf8_iter1.1.0/utf_types1.0.0/zcheapstr1.2.0を
  registryから取得した。公開checksum一致、他561個のadmission入力不変を独立確認し、
  レビュー後の差替えを拒否する固定hash検査を経て二つのdescriptorだけ更新した。
  正常Python入口1817件とgovernance52件は実0。初回PATHのlsof欠落による実1は保持し、
  修正した実行環境で全体を再実行した。Rust/editor/三OS受入への流用はしない。
  関数30行制約の読取構文診断で追加差分の25違反を修復し、1565sourceで診断0を確認。
  公式syn ASTの代用ではなく、正式ゲートは未実行である。分割後の統合レビューで
  testhelperのLease/Debug境界不足と未使用importを修正し、再整形・再診断0を回収した。
  B1の回帰sourceを31件（scope19/prepared10/実root2）へ拡張した。activeなし・未読込・
  binding変更・owner破棄・clean Save後のText・Find設定/結果・read-only Saveを追加し、
  reviewで判明したDocumentStateの存在しないfield参照を実shared stateへの参照へ修正した。
  最終fmt-check/diff-check実0、件数検査5件成功。構文/長さ診断は1570sourceで0だが、
  正式AST・型検査・Rust回帰・native受入は未実行であり、このtaskは完了にしない。
  2026-10-30T04:46Zの空き3463084KiBは既定12GiB未満。KRRを妨げる削除やguard緩和は
  行わず、実行条件回復後は最新sourceの463を新prepareして全55工程を回収する。
  B1検査自体をKUC138待ちにはしない。通常shortcut-only登録は別の公開契約待ちである。
  2026-11-09: 容量回復後、468でホスト1,399件（1,390成功、9失敗）、B1 scope19・IO10・
  実KUC root2成功を回収した。600秒期限で全工程の受入は未達。グローバルキーの実入力は
  launcher側に置き、ホストの意味処理と分離する。ASTの許可面は拡大しない。
  描画失敗と同一フレームの通知回帰では、旧AX識別子を再利用せず、観測したヘッダーの
  中心に新しいポインター入力を送る。修正後の結果は469以降の実行で別に判定する。
  473では実キー統合3件、診断headless5・window10、正式AST、全ターゲット厳格Clippyが
  合格した。ホスト全体はKRR検知で中断したため未回収。既存の失敗は別々に維持する。
  空名はホストが値を保持できる一方でKUCが再描画時に空ラベルをrasterizeして失敗する
  （#126）。改名ドラフト3件（#127）、行番号二重通知2件（#128）、サブメニューの公開
  操作3件（#129）は別の回帰であり、空白代替・通知抑止・座標推測で回避しない。

- [ ] popup表示targetとproposal認可sessionの寿命を分離する。
  `docs/v0-1-0-tab-display-identity-design.md`の事前設計に従い、root固定案は事前P1で不採用とし、
  属性成功時だけの一回表示世代引継ぎを使う。公開属性更新の旧認可失効とcorrelation再発行は維持し、
  構造操作後の同ID再作成では旧popupを復活させない。通常/履歴の発行を揃え、
  実popup保持3件、旧queued拒否、新操作一回適用、重複/別root/drag/復元と元全gateを検証する。
  KUC 0.6.0に既存のtargetによるpopup rehomeがあるため、この3件をKUC待ちへ分類しない。
  445で現在sourceのhost全1364件を実行し1355成功9失敗、consumer38/AST正規2+再1/
  strictClippy/表示引継ぎ6/旧queued認可17/drag40が成功。実popup15は12成功3失敗。
  外部Recolor・demo改名後の保持・現在menuへの旧拒否巻き添えを修復し、旧認可は復活させない。
  残る3件は保持された旧draftと遅延Renameであり、表示消失とは別問題としてKUC #127へ
  外部Rename後・旧Rename拒否後のauthoritative値同期も明記した。KLEへdraft UIは複製しない。
  全46工程を終端回収し41成功5失敗、postflight補助全0/source/lock不変。通常Undo3失敗と
  public KUC multipass1失敗は維持し、全件受入・通常画面・公開の成功へ読み替えない。

- [x] AST検査の宣言対象rootで、実Gitのtracked/未追跡Rust sourceと実loaderの対象集合を
  照合する。新規sourceの見落としと重複を拒否し、既存のignore/閾値/ownership対象を緩めない。
  実repo照合とmissing/duplicateの純粋な負対照を既存`ast_lint`入口から実行する。
  363で実Git1412/loader1412、正負5件、linter全257件、通常AST/再検査と厳格Clippyが成功。
  product loader・閾値・対象rootは変更せず、Git起動は既存Windows抑止付き共通実装を再利用した。
- [x] artifact表示にも同期後・入力前のfallible observerを薄くrelayする。既存の
  write-before-forward、observerなしの観測非生成、型付きcauseを維持し、closed KUC frameと
  artifact/binding receiptを返す。root/provider/editorの同じdriverへ接続し、実rootで
  observer拒否の文書/出力先不変、writer拒否のhost無効果、成功時のbefore/afterと一回配送を検査する。
  363で実root4件、既存before observer4/input capture2/forwarding15、adapter25件と
  artifacts無効時の型検査、fmt/AST/厳格Clippyが成功。独立HighのAPI指摘P0/P1なし。
  この結果は時間履歴のprerequisiteの検証であり、通常frame feedや全Undo/Redo互換の完了にはしない。
- [x] 依存更新候補のauthoring lockと固定旧guard fixtureの混入を分離する。
  現候補のKML0.20と旧pinを両方維持し、固定asset選択だけを追加した。原本164と
  六修復のbefore・残五件を保持し、元のassert・期限・OS義務を変更しない。
  新正負二件は実checksumのsource選択も観測し、L/M/W必須のP検査へ登録した。
  独立High指摘を修正してP0/P1残0、親の通常inventory20と新二件は成功。
  `normal-python-fixed-oracle-fixture-20261029.log` の通常入口は実0（46395回収）。
  本体1496、cleanup9、builder17、原本resolver166・Git40・tracked44・SDKalias42と
  最終binding検査を含む。候補admission差替dryrunの成功とは分離して回収した。
  Rust・全editor・三OS native・公開の合格へ流用しない。
- [x] 古い予約操作の通知と内部異常を発生元で区別する。従来の認可boolはepoch/catalogの
  エラーもfalseへ変換するため、`TabProjectionChanged`全体を軽微分類へ変える修正は採らない。
  真の失効だけを既知の拒否として一度通知し、epoch/catalog/配送失敗は型と元原因を保持して
  Fatalのままとする。旧操作の無副作用、新pending/認可維持、次の実操作の一回適用を検査する。
  controller189でchecked認可13、実root通知4、旧操作4種類から現在メニューを守る1、
  epoch1、app通知35、共通pass collector7、AST正規2+再1、Clippyの実成功を回収。
  postflight実0、source/runner/freeze不変を確認した。通常入力Undoの別回帰は1成功1失敗で
  controller全体は実1であり、この項目の成功を全editor受入・公開合格へ流用しない。
- [ ] 予約group以外の通常配送・inline改名・drag開始/終端・遅延並べ替えでも、
  真のstaleだけをKnownFailureとし、owner/catalog/port借用やport欠落を型付きFatalへ運ぶ。
  boolへのエラー縮退と二重の事前検査を除き、既に返したepoch faultを二重通知しない。
  内部エラー時も新しいsessionの巻き添え失効を防ぐ。実借用競合四件、既存stale全組合せ、
  通常group/drag/renameの実rootとapp consumer、AST/Clippyを回収する。
  229で認可17/drag32/host診断20/app診断35の実成功を回収。現在menuは7成功2失敗のまま。
  230でAST/strict Clippyとsource不変postflight実0を回収したが、レビューでrelay内部障害の
  通知漏れを発見し修正中。nonce/stale拒否はFatalへ変更せず、この残項まで再検証する。
  2026-10-30再監査: 上記のrelay内mailbox借用失敗の診断漏れという指摘は誤検出だった。
  実constructorは固定ProposalRelay、KUC forward_onceは同期配送で任意callbackを呼ばず、
  転送後のmailbox再借用はRejected分類より先にFaultを返す。親の因果確認と独立Highの
  pinned source照合が一致し、架空の一時借用callbackや不要な二重通知機構は追加しない。
  実在するborrow/stale/rename/drag回帰の現在sourceでの全件検証は引き続き未回収。
- [ ] functional forwarding V2で実検索状態（query/options/matches/active/error/pending scroll）を
  before/afterと保存直前に照合する。全host種別のbinding epoch、Text/Unloadedのraw activeも
  記録し、同一表示へ戻る文書切替を見逃さない。検索の別root実入力による保存拒否、範囲の
  UTF-8/順序/重複/重なりとゼロ幅regex/閉じた検索の正負を回帰する。構造検査は検索動作や
  source leaf/三OS/native/公開の合格へ読み替えない。Python旧6件とOS義務を保持して新3件を
  登録し、独立レビュー後に通常全件を再実行する。231で実forwarding15/intake33は成功、
  静的検査は2指摘+large enumで失敗し修正済み・再実行待ち。Pythonは通常入口29739実0で
  本体1499/cleanup9/builder17と原本resolver/Git/tracked/SDKalias/最終bindingまで成功。
  232/233はKRRを検知してKLEだけyieldし、未実行の静的検査を合格へ数えない。
- [ ] host全文庫の検証も実metadataからexact分割する。159は検索14と旧認可13が成功したが、
  strict AST/Clippyは失敗、全文庫はmeasurement-failedで未完。全IDの互いに素な和集合と
  現source/binary/argv/実件数/ignored0/postflightを照合し、元のdoc検査義務も別途回収する。
  既存app profileの検査と全gate制限は維持し、列挙や途中成功を全面合格としない。
  2026-10-30: 411の実metadata/listingでhost library1357/consumer38を確定し、412-434で
  consumer1組とlibrary22組を全実行した。実出力SHA、ID集合の重複/欠落なし、各件数と
  ignored0、binary identity、全cutのsource共通集合/終了後不変を照合した。
  library1345成功12失敗、consumer38成功。失敗は従来のgutter2件とtab/group10件であり、
  全成功の判定は未達。doc/他profile/native/媒体/公開gateへ読み替えない。
  証跡: `tmp/acceptance/kuc-v0.5.0-adoption-20261026/host-partition-accounting-20261030.json`
  SHA256 a991825ddb505fee050066a209352ebbdfbe011134de5f8f28b71ac725380227。
- [ ] private hostの履歴所有者を単一core `EditingTimeline` へ統一する。直接取引の実before/after、
  選択・revision・preimage/read-only/overflow拒否を保ち、失敗時には候補timelineを交換しない。
  時刻は合成しない。新取引の分岐は中立coreの明示clear_redoを使い、第二stackを持たない。
  固定eguiと同じ100点保持を優先し、未公開private hostの旧無制限保持へ戻さない。比較対象の
  旧EditingHistoryはテストだけに残す。105編集/99Undo/最古値/分岐/clone/失敗不変を実行する。
  独立Highは容量P1を原本・設計照合後に撤回、他具体的不具合なし（静的レビューのみ）。
  通常frame時刻feed・実opaque復元・IO確定/rollbackは別の未完工程であり、この先行移行を
  rapid/idle/同batchの全互換完了へ読み替えない。
- [x] 2026-10-29のfull normal実1を解消する。readinessの元期限を維持したphase修復後の
  1494件は成功したが、relevant Git40のfixture clone 3秒超過とsymlink判定前の読取期限超過が残る。
  seed反復削減の案は40本文不変・実検査40成功でも、SDK alias42の全file原本保持条件へ
  抵触したため不採用。元test fileをSHA11730fd11e3cc7cc08e87c0123dd6acb5d07eeb3c3db80144a1ce538b524bcc9へ
  完全復元し、helperはignoredの不採用案へ移動、admissionも依存更新直後の元SHAへ戻す。
  元28実Git+12純粋の40件・clone/読取期限・SDK aliasの全file保持pin・OS義務を維持し、
  source保護pinの更新やassert削除で通さない。資源異常をsymlink成功へ置換せず、
  KRRを妨げない実行条件で、原本保持のまま通常入口全体を再検証した。
  `tmp/acceptance/kuc-v0.5.0-adoption-20261026/normal-python-original-preserved-20261029.log`
  の通常入口は実0。1494件、cleanup9、builder17、原本resolver166、原本Git40、
  tracked44、原本SDK alias42と最終binding検査を含む。Rust/実入力/公開の合格には流用しない。
- [ ] KML0.20.0 candidateと最新互換依存を検証する。既存just updateは実0、変更はrootの
  KML requirementとlockの同package置換/pulldown-cmark依存追加のみ。固定整形referenceの
  =0.19.4は据置。neutral149+integration9+doctest43/hostformat43は実成功だが、
  controller154全体はmeasurement failure、155はKRR陽性で起動前辞退のため全面合格ではない。
  original reference比較、全features/targetsのlint、全Storybookと公開gateを残す。
  独立consumerの`tools/katana-authoring-oracle/Cargo.lock`は実物でKML0.19.5のままなので、
  KLE0.20 requirementを通常resolverで更新し、固定KatanA graphと整形reference=0.19.4を
  改変せずに実oracle検査へ進める。lock更新は他の依存差分も照合し、検査登録は逆算審査する。
- [ ] 固定原本のアプリ所有document searchへprivate workspace hostの正本を移す。
  `docs/v0-1-0-functional-storybook-host-design.md`の所有/transaction設計に従い、
  値cloneのstageとIO前のowner借用で検索変更後の失敗漏出を防ぐ。A→B→A/背景open/
  各文書結果と先頭一致/旧通知拒否/read-onlyと置換拒否/単独hostを厳密回帰する。
  既存replacement/optionsを消さず固定版由来とも偽らない。KUCの部品/入力/focusを複製しない。

- [ ] 全Storybookの実metadata/listingから全targetを確定してexact分割で検査する。
  129で全5target/359件を実列挙、130のworkspace projection30は全成功。
  131のIME7は5成功2失敗、132の編集26はKRR Rust検出で中断した。
  異なるsourceの成功を混ぜず、全batch/raw出力/actual exit/postflight/source/binaryを
  照合する。IME漏出はKUC #131へ再現と完了条件を記載済み、独立作業は継続する。
- [x] integration描画driverのlast-pass上書きをなくし、既存app helperとtest-onlyの
  純粋集約を共用する。0件/前後の失敗/全失敗とcompleted数不一致を拒否し、
  診断I/O失敗の併記と元の実root判定を保持する。製品APIを検査都合で変更しない。
  controller144のactual0/postflight全0で共通collector7・integration collector7・
  元real root30+collector7=37、strict AST正規2+再1、Clippy実0を回収。
  親が対象5sourceの現SHAも144のfreezeと再照合した。これは全editor受入ではない。

- [x] generic forwarderの九callbackの観測件数をreceipt宣言と独立照合し、欠落/重複/不一致を
  拒否する。opaque effect成功やsource-addressの到達性とは混同しない。元の実root検査も通す。
  120でcallback9/検査器247/strict AST正規2+再1、121で既存real root2（全scenario入力stage含む）が成功。
  実sink/標準Vec/push、module/import origin、属性/別Ok拒否を構造・正負回帰で照合した。
- [ ] 選択復元検査のapp render helperも全pass結果を保持し、先行失敗の上書き・0件・
  completed数不一致を拒否する。121で実再現した選択復元後のopaque Eq不一致2件を、
  host中立状態とKUC UI状態の結合から修復し、元の厳密Eqと本文/履歴/副作用検査を維持する。
- [ ] 実rootで即時opaque復元成功と次投影のneutral不一致を確認したため、private hostへ
  文書identity/current revision/本文を検証する中立history selection capture/restoreを実装する。
  selection-onlyはrevision/dirty/historyを変えず、別文書・stale・本文不一致・read-only・borrowを拒否。
  元の実root回帰は対応するneutral pointとopaque値を対で復元し、Eqを維持する。
  これは通常hostの時間feed/全Undo互換/三OS完了とは扱わない。

- [ ] 61,075,576KiBへ蓄積したStorybook検査生成物を、KRRに触れず自repoの既知・古い
  生成物だけ整理し、TempDir所有へ変更して再発を防ぐ。実FS回帰と元の描画検査を維持する。

- [x] 新session予約後の旧port配送を四操作の全組合せで検査し、新pending枠と認可を
  保持して新操作だけ一度適用する。通常rootのpin済みdragでもpin保持と保存を確認する。
  controller113のhost-late-old-port実1（16組合せ）とhost-normal-root-drag実10で成功。
- [x] collapsed groupを含む通常rootで可視missingの前へbを移動し、raw順[a,b,missing]・
  active1・hidden aの所属/折り畳み保持・実保存・本文不変を検査する。
  controller113のhost-normal-root-drag実10で成功。
- [x] 通常rootのvirtual tabをWelcome/Guide/ChangeLogとDemoで検査し、前者の実移動・
  virtual除外済み一覧/raw active index・path保存、後者のStart/予約なしと全状態不変を確認する。
  controller113のhost-normal-root-drag実10で成功。三OSnative入力証明ではない。

- [ ] 2026-10-29 component/strict UI driver分類を是正し、一般host guardのContext・show・
  macro内UI禁止を強化する。中立Proposal正例とstrict捏造Proposal拒否を実行検証し、
  検査範囲・200/30行制限・三OS/実入力DoDを緩めない。
- [ ] component31件通過後の通常root drag提供を実装し、実RawInputの押下/移動/解放から
  deferred並び替え・active/group・本文と実設定保存・一回適用を照合する。
  discard/multipassとcollapsed/pinned/virtualを検証し、未検証をfull成功にしない。
- [x] 105の通常root末尾移動成功を踏まえ、全pass結果sinkと閉じたAST文法を実装する。
  先行RootErr/0件/件数不一致を拒否し、Escapeと実discard時の受理・適用一回性を確認する。
  controller113でcollector7・root drag10・linter234・strict AST正規2+再1が成功。
- [/] 補助担当の禁止Rust実行を正規検証へ混ぜない。2026-10-29のLagrange管理外実行を
  証跡から除外して終了し、稼働Rust不在・自repo cache/tagを確認して自repo生成targetだけ
  通常cargo cleanで回収した。当batchの残る実行と統合は親の監視controllerへ限定する。
  補助の自己申告だけでdoneにせず、親の再実行でコード・副作用・全passを回収する。

### 2026-10-28 現行sourceの再検証と是正

- [x] 54の実検査でstrict AST、linter212、adapter24、functional intake22、publish validator6が成功。
  KRR buildを検出してKLEのみ停止し、source/lock/own groupのpostflightは実0。
- [x] 55でKLE core全149、互換履歴33、固定履歴34の実成功を回収した。
  Clippy3件と公開判定4件が失敗したためKLE controllerだけを終了し、実130を記録。
  source/lock逆照合は全0。途中のfull parityや未実行hostを合格へ数えない。
- [/] D2 native-acceptanceの空配列要求を、既存manifestの正確な
  katana-ui-core/native-ime-evidence一件要求へ是正。default空/未知feature拒否を保持する。
  旧refの変異アンカーを0.6.0へ更新し、空/追加/別featureの拒否回帰を加えた。56で検証する。
- [/] タブ重複出現のtargetを出現indexで区別するsourceと通常provider/root生成回帰を追加。
  retained renameと共に実root bodyは未合格。56ではhostをfull parityより先に回収する。
- [x] canonicalなfixture修復6件だけを原本保護へ登録し、SDK alias全42件実成功/skip0を回収。
  元164件の残149件は不変、既存承認9件も維持。通常Python全件は別途再実行する。
- [x] 修復後の正規Python entry全体を31345/ec4683で実exit0回収。
  5子result JSONも親が実読取し17/166/40/44/42件全成功・skip0を照合した。
- [/] 57のタブ125成功/19失敗、host全体の途中1014件の結果から、pinのbinding不変を
  強化し、改名開始をsession同一性とpass/AX診断で切り分ける。KRR検出でKLEだけ停止し
  postflight全0。通常入力の未解決失敗を上流待ちや合格へ置き換えない。
- [x] 選択復元をprovider同期prepareとrootを借用する一回消費guardへ分割する。
  既存入口も同じdriverへ委譲し、prepare後のowner借用中にproviderを再発行せず復元できること、
  放棄/別文書/root/重複要求とcompile-failを実KUCで検証する。通常履歴の完成とは数えない。
  370で新実root4件/旧復元3件/adapter25/doctest6/AST/strictClippy成功、postflight全0。
- [ ] coreの所有権消費map_statesと、非公開hostの観測付き履歴engineを実装する。
  旧Direct履歴/Redo/flux/時刻を保持し、実KUC snapshotとの移行に無操作Undoを追加しない。
  原本時間境界、pre-UI編集からのUndo/Redo、raw本文/command後本文、stale/観測不足を検証する。
  UIを作らず、候補planだけを返す。通常画面/coordinatorへの接続は別途未完として維持する。
- [x] focused idleの再観測時刻を既存timeline policyから非変更で算出するAPIと回帰を追加する。
  flux無し/安定境界/連続変更/Undo/Redo/極端な有限時刻を検証し、時計やrepaintをcoreへ入れない。
  APIの検証と通常native/headless接続の完成は別に扱う。
  378でcore全164件（新8件含む）/標準AST/全linter262/strictClippy成功。
  正確な164件・ignored0を既存validatorで照合。wholecutは別のcommand観測1失敗で未合格。
- [x] 非公開hostの文書effectにframe限定・一回消費のopt-in stagingを接続する。
  元scope認可とbatch境界を維持し、受付時の本文/IO/session/journal/notice/Applied変更を禁止する。
  take後の一回適用、放棄/遅着/stale/borrow競合を実owner/effectで検証する。
  既定即時経路は維持し、全操作を接続する前に通常画面を制限付き経路へ切り替えない。
  384でqueue7/新旧dialog8/実KUC root2/履歴engine8/AST/strictClippy成功、postflight全0。
  取り出し済みdeliveryのframe破棄時回復と混在dialog迂回を修復し、High再reviewで残P0/P1なし。
  通常root finalizer/単一履歴backend/候補UI復元/IO rollbackは別途未完。
- [x] State.historyを排他的Direct/Observed ownerへ移し、真正before/afterを受けるhost portを実装する。
  候補State上の移行だけを成功後commitし、直接操作の既存結果・counts・エラーを維持する。
  No-op/Pending保持/失敗不変と、未復元UIを含む候補の一般driverでのIO前拒否を検証する。
  未観測counts点はtimelineへ保存せず、通常画面への有効化や復元成功と扱わない。
  390でhost履歴15/実State接続7/観測engine10、標準AST/strictClippyと旧scopeが成功。
  fullhost1335は1323成功12失敗で旧失敗ID集合と完全一致、consumer38成功。
  通常timed4は1成功3失敗、wholecut実1/postflight補助全0/source不変。通常接続は未完成。
- [x] 同じState所有者に再観測締切の読取portを接続する。Directは締切なし、Observedは
  document/root/live/pending検証後に既存core由来APIを委譲し、読取非変更・foreign拒否・
  実入力後の保守的締切を真正KUC観測で検証する。通常画面のtimer接続とは分ける。
  390の実State接続7件内の締切3件が成功。読取でDirect移行/時刻feed/再描画を行わない。
- [x] 即時文書driverの候補準備と外部write確定をprivate所有者で分離する。
  実State borrowは従来どおり全工程で保持し、長期tokenやUI復元成功を公開しない。
  同じevent分類/guard/session/journal/recovery順序、IO前拒否・成功後非失敗交換を維持し、
  実file保存候補の放棄で本文/履歴/disk/session/journalが変わらないことと旧IO回帰を検証する。
  394で新候補7/旧workspace IO2/実IO9/journal fork4/履歴16/標準AST/strictClippyが成功。
  source/Gitstate/lock不変postflight全0。wholecutは後段計測失敗で実4、全面合格とは扱わない。
- [x] 検索session候補を所有値へ分離し、IO前の確定先/期待元値検査と非失敗commitへ接続する。
  元のevent処理を重複させず、確定先不一致・準備後の検索変更で実file/State/session/journalを
  変更しないことを回帰する。文書/rootの認可とframe越しのUI復元は別の未完工程として残す。
  394の新候補7件に新3拒否が含まれ、host全1343件の失敗12IDは旧集合と完全一致。
  consumer38も成功。通常timed/inventoryは計測失敗で未回収のため別途継続する。
- [x] private hostに、UI復元同期だけに使う候補文書leaseを追加する。
  予約済みprojection/文書identityを使い、State/notice/journalを隔離し通常recoveryやIOを呼ばない。
  当leaseのdocument batchは拒否し、入力を処理する対話previewとして使用しない。
  実rootで真正UI snapshot復元と本文不一致拒否を検査し、元文書/履歴/notice/disk/非空journalを保持する。
  Workspace child lease/一回rebind permit/IO rollback/finalizer/通常画面有効化は別の未完工程。
  396で履歴25/候補unit5/AST/strictClippy成功。実root復元後の非空journalは真正Rc同一性で照合。
  全35工程中33成功、wholecut実1、postflight補助全0/source不変。通常Undo成功とは扱わない。
- [x] 候補投影の入口をprivate demo hostの非Clone所有者へ接続する。
  実Stateの観測済みUndo/Redoだけから候補を作り、文書/binding/元snapshot/予約projectionを検査する。
  genuine復元snapshotがない遷移は拒否し、候補の検索派生値を準備しても元Stateやdiskを変更しない。
  この所有者はcommitの権限を持たず、別文書/選択変更/古いprojectionの失効を実fixtureで回帰する。
  396の履歴25件内で新5case成功。unobserved履歴はprojection予約前に拒否し、真正復元も成功。
  host全1357=1345成功12失敗、失敗ID集合は394と完全一致。通常timed4は1成功3失敗のまま。
- [x] egui adapterへ、真正KUC restore成功時だけ生成される要求同一性付きreceiptを追加する。
  既存unit戻り値APIは維持し、追加owned portはRc要求とrootの排他借用を非Clone値に保持する。
  同一Rc/別Rc照合、真正復元/duplicate/foreign root拒否を実入力で回帰し、receipt再利用と
  生存中のroot再借用をcompile-failで拒否する。source/IOの認可は別の未完工程として維持する。
  398で新6実root回帰とpositive1+negative8の9doctest成功。元6doctestは保持。
  AST/strictClippyも成功、wholecutは後段loop97の計測124で実4、postflight補助全0/source不変。
- [x] egui adapterへ、準備済みopaque leaseを既存rootへ同期して同じ復元guardを返す追加入口を設ける。
  providerを再呼出しせず、元のprovider入口は互換維持する。実owner/State借用を確定まで保持する
  後続coordinatorで使用し、入力や新root作成の入口にはしない。実provider/rootの回帰で検証する。
  398の新6件に実Workspace owner借用中の同期・真正復元成功が含まれる。全件受入ではない。
- [x] 観測済み単一Undo/Redoを、実State借用保持→候補投影→真正KUC復元→State/journal確定へ接続する。
  表示専用所有者と候補準備を共有し、既存timeline/history policyを重複させない。
  外部file writeを行わず、復元失敗はsource投影と真正before snapshotへrollbackし、rollback失敗を
  型付きterminal errorとして区別する。実入力Undo/Redo/別実root/binding/実file不変を回帰する。
  Workspace owner/scopeの認可、複合batch、通常/native finalizerは未完のまま別途接続する。
- [x] 復元候補/rollbackがWorkspaceのtab child leaseを欠落させるP1を修復する。
  2026-10-30 High追加reviewで、KUC通常同期が省略tabをclearすることをpinned sourceから確認した。
  document-only公開入口をstandalone providerへ限定し、Workspace入口はownerを保持してpreparedの
  本物KUC tab leaseを候補/rollback両方へ合成する。既存sessionをsnapshot準備で無効化しない。
  成功後/rollback後とも、provider再同期で修復せずcurrent root描画のAccessKit tabで保持を検証する。
- [x] 復元後のretained tab配送portも新revisionへ更新する。追加High reviewで表示のみでは
  旧WorkspaceTabPortへの配送がOldProjectionになるP1を確認した。凍結catalog/既存sessionの
  identity/correlationを保持し、候補/rollbackの合成時に実portとsemantic keyを整合する。
  provider再同期なしの実pointer tab操作からSelectionQueuedまで確認し、表示だけで完了にしない。
- [x] UI復元後に表示専用preview routerを残さず、実sourceへのguard付き配送を復帰する。
  404のreal tabクリックでBlur通知がOpaqueHostEffectになる実再現を回収した。
  隔離tokenとactual source router/配送journal/notice/Workspace scopeを別に準備し、State/root借用を
  確定まで保持する。rollbackも旧sourceへの新projectionで復帰し、表示専用previewは変更しない。
  provider再同期・通知無視・偽forwarderで修復せず、実tab入力と文書効果を再検証する。
  上記単一復元4項目は405/406の実root6件成功で確認済み。406のraw SHAは
  d428325323316182cb2688db0065fc0637008aff25f6b152c9369b2b220a0f4f。
  複合batch、通常/native接続、全体受入と公開の完了を意味しない。
- [ ] 実Contextのrequest_discardでstaged文書入力が失われず最終passだけ確定できることを検証する。
  前passのqueueは破棄、Context完了まで本文/履歴/disk不変、最終passの真正snapshotと実effectだけを
  使用する。RawInput再送・本文代入・固定waitによる迂回は行わず、失敗時も通常経路を有効化しない。
  2026-11-10: KUC 0.6.1を使う現行Storybookで、公開root呼び出し前のTextイベントは初回1件・
  最終0件、最終編集効果は期待1件に対して0件。KUC #137の未達として保持する。
  証跡: `current-storybook-discarded-input-count-20261110.log`。
- [ ] multipass入力の所有契約をKLE接続から独立した公開KUC rootで再現する。
  eguiはRawInputを最初のpassへ移動するため、最終passへの効果再生成を前提として断定しない。
  単純な実メモリownerとpublic KUC router/frameだけで、非discard対照と強制discardを比較する。
  再同期なしの同一root・Context終了前owner不変・真正before/after・終了後一回更新を観測する。
  原因の所有先を先に断定せず、公開APIで成立しない場合だけ汎用契約のIssueへ実再現を添える。
  2026-10-30の406で独立probeを実行し、非discardは成功、discardは最終effect0/変更通知0で失敗。
  Issue #137へ再現構成と公開契約の受入条件を記載済み。破棄入力の最終確定成功は未達。
  probeは製品hostから分離し、manifest/lock/全sourceを同じ検証source-freezeへ含めた。
- [ ] 通常staged batchを真正before/after観測付きで既存PreparedBatchへ接続する。
  候補内のbefore/raw開始/元apply_events/after観測が全成功した時だけ既存IO・State/session/journal
  commitを実行する。discard/foreign binding/旧source/IO拒否は部分確定しない。
  scope/owner/State借用を保持し、履歴policyやIOを複製せず即時入口を互換維持する。
  PendingHistoryRestoreのbatchは引き続きIO前拒否し、default/native/mediaを先に有効化しない。
- [ ] 観測付き確定の公開任意packetを撤去し、同じ実drawとstaging queueをsealed所有者へ結合する。
  High P1の別root/別frame混入を防ぎ、実別providerの入力前拒否・discard無効化を回帰する。
  hostの通常egui依存は禁止のまま、adapterのPreparedEditorFrameへUI借用を閉じ込める。
  元の全gate/manifest禁止規則と、root再借用・二回消費のcompile-failを維持して再検証する。
  406で実atomic7件と厳格AST/Clippyが成功。compile-failと全件はKRR優先退避で未回収。
  保存失敗は未登録CtrlSによる誤った原子的rollback期待を撤去し、実KUC context Saveの
  実ファイルPermissionDenied回帰へ移設。編集済み本文/履歴/dirtyと元file不変、型付き通知が成功。
  同一batchの入力とSaveの順序、標準Save shortcutの完全踏襲は別途未完として保持する。
- [/] 検証source-freeze中はignored patch生成も含む書込みagentを閉じる。
  393で補助担当の入れ子patch断片がprepared_tests.rsへ混入しpostflight不一致を検出した。
  実1のbodyでも実4の不変検査失敗なので合格に使わず、混入版をignoredへ保全後、
  元SHA aed56ab5634b71c236d856674c92ae5f7ba00670532aa04f9c838585c95a09b3へ修復。
  source.sha256全項目の再照合は実0。今後は全担当閉鎖→fmt→prepare→launch→postflight回収を
  固定し、現sourceで再検証する。検査器/閾値の緩和は行わない。
  394は全担当閉鎖後に実行し、postflight source/Gitstate/lock比較がすべて実0。
  332秒後の監視計測失敗はKRR陽性ではなく、source変更の再発とも混同しない。
- [x] 実文書effect batchの候補journalを分離し、IO前認可/IO成功後の非失敗commitを実装・検証する。
  既存portの遅着通知、候補破棄、別候補拒否、実file保存成功/失敗を回帰で固定する。
  これは通常履歴のatomic統合の前提であり、時間feed/opaque復元の完成とは数えない。
  367/368/370でfork4/standalone実IO9/workspace実IO2/navigation5+7を実検証。
  scoped件数と対象totalも既存検査器で照合し、helperの0件実行は成功から除外した。
- [ ] 検索global actionのcommit後転送と原本の描画前処理の差を設計/実rootで解消する。
  公開0.6.0の独立probe365は単一pass2件成功・強制discard1件失敗。
  KUC136で確定passからの一回配送と公開呼出順序を依頼した。KLE側独立作業は継続する。
  High reviewのP1を残したまま実装完成へ数えず、KUC不足とも断定しない。
- [x] 人間の一通限り例外を反映し、既存KUC担当「KUCの未対応UI契約を修正して公開」を
  unarchiveしてIssue124/126を依頼した。送信成功・例外消費・元の連絡停止と8/8上限の復元・
  一時path許可除去を実確認。担当の修正完了とは扱わず追加送信/監視pollはしない。
- [/] 通常port由来の全GroupQueuedを選択済みactionへ認可結合し、適用直前にも
  session/binding/catalogを検査する。削除再作成、優先順位の置換、binding変更、owner消失、
  保存失敗後の連続Renameを実portで確認する回帰source追加。61で実検証しHigh reviewも回収する。
- [/] メニュー保持は対象出現generationと操作認可の寿命の分離から設計する。
  先に認可のP1を解消し、古いdraftの再送を許す設計を採用しない。KUC UI状態は複製しない。
- [x] 62で操作認可のcomponent回帰9件が成功。host全体は1158件中1144成功/14失敗であり
  未完了を維持する。通常改名開始/外部変更/旧開始通知の3件は成功、空名描画はKUC126で失敗。
- [/] 実rootからの4種操作の予約後に同一グループを復元する拒否回帰、own Recolor後の
  同一メニュー継続、同frameの文字/色操作の優先順位回帰を追加。64で実行する。
  外部属性変更のメニュー寿命は未解決であり、component成功を完全互換と扱わない。
- [/] 62で判明したD2旧版literal、dialogテストの二重投影、close request再発行のnonce期待、
  appテストの型不一致とtest専用診断variantを是正。63は整形不一致後の準備のみで未起動、
  再整形後の64で再検証し、結果を取得するまで完了へ変更しない。
- [/] 64はKRR build検出でKLEのみyield、postflight全0。65では新しい実root回帰を先行し、
  全旧stageを保持する。旧tokenの拒否が現在の別identity sessionを失効させるKLEのバグを
  修正し、componentと実rootの旧操作拒否→新メニュー継続回帰を追加した。まだ実行未回収。
  target維持/correlation更新だけの継承案はHighのdraft不整合P1で不採用、無理に実装しない。
- [x] 66で旧通知の巻き添え修正を通常実rootの新メニュー→旧通知拒否→Ungroup成功まで確認。
  component10件と、4操作の削除再生成拒否も成功。own Recolor単独のpopup継続も成功。
- [/] 66で実再現した同passの色変更後の遅延RenameはKUC127へ公開通知契約を依頼。
  外部属性変更のmenu2失敗、空名KUC126、全host1149成功16失敗を保持し完了へしない。
- [/] 67で入力test専用cfgの正規分類、strict Clippy needlessborrow、close_matrix関数分割、
  保存8stageの完全な成功/未登録skip契約を再検証する。全文置換fixtureではKUCの行内ドラッグを
  全文選択とみなさず、実select-allとhost選択0..lenを先に検査する。production入力処理は未変更。
  入力before/history回帰を先行し既存全stageも保持する。source-onlyを成功へ数えない。
- [x] 67でstrict workspace Clippy、rename保存8stage、history入力capture2件が実成功。
  before-inputは3成功1失敗(toolbar後Unfocused)、timeline2失敗を維持。AST残4は
  canonical Pos2 constructor/Role importに合わせ、許可範囲を広げずsource是正した。
- [ ] 履歴のopaque UI復元後に通常providerがneutral選択値を再投影する契約を照合し、
  文書transactionとUI checkpointの結合を設計してから実装する。snapshot等価性を緩めない。
- [x] 68でstrict ASTと全workspace/allfeatures/alltargets Clippyが実成功。
  1秒枠のdu spawn timeoutでKLEのみ停止しpostflight全0。unit/native/公開全体の合格ではない。
- [/] 行番号の実入力はAX位置を保持してmove/press/releaseを各frame一回forwardへ分離。
  viewport内の有効target、一gesture一token、既存scroll ack/dirty/履歴/disk/noticeを厳密に維持し
  69で実root bodyを再実行する。source修復だけで原因確定や成功へ数えない。
- [ ] 公開KUC0.6起点によるstrip/navigation/drag/trailing-closeの段階間仲裁を、
  `docs/v0-1-0-tab-action-arbitration.md`追補の実装前レビュー後に接続する。
  既存単一枠・popup順位・直接queue APIを維持し、無変更/拒否/低順位で先行枠を壊さない。
  起点がなかった0.5の待ちを継続理由にせず、KUC127の別pass遅延とは区別する。
- [/] 段階間仲裁の設計レビューを反映し、action/phaseを単一枠へ共置した。
  無変更・拒否・低順位では認可を含む旧枠を復元し、直接queueと2消費入口を維持する。
  componentと通常rootの実AX Click同frame回帰を追加し、71で実行結果を回収する。
  source追加だけを動作成功へ数えず、未提供dragも成功扱いしない。
- [x] 73で段階間仲裁component16件と通常rootのAX同frame入力1件が実成功。
  strict ASTも実成功。検査中のKRR build検出で自側だけyieldしpostflight全0。
  strict Clippyの新driver4件はCopy/共通型/冗長Resultの問題としてsource是正し74で再実行する。
- [/] 行番号失敗は73の実boundsで画面外y4741/4722を選ぶ検証fixtureを特定。
  画面内の最後の有効行を実viewportから選択するsourceへ修正し、74で既存2回帰を再実行する。
  対象行数/scroll ack/dirty/readonly/履歴/実disk/noticeの条件は削らない。
- [x] 75でstrict AST・全features/targets Clippy・検査器218件が成功。
  仲裁17件と認可10件も成功。全hostは1167成功15失敗を回収し完了扱いにしない。
  正規functional intakeは実0だがproducerはIncomplete(MotionArtifact)/synthetic onlyであり、
  native実入力・媒体・公開の合格へ流用しない。
- [/] 75実AXでclose/restoreの対象が消失したのではなく、非activeのButtonをLabelとして
  探すfixture不整合と特定。公開KUCの操作可能性に対応するroleをexact検査へ修正し76で確認。
  合成Unicodeもfocus取得をcaret末尾移動と同一視せず、実select-all/ArrowRightで位置を検査する。
- [x] 76でclose全5scope・復元・合成Unicode4件が実成功。色付きVS16とoutlineの別crop、
  本文/selection/history/revision/disk、旧receipt拒否を既存実rootで維持した。
  strict AST/全features-targets Clippyも実成功。KRR build検出で自側だけyield、postflight全0。
  合成観測を三OS実IMEの成功へ昇格せず、途中の全hostを合格扱いにしない。
- [/] 検証器850件の実一覧を8分割へ一対一照合し、除外・重複・ignored・件数不足を拒否する
  ローカル検証補助を追加。純粋解析6件が成功、各partitionの実Rust実行はまだ未回収。
  元のCI/Justfile全件gate・600秒/容量/KRR制御は変更しない。8結果と同一source/lock/binaryの
  全一致を確認するまで、850件成功やrelease gate成功を主張しない。
- [/] 77の厳格一覧照合で、同packageに既存egui比較38件もあることを検出して実1拒否。
  body未実行、postflight全0。850本体の8分割と、無filterのintegration38件の計9分割へ是正する。
  Cargoの構造化artifactで2targetの欠落/追加/重複を拒否し、両binaryの実行前後SHAも記録する。
  parser純粋9件成功は実Rust888件の合格ではない。元の全件gateは変更しない。
- [x] 79でegui比較integration全38件が実成功（ignored/filteredとも0）。
  本体850件とは別の結果であり、888件全体の成功や公開可能を意味しない。
- [/] 78・80の本体partition1、81の入力/メニュー集中検査はKRR検知でKLEのみyield。
  各postflightのsource/lock/own group検査は実0。途中のtest行をpartition成功へ数えない。
  81のbefore/after公開selection診断も未回収のため、focus喪失の責任箇所は未断定。
- [x] 古い通知の拒否後もfresh sessionを維持する認可回帰を、Rename/Recolor/Ungroup/Closeへ
  拡充する。旧操作の拒否・再消費なし・文書/保存不変・fresh実port操作の適用を全て確認する。
  外部属性更新時の保持と同pass遅延Renameは別問題として追跡し、認証を省略して直さない。
- [x] 83/84で旧操作4種類を含む回帰1件が実成功。snapshotへメモリ上のsettingsとbindingも
  含めた84でstrict ASTが再成功。strict Clippyは実0（依存由来の既知future警告は別管理）。
  83の補助コード規約違反を規則変更せず是正し、84はKRR検知でKLEのみyield、postflight全0。
- [/] 固定原本のhandle_popupとegui実装を再監査し、「既存tab menu中は開始保留」という
  旧設計の誤りを訂正。85で固定0.36.1/互換0.36.2の実popup切替各2件が成功、postflight全0。
  既存menuを閉じgroup editorを開く通常KLE root回帰へ置換し、要求の確定消費を再検証する。
  target継承の複雑な代替実装は採用しない。原本解析の訂正であり、シナリオ除外ではない。
- [x] 86で通常rootの既存menu→改名欄切替、sizing/enabled/committedの3段階、正しいfocus、
  未確定要求の維持・確定消費・再投影後の世代安定と二重clear拒否が実成功。
  文書/group/settings/bindingとfixture全ファイルの不変も検査した。
  古い開始receiptが新要求を消さない実root負例も成功。strict AST/全features-targets Clippyと
  検査器218件が成功、postflight全0。全hostは1170成功12失敗なので全体合格ではない。
- [ ] 2026-10-29: KUCから独立したclose確認状態の不整合を固定原本と再照合する。
  policy=falseで対象を閉じた後のpending表示が旧numeric indexと現在UUID解決で異なる。
  表示互換とstale confirmの別文書誤閉鎖防止を分離して設計し、安易な期待緩和をしない。
- [x] close raw/current分離の設計を文書化しHighレビューを回収。P0/P1なし。
  private hostのopaque requestに発行時番号を保持、新raw viewは観測専用、既存current viewと
  UUID照合/消失拒否/force解除は維持する。UI表示成功や公開crate API変更は対象外。
- [x] 発行/新raw viewを実装し、literal matrixの原本値と現在位置を別々に検査する。
  current位置はliteral expected slotsから独立導出し、実registryと同じ計算で期待を作らない。
- [x] raw固定/current移動、対象削除/再生成後の確認・cancel拒否、再要求/重複/force/bulkを
  回帰へ追加し、owner/projection snapshotにもraw値を含める。strict AST/Clippyと全hostを回収。
  91でliteral matrix1件・request寿命10件が成功し、strict AST/全features-targets Clippyも成功。
  全host1199件は1188成功11失敗であり、closeの独立修正を全体合格へ昇格しない。
- [x] 2026-10-29: drag意味resolverは設計のみと判明。固定drag.rsに沿う副作用なしの
  可視境界→物理位置/所属変更の計画関数をprivate hostへ実装し、厳密回帰を追加する。
  KUC gesture/geometryを複製せず、UI admission/nearest policy/port寿命/保存の完了とはしない。
  91で意味resolver全14件・strict AST/Clippyが成功、HighレビューP0/P1なし。実drag接続は未完。
- [x] 実mainのcheck/contract/motion分岐を実CLI subprocessで確認する回帰2件が91で成功。
  正確なIncomplete/終了値と元本文・settings不変を確認した。native GUI入口の証明ではない。
- [x] 92で現行sourceの実Cargoコンパイルから合成入力の編集動画10frame/5stageを再生成し、
  producerのIncomplete(MotionArtifact)と媒体validatorの実0、元disk不変を回収した。
  synthetic診断であり、三OS実IME・全機能・公開gateの合格ではない。postflight全0。
- [ ] 外部Recolorの通常メニュー保持を、対象generationと操作認可identityの分離で実装する。
  上記設計の完全catalog照合、新しいcorrelation/nonce、旧予約/port拒否とfresh維持を検査する。
  external Renameの古いdraft問題を解消したとは扱わず、名前変更には継承を許可しない。
- [ ] dragの一度限りlease認可状態機械をprivate hostへ実装し、別cut拒否・失効終端cleanup・
  重複Finish・開始失敗後再利用禁止を検証する。全checkpoint結合と実UI admissionは別に残す。
- [ ] ownerの全raw構造keyと操作前後の世代更新を実装し、構造ABA/変更なし/失敗後変化/
  投影発行による不変を検査する。既存menu認可をこの世代だけで失効させない。
- [ ] 実ownerのmodel世代/domain/navigation/request/root/source record/出現をcheckpointへ結合し、
  generic admissionと接続したABA拒否・root違い・無変更投影の実回帰を確認する。
- [ ] drag portの発行時不変map/一度Start/旧origin終端/失効cleanupを接続し、既存単一pendingの
  Reorderと適用前再認可、Drag順位、元保存report分類を実装・検証する。通常提供falseの
  component batchを先行し、その成功を通常root成功と扱わない。
- [ ] 通常drag提供を有効化し、実pointer/再投影/失効Cancel/discard/multipassおよび
  scroll/部分clipを含む固定原本nearest比較を回収する。汎用UIやgeometryをhostへ実装しない。
- [ ] 古いGroupPopup起点の実LeasePortからの4種類の再配送がOldProjectionで拒否され、
  現在session・本文・設定・binding・実ファイルを変えない追加回帰を93で確認する。
- [ ] before-input本文同期の回帰から、固定原本が要求しないtoolbar後の暗黙focus復帰を分離。
  正確な旧文書拒否/新文書availability拒否/実入力refocus後復元を確認し、UI回避実装は追加しない。
- [ ] KUC129の公開後、通常rootのAdd to Group子項目の実入力回帰3件を再検証する。
  84で初期tab role誤りの修復後も、operationなしのsubmenu行がAX未公開と確認した。
  KLE側の座標推測やUI部品追加で回避しない。他のKLE残件はこの公開を待たずに進める。
- [x] 69はprepare完了前の起動を入口で拒否され、Rust未実行。70は測定timeoutで停止、
  postflight全0だがAST途中終了で新gutter本体未実行。再利用せず71を準備する。
  測定の固定期限・容量・KRR優先は変更せず、spawn変更のFD安全性を検証してから起動する。

### 2026-10-27 独立して進める検索ダイアログ結合

- [x] KUC更新/新診断/履歴oracle追加後の通常Python全件を再実行した。
  初回はsource admission不一致で実1を保持。追加14IDをP三OS必須/38literalケースとして登録し、
  旧1793policy entry/分類/OS/ケースは逆byte比較で不変を確認。review済18descriptorだけ更新、
  残528不変。retry01は実0、1479+17+166+40+44+42=1788件、skip0。
  5子result JSONを親が再読してsuccess true/skips0を照合した。Mac Pythonの成功であり、
  Rust/実コンパイル/エディタ/三OS native/公開gateの合格にはしない。
- [/] 診断CLIの任意実行ファイル指定と既存root binaryの再利用P1をsource修正。
  --storybook/--verifierを廃止し、固定workspaceの実Cargo metadataと各binへの実cargo rustcを
  照合する。private compiler metadata nonce/fresh=false/成功終了/実hashとstat前後を要求し、
  arbitrary/fresh true/省略/入替えを拒否する14構造単体を通常全件にも追加した。
  controllerのsource freeze/600s/12GiB床/6GiB成長/KRR優先は保持し、依存cacheは消去しない。
  実Cargo compile/実pipelineは未実行。synthetic診断/producer Incompleteを公開証拠へ昇格しない。
- [/] 固定0.36.1/互換0.36.2で共有する実TextEdit oracleへ、同一RawInputのText→Undoと
  次frame Redoの2回帰sourceを追加。安定前とfocused idle後を制御時刻で区別し、本文/cursor/
  focus/UndoRedo可否を独立期待値で検査する。親が既存replacement子module参照を明示pathへ
  修復し、両独立manifestのfmt-check実0を回収した。fresh48へ両fmtと既存just両oracle入口を
  加え、既存guard/旧stageを保持する。Rust body/通常host時間履歴接続は未実行・未完。
- [/] 入力面観測の原子性回帰を、valid Change/逆方向の最終選択を処理した後の
  未知toolbar拒否へ拡張する。一つ目の成功batchの後に二つ目が失敗する場合も、
  文書・履歴件数・未回収の観測を一つ目の成功状態へ保つことを実hostで検査するsourceを追加。
  Rust実行待ちを完了へ格上げしない。KUC担当mainは既に起動/114-117・120依頼済みであり、
  121/122/124の追加配送は未確認。共有送信上限を新chatや別経路で迂回しない。
- [/] 時間履歴の入力面本文とhost効果後の本文を区別する。neutral with_selectionを追加し、
  hostの選択変更を本文Arc共有へ置換。3 core回帰sourceと、明示begin/takeによるhost観測を追加。
  観測はKUC Change/SelectionChangedの値だけを使い、clipboard/toolbar/Undo後の本文で補完しない。
  Stateの原子的clone/commitへ接続し、失敗batchの部分観測や未回収captureの上書きを拒否する。
  host9回帰/実root2回帰sourceを追加。親が未focus入力、passを跨ぐcapture、最初のerrorの
  上書きを修復し、opaque click driverは旧回帰と共用。formatter/OpenSpec strict/運用52件は実0。
  Rust body未実行であり、通常hostの時間履歴/全UndoRedo互換/三OS/公開は未完。
- [/] 通常hostの時間履歴接続を、固定0.36.1 TextEditのfocused入力前後feedと固定
  Markdown/ReplaceText/外部checkpointの区別から設計する。公開KUC0.5.1のopaque observation/
  restoreは利用可能であり、新しい上流不足と断定しない。投影同期後・入力前のfallible observerを
  KLE adapterの既存同期driverへ追加し、観測失敗時のno-effectと実入力順の回帰を作る。
  3層の薄いrelayとtyped error、実host/rootを使う4回帰、error変換3単体のsourceを追加した。
  observerなしの既存経路では不要なsnapshotを生成しない。formatter/whole fmt/diffは実0。
  governance52件/10.235s実0、Rust bodyは未実行。既存scripts/openspecを1.15.0へ更新し、
  長い要件本文を制約維持でscenarioへ分離、重複task IDを整理してstrict validation実0。
  通常hostのEditingHistory置換、最終pass確定、時間feed/外部checkpoint/UI復元は未完。
- [/] 補助frame intakeを公開png0.18.1による実row decode/IEND/実bytes終端検査へ拡張。
  CRC/Adler検証と補助chunk CRC失敗の読み飛ばし禁止を明示する。実encoder fixtureと
  寸法/APNG/署名/切断/末尾余剰/独立したIHDR・IEND・tEXt CRC負例を追加。
  親がworkerの誤return型/存在しないAPI/expect_err追加を修復した。Rustfmtとlocked metadataは0、
  Rust body/実binary経路は未実行。interlacedの実fixture回帰は未追加。
- [/] 公開KUC0.5.1 writer/compositorとimage0.25.10のencodeをread-only照合し、RGBA8/
  non-interlacedの実row列を変換せずSHA-256へ通してmanifest pixel_hashへ比較するsource追加。
  sidecar同士の一致だけでなく、同じ偽pixel_hashを両方へ書いた負例でも拒否する。
  色変換/独自renderer/parser/別証拠schemaは作らない。実Rust検査はfresh48で回収する。
- [x] 接続driverのpath同一性と厳密型比較を含む構造unit6件を実行し0を回収。
  functional-frame-driver-path-unit-20261027-final.log、6tests/0.020s。
  同文の別file/別parent hardlinkを拒否し、同OSの同一fileの異表記だけを許容する。
  Windows実機/native/実binary成功とは扱わない。
- [/] 保存済みfunctional stage index/manifest/forwarding/PNGの独立intakeを実装。
  既存安全readerを共用し、通常file、実bytes SHA、寸法/hash、同root/全passの一回転送・
  serial/presentation厳密増加・state revision非減少、settled host不変を検査する。
  CLI/Justfileの診断入口と構造単体の正負例を追加。別candidate/公開成功形式は作らない。
  親がダミーread/未宣言test依存/整形後file上限を修復、空PNG・UTF-8範囲・serial0・CLI拒否を強化。
  Rust bodyは未実行であり、decode/glyph/native/canonical受入とは扱わない。
- [/] 実Storybook→実parity checkerの接続driverを追加し、producerのIncompleteを維持して
  全5段階10frame/settled独立期待値/実disk不変/実CLI終了結果を照合する。模造binaryは使わない。
  入力preimageへの誤期待値適用とbool/int同値比較を親が修復。実binary実行はfresh48で回収する。
- [x] 接続driverの構造unit5件を実行し成功。functional-frame-driver-unit-20261027-final.log。
  新Justfileを含む既存governance52件も実0。governance-functional-intake-20261027.log。
  構造fixtureはeditor/実IME/E2E成功の証拠ではない。

- [/] 本文とopaque UI選択の履歴前提回帰を追加。実Text入力と実KUC toolbar Undo/Redoを使い、
  本文一致を確認してから保存snapshotを復元し、実frame/文書revision/dirty/readonly/履歴件数を
  再検査する。通常hostの時間履歴接続や完全互換とは扱わない。既存回帰の不要改変を親が戻し、
  VS16/explicit child path/重複helperを修復、fmt/diff実0。Rust bodyはfresh48で回収する。
- [x] 既存just governance-test52件とdiagnostic-probe-test41件をPython3.14.3で再実行し実0回収。
  tmp/acceptance/kuc-v0.5.0-adoption-20261026/*history-payload-20261027.log。Rustの代替ではない。

- [/] 公開KUC0.5.1のobserve_unicode/native_observationsへ、KLEが破棄していた元forwarding
  receiptを全3生成経路でmove保持して接続する。借用getter/同owner最終frame照合を維持。
  native-acceptance feature/日本語commitとVS16星の合成診断/旧receiptと逆範囲拒否を追加。
  source-onlyで実OS由来や三OS/native合格ではない。Rust bodyとcanonical結合は未完。
- [/] 実KUC writerが返すinput/settled IDと寸法を補助stage indexへcreate-new保存する。
  文書/disk検査とencoder成功後だけ保存し、占有拒否/全pair参照を検証するsource追加。
  合成origin明示、run/leaf/nativeを捏造しない。release validator拒否負例を追加、Rust未実行。
- [/] 媒体回帰はpair内だけでなく全5段階全passの非空同root、frame_serialとpresentation
  revisionの厳密増加も検査する。欠落/非数値/空receipt拒否、既存文書/disk/PNG/dimension検査を
  保持。source追加・fmt-check/diff実0。正式Rust bodyはfresh48で回収する。

- [/] KUC writer後のsidecar重複拒否ではPNG/manifestを先に上書きする不備を、公開writerの
  fs::write順から特定し、保存前のstage/既存3file確認とcreate-new claimによる排他へ修復。
  claimは失敗後も保持し、MediaOutputもclaim/sidecarを占有判定に含める。KUC描画は変更しない。
  実frame重複保存時の全bytes保持、部分stage、不正名、同時claimの4回帰sourceを追加。
  既存stage validator/InvalidData分類とKUCの通常file出力先へのtyped作成失敗は保持。
  formatter/check/diff実0、Rust bodyは未実行。fresh48既存forwarding stageで回収する。

- [/] 実PNG bytesのSHA-256をmanifest/forwarding双方へ照合する共通test helperを追加。
  単体frame/入力settled pair/全click frameの回帰へ接続し、実writer出力のPNGのみ/sidecarのみを
  改変する2負例を追加した。sha2はStorybookのdev依存だけに追加し通常resolverでlock更新。
  fmt-check/locked metadata/diff実0。Rust body/PNG decode/native/canonical受入は未実行・未完。
- [/] 検索hint/invalid filter表示/履歴見出しの公開API不足をKUC0.5.1の型/retained実装と
  固定原本で照合し、既存120/122と重複しないKUC #124へ依頼/agent-executable DoDのみ起票した。
  https://github.com/HiroyukiFuruno/katana-ui-core/issues/124
  既存KUC担当への追加配送は共有上限により未了。起票を受領/公開の完了としない。
- [/] 旧migration ledgerの8月source不在/所有境界の記述を現在の作業へ再適用しないよう、
  physical source確認とcurrent設計/tasks優先を冒頭に追記した。旧失敗記録/全受入DoDは保持。

- [/] KUC opaque click継続の各実入力frameをwriterへ渡すprivate observerを接続した。
  旧input_clickも同じdriverへ委譲し手順を複製しない。実KUC frame/receipt/ownerをmoveし、
  callback前後のContext/frame/pass/discard/実文書を照合、媒体失敗のsourceも保持する。
  Bold/Undo/Redoの全入力とsettled frameの実writer回帰、書出し失敗・discard・文書切替の
  3負例を追加。親はfence可視性/型変更struct update依存を修復した。fmt/check/diff実0だが
  Rust bodyは未実行。fresh48へ専用stage追加、canonical全leaf/native/公開は未完。

- [/] registryKUC0.5.1へ通常Cargo resolverで更新し、CI3workflow/公開validator/正負回帰も一致。
  既存just update実0、policy13/governance52/diagnostics41件実通過。公式crate SHAとlock一致。
  proc-macro-crate2.0.2のexact datetime制約でtoml0.8系列が再解決される点を確認した。
  Rust全品質/major egui整合性/最終公開は別途未完。fresh48へ公開gate負例の専用stageも追加。
- [/] 実入力frameを書いた後、同host/context/viewportの空入力settled frameを採取する。
  両方で実文書/実diskを検査し、公開KUC writer receipt列へ2frameずつ追加する。
  親レビューでresize viewport reset、unused import、長関数/201行fileを修復。
  回帰は全pairの非空同root/一回配送/増加revision/寸法一致/前後owner不変とcommit履歴一件を要求。
  source-onlyであり、native origin/全leaf/canonical execution/動画合格とは扱わない。

- [/] static47の標準/独自ASTとadapter20件は実通過。Clippyはテスト4件のimport/所有String/
  RefCell借用寿命で失敗し修復した。linter208pass/1failは否定fixtureのmutation対象数誤認であり、
  偽Tree拒否を維持して修復する。filename suiteはcompile中にfree12GiB条件で自身groupだけ143中断。
  source/lock前後一致と自身group不在は0だが、final free12562376KiBのためpostflightは1。
  全gate成功とは扱わずfresh48で再検証する。KRR停止や条件緩和は行わない。

- [/] 46の実検査でworkspace ASTは通過。標準ASTのmagic-number4件と、テストの既存helper/
  TestResult/KucDialogTarget import・未使用import診断を回収し、意味付き定数/正しい既存定義へ
  修復した。expect/除外/テスト削除は追加しない。46はClippy中に別process所属判定失敗で
  自身groupを143中断、postflight0。47のfresh controllerで修正後を再検証する。

- [/] 実static45でAST12件、Clippy4件、linter206pass/1failを回収した。公開free関数を既存
  Session/Scanner/独立EventOpsのassociated関数へ移し、fixture helperはhistory siblingも
  利用できる最小family visibilityへ限定。router長関数、unused/type complexity/lazy errorも修復。
  TreeUpdate.nodesからの実AX getterはfilter/filter_map tupleの型由来だけを認識し、未知UIの
  labelや偽Treeは拒否する正負テストを追加。expect/誤ったmutation文字列は親が修復した。
  45はforeign PIDのcwd124で自身stage143中断、postflight0。46で再検証し、source修正を合格にしない。

- [/] 実frame採取前と最終pass後・inspector前に同じownerのactive文書を読み取り、
  forwarding sidecarへText/Unloaded/None/InvalidRawを明示して記録する。Textは実本文・
  raw path・通知済みbyte選択・文書revision・read-only・dirty・undo/redo件数を保持し、
  期待値や入力byte数から補完しない。借用失敗を伝播し、保存直前の文書不一致も拒否する。
  実置換の前後/disk不変・borrow失敗・UI frameなしの実文書切替拒否の3回帰source追加。
  ByteSelectionのprivate field誤用は親が公開accessorへ修復。独立期待値/canonical結合は未完。

- [/] functional passが捨てていた一回転送receiptを全pass保持し、最終frameのidentity/
  revision/record/paint/AXと照合してからKUC writerへ渡す。writerの公開receiptはstage_idだけ
  なのでprivate getterを使わず、実KUC manifestの6fieldを厳密に読み取ってSDK receiptへ照合する。
  create-newのKLE forwarding sidecarを追加し、実root正例/欠落/重複/別root/既存file保持の
  回帰sourceを追加。既存opaque motion semanticsは保持し、canonical公開gateは緩和しない。
  source leaf/run/profile/host前後/settled/nativeの結合は後続必須。fresh43へ追加計9stage。

- [/] 公開APIと既存functional evidence設計に沿い、input harnessのinspectorをContext終了後の
  最終KUC frameへ移した。各passで古いframeを捨て、先行失敗は保持し、観測自身のdiscard/
  再入は公開frame/pass/discard epochで拒否する。実rootを2passにする空入力と日本語⭐️置換の
  回帰sourceを追加し、後者は履歴一件/最終Undo locator/実disk不変を検査する。
  既存continuation/mediaの観測中discard拒否は削除せず、fresh43の追加計8stageへ含める。
  formatter/check/diffは実0、Rust GREENは未取得。全source leaf/media/nativeの結合は未完。
- [/] 証跡join監査では別Contextのconsumer stage PNGとfunctional root receiptをrun/leaf文字列だけで
  結合するworker案を採用しない。registryKUC0.5.0でもissuerはNoHostEffect専用で、既定dispatcherは
  実host効果を観測しない。既存functional evidence設計どおり同rootの入力/効果/settled媒体を
  新kindのproducer/validatorへ接続し、component artifactを実編集の成功へ流用しない。

- [/] scan失敗時のtyped Configuration/NotFoundとbootstrap診断/file出力保持を実FSで検査する
  launcher回帰2件を追加。workerのResult型取り違えは親がdowncast確認へ修復した。
  scannerのcase-insensitive FS/Windows invalid filename fixtureを範囲維持で修復した。
  High指摘のsymlink追跡とentry失敗無視は固定原本と同じなので仕様変更を採用せず、
  Unix実symlink/cycle/depth回帰を追加。新sourceのRust bodyは未実行、format/diffは実0。
  fresh43の全旧stageとcontrols保持/追加5stageを536c3aで確認、未prepare/未launch。

- [/] 実workspace scanとcaller設定を非公開hostに実装し、launcherから安定providerを通じて
  opaque leaseを実KUC rootへ中継する。diagnostic境界内の起動と結果FIFO消費を接続した。
  毎frame同期でKUCの行選択が消えるKLE使用上の不具合はchanged-only投影へ修復した。
  実FS/settings/ArrowDown→次frame Enter/open/save/one-shot/diagnosticの回帰sourceを追加。
  新Rust実行は未取得。fresh43は全既存stageと資源保護を維持し4stage追加、未起動。
- [x] Python3.14.3で正式governance52件とdiagnostic41件を再実行し実exit0を回収。
  tmp/acceptance/kuc-v0.5.0-adoption-20261026のpython3143ログを証跡とする。
  初回system Python3.9の失敗ログは保持し、Rustの合格には数えない。
- [/] KUC #121(global host command配送)と#122(partial-grapheme highlight policy)は
  2026-10-28の実照合でclosed、registry/GitHub v0.6.0公開を確認。KLEの固定依存/CI参照/
  公開validatorへ接続しjust update・governance52件・locked metadataは実0。
  #122の表示範囲はKUC SearchHighlightProjectionへ委譲し、VS16/結合文字/ZWJ/空一致/
  不正範囲の回帰sourceを追加。論理一致とジャンプ先を保持する。Rust bodyは未実行。
  #121のglobal action接続は未完。担当への追加配送は共有送信上限/停止設定により未実施で、
  担当起動済み又は受領済みと偽らない。上流公開待ちと下流接続未完を区別する。
- [ ] 固定原本search_tabs/{filename_tab,md_tab}.rsのquery/filter hint、include/excludeの
  invalid色、recent history headingを汎用KUC部品で踏襲する。registry0.5.0の検索投影型には
  独立fieldがないため公開APIの表現経路を詰める。原本にないloading/searchingをDoDへ足さず、
  KUC working treeの未公開query policyを公開済みとして使わない。

- [/] ユーザー是正: 上流Issue起票のみで停止せず、対応する担当sessionを起動する。
  現行/アーカイブ一覧でKUCの直近担当がアーカイブ済み・稼働中担当なしを確認し、
  01a17caa-bac9-7f51-8409-8ce2ef43ade5をKUC project/localで新規作成した。
  #114/115/116/117/120の修正・依存更新・全gate・Draft reviewから公開/整理まで依頼を配送済み。
  新規worktree/KRR停止/送信上限迂回なし。進捗取得は既存hookが拒否したため実装開始までは未確認。
  以後もIssue依頼と担当の起動・検証・公開を別の証拠として追跡し、KLEの独立作業を止めない。

- [ ] 公開KUC 0.5.0の`EguiTextCommandSurfaceHostRoot::synchronize_selection_dialog`
  をadapterの三層へopaque中継する。内部rootだけを見たAPI不足判定を取り消す。
  provider再同期、独自UI・dialog state・payload解釈を追加しない。
- [ ] 実rootと実文書hostによる有効lease/同revision/stale拒否/文書不変の回帰を追加し、
  資源保護付きの正式Rust検査で実行する。source確認だけでは完了にしない。
- [ ] 既存filename/workspace searchとKUC dialog eventを非公開hostで結合する。
  KUC待ちのタブ描画/gesture/origin契約とは別工程として進める。
  完全踏襲のfilter snapshotタイミングと結果選択の文書効果を回帰する。
- [x] 公開KUC 0.5.0に合わせegui/eframeを0.36.2へ整合し、他依存更新を保持した正規
  offline `just update-safe`でlockを再生成した。session32919/chunk92e28a exit0、
  非lock全source cmp0。manifest/lock review後の通常Python入口も51842/487a41 exit0。
  依存解決工程の完了であって、型・全Rust・三OS・公開の完了ではない。
- [x] 通常`just update`の全package互換更新→lock更新を実dry-runで固定した。
  KATANA_REPO未設定の4回帰5f928d、運用52回帰22e081はexit0。非互換版の個別移行評価と
  全品質gateは維持。reviewしたJustfile一件更新と新回帰一件をadmissionへ加え542受理803165。
- [x] 上記workflow変更後の通常Python入口を再実行・回収した。初回の旧argv期待1失敗を
  同じtest ID/検査範囲で修正し、normal02の1465+17+166+40+44+42件は全成功/skip0、
  実exit0/404.67秒。`tmp/acceptance/update-workflow-normal02-20261027/run.log`。
- [ ] source40はprepareのみで起動せず退役し、修正済みRustをfresh source・既存12GiB床/
  KRR優先で正式再検証する。normal Python成功をRust/三OS/公開の成功に数えない。
- [ ] filename dialogからworkspace結果/cacheを明示clearし、query/options/filter入力と
  現在診断を保持する。source追加後、同root tree変更だけでは再検索しないことと、明示clear
  後の同一入力・置換treeで再計算することを実host回帰で検査する。外側のmodal配線は別に残す。
- [ ] filename結果を実ownerの前面文書選択へ配送し、元report・既存再利用・新規open・保存と
  modal closeを保持する。消失pathと不正eventはowner無変更。現行root認証と実UI配線は別に検証する。
- [ ] 原本照合レビューの空queryでも空結果通知が出る差と、有効SearchRequestedの拒否を修復し
  正式回帰を実行する。source修復と初期/空白/filter、query/filter同frame/同key/stale/modeの
  回帰を追加したが、Rust bodyは未実行。正規cache評価を省略した成功no-opにしない。
- [/] 公開KUC0.5.1は正規resolverでsource採用済み。src1295件/feature不変、registry checksum/
  非yankを照合し、manifest/lock/CI全5参照/単一validator/正負回帰を揃えた。
  dependency-update-20261027-static48.log、通常Python1788件/運用52件も実0。
  全Rust/型/native gateは未回収であり、source採用を受入全体の完了にはしない。
- [ ] workspace検索の履歴上下移動/draft復帰を公開KUC policyで接続する。
  KUC #120へ依頼済み。query/options/term/結果の独立接続と、UI cursor/draft/キー処理を混同しない。
- [ ] 公開dialogのMarkdown query/options/検索要求を既存WorkspaceMarkdownSearchStateへ接続。
  全入力の先行検証、原本trigger/cache/validation/historyと実disk効果を保持する。
  filenameと3option識別を共通化し、KUC待ちの履歴キー処理やUI状態は実装しない。
  実FSの日本語/VS16・flags・invalid・同key submit・clear・原子的拒否を正式回帰で実行する。
- [ ] Markdown履歴termをKUC行/opaque対応表へ投影し、履歴選択/削除/消去を既存engineへ接続。
  同key選択の再検索、削除/消去時のquery/options/結果保持、世代/target/操作拒否を実FSで回帰。
  履歴キー操作待ちと分け、外側の空query表示条件・frame順・現行scope/one-shotは別工程で検証する。
  sourceと7回帰を追加し、High read-only reviewは指摘なし。root回帰は実KUCへのlease保持だけで、
  本番のmodal添付/typed通知配送/実操作を証明しない。Rust bodyはまだ実行していない。
- [ ] 新static41でMarkdown dialog/historyと実owner jumpを既存全gateへ追加して再検証する。
  共通modal/scopeの2stageも追加してprepare/launchしたが、94356/14510eはinitial native測定124で
  Rust前exit2。fresh42は23194/715d26でfree11294452KiB<12GiBのためRust前exit2。
  両cutのsource/lock postflight全0。床/KRR保護/全stage/期限/警告拒否を維持し、
  再使用せずfresh cutで実行する。source構文検査や起動前拒否をRust合格にしない。
- [ ] 共通WorkspaceSearchDialogとproviderのdialog portを実workspace/launcherへ接続し、
  全17回帰sourceを正式実行する。事前設計、両mode lease、独立dialog revision、先行検証、
  実owner結果/保存/jump、root通知のone-shot配送、no-activeとowner/domain/binding/closed/stale
  拒否のsourceを追加した。High reviewのhidden mode選択P2も修復したが、Rust型/実効果未検証。
  workspace tree供給/global menu・shortcut/lease添付/diagnostic FIFO消費を残し、
  optional provider APIをfull Storybook完成へ読み替えない。
- [ ] Markdown検索結果のpartial-grapheme highlightについて公開generic KUC API/policyを監査し、
  任意の合法queryでも画面を壊さない契約を満たす。原本はbyte範囲でsnippetを強調するが、
  KUC0.5.0はgrapheme途中の範囲をInvalidHighlightとする。typed拒否の回帰sourceは追加したが、
  それだけでは表示要件を満たさない。KLEでのglyph分割/独自描画/黙ったhighlight除去は禁止する。
- [ ] Markdown結果の実owner終端SelectDocumentAndJumpを既存foreground選択と共有jump効果へ
  結合する。原本がbyte_rangeを捨てる仕様を保持し、load失敗後もmodal/mode/line効果を残す。
  文書/履歴/選択保持、保存、missingと新規読取失敗、全view mode/readonlyの実FS回帰を実行する。

### 2026-10-27 タブ対象の安定化

- [ ] 固定KatanA `4f6a6287c650a38633c7baeb544a92e739c68567` の
  `views/panels/tree/tab_group_menu.rs` にあるディレクトリ起点の
  `CreateTabGroupMany` / `AddTabsToGroup` をStorybookの実操作から検証する。
  汎用ツリー・メニュー・入力配送はKUC、Markdownパスの原順収集、空集合の無操作、
  作成時のディレクトリ名と既定色、既存groupへの追加、所有状態と保存はhostが担う。
  固定ツリーの追加先から組み込みDemo（ID `demo`）を除き、無効な追加通知は保留操作を上書きしない。
  確定した入力から既存の複数member owner処理へ渡し、先頭のみ前面で開いて残りを
  後続frameにFIFO処理することを実KUC入力と永続化で検証する。既存の単一タブ操作や
  owner直呼びの試験はこの入口の検証として数えない。KatanA原本は編集しない。
  2026-11-10: 順序付きの解決済みメンバーを受けるhostの保留入口と回帰3件を追加。
  空集合では保留操作を保持し、次回更新で既存の作成・追加処理に渡す。
  実KUCツリーの入力接続、回帰のコンパイル・実行は未完了。
  公開KUC 0.6.1ではeguiのFileTree行を起点に同じopaque IDでContextMenuを
  開いて項目を受け取る公開経路を確認できず、[KUC #142](https://github.com/HiroyukiFuruno/katana-ui-core/issues/142)
  に汎用契約を依頼した。hostのファイル選定とグループ処理は依頼対象外。
  順序付きMarkdown抽出を既存の検索ツリースナップショットへ追加し、別のツリー定義や
  ファイル再走査を追加せず、hostの保留処理との順序回帰を追加した。実行検証は未回収。
  追検証: hostの作成・追加・空集合の3件は
  `current-directory-group-regression-retry-20261110.log` で通過し、階層順と拡張子判定も
  手元の最新hostテストバイナリで通過した。実KUCツリー起点の接続と検証は未完了。
  追加検証: 固定版 `process_groups.rs` と同じく、ディレクトリ名での作成も適用後に
  新グループのインライン改名を要求し、保留中は要求を出さない。
  `current-directory-group-inline-rename-20261110.log` でこの回帰を含むhost 7件が通過した。
  2026-12-07: KUC 0.7.8 の FileTree に固定し、既存の探索で確定したディレクトリの
  パスを、その子や表示名から復元せずスナップショットに保持する。ディレクトリ選択の実入力対照は
  通過したが、同一 Enter 入力の初回パスを破棄すると選択は初回だけに現れ、確定パスで欠落した。
  [KUC #206](https://github.com/HiroyukiFuruno/katana-ui-core/issues/206) に汎用契約を依頼した。
  `file_tree_pass_contract` の負例は公開の未達根拠として保持する。KLEは破棄パスを適用せず、
  公開契約を確認した後に最終パスの選択を既存ownerへ結合する。探索とグループ処理はKUCへ移さない。

- [/] 2026-11-10: Storybookの同一ticket内でownerを直接変更する再現を残し、確定時に
  stale history projectionを型で識別して拒否し、追加pollとqueue消費がないことを検査する。
  正常系は確定済みframeの後に本番owner APIで追加し、次の破棄パス付きframeで一件だけ
  FIFO消費する独立検査とした。AST/formatは通過。新規2件の実行と実KUC操作からの
  同等の結合証跡は未回収であり、既存drag 5件・collapse 3件の合格で代用しない。

- [ ] 同一UI更新内のstrip→前/次navigation→Someのdrag→末尾close_idxの採用順を
  `docs/v0-1-0-tab-action-arbitration.md`へ固定。menu closeと末尾closeの起点を公開KUCが
  同じRequestCloseへ潰すsourceを照合し、汎用origin契約をKUC #117へ依頼した。
  内部route/座標/labelや非契約の描画順をKLEで推測せず、公開版後に原本のphase採用を結合する。
  末尾close実rootの追加1と、未提供15操作が待機closeを壊さない拒否回帰1のsourceも追加。
  strict driverへ子fileも追加しrender index3保持。これらはdrag/phase成功の代用ではない。
  全new Rust body/型/AST/Clippy未実行。起点契約待ちに依存しない残作業を継続する。

- [ ] 一括Others/Left/Right/Allを同じ待機枠へ接続。相対操作の基準UUIDを適用時に再解決、
  Allは適用時の現文書列へ既存bulk ownerを一回呼ぶ。pinned保持/dirty迂回/元report/保存を維持。
  対象集合の受付時固定や新しいdirty確認は導入しない。消失/再生成無効果拒否、全Snapshot、
  全種別の原本互換・保存失敗・一枠競合・実root入力を検証する。Rust未実行のまま完了にしない。

- [ ] 単体RequestCloseを既存単一枠へ遅延接続し、受付record UUIDを適用時に再解決する。
  CloseQueuedは受付だけ、既存request_close_documentのpinned/dirty確認/元reportは変更しない。
  pending_close_confirmとは統合しない。全Snapshotへ待機UUID、旧pinned/dirty回帰は明示advanceへ。
  一回適用、同path再生成拒否、prefix close後の対象保持、不正slot非置換、拒否/旧consumer保持、
  selectionとの両順序競合の6回帰とtyped診断1のsourceを追加。Rust未実行、bulk/全phase未完了。

- [ ] 所属追加/解除を単一枠のMembership意味要求へ遅延接続。受理時の既存制約は維持し、
  元Membership/Group/Faultとsave-before-open/first/enqueued/失敗を保持。
  追加先消失はprepare_addの所属除去・unpin・saveより前にUnknownTargetで拒否する。
  Snapshotにraw group ID/pathと解除pathを追加。旧4ファイルを明示advanceへ移行し、
  親がworkerのsubset比較と残ったQueued記録のempty期待を全Snapshot/厳密二件照合へ修復。
  追加・解除・一回消費・消失・拒否保持・両候補競合の5回帰source、実rootの追加1と既存解除の
  二段階化、typed診断1を追加。root解除は専用補助fileへ分け両fileをstrict driverへ登録。
  同名Group header/menuの重複を、実AX anchor下の一意なboundsで選ぶ共通test helperへ修復し、
  既存Create候補とCloseの検査も保持。限定read-only review指摘なし、fmt/diff/admission実0。
  全new Rust body/型/AST/Clippy/三OS/媒体は未実行。close/全phase優先順/公開は未完了。

- [ ] CreateGroupを原本の初期member raw PathBufとして単一待機枠へ遅延接続。
  受付CreationQueuedと元Creation reportを分け、作成/保存/open/rename要求はadvanceで一回だけ。
  空名/#4A90D9/保存失敗/元Undeliveredを維持し、PinのUUID要求とraw path commandを混同しない。
  全Snapshotへ待機作成pathを追加、旧5件のdefaults/bytes/保存失敗/未知/現在pin/旧revision検査を
  明示advanceへ移行し、実rootも受付前不変と適用を分離。作成検査helperは専用fileへ分け、
  strict driverにも追加して検査を減らしていない。追加の一回消費/拒否保持/selection競合3件と
  typed診断1件のsourceを追加。限定read-only review指摘なし、fmt/diff/admission実0。
  全new Rust body/型/AST/Clippy/三OSは未実行。inline rename通知/ackは未解決のまま。
  close/membershipと全描画phase優先順、媒体/公開も未完了。

- [ ] RestoreClosedを既存単一枠へ遅延接続。受付RestoreQueuedと次UI passの元Restore/Faultを分離。
  適用時の最新履歴を既存ownerがpopし、saved-pin/失敗/最終保存reportを保持。
  Snapshotへ復元要求とraw履歴列を追加し、既存owner側も要求検査を追加した。
  受付前後不変/一回適用/履歴変化/空履歴/拒否保持/Pinとの競合の5回帰source、
  actual KUC root menu→復元tab/履歴消費後entry非表示の1回帰、診断1を追加。
  旧2回帰の元bytes/backup/saved-pin/save/failureを保ち明示advanceへ移行。
  親がworkerのQueued記録二重drain期待とfn長、rootのsuffix判定を正確なraw path比較へ修復。
  限定read-only review指摘なし。fmt/diff/admission実0。全new Rust body/型/AST/Clippyは未実行。
  close/create/membershipと全phase優先順、三OS/媒体/公開は引き続き未完了。

- [ ] pinを既存単一待機枠へ接続し、PinQueuedと次UI passの元Pin/Faultを分離したsource変更。
  既存admission/no-op/virtual拒否/元保存失敗reportを維持。全Snapshotへ待機slot/UUIDを追加。
  read-only reviewでP1（遅延中のslot移動で別文書をpin）が出たため、既存record UUIDを保持して
  適用時に同一recordを再解決し、消失/再生成はUnknownTargetで無保存拒否するsource修正。
  通常原本入力の効果と、追加host interleavingの対象寿命保護を区別し、原本直接owner APIの
  invalid slotでもsaveする契約は変更していない。再review具体的指摘なし、実行検証は未回収。
  実owner/store7回帰、実KUC rootのmenu Pin/trailing Unpin1、typed診断1のsourceを追加。
  既存3ファイルの保存失敗/epoch/nonce/collapse回帰も明示advanceへ移行し、親がworkerの
  sort後旧slot期待とfn30を修復。Snapshotの全検査をhelper分割で保持。fmt/diff/admission実0。
  全new Rust body/型/AST/Clippy/三OS/媒体は未実行で、P1を公開gate上の検証済み解決としない。

- [ ] 選択/左右移動を、Group又はSelectDocument(raw PathBuf)だけを保持する単一enum枠へ
  受付→次UI passの適用としてsource接続。ownerのgroup専用APIを保ち、拒否/旧consumerで
  選択要求を消さない。既存provider advanceが先に消費し元Selection/Group/Faultを保持する。
  SelectionQueuedのtyped pathと診断を追加し、受付を成功適用と区別した。
  既存選択/navigation/root回帰を明示advanceへ移行、全Snapshotに選択待機値を追加。
  受付前後不変/一回適用/失敗/拒否後保持/groupとの単一枠競合の4回帰と診断1を追加。
  親reviewでfn30分割、root実入力は受付時のactive/本文不変とadvance後を分けて検査。
  fmt/diff/admission実0、限定read-only review指摘なし。全new Rust実行/型/ASTは未回収。
  close/pin/create/membership/restoreの遅延移行、全描画phase優先順、三OS/公開は未完了。

- [ ] group headerの折り畳みを、既存単一selectorへ受付→次UI passの適用へsource接続。
  popup入口のToggleCollapse拒否は維持し、専用header入口だけを追加。二重queue/状態を増やさない。
  全Snapshotでpendingだけ変更、実V2/本文bytes、一回適用、popupとの一件採用、現在値no-opを
  扱う3回帰source、純粋selector2回帰、実KUC rootクリック→advance→可視memberの1回帰を追加。
  既存pin/collapseのreceipt期待もQueued/Groupへ移行し、epoch/save/実効果の検査を維持。
  親reviewでworkerの両操作適用という誤期待とno-op前snapshot時点を修復し、fn30へ分割。
  fmt/diff/admission実0。全new Rust body/型/AST/Clippyは未実行。全タブの時点互換ではない。

- [ ] 改名開始の公開契約をactive frame/record/locator/event/proposal/leaseで監査。
  既存overlay中の保留と開始成立を区別する通知を見つけられず、既存KUC #114へ依頼を追記。
  実rootに要求保持・明示解除/再要求・別tab menuによる保留の3回帰sourceを追加し、
  strictdriver/品質検査対象へ登録した。fmt/diff/admission実0、Rust body未実行。
  明示clearの検査を自動clear実装の成功とせず、開始ack/clearの本番接続は未完了。

- [ ] ownerの未配送inline rename要求をcatalogへ読み取り専用で結合し、matching/live/
  rename_offered/non-demoの条件でKUC公開request_inline_renameへ渡すsourceを追加。
  通常rename_offered=falseは維持し、投影やroot成功hashだけでowner要求をclearしない。
  catalog2回帰と実KUC root/AXの6条件（要求対象/提供可否/日本語⭐️/demo/欠落）を追加した。
  後者の提供trueは境界検査用の明示candidateであり、通常機能/実IME/色glyphの証明でない。
  Role::TextInputだけをstrict driverへ追加し、TextInput widget禁止の陰性検査も保持。
  fmt/diff/admissionは実0、全新Rust body/型/AST/Clippyは未実行。表示ackとclear接続も未完了。

- [ ] 原本group_headerのname!=demoを新規openingだけへ限定し、既open popupの
  Recolor/Ungroup/Close継続をKUC契約で投影するsource修正。popup/swatches/操作capabilityは
  生存groupへ常備、menu_availableだけnameで制限。semantic portの過剰な名前拒否を除去。
  原本の明示AppAction handlerにname拒否がないこととKUC lease/overlayの条件を直接確認した。
  normal rename_offered=falseは維持。hostへpopup-open/geometry/counterは追加しない。
  旧semantic拒否の誤期待はcatalog/current名の2モード肯定に置換し、代わりに実rootで
  closed demoのopening拒否、開いた後のdemo改名+再投影+3操作、閉じた後の再opening拒否の
  3回帰sourceを追加。全controls/FS/V2/元bytes/Queue→一回適用を確認するsourceで、未実行。
  親reviewでmissing fixture pathのread、mod path、fn30/file200を修復。read-only指摘なし。
  linterのroot実source一覧だけを別moduleへ分離し、全12 entryと順序の手動移設前後SHA一致、
  formatter後の12件/既存render index3を照合。新一覧moduleも長さ検査対象へ追加し除外なし。
  fmt/diff/admission実0。全追加Rust body/型/AST/実IME/三OS/媒体/公開は引き続き未達。

- [ ] popup4操作のportを既存selectorの遅延受付へsource接続した。GroupQueued候補と
  次passの元Group/Faultを区別し、selector拒否は元payload付きGroupQueueRejectedで保持。
  raw同名/現在色はUnchangedとして待機値を変更しない。既存caseは明示advanceと
  受付→適用の2件ログ検査へ移行し、Case.forward/acceptedで隠れ適用やlog破棄をしない。
  実port9組/同種last2方向/現在色/同名/拒否後待機値保持、typed診断の7新回帰sourceを追加。
  親reviewでworkerの誤ID ordinary-id→gとqueue log残留、fn30/file200を修復。
  読取レビュー指摘なし、fmt/収集admission/diff実0。全新Rust body/型/ASTは未実行。
  実root popupの同一run媒体/三OS/両版oracleと全タブ操作の適用時点は引き続き未完了。

- [ ] pending owner操作の消費をprovider.advance_workspace_update→launcherの各UI pass冒頭へ
  source接続した。原本shell_uiとegui/eframe0.36.1/0.36.2の各loop→app.uiを直接照合し、
  pending-openのContext frame fenceとは分離した。元Group/Faultを既存TabLogへ保持し、
  generic診断receiptを描画前に配送する。空は無操作、borrow拒否はqueue保持、適用失敗は消費済み。
  実owner/FS/store/logの5回帰と実root/同frame discard/Window dropの3回帰sourceを追加。
  親reviewでfn30、unused mut、借用errorのowned化、TabLogのprojection内可視性、
  create_menuのTestResult importを修復。fmt-check実0/diff実0、追加Rust body/AST/型は未実行。
  popup4操作の遅延受付/Queued・Applied診断も後続sourceへ接続したが、全新Rust未実行。
  実IME/両版oracle/全機能/三OS/媒体/公開を、この消費経路だけで完了扱いしない。

- [ ] CreateGroupをKUC DTO/menu/typed portから既存ownerへ接続するsourceを追加した。
  原本の平置き/submenu/空候補/先頭Create、空名/#4A90D9/raw member一件を保持。
  creation単体5、実root menu5、typed診断2の回帰sourceとvirtual強制拒否を追加。
  作成後renameのUndeliveredはhostでKnownFailureとし、内部fault/epochをFatal優先。
  親reviewでprivate DTO getterを使う案を破棄し、KUC実root/AXから検査する形へ変更。
  テスト用UI renderer/既存case削除/検査除外なし。全追加Rust bodyは未実行。
  実popup要求投影/clear、次update適用と全機能/native/媒体は未完了。
- [x] D2既定warning flag修復に伴う5descriptorだけを旧像逆算SHA一致で審査し、
  collection-admissionを更新。旧1791 policy/残535descriptorを保持、新2IDはP/L/M/W。
  run04は起動前失敗を保持、run05通常Python入口は実exit0、診断41件も実exit0。
  新Rust/native/三OS/全unit合格へ昇格しない。

- [x] staticfirst36で現cutのformat/AST/Clippy/metadataとpostflight全0を回収。
  長さ・型・診断所有境界・KUC状態ID canonical判定・testdriver境界を検査抑制なしで修復した。
  将来非互換block0.1.6の警告1件は継続。全runtime/native/公開合格とはしない。
- [ ] 同じ既存guard下で`just JOBS=1 unit-test`を実行し、各実失敗を修復する。
  補助agentが無許可で行ったCargo/skip結果は正式gateの代替としない。
  current-unit1は診断41とnormal Python1772通過後、既定`RUSTFLAGS=-D warnings`の
  自己拒否でRust前失敗。固定診断flagだけ認める回帰をRED→GREEN、関連18件を実0で回収。
  cfg/target/追加flag/encoded/config拒否と警告厳格化を維持。既存D2 base-testsを
  同じguardで先行再実行し、全入口の最終再検証も残す。

- [ ] staticfirst33で実AST/Clippyを実行し、長さ・hostテスト描画境界・popup戻り値の
  複雑性を検出した。format実0、AST/Clippy実101、postflightの前後source/lock比較等は全0。
  抑制せず責務別分割・戻り値alias・UI接続テストのlauncher移管で修復し、
  同じ正式gateと全回帰を再実行する。旧「未実行」は各過去cutの記録として読む。

- [ ] 原本TabToolbar→pending_action→次UI更新冒頭take/processの適用時点を設計へ固定し、
  owner単一pendingのqueue/getter/consumeをsource実装。最終Context pass後への独自延期と
  原本の次UI更新を同一視しない。最終pass媒体・同一run結合の義務は維持する。
  受付時不変/実V2/優先順/空/unsupported/失敗消費/別ownerの6回帰source、snapshot待機値捕捉。
  親reviewでslice型不整合/unused mut等を修復。fmtbc3c14/diffef283b実0、全新Rust未実行。
  popup4操作の受付とlauncherの各pass消費入口はsource接続したが未実行。
  Queued/Appliedと既存fenceの実行cadence、
  原本0.36.1/現0.36.2の再pass/discard/window終了の実root比較を継続する。

- [ ] RenameGroupのsemantic portを既存GroupLifecycleAction::Renameへ接続した。
  提供boolはcapability/admission共通で通常false、#114対応版の実root受入まで有効化しない。
  demo入力継続/日本語⭐️/空名/同名save、実JSON/本文bytes/保存失敗と拒否の7単体source。
  親reviewで架空helper/fixture複製/誤snapshot/menuとplaceholderのguard不整合を修復。
  fmt1c2bc2/diffceda16実0。全新Rust未実行。肯定単体の提供bool指定を実UI証明に使わない。
- [ ] popupの同frame複数変更は、原本apply_changesの単一Option<AppAction>後勝ち
  (Rename→Recolor→Ungroup→Close)を非公開hostで実装・実root回帰する。
  個別portの全件即時保存をframe互換の代替にしない。汎用KUCへ製品固有の採用順を移さない。
  GroupPopupActionSelectionと既存ownerへの単一適用をsource実装し、16組を含む5単体sourceを
  追加した。親reviewでunwrap/first-last期待/手書きDefault/owner処理重複を修復。
  fmt2c051b→b40837/diffb32042実0、全新Rust未実行。raw通知の同名/選択済み色の候補除外と
  実port/frame収集・破棄・一回適用、実root/媒体結合は未完了。

- [ ] 新規group作成のreport IDをownerの単一rename開始要求へ接続するsourceを実装した。
  保存/open失敗でも保持、期待ID一致時のみclearし文書/保存/bindingへ波及させない。
  初期/ID/clear/上書き/失敗/別ownerの6回帰source、既存無変更snapshotの要求捕捉を追加。
  親reviewで時計ID一意性の仮定と誤った既存未ロードpathのopen fixtureを修復。
  fmt9e992d→3667fa/diffbb90bd実0。新Rust未実行。Undeliveredは維持し、KUC実投影と
  確定frame後clear/Create menu/変更通知policy(#114)は未完了。保持だけで配送成功にしない。

- [ ] TabStrip dispatchの長いmatchをdocument/close/groupへ責務分離した。16操作、
  CloseAll guard/未知操作拒否、owner/reportの意味を保持。親reviewでmodule参照/import漏れを修復。
  whole fmt a2333a→d7e5ce/diff c77a62実0。正式Rust/ASTは未実行。
- [ ] 作成時の空名/#4A90D9/単一raw member、Create平置き/submenu条件を固定sourceから
  設計へ明示。公開KUCのrequest_inline_renameで次投影から開始できるため、同時API不在を
  上流blockerにしない。現在Undeliveredはhost接続不足。変更通知policyの#114とは区別し、
  新規作成/rename UI接続を継続する。まだ機能完成ではない。

- [x] 現行の通常Python入口を既存bounded child制限のまま再実行し、1772件
  (1463/17/166/40/44/42)とgovernance48件を実exit0で回収した。
  `tmp/acceptance/kuc-v0.5.0-adoption-20261026/{normal-unit-run03,governance-run02}.log`。
  run02の通常検査は実行前辞退であり実行結果に含めない。Rust/GUIの合格へ昇格しない。
- [ ] 既存EditingTimelineのcurrent相対read-only undo_len/redo_lenと8回帰sourceを追加した。
  遷移は変更せず、新engine/transaction IDを追加しない。fmt-check実0だがRust body未実行。
  hostのEditingHistory置換、opaque snapshotとの確定frame結合はまだ未完了。
- [ ] 実root/adapter/ArrowLeft、既存timelineとopaque snapshotを使うUndo/Redo再観測と
  別frame同値stateの2回帰sourceを追加した。本文不変、新requestで同snapshot再利用を確認する。
  whole fmt3074cd→fb4a15/diff272a3b実0。新Rust未実行のため受入完了とは扱わない。

- [ ] KUC opaque UI selection APIを公開adapter3層へ委譲する。HostBinding/Editorのrestoreは
  fresh provider lease→root同期→KUC restoreの順を守り、個別の失敗型を保持する。
  source実装と実root6/neutral coreへの持込み拒否AST1回帰sourceを追加し、親review修復済み。
  whole fmt45a58f→76e4b8/diff1ec9e3実0。全新Rust未実行。UI snapshotと意味履歴の結合、
  final pass/IME/同一frame複数編集のatomic連携は未実装であり、今回の入口だけで完了にしない。

- [ ] 未保存closeのpending対象を要求UUID+Record UUIDで保持する。pin後の現在slot解決と
  同path再生成/世代交代/別owner/重複応答のtyped拒否、取消でpendingだけ解除を実装。
  owner7/tab未mount強制通知拒否1の回帰source、snapshotの要求token比較を追加し親review修復。
  whole fmt078aca→7eeaaa/diffb5dd01実0。全新body未実行。原本の確認画面の到達性holdを
  勝手に解除せず、KUC確認UIやnative実入力の成功とは扱わない。DirtyConfirmationUi保持。
  - [x] 固定KatanAの `ShortcutContext::Modal` に合わせ、確認要求がある間は実Storybook rootの
    本文検索 `Primary+F` を抑止した。確認取消、描画後に要求が発生する競合、対象消失後に要求だけ
    残る場合の3件を回収した（`dirty-close-shortcut-root.log`）。確認画面の提供とは区別する。

- [ ] 固定drag/logicのghost最近接境界と公開KUC0.5のpointer領域方式の差をKUC #116へ
  依頼した。公開policy/anchorと外部root自動検証・依存更新/registry公開が対象。
  source診断で実行再現ではない。原本と異なる領域方式を採用してfull互換へしない。
  KLE placement resolver/drag lifetime/確定配送は未実装。独自geometryやlint抑制で補わない。
- [ ] 先行catalog/解決/navを責務分離して30行/200行制限へ修復し、親reviewでunused importを
  除去した。公開rootの実前後button3条件を1回帰sourceへ追加、元tab選択2条件も共用helperで
  維持。whole fmt-check656da6/diff7deb22実0。正式AST/Clippy/型/新bodyは未実行。

- [ ] 公開KUCのtab menu/typed proposalから既存groupへの追加/全groupからの解除を接続し
  原本互換を検証する。非virtual/非pinned、追加先id demo保護/非所属とcallback時の
  offered/current条件を保持。既存ownerと保存を共用し、追加report全体をlauncherへ渡す。
  source実装とhost11/診断5回帰を追加し親review済み。実在型/借用/slot/失効期待を修復。
  whole fmt-check bcd4b9→cc7a26実0、diff c5f654実0。全新Rust body未実行。新規group/inline rename、
  drag、native三OSと全source leaf受入は未完了。既存の品質gateを緩めない。

- [ ] 前後navigation/閉じたtabのrestoreを公開KUCから既存ownerへ接続し原本互換を検証する。
  raw順循環、count>1、activeなしの無操作を実装。復元は完全なtyped reportを保持し、
  selection/epoch内部faultと保存失敗をlauncherで分類。host追加8/diagnostics追加4の
  回帰sourceを追加。親reviewで型pattern/pin後slot/閉鎖後catalogを修復した。全body未実行。
  menu順/履歴時だけRestore/pinned Closeの無操作reportも固定sourceへ合わせた。
  nav追従scroll、空tab復元入口、virtual条件、group作成/移動menuは未完了。
  whole fmt-check5241ecとdiff f69088は実0だが、型/AST/Clippy/runtime受入ではない。

- [ ] group popupの解除/close/7色選択をKUC descriptor/typed proposalから既存ownerへ接続。
  demo保護は固定group_headerのname完全一致であり、id一致と混同しない。collapseは維持。
  定義済みopaque swatchだけを保存hexへ対応させ、現在値同値は保存を繰り返さない。
  group10件の回帰sourceを追加し、V2 sessionのgroup削除/色値・文書FSも照合した。
  保存失敗fixtureがtempdir外へV2保存しないよう、失敗先を子directoryへ修復。
  snapshotは欠落ファイル/V2保存/error通知も含む。全body未実行、fmt118b8d/diffのみ実0。
- [ ] 改名の変更時保存/空名とKUCのSubmit非空通知の差をKUC #114へ依頼した。
  既存#101は確定値の取り出しを対象としており、このpolicyは含まれない。既存renameを
  独自draft/RawInput解析で補完せず、対応registry採用後に原本互換を検証する。
- [ ] popup候補と独立したgroup表示色の公開契約をKUC #115へ依頼した。0.5のheader描画は
  group色を参照せず共通labelへ進む。7色保存の接続をheader/所属tabの色描画成功とは扱わない。
  両Issueとも依頼内容/実行可能な自動検証/依存更新/registry公開を完了条件として記載し、
  KUC/KatanAを直接編集していない。その他のKLE作業は上流待ちにしない。

- [ ] TabStripを実WorkspaceLeaseProviderの本文あり/なし両leaseへmountする接続コードを追加。
  既存derive_tab_orderだけから混在root/group/memberを作り、UUID＋raw path＋group出現で対象を
  保持。選択/close/bulk/pin/group開閉を既存ownerへ渡し、correlation/最新projection/binding/
  実在targetをIO前に照合する。drag/rename/recolor/group移動/restore/navigation/dirty確認は
  まだ接続せず、未提供proposalをRejectedにする。full Storybookの合格ではない。
- [ ] Selection/Close/Pin/Groupの型付きreportをFIFOへ保持し、launcherの既存診断経路へ接続。
  保存report内Failed、明示Unavailable、epoch faultを診断し、未完了機能や保存失敗をAppliedへ
  潰さない。各channelの診断FIFOをnative時系列やexecution/media receiptの代替にしない。
- [ ] tab proposal単体17件（公開rootの実AX boundsからのpointer2初期状態を含む1件）と
  launcher診断単体2件のsourceを追加。typed report、dirty待ち、保存失敗、目標値同値、
  stale/correlation/owner/host借用/失効、再生成UUID、KUC nonceの正負を含む。全Rust body未実行。
  親が非generic TestResult、借用競合、KUC Error未実装、epoch期待、診断fatal期待を修復。
- [x] 新sourceのstaticfirst32を既存保護controllerで試行し、実exit2で回収。
  initial free1305636KiB<12582912KiBでRust起動前に拒否。exit-freeze-summaryのsnapshot/
  compare/lockは全0。型/AST/Clippy/Rust bodyの合格ではない。追加guard3件後のwhole
  fmt-check0eccafとdiffは0。正式Rust gateの未完了は維持し、KRRの停止・guard緩和はしない。

- [ ] 既存registry Recordへ実行中UUIDを付与する。constructorに生成を集約し、通常materialize/
  activate_text/要求path付きmaterializeの全成功経路で同じUUIDをhostへ渡す実装を追加した。
  ロード失敗不変、pin/reorder保持、close/reopen別identity、bootstrap重複path別identityの
  新5回帰と既存direct materialize2回帰のidentity照合を追加。Rust bodyは未実行。
  親の継続reviewで既存persistent_snapshot fixtureが同じhost cloneを別Recordへ入れる経路を
  確認したため、loadedでhost UUIDを継承する案を修正。constructorは必ず新Record UUIDを発行し、
  渡されたhost値へ付与する。共有Rc/本文/選択/元hostを保持する追加1回帰も未実行。
- [ ] 未ロード文書のbindingをpath＋Record UUIDへ変更し、同path別record/close再生成の
  epoch更新、同recordのpin並べ替えによるepoch不変の3回帰を追加した。Rust body未実行。
  loadedもRc二つ＋Record UUIDで照合し、同path・同Rcの別Recordを拒否する追加1回帰を追加。
  通常の同Record host cloneは従来どおり同じbindingである。テストの非公開型importも親が修復。
- [ ] 固定tab_item/mod.rs→action/process_document.rs→app/document.rsを照合し、選択は
  raw path先頭一致のまま維持。Foregroundの既存owner入口へglobal search modal closeを
  接続し、reuse/reselect/load failureとBackground非干渉の2回帰を追加。Rust body未実行。
- [x] このsourceのwhole fmt-check exec02e984とgit diff --checkは実0。これはAST/Clippy/
  型/Rust body/実UIの成功ではない。新依存graphのcargo treeはKUC0.5.0のみを選択した。
- [ ] 上記の正式Rust検査を回収し、Record UUIDとgroup出現をopaque targetへ結合する。
  TabStripの実mount/全proposal/drag開始port継続、dirty確認、dialogとtimelineは依然未完了。

- [x] GitHub Release、公式registry index、配布crateの一致を確認。
  v0.5.0 checksum6c911d99b3a2df380ca3c78d0b4f7aa2ca26f2c27a14f36be684e84719e76154、
  MSRV1.95、非yanked。KUC #88/#97/#101/#108/#110/#111/#112はCLOSED。
  これはKLEへの接続・三OS受入の完了ではない。
- [ ] exact依存/承認版helper/CI refを0.5.0へ揃え、他依存の更新候補も検証する。
  旧0.4.4の448/864、1772件の成功は新manifest/lockへ合算しない。
  egui/eframe0.37は公開KUCのegui0.36型境界を保つため据え置く。
  proc-macro-crate2.0.2に伴う旧toml系列の降格もLinux経路で評価する。
  実変更とjust update-safeは完了。新541入力の通常Python1772件、governance48件、実helper
  metadata CLIは成功。新Rust/全platform gateは未回収のため本項全体は未完了。
  最新TOMLの個別dry-runはexact datetime制約で実exit101。詳細はreadiness最新節に保持。
- [ ] 公開leaseのContextMenu resolverへ既存clipboard probeを接続する。
  事前境界はfunctional-storybook-host-design.mdのv0.5.0節。KUCの表示時点に解決し、
  scope/revision/borrow guardをIO前に行う。開閉UIや別画像取得をKLEへ持たせない。
  leaseへの接続と追加13件のテストsourceは実装済み。閉時のbackend初期化禁止を含む。
  Rust実行・実root開閉・native画像陽性は未回収。
- [ ] opaque UI snapshotと既存core履歴、typed tab/group proposalと既存owner、
  公開selection dialogと既存host IOを接続し、正式rootで再検証する。
  tab接続の事前境界と継続portの扱いは`docs/v0-1-0-kuc-0-5-tab-integration-design.md`。
  調査workerのKLE checkoutでfixed refが見えないという報告を原本未提供とは扱わず、
  親がKatanA checkoutの固定commitとgroup_header/dragを直接照合した。
  本文の安定UUIDをtext_state_idへ接続し、単体3件を追加。tab出現の安定identityと全操作、
  opaque Undo配送の完了ではない。公開rootでの別文書復元拒否/元文書clone復元の回帰sourceを
  追加した。公開pointer continuationと確定後snapshotを使用。正式実行は未回収。
- [ ] 新sourceのformat/AST/厳格Clippyを先行し、全test IDの実行と三OS同一run証跡、
  Draftレビュー/CI/公開/事後整理まで進める。KRRの停止依頼や保護条件の緩和はしない。

## 2026-10-25 順序付きowner viewの接続

- [x] 旧KUC0.4.2固定の公開scriptが現manifest0.4.4を拒否する実再現を取り、承認exact pinを
  保った共通helperへ修復。governance48件と実Cargo metadata CLIを親が実exit0回収した。
  他の公開順序/token/registry可視確認/future-incompatibility検査は変更していない。
- [x] 変更2/new2 descriptorだけ認証更新し、他536 descriptorとauthorityの他fieldを保持。
  更新後541入力の通常run08は旧1463/311.073秒、builder17/resolver166/relevant40/
  tracked44/alias42と親の最後の一致確認まで実exit0。Rust gateの代替にはしない。
- [x] 共通helper移管へRust release checkerを追随させた修正をformalに検証する。
  既存6 IDを維持し、helper呼出し/版drift/feature/metadata欠落の負例を追加。
  structured TOML版解釈はsource-closure checkout refと共用した。static29/30の静的全stageと
  全postflightは0、static30のpublish6件/source_closure_contract11件も成功。全parityではない。

- [x] 復元helper最適化後の通常Python全入口run07を完走。exec59366実0、旧1463件/309.843秒、
  builder17/resolver166/relevant40/tracked44/alias42が全てsuccess=true/skip0、最後の親admission
  照合も成功した。539入力を固定し、個別retry成功の合算や既存期限の延長はしていない。

- [x] 独立実装の現cutを保護付きstaticfirst22で実検証した。format/AST/全workspace厳格Clippy/
  metadata/全postflightは実0、core138件・結合9件・doctest43件が成功。
  hostは813成功/3失敗で全体未合格。追加clipboard7件/readonly authoring5件/clean Save1件と
  owner tab order6件は成功した。ガター2件はKUC #108のtexture上限、残るreadonly clean Saveの
  notice/outcome回帰はKLE側の修復対象。全root・三OS・公開の合格へ読み替えない。

- [x] clean fileのSaveを固定原本へ合わせて限定検証した。原本contextのSave提示と
  `handle_save_document`のdirty先行guardに従い、readonly fileでもenabled、clean commandは
  保存APIへ進まない。低位prepare_saveのReadOnly/未接続memory拒否は維持した。
  実fileと外部変更での不変回帰を追加し、whole format/diffは0。
  事前設計は`tmp/acceptance/kle-independent-20261025/CLEAN-SAVE-PARITY-PLAN.md`。
  staticfirst22でfile不変回帰は成功したがnotice/outcome回帰が失敗し、消費時Stateによる
  共通notice分類へ修復した。notification混在、編集/別command混在、同revisionの
  二つのSave effectを追加検査し、static27で成功。virtual保存やstatus全体の互換は別条件。

- [ ] Context `ingest_clipboard` の既存host endpointを接続する。先行設計は
  `tmp/acceptance/kle-independent-20261025/CLIPBOARD-INGEST-PLAN.md` の親確定phase A。
  既存capture優先順・通常Pasteを維持し、probe→再取得→既存prepare/validate/publishへ。
  pending clipboard writeとの競合は取得前に拒否する。UIのdisabledは今回変更せず、
  native陽性・availability表示・readonly asset副作用の原本差を未達として別に検証する。
  sourceを実装し、親レビューの型/再取得失敗/fixture不整合を修復。空batch偽成功防止と
  同batch Copyのrollbackも回帰に追加。UI表示直前の汎用resolverはKUC #112へ依頼し、
  host projection値の注入自体が不可能だとの旧断定とは区別した。実UI/Nativeは未達。
- [/] 不足APIの早計な断定を防ぐ是正: 純粋ContextProjection内のIO禁止を、host全体の
  availability解決禁止と同一視しない。既存presentationにenabledは既にある。
  host IO段階・Opened通知・projection準備の接続を調べる前にKUC新API必須とせず、
  初稿のKUC待ち断定と画像拡張子が原本より狭いとの誤記を撤回した。新Issue根拠にしない。

- [ ] 読み取り専用context authoringを固定原本へ合わせる。inlineは選択条件だけ、
  構造/挿入/codeは有効、認識済みauthoringはhost配送で文書無変更にする実装を追加した。
  unknown拒否、低位ReadOnly拒否、editable陽性、実file/履歴不変、selection三方向、
  `.md`のFormat表示条件を回帰に追加。static27のhost限定回帰は成功、UI全体の受入は未回収。
  KUC UIやfloatingのreadonly条件は変更しない。原本のreference早期returnに従いnoticeも
  保持する追加修復を行い、dispatcherとの共通lookup、31 IDの実opaque effect/実file、
  dropdown・未知拒否・Save/search混在の回帰を追加した。static27で修復後の成功を回収した。
  事前設計は`tmp/acceptance/kle-independent-20261025/READONLY-AUTHORING-PLAN.md`。
- [x] readonlyの認識済み31操作/通知保持/dropdown/未知拒否/Save・search混在の
  実file/opaque effect回帰をstatic27で成功確認。低位ReadOnly拒否を保持した。
  readonly UI全体や三OS/最終selectionの受入とは区別する。
- [x] 最適化後normal run03〜06の失敗を保持し、run08で通常全入口の後続成功を回収。
  以下は旧失敗の履歴であり現在の未回収ではない。run03は実exit1。旧1463中fixture ENOSPC2、tracked44のGit期限超過で
  停止。builder17/resolver166/relevant40は成功、aliasは未到達。旧ENOSPC2の個別retryは
  1.261秒で実成功したが通常全gateの失敗は取り消さない。ログと親のsource前後一致を
  `tmp/acceptance/kle-independent-20261025/RUN03-RESULTS.md`へ保存。
  別alias retryの42 bodyは成功したが、修正テストのcontext認証不一致でverifierが拒否。
  binding obligationの該当context一項とadmission SHAだけ修復し、164vectors/cases保持を照合。
  検査条件・期限は緩和せず、正式再実行を回収する。
  修復後の個別alias42とtracked44は既存bounded入口/検証器/前後source照合まで成功。
  通常run05は旧1463/builder17/resolver成功後、relevantの既存180秒上限で停止した。
  限定成功の合算で通常gateを成功扱いしない。539入力の終了後独立照合は一致。
  run06は旧1463/builder17/resolver成功後、relevant40中1件でtamper検出前に既存Git read
  deadlineが先行して実exit1。その定義の個別実行1件/1.138秒/exit0も全体へ合算しない。

- [x] KUC待ちを再切分。Markdown変換本体の限定原本照合は差異未検出。
  governance35件、diagnostic-probe41件を現sourceで実成功。全体互換の証明にはしない。
- [x] 通常Python gateの認証入力を更新後lockへ接続し、既存全bodyを実行する。
  初回はadmissionのCargo.lock SHAだけが不一致で停止。追加/削除0、他の入力は不変。
  親はTOML構造比較でレビュー済み4更新と対応参照以外の全semantic不変を確認済み。
  この1行だけ更新し、元SDK fixture/alias/検査条件を変えずに通常入口を再実行する。
  run01は実exit0、旧1463/builder17/resolver166/relevant40/tracked44/alias42が成功。
  535入力の前後digest48d3aeae9b901b1fda9fa5fa01287b92a069d6ba6c5f620f8e6c742bd4670afaは一致。
- [x] 固定metadata復元の重複走査を、意味と認証を保持して線形化した。時間閾値でなく
  反復回数8/期待1の実redを保持し、original164と既存4修復objectを変更せず5件目を明示認証する。
  設計は`tmp/acceptance/kle-independent-20261025/RESTORE-LINEARITY-PLAN.md`。
  変更後の回帰/alias/通常全gateをrun08で実行し、最適化前成功を流用しない。
  alias rawのtest_original_test_and_fixture_bytes_preservedが同一map共用/入力不変/
  escape/duplicate-last-wins/原本と修復認証を実assertし成功。raw hashも親が再照合した。

- [x] 既存ownerのdocuments/groupsから原本のDrawItemCollectorと同じ順序列を導出し、
  WorkspaceOwnerViewの実経路へ含める。第二store、UI、lease、操作targetは追加しない。
  pinned文書順、group headerと各非pinned memberの文書順、非所属文書順を維持し、
  空/collapsed groupと複数groupへの同一文書出現を保持する。indexは同じview内参照に限る。
  事前設計は`tmp/acceptance/workspace-tab-boundary-audit-20261024/ORDERED-VIEW-IMPLEMENTATION-PLAN.md`。
  `workspace_owner/tab_order.rs`を`view()`へ接続し、whole `just fmt-check`は実0。
  この項は実装sourceの完了であり、新規unit5件/owner fixture1件の成功を意味しない。
- [x] owner viewの順序・空group・複数membership・collapsed・unloaded・raw active保持と無変更を限定検証した。
  公開KUCの混在順序/操作終端が未提供のため、このデータ接続を画面実装完了にしない。
  Unixの異なる非UTF8 raw pathが同じdisplay文字列になる場合も別indexを保持する回帰を追加。
  実owner回帰はactiveなし/未ロード/範囲外に加え、loaded active二経路の本文stateも比較する。
  static27でunit5件/実owner1件が成功し、format/AST/Clippyも0。公開rootのUI接続は未完。
- [x] この変更前のsourceでstaticfirst2のformat/AST/厳格Clippy/metadataと全postflightを
  実0で回収し、listing6の826/38 IDsと同じ共通sourceであることを親が検証した。
  864件のbodyは未開始。今回のsource変更後へこの成功を流用せず、新cutで再検証する。

## 2026-10-25 依存関係の更新候補

- [x] `cargo upgrade -i --dry-run`と`cargo update --dry-run`で最新候補を照会。
  KUC sparse indexは0.4.4、Floem HEADは採用済み1351ffbのまま。
- [ ] gix-hashtable0.18.1/gix-parallel0.50.1/gix-utils0.5.2/roxmltree0.21.2へ
  lockを更新した候補を全gateで検証する。取得とworkspace/all-feature/all-targetのlocked
  offline treeは成功。意図しないtempfile→getrandomの切替は元の0.4.3へ戻して解決を確認した。
  本項は検証済み採用ではない。過去のSDK/annotation/native証跡へ新lockを混ぜない。
- [ ] egui/eframe0.37.0はKUC0.4.4のegui0.36型境界と別に移行評価する。
  proc-macro-crate2.0.2はtoml_edit=0.20.2/toml_datetime=0.6.3へ固定するため、Linux経路の
  降格影響を検証するまでは2.0.0を維持する。generic-array0.14.9はcrypto-common0.1.7の
  =0.14.7制約で解決不能を実確認した。更新を通すための依存除外やgate緩和はしない。

## 2026-10-25 静的検査先行への是正

- [/] 手戻りと目先の反復への是正: 広いruntimeより先に、実入口のworkspace format、正式AST、
  全target/all-featureの厳格Clippyを通す。単体ファイルformatの成功で代替しない。
  同じsource集合で静的検査・testable target一覧・全test ID一覧を結合してからruntimeへ進む。
  アンチパターンはruntimeを先に積み上げ、後でhelperの構造違反を見つけること。
  検索語: `static before runtime`, `source cut`, `whole entry format`, `no cross-cut aggregation`。
- [x] 旧source cutの有限実行を回収。826 unit/38 integrationのうち742件が完走。
  unit10の64件はKRR中断、unit13の58件は600秒期限で未完。途中passは算入しない。
  64/58をそれぞれ8 partへ分割し、全122 IDと112 controllerの保持を親が照合したが未実行。
  その後のClippyで公開root回帰helperのtype_complexityを検出したため、旧cutの合格を
  修正後のcurrent sourceへ合算しない。旧manifest/各attempt/ログは保存する。
- [ ] helperの不要な第2戻り値をなくした修復後に正式静的検査を回収する。
  ラベル一致assertを収集関数へ移し、ラベル→整列→同一行/非重複の順序と全条件を保持。
  実入口edition2024 formatは0、Clippy/AST/公開root6件の再回収は未完。
- [ ] 新cutのstatic結果とsource集合が一致したfresh listingを取得し、同一cutの全864 IDを
  欠落なく実行する。重い2群は8件単位、他群は64件以下とし、600秒等のguardは維持する。
  KRR検出時は自身のみ停止、検出PIDの実終了確認後だけfresh attemptで再開する。
- [ ] 公開rootの混在順序・非操作status AX、実workspace投影、時間履歴/opaque UI snapshot、
  全機能Storybook・三OS実IME/VS16色glyph・同一run媒体結合・公開・事後整理を閉じる。
  KUC #97の必要性は固定egui0.36.1のarchiveまで再照合した。byte範囲だけの代用はしない。

## 2026-10-25 実行結果（旧cutの履歴）

- [x] host検索accelerator修正の実unit回収。searchhost1で追加17件が全成功。
  host全体は795成功/既知長文texture2失敗、doc2成功。formatと全postflightは0だが、
  新tab回帰helperの関数長AST違反があり、全gate合格ではない。
- [ ] 公開KUC rootの混在順序と接続。taborder3の陽性controlは実成功、混在例は
  Pinned/Tail/Group/Memberとなり原本のPinned/Group/Member/Tailと実不一致。
  KUC #101に公開API・再現・修正後期待を追記し、公開本文の完全一致を確認した。
  helperは検査条件を保持して分割済み、単体format checkのみ成功。
  taborder4はKRR検出でpreflight停止、keyboard7はAST中断・実root検査前停止。
  source/lock/資源の開始後postflightは0。KRRを停止せず、旧runを再利用しない。
- [ ] 現sourceのparity listingを取得し、全IDを覆うexact batchを実行する。
  既存guardと2つのcanonical listingを使うlisting4は実0、826/38の一覧を取得した。
  後続source修正後の新listingと全bodyの実行が残る。履歴の件数を現source合格にしない。
- [x] helperの正式静的検査修復と公開root判別回帰を実回収。
  listing1/2のfunction/file-length、listing3の子module参照失敗を保持し、規則を緩めず
  描画fixtureとAX検査を分離した。listing4はformat/AST/826 unit・38 integration listingと
  全postflightが0。publicroots1は6件実行、tab-only/操作可能status2経路の3件成功、
  tab混在順序/非操作status2経路の3件失敗、format/AST/全postflightは0。
  非操作statusのAXラベル欠落はhostなしのadapter/full-root双方で実再現し、KUC #111へ
  依頼・受入条件を記載して公開本文の完全一致を確認した。UIやAXをKLEへ複製していない。
- [ ] 独立HighのP2（status AXのhidden未検査）を共通assertへ追加した修正を再検証する。
  P0/P1は0、実入口のedition2024 formatは0。追加後の正式gate/6件は未回収。
  listing4の成功を追加後のsource合格へ流用しない。全bodyの分割candidateは親reviewの
  P1（同一600秒枠への再集約、postflight parser不一致）を修復してから採用する。

## 2026-10-24 現行契約と検証閉包

- [/] 境界の新旧規約混在を是正。design.mdの現行所有契約と旧移行記録を分離し、
  通常check/motionの実workspace接続済み・全受入未達という現sourceへ記述を合わせた。
  全境界監査・完全互換の完了ではない。
- [x] 厳格Rust静的検査の修復後回収。lint17のformat/正式AST/全target全feature Clippyと
  全postflightは実0。全runtime・source-leaf・三OSの別gateを残す。
- [x] 固定SDK fixture修復の認証閉包を閉じる。旧17原本/lock、scratch配置、virtual FSの
  実装修復を採用し、bounded resolver166/relevant40/tracked44と文書集合回帰1は実pass。
  SDK alias保持caseの4差分を原本SHA更新で通す案はP1棄却。原本164を不変保存する
  旧像/live新像/canonical diffの別証明を接続し、陰性検証と元42/62義務を維持した。
  normal07は実exit0/506.175秒、旧1463/builder17/resolver166/relevant40/tracked44/alias42
  が成功、source/admission535件の前後一致を確認。全263 alias/418 binding vectors不変。
  metadataの整列・旧descriptor・改行消失を親が修復し、normal06失敗を保存して単体と
  全体を再実行した。証跡はsdk-fixed-fixture-repair-20261024/FULL-NORMAL07-COLLECTION.md。
  この有限Python修復の完了は、全Rust・エディター・三OS・公開の完了ではない。
- [ ] 通常Storybook run8の17失敗を解消する。正式format/ASTと全postflightは0だが、
  App218件は201pass/17fail/ignored0/filtered1、472.82秒。入力最終選択、検索focus/shortcut、
  selection確立、status/媒体を原因別に検証し、全件を上流原因と断定しない。
  run7は空き容量floor不合格で保持し、3.7GiB回収後にfresh run8を完走した。
- [ ] Primary+Fのhost修復を再検証する。HOST-ACCELERATOR.mdを先に固定し、宣言・
  隣接typed pairの単一toggle・shared open/closeと実KUC moleculeのunitを10 pathへ追加。
  独立High指摘0、format check0、旧28 testファイル/transaction不変を確認した。
  query/options/replacement・gutter pendingと文書/履歴を維持する。コンパイル・unit・
  元の実root3件は未取得であり、公開KUC側のgenericキー配送/focusをhostへ複製しない。
- [ ] workspace tab/groupの実root投影を実装する。独立監査でactive/empty両出口の欠落を
  確認した。UI部品はKUC、投影と文書状態は独立host、adapterはopaque relayを維持する。
  固定原本の順序/空group/membership/activeとinactive dirtyを先に対応させる。
  公開proposal終端・retained状態・workspace操作scopeは別契約として検証し、
  disabled表示だけをfull parityや公開可能MVPとしない。
  PUBLIC-ROOT-ORDER.mdの公開root回帰2件を追加し、texture回収/同一行条件を審査修復。
  2回ともCargo開始前の計測/容量拒否であり、期待順序を変更せず実行結果を回収する。
- [ ] full parityの実完走。826/38 listingは取得したが単一jobは600秒で未完。
  上限緩和やcase省略で通さず、同一sourceの完全ID集合を覆う閉じた実行分割を検証する。
  標準libtest複数exact filterの確認後、13 unit/1 integration batch候補と11陰性自己検査を
  親が独立照合した。履歴listingを現sourceの全body成功へ流用せず、正式実行を残す。

## 2026-10-21 継続

### 2026-10-23 タブグループ実装と再検証

- [/] 2026-10-24 実経路監査: 通常入力/Markdown/検索置換/Undoの4経路は共通coreとKUC rootへ接続し、当該範囲に編集/描画/emoji/hit testの複製は検出なし。ただし対話のfunctional workspaceとmotion/checkのscenario sessionが異なるP1不適合を確認した。既存workspace/provider/frame更新と実効果を共用する設計・計画から修復し、constructor差替えだけで完了にしない。時間timeline接続とKUC opaque snapshotも未達。全体境界・互換性の合格ではない。
- [/] 2026-10-24 依存更新後の実検証: root lock724→726、KUC044/gix087/pack077/zlib040を選択、Git25 records/edges不変。公開checksumと全lock差分を照合し、proc-macro-crateの互換性競合をdry-runで再現した。取得3件とlocked/offline macOS metadata467、admission514、fmt、governance35は実0。current owner55も実pass/postflight0。broaderはcore138+docs9+compile-fail43 pass、host727pass/2長文texturefail。AST/parity全件は観測/計測で自身停止し未完。D2の古い固定ref基準を修正し新負例を追加、修正後のRust実行は未取得。部分合格を全機能/三OS/公開へ昇格しない。
- [ ] SDK候補の新規checkout再現性を修復する。履歴tmp内のSOURCE-BEFORE/TEST-MANIFEST読取り3箇所と存在しないcontracts/ACTIVEを正式resource/実contractへ置換し、元164 descriptor/42 IDs/62 OS義務/旧1732 policyとassertion意図を保持する。候補40pass/1failure/1errorとunbound vectorを採用合格にしない。設計F2に従い歴史的acceptance directoryなしのfresh実行で検証してから統合する。

- [/] 2026-10-24 継続: 最終combined候補を独立High P0/P1/P2ゼロ後にactualへ52path採用した。元470preimageと全write-setの照合、patch check/apply、actual514全hash・admission513件のexact照合はいずれも0。初回生成器の配列/辞書比較失敗はwrite前で保存し、同じソート済みdescriptor形式へ修正した。実配置の通常検証は別途実行中であり、候補361件の成功を流用しない。証跡`tmp/acceptance/relevant-git-actual-adoption-20261024/RESULT.md`。
- [/] 2026-10-24 継続: 予備Rust frame01/02を終端回収した。frame01はKDV4件成功・parity791件開始後にforeign観測unknownで自分だけ停止、frame02は26秒でKRR-positiveにより自分だけyieldし、両postflightは0。全Rust合格ではない。実ログでKUC依存0.4.3とCI取得0.4.2の不整合を特定し、公開0.4.4への2依存宣言・5refだけの候補と親レビューを完了した。normal source freeze回収後に採用し、root-wide lock更新と全再検証を行う。証跡`tmp/acceptance/current-rust-admission-20261024/FRAME-02-RESULT.md`、`tmp/acceptance/kuc-044-cutover-20261024/PARENT-REVIEW.md`。
- [/] 2026-10-24 継続: semantic atomic66候補の同一ValidationContext、検証済み入力Aの公開権威、自己整合したwitness負例とclosure外SDK root member回帰の3必須指摘を修復した。standalone fmt66・有限305検査のみ成功、実Rustは未実行。独立再レビューと実採用を経るまで完了にしない。SDK alias対応も、完全packageと必要target閉包だけ・既存collector上限/Windows維持の事前設計に沿って候補実装中。KUC101/108は読み取りlive確認でOPEN、別repo編集・コメント・KRR操作なし。

- [/] 2026-10-24: StageB v2の独立再レビューはP0なし/P1一/P2二。enriched manifest公開gate、precheckとcopy後bytesの結合、operational_contract_testsの既存I/O意図保持を同一atomic batchに必須化した。親PARENT-ADOPTION.mdを根拠にcandidate overlay実装を開始。設計補正をproduction修正・型/test合格へ昇格しない。証跡requirements-semantic-stage-b-design-review-v2-20261024/REVIEW.md、FIRST-ATOMIC-CODE-BATCH.md。
- [x] 2026-10-24: 直接依存35件の公開監査で安定版build metadata除外とindex行順の誤りを検出・補正。toml最新は1.1.8+spec-1.1.0。親別scriptが全35raw SHA/安定版集合/数値順最大と選択4件の公式raw/checksum/guard ASTを照合しexit0、回帰4件もexit0。これは公開情報の検査のみで依存更新・型/全gate・公開は未完。証跡direct-dependency-publication-audit-correction-20261024/PARENT-RESULT.md。KATANA_REPO未設定のjust --summaryも実0。
- [x] 2026-10-24: normal-platform修復のactual470/policy1564で全1545/18分割/1275subtestをfresh7634 exit0回収。親別Rubyが全selected/started/completed ID、全raw/exit/hash、現在470SHAを独立照合して0。初回71567は診断用親のsys.path漏れでbody前拒否、旧script保持して別attempt修復した。actualcritical30も0。これはmacOS通常unitだけの合格であり、親wrapper/LinuxWindows/Rust/正式AST/全入力/三OS/公開ではない。証跡normal-platform-actual-adoption-20261024/PARENT-RESULT.mdとparent-independent-all1545.json。
- [/] 2026-10-24: normal修復は独立High P0/P1ゼロ後にactual7postimageを取り込み、既存6path+新helper+admissionのexact470を固定。初回admission準備は親の分類書allowlist漏れでwrite前拒否、review済み同1pathだけ補正した。実critical30はsession38519で0、全1545のfresh分割71567を開始。policy3context hash以外のID/cases/OS保持、全通常/親wrapper/三OS/公開の合格はまだ未達。証跡normal-platform-actual-adoption-20261024/DECISION.mdとEXPECTED-SOURCE-470.json。
- [/] 2026-10-24: native full18候補の限定High R1-R3指摘0後、315file照合・mode事前補正を経てcatalog50195/materialize35048/比較68809/strict readback83455を全0回収。profile25104bytes SHAa523b611を別Rubyで全再構築し、liveD/元kernel8/strong witness閉鎖も独立照合0。image子3/pendingで全body0、T0/G1/native/fullcap=falseを維持。source469への採用・元105/全body/三OS/全エディター/公開とは別。証跡native-source-full18-fix-v2-20261024/PARENT-FULL18-RESULT.md。
- [/] 2026-10-24: B1はproduction retention/test双方で既存raw PINを共用する4source修正。親が元3全文逆構成一致/他19path不変/固定raw・gzipを照合し0、recursive standalone fmt0。正式型/test/Clippy/ASTを未回収なのでB1正式採用・semantic v5・要件完全性の完了へ昇格しない。requirements-semantic-b1-pin-sharing-20261024/handoff.md。
- [/] 2026-10-24: 審査済みresolver/controller/通常入口26fileをactualへ採用し、EOF/hash補正後source469/policy1564を固定。旧1372値保持、全1545 discovery実0。全通常一括は180秒で失敗、先行Bash errorも保持しretained-I/OでDarwin非対応Linux backendの125を特定した。OS契約と早期終了pipe回収を修復中。独立collectorのactual child166は実0、親別Rubyがexact166ID/425 OS義務組/53subtest全成功/469SHA前後一致を照合。parent wrapper/全通常/三OSの成功ではない。証跡dependency-resolver-actual-adoption-20261024/separate-child166-yyevbbqo、runs/owned-shell-retained-io-1792794675207408000。最新空き40602420KiBで容量床は回復したが実resolver/全gate/公開は未達。
- [x] 2026-10-24: 段階Bの準備として既存145行/全候補の選択をprivate row_selectionへ抽出し、既存SDK builderで実使用。認証/読込/最初の失敗順序と移動関数全文の同等性を照合した。独立High P0/P1ゼロ、唯一のP2 unwrap_errを同じErr完全一致へ修正し、親が旧test全文の再構成/残4SHA不変/recursive fmt0/diff0を回収。新回帰4件はsourceのみ。requirements-semantic-stage-b-row-sharing-20261024/PARENT-SOURCE-ACCEPTANCE.md。型/実test/正式AST/Clippy/v5接続/全要件完全性/公開は未達。
- [x] 2026-10-24: native v7の限定D1 pending-stop protocolを実回収した。catalog93873とmaterialize91679/全profile別Rubyは0、profile22305bytes SHA3f1f9c04、fresh literal guard後90544が0。実image子は3/pendingで回収し、別Rubyが全origin/receipt/raw/環境/物理identity/全false-zeroを照合して0。失敗・消費marker保持。証跡native-g1-d01-prepared-v7-20261024/PARENT-D1-RESULT.md。Full18/strong witness/105T0/D2-D4/G1/body/fullcap/三OS/公開は未完了。
- [/] 2026-10-24: StageA fix-v2の限定HighはP0/P1ゼロ、除外なしrecursive fmt実0。Rust compile/test/ASTは未回収。resolver候補v3は148 unit成功でも満了後stderrのP1が残りv4修正中、通常148件は候補のみ。native v6は空runtime memberの限定High/read-only2100件を回収したが、catalogはdir mode不適合でimage前失敗、親のmarker見落とし再呼出しも拒否された。両raw/marker保持、mode修復guard実0をcatalog成功へ昇格しない。v7準備とStageB接続設計を独立して進める。
- [/] 2026-10-24: 要件参照StageAの設計High P0/P1ゼロを採用し、Rust21file・emit/validateの2CLI・回帰test source10件を追加した。全145要件/全候補/元未解決を保持し、独立SDK再構築と固定baseline保持参照に結ぶ。既存v1/behavior gateは不変。typed未捕捉/empty ledger/4core非admissionはopen。focused codeHigh中、compile/fmt/AST/test未実行。requirements-semantic-source-implementation-20261024/handoff.md。
- [/] 2026-10-24: env-v4 compile-only39261は実0、対象4source/229path、materialize28236実0、親別Rubyは全profile22296bytesを照合し0。D1-only40477は親のbytes/JSON比較不具合でlauncher前exit1、失敗raw/消費markerを保存。新v5は2bytes callsiteだけ修復しHOST18/FD3を回収して限定High中。T0/full18/105/native/fullcap/三OS/公開は未完。
- [x] 2026-10-24: KUC依存契約の9 helper/testと加算policy/admissionを独立High指摘0後にactualへ採用。source453/policy1372、session82588で新98/旧governance35/SDK646/F422/collection11/全discovery/前後strict全0。CLI6件session62868全0、親独立Rubyは全raw/exit/exact ID/旧1274全値/current453/source17を照合し0。証跡release-kuc-contract-actual-adoption-20261024/PARENT-ADOPTION.md。正式native provenance・実producer・0.4.4 graph・hook切替・Rust/三OS/公開は未完了。
- [x] 2026-10-24: owner独立stageをHigh P0-P3ゼロ後にactualへ加算しsource444/policy1274を固定。session42897のSDK646+checker3=649 unique、関連22、collection11、前後strict/admission444は全0。親別Rubyも旧645+新1/旧451+195のexact ID、全raw/current444/source17を照合して0、lease解除。証跡tab-group-owned-stage-actual-20261024/PARENT-ADOPTION.md。Rust実一件・型/AST・MSRV・三OS・公開へ成功を流用しない。
- [x] 2026-10-24: owner回帰transitions.rsの200行超過を期待値3定数の私有子module抽出だけで225→187/43行へ修復。親Ruby実exit0は元225行をメモリ上で再構成して事前SHA73826c28と完全一致、全test/helper本文・initializer・exact test namespaceを独立照合した。証跡はtab-group-owner-file-length-fix-20261024/PARENT-ACCEPTANCE.md。standalone rustfmt passのみで型/実行/正式ASTの合格へ昇格しない。
- [x] 2026-10-24: C1/Git/guard v5/normal fixtureをactualへ差分統合し、新45/置換5/source443/policy1273を照合。High R1-P1/R2-R3-P2解消後のactual通常SDK645+checker3=648 unique、F4/inventory22、collection11、strict1273/明示admission443はsession21883全0。親Rubyも旧451+新194 exact union/raw/現在source443/source17を独立照合して0、lease解除。古い失敗と親のdocstring二行ID parser初回失敗は保持。候補成功を転用せず、MSRV/native/三OS/公開は別未完。
- [x] 2026-10-24: 配布runtime固定startup v4はsession34529実0。全module/6field両snapshotを可逆転送しstdout56130/stderr30038、実子0/reap/overflowなし、2100image/source/probe前後一致。親別Ruby同raw読戻し実0、builtin名153/site6全不在を実測。これは限定起動診断でありG1/T0/issuer/native全body/三OS/公開は未完のまま。
- [/] 2026-10-24: startup v3のAPFS所有identity修復49unit/2100node照合後、親が固定配布runtimeを起動した。session11272実exit1、stdout65536超過により直接子だけkill/reap(returncode=-9)、stderr22795、timeoutなし、image/source/probeの前後一致true。全module/fieldを保持した可逆intern形式のv4候補へ進み、上限増加やsnapshot削除で回避しない。旧2失敗runを保持する。 （履歴の指摘はv4実startup/session34529で修復済み。T0/全bodyは別未完。）
- [/] 2026-10-24: normal-entry v4独立HighはP1=1/P2=2で採用保留。既存attempt02の読取り専用借用と所有cleanup分離、guard同認証raw実行、部分mkdir巻戻しをv5候補で修復する。v4の648件成功は修復後sourceへ流用しない。actualはsource398/policy1079/通常451のまま。 （履歴の指摘はv5 actual採用/session21883・親独立照合で修復済み。実MSRV/全bodyは別未完。）
- [/] 2026-10-24: startup v2の認証raw/有限read修復を親が確認後、固定診断を一回実行した。session27128実exit1、子はspawn前のrun/prefix検査で停止。APFS run nlinkが証跡作成で2→10となる一方、dev/ino/type/mode、image/sourceは不変。安定したdirectory所有同一性と変動nlinkを分離するv3を修復中。G1/body/三OSの合格ではない。diagnostic-run-78eeecad3c4e48b0969fdcfd5defb13bを失敗履歴として保持する。 （履歴の指摘はv4実startup/session34529で修復済み。T0/全bodyは別未完。）
- [/] collector接続v2の独立Highで後段resumeのseal不在fallback P1、sealツール/readbackのSHA時点差P2を検出し採用を拒否した。v3候補では後段を一回のsealed files snapshotへ固定し、初回未封印bootstrapと区別して負例を追加する。旧624実行は履歴として保持し変更後sourceの合格へ流用しない。親の統合準備attempt01もC1差分3件しか見ずfullcandidateを欠くためsource401予測を拒否し、全source/test/controller差分へ修正中。 （履歴の指摘はv5 actual採用/session21883・親独立照合で修復済み。実MSRV/全bodyは別未完。）
- [/] collector接続C1はv2候補で認証済みrawだけを利用する修復とguard v5 exact10を結合し、624 unique（旧612保持+新12）/分類/明示admissionを回収した。独立Highを実施中でactual未採用。親actual1079/source398/Running18へは既存値を保持した188追加義務のexact unionで統合し、旧1061/397固定basisを後勝ち上書きしない。証跡はsdk-msrv-final-candidate-fix-v2-20261023/HANDOFF.md。 （履歴の指摘はv5 actual採用/session21883・親独立照合で修復済み。実MSRV/全bodyは別未完。）
- [ ] native R4 v6を次候補の限定basisとして採用した。production/proofはv5 High受理済みbyte同値、v6は元raw5 fixtureを戻して親が全146assert/27source/4+77+41 rawを独立照合。生成前D/T0/issuerとoracle費用のG6接続は別設計中で、actual全body/三OS/公開へ成功を流用しない。固定runtimeは公開archiveの1934entryをデータ照合しただけで、展開helper候補/独立審査/実展開/起動probeが残る。
- [ ] SDK unit移植性設計HighのP1四条件をPARENT-DECISIONS.mdへ固定し候補実装中。旧451のID/input/assert/subTest/義務とnativeMac producerを保持する。Windows実FS/ACL/link/reparseとLinux実測は未回収であり、候補着手の循環条件にはしないがactual採用前の必須条件として残す。
- [x] Running parser/new18のactual限定再検証を回収する。Highでコード差分P0-P3ゼロ、候補admission不足P1は親の明示関数実行で修復。actual通常451/関連22/collection11/strict1079/explicit admission398は監査runnerの排他的attempt-audited451-225653で全0、親が全raw ID/旧433+新18/source398/保護25/SDK7module identityの前後現在一致を独立再照合してlease解除した。初期wrapperのprotected漏れ/false exitを修復し弱いpassや監査失敗は別履歴。旧失敗raw一部欠落P2、Rust/native全体/三OS/公開は未解決のまま。guard v5は限定High P0-P3ゼロ、collector接続C1 P1同bytes束縛はv2候補修復中、R4v5は4/77/41成功後High中。
- [ ] KUC公開sparse indexとGitHub Releaseを再確認し、12:02:20Z公開の0.4.4（checksum00ebcd8a23074da123faa874027fd14c8c42ea21a844351ea7fd5fa44e2d3e6f、MSRV1.95）を検出した。PR106のRTL自然幅/折返しcopy修正で、101/108はOPENのまま。最新互換依存更新に含め、controller修復・接続後の新lockでgraph/source17/SDK実入力を再生成・再検証する。現在0.4.3の固定fixture成功を新版成功に流用せず、旧immutable fixture/attemptも書き換えない。`tmp/acceptance/release-live-state-20261023-resume/kuc-0.4.4.json`参照。
- [ ] KatanA CreateTabGroupの複数member経路に対応するowner-level回帰1件をactual transitions.rsへ追加した。既存実FS/ExpectedRegistryでcreate→先頭foreground→残pending→poll→明示foregroundと元host/epochを検査する。最新just fmt-check(3888)/git diff-checkは0、Rust/正式AST実行は未回収であり合格へ数えない。`tmp/acceptance/tab-group-final-parity-gap-20261023/PARENT-INTEGRATION.md`へSHAと初回format失敗・修復を記録した。Running v3は根拠不足のattempt3成功主張を撤回後、attempt4/retry5で通常393/関連22/collection11/strict1021-source396を実raw付き回収し、親がraw/runner/前後manifest hashを再照合、独立High審査中。actual SDK433/1061/397への採用は別工程。
- [ ] 再開時にRunning v3 attempt3の要約JSONとraw実行logの対応が未確認だったため、393/22/11/1021を合格証拠として採用しない。担当へraw/exit/runner SHA/前後source一致を要求し、未実行を推測で埋めていた場合は撤回したうえで排他的attempt4を実行する。旧attempt1/2の失敗も残す。guard v4のhelper import全体への外側自己budgetと、native v4のsummary全費用/最終usage会計を別workerに移譲し、既存cap/assert/全試験を維持して修復中。Git v3のcollector→完全pure verifier→seal→raw auditの循環解消も別候補に先行実装し、guard v4審査前にactualへ適用しない。KUC101/108はread-only再確認でOPEN、KRR操作なし、stash0/worktree1/release branch ahead3-behind0を維持する。
- [/] producer58通常v2も独立High新規P0-P3ゼロ、最新1003/395を保持したunion候補を親が限定採用しactual1061/source397（reviewed396）へ統合。排他的attempt-actual433-213442は通常SDK433/exact58subset/F4-inventory分類22/strict1061-1061-397を全0回収、親がexact433ID/source397全SHA before-after-current/25保護path一致を独立再照合してlease解除。元58AST166assert/version10input/54P4Xは維持し、nativeexplicit10/未観測OS/実MSRVは未達。Gitproof v3はHigh新規P0-P3ゼロで接続待ち、guard v3残P1読込み予算・nativebudget v3残P2summary予約/最終usage会計を修復する。生成helper事前設計のG1-G6も具体化中で、診断成功を実actualbody/三OS/公開へ昇格しない。
- [/] 通常150配置v3は独立High P0-P3ゼロ後actual10source/doc/policy/admissionへ統合し、旧853値保持+150=1003/source395（reviewed394）を親の実strictで回収。attempt-001の通常SDK375（旧225+150）/F4-inventory分類22は全0、親がexact375ID/source395全SHA before-after-current/25保護path一致を別照合してlease解除。runner不備の先行失敗rawは同名上書きで復元不能だったため要約だけを履歴へ残し、保存済みと偽らない。今後の全検証は開始時に排他的attempt directoryを作りraw/reportを上書きしない。producer58も最新1003/395へのunion候補1061/397で433+58+22/strict全0、actual統合は別途。実MSRV/guard/native全body/三OS/公開は未達。
- [ ] 通常test配置のhandoffでは分類proposalだけを提出して完了扱いしない。候補rootの既存分類docへ結合し、未変更の`test_current_repository_policy_covers_every_static_body`を実行して全domain/分類OS一致を必ず回収する。headingは`### scripts/testing/path.py::Class`、rowはbacktick無しの既存grammarだけを使う。policy検証成功を分類doc成功に読み替えず、doc/policy更新後のadmission SHAと最終証跡SHAも照合する。150配置v2とproducer58配置で同種の分類grammar漏れを検出したため、修復と回帰を必須化する。親の旧local17 ID指示はraw full724/selected467のlocal11とsource manifest17の混同だったため、v3親判断へ明示訂正し全実local11の双方向identityとsource17全bytes保持を別条件として検証する。架空ID追加や原fixture変更は禁止。
- [/] PGID初期化の1行は独立High新規P0-P3ゼロ後actualへ採用し、admission385の同1path hashのみ更新。actual7module preload/origin/cacheを固定した58件/通常SDK225/F4-inventory22/strict853-853-385は全0、親が保護421SHAのbefore/after/現在一致を再照合してfreeze leaseを解除。58通常配置は別候補へ移譲。quoted parser候補は旧150+既存225+新6=381全0でHigh中、150通常配置候補も2rootで150/strict1003を回収してHigh中。native候補のHigh R1-R5（ownership/source-code対応/assert helper/合算予算/typedparams）は採用し新v2で修復する。原122ID/102obligationと17site未証明は維持、実compile/全gate/三OS/公開は未達。
- [/] producerのPGID取得前例外は最小修正候補58件0、actual source不変のまま独立Highへ移譲。adapter独立Highは候補P1三/P2一で採用不可と判定し、resource bootstrap/source失敗でも独立認証した自身のtimeoutだけを停止できる経路、正常anchor/ackを含む全group回収、Cargo生成markerとtracked Git sourceの分離、現frame内object限定を事前設計して別候補へ修復を移譲した。旧attemptは不変/再利用なし。native A/B候補は36closure/27clone、新25と旧41が全0、保護402SHA不変だが17site効果/constructor/B provenanceは未充足でHigh審査中。候補成功をactual/三OS/公開証拠へ昇格しない。
- [/] producer v3は旧P2二件を修復し独立High新規P0-P3ゼロ後actual三libraryを採用、既存hash変化0/3追加だけadmission385へ明示結合。actual7module origin/cacheを固定した候補57件0、通常SDK225件0、strict853/853/385とF4/inventory22件0、保護469SHA前後一致を回収し編集lease解除。通常57test配置/wholeownedgroup回収/実1.95compileは別未達。公式Cargo1.95 Displayと保存metadataからquoted LF57/backtick27 descriptionの正規形式を現regexが拒否する問題を診断し、raw不変/quote-aware parserの限定候補を修復中。native A/B境界はHigh P1 package再export5/P2初期Falseを最初に補正する条件でloader/105zero-subtest/effect gateの有限実装を開始した。全122/102obligationと三OS義務は削らない。
- [/] SDK verifier v2は独立High P0-P3ゼロ後、actual4moduleをreviewed SHA一致で採用。既存hash変化0/4追加だけadmission382へ再結合した。actual4 preload/origin/cache identityを保持して候補入口150実0、actual通常SDK225/59.409秒0、strict853/853/382とF4/inventory全22件3.342秒0、保護330SHA前後一致を回収。source-freeze leaseは全postflight回収後解除。150通常discovery移植は候補であり、既存225と混同しない。producer v2はP0/P1ゼロだが実exit例外記録と走査error黙殺のP2二件を両方採用し別v3で修復、元ownedgroup全経路回収をguard adapter側で具体化する。実Rust/unknown11/三OS/公開は未達。
- [/] native callback actual8source/41unitを通常配置で実0回収し、分類docの既存grammar不一致もdocだけ修復してrun-2を完走。strict853/853/378、分類/F4必須discovery/collectionの計5回帰は全0、source378集合と全SHA前後一致、旧812値と追加41ID完全一致。run-1失敗は保持。候補からactualへの配置検証は完了したが、既存81body/14subTest・新41全obligationの実observer接続と三OSは未完。SDK verifier修復候補は旧90+60+225=375件0を回収し、独立High中。producer/schema/guard adapterの接続と通常SDK test移植を別範囲で継続する。
- [/] native callbackのWindows改行P1をUTF8 rawbytes固定へ修復し、独立HighコードP0/P1ゼロ後にactual8sourceを統合した。8final SHA一致、旧812policy値全保持+41=853、source集合は8追加/削除0、既存hash変更は分類doc/policyの2件だけでadmission378へ明示採用。旧proposal SHAのP2を流用せずactual41/strictinventory/通常discoveryの新検証を回収中。actual81/残3bodyへの接続は別の設計P1三件を補完する。SDK source/archiveは有限75/75完全一致でchecksumjsonは全75不在を実証、vendor形式必須の誤拒否をproducer/verifier協調修復中。adapter設計の独立Highは残P0/P1なし、固定入口/実guard接続を候補実装する。
- [/] native callbackの通常配置候補8pathを回収。旧35+追加5=40件を異なる配置rootで成功し、183assertと旧812policy値を保持する852案を得たがactual未統合。独立Highで配置/有限case/所有権を確認中。SDK verifierはlateconsumer追補でlog90件0だがhandoff旧74と不一致のため、別の親再検証でsource/patch/SHAを回収し直す。producer26件0/保護148不変は候補証拠であり実compileではない。固定acceptance/guard接続をPARENT-ADAPTER-DESIGN.mdで事前設計する。09:08:29ZのKUC#101/#108はOPEN、公開最新版0.4.3不変。独立作業は継続する。
- [/] SDK attempt-01はprepare実0/launch実2。initial計測自体は成功したがfree12,498,844KiBで12GiB床へ84,068KiB不足、Rust/metadata未開始。source snapshot/compare/frame compare/lock全0、outputseal未生成によるoutput compare1を保持し成功扱いしない。旧frame/当attemptを再利用せず、KRR/共有cacheへ触れず、MSRV加算的証明の事前設計とnative候補P1修復を継続する。証跡: `tmp/acceptance/sdk-dual-graph-fresh-controller-20261023-attempt-01/RESULT.md`。
- [/] SDK公開backendの不一致をstack-v3固定選択で修復。独立High P0/P1なし、手順P2も修復し8path統合/全46SHA一致、旧contract/lock/source17不変。actual SDK225件55.743秒0、binding/secret20件0、marker/seal13件0、分類/通常discovery3件3.111秒0、inventory/policy812・admission370実0。新attempt rootとcontroller8、実input5件だけを排他作成し、正式metadataを準備する。未知MSRV11は未達のまま。native callback候補17件は独立High P1二件で採用保留、inner sourceとinstance cleanupの有限束縛を別v2で修復中。commitは必ず-m指定。全体/三OS/公開のDoDは維持。
- [/] ユーザー是正: commitメッセージは必ず`git commit -m`で指定し、対話エディター起動による停止を作らない。既存commit skillの同規定を実操作にも適用する。
  アンチパターンは`git commit`単独や`-m`省略でeditor待ちにすること。正しくは関心分離と
  検証後に`rtk proxy git commit -m "type: 日本語の要約"`で非対話実行する。
  検索語: `commit -m`, `noninteractive commit`, `editor blocking`。
- [/] 実dual metadataはfull724/target467の生成0、監査1、source/output/lock等postflight全0で回収した。正常なlibrary target名9辺の誤拒否を共通helperへ修復、独立High P2二件もkind形状と正規名の厳密照合で修復し、旧185+追加17=SDK202件/53.037秒/実0。inventory/policy789、収集admission365、分類書単体も実0。旧frameは不変に保持し、読取診断はbackendのactual0.6.8/contract0.6.2不一致へ進んだ。公開根拠による新固定backend契約と別fresh frameの接続を継続する。v94/v95は自身のみyield4でparity runtime未完、部分合格を公開へ昇格しない。独立調査でtab group domainの新たな不足は確認できなかったがUI合格ではなく、07:42Z再確認のKUC#101/#108はOPEN。
- [/] v93でlinter190件・標準AST2件・workspace AST1件を実0回収した。v94/v95は未知foreign Rust観測で自身のみyield4、postflight全0。KRRや他作業へ操作・停止依頼をしていない。private parity testのdebug情報0は検証範囲や監視を変えず試行したが、runtime未完を合格にしない。SDK v5は本体15source+4固定資産へ統合、候補221=SDK174/controller47と本体174/54.373秒0を区別し、旧56条件維持+118追加でinventory/policy761実0。未知環境値の診断保存を検出し、値を読まずmarkerだけで拒否する限定修復を進める。実全target fetchはlocked/15秒上限/nice19で0、lock前後236f4859一致。既存diagnostic-probe-test41件/11.811秒0も回収。実metadata/MSRV/全OS/公開は未完。
- [/] v87のhost728件は675pass/53fail。51件は既存2capture helperが独立発行tokenへ同一性を要求した不整合であり、元pending完全保持とtarget/alignment一致・token相違へ修復した。root2件のKUC長文panicは残す。test-only境界v3をactual22pathへ統合し、整形後253/209行の2fileを同一moduleのinclude分割で修復、テストの完全名と本文を保持した。v90はlinter compile中にforeign所属不明で自身のみyield4、postflight全0。native observer9pathをactual統合、repo外へ向く候補scratchはrepo内へ限定しactual81/0を回収、inventory/policy643とadmission349も実0。既存129回帰の分類書欠落1件は205IDを既存P/LMW義務のまま追記して単体実0、組合せ再検証中。全体body/三OS/公開は未達。
- [/] v80-v82でhost strict・token3件とApp strictの実0を回収した。実root2件はKUC0.4.3のtexture上限panicで未合格。公開KUC APIだけの240行再現ではmax_texture_side4096が通過し2048が196×4095で失敗したため、KUC #108へ依頼した。本文短縮やbackend上限の偽装では回避しない。v85/v86は容量計測失敗で自身だけ停止、source/lock照合0だがfinal sample1のため全体合格にしない。v86 App途中ログも完走扱いにしない。次はタブグループ・文書ownerの実検証を先頭に配置し、未回収の全体gateも保持して続行する。
- [/] v74/v75 host strict101を実回収しpostflight全0。重複import/未使用Rc/atomic deprecatedを修復し、checked-CASと実4thread一意性回帰を追加。次のtest専用wrapper dead-code/tuple複雑度/nested ifも呼出根拠に基づき限定修復しfmt0。現strict/実rootは未合格。SDK実metadata v3は生成0/postflight全0だが監査1、正規Git/path ID誤拒否を修復しSDK56/9.317秒/実0、inventory/policy562/admission341実0。full lock724とtarget graph467の不整合は全graphとtarget graphの両証明へ事前設計し別候補実装中。native reporterもreview済みrevision2から実fixture限定実装中。無条件全Python試行は自身だけTERM/143で未完了履歴とし、全体合格へ転用しない。
- [/] v73正式AST実101/postflight全0を回収。標準のcomment/magic42/helperfreefn/native process呼出へ限定修復しfmt0。host実入力テストとproduction UI禁止の適用境界は、商用禁止を維持する厳密cfg(test)/限定driver/manifest検査の候補修復中。F4はHigh P2/P3を修復しactual5path統合、envなしSDK52/必須回帰2実0、504旧entry保持+54追加でinventory/policy558一致、admission340source実0。native182実IDもmanifest完全一致。F3はengine freeze keyがrepo-relativeでない実不整合を修復し14pureunit実0、実metadata未取得。Rust全体・三OS・公開は未完。
- [/] SDK BatchA25pathをactualへ統合し正規online解決実0、lock724→724でhash/object2recordだけ更新。host dev辺後のsource17を固定contractへ再結合した。native Rust14+R1と最終protocol40pathを一体で統合し、actual purePython182/skip0/実0、全fmtcheck/diffcheck0。SDK unitは通常起動52error（scratch env必須）を検出、限定envで52passを回収したがF4で通常discovery導線自体を修復する。v72はinitial容量計測期限でRust未開始2/post source-lock0。部分検証を公開DoDの完了にしない。証跡: `tmp/acceptance/sdk-batch-a-adoption-20261023/PARENT-INTEGRATION.md`。
- [/] host gutter/search v3、実KUC RawInput/root/ackの回帰、正常App clickを48pathへ統合した。適用直後47pathのSHA一致と旧専用helper削除1件を確認。その後test子module path3箇所と明示panicをResult返却へ限定修復し全fmt/fmtcheck/diffcheck実0。Cargo.lockは724件を維持しhostへのegui dev辺1件だけ追加。診断parserはhost484/app114で対象所見0・入力不変だが正式AST/型/動作合格ではない。v70/v71はinitial計測期限でRust未開始2、source/lock照合0。fresh v72で正式AST/strict/root/fullhost/全appへ進み、KRRへの操作・計測予算緩和は行わない。証跡: `tmp/acceptance/gutter-joint-integration-20261023/integration.md`。
- [ ] native D07のRust14+R1とprotocol v4fix182pureunit、SDK BatchA25path/7archive/52unit、F3 BatchA固定controller13unitを候補から正式統合する。F4の必須policy/admission/discovery配線は分離snapshot入力で実装中。候補unit合格をactual実行/CI/三OS/公開へ転用せず、SDK BatchBは別移行として評価する。
- [/] v69はAST中に実KRR-positiveのcwdを検出し自身のみyield4、postflight全0。AST/strict再合格に含めない。実KUC rootのrenderer/RawInput/ack回帰は、host-packageへegui dev-dependencyを足す正当なtest-only接続を候補化中。依存がないという旧限定作業の制約をAPI不在と同一視せず、汎用UI部品・商用観測用getter・偽eventを追加しない。KRR検査待ちでもv3修復・SDK/receipt review修正を継続する。
- [/] v68で正式AST標準2/workspace1実合格、storybook全target/features strictは旧source2警告で101/postflight全0。lazy Optionと型複雑度だけを意味不変に修復しfmtcheck0、再検証待ち。gutter候補High P2二件を採用し、固定line_numbers.rsのclick毎scroll_to_line=Some(p)へ照合、恒久same-row dedupeは誤りとしてv3で除去する。単なるpending再投影のtoken保持と、新clickで新token発行を区別し、実消費のないAbandoned markerも除去する。actualへは未統合。
- [/] v67 prepare0/AST101/postflight全0を回収。wrapped回帰206行を観測出力childへ責務分離し、元3cases/全assert/基準を保持、fmt/diff0。正式AST再合格/型/実行は未取得。gutter host候補v2は38path/既存14preimage保持、binding遅延応答回収と0件replace metadata修復が揃い独立High中。未読の永続履歴やwildcardは候補段階で除去し、実click/renderer成功へ昇格しない。
- [/] 実File Delivery ITのtest-only9pathを独立High P0/P1ゼロ後、base10/after15のSHA・byte照合を行いactual統合した。P2のtrait object pointer比較をtyped io::Errorへ修復。既存数は親の「6+2」が誤りで、原AppBoundary4+cleanup2=6 IDを全保持、架空2件を加えない。fmtcheck/diffcheck実0、型/AST/実ITは未取得。D07 protocol v4はHigh P1一/P2五を全採用し別候補へ修復中、旧schema/範囲/3OS義務は維持する。
- [/] v66は既知KUC処理の直後に別rustcのcwd/livenessを証明できずpreflight2、Rustとfreeze処理の開始前に終了。自身/他作業へのkill・予算緩和はしていない。gutter v2はbinding再入と遅延応答回収をcandidateへ実装し、0件replace capabilityを追補中。実File Delivery IT9pathは独立High中。SDK patch候補のHighでP1四/P2四を検出し全採用、metadata-lock結合/resolvedfeature/MSRV/重複入力/必須CI・freeze配線を修復するまでactualのSDK exact旧版を保持する。候補/部分検査を全体合格へ昇格しない。
- [/] wrapped gutterの外部consumer回帰3件を既存noWrap3件を保持してactualへ追加。公開KUC実raster/選択geometryでwrap成立を確かめ、source改行単位のgutter rows/labelsを期待する。親がgeneric alias不整合・過大なfixture・検査前PASS印字を修復しfmt/fmtcheck/diff0。2026-11-10の正式Rust検査では3件中2件合格、2段落ケースは公開KUC 0.6.1の選択矩形が本文viewport右端を6px超えて不合格。[KUC #141](https://github.com/HiroyukiFuruno/katana-ui-core/issues/141) に再現と合格条件を記録した。検査を緩めず、修正版の公開後に再検証する。host scroll候補はbinding再入/stale応答回収と既存token assertの意味整合をv2で実装継続、未完成candidateを統合しない。
- [/] v65は依存更新後の正式AST実0を回収したが、strictの完了前にdu計測1秒期限で自身yield4/stage143。source/lock/own Rust/groupのpostflight0、final resource sampleだけ124由来の1で全post合格ではない。R1のテクスチャDropによる元error隠蔽はnative候補1file修復を採用し、actual AppBoundaryの同種2fileも直して実Context/load_textureの回帰2unitを追加、fmt0。正式type/unit等は未取得、KRRや他作業へ停止・資源要求はしていない。
- [/] v61は標準ASTpass/workspaceASTのevent Vec構築拒否を本文変換なしのRawInput初期値へ修復。v62 AST0後の型2原因は既存public module型pathとKey event APIに限定修復しfmt0。v63は計測1秒期限で自身yield4/post全0、v64 unknown preflightでRust未開始2。KRRのRust実行も観測し、止めず自身の重検証だけ待機する。新source/lockのstrict/MSRV/全体合格は未取得。
- [/] registry583 crate名/lock724件を監査後、Rust1.95互換の正規offline/online更新を各実0。最終724→724でKUCと推移計23件の版差分、共通record差分0。gix9patch/ICU2.4/Tokio1.54.1等を取り込み、途中のproc-macro-crate低下はonlineで元2.0.2へ復帰、そのexact旧toml制約を保持。SDK exact hash/object/odbの新版移行も別設計で評価する。最新版を調査しただけで保持・公開完了としない。
- [/] D07のRust14pathはafter限定fmt0/Fn最大29/File174、旧D2 IDs/cfg保持で候補完成し独立High中。ordinary/隔離二件AND/receipt v4/CI候補が揃うまでactualへ先行統合しない。gutterの公開root往復は利用可能と判明し、host-only scroll/ack/reject/idempotency候補を設計後実装中。source-rowと折返しの完全等価は未実証、KUC UIや行geometryをKLE側へ複製しない。
- [/] D11局所実poison P11-A/Bの7path候補を独立High P0-P2ゼロ後、全before/after/patchSHAを照合してactualへ統合。fmt/fmtcheck/diffcheck実0、診断108parse/0findings（公式AST代用でない）。workerの旧共通103hash全一致という誤報は、既存module登録2件+新規5件の予定変更と親が訂正した。実unit/abort拒否/strict等は未取得。運用35+診断41の既存Python gateはnice19/正規Python3.14.3で実76pass、対象24source前後不変。公開完了ではない。
- [/] KUC pin/lockを公開0.4.3へ正規offline依存解決し実exit0。v60保存lockとの構造比較は724→724、KUC一件以外の共通record差分0、unicode-bidi辺追加、公開archive checksum一致、diff-check0。Rust compileを伴わない解決結果であり、12GiB床未達の正式gateは未開始。0.4.2の結果を新版の成功/失敗へ転用せず、他依存auditと現source検証を継続する。証跡: `tmp/acceptance/kuc-0.4.3-adoption-20261023/resolution-result.md`。
- [/] 公開sparse indexとGitHub Releaseを再確認しKUC 0.4.3（非yanked、公開2026-10-23）を検出した。PR90の主修正はraster/bidi/copy、Issue88/101はOPEN。現在のpin/lock 0.4.2を最新としない。公開版のAPI・他依存を確認して安全な更新と全再検証へ進む。KRRや他repoのcacheは触らず、空き12GiB床未達の間も独立host parity/隔離native候補を進める。
- [/] D07原文は「既存D2同lease/one-shot保持 AND app結合反復/実本文・選択・実clipboard/quotaなし」である。候補設計の追加制約「appでliteral同一token/同一frame再送」自体を人間の要求とする解釈は却下し、正規app同期を維持する。D11の局所実Mutex poison unitは明示protocol stimulusとして設計採用し、商用panicやlint迂回、native crash ITへの昇格はしない。両実装候補と正式検証は未完。
- [/] appconsumer production20+P2overlay3とtest30をactualへ統合し、適用前後50pathのSHA/既存26 IDs保持を照合。alias childmod8path修復後fmt0。v60はASTのcomment2/pubhelper1/longfn5/unwrap_or_default1で実101、postflight全0。8filesの機械的修復はfmt/diff0、missing boundaryを別fallbackにせずtotal TerminalBoundaryの正規empty-idle表現へ変える設計を独立High P0-P2ゼロ後actual4fileへ適用、既存13unit不変/追加2unitを統合した。正式AST/型/strict/実app全件の再合格は未取得。
- [/] AppBoundary修復10path（new9+mod登録）をactualへ統合し全before/afterSHAを照合、fmt0。D04/D17の実app gutter Fault経路、D06/D12の実Save拒否→復旧→診断latest保持/strict status AX、独立したText経路の4定義を含む。gutter Faultは現未処理効果の暫定診断でありgutter完全互換の陽性ではない。非interactive status AX不足のsource示唆も実再現前は断定せず、期待を下げない。KUC#88のText回帰も別途未達に保持。D07隔離native app CopyはAverroesが既存CI/receiptを守る事前設計中、D11PoisonはMenciusが禁止事項と正当なunit fixtureの適合性を検討中。両者もsource-onlyで未検証。
- [/] owned private Cargo targetのcleanはCACHEDIR.TAG不在で安全拒否101、削除せず維持。独立High監査も全配下/専有/初期作成経路を証明できずmarker修復不可と結論し、迂回しない。KRR/他repo/shared cache/guardへの変更無し。free12GiB床を下回る間も実装/構造診断を継続し、正式Rust gateの代替実行や成功扱いはしない。

- [/] appconsumer production-only20pathの固定候補を回収し、親がactual before/新規不存在とafter各SHA全20一致・実0を照合。after集合f8c8be9b691a499a4ba23b1e1ef989aea98968b5d423968f6eb694ecd8348661。actualへの適用はまだ行わず、Ampereの独立High code reviewとMenciusのtest-only追随patchを並行中。constructor初IO前所有/単一state/元error保持/同境界全sampleの終端所有/window一回fatalを点検する。親はInternalFailureのknown分類を要検討として原型根拠付きでreviewへ渡した。人間承認や修正完了と誤認しない。
- [/] v56 MSRV専用検査は初期freeが12GiB未満でRust未開始exit2、exit-freeze snapshot/compare/lock各0。v57はownership preflight unknownでRust未開始exit2（freezeも未開始）。後刻freeは14GiB台へ戻り削除不要で、KRR/他repo/own cacheいずれも削除していない。MSRV未検証を維持し、検査待ちでもapp実装/reviewを継続する。

- [/] v55はhost strict0/690+38+docs2=730実pass、adapter strict0。更新したbaseline checkerの9unit35assert実0後、v55でも旧532 binary-qualified ID欠落0/原baselineSHA不変を回収。adapter実行のcompile途中でunknown pid12195 cwd-exit1/liveness未証明により自身だけyield4、postflight全0。known-non-KRRの先行pidは同一所属と推測せず、全体合格にはしない。MSRV stageは未到達、app一体候補は実装中。

- [/] v54はcore strict0/core138+通常docs9+compile-fail docs43、parity strict0/parity全773+追加38、gate実0/postflight全0を回収。source_roots_ filterのv53実16にはgroup_contract_tests2が含まれなかったので、前記の「group8pathを含む」はv54の該当2 ID実passで初めて成立したと訂正する。固定SDK実読取・parse/8欠落拒否は実検証済み、119seedがcanonical source全体の完成という意味ではない。source/root/mediaの完全結合、全workspace/MSRV/coverage、appconsumer、三OS実入力、レビュー/公開は別未完のまま。

- [/] v52 AST0/window14/Fence4実pass、fmt1後はformatterのみで11fileを修復しfmtcheck/diff0を回収。v53 fmt0/AST0/source_roots_実16pass（group8pathの固定SDK実読取/syn parseと各欠落拒否を含む）。最終IME陽性1件はFault(Host(MissingFinalSelection))をtyped logから実回収して101/postflight全0。KUC#88の最終選択通知欠落と一致し、独自caret補正せず未達に残す。同じ失敗の再実行はせず独立core/parity検証とapp consumer一体候補へ進む。source rootsの合格をcanonical全leaf/三OS/media完成へ昇格しない。
- [/] appconsumer設計v3は独立HighでR1-R5解消、P0/P1ゼロ。P2V3-R6はv3-parent-adoption.mdへ実Fault同show/輸入Applied・Rejected/全variant unitの到達性区分を固定して採用、元causeとack済全sample所有のDoDは維持。9appfile+private子moduleの一体実装候補をMenciusへ移譲。host producer quota/adapter順序変更/Mock IT/商用失敗注入は不採用。

- [/] v50はAST0/起動復旧14件pass（旧8+追加6）/postflight0。診断directory未作成の親runner設定ミスでIME7が初期化失敗し、その結果を入力動作へ転用しない。fresh v51でdirectoryを作成しAST0、公開AX Focusによる本文focusとTextInput/Change通知まで実到達したが7件ともKucOpaqueHostEffectErrorで実101、postflight全0。最初のTextInput/Changeに最終SelectionChangedがない実記録を取得。KUC#88/#101はOPENを再確認。host型付きoutcomeを失敗文に付記するだけの診断修復を追加し、selection推測・assert削減は行わない。全体・公開は未完。

- [/] v46のwindow14/app起動8/Fence4は実pass、パス修正後の追加18と旧8を回収。parity途中でunknown rustcのcwd/liveness未証明によりyield4/postflight全0。独立read-only監査で別repo cargoと同groupだが親子/所属は確定不能、guardは維持する。v47は診断RawInput.modifiersのAPI誤りでcompile101/post0、実Eventの記録を残して架空global項目のみ削除。v48 AST0/実IME7fail/post0、各13frame/全pass1、AXはWindow/Unknown/Buttonで本文focusなし、text通知全0。Tab同診断を繰返さず、公開AX対象へ正式Focus入力を送る準備候補を作成中。nativeIME合格やKUC不具合の断定ではない。
- [/] seed再起動F4は最終v3再Highで旧P2二件解消・新規P0-P2ゼロ、旧3SHA照合後actual5pathへ統合。候補の明示panic2箇所は親が同条件TestResult::Err/?へ限定修復し、strictを下げない。実IO拒否→同FS原因解消→二回目復旧→三回目no-clobber、厳密型2枝を維持。旧18＋追加6/AST/strictは再検証待ち。app消費v2の独立設計reviewはP1三/P2二を検出し、初期backlog/typed元error/配送成功sample寿命/単一遷移責任へ設計v3を修復中、actual未実装。
- [/] 通知修復後v44のAST/host strict/fullhost690＋38＋docs2=730、app起動8、Fence4は実pass。旧532 ID包含も欠落0。parity実行中にunknownプロセス所属確認不能で自身だけyield4、postflight全0、parity/全体は未合格。v45はAST後にwindow失敗1件を実再現し、同じUiへの二度描画でcanvas寸法0と判明、postflight全0。productionを変えず実request_discard再passへdriverを修復し、既存poll/pending/pop全assertと実callback>=2を検証する。
- [/] app診断consumer設計v1の公開host producerへの32操作sticky quotaは、同lease別frameの正常操作を許可するD2契約に違反するため親が不採用。appの同期消費と配送済み診断tail制限に限定するv2を修正中。公開log/scope/errorへのquota追加、未知failure隠蔽、偽読みは採用しない。seed再起動候補はHigh P2二件（実IO後reentry不足/型期待OS枝不足）を修復中でactual未統合。
- [/] v41で現host strict/679unit＋consumer38＋compile_fail2の719件が実pass。原532 binary-qualified IDを原baselineSHA不変・欠落0で照合した。初回checkerは新doc名のspaceを読めずraw count mismatchで拒否したため、doctest専用grammarだけ補い、欠落/重複/ignored/count/実stage/postflight陰性を含む7unit27assert実0後に照合成功。IME7は6実Tab後も準備Focus通知を見ず全fail、本文やassertは弱めず公開AX focusと実通知の診断候補を作成中。
- [/] v42はAST実0、window13pass1fail/postflight全0。post-projection操作の失敗を隠したhelperへ実lifecycle errorの表示だけを追加し、条件は不変。v43は検査中のKRR開始で自身だけyield4/postflight全0、AST以降を成功に数えない。app残り/全parityの回収を継続する。
- [/] 通知欠落の6path候補は独立High P0/P1/P2ゼロ、親が旧2SHA・新4path・全6afterSHAを照合してactualへ統合した。stale/readonly/oldrevisionでnotice不変、IO前借用、既存clears_errorだけで成功解除、typed拒否を保存し既存KUC statusへ投影する。追加11回帰は未実行。旧D2F3 ID/assert/standaloneは保持。app未消費FIFOとseed再起動修復は別責務で設計/候補review中。
- [/] v40はAST実0後、統合strict Clippyの6原因で実101、postflight/source/lock/own-group全0。native test helperをcfg(test)のassociated fixtureへ移し親がprivate import別名を正規型へ訂正、slice cloneを修復。app未消費reports/effectsは偽読みやallowで隠さず独立High review中。workspace scopeが既存KUC status通知を更新しない欠落を確認し、IO前借用とstale通知無変更の限定設計を固定して候補実装中。
- [/] 現sourceのgovernance35件は実exit0/前後hash一致。isolated-runner-testは既定Python3.9で268件/失敗、正規Python3.14.3のfresh retryは419件/16fail2error/skip0/実1。version起因は解消したがDarwin所有backendの15fail2errorとinventory文書40 ID欠落の1failを残す。文書だけ閉じた40行へ同期後inventory全20件が実0。Linux/Windowsの実所有権やMac全体を未検証成功にしない。全体再検証・platform実行導線は未完。
- [/] v36の標準AST診断を同文WHY blockとfixture可視性で限定修復。v37はAST実pass後、scope_tests/replacement.rsの型複雑度で停止したため私有DiskSnapshot aliasへ修復した。v38はunknown processの所属確認不能で自身だけyield4、postflight全0。v39はKRR buildを開始前に検出しexit2、Rust未開始。いずれもcurrent全gate合格ではない。KRRへの停止・資源要求は行わず、独立したapp接続reviewと固定原典branch対testの監査を進める。終了hook台帳への更新はguard-out-of-cwdに拒否されたため未更新であり、別手段で迂回しない。
- [/] v17/v18でworkspace独自ASTは実pass。標準ASTのFNV literal parse panicを同値定数へ修復し、顕在化したcomment4/magic105へ対処した。全109修復という前記載はv24再検証でmagic3箇所残存を検出したため訂正する。Luna未対応5filesの補完後も現source検査成功を未取得のまま扱う。v24では残magic3と新旧file/fn境界違反へ限定修復し、元数値・8test ID/35assert/19case順と11projection method bodyを保持、global fmt-check43172 actual0を回収した。正式再検証の合格前に全ゲート完了へ昇格しない。
- [/] I6 D1の単一owner基盤に加え、High指摘F1-F4のv2修復と、非空ancestor期待値のP1修復v3をactualへ統合した。v2/v3の20test定義・19literal case（旧15test/113 assertionを含む）を保持し、bundle17pathのbyte一致、snapshotへのD2全体revision追加、fmt/checkとdiff-check actual0を照合した。独立High統合reviewでF1-F4/P1V2-1の静的解消・追加指摘なしを回収した。D2 provider/effect guardのcore7new/5existingもactual統合済み。ただし現sourceのRust/AST動作成功は未取得。D2実rootの安全化、D3 window、全実OSとUI port/mediaは未達のまま。
- [/] グループ作成を実際の保存、先頭文書のforeground表示、残り文書のFIFO遅延読込へ接続した。既存ID生成のUTC microsecondsと衝突挙動を保持し、inline renameはKUCへの未配送として明示する。作成15テスト定義を追加したが、current sourceの全体合格は未取得。
- [/] ASTの実失敗90件（v13 actual101）に対し、helper公開範囲47件、crate内fixture6関数、検索入力helper35参照、長大関数2箇所を修正した。全体fmt/fmt-check actual0。AST再実行の成功までは13.2の過去合格をcurrent合格として流用しない。
- [ ] I6は`tmp/acceptance/workspace-active-projection-design-20261022/implementation-plan.md`に固定したD1 owner→D2 projection/effect guard→D3同一root/window→D4全検証→D5全leaf/media結合の順に進める。raw91を致命エラーや自動補正にせず、同lease別frameを拒否するquotaを追加しない。
- [ ] current sourceのAST、host strict Clippy、host全件と旧532 test ID包含、parity strict/fullを回収する。v21は途中KRR検出で自身だけyieldしactual4、v22はprepare actual0後のinitial計測actual124でlaunch actual2、Rust未開始。v22 cleanupのsource/runner/lock照合は全0。KRRや他作業を停止させず、guardを緩めずfresh frameで回収する。
- [ ] D2 native Copyはdefault環境で個人clipboardを操作させない。事前採用設計に沿い元25 IDをbase24/native1へ一意partitionし、all-features/targets/doc/coverage64を維持し、専用hosted Mac同run/attempt/SHAの実job/step/artifactへ結合する。Rust/Python/workflow候補を分離実装中でactual未統合。三OS物理IME/VS16色glyphの代用にしない。
- [ ] D3同一rootのIME切替7回帰を新targetへactual統合した。D2既存helper3を共有し、本文/selection/undo/redo/dirty/notice/FSを遅延Commit前後で検査する。危険なnative Copy入口はまだ追加しない。fmt/check actual0、Rust/動作未検証。一update一pollのframe fence候補は回収済み未統合。factoryはHigh指摘C1/C2と不足6回帰を修復・再レビュー後にactual13pathへ統合し、v2 mirror全17path byte一致/既存10test保持/追加12test source/全fmt-check18733 actual0を回収した。新host生成3経路だけsystem方針を適用し、既存pending/backendを再初期化しない。型/動作/window接続は未完。
- [ ] v23 prepare0/launch2もinitial sample124でRust未開始、cleanup source/runner/lock全0。source hashの大量subprocessだけを同値batch化する候補を作成し、8小FS unit・patch再構成・shell構文を回収した。親はactual1772 git path/1793 source path/manifest17を旧snapshotへ完全byte照合して全0。計測予算/target/foreign判定は変更せず、独立High採用判定後にだけfresh frameで再検証する。
- [ ] D2 A/B/Cの独立Highレビューでpretty/terse list不整合、固定supplement13のcfg条件欠落、PR head/checkout SHA混同、元compile_fail2例の固定照合不足を検出し、全件採用修復中。C品質producerのDAG/matrix/step陰性と最終production admissionも必須。旧pure Python36件実成功/全ID一致はこれらや実nativeの合格ではない。
- [ ] D3起動復元のsource解析とd3-bootstrap-planを固定した。coreだけ探索したAPI不在誤判定を撤回し、実hostの既存6公開型と不足初期投入を区別する。起動filter/prune/二段clamp、cache移行前後、global登録と保存順、legacy/V2/collapsedを固定原典へ照合し、独立High設計確認後に実装する。運用中raw91保持やunknown caller JSONを壊さない。
- [x] 固定版 `open/session.rs::apply_session_tabs` の終了処理は `ConfigState::try_save_settings` だけを呼ぶ。KLEの起動完了処理を通常のワークスペース保存から分け、設定のみ保存した。登録時のglobal保存と、設定に状態がない場合の旧cache移行は保持した。復元無効・正常復元・設定保存失敗で既存セッションのバイト列を保持するホスト35件と、Storybookの起動・キュー22件、タブグループ診断3件、公式ASTが通過した。実ホストE2Eや公開の合格ではない。
- [/] v24 AST actual101/postflight0の12種の一意診断へ対処した。projectionを表示token/配送leaseへ分離し、test9filesを責務分離して元ID/assert/caseを保持した。v25/v26のworkspace ASTは実exit0。v25のE0521はrouterの不要なlifetime captureをuse<>で限定し、v26では解消した。v26 host全target検査はtest型alias/UiStateId accessor/子module可視性の3原因5診断で停止、postflightとsource/lock/own-group検査は全0。host strict/full/旧532包含/parityの実回収は未完のまま継続する。
- [/] D3 windowへAppUpdateFenceと実production bodyのheadless複数pass回帰を統合した。同一frame再passで描画を継続しframe counterを重複加算しない。旧window3testとFence4test、新しい同一root回帰を保持。owner poll接続と実テスト実行は未完であり、一update一poll受入完了ではない。
- [/] v27はworkspace AST実pass後、host strict Clippyの8診断で停止、postflight全0。診断対象8ファイルのBox/借用slice/私有型alias/余分なclosureと借用を修復し、10test ID/83 assertionを保持した。限定fmt/diff-checkは0。v28で現sourceのAST・host strict/fullに加えStorybook strict、IME切替7回帰、window/Fence回帰、parityを監視条件不変で再検証する。
- [/] v28はAST/host strict実pass、host639pass/3fail。D23のdemo member期待値を固定原典process_groups.rsの先行全group除去へ訂正し全JSON比較を保持。残2件はmacOS実FSのEILSEQ92で、Linux実loaded-positiveを残すOS能力別検証設計中。v29の独立Storybook/parity検証はKRR buildとunknown Rustをpreflightで検出しRust開始前exit2。KRRには操作していない。
- [/] D3起動復元をactual32path（既存6/新26）へ統合。独立HighでB1/復元順序を照合し、P1 cache separatorは両末尾一文字除去に修復、独立literal8組と実FS lookupを追加。旧33test+追加2test source保持、全32pathの候補byte一致、fmt-check2659/diff-check実0。型/AST/strict/実35test成功とapp接続は未取得。UI部品・汎用cache engine・core/adapter変更は追加していない。
- [/] v30は唯一の公開free function禁止でAST停止、postflight全0。処理bodyを既存WorkspaceBootstrap::restore関連関数へ移し、テスト35件のID/assert/入力を維持して呼出33箇所とexportを変更した。free function wrapper/allowを残さず、fmt/diffを確認。次のfresh frameで実型・AST・35回帰を回収する。
- [/] v31/v32でworkspace AST・host全target/全feature strict Clippy・起動復元35実回帰が通過。v31の共通RootSession helperをegui0.36.2 run_ui/panel Ui契約へ適合し、v32の同helperの型複雑度は私有DiskSnapshot aliasへ分離した。テストID/assert/root identity比較を削除しない。v32postflight全0。次回IME/window/parityまで検査を続け、35件だけでfullhost/fullStorybook合格とはしない。
- [/] v34でAST/host strict/bootstrap35/Storybook strict/window4/Fence4/parity758+38が実通過、IME7は準備focusで失敗し全体101/postflight全0。KUC公開writerが出したabcの実PNG/AX/manifestを採取した。begin_text_focusは字形領域24px超のpointer traceを使うが、公開controlled focus_requestと標準Tab/Focus通知も存在するためAPI不在・KUC不具合とは断定しない。検証driverを同rootへの実Tabと公開Focus通知確認へ変更し、本文延長・座標自作・focus状態偽装・assert削除はしない。型/実7件は次回検査。
- [/] D3 appを既存3/new18の21pathへactual統合。単一owner/provider/rootとframe claim後一poll、実FS非破壊bootstrapを接続し、High唯一P1の子module importを最小修復した。追加18test sourceと旧8testを保持し、callback Result回収・明示import・元数値の定数化をactual12pathへ適用。source-level保持/formatterは確認、型/AST/実app回帰は未取得。typed reportを可視KUC statusや全leaf/media成功へ変換しない。
- [/] v35は標準AST実pass、境界ASTがfixture文書queueの定数名をtab内部操作語として検出し停止、postflight全0。UI membership計算ではないことを原典/入力用途で確認し、値不変のOPEN_QUEUE_INPUT_INDICESへ責務を明示した。共通root子moduleには明示pathを追加し、Rust #[path]での共有時にも同じfocus driverを解決する。旧テスト・assert・閾値は変えない。
- [/] D2のA/Bv3/Cv2とD08 OS別map/回帰をactual100path（既存14/new86）へ一体統合。各限定Highの必須修正解消と新25unit overlay High P0/P1/P2ゼロ、全100pathのfinal SHA一致を確認。actual再実行で旧91＋新25の116件/exit0/nice19/skip0/前後source不変を回収した。元532は別途実包含必須、Linux実FS positiveとMac negativeの区別、docs2/base25/A13、coverage64、隔離native、同run provenance、公開predicateは保持。production admission、実Rust/CI/native/API/三OS媒体は未完。


### 2026-10-22 現在の独立実装

PR16の現remoteはDraft/3af8d350…、未解決8件（P1四/P2四）である。
`pr16-current-review-map-20261022/`で全59threadと固有回帰を照合した。
未取得としたworkerの`/tmp`検索を訂正し、repo内の実証跡へ結び直した。
`pr16-governance-revalidation-20261022/`の正式既存入口は35件/実exit0/9.902秒、
governance12入力の前後hash一致。fetch_graph同期とlock-only依存更新の正負回帰も成功。
未pushのsource合格であり、reply/resolveやPR全体・公開の合格へ拡張しない。

KRR優先の指示を維持し、停止依頼・別chat調整・KRR cache削除は行わない。
workspace本文検索のcore実装と固定KatanA実tempFS oracle11件はsource追加済み。
検索8flag×26query×5limitの1040比較、削除/無効UTF-8/tree外file/生Markdown/日本語VS16を
定義したが、型/実行は未回収。oracleのtest-only FS adapterをproduction hostと呼ばない。
oracle direct tempfile追加後のlockは476a6ed3…769d7、他package不変を構造比較で確認した。
source universeへcore search/types/workspaceの明示4pathを追加した後、filename collectorの
shell_logic明示2pathも追加して108file rootsとした。その後navigationの固定経路から
app/document_scroll.rs、app/image_document.rs、shell_ui/mod.rsを発見し、既存要件IDを
維持したまま明示追加した。現在111file roots/4directory、重複0、Universe SHA
2ff87df27485d26f1d432510617579a78865009e5b1d9bb1e73dc6d55173ab2c。
SDK実bytes読取/parseと各9path欠落拒否の2回帰を追加したが未実行。
軽量fmt/OpenSpec/diff/JSON-TOML構造検査は成功。KatanA checkoutのpath存在確認は
固定SDK/source意味分類や全gate合格へ昇格しない。

- [ ] `workspace-content-core-runtime`: core新回帰/doctest/AST/strict Clippyを正式枠で回収する。
- [ ] `boundary-path-portability`: 既存authoring/search target判定のnative Windows separator
  見逃しを事前設計へ固定した。target三scopeとneutral semantic例外を維持し、同じPathの
  slash/backslash/mixed表現の回帰を追加する。scope削減やlint除外は行わない。
  sourceだけでnative Windows/正式AST成功とはせず、型/全件/Clippyを回収する。
  両ruleのtarget判定だけseparator正規化し、slash/backslash/mixedと既存semantic例外を
  検査する4回帰定義を追加した。scopeは変更せず、親fmt-check/diff実0、Rust実行は未回収。
- [x] `runner-platform-inventory`: revision Cの最初の独立単位として、全test bodyの静的ID、
  main-only alias、各OS必須pair、入力bytesを照合するdiagnostic層を実装・検証する。
  通常native検査にremote CI receiptを要求する循環案は不採用。全有効OS pairと三OS実入力の
  DoDは維持する。既存test本文/Justfile/CI/backendにはまだ変更を入れず、静的妥当性を
  execution/cleanup成功へ昇格させない。新規test自身もinventory/policyへ含める。
  新規sourceを追加したが、旧9成功後の11件は実exit1（失敗1/error1）、さらにtest変更後は
  未実行である。独立High reviewのP1七件（OS polarity、全IDの誤った三OS positive割当、
  継承/dynamic欠落、main/guard binding、subTest値、依存入力hash、中間symlink）とP2二件
  （NativePlan schema、別エラーで通る負例）を修復中。削除された失敗期待を復帰させ、
  validatorを直した。既存入口やCIは未変更のまま修復を回収し、
  `runner-inventory-unit1-review-20261022/repair-run-6/`で専用20件/実exit0/実nice19、
  前後200入力の集合/hash一致を確認した。親は指摘とsource/API/実logを照合し、
  diagnostic単位のみ受け入れた。176 ID/468必須pairは計画値で実実行ではない。
  Unit 2以降の実収集/実行/全OS/CIと公開gateはこの完了へ含めない。
  200入力の宣言closureも全runtime/ignored入力の代用にしない。
- [ ] `runner-platform-native-collection`: Unit 1の正規IDと実unittest collectionを照合し、
  main-only五経路の19定義も実native script入口で収集する。collection-onlyはbodyを実行せず
  実行成功receiptを作らない。全候補/別OS義務を明示し、unknown/duplicate/missing/import errorを
  拒否する。collector設計/sourceと利用可能OSでの検証を先行し、他OS未実証を完了にしない。
  独立High設計reviewのP1三件（import/constructorの事前admission、stdlib origin、
  collection直子の期限/取消し/wait）を事前設計へ反映し、同Highへ実装を移譲した。
  collection専用CLI sentinelと起動前hook確認を併用し、旧unittest.mainのbody実行を防ぐ。
  実checkoutのadmissionはsource review後に固定し、自動更新や人間への新規承認待ちは作らない。
  sourceと専用fixtureを実装し、親がdynamic loaderの既存pyc経路、ignore入力拘束、
  deadlineの実import到達、証跡失敗によるprimary exception消失を検出して修復した。
  最新`native-collection-unit2-20261022/run-10-exception/`は44件/実exit0/13.967秒、
  217入力前後一致、5Mの19bodyとUnit1の20回帰を維持。親の終了後217hash再照合も実0。
  実装担当はfreeze後close/archiveした。独立High最終admission reviewを回収中。
  本物のcheckout import/収集、execution/CI、他OSはこの44成功へ含めない。
  その後High最終reviewを回収して217入力を明示pinした。実Macで検出したKLE側の
  nested io.py誤拒否、stdlib missing exception型、method dedentのmultiline literal破壊を
  それぞれ限定修復・追加回帰・独立High差分review後に明示pinへ反映した。
  `native-collection-parent-admission-20261022/current-macos-4/`で実親exit0、
  actual nice19、200定義/200実候補/Mac対象186一致、6子全exit0、218入力前後一致を回収。
  collection artifact SHA b21e7ac0…9d3cc、source前後digest 34580c2d…0ea79b。
  collection_only=true/cross_os_complete=falseでありbody実行/全OS/公開成功ではない。
  unit run11は親の不適合-X起動、run12はimport到達前に0.5秒が切れる既存負例のFAIL1。
  run13/14/15の各44成功でこの不安定性を解消したとは扱わない。
- [x] `runner-platform-deadline-readiness`: 上記run12のmarker未到達を、期限延長やassert削除で
  隠さず実import readinessと期限切れ/回収を別途同期・記録する。事前設計HighのP1二/P2三を
  反映し、Popen代入前待機案は不採用、所有権確立後の実checkpointで一度だけ同期する。
  D=0.5は不変、readiness総Rは別予算でhard wall保証と混同しない。
  test-only helperのprimary保持/全socket・pipe・thread回収と未回収rootの条件付き保持を
  強化中。製品run_leaf/native、Mock/固定sleep/skip/時計差替えは導入しない。
  実Mac collection初回受入後にHighへ限定実装を移譲した。変更後のadmissionと収集は再review
  するまで旧current-macos-4を最新bytesの証明へ使わない。
  test-only修正と新13回帰を実装し、run1は文書ID不足で57件中fail1/実1のまま保持。
  明示13行を設計表へ追加したrun2は57件/57.546秒/fail・error・skip0/実0、222入力前後一致。
  元44定義とassertを保持、実13所有物観測は回収済み、typed3件はOS unreap故障証明ではない。
  独立High最終source reviewはP0-P3なし。親がreview済み8pathだけを明示repinし、
  fresh `current-macos-5` を実行して親実0、213定義/213候補/199 Mac対象、6子すべて実0、
  222入力前後一致を回収した。collection_only=true/cross_os_complete=falseであり、
  他OS、全body、任意async安全性、flakiness全解消、Rust/UI/公開の成功へ拡張しない。
- [ ] `runner-platform-execution-events`: Unit 3をcollection-onlyから分離して進める。
  `docs/v0-1-0-native-test-execution-design.md`を事前作成し、受動的event検査、
  本物reporter、実supervisor、CI unionの段階と未解決body lifecycleを固定した。
  独立High設計reviewで最小schema/API/親子outcome/callsiteの矛盾を先に解決する。
  受動的validatorを手作りJSONの実行成功認証へ使わず、旧57回帰/全native義務を維持する。
  actual bodyが作る子孫へcollectionのchildless回収を無審査で転用しない。
  独立High設計reviewのP1三/P2二を全採用して、strict codecとaudit/joinを分離移譲した。
  codec初稿の専用5件実0は保持するが、親source reviewでseqの責務違反、bytes/identifier/
  非空値の検査不足、float overflowの未正規化、過大関数、証跡・境界回帰不足を拒否した。
  nice19/source前後一致を付けたfresh再検証と修復を回収するまで受理しない。
  auditは別workerで実装中。新Python sourceにより旧Mac frame5は保存snapshotであり、
  新current bytesの収集証明へ転用しない。全部分のreview後だけ明示repinする。
  codec修復後、親の専用captureで27件実0/skip0、15入力前後一致・余分なimportなし、
  Python3.14.3/nice19を回収した。parent-run-1にlog/actual結果/入力hashを保存した。
  これはpassive構造unitでありnative execution receiptではない。独立最終High review中。
  その独立reviewで不正引数buffer callbackを修復し、整数token256桁の有限資源契約を
  親が明示して処理系依存も解消した。最終codec34件/実0/18入力一致を回収、
  未解決P0-P3なし。auditも41件/実0/45入力一致、親が12担当source一致と
  38実childのwait/再wait/3pipe/source前後/exitを別途照合した。
  いずれもpassive構造検査の証拠で、実reporter/全body/CI unionは未完了である。
- [ ] `runner-platform-native-reporter`: 実callback採取の候補を
  `docs/v0-1-0-native-test-reporter-design.md`へ固定し、独立High reviewのP1五/P2二を
  全採用して設計を修正した。policy/root/unit/bindingsの実object join、ErrorHolderの
  標準suite frame owner、exact _OrderedChainMap、確保前予算とsuperのbounded detail、
  profile途中所有権/復元の分離、正当なcallback不在、module cleanup一通知を明記した。
  修正版再review前にproduction observerや全checkout bodyを起動しない。
  タブグループ実装/検証はこの段階待ちで停止せず、native実行/CI unionは別途未完とする。
  Revision2の独立High再reviewでF1-F7全て設計上解消、P0-P3なしを回収した。
  その後v3 observer9pathをactualへ統合し、限定実fixture81件と元166件を247件として実回収した。
  元APIを外側から自身へ二重適用するとprofile/共通activeが衝突することをsource監査し、
  78候補の義務ゼロと残3/14caseを区別した。別callback-only入口の独立High指摘P1
  （decorator skipの実caller列不足）を採用し、有限tinyfixture候補だけを実装中。
  78件一括接続・残3義務削除・childless回収の任意body転用はしない。
  OS supervisor、全body、三OS、CI unionは未完である。
- [ ] `runner-platform-static-import-resolution`: 新75 IDの登録準備でunmodified inventoryが
  EventClaimRejectedの相対import継承を拒否する実1を確認した。準備workerの
  in-memory fallback由来proposalは不採用・未適用のまま保持し、正規builderを直す。
  `docs/v0-1-0-static-import-resolution-design.md`へ事前設計を固定して実装へ移譲した。
  宣言ASTだけの相対/package解決をMRO/imported TestCase/constructor検査で共有し、
  shadowed builtin・曖昧class・root越え・decorated runnable mixinの拒否を維持する。
  既存132回帰と新resolver回帰・新全ID登録・fresh収集を回収するまで未完了とする。
  packageと同名moduleの共存は曖昧ではなく、CPython FileFinder同様package優先と
  設計を訂正した。初稿31件/root失敗を保持し、修正版34件実0、未変更builderの
  root実0/322定義を回収した。既存132本文・旧213policy値・旧288method hashを保持。
  新109 ID登録と166専用結合検証へ進んでいる。fallback proposalの3誤hashは採用しない。
  登録後はpolicy/inventoryとも322 IDで余剰欠落0、旧213entry全値を保持した。
  正式validator/三OS plan実0、15 moduleの166専用unit実0/93.748秒/skip0/nice19/直列、
  前後source hash一致を回収した。初回nice二重適用と負例fixture集計範囲誤りの実1は保持し、
  fresh run-2へ全166を再実行した。親が実exit/result/旧20と5M19保持を読取照合した。
  新subTestの10箇所はbinding pendingであり、native実行の合格やfresh収集には数えない。
  親のsource/import review後、既存pin217を維持してreview済み4hash/新23pathだけを
  明示admissionへ反映した。fresh Mac frame6は実親0/6子全0、322候補/308対象一致、
  245入力前後一致、Python3.14.3/nice19。collection-onlyで、全body/他OSは未証明。
- [x] `runner-platform-subtest-callsite-probe`: Unit 3のF4未解決を推測で埋めず、
  ignoredなtiny fixtureだけで本物のTestResult/profile/bytecode位置/AST spanを観測する。
  nested・同一行二重context・失敗/skip/class setupを対象とし、stdlib動作を差し替えない。
  native実行receiptや全OSの証明にせず、実reporter設計前の観測結果として回収する。
  V1はcontextmanager wrapperを採取しない不完全観測として保持した。V2では実wrapper/
  generator frame/SubTest constructor/callbackのIDで5組を結合し、同一行の2呼出しも
  AST列13/32で区別した。実exit0、18観測条件一致、profile復元、nice19、3source hash
  前後と親の再hash一致。想定negative fixtureは5 tests/failure1/error1/skip1であり、
  fixture_all_green=false/native_execution_receipt=false。CPython3.14.3/macOSだけの
  小観測の完了で、実reporter/他OS/全義務の証明には拡張しない。
- [x] `core-current-runtime-gates`: 既存guardのfresh core-runtime-full-gates-20261022を
  準備し、unfiltered core unit/docとstrict Clippyの小枠を実行する。floor12GiB、
  target成長6GiB、600秒、nice19/j1/offline、KRR検知時は自分だけyieldを維持する。
  実ENOSPCでarchive失敗後、own root/spike target不存在を確認。証跡は削除せず、
  private clean-allはsiblingへ触れるため実行していない。容量は外部変化で回復した。
  自分のsource編集だけを固定しprepare実0、launch実2。初期free9,947,292KiBで
  Cargo開始前に拒否した。KRR preflight空・target未生成、postflightは未実施。
  全execを回収し編集固定を解除した。Rust成功へ数えず、同じ枠の再利用や下限緩和をしない。
  その後fresh frame2を同一guardで作り、3出力path以外同一、bash-n/ShellCheck実0を確認した。
  全sourceを固定しprepare32787実0、launch94162実0、core138 unit+9 integration+43 doc全成功、
  失敗/ignore/filter0、strict all-target/all-feature Clippy実0を回収した。
  postflight0、snapshot/lock照合0、own stage group残存0を親が実logと照合した。
  この完了はcore packageの限定gateだけで、host/AST/coverage/MSRV/実UI/全OS/公開ではない。
  後続doc変更はこの当時の全source snapshotへ含めず、core code変更時はfresh検証する。
- [ ] `workspace-content-fixed-oracle`: 実KatanAと実tempFSの11件比較を実行する。
- [ ] `workspace-content-host-disk`: 事前設計review後、既存候補限定disk検索を独立hostへ実装する。
  UI/再帰走査/文書jumpは別未完。coreへFS、adapterへpath/意味処理を持ち込まない。
- [ ] `workspace-search-source-roots`: 新source rootsのSDK認証と欠落拒否回帰を回収する。
- [ ] `tab-group-source-closure-roots`: source_roots::resolveは宣言file/directoryだけを
  展開し、app/action/mod.rsから子moduleを自動追加しないことを実sourceで確認した。
  現111file rootsにはprocess_groups.rs/process_group_lifecycle.rs/process_reorder.rsが欠けていた。
  修復は固定revisionのこの3fileを個別追加し、source-universeのhost-effect列と
  requirementsのgroup sourceへ明示する。既存111/4directory/145requirement IDを保持する。
  universe bytesのSHA更新、SDKで実3source読取/syn parse、3path各欠落の拒否回帰を追加し、
  parserの除外やmixed app/action全体への拡張で代用しない。新114はseed数でcanonical完了ではない。
  型/実回帰は未回収で、根拠を追加したこと自体をsource解析の完全性合格へしない。
  追加照合でtab_barが直接使用するtop_barのtab_drag.rs/types.rs/logic.rs/
  tab_border.rs/tab_drop_indicator.rsも未宣言と判明した。UI helperと型定義を
  host-only sibling除外せずexact rootsへ追加する。旧111+handler3+helper5=119予定、
  既存4directory/145IDを保持する。3fileだけの114構造検査は履歴として保持し、
  119の新しいdigest/構造検査と8欠落拒否回帰を別途回収する。Rust実行は未完了。
  Saganの119構造結果と8path回帰sourceを親が読取り、119 unique/4directoryと
  source-universe SHA1b118ef9b911a95409868bf01f0271af4a34ac536416acefbe26367b5eb05894を
  独立照合した。正式fmtは初回Rust2024署名差で実1、対象1fileだけ修正後実0。
  OpenSpec strict session13155実0、diff実0。SDK/型/実回帰は未実行のため未完を保持する。
  2026-11-10追検証: 現マニフェストに `top_bar/logic.rs` を含む8ファイルを確認し、
  現 source-universe のSHA-256と宣言値を照合。既存parityテストバイナリの
  `group_contract_tests` は6件通過し、固定SDKの読取、8ファイルの各欠落拒否、
  ツリー起点の2ファイルとaction候補を確認した。現worktreeの正式全体検証、
  実UI接続、三OS成果物の合格ではない。
- [ ] `workspace-document-group-reorder`: 同じ固定revisionのprocess_reorderと
  document TabBarの実UI admissionを照合した上で、非公開hostの並べ替えを設計・実装する。
  nested Optionのgroup変更、demo/virtual/pin、active Pathの再解決、stable sort、
  cleanup/save順を個別に検証する。UI計測や描画はKUCに留める。
  原典のfrom==to範囲外panicを正常UI入力と混同せず、stale opaque targetの拒否境界を
  先に明示する。設計担当Humeが独立docのみ作業中で、実装/実行合格は未達成。
  Humeの341行設計とNietzscheの固定15source/literal照合P0-P3なしを親が読了して採用。
  非公開hostモデル+R01-R11の新17定義を、10新規file/4mod-export接続として統合した。
  旧120定義/期待を維持し、group処理三値、demo非対称、stable pin sort、旧active Path
  FIRST再選択、None/invalid raw active保持、範囲外同位置typederrorの明示domain差を持つ。
  cleanup/計測/saveは外coordinator未完でありUIや原典全入力互換の完成と呼ばない。
  親が全14統合hashを固定候補と一致照合した後、Einsteinの独立source reviewが
  reorder_pathsのTextReorderOutcome import不足P1を検出。親が明示importだけ修正し、
  元v1候補を履歴保持したままparent-integrated-v2.jsonへ新14hash/1file差分を保存した。
  正式fmt/diffは実0、P1再reviewと型/全host137+他family/AST/Clippy/原典oracleは未完。
  Einsteinの実統合v2再レビューでimportのP1解消、全14hash一致、未対応P0-P3なしを回収。
  source reviewだけの合格であり実17test/全host/全OS受入に代用しない。担当はclose/archive済み。
  2026-11-10追検証: 現行all-featureビルドでregistryの並べ替え17件とcoordinatorの
  並べ替え・保存17件が通過した。実KUC rootからのpinドラッグでも、activeなし・範囲外
  indexの双方を保持し、並び順とpinの永続化、再描画後の二重適用なしを確認した。
- [ ] `nonutf8-fixture-portability`: 旧registry/groupと新prepare/path置換のUnix回帰が
  非UTF8名へ実writeするため、macOSではmodel検証前に失敗する欠陥を修復する。
  親の実tempFS最小再現はEILSEQ/errno92、command exit0はエラー観測の成功であり
  製品test合格ではない。pure modelは正常名の実file/実hostを保持したままraw Path値を
  test fixtureへ設定し、byte/Rc/history/queue/diskを比較する。実restoreのIOは別検証し、
  FS拒否を成功fallbackへ変えない。Linux等の実raw-name成功経路も削除しない。
  skip/OS限定除外/Mockは禁止。旧body保持の例外はこの欠陥の最小fixture修復だけとし、
  変更前後のassert意図/差分を保存する。正式host実行は依然未回収。
  正常名file+private raw Path方式へ新2file/旧5fileを修復した。実restoreでは
  creation92とcanonicalizeENOENT2を分離した。親のlibc realpath実観測もerrno2であり、
  92をrestore errorへ写す初稿を否認して修正した。旧8test名と成功側の旧assertを保持。
  Heisenbergはclose/archive済み、Ramanが5fileの独立最終source review中。
  Raman最終source reviewはP0/P1なし、P2 effect_error側Rc保持の証明不足1件を返した。
  採用し、Nashへ全record effect slot/非空値とmetadata pin前後の比較補強を移譲した。
  最初の候補はfn30行を超えたため親が否認、helper分離後の実source統合を進める。
- [ ] `kuc-tab-group-consumer-connection`: 公開0.4.2のsanitized経路だけでなく
  with_tab_strip/retain_with_lease/with_proposal_port経路を独立レビューした。
  Proposalのoperation/correlationとtarget/textはprivateで公開consumeが値を捨てるため、
  意味を持つhost効果へ接続する終端の補完をIssue #101として依頼した。
  https://github.com/HiroyukiFuruno/katana-ui-core/issues/101 は実作成exit0/OPEN確認済み。
  既存collapsed(bool)を利用し、2つのrootへ重複実装を必須にしない。
  source/API診断でありconsumer実行の失敗再現ではない。KLEの独立model実装は継続する。
- [ ] `group-host-full-runtime-revalidation`: fresh frame4のprepare28739実0を回収してから
  launch59572を開始し、実101/156秒/postflight0を回収した。393件中391pass/2fail、
  ignore/filter0。groups配下60件はすべて実passだが、workspace_content候補と
  workspace_navigation admissionの非UTF8実名writeがmacOS errno92で失敗した。
  strict Clippyはunit failureにより未実行。unused_mut警告1件も検出して親が除去した。
  snapshot/lock照合0/own stage group残存0を確認しsource固定解除。Lorentzが失敗2件の
  元FS成功経路を保持しつつmacOS拒否側を実IO/typed error/raw Pathで検証する修復中。
  frame3は親がprepare完了前にlaunchして実2/Cargo未開始で拒否された実行順序ミスとして
  履歴保持し、再利用していない。frame4成功へ混ぜない。全件のfresh再実行が必要。
  修復後、正常FS成功側を保持したままmacOS拒否を実search unreadable/typed Storage IOへ
  結合した。navはfilename Missingとhitのmodal/view/scroll副作用を分離した全表と
  全effect Rc/非空値/外部cloneの保持も追加。NashのP2修復もhelper分離して実sourceへ統合。
  新frame5は同じguard/同じ全host test+Clippyで準備し、源sourceを固定して再検証する。
  frame5はprepare52612実0→launch81632実4、stage101/16秒/postflight1を回収。
  guardが空targetを作った後、read-fontsの出力先が消失してENOENTでcompile失敗し、
  最終sampleもtarget absentを明示拒否した。snapshot/lock0/own stage group空。
  実test/Clippy開始前であり、修復後testの失敗・成功へ数えない。消失元は未特定。
  回収後の限定process観測でclean実行元は確認できず、他chat/KRRへの停止要求は出さない。
  frame6はprepare1373実0、launch実2で初期free12503604KiB<12582912のためCargo前に拒否。
  frame7はprepare96433実0→launch99547実4/23秒/stage143。foreign observation不成功で
  自分だけyieldし、後処理でもtarget absentを検出した。KRR稼働を確認した証拠ではない。
  source/snapshot/lock0/own stage group空、postflight1で全実行を回収した。
  root target消失は2度観測したが原因は未特定。同一枠の連打をやめ、HookeへKLE専用
  ignored build outputと監視pathを一致させる最小設計/未適用候補を移譲した。
  floor12GiB/growth6GiB/600秒/nice19j1/1秒sample/0.5秒cwd観測/全package範囲と
  既存品質基準を下げず、独立レビュー前の適用・再buildは禁止する。
  Hookeの新6copy/設計/全target参照とfreeze監査を親が読み、Sartreへ独立レビューを移譲。
  元6入力は不変、helper/prepare/launch/Cargoは未実行。親がinner nice19追加の二重niceを
  発見し、単一外側nice19を維持する最小修正のレビューを求めた。未承認のまま実行しない。
  Sartre独立レビューはP1二重nice/副作用前後freeze、P2patch hunk不整合/初期target
  消失再作成/unknown cwd観測分類を検出した。全採用しHookeがv1を保存してv2候補を
  修復中。構文合格を実行許可にせず、helper契約とnative sampleを先に回収する。
- [ ] `workspace-document-group-coordinator-design`: 固定sourceの全group操作→SAVE/open順、
  settings先行/no workspace/temp/global条件/V2 snapshot/FNV keyをv1へ整理した。
  Archimedesの独立レビューはP1完全文書の出所・非対象設定保持、P2group/V2 strict serde、
  P2固定wire Serialize Err非到達の検証境界を指摘。全採用しCopernicusがv2設計へ反映中。
  部分JSONで既存設定全体を上書きするFS実装は禁止し、既存値/unknown深層の保持oracleを
  先に固定する。実装は未着手、snapshotのみのsource設計とFS全体の承認を混同しない。
  実KUC inline開始/clock/open dispatch/単一registry所有点/全OS受入は後続未完のまま。
  v2設計は完全なcaller文書/非対象leaf保持/使用keyのsource型default/受付とSAVEの区別/
  raw strict V2 serde/固定wire Serialize Err非到達を明記し、Archimedesが独立再確認中。
  snapshotのみの小実装をGoodallへ分離した。実装・検査合格・FS接続は別々に回収する。
  独立v2レビューはP0-P2なしでI1着手可。P3数値保持の起点をcaller提供Value以降に
  限定する補足を親が採用し、採用設計をdocs/v0-1-0-document-group-store-design.mdへ固定。
  Copernicusがconcrete FS store/T1-T12の実装へ進む。snapshot/wireは親レビューで
  effect値/recent queue保持oracle不足とa///期待値誤りを検出して修復中。軽量fmt合格を
  実test合格へ拡大しない。OpenSpec strictはsession63291の実exit0を回収した。
  snapshot/wireの独立sourceレビューP1x5/P2x1を親が全修正。test-only helper可視性/
  Ref寿命/Unix再export/共有effect期待/FNV a//期待/捨てたprojection Resultを最小修正し、
  15fileのv3独立再レビューは全指摘解消・前後hash一致。target fmt/diff0を回収した。
  source/fmt/hashは型・Rust実test・実FS受入の代替にせず、全hostの再実行を残す。
  I1 concrete AppGroupStore/設定全文保持/typed V2実保存/失敗後継続と実FS17定義を実装。
  source writerはscope hash確定後に終了し、Archimedesが根幹とT1-T12対応を独立レビュー中。
  親は本番7module全文を読み、writerの実装報告だけでは完了にしていない。
  guard v2レビューは正常lsofのfcwd拒否P1を検出。実own-process観測でp/fcwd/nを採取し、
  unit2は36件中33成功/3失敗/0error/0skip/NI19で同不具合を再現した。旧unit1は
  TestCase.run名をsource文字列で隠すfixture事故により4件後TypeError/実1、修復済み。
  v3はfcwdを正確に1件認識し、欠落/重複/別descriptorは引き続きunknownとする限定修正。
  候補6hash凍結・同じ36期待のfresh unit3を用意し独立再確認中。全packageや基準を縮小しない。
  v3限定レビューP0-P3なし→unit3実36成功/失敗0/error0/skip0・6.568秒/NI19を回収。
  native1は全helper NI19実観測後にfinal aggregateだけ1s124で失敗し、別du/df成功を
  aggregate成功へ混ぜない。native2は診断PS forkだけ分離し、同じhelper/予算で全5CLI実0、
  identity16777230:822501120保持、target0KiB/free80516292→80516044KiBを回収した。
  Store回帰P2/P3は2testの独立修復/再レビューで全解消、旧scope残16hash一致。
  公式just fmt-checkはsession49204実0。全sourcewriter終了・archive済み。
  これからcandidate-v3をfresh実行枠としてprepareし、source固定中は実source/設計/taskを
  編集せず全host test/strict Clippyを同一600秒枠で回収する。部分範囲で止めない。
  candidate-v3はprepare33805実0回収後にlaunch41689を開始し、実4/stage143/17秒で回収。
  KRR cargo PID20932のcwd一致を実検出し、こちらだけyieldした。KRRへの操作・停止要求なし。
  postflight0/snapshot0/compare0/rootlock0/finalsample0/own stage group残存0を確認し固定解除。
  private target identity保持・17456KiB/free76531692KiB、消失は本枠では起きていない。
  unittest本体/Clippy前であり製品成功へ数えない。KRRを止めずI2操作→SAVEの事前設計と
  独立実装を先に進める。次の全件検証はfresh枠とし、基準・範囲・予算は維持する。
  I2の6操作→SAVEの借用bundle設計は独立review P0-P3なし。採用設計を
  docs/v0-1-0-document-group-lifecycle-save-design.mdへ固定しproducerを実装した。
  ただし初稿12named testsは実FS matrix不足、empty collapseの誤期待もあるため未受入。
  親がunused mutを最小除去し、複雑なfixture/全L1-L12回帰をHigh担当へ昇格して修復中。
  テスト名・定義数だけで全要件を満たしたとせず、非空/失敗直後/回復/全stateを閉じる。
  I2回帰はHigh担当がL1-L12を28実FS test定義へ補強してSOURCE STOPした。
  独立High最終source review中。writer終了後candidate-v4 prepare12901実0を回収し、
  launch18719は実4/13秒で自己yieldした。PID98706はcwd取得exit1/liveness未証明の
  unknown分類であり、KRR検出成功とは称さない。postflight/snapshot/比較/rootlock/
  finalsampleは全0、owned stage group残存0。依存の部分compileのみで新test本体/
  strict Clippy未実行。ソース固定を解除した。KRRへsignal/連絡/資源要求なし。
  I3はreceipt-only案を撤回し、本物DEBUG1回→cleanup1回→SAVE1回のv2設計を採用。
  独立review P0/P1なし、P2の実event field集合{message,metric}厳密照合も採用した。
  tmp内candidateへJ1-J13実FS/実subscriberの実装を委譲し、正式source/依存は未統合。
  I4は固定原典の先頭activate=true→残りFIFO→1tick1件activate=false placeholderを
  直接追跡した。現select_filenameのread_onlyをactivateと誤読して流用しない。
  詳細はtmp/acceptance/document-group-add-open-design-20261022/source-facts.md。
  いずれもfull Storybook/三OS/全parity/公開を完了扱いにしない。
  親の全体fmtでI2 child module参照先不整合を検出してtests.rsの19pathを限定修正。
  just fmt-check session42055実0、OpenSpec strict session73457実0を回収した。
  実test/Clippy成功ではない。I3採用設計を
  docs/v0-1-0-document-group-reorder-save-design.mdへ固定した。
  I2独立最終reviewの追加P0/P1なし、P2既存V2保持/close順oracle、P3raw path非正規化を
  全て採用。既存28定義を残してreview_regressions.rsへ4実FS定義を追加し計32となった。
  全6操作×no workspace/temp既存bytes不変、未登録bで既存a保持、members C/A/Cでも
  close recent A/C、実sub/../Aを正規化しない対照を定義。実行済みではない。
  v5 prepare52907実0→launch57760実4/7秒、PID44816既知nonKRR3回後のcwd取得124で
  安全側yieldした。KRR検出成功と断定しない。postflight/snapshot/比較/rootlock/
  finalsample全0、owned stage残存0、テスト本体/Clippy未実行、source固定を解除。
  即時の同条件再試行を繰り返さず、I3 candidate統合とI4事前設計を進める。
  I2追加4定義は独立review-v2でF1-F3全解消/新P0-P3なし、候補と正式sourceのcmp実0。
  統合後公式fmt3308実0を回収した。I3は20新規Rust+3接続を正式sourceへ統合し、
  17定義/J1-J13の実subscriber/実FS oracleを追加した。実行済みではない。
  runtime tracing0.1.44/std、dev-only subscriber0.3.23/registry,stdをdefault無効で追加。
  offline完全metadata44940実0、lock新規lazy_static1.5.1/sharded-slab0.1.7/
  thread_local1.1.10/subscriber0.3.23。MSRV宣言/配布READMEを確認、実1.95build未実行。
  実feature unionにDEBUG compile-out指定なし。実event陽性は未実行で別条件のまま。
  公式fmt39036→check43189実0後、producerの冗長borrow変数を除いてfn30行へ限定修復、
  check65819実0。test runnerのnested wildcard importをexplicit SubscriberExtへ修正。
  独立High最終review中。I4 add/openは先頭実試行→残FIFO→1poll1placeholder→lazy loadの
  事前設計/D01-D32を固定原典から作成し、Record migrationの全既存回帰維持も独立review中。
  v6 prepare29073実0→launch58944実101/142秒。実際にhost lib-test compileへ進み、
  既存nav/tests/admission_nonutf8.rsのsibling private records参照3件E0616で失敗した。
  postflight/snapshot/比較/rootlock/finalsample全0/owned stage空を確認して固定解除。
  test body/strict Clippy未実行。cfg(test)限定のregistry子module registered_test_hostsで
  全登録hostを読取cloneし、同nav testはそのclone列と件数/Rc/effectを検査する形へ修復中。
  records/Recordの製品可視性を広げず、既存値/slot/identity assertを削除しない。
  I3独立review P0/P1なし、整形後7test/helper関数の30行超P2を全採用し、検証項目を
  維持する限定分割candidateを別担当へ委譲。I4独立review P2の全fixture移行と
  legacy/direct失敗契約を全採用し、ignored adoption-v2.mdへ事前設計/段階計画を固定。
  phaseA Unloaded/Text表現と全既存fixture移行のcandidate実装を開始、正式source未統合。
  I3行数修復4test filesを正式統合し、全体fmt65554実0。High追試review-v2で
  旧7関数超過解消/全assert・順序・33呼出し保持を確認。新P2複雑tuple戻り値リスクも
  採用し、旧bytesだけを返す最小修正でpathsをcallsiteへ移した。fmt82249実0。
  I4採用v2+R1/R2/M0-M5/T1-T6/D01-D32を正式docsへ固定した。追加固定原典照合で
  UI restoreはdirect選択後、保持Unloadedにもsaved pin適用→sort→最終SAVEと確定。
  legacy restore_last_textの限定契約をUI同等性の証拠にしない。phaseC/E実装/検証は未完。
  nav private参照修復の公式fmt実0後、次のfull host test/strictClippy枠へ進む。
  v7 prepare26735実0→launch28350実4/10秒。hostcompile中、nonKRR既知PID61777の
  cwd取得124でunknownとなり自己yieldした。snapshot/比較/rootlock/rustscan/groupscan0、
  owned stage空だがfinal-budgetも124(final sample1/postflight1)。全postflight成功とは
  しない。source固定を解除し、再度の重検証前には新枠のresource条件を必ず確認する。
  I4 PhaseB direct選択の境界をignored phase-b-contract.mdへ事前固定し、Aとは別の
  registry子module/nav子module候補へ実装を委譲。実source未統合、queue/add/UIは未完。
  PR16 live8未解決(P1x4/P2x4)を再棚卸し。初稿のcfg正規化/inline Self未対応判定は
  親がproducer共有正規化・モジュールstack・登録済3回帰を辿って誤りと確定し、
  inventory-v2へ実装候補/検証待ちと訂正。全8件を検証前にreply/resolveしない。
  cleanup sync_graph実Git remote/tag回帰をfocused実行24246実0、1件/0.894秒を回収。
  これはwhole governance/公開cleanup成功ではない。他chat/KRRへの操作なし。
  v8 prepare51202実0→launch49444実101/131秒。host test stage実0でlibrary494+
  protocol38=532成功/失敗0/ignore0/filter0、I2全32/I3全17の成功行を確認した。
  strict host Clippyで7件(不要clone4/type複雑1/定数assert1/単一RangeVec1)が実101。
  後段parity全件/同Clippy/ASTは未実行。postflight/snapshot/比較/rootlock/finalsample/
  rustscan/groupscan全0、owned group空を回収し固定解除。全frame合格とはしない。
  7件は5test filesで意味を保持して修復。Mac条件をconst assertにしてLinuxを壊す、
  Vec<Range>をusize列へflattenする、case/assert削除やlint抑制は行わない。
  fmt26930実0。既存532成功IDをbinary別/重複拒否でtsvに固定し、A/B統合後にも全旧IDの
  保持/成功を比較する。候補A/Bは未統合なので532件を新mixed/directの証拠にしない。
  v9 prepare64773実0→launch93628実4。host532件再成功、strict host Clippy実0。
  parity全件途中でsample loop150が124となり中断。監査JSON未出力なので起動遅延を
  原因と断定しない。後段parity Clippy/AST未実行。postflight全0/owned group空、固定解除。
  Phase Aは独立High reviewのimport/Result伝播/全slot現在payload比較の3指摘を修復し、
  followupで全解消を確認。101baseline hash照合後、68filesを正式sourceへ統合。
  公式fmt86555実0。新mixed20定義は未実行で、旧532件を新payloadの証拠に流用しない。
  Phase B候補のmissing PDF/PNGに対するexists条件と新規失敗status markerを修復中。
  Phase CはSAVE0→先頭実試行→FIFO、1poll1件、direct restoreのpin/sort/最終SAVEを
  固定契約に従って実装中。KRR停止要求/他chat操作/共有cache削除は行わない。
  v10はsample経路へ既存phase記録と15markerだけ追加。旧36unit実0/4.949秒。
  prepare19476実0、launch88761実4。新Aのコンパイルとtest本体開始を確認したが、
  loop23でnative-before-spawn-du-1後に124となりwhole host/後段は成功未回収。
  postflight全0/own group空で固定解除。起動/import原因と断定せず常駐化へ逃がさない。
  Bv2は実在referenceだけ分類/新規IO失敗のみCannotOpenStatus未配送を補強し34test定義、
  Cはadd/FIFO/1poll1件/direct復元と実FS33定義をSOURCESTOP。両候補は独立レビュー中。
  I5 createは固定原典の実UTC時計ID→prepare→inline要求→SAVE→first→rest順を
  docs/v0-1-0-document-group-create-design.mdへ固定。独立設計review P0-P3なしを回収し、
  host候補実装を委譲。inline UIはKUC所有/未配送を明示し、独自UIで代替しない。
  Bv2 followup独立HighでF1/F2静的解消/新P0-P3なしを回収。28新規fileと3root接続を正式統合。
  公式fmt66331が実module不解決を検出し、明示path rootの3childへ相対pathを明示修復。
  FIRST fixtureの先頭./はPath同値ではないためparent/./へ修正し、先頭CurDir別keyの
  negativeを追加した。Rust公式components仕様と対応し、旧assertを削らない。B全35定義。
  C本体26新規file/33定義と最小接続も統合し、同じchildpath問題を予防修正。
  全体fmt49269実0、fmt-check49738実0。C独立High P2二件(復元newslot全初期状態、
  invalidrawactive91の実保存回帰)は採用し別ignored候補へ補強を委譲。未実行を合格にしない。
  C fix-v2の11source全文を親が読み、F1 path/F2全新slot/F3raw91の修復を静的確認。
  元C33本文と290assert保持、追加5定義/C38を確認。全artifact hash照合実0。
  親baseline比較後10filesを正式統合、既同値path属性1fileは非変更。B35は非変更。
  公式fmt-check87828実0。Rust実行はまだ未完。I5候補は独立Highで9関数30行超と
  固定clock/duplicateIDのV2 oracle部分比較のP2二件を検出し、両件採用して修復を委譲。
  v11は初回du計測124でRust未起動actual2、EXIT snapshot/compare/rootlock全0。
  own専用incrementalだけtmp/trashへ退避しrootidentityを維持。共有/KRR cache非変更。
  次のfresh専用枠は非incremental、全5検査/既存上限維持でC38までを先に検証する。
  I5修復とI6同一registryのactive projection設計はignored領域で並行し、部分合格で終了しない。
- [ ] `query-history-core`: 事前設計High reviewでP0/P1なしを確認したUI-free QueryHistoryを
  coreへ実装し、固定SearchHistoryの連続各step比較、unit/doc/AST/strict Clippyを回収する。
  instance/persistence/timing/cap10はhost、UI index/focus/navigationはKUC。独自UIを作らない。

QueryHistoryはsource実装済み。親が初稿のmax5による既存term退避と8件期待の矛盾を修復し、
公開termsで全raw順序を比較、max0/1/10/usizeMAXと24step実reference比較を定義した。
core unit4/doc3/oracle1、追加AST回帰2はHigh実装reviewでP0/P1なし、Rust未実行。
ASTはkeyboard/focused/hover/popupとUI focus句を拒否するが、論理ByteSelection.focusは許可する。

private oracleには2binaryとprotocol38定義、独立receipt再構成、stream上限と実子の取消し回収、
1064case fixture/driver、未回収だけtempFSを残すleaseを追加した。実Rust比較と正式owner入口は
まだ未実装/未実行。Pythonは限定58件実0を回収後、sourceと入口の追加確認中。
既存unit-test→isolated-runner-testが新test_*.pyを自動発見することを確認したが、
native Mac入口の実logをretry1で回収した。110件、fail15/error2、実exit1である。
元log未保存の初稿結果は証拠にしない。新process24件のSIGTERM-ignore準備競合を検出し、
ready signalと実cleanup開始へ同期する回帰に修復中。全入口の成功へ読み替えない。
Linux generic ownershipをDarwinへ許可する修正、skipや基準低下では対処しない。
容量不足時のarchive/source書込失敗後はsourceを確認し、空き回復後に同操作のみretryした。
KRRへの連絡/停止/cache清掃は行わず、完了workerはclose/archiveを回収した。

続いてprivate macOS producer/controllerをsource実装した。in-memory stage authority、
各leaf起動直前のlive owner確認、実Cargo出力/exit/事後sourceからのreceipt結合、
外側postflight後だけの仮記録昇格を定義したが、実guard/Cargo/1064比較は未実行。
`oracle-producer-20261022/forced-20261022-095341/`で7 suite/104件、skip0、全実exit0、
66入力の前後hash一致。TERM無視rootは実11.0013秒wait後にKILL/-9を回収し、
登録済みstage group空を実測した。LOCAL限定で他OSやgeneric descendant回収の証明ではない。
LOCAL生成はignored measure/17旧入力へ依存するため、公開再利用gateの完成とはしない。

実producerの新規frameを生成・検証・prepareし各実exit0を回収した。
`oracle-producer-20261022/frame-production-current-0144/`は親の外側nice二重指定で
実nice20となり、producerがビルド前拒否した実exit2、postflight0である。
旧結果を上書きせず、正規起動の`frame-production-current-0148/`へ分離した。
後者は実nice19/j1/locked/offlineで固定referenceのビルドへ到達したが、127秒で
free-space-below-12GiBにより実exit4となった。source/snapshot比較/lockは各0、
所有stage groupは0byte、外側waitは4/recovery true。最終空き12581028KiBが下限未満で
postflightは実exit1、比較・consumer build・型/全gate成功ではない。
停止後は既存just clean実exit0でKLE自身のtargetだけ2671file/約1GiBを解放した。
KRR/他repoのcacheは触らず、root/oracle lockのSHA e82619c5…f9ecb / 82724ae7…9f48f
不変を再確認した。下限や検査条件を下げず、同じ容量条件で再buildを繰り返さない。

現行Linux Python全discoveryは`workspace-python-linux-current-20261022/run-4/`で
137件/56.142秒、just実exit0/外側exit0/postflight0、107入力の集合/hash前後一致。
nice19/直列、既存running VMでPythonだけを実行し、VM変更/Docker/Rust/KRR連絡はない。
旧run1/2は証跡採取wrapperの空行/自己path不備で無効、run3はhash preflight92で未起動。
run1の実行後wrapper変更・原bytes未保全もcorrection-record.txtへ訂正し、成功へ混ぜない。
native Macのgeneric Linux positiveとの不整合はこのLinux成功で閉じず、
docs/v0-1-0-runner-test-platform-design.mdの事前設計をreviewする。skip/範囲削減は未採用。

- [ ] `filename-filter-core`: 固定FilenameTab/SearchUtils/ShellLogicのsourceを解析した。
  comma-separated regex/partial invalid、invalid queryのpredicate無効化、tree順・無上限と
  本文検索との差を設計docへ固定した。core source6回帰と実collector10定義/1536行列を
  追加したがRust未実行。親が誤期待2件とRegex::escapeの存在しないAPIを修復した。
  glob化や空結果化を勝手に行わない。
- [ ] `filename-source-roots`: shell_logic/mod.rsとlogic.rsが明示rootにないことを検出した。
  mixed directory全体へ広げず、2fileと正確な呼出methodを要件/Universe/rootへ追加し、
  source span分類とSDK欠落拒否回帰を回収する。既存のcore4path回帰は維持する。
- [ ] `filename-host-cache`: High設計reviewでfilter評価が入力前、key保存が入力後という
  固定modalの世代差を検出した。同一snapshotへ簡略化せず、二段階filter snapshotと
  post-input keyを設計へ明示し、再review後にhostと39回帰定義を実装した。
  実装reviewで禁止unwrap_or_defaultとWindows native fixture不整合を検出して修復した。
  exact VS16付きstar/bare star/white starの追加回帰によりhostは40定義。実行前の修正である。
  外側workspace clearは明示methodへ分離した。連続frame回帰・型・AST/Clippyは未回収。
- [ ] `workspace-markdown-host`: 固定MdTabOpsの実更新条件、履歴上限10、結果上限50、
  同一key Submitの非再検索とrecent-term選択の強制再検索を設計に固定した。
  High事前reviewでP0/P1なし。shared host treeのfilename aliasesを維持し、実disk関数と
  core QueryHistoryへ接続したsourceと44回帰定義（Markdown42/shared tree2）を追加済み。
  High実装reviewでP0/P1なし。同一空keyの通常trigger非再検索を親が追加した。
  UI navigation stateをhostへ持ち込まず、実FS回帰・型・正式AST/Clippyを回収する。
- [ ] `workspace-oracle-guarded-producer`: 実Cargoのmetadata/build/exit/source前後からreceiptを
  作るproducerと外側guardとの接続を実装する。前reviewはPGID/nonce/deadlineの未伝達と
  nice19実測欠落をP1とした。一回限りのcontroller channelと開始gateを設計へ反映し、
  所有stage内の実装中。childless helperへCargoを渡さず、旧controller証跡を編集しない。
- [ ] `workspace-result-navigation`: 固定dispatchはMarkdown resultのbyte_rangeを捨て、
  path/lineだけをselect-and-jumpへ渡すことを確認した。既存dirty document再利用、
  filename exists gate対Markdown無gate、load失敗後のmodal close/view-mode/line scrollを
  docs/v0-1-0-workspace-result-navigation-design.mdへ固定した。単一host置換でbufferを捨てず、
  KUC LogicalRow/Centerとdocument registryの事前設計後に実装・実入力検証する。
- [ ] `workspace-text-document-registry`: loaded-only textのraw PathBuf lookup/挿入順と
  既存Rc host保持、新規I/O成功後だけ追加、filename exists gateを第一単位として設計した。
  独立High reviewで固定DocumentOps/実filesystem serviceまで再照合しP0/P1なし。
  未保存text/selection/revision/dirty/undo/redo/read_onlyを実FSと既存core操作で回収する。
  source初稿を追加後、redoが残る状態とreadonly再利用、実IO error詳細、失敗時の全state不変、
  明示tempFS cleanupの不足をHigh修復し、19回帰定義（Unix限定2/cleanup4）へ強化した。
  parentもsourceを照合し、fmt/diff0を回収したが、実Rust/AST/Clippyは未回収である。
  KUC UIやbinary/placeholder、modal/view-mode/jump完了へ読み替えない。
- [ ] `workspace-navigation-state-coordinator`: 事前設計をHigh親reviewし、根拠のない
  成功時status解除を削除、root再生成/scroll優先表を未承認候補へ戻した。
  非公開hostだけでregistry再利用、filename単一exists gate、失敗後のmodal closeと
  実activeのPreviewOnly→CodeOnly、0-based未消費line要求を実装する。
  typed errorを唯一の返却値に保持し、画像/binary/仮想pathは途中段階の明示拒否とする。
  sourceと19回帰定義を追加し、独立High reviewのP2三件（検査中のouter状態破壊、
  typed IO/全state観測不足、過大関数/逆Range表現）を修復した。最大167行/関数27行、
  fmt実0。実FSとdirty/undo/redo/read_onlyの回帰実行、型/AST/Clippyを回収するまで未完。
  KUC接続/行解決/frame消費/全file kind/全OSの最終DoDは維持する。
- [ ] `workspace-retained-root-input`: 文書別opaque KUC rootをapp hostが保持する案の公開
  signatureを調査した。現在rootの保持とUndo各時点のUI snapshot復元を区別し、再生成を
  唯一案としない。固定文書別cursor/history、global scroll reset、inactive IME/focus/drag、
  late batch/ACKとactivation epoch、同一Context入力排他を事前設計に列挙した。
  所有できることは動作互換の証拠ではなく、KUC #97不要/解決とは判定しない。
  最小実入力比較と公開契約の不足判定は未実施。KLEへUI stateや座標計算を持ち込まない。
- [ ] `workspace-text-registry-force-close`: 固定DocCloseOpsのremove後active indexは、
  削除位置より後を一般的に補正するものではない。active一致時だけsaturating減算し
  残り最終indexへclampする正確な状態遷移を事前設計へ記録した。
  非公開registryの明示force APIに限定して独立High review後に実装する。
  無効index/最後/全位置の期待表、残存Rc/編集状態と実disk不変、新規reopenを回収する。
  通常未保存確認やgroups/recently closed/pin/diagnostics/persistence/preview/epoch/KUC接続の
  完成を偽らず、これらは引き続き未完了とする。強制closeを通常UIへ直結しない。
  独立High設計reviewでP0/P1なし、sourceと5回帰定義（明示16通りの表を含む）を追加した。
  親は初稿のunwrap/expect、再利用時readonly変更の誤前提、readonly対象を閉じてしまう
  検査、過大関数を指摘し修復を回収した。残存readonlyへのclose後の実編集拒否も補強した。
  既存19定義を維持し新規各file114行以下/関数30行以下。fmt/diffのみでRust実行は未回収。
- [ ] `workspace-tab-metadata`: 固定toggle_pinの安定sortとraw active path維持、
  force close時のpin付き最近閉じた文書queue（重複維持/上限10）を非公開hostへ追加する。
  事前設計は`docs/v0-1-0-document-tab-metadata-design.md`。独立High設計reviewのP2二件
  （metadata checkpointとpin sort後close結合）を取り込み、sourceを実装した。
  既存24回帰を維持し14定義追加、Unix限定は合計3、最大160行/関数26行、対象fmt実0。
  親も固定挙動・明示16組合せ・重複queue・raw OsStr・既存Rc/history保持をsource照合した。
  `document-tab-metadata-implementation-20261022/`のsource review/verificationを回収済み。
  独立High最終source reviewもP0/P1/P2なし、26入力前後一致、対象fmt実0で回収した。
  `document-tab-metadata-final-review-20261022/`の最大file160/関数29はsource診断である。
  UI/通常Close/restore workflow/group/persistence/epochの完成と混同しない。
  全38定義の実FS/状態不変回帰、型/AST/strict Clippyは未実行で、機能完了にはしない。
- [ ] `workspace-restore-closed-text`: 固定restoreの先pop、load失敗時非rollback、
  Path equalityでの既存Rc再利用、保存されたpin代入、安定sort/実active path維持を
  非公開hostへ実装する。事前設計`docs/v0-1-0-document-restore-text-design.md`は
  独立High reviewでP0/P1なし。P2三件とP3の具体回帰をdoc/specへ反映してから、
  限定source実装をLuna Mediumへ移譲した。既存38回帰、typed二重path/source、
  failed→good→empty連続復元、全4pin組合せ、実FS/history/read_onlyを維持する。
  pop-onlyやtext単位をUI/通常Close/外側保存/preview/scroll/全file kind/実入力の
  完成にせず、型/実unit/AST/strict Clippyと後続結合を回収するまで未完とする。
  sourceを追加後、独立High最終reviewのP1二件（mutable参照、reopen後Rc誤比較）と
  P2五件（unused import、portable raw identity、pin降格、連続error/IO観測、初期状態）を
  修復した。旧38+新9=47定義を維持、最大158行/関数29、対象fmt実0。
  `document-restore-text-final-review-20261022/`の記録を親が読取照合した。
  Rust型/全47実FS unit/AST/strict Clippy/外側効果/実入力は未検証のままである。
- [ ] `workspace-document-bulk-close`: 固定process_tabsのother/all/right/leftを
  `docs/v0-1-0-document-bulk-close-design.md`へ先に固定し独立High設計review中。
  操作別pin保持、元順queue追加/逐次eviction、None/有効/範囲外active、
  範囲外leftの空残存Some(0)を通常のindex補正へ変えず、非公開hostだけに実装する。
  既存47回帰を維持しliteral oracle・全pin補足・実FS/Rc/history/read_onlyを追加する。
  独立High設計reviewのP1一/P2五を全採用。raw active直接比較、全16pin fixture、
  Path重複last/first、閉じた外部Rcも含む実history/readonly、削除/外部変更後の
  disk非依存、batch11件超のqueueを事前設計へ追加してからsource実装へ移譲した。
  2128入力は予定matrix件数であり、実行済みやtest定義数ではない。
  4 APIと13回帰定義のsourceを追加、旧47を維持して計60定義となった。
  親がpublic pin sort後のactive期待誤りを指摘し、固定D位置Some(1)とRight/Left期待を
  修復した。新規最大file177/関数25、対象fmt実0、独立最終High reviewへ引き渡した。
  Rust型/unit/正式AST/strict Clippyは未実行であり、機能完了にしない。
  外側group/workspace保存/preview cleanup/epoch/KUC入力/全OSは未完のまま保持する。
- [ ] `workspace-document-group-lifecycle`: 固定group handlerのrename/recolor/remove/
  ungroup/close/collapse/cleanupを、先に`docs/v0-1-0-document-group-lifecycle-design.md`
  へ固定した。lossy member照合、FIRST変更とALL削除、None/無効active、pinも閉じるqueue、
  emptyと非交差memberの差を維持する。UIはKUC、group値は独立非公開hostである。
  独立High設計review後に実装し、既存60registry定義保持、実FS/Rc/history/readonly、
  型/unit/AST/ClippyとKUC root/保存の結合を回収するまで未完了とする。
  create/add/clock/reorder/inline rename/persistence migrationも後続未完として残す。
  独立HighのP2六/P3一を全採用し、用途別同一性、registry child実装位置、
  slot/全Rc/実history/全group5field、close literal表、pin→close→二回restoreを固定した。
  Lunaの初稿sourceはENOSPCで未完。親がbare名と実pathの不一致、pin sort後の対象ずれ、
  queue最終10件とhistory/revision期待誤りを見つけ、Highへ限定修復を移譲した。
  既存60定義を維持し、未回収の型/unit/AST/Clippyをsource fmt成功で代替しない。
  fresh `group-host-runtime-full-gates-20261022`は既存guard同一で準備済み、
  unfiltered host package全testとstrict Clippy用であり、まだprepare/launchは行っていない。
  High修復で新30定義を整備し、旧60本文を含む47保存fileは接続宣言を除きbyte不変。
  16maskと非連続close、R5二回restore、queue10/一括12、実history/readonly、
  empty/invalid/duplicate/lossy/rawPath/削除後FSのsource回帰を追加した。
  対象24file fmt実0・前後hash一致、最大file173/関数30、AST/型/動作の証明ではない。
  独立最終Highはsource読取reviewのみで進め、親はsourceを固定してcore fresh frame2、
  続いてhost全件を既存guardで検証する。P0/P1や実検査失敗があれば修復しfresh再検証する。
  最終Highは全7操作/新30回帰にP0-P3なし、旧60定義/421assert保全を確認した。
  全host frame1は実4: loop11監視外側1秒の実124で安全停止、stage実wait143、
  postflight0/own group空/入力とlock不変。コンパイル途中でテスト成功ではない。
  guardを変えないfresh frame2はprepare14664実0、launch実2、初期free11,665,884KiBが
  下限12,582,912KiB未満のためCargo未起動。KRR preflight空、KRR操作やcache削除なし。
  両結果を回収してsource固定を解除し、下限緩和や同枠再試行をせず独立実装を継続する。
- [ ] `workspace-document-group-preparation`: 固定process_groupsのcreate/add準備順と
  state/documentのserde旧color互換・lossy member path置換を
  `docs/v0-1-0-document-group-preparation-design.md`へ先に固定した。
  unknown/demoでも除去/unpinが先行すること、FIRST Path同値だけunpin、sort/active不変、
  未open入力の重複/元順、空group削除条件、旧colorの明示hexに対する優先を踏襲する。
  独立High設計review後にhost childへ実装し、既存90定義を保持して検証する。
  clock/inline rename/save/open_multiple/実FS rename/KUC root/full family/公開は別未完とする。

hostの候補限定disk検索と14回帰はsource実装済み。初稿の禁止wildcard、不足import、
VS16 byte範囲(9..16→9..15)、全文snippet、OS依存error期待を親が指摘し修復した。
High source reviewでP0/P1なし、runtime/型/正式AST/Clippyは未完。
要求行の履歴参照を実3methodへ明示し、構文catalogがSDKの同methodを一意に指す1回帰も
追加したが未実行。意味分類・動作証拠は未解決のまま保持する。

oracleへhostを直接依存させる実験はKUC0.4.1/0.4.2競合で参照KDVを下げたため不採用。
既存manifest/adapter/lock476aへ完全復元し、実0とSHAを回収した。
`docs/v0-1-0-workspace-search-oracle-process-design.md`で2binary/2graph比較を先に設計し、
High reviewのrole/build来歴・strict wire・stream予算/cleanup指摘を反映した。
現在protocolと実binaryを実装中。新serde直接edgeだけを加えたroot e82619c5…f9ecb、
oracleは既存regex直接edgeも追加した82724ae7…9f48fへ更新した。
全package/無関係edge不変を構造比較済み、最新metadata再回収中。Rust実行は未検証。
公開rootへの汎用検索モーダル接続はKUC #99へ依頼済み。KUCを直接編集せず、
この外部依存をdisk検索・oracle・source検査・その他editor実装全体の停止理由にしない。

### 2026-10-22 の実行優先順位

最新回収: `host-format-clean-cache-gates-20261022` は実終了0、postflight0、
source/runner/lock照合一致、所有stage group空。core unit102、doctest37、
format preparation10、format document10、固定format reference7は全成功。
core/hostのall-targets/all-features strict Clippyも成功した。host全件・全workspace・
三OS実入力・履歴付きUI Formatの成功へは拡張しない。
Linux runner Pythonは`isolated-runner-linux-just-20261022/run-2`で52/52、skip0、
実0/46.662秒、支援19file+Justfile+公式hash検証just+wrapperの22入力が前後一致。
旧run-1の限定hash範囲や誤ったAlpine診断を正式証跡に流用しない。
requirement reference catalogは既存22+回帰7件を定義し、BOM/shebang原文offset、
`.rs:`境界、深いnestの修復を完了。コンパイル/実行は未検証。
両担当をclose/archive済み。次は`source-auth-isolated-probe-gates-20261022`で
AST・parity全件・整形2群・固定参照・parity/host Clippyを回収する。
KRR実build検出では自身のみyieldし、KRRへの停止依頼は行わない。

isolated-probe枠は実101/postflight0。正式ASTでcomment形式1件、nest深度2件を拒否。
source/runner/lock/snapshotは一致、所有stage group空、後続unit/Clippy未実行。
親がcommentをWHY形式にし、owner名追加とancestor証跡assertをprivate helperへ分離した。
期待値・検査範囲・除外は変更せず、rustfmt/diff-check成功。
次のfresh枠`source-auth-catalog-ast-repair-gates-20261022`で全七stageを再検証する。

依存のlive調査でpulldown-cmark0.13.5とmemmap2 0.9.12を取り込み、各registry crateも取得した。
更新後`cargo update --dry-run --verbose`は実0/変更0。残る6件の理由は、
KUC0.4.2がegui0.36を公開UI型に使うためegui/eframe0.37を単独導入しないこと、
crypto-common0.1.7のgeneric-array=0.14.7、proc-macro-crate2.0.2の
toml_datetime=0.6.3/toml_edit=0.20.2である。toml0.8.23の強制dry-runも
依存解決101で上記datetime制約を実確認した。更新で制約や品質gateは緩めない。
root manifest SHA256=34e4b788221a3c4d03e5c326822bbddd3b76f0b3e0d0f92c96ca717ede7264ef、
lock=4eeba0a987d3dea8b15bf0aa2998563e4e689c352678701bd3ab230f954cd633。
旧lockでのgreenは新依存の成功とは扱わず、fresh枠へcore全102件/doc37件を追加する。
検証待ちの独立修正として、成功した検索Next/Previousで保存失敗通知を解除する
設計147行の未充足をhost内で修正中。実tempFS+本物batchの回帰を追加し、
KUC選択復元/未回答の置換policy/画像IO設計には依存させない。

通知修正はsource実装済み。成功した検索移動だけを解除対象へ追加し、
本物のone-shot batchと実tempFSを使う`search_navigation_notice`7回帰を定義した。
Next/Previous成功、focus/scroll ack保持、同batch Save拒否rollback、stale文書/projection
拒否を検査する。system clipboard/Mockは使わない。親が通知解除と文書不変・dirty・
履歴・scroll要求の各assertを確認。rustfmt/diff-check成功、runtime/型は未検証。
fresh枠には既存七stageにcore unit/docと当該7回帰を加え、基準を下げず十stageで実行する。
容量12GiB未満を検出し、既存private `just clean-all`は実0まで回収。
空き11,921,208→30,000,348KiB。再生成cacheのみで、sourceや旧差分は削除しない。

catalog-ast-repair枠は実101/319秒/postflight0。AST正式2+補助1、更新依存でcore102、
doctest43（通常6+compile-fail37）は成功。parity全747は736pass/11fail/skip0。
11件は新catalog fixtureが相対`app/...`をSDK直下として読む共通準備不良で全件
`Git tree entry not found: app`。既存718回帰は全成功、新catalogの残る18回帰も成功。
後続6stage未実行。source/runner/lock/snapshot一致、owned group空。
fixtureはchecker-fixed ROOT_MANIFESTのfile_roots完全一致又はdirectory_rootsの正確な
component境界に属する全文pathのみ追加する設計へ修正する。alias全件は維持し、
相対参照はcatalog出現に残す。SDK欠落をcatch/skipせず、canonical欠落はhardErr。
製品validator、要件本文、alias、schema/flagsは緩めない。High担当が最小修正中。
並行してparity sourceだけをsnapshot対象外とする既存host専用枠を複製し、
更新依存と通知7回帰の実行を先に回収する。全source/AST/parity成功とは扱わない。

fixture修正は2fileに限定し、正規rootの厳密判定・相対原文保持・missing canonicalの
hardErrなど5回帰を追加した。親が通常commentをWHY形式へ、String patternをstrへ補正。
既存29件と製品validatorは変更せず、runtime未検証。
host専用枠は`host-notice-dependency-gates-20261022-retry2`でprepare0→launch101、
core102/doc43成功、host compileが新通知testのnested module pathをE0583で拒否。
実8stage中残り5未実行、postflight0、23Cargo入力とrootlock・source比較一致、所有group空。
親が実compilerの探索pathに照らし2箇所へ明示path属性を追加、rustfmt成功。
元host枠/retry1はprepare不成立で実検査成功として使わない。次はfresh全source十stage枠
`source-auth-catalog-fixture-repair-gates-20261022`でAST/parity全件/通知7件まで回収する。
FloemのGit HEADもlive1351ffb162faeb8be983f1301d718a0d5fb59c27で現pinと同じことを確認した。

catalog-fixture-repair枠は実101/268秒/postflight0。正式AST2+補助1、core102/doc43、
parity752/752（189.97秒、skip0）、整形準備10/実保存10/固定reference7が成功。
parity strict Clippyは3つの複雑な戻り型とtest clone1件を拒否し、通知7件とhost Clippyは
未実行。全source/runner/lock比較一致、owned group空。修正後の4fileは意味名の型aliasと
std::slice::from_refだけで値・制御・期待値を変更しない。担当のfmtはedition指定漏れで
失敗したため、親がedition2024/対象4fileで整形し実0を回収した。担当close/archive済み。
次のfresh枠`source-auth-clippy-types-gates-20261022`は全十stageを保持し、Clippyを
全件unitより前へ配置する。全workspace fmt-checkも追加し、11stage・同じresource上限で検査する。

clippy-types枠はprepare0→launch4/39秒/postflight0。fmt-check、正式AST2+補助1、
parity strict Clippyは成功。host Clippy中にKRR cargo/rustcのrelease buildを検知し、
自分のstageのみTERM/回収した。後続unit/通知7回帰は未実行、所有group空、
全snapshot/runner/lock照合一致。KRRには連絡・signal・設定変更をしていない。
以後はコード/設計と軽量依存整合を先行し、KRR実build中にRust検査を再試行しない。
rootのpulldown0.13.5を参照するstandalone oracle3本のlockが0.13.4のままと確認した。
各lockだけをofflineで整合させ、historical egui等の固定版を総更新しない。
この整合後はmetadata/provenanceと該当oracleの実検査も再取得する。
crates.ioのv0.1.0照会はHTTP403で確認不能（未公開の証明ではない）。GitHub Releaseはnot found。

3oracleのoffline解決は実0。最初に余計なdiplomat-runtime0.16.1→0.16.0が発生したため、
親が検出して同0.16.1へofflineで戻し実0を回収した。3lockはuntrackedでgit diff空が
不変の証拠にならない。親はTOML構造を検査し、更新したpulldownのversion/checksum2fieldを
メモリ内で旧値へ戻したhashを直前formal source.sha256と照合し、3本全て完全一致した。
根拠`oracle-lock-sync-20261022/reverse-hash-audit.json`（実0）。これで余分なpkg変更は残らない。
authoring0a816aab…399ab/history a2739caf…e5f8/locked c5ae1f74…2577、root4eeb…633不変。
後続のworkspace差分testがtempfileを直接dev依存へ追加する際は再解決・再照合する。

workspace本文検索は設計docとcomponent specを固定し、High独立review P0/P1なしを回収。
core初稿で親が禁止unwrap、unsupported lookaheadを有効扱いする期待、allow位置誤り、
group化を識別できない弱い回帰を発見し、High担当へ同範囲の修復を移譲した。
公開coreのUI/FSなし契約は維持。別担当が既存fixed oracleへ実tempFS差分testを実装中。
いずれもsource-onlyで、runtime/型/正式品質gateの成功はまだない。

- [ ] `isolated-linux-lifecycle`: High readonly設計で、SSH終了だけではguest/daemon回収に
  ならないこと、外側2秒TERM/KILLと内側15秒CID登録、build daemon所有、guest cache予算、
  実workload niceの未検証を確認した。Docker実行やDarwin guard迂回はまだ行わない。
  KRRへの停止依頼やVM停止・global pruneは使わない。次の設計はlease失効で新phase開始を
  禁じるguest監督、CID/image/endpoint/nonce照合後create/start分離、所有builderと実workerの
  取消し・不存在検査、host/guest資源証拠を同一runへ結合する。実Dockerの切断/遅延/誤identity
  負例が通るまでfull unit/pre-push成功と扱わない。まだ方式詳細と独立設計reviewが必要。
- [ ] `workspace-search-functional-preparation`: 検証待ちに依存しない次の実機能候補として
  既存workspace Markdown searchの固定sourceとKLE実装をreadonly比較中。UI=KUC、再利用検索
  =core、FS/path/document状態=非公開hostを維持し、単体置換policy/画像IO/opaque履歴には
  依存しない最小単位の要件・エラー契約・回帰・DoR/DoDを確定してから実装する。

追加SDK補助入力の親確認で、lock回帰のfixture型、禁止expect、同名変数、scope test import、
非test buildのunused aliasを修正した。fixture lock pathは実captureと同じ
`provenance/external-ui/KatanA-Cargo.lock`へ一致させ、本文も固定SDKから取得する。
旧workerは全員close/archive済み。現在は独立readonly reviewer Russellが補助認証を確認中。
次のfresh同6stage枠は`tmp/acceptance/source-auth-aux-sdk-gates-20261022/`。
metadataとfmtだけを非buildとして区別し、KRRの実build/test/compiler検出では引き続きKLE自身がyieldする。
600秒/12GiB/+6GiB/単一job/offline、全件検査とsnapshot照合は維持。新コードの実行合格はまだない。

aux-sdk枠はprepare実0→launch実4/128秒/postflight0。AST正式2+補助1はpass、
parity compile中にcontext helperの誤import2箇所とdirectory testの誤root参照を検出し、
KRRの実cargo/rustc（PID73326/73486）検出で自身のstageだけを回収した。
全件unit未実行、Format/reference/Clippyも未実行。source/runner/lockとsnapshot比較は一致し、
owned groupは空。target0→1,185,152/free27,661,172→25,686,328KiB。
親が3参照を修正し、改変object fixtureはreadonly objectを所有fixture内だけ置換してから
checksum拒否へ到達するよう補正した。KRRを止めずsource-only実装を続ける。

- [ ] `format-document-io`: 独立High設計review後、非公開hostへFormatDocumentの実file所有・
  prepare/candidate同一borrow・本文先行確定・保存失敗dirty/旧baseline保持・明示retryを追加。
  親がResult/Outcomeの型誤り、readonly負例、wildcard import、CRLF/逆選択の期待を補正し、
  実readonly file/不正UTF-8選択も定義した。High source reviewでP0/P1なし。
  保存・型・新回帰の実行結果は未回収。既存UIのFormatはdisabledのまま、履歴完了とはしない。
- [ ] `anchor-impl-owner`: AST元spanからtrait/negative impl/型引数を含む構文ownerを保持。
  generic未解決を維持し、同名別traitの有効nodeへ置換する整合性負例も追加した。
  High source reviewでP0/P1なし。意味参照catalogや要件resolvedへの昇格は未実装。
  次のfresh七stage枠`tmp/acceptance/source-auth-format-document-gates-20261022/`へ、
  既存六stageを残したまま実FormatDocument回帰を追加。source freeze前、実行合格はない。
- [ ] `linux-owned-process-runtime`: 既存Linux guestで実OSのowned-process全28件を検査し、
  25pass/1fail/2error/skip0・実1/38秒。acquisitionのtrapログpathとvalidation実exitの
  test設定誤りをHigh担当が実traceで調査中。Darwin guard/子孫/lock保護は弱めない。
  原ログは`tmp/acceptance/owned-process-linux-20261022/unittest.log`、全unit/Docker成功ではない。
  修復後の実Linux同28件はskipなし28/28を2回・実0（40.585/39.592秒）で回収した。
  `owned-process-linux-repair-20261022/repaired-01.log`と`repaired-02.log`が証拠。
  親もbeforeとの差分を確認し、trapの関数内$2変化によるlock内ログ混入だけの修正と、
  実helperの1/argparseの2を両方厳格比較する追加と確認した。製品5fileはhash不変。
  担当はgpt-6.1-sol/highを明示して起動し、終了後close/archive済み。
  Linux限定の回帰成功であり、Darwin/Windows/実Docker/全unitは未完として保持する。

七stage枠format-documentは実101/13秒/postflight0。正式AST2+補助1pass、parity compileが
新owner helperの旧syn API tuple形状だけを拒否した。導入済みsyn3.0.9の元定義を確認し、
trait_の二要素tupleとmodifiers.polarityへ補正。unit/Format/Clippy未実行、source/runner/lock一致、
owned group空。target1,184,396→1,213,920/free19,643,944→19,507,924KiB。
次はfresh `source-auth-owner-syn3-gates-20261022/`で同七stageを再実行する。

syn3枠は実101/153秒/postflight0。AST正式2+補助1pass、全718 unitは
698pass/20fail/ignored0/filtered0（123.39秒）。新locale/owner/candidate差替えや上限回帰はpass。
20failは新external lock fixtureのcanonical順序/ステージ移動17件と、SDK tree writerが
未sortのfixture/埋込みNULを生成前拒否した3件。製品validator/上限を緩めず、
fixtureをSDKのOrdでsortし、NULはSDKで正常encodeしたtreeへ明示byte改変を加え、
製品readerの拒否をassertする。root evidenceは正規順序へ配置し、staging時も
path書換え後に再sort/fingerprint更新、旧raw provenanceと正規lockの双方を移す。
親はworkerの不要な再帰merge（directory二重削除を含む）を不採用とし、既存renameと
未存在parentのcreate_dir、正規lock一件のrenameに限定した。source/runner/lock一致、
owned group空。target1,213,920→1,544,104/free18,917,008→17,796,328KiB。
次のfresh枠は`source-auth-fixture-layout-gates-20261022/`、既存七stageは不変。

fixture-layout枠は実101/161秒/postflight0。正式AST2+補助1pass、全718 unitは
717pass/1fail/ignored0/filtered0（142.99秒）。上記20件中19件の失敗は解消した。
残る負例は同じEvidenceRef全体の複製によりcapture ID重複が先に拒否されたため、
capture IDだけ別にしてpath重複へ到達するfixtureへ補正。拒否期待やvalidatorは変更しない。
不要なOk/?と固定長Vecも型/値を変えず整理した。source/runner/lock一致、owned group空。
target1,544,104→1,806,712/free16,742,548→16,406,816KiB。
fresh `source-auth-lock-duplicate-gates-20261022/`で同七stageを続ける。

lock-duplicate枠はprepare実0、preflight deadline生成の1秒上限で実124→launch2。
KRR cargo/rustc scanは空、Cargo/test未開始、初回容量測定にも未到達。
製品の新たなテスト失敗ではない。同じ上限を延長せずbootstrapの分離を調べ、
その間は下記の独立実装を進める。直前の全718件は717pass/重複path負例1failで、
fixture補正後のruntimeはまだ未回収。
- [ ] `requirement-reference-catalog`: 独立High設計reviewのP1三件を反映し、
  全出現/構造化ancestor/impl全文脈/固定SDKからの独立再構築を別診断CLIへ接続する。
  同一file型宣言/lifetime-onlyでの一意化やsemantic resolvedへの昇格は禁止。
  旧inventoryの::未分類、branch/route/behaviorと公開gateは維持する。
  低負荷担当の初稿は契約不足（全出現/全span、正規path/owner選別、入力認証/排他出力）で
  親が不採用とし、gpt-6.1-sol/high担当へ同じ範囲の修復を引き継いだ。現在generation.rsも
  未成立のためparity全体の型合格はなく、未完を完了へ変更しない。

独立検証として`tmp/acceptance/host-format-scoped-gates-20261022/`を追加する。
core全unit/全doctest、Format preparation/document、固定KML比較、core/host strictClippyの七stage。
編集中のtools/katana-parity-checkのRust sourceだけをsnapshotから明示除外するが、
そのCargo.tomlを含む全17manifestとrootlockは別途固定する。host/core/adapter/formatterと
その他のsourceは不変照合する。これらのtargetはparity crateをbuildせず、全体AST/718 unitや
release gateの代用ではない。要件catalogの担当にはparity source以外の変更を禁止した。
1秒/600秒/12GiB/+6GiBは維持し、Python probeだけ-I/-Sで外部設定から隔離する。
通常5/nice19 5回の1秒起動と実PYTHONPATH毒入れの97→隔離0を別folderで検証済みだが、
過去124の根本原因確定や全controller成功とはしない。

host-scoped枠はprepare実0、隔離deadlineと初回sampleは成功したが、free5,805,112KiBが
12GiB未満のためlaunch2でCargo開始前拒否。KRR Rust preflight scanは空だった。
承認済みprivateの`just clean-all`を実施し、active guardの拒否を維持して実1で全結果回収。
一部キャッシュは解放されたがcleanup全成功とはしない。復旧後dfはfree22,369,676KiB。
事実は`tmp/acceptance/cleanup-result-20261022.json`へ記録した。
fresh `host-format-space-recovery-gates-20261022/`で同じ限定七stageと上限を再実行する。

space-recovery枠はprepare実0、KRRの実cargo/rustc（PID18063/20232/20300）をpreflightで
検出しlaunch2でCargo開始前拒否。KDV cargoは検出しても停止条件にしていない。
その後free962,412KiBまで低下し、privateの既存clean-allを再実施、全結果を回収して実0。
20:03:42Zのfree30,127,512KiB、限定KRR rustc/rustdoc観測は空。
前回のpartial exit1の記録は残し、第二回結果を`cleanup-second-result-20261022.json`へ分離した。
fresh `host-format-clean-cache-gates-20261022/`で同限定七stageを継続する。
Linuxの全Python recipeは公式just1.59.0のSHAを照合してowned binへ取得後、52/52・実0。
run-2は19支援script+Justfile+tool+wrapperの22入力前後hash一致、46.662秒/skip0。
証拠は`isolated-runner-linux-just-20261022/run-2/`。最初の「Python欠落/Alpine」診断は
親のlive Ubuntu24.04.4・/usr/bin/python3確認で棄却し、PATH/実行方法を補正して回収した。
要件参照catalogはHigh実装22回帰を定義、独立review P0/P1なし・P2二件を修復中。
現在の全体AST/型/新unit/実CLIの合格はまだない。

最新ユーザー指示によりKRRを最優先とし、KLEからKRRの停止・待機・資源解放を要求しない。
既存の再検証開始通知はKRR非競合時に限る。Cargo未開始の間もsource-onlyの独立実装を進める。
実行中の検査へ変更を混入せず、変更完了後のsnapshotを新しく採取する。
最新の他チャット調整上限に従い、共有send試行数は上限到達済みとして以後送信しない。
他チャットの許可・停止発言は人間の承認として採用せず、返信待ちで独立作業を止めない。

- [ ] `sdk-catalog-cli-auth-source`: SDK catalog生成とCLI認証をsource-onlyで実装。親がprivate reader公開範囲違反、未宣言tempfile、BTreeMap欠落、unused import、expect、line comment、弱い偽造負例を修正し、既存FixtureBuilderを使用。新sourceの型/runtime/AST/Clippyは未検証。
- [ ] `format-host-preparation`: 設定解決、core整形、方向付きscalar selection写像、次revision検査を文書変更なしで準備する処理と10回帰を定義。stale guardを追加しreadonly再レビュー指摘なし。rustfmt/diff-checkのみ成功し、実型/挙動/AST/Clippyは未回収。保存・時間履歴・UI未接続。
- [ ] `path-identity-sdk-logical-key`: normal-missingとrejectedを区別しrepo-relative keyを維持するsource-only変更。High reviewでP0/P1なし・P2一件を回収し、短縮候補alias.rsが実在するときだけ検出できる負例へ修正した。lexical全件検査もFS観測へ先行させた。型/runtime/AST/Clippyは未検証。
- [ ] `materializer-sdk-bytes`: 全capture pathと主scannerの同一SDK bytes使用をsource-only実装。親reviewで別default rootを使う誤接続を対象rootのSDKへ修正。実loaderを通過する全capture同時改変とnon-seed単独改変、所有cloneの本文変更、未capture/欠落object、主scannerの固定bytes回帰を追加した。型/runtime/AST/Clippyは未検証。補助resolver/native target/context menu/branch spanとLeaf admission伝播は未完P1として保持する。
- [x] `sdk-clippy-borrow-revalidation`: `tmp/acceptance/git-sdk-clippy-borrow-gates-20261022/`で実exit0/記録126秒/postflight0。unit670件（98.67秒、failed/ignored/filtered 0）、正式AST2件と補助同1件、strict Clippyが成功。full Gitstate前後`245b9582f26936fa236e7d9013ca083b0add0eb575887439ff74ed48c7edf892`、source/runner/rootlock前後一致、初target1,895,956/free29,992,088→終1,990,852/free29,817,572KiB、ownerPGID47167終了後と限定Rust scan空。nice19/j1/offline1.99.1、KRR停止要求なし。Issue20コメント6320796478へlocalgreenを記録し、未push/未統合なのでOPENを維持。MSRV/三OS/全機能公開合格へ拡張しない。
- [x] `hook-wiring-revalidation`: `tmp/acceptance/hook-wiring-20261022/result.log`で実Lefthookと一時Git repositoryを使う3回帰が4.044秒・exit0、skip/failなし。dirty/no-file-update push、空pre-push入力のdirty優先拒否、commit-msgの拒否/受理を検証した。rootのcommit/pushや全pre-push gate成功ではない。
- [x] `governance-policy-revalidation`: `tmp/acceptance/governance-policy-20261022/result.log`で既存policy/cleanup-policy全27件が5.560秒・exit0、skip/failなし。lockfile-onlyのKatanA依存採用と自workspace版更新の区別を含む。実公開後のcleanupやremote branch削除を実行した証拠ではない。

最新完了fresh枠は`tmp/acceptance/git-sdk-clippy-borrow-gates-20261022/`で、SDK reader基礎3stageのみの成功証拠。
2026-10-22追加観測: depthfix枠はworkerがKDV buildを誤って停止条件にしprepareへSIGINTを送ったため実130・未prepare/未launchだった。KDVをblockerとしない。親実行depthfix2枠は正式AST2+補助1pass後、parityのcompile中にloop-33-budgetのPython起動前で1秒probeが実124、全体exit4/78秒/postflight0で自己中断した。600秒stage期限の満了、KRR検出、容量不足、製品test失敗ではない。source/runner/rootlock前後一致、所有stage group空、target458,688→1,068,940/free28,214,996→26,885,400KiB。後続test/Clippyは未完了として保持する。
- [ ] `leaf-sdk-release-admission`: 独立設計reviewを回収しsource-anchor designへ固定しsource-only実装。artifact-onlyのKleRelease/Full入口で既存SdkSourceRootを直接使い、anchorsとbranch scopes全fileを認証する。親がprivate module直接参照、旧整合性error収集の欠落、revision検査迂回を是正指示し、各修正を確認した。alias外branchless本文と全hashを整合させた拒否、正例、NotCaptured、Rc区別を定義した。親がテスト登録漏れ・誤診断名・一時fixture回収を修正しanchor正例も追加。High sourceレビューと実型/AST/test/Clippyは未回収。
新枠`tmp/acceptance/sdk-leaf-admission-gates-20261022/`は未prepare。冗長なloopごとのremainingプロセスだけを除去し、GNU timeoutの600秒stage期限、各sampleのmonotonic期限検査/1秒上限、12GiB/+6GiB、KRRのみで自己yieldする条件は維持した。bash-n/ShellCheckはpass、実動は未検証。Rust1.95.0 minimalを実exit0で導入したが、MSRV検査成功とは記録しない。
同枠はその後prepare実0、launchはpreflightでKRR cargo PID89971/PGID89922のcwdを確認し実2で開始前拒否。KLE Cargoは未開始で、KRRへのsignal/停止要求はない。Leaf実装の独立High source reviewはP0/P1/P2指摘なし、実行検査未完了。
- [ ] `branch-sdk-reader`: 公開materializerのbranch抽出をActualReferenceBindingへ必須接続し、診断/fixtureのFS readerと入口を区別。実owned clone3fileのscan、非空branch、改変後のFS span拒否/SDK catalog一致を定義。親がPartialEq不在とError型の疑義を照会しJSON全体比較を確認した。rustfmt/diff-checkのみ成功、実型/test/AST/Clippyは未実行。
- [ ] `isolated-sdk-reference-path`: Dockerのsanitized seedとSDK既定pathを`/katana`へ揃え、entrypoint/read-only/seed検査とrelease gate契約も追従。旧`/katana-reference`契約を拒否する回帰を定義。bash-n、正規source追従条件のShellCheck `-x -P SCRIPTDIR`（launcher/support）、entrypoint単独とdiff-checkは成功。Docker29.2.1 server利用可能を確認したが、image build/全unit/Docker実動は未実行。
上記を含む次の同6stage枠は`tmp/acceptance/source-auth-reader-gates-20261022/`を新規に使う。KRR優先、600秒/12GiB/+6GiB/単一job/offlineと自己yieldを維持する。
同枠は実101/24秒/postflight0。正式AST2+補助1pass後、追加validator_mode/sdk_authority.rsのprivate scope_evidence参照でE0603となりunit実行前に拒否した。親が既存branch_catalog::BranchScopeEvidence再exportへ一行補正し、公開範囲は変更していない。full Gitstate前後`5f9c820f96b6a791347f12e83042e497899ef06d0f2cb43fd077cc57e405b54e`、source/runner/rootlock一致、所有group空、target1,067,920→1,214,052/free24,127,964→23,635,008KiB。新しい`tmp/acceptance/source-auth-visibilityfix-gates-20261022/`で同6stageを再実行する。前回の1秒remaining probe問題は今回は再発していないが、全600秒controllerの成功とはしない。
visibilityfix枠は実101/158秒/postflight0。AST2+補助1pass、parity全699件は697pass/2fail/0ignored/filtered（126.42秒）。SDK Catalog/Leaf/全capture改変/主scanner/branch readerの追加回帰はpassしたが、後続Format/formatter/Clippyは未実行。mount負例の広いreplaceがtool名まで変更して別stageで拒否される点と、非UTF-8名をmacOS FSへ作ろうとする前処理のos error92を検出した。親が前者を3境界の限定mutation＋fetch保持確認へ、後者をFS作成なしのlexical拒否理由の厳密照合へ修正した。対象/期待条件/製品コードを緩めていない。source/runner/rootlock前後一致、所有group空、target1,214,052→1,542,496/free23,469,444→17,183,168KiB。
次の同6stage再検証は`tmp/acceptance/source-auth-regressionfix-gates-20261022/`の新snapshotで行う。
regressionfix枠は実4/70秒/postflight0で自己yieldした。修正したmount/non-UTF-8の両回帰は実passだが、全699件は途中終了143のため成功扱いにしない。停止元はforeign-rust-latest.txtにあるKRR向け`cargo metadata --no-deps --format-version 1 --manifest-path .../katana-render-runtime/Cargo.toml`であり、KDVのcargo testは別観測で停止元ではない。target1,542,496→1,752,476KiB/free14,621,572→18,873,672KiB、source/runner/rootlock前後一致/所有group空。workerのtarget18GiBとの報告は誤読として採用しない。
次の`tmp/acceptance/source-auth-metadata-guard-gates-20261022/`ではcargo metadataだけをbuild分類から除き、実Rustc/rustdocと他のKRR cargo build/testの自己yield、600秒/12GiB/+6GiBと全製品ゲートは維持する。前runは改変せず、同じsourceに新snapshotを採る。
metadata-guard枠はworkerがprepareの実完了を回収せずlaunchし実2/未検査となった。prepare.completeは後で生成されたが、prepareの実exitは未回収のため成功証拠にはしない。検証を再試行できるよう旧dirを改変せず、以後の開始/回収は親が直列管理する。単なる30秒yieldや他repoの観測を検査完了/失敗へ誤読しない。新しい`tmp/acceptance/source-auth-parent-owned-gates-20261022/`を使う。
parent-owned枠は親がprepare実0とlaunch実4/8秒/postflight0を回収。loop-2のPython sample起動が外側1秒で124となり、du/df記録生成前に自己中断した。直前duは実0.064秒、1回のCLI観測ではshim経由Python起動0.794秒に対し同じPython3.14.3本体は0.016秒だった。これを恒久的な性能保証とせず、次枠では実体binのPATH固定だけで起動重複を除去する。1秒sample/600秒/12GiB/+6GiBも製品gateも延長しない。source/runner/rootlock前後一致、fullGitstate`8aea05302198ede0509653b9032e8cbd9f7ea67635b8f472c4f444b1a55cdabb`、所有group空、target1,752,476KiB不変/free16,437,264→14,238,348KiB。次は`tmp/acceptance/source-auth-direct-python-gates-20261022/`で回収する。
direct-python枠では親自身も、write_stdinがsession_idを返す実行中状態でlaunchを連続呼出しし、実2で拒否された。prepareの実0はその後回収したが、製品検査は未実行であり旧dirは保持する。再発防止として次枠`tmp/acceptance/source-auth-atomic-start-gates-20261022/`は同一orchestrator script内でprepareのsessionを実終了まで回収し、exit_code===0の条件分岐の中だけでlaunchする。各実行中結果を完了と推測せず、launch結果も全sessionを回収する。制約や検査範囲は変更しない。
atomic-start枠はこの順序でprepare0→launch4/15秒/postflight0を実回収した。KRR cwdのcargo fmt --all -- --check（PID46780/PGID45880）を検出して自己yieldしており、Rust compile/test開始の証拠ではない。KLEのASTもcompile途中143で、後続は未実行。source/runner/rootlock前後一致/所有group空、target0→66,108/free15,796,008→15,696,284KiB。初期target0は実観測であり、他者のcleanupを止めたりcache保全を要求しない。metadataに加えfmtの扱いも次のcontrollerで区別するが、製品gateは緩めない。
- [ ] `sdk-aux-directory`: High設計reviewのP1三件をsource-anchor designへ反映しSDK列挙をsource-only実装。親reviewでprivate commit fieldへのアクセス、集合上限前の全entry収集、sort欠落、key上限前のname複製を検出し修正workerへ委譲中。別workerがSDK生成owned fixtureと集合/不正mode/checksum/境界/実locale回帰を定義中。Sparkは現toolでUnknown model、許可された6Luna/mediumへfallbackした。native/context/branch-scope/external UIの補助reader移行と実gateは未完了。
その後のFormat10回帰、Catalog接続、path identity、materializer差分の成功証拠にはしない。
続く`tmp/acceptance/sdk-catalog-format-gates-20261022/`は実101/53秒/postflight0。正式ASTのworkspace境界はpassしたが、path_resolution.rs:68のnesting-depth 4/上限3で標準ruleが失敗した。後続5stageは未実行、source/runner/rootlock前後一致、所有stage group終了、free29,720,368→29,215,556KiB。ルールを緩めず重複候補追加処理を分離し、新しい`tmp/acceptance/sdk-catalog-format-depthfix-20261022/`で同範囲を再検証する。
予定6 stages: 正式AST、parity全件、format10限定、旧formatter reference、Clippy parity、Clippy host。
nice19/j1/offline Rust1.99.1/600秒/12GiB/+6GiB/rootlock固定。foreign Rust検出時に自身だけyieldする
controllerはbash -n/shellcheck pass、runtime未検証。KRRのRustを検出した場合にKLE自身だけを中断し、他repoの停止や許可を求めない。
容量不足後にユーザー指定のprivate直下clean-allを実行したが、KRRの既存review lockで該当cleanは拒否され、全体exit1だった。保護を迂回せず、他の再生成cache整理後の空き29,726,264KiBを確認した。全cleanup成功とは報告しない。
KRR優先を維持し停止要求・他chat送信をしない。以下の既存9stage成功はSDK追加前の結果である。

- [x] `reference-op-ref-scoped-gates`: `tmp/acceptance/reference-op-ref-gates-20261021/`の記録上136秒・exit0/postflight0で既存9stageを完走。正式AST 2+補助1、core102 unit/43 doctest、固定history29/互換history28、parity649、strict Clippy 4対象が全pass。source31 snapshot`b56c85a368346e111b56403bc83b0d7d17622bc3ea815ae86773710550839f95`、full Gitstate`c77d4929c7d5490dd576a899c8d86f60d6771cb45b3b37233c2f023afa63d5b3`、runner前後一致を回収した。initial target2,761,220/free26,776,492→final target2,846,388/free26,604,480KiB、du/df実0、限定Rust/group空。owner PID/PGID49650はcontroller traceに記録したが、追加FD観測は終了後だったため実行中FDの証明にはしない。全workspace・全機能・実OS入力・媒体・公開の合格ではない。
- [x] `monitor-phase-scoped-gates`: 新しい専用観測helperを製品/既存実行dirから分離し、source-only reviewでskip placeholder・fixture自己上書き・nested child未回収・識別子fallbackを修正した。旧12 componentと新7 CLI/protocol単体の実19件が1.471秒・0 skip/fail、wrapper0/post0。同じ小枠の別real remaining CLI一回は実0で、同PIDの9 phase行をraw保存した。controllerの非0数値/空不正拒否全経路、全子孫不存在、前回124の原因解明はこの結果へ含めない。
- [ ] `independent-git-object-authority`: 参照先の意味認証へ進む前に、artifact自身と独立した固定Git object authorityを実装する。Gitのobject formatを手書きせず、既存SDKの最小featureでlocal読み取りに限定する。固定commit→tree→blobのchecksum chain、symlink/submodule/別path/replace等の拒否、lockとsourceの同時改変拒否を検証する。UI/host CRUDへSDKを持ち込まず、isolated runner全体のSDK移行やDocker方針とは切り離す。最初の実装範囲と受入条件はsource-anchor designで固定し、独立review後に着手する。
- [/] `git-object-authority-source-review`: 非公開parity tool内へlow-level gix-odb/object/hashの最小sha1依存とprivate readerを追加した。固定commit/tree/blobのchecksum・全tree decode・対象名重複/mode拒否・検証済みbytes所有・256MiB上限・bounded checkout比較・control redirection拒否のsourceを独立High reviewした。型推論が曖昧なtree名比較の指摘は最小修正した。初期callerは固定Cargo.lockの比較だけであり、catalog全件・T2/T3・同時改変拒否は未完成。新SDKのlock解決・コンパイル・unit/AST/Clippyは未実行、過去9stage greenへ加算しない。workerはclose/archive済み。
- [ ] `owned-pack-fixture`: 既存GitPython由来packの埋込データ権利は確認できないため採用しない。独自の日本語・正確VS16 starを含む本文から、SHA確認済みDulwich wheelでSDK生成した（次項）。ASCII hex IDとraw checksumの長さの取り違えは実行前の親reviewで修正した。Rust readerのdelta数・本文一致を実検証するまでは、この全体項目やpack/delta経路を成功扱いにしない。
- [x] `owned-pack-generation`: 上記の生成段階のみ、KUCからの専用非Cargo小枠開始通知後に一回実行してexit0。`tmp/acceptance/git-object-authority-design-20261021/owned-fixture-execution.json`は実0.284743791秒・4file計2922bytes・初free3,366,764,544/終3,366,621,184bytes・入力4hash前後一致を記録した。各file256KiB/合計1MiB上限、30秒hardlimit、PID17096/PGID17093の終了後観測空を確認。Cargo/network/pip/Git child/cleanup/retryなし。pack SHA`2501812b8850faa92f55716fe323debf30a499eda557d3ce5d7103f06a6809d4`、idx SHA`1b610783b55e89eae49a3bb5a1d8c51ecfd6adfde0cf8b0904d846824ce8426f`。生成成功だけであり、delta有無・reader動作は未検証のまま保持する。
- [/] `packed-reader-source`: 自作PACK/IDXを生成元SHA一致でfixture化し、固定commitから独立UTF-8本文を読む正例、両blobのpacked由来と少なくとも一方のdelta数、空化したpackの拒否を定義した。親reviewでexpectを理由付きResultへ修正。Rust 2024の親formatter検査は一度失敗したため旧ログを保持し、editionを揃えて整形後の再検査exit0を`test`成功とは区別して回収した。全対象fileは200行以内。新Cargo/実テストは未実行。
- [ ] `catalog-sdk-attachment`: 独立High reviewで、現catalogの相互整合性だけでは同時改変を拒否できないP1とnative git show残存を確認した。次の狭い接続範囲はsource-anchor designに固定。先行SDKの実検証後、固定SDK bytesを生成・CLI検証の両入口へ必須接続する。ActualReferenceVerifierとLeaf release入口のauthority伝播、source-universe完全性・T2/T3・branch分類をこの小単位で閉じない。

- [x] `cleanup-sync-real-git-regression`: `tmp/acceptance/cleanup-sync-case-20261021/`の専用非Cargo枠で実Git回帰1件を実行し、outer exit0・unittest 1/1 passを回収。同期前の追跡refを旧commit Aへ戻しtagを除去してから、実sync後に新commit Bとtag Bの完全一致を要求するため、no-opでは通らない。source4/runner2 SHA前後一致、root HEAD/ref不変、PID/PGID23912の終了後group空。wrapper実0.826秒、初free675,504,128→終675,332,096bytes。7標本のallocated最大90,112bytesは標本値でありpeak保証ではない。一標本のfresh計測はENOENTを2回記録して3回目に成功し、古い値へのfallbackはない。PR push/reply/resolve、全cleanup、公開は未完了。KDVへ結果と枠返却を通知し受領済み。SDK metadata AのHOLD/12GiB条件は変更しない。

- [/] `sdk-metadata-first-attempt`: 2026-10-22 JST、資源解放通知後に`git-sdk-metadata-gates-20261021/`を一回開始し実exit2。prepareとRust空/lock一致のpreflightは成功したが、600秒固定helperへ120秒を渡すKLE controllerの誤りでdeadline生成が実1となった。Cargo/metadata/verifier unit/du/dfは未開始、stage childも起動していない。root lock SHA`30aa72667a360eb609bcbeb2ea057ed49756364f4fe06a07807c5219e66deadb`不変。旧dirは保持し、600秒helperや120秒上限を緩めず、fresh controllerで修正して別の一回枠を調整する。
- [/] `format-host-commit-boundary`: host sourceからclone-batch/保存/履歴の境界を照合し、設計書にFormat固有の本文確定→保存確定→checkpoint順序と段階別回帰を追加した。KUC #97待ちはopaque UI履歴契約であり設定・変換・保存全体の停止条件ではない。現hostの即時transaction履歴と時間履歴の差は未接続で、Formatを有効化したり合格扱いにはしていない。限定source調査workerはclose/archive済み。

- [/] `sdk-metadata-deadlinefix`: 2026-10-22 JST、修正fresh枠`git-sdk-metadata-deadlinefix-20261022/`は実exit1/記録12秒/postflight0。verifier unit2件pass（0.033秒）、metadata resolve/locked成功、root lockはSHA`1914ac253683e2077baa375b6cd622cb8ba1882b75153a6aabe7bcf94f877fe6`で固定された。registry SDK3+gix-packの版/checksum、通常依存closure、保護egui/KUC/KMLの監査errorsは空。ただし13推移依存のrust-version未記載でstatus=pending_unknownとなり停止し、NOTICE一覧は未実行。lock差分は34追加/0削除、既存bstrの依存edgeとparityのSDK3edge追加のみ。非lock Gitstate前後`8c9bd063`一致・source/runner照合成功、初target0/free32,839,468→終target4/free32,821,388KiB、PGID53835終了後group/Rust空。Rustコンパイル/製品test/nativeは未実行。枠返却と結果をKDVへ送付済み。最低Rust版未記載は互換/非互換の証明ではなく、実ビルド等で補う。既存120秒条件はrunの検査期限でありprepare/後処理を含むwall clock保証ではない。

- [/] `sdk-runtime-borrow-fix`: `git-sdk-runtime-gates-20261022/`の別600秒枠は実exit101/記録87秒/postflight0。parity全unitのcompileが`authority.rs::object_bytes`のE0505で停止し、unit本体/AST/Clippyは未実行。SDKの解析結果が借用するbytesを、解析結果のdrop前にmoveしていたため、検証後に`drop(decoded)`を追加した（余分なcloneや期待値変更なし）。通常Rust2024整形検査exit0だが実再コンパイルは未完。非lock Gitstate前後`36aaa2f3`一致、rootlock`1914ac25`不変、初target4/free32,812,416→終target754,632/free32,067,368KiB、PGID78869終了後group/Rust空を回収しKDVへ枠返却済み。fresh dir/同条件の一回再検証を準備し、旧ログは保持する。

- [/] `sdk-borrow-issue20`: 借用中moveの正本は[Issue #20](https://github.com/HiroyukiFuruno/katana-language-editor/issues/20)。修正1行と、実SDKが返した本文をreader/fixture破棄後に照合する既存回帰の強化を用意した。新しい`git-sdk-borrowfix-gates-20261022/`は旧4scriptのコピーでoutdir3行だけ変更、stagesはbyte同一。bash-n4/ShellCheck4とRust2024整形は成功したが、prepare/実行は未開始。KDVへ2source/4wrapper SHAを渡して別枠レビュー中。期待値・上限・検査対象を変えず、過去ログは上書きしない。調査・修正担当workerは全てclose/archive済み。

- [/] `sdk-borrowfix-runtime`: `git-sdk-borrowfix-gates-20261022/`は実exit101/記録124秒/postflight0。compile成功19.06秒、unit670中667 pass/3 fail/0 ignored/0 filtered（101.30秒）。所有権回帰・固定object chainからのlock認証・実PACKの本文/実delta/小workspace上限拒否はpassした。3 failは改変blob/tree/commit fixtureがSDKのreadonly loose fileへcopyする時のPermission deniedで、拒否assert未到達。SDK sourceのUnixだけの0o444作成を確認し、所有するfixture内の置換準備だけを補正する。製品保護・改変拒否期待・SDK/lockは変えない。非lock Gitstate前後`054f5d92`一致、rootlock`1914ac25`不変、初target754,632/free32,064,084→終target1,080,428/free31,670,256KiB、PGID10766終了後group/Rust空、KDVへ枠返却済み。AST/Clippy未実行、Issue20はOPENを維持する。

- [x] `sdk-unit-670-snapshot`: `git-sdk-tamper-fixture-gates-20261022/parity-unit-all.log`で実670 pass/0 fail/ignored/filtered（96.99秒）。改変blob/tree/commitは3件ともchecksum段階の拒否を確認した。返却bytesの所有権、固定object chainのlock認証、実PACK/delta/上限拒否も同snapshotで成功。全gate・全要件・三OS・公開の合格ではない。
- [/] `sdk-comment-style-fix`: 同実行全体はexit101/149秒/postflight0。正式AST 2件のうち1件がauthority.rs94の`//`コメントだけを拒否し、workspace側1件はpass、Clippyは未実行。コメントを意味不変の日本語WHY block一行へ修正し、新dir`git-sdk-comment-style-gates-20261022/`で同3stageを再検証する。初target1,080,428/free31,618,816→終target1,747,436/free30,873,360KiB、source Gitstate前後`7bd02414`一致、rootlock`1914ac25`不変、PGID55750終了後group/Rust空を回収して枠返却済み。fresh prepare/実行は未開始、KDVへsource/4wrapper SHAを提示した。Issue20はOPEN、unit成功と未完の静的gateをコメントで区別した。

- [/] `sdk-clippy-borrow-fix`: `git-sdk-comment-style-gates-20261022/`はexit101/146秒/postflight0。全670 unit PASS（96.23秒）、正式AST 2+補助再1がPASSし、strict ClippyだけがPACK回帰header呼出し3箇所の不要borrowを拒否した。指摘どおり3個の`&`だけを除去し、Rust2024整形成功。期待・SDK/lock・規則は不変。source Gitstate前後`8792a550`一致、rootlock`1914ac25`不変、初target1,747,436/free30,893,300→終target1,904,868/free30,624,452KiB、PGID2790終了後group/Rust空を回収し枠返却した。fresh `git-sdk-clippy-borrow-gates-20261022/`は出力dir3行のみ変更、stages byte同一。bash-n4/ShellCheck4成功、KDVへsource/4wrapper hashを提示、実行未開始。Issue20はOPEN。

### 履歴（最新判定ではない）

- [/] `latest-family-type-path-gate`: 最新の実行証跡は`tmp/acceptance/family-type-path-clean-gates-20261021/`。実101/339秒・postflight0、正式AST 2件と補助1件、core 102 unit/43 doctest、固定egui 0.36.1 history 29件、互換0.36.2 history 28件は全pass。新selection 4 unit/1 doctestと実TextEdit対照9件もこのsnapshotでは成功した。parityは648件中646 pass/2 fail（要件参照`app/doc_close.rs`のsource-universe欠落）、strict Clippy 4 stageは未実行。旧項目の「未実行」はこのsnapshotの該当結果で更新されるが、機能全体・三OS・公開の合格へ拡張しない。source27照合/full Gitstate前後SHA`dbaffcffbb1e60fc01a457c55a28599dad500e096a406cfeed3ea4887727c041`とrunner前後一致、target0→2,388,420KiB/free33,285,740→30,808,288KiB、du/df最終成功・限定Rust/group空を回収。実行中owner PID/PGID19203とFD、終了後同PID/group/FDの時点別rawを保持し枠返却済み。
- [/] `family-type-path-fix`: 直前の`selection-export-fix-gates-20261021/`は実101/20秒・post0で固定historyの型パス誤りE0425。公開型を`epaint::text::FontDefinitions`へ一箇所修正し、依存・期待値は維持した。次のfresh `family-type-path-fix-gates-20261021/`は初期free7,283,696KiBで閾値12GiB未達の実2、Cargo未開始。調整済み共有clean成功後に上記の新枠で一回検査した。いずれの旧dirも再実行・上書きしていない。
- [ ] `layout-source-ledger-correction`: 最新の2 failは同じ欠落検出であり、閉じる操作の機能不具合と断定しない。固定read-only sourceに照らし、`view.layout-persistence`の全参照元とsource-universe/machine rootsの包含を照合して最小修正する。要件sourceの削除、mixed directory一括追加、validator緩和、固定revision変更は禁止。source-only修正後にfresh snapshotを作成し、新しい明示枠で正式全件と未実行Clippyを回収する。
- [/] `layout-source-ledger-source-fix`: 親reviewで最初のworkerの「11件包含」というsubstring確認を棄却した。固定11 exact pathを照合し、専用test directoryの1件と個別file rootの10件へ対応させた。欠落6個別file（doc_close、state/document、workspace open handlers/session/manage、core workspace）を登録し、source-universe SHAとの結合も更新した。coreの文書種別判定やworkspace reset/saveをMarkdown layoutのdisk永続化証拠とはしない。requirements validatorのcore明示namespace見落としを修正し、空・別core path・UI同名・directory代用の拒否とexact path許容の回帰を追加した。整形/diff-checkは成功、最新Cargo/正式AST/unit/Clippyはまだ未実行。workerは全員close/archive済み。

以下は時系列の検査履歴であり、現在の実行状態は上記の最新結果を優先する。

- [/] `selection-reference-cold-gate`: 再許可後のfresh `tmp/acceptance/selection-reference-cold-resume-gates-20261021/`は実101/45秒・postflight0。最初の正式AST 2件が両fail（0 pass/2 fail）となり、後続8 stageは未実行。新selection helperの数値4、locked-history通常コメント/204行、参照抽出238行、public free function 3箇所、TextEdit対照285行を指摘した。unit0件/156 filteredの補助出力を合格件数へ加えない。source12/runner/full Gitstate前後一致、target0→457,016KiB/free30,936,844→30,484,100KiB、限定Rust/group scan空を回収し枠返却。旧実行dirは再利用せず、source-onlyで定数化・責務分割・既存domain impl化を修正中。再実行は新枠と新snapshotで回収する。
- [/] `selection-reference-interrupted-preparation`: 旧`selection-reference-cold-gates-20261021/`のwrapperはsource snapshot作成中に調整上のSTOPで実130/18.205秒。started markerなし、Cargo/test/clone未開始。partial snapshotと`interruption.json`を保持し、合格にも失敗したテストにも数えない。対象source12は不変で、ignored wrapper artifactとの区別を確認してから上記fresh実行に移った。
- [ ] `next-cpu-gate`: 直近の枠は上記AST失敗の結果回収後に返却済み。現在はKRRの正式root全件が枠を使用し、KLEはsource-only修正と静的確認だけを許可されている。Cargo/native/clone/Docker/cleanや再検証は次の明示割当まで開始しない。次回は修正後sourceを新たに固定し、既存200行境界・正式AST・全対象unit/doc・strict Clippyを維持して再検査する。旧worktree/local branch削除とKDV調整返信は再実施しない。
- [ ] `ast-source-correction`: 親review後、数値4は同値の名前付き定数、TextEdit9ケースの明示値は独立fixture（親185行/子106行）、locked-historyはmanifest検証（親146/子71行）と既存ReleaseGateAudit関連メソッドへ分離した。参照抽出はparser型とscanner関連メソッド（94/154/69行）、19テストは通常空行を保ってmalformed/delimiter 5件を分離（169/51行）。親reviewで移動後の未使用定数・公開helper・private型露出・空行削除による圧縮も修正した。全15/19/9 test定義を保持し、rustfmt/diff-check・file長確認は成功。新AST/型/unit/Clippyはまだ未実行であり、完了扱いにしない。
- [ ] `fixed-reference-command-isolation`: 固定参照の取得をlocal canonical directoryに限定し、template無効・引数境界・`switch --detach`と共通Git環境隔離へ変更した。新command構造回帰はUnix 6件/他OS 5件の定義段階。親reviewで未設定環境依存の誤assert、Windowsの大文字小文字、非UTF-8キーのlossy変換、返却参照の曖昧lifetimeを修正した。rustfmt/diff-checkは成功、実clone/Cargo/unit/Clippyは未実行。旧seal回帰は保持し、この変更でsourceの完全認証やWindows動作を証明したとは扱わない。
- [/] `fixed-reference-command-review`: 独立High reviewはsource-onlyでP0/P1なし、P2 1件（動的環境除去の回帰がambient環境に依存）を指摘した。本番へのtest hookやglobal env変更ではなく、実子libtestへだけ値を注入する1回帰を追加した。子の注入確認、Commandの`Some(None)`除去記録、exact名・実1件成功・親環境不変を検査する構成である。親reviewで正しいenv_removeを拒否する誤判定、緩い成功件数判定、Windows unused_mutを修正し、rustfmt/diff-checkは成功した。実子は未起動であり、実行結果を回収するまでP2対応完了とはしない。
- [ ] `text-edit-selection-differential`: 独立した実TextEditのbefore/after frame、scalar端点・UTF-8 byte端点の明示値とcore結果を両egui版で比較する9独立回帰を追加した。primary=focus/secondary=anchorを区別し、日本語・VS16・ZWJ内部・CRLF・逆向き・末尾clamp・空・同文を含める。親reviewで誤った日本語/VS16 byte vector、過大関数、helper内時刻literalを修正し、rustfmt/diff-checkは成功した。実galleyで内部scalar境界が変化する可能性は未確定であり、結果を見ずに期待を弱めない。実行・型検査は新枠で行う。
- [x] `locked-history-metadata`: 調整済みmetadata-only枠は実0/3秒・postflight0。103packageのoffline metadata2回が一致し、UI family5件の0.36.1/checksumが固定Gitlockと一致した（`tmp/acceptance/locked-history-metadata-20261021/verification.json`）。新lock SHAfc3737ae7455dd2e316e50bf6b159eedc5bb9ed5e9f500af821e9d37a6a5205f、manifest17 SHA17179479/旧lock4 SHA5759ffb1/runner874442b4の前後一致、target不在0KiB/free31,062,940KiB、ucomm cargo/rustc/rustdoc snapshot0を回収した。source全体/compile/動作/全native依存graphの合格ではなく、build/test/Clippy/clone/Dockerは未実行。
- [ ] `character-index-primitive`: High設計review P0/P1なし・方向保持のP2を修正し、ByteSelectionの借用str/無heap logical scalar index保持APIを追加した。4 unit/1 doctestは未実行。親sourceレビューで誤ったUTF-8境界vectorを正しい7境界49組へ直し、empty→拡張と両端の範囲外/片端clampを補強した。Format/search/host/UIへ未接続、既存policyを変えない。正式AST/core全件/doc/strict Clippyと独立参照比較を回収する。
- [ ] `process-observation-contract`: 旧parity-import gateとclean-all直後の`ps comm` basename観測は長い実行pathの省略で見逃し得るため、旧0行をglobal不在の確証として流用しない。元ログと実unit/Clippy/source前後一致は保持する。未実行metadata wrapperは`ucomm`でcargo/rustc/rustdocを検出する方式へ補正した。今後のrunは対象名/実行PID/時点を記録し、sourceレビュー・実named childによる回帰とfresh gateで検査方式自体を確認する。旧時点を現在のpsで再構築したことにしない。
- [x] `seed-replace-real-gate`: 修正後のmacOS実Git 11件は全pass/0 failed、5.063秒、wrapper0/5秒・postflight0（`tmp/acceptance/seed-replace-fixed-gates-20261021/`）。helper ae2bf699/test68084c52/rootCargo/lock/runnerの前後一致、source hashlist0dd0de6291c2c034c41c3043d0f2e601f0932c4fad2cf36aa51c274a758cff6a、target不在0KiB、free34,109,356KiB、対象Python引数scan0を回収した。source replaceを無視して元commit/tree生成・元repository不変、seedのloose/packed/symbolic replace/grafts拒否を含む。Windows/Linux・metadata・Cargo・Docker・新ownership26件の成功へ流用しない。
- [/] `seed-replace-real-gate`の履歴: 最初の専用枠preflightはfree391,636KiBで未実行終了1。指定private clean-all実0とfree34,129,548KiBを回収した。直後の旧ps commによるRust0は上記測定制約のため確証へ使わない。fresh `tmp/acceptance/seed-replace-recovery-gates-20261021/`の実Git11件は10pass/1fixture error、4.572秒、実1/post0、source/lock/runner前後一致、対象残存0、target不在、free34,126,624KiB。自己参照replaceをpacked-refにするfixture準備でgit128となり、元stderr非表示も修正した。実在する別commitでloose/packed/symbolic置換を作るfixtureへ補正し、旧失敗ログを改変せず新runで全11件を検査した。
- [ ] `layout-persistence-source-proof`: 固定4f6a6287の`state/app_state_impl.rs`はpath別tab_view_modes/tab_split_statesとconfig初期値を保持するが、`tests/integration/editor/layout_persistence.rs`は表示/方向のみを検査する。source-only auditでは文書別stateのdisk保存/再読込経路を確認できなかった。元要件のdocument switch/reopenを再起動越しのdisk永続化必須と推測せず、同一AppState内の文書close/reopen、workspace切替、再起動の寿命を実production経路で区別する。既存reopen受入を消さず、参照/要件の誤りが確定した場合だけ根拠付きで是正する。test名によるpersistence合格は禁止する。
- [/] `semantic-reference-contract-review`: High reviewはP0なし/P1 2件（source/lockの独立authority不足、artifactによる候補選択の危険）を検出した。`docs/v0-1-0-source-anchor-design.md`に、独立固定Git blob authorityとregistry archive認証、要件出現からの独立候補生成/hash固定ledger、同名有効node差替え・全hash再計算の負例を追記した。再レビュー/実装は未完了。23行/5branchlessの参照と宣言/動作route/実行の義務を分け、review完了前に意味分類の実装や既存未解決の解除をしない。
- [ ] `owned-process-review-followup`: High独立reviewはP0なし/P1 1件（macOS離脱子孫をgroup不在だけでcleanup成功）、P2 1件（登録/lock競合窓の実到達未証明）。Darwin一般所有backend未対応時は起動前125で拒否し、偽成功を塞ぐ安全修正を実施する。これは三OSrunner完成ではなく未完であり、既存26回帰のskip/期待値変更で隠さない。競合窓は実IPC/実OS同期で証明し、productionへのtest専用bypassを入れない。
- [ ] `reference-occurrence-primitive`: 再レビューで設計P1 2件は解消し、純粋な参照出現抽出を実装中。既存inventory/T2/T3へ未接続。親sourceレビューで`::`分岐の早期return、根拠のないlocal/external分類、長い関数、backtick幅run途中の誤一致を検出したため、元7正例を弱めず負例と分割を追加する。Cargo/unit/Clippyは未実行であり、文法候補の取得を認証や要件完全性の合格にしない。
- [ ] `workspace-semantic-source-origin`: 既存診断の612 UI sourceにlayoutのproduction参照9fileは全て含まれることをjqで確認した。一方`TreeEntry::path_is_document`の`crates/katana-core/src/workspace/mod.rs`は未取得であり、固定Git sourceではPDF/DOCX/XLSX/PPTXだけをdocument reopenのPreviewOnly overrideに使う。Markdownの保持まで消えると推測しない。registryとworkspaceのoriginを区別し、同一fixed Git blob/manifest/caller結合で未取得の意味依存を認証する。未取得fileを黙って除外したりfree-text外部分類で合格にしない。
- [ ] `image-file-io-design`: 固定sourceのstd::fs::write上書き/先読込み/Undo時asset保持を読解した。High設計reviewはP1 2件（ReplaceExisting許可scopeと管理file/symlink/hardlink保護、partial FS変更のerror記録不足）を指摘したため、FS実装はまだ開始しない。通常asset上書きを踏襲しつつ管理文書/symlinkを保護する差異はhumanへ確認中で、他の独立作業は継続する。
- [ ] `locked-history-reference`: 固定4f6a6287の実lockはegui/epaint0.36.1、KML0.19.4であり、既存history19件のegui0.36.2は互換版として区別する。両版のundoer/TextEdit builder SHAは異なり全体同値を仮定しない。設計に従い非公開history-locked入口で既存19件sourceを共有し、0.36.1 familyの正規参照と型同一性を検査、authoring品質gate/隔離prepareへ接続する。公開KUC依存のdowngradeや過去の19件を固定lock実行へ読み替えることは禁止する。metadata/lock更新とbuild/test/Clippyは新しい調整枠で回収する。
- [x] `parity-validator-current-contract`の修正gateはfreeze da264180/d039d4d3/d53cfdd5で実0/187秒・postflight0となった（`tmp/acceptance/parity-import-fix-gates-20261021/`）。正式AST 2+再1、全607 unit/0 failed/ignored/filtered、同package all-targetの標準strict Clippy全flagsが全pass。clone監査と要件診断も成功し、全source/4 shell入力の前後一致、lock不変、target7,015,400→7,605,368KiB、free22,199,692KiB、全Rust残存0を確認した。監視の一sampleでduが消滅rmeta一時fileのENOENTをstderrへ出した点は保持し、最終du正常・limit-stopなしと区別する。全workspace/動作/三OS/公開合格ではない。
- [x] `fixed-reference-seal`の修正後、実FSの実行権限/書込不可・内部/外部/directory/dangling symlink 2回帰と実clone整合性testが上記607件でpassした。新clone1個75,340KiBは固定4f6a6287のdetached HEAD/core.filemode=true、git status/diff空。要件診断後も再監査0であり、旧mode変化3件は再発しなかった。旧RED cloneと元KatanAは編集しない。
- [x] `requirements-current-diagnostic`を上記sourceで実行した。JSON SHA e407010fb3ec0917631cf1e91342be1ec0c3d3bf3186936cc0c10878e72bc611、diagnostic_only=true/execution_performed=false/passing_claimed=false。実数はsource612、branch11,027（この診断では全件未分類）、要件145/source260/意味参照未分類23row、binding10,504/branchless未解決5/unbound8,337、action候補238/未解決44,831。この数は機能の成否数ではなく、要件ソース参照/分岐/効果の結合不足を含む。各未解決を根拠なしに消さず、診断実行の完了と完全性未達を区別する。
- [ ] `requirements-semantic-source-contract`: 上記23rowの意味参照とbranchless5件を、実sourceの宣言/命名symbol/locked external UI依存として分類する設計を先行する。`::` flagの削除やbranchless fileの除外だけでgreenにせず、既存source anchor再構築との結合、曖昧symbol/改変/欠落の負例、branch/execution義務との分離を定義してから実装する。
- [ ] `isolated-reference-source`: ローカルDocker runnerのmount/envにKatanA source供給がなく、固定参照unitの既定path `/katana` が配置されない構成gapを確認した。これは今回の実Docker失敗観測ではない。元repoを編集/直接bindせず、run専用のsanitized固定commit seedとread-only mountを設計・実装し、実Git/実Docker/中断cleanupまで検証する。通常just updateのKATANA_REPO不要、個人clipboard非接続、完全なunit/pre-pushとfail-closed条件は維持する。
- [ ] `isolated-reference-helper`: 正式host設計の固定参照source節に従い、validate/materialize/verifyを標準Python/Gitで実装する。manifest JSON/commit/root/clean/detached/ignored/config/template非持込みを実Git回帰で検査し、既存destinationを壊さない。元repoへwriteせず、出力はrun専用pathへ限定する。
- [ ] `isolated-reference-runner`: helperの事前validate、run専用seed生成、read-only mount/env、entrypointのseed検証を既存runnerへ接続する。既存CLI引数/daemon不在/割込み/完全なunitとpre-pushの契約を維持し、Python/ShellCheck/正式ASTと実Dockerを段階別に回収する。
- [ ] `isolated-owned-phases`: HighレビューのP1（validateがtrap前、materialize/build foreground子の停止/回収不足）とP2（lock取得/trap未保護区間）を修正する。正式設計のprocess所有節に従い、validate前からlauncher/group/jobとlock所有を登録してINT/TERMを処理する。実OS子孫graph、TERM無視/連続signal/境界、実Git/実Dockerの中断を区別し、残存又は所有不明を成功へ変えない。Docker CID/labelとclean sourceの既存契約は維持する。
- [/] 新helper回帰の提案にworktree addが入ったため、実行前reviewで拒否し、通常の一時directoryと`.git` fileによる入力拒否回帰へ置き換えた。新managed/通常Git worktreeは作らず、既存fixture内のcheckoutもrestoreへ置換した。元KLEのworktreeはprimary一件、stash0を確認し、agentの提案をそのまま実行しない。
- [/] 分割/定数化後freeze969eddeeのAST単独は実0/7秒・postflight0、正規2+再1全passだった（`tmp/acceptance/parity-boundary-ast-20261021/`）。同sourceの後続full gateはAST 2+再1を再確認したが、新cache回帰のFixtureBuilder importでE0432となり実101/11秒・postflight0（`tmp/acceptance/parity-boundary-fix-gates-20261021/`）。unitはcompile前で全件未実行、Clippy/clone/診断も未開始、clone未生成、source/runner前後一致、target6,973,832→7,015,400KiB、free23,011,172KiB、全Rust残存0。親が既存診断testとmodule宣言を確認し、`crate::capability_manifest::capability_manifest_test_fixtures`へimport一行だけを補正した。期待値/回帰数/検査範囲は変更せず、新snapshotで再検証する。
- [/] 上記修正の初回freeze e9ba0f01は先頭ASTで実101/5秒・postflight0だった（`tmp/acceptance/parity-contract-fix-gates-20261021/`）。workspace境界1件はpass、標準ruleは追加後のrelease_gate_tests.rs 332行/既存上限300と、permission mask 0o7777の未定数2箇所でfailした。unit600+新件/Clippy/clone/診断は未開始、clone未作成、前後source/runner一致、target6,973,832KiB不変、free22,819,168KiB、全Rust残存0。Markdown/motion/ASTの凝集した5 testをchildへ移し、mask値は保ったまま名前付きconstへ寄せる。検査対象/件数/制限/期待を緩めず新snapshotで再実行する。
- [/] 修正前の履歴（`parity-validator-current-contract`）: 検証器unit全600件の実行は590 pass/10 fail/0 ignored/filtered、実101/150秒・postflight0となった（`tmp/acceptance/parity-unit-gates-20261021/`）。freeze411e1274/d039d4d3/d53cfdd5/runner e80be0ab前後一致、target6,293,988→6,973,832KiB、free23,206,912KiB、追加全Rust scan0、strict Clippy未開始。現行のlocked AST、隔離pre-push、Linux Xvfb unit/coverageと監査側の旧契約、およびsource universeの更新済みbytesとroot manifest SHAの不一致を検出した。検査を狭めず現行厳格経路へ監査を追従させ、native bypass/lock欠落/隔離欠落/失敗無視を拒否する負例と全unit/Clippyを再検証する。
- [/] 修正前の履歴（`fixed-reference-seal`）: 上記gateの参照cloneはRUNNER_TEMP配下1個・75,340KiB、固定4f6a6287のdetached HEADだが、vendor文書3件のmodeが100644→100755に変わりcleanではなかった。sealがsymlink metadataのpermissionをlink先へ適用する経路を修正し、内部/外部/dangling/directory symlinkと実file/dirの回帰、実cloneのHEAD/source bytesに加えgit status cleanを検査する。旧gateのcloneを後から改変してcleanに見せず、次snapshotで作る新cloneで検証する。元KatanA作業treeの編集はしない。
- [/] 修正前の履歴（`requirements-current-diagnostic`）: 上記修正の正式AST、全600+新回帰、strict Clippyと新固定cloneのHEAD/diff/mode監査を通過後、その同じsourceで要件binding診断を実行する。既存CLIと固定read-only cloneを使用し、要件表/alias/universe/rootの実bytesから現時点の対応・未解決を回収する。出力はdiagnostic_only=true/execution_performed=false/passing_claimed=falseを維持し、三OS capture/動作/要件定義完全性の合格へ昇格しない。
- [x] `formal-basic-save`: 公開KUC rootのtoolbar 3件とsave 3件をfreeze e7495328/d039d4d3/d53cfdd5で実行し、各3 pass/0 failed/0 ignored・23 filteredを確認した。実0/33秒・postflight0・source/runner前後一致・全lock不変・全Rust残存0（`tmp/acceptance/formal-basic-save-20261021/`）。太字/Undo/Redo/one-shot、実temporary file保存/UndoRedo後dirtyとdisk保持/再保存、memory/readonly disabledを含む。target6,208,856→6,293,988KiB、終了free24,077,820KiB。単一行の日本語/VS16でありcolor glyph/native IME、全60 authoring routes、時間履歴完全互換、複数行AX、Status AX、clipboardの合格へ広げない。検索selection方針は変更していない。
- [/] 全file set照合で、core画像workerが指定外の`src/markdown/image_tests.rs`にも旧版を作ったことを検出した。agentのfileChange記録で作成者を確認し、当該単独fileだけを`tmp/trash/2026-10-21-012234/image_tests.rs`へ同SHA0b9d5bfb...保全移動した。正規crateの補正済みtestと他者差分は保持した。root ownership guardと正規crate/flat/nested/hidden/ignored sourceの3回帰を追加し、full linter 156と通常AST 2+再1/厳格Clippyで検証した。lint scopeはroot/srcを広げるだけで既存rootのfilter・禁止条件は緩和していない。
- [x] `image-markdown-core`: `MarkdownEditor::insert_image`と7 unitを実装し、下記core全98件/42doc/AST/Clippyで実行成功した。解決済み文字列だけを受け、FS/path型/UUID/UIを持たず既存snippet transactionを使用し、hostに構文組立てを複製しない。親reviewでUTF-8期待byte数30/24/17と非空履歴のstale保持を確認した。Unicode/VS16/方向付き選択/readonly/stale/overflow/historyを検査したが、画像取得・保存・pickerの合格ではない。
- [x] `image-asset-path-plan`: 非公開hostへasset path計画とnative profile当たり10 unitを実装し、このmacOSで下記host全125件/AST/Clippyを実行成功した。設定/default/全UUID置換/拡張子/Unicode/slashだけを対象とし、FS保存・UUID生成・本文編集・UIを実装しない。Windows cfg対照はsource追加段階であり、この実行をWindows/Linux実行へ流用しない。path計画は書込み許可・saved/read-only/stale検証を代替しない。
- [x] image primitiveとsource ownership guardのfreeze7589a88f/d039d4d3/d53cfdd5で、linter全156（guard3含む）、AST 2+再1、core98 unit+42doc（5通常/37compile-fail）、host125（path10含む）、core/host/linter strict Clippy、固定history19が全passした。実0/50秒・postflight0、前後source/runner一致・全lock不変、追加全Rust process scanも0。target6,069,456→6,208,856KiB、free24,379,428→24,239,068KiB（`tmp/acceptance/image-primitives-gates-20261021/`）。親が新7/10/3の名前別件数と全stage raw結果を照合した。全workspace、画像保存/取得/実UI、三OS/媒体、検索policyの合格ではない。
- [x] 正規egui APIへの補正後、freeze11526cc4/410e808c/d53cfdd5/historylock551ae8a5で、標準AST 2+再1、履歴oracle全19件（旧14+実TextEdit新5、failed/ignored/filtered 0）、厳格Clippyが全passした。実0/13秒・postflight0・前後source/runner一致・残存0、target6,027,636→6,069,456KiB、free24,421,548KiB（`tmp/acceptance/history-frame-api-gates-20261021/`）。親が各stageと新5件のraw logを照合した。これは固定TextEditのfocus/time/外部本文変更の参照回帰であり、hostへの時間履歴接続、実FS Format失敗、KUCのUI履歴復元、三OS/動画/全機能公開の成功ではない。
- [ ] `kuc-ui-history-contract`: state=external_wait、kind=upstream_publication、observed_at=2026-10-21T01:07:08Z。[KUC #97](https://github.com/HiroyukiFuruno/katana-ui-core/issues/97)へ、公開full-rootでの入力前後/focus有効性の観測とopaqueなUI選択snapshotの保存復元契約を依頼した。既存APIで満たせる場合も公開rootの回帰と利用経路を求める機能依頼であり、新たなruntime不具合の断定ではない。UI geometry/希望水平位置/affinityをKLEで複製せず、編集・時間grouping・Undo/Redoの意味処理はKLE coreへ維持する。#95のLeft実測不具合、検索selection方針のhuman待ちとは別に扱う。
- [/] 新TextEdit参照の初回gateは実101/13秒・postflight0となった（`tmp/acceptance/history-frame-gates-20261021/`）。AST 2+再1はpassしたが、egui0.36.2にない`Context::run`を新helperが呼んでE0599となり、history19件は未実行、Clippyも未開始。前後098cd7a/410e808c/d53cfdd5/runner一致、target5,925,016→6,027,636KiB、free24,725,464KiB、残存0。親が実source `Context::run_ui`と`FullOutput::drop_without_applying_deltas`を確認し、当該helperだけを正規APIへ補正した。期待値/19件/標準AST/strict flagsを変えず、別snapshotで再検証する。
- [x] 実TextEdit参照test用のhistory lockを、独立metadata枠で更新し実0/2秒・postflight0を回収した（`tmp/acceptance/history-frame-metadata-20261021/`）。103 packagesの構造監査で、rootと同一checksumのepaint_default_fonts0.36.2一packageとepaint→fonts一edgeだけを追加し、他package entry/版・全nonlock/root/runner前後不変を確認した。target5,925,016KiB不変、free24,830,248→24,830,876KiB、残存0。これは実TextEdit5件や旧14件の実行成功ではない。新lock551ae8a5で別枠のAST/全19件/Clippyを実行する。
- [x] 正式検索6件をfreeze637e0079/410e808c/d53cfdd5で実行しREDを回収した。実101/30秒、5 pass/1 fail/0 ignored・20 filtered、postflight0/前後sourceとrunner一致/追加functional_editor残存0、target5,925,016KiB不変、free24,830,072→24,829,776KiB。ReplaceOneの本文/revision/dirty/historyは一致するが、元選択26..26期待に対しcore設計どおり13..18となった。後続ReplaceAllは未到達、単体ReplaceAll等の他5件は成功。ログ`tmp/acceptance/formal-search-20261021/`。KUC障害として起票せず、同条件retryもしない。
- [ ] `search-selection-policy`: 2026-10-22ユーザー是正により判断待ちを解除した。完全踏襲の指示で確定していた固定ReplaceTextの元Unicode scalar位置clampへ、current/allのcore・host・formalを統一する。既存ByteSelection::preserve_character_indicesを再利用し、新policy選択やhost/adapterへの計算複製は追加しない。設計/specを先に確定しHigh実装へ移譲済み。Unicode/逆向き/短縮/zero-width/同値/no-match/undo/redoとreadonly/staleの回帰を維持し、正式入力まで再検証する。元診断は過去の不整合証跡として保持し、旧成功や期待変更だけで合格にしない。
  source修正と独立High最終reviewを回収した。共通helperへ統一し旧mappingを削除、
  大量置換の旧EOF期待29999を元scalar位置19999へ修復した。Unicode/VS16/combining/CRLF、
  host全state/undo/redo/dirty、readonly/stale/no-opを保持し、各file200行/関数30行以内へ分割した。
  fixed0.36.1とcompat0.36.2の両oracleは同じ新テストsourceを共有し、実行成功は未回収である。
  正式KUC current→all/26..26/AX期待は維持し未実行。確認範囲のsource P0/P1は0、
  最新nonmember整形修復後の軽量4項目は`replacement-close-final-light-20261022-retry1/`で実0。
  1321入力前後一致、111/4root、145固有IDの構造確認であり、型/AST/Clippy/動作/三OSではない。
  旧light枠はoracle子moduleの整形で実1となり、不合格のまま保存した。
- [x] `text-edit-history-reference`: 互換比較版egui 0.36.2 TextEditのfocus付き前後feedの新5対照と既存14件、AST/strict Clippyは上記`history-frame-api-gates-20261021/`で実行成功した。実typing、stable前/後の外部本文変更とkey Undo、明示before checkpoint、focused/unfocused idleを実widgetで検査した。default_fonts追加は非公開参照workspaceの103packages lock監査済みで、root/coreの依存版は不変。固定lock 0.36.1、hostへの接続・実保存失敗・KUC nativeまで成功と称さない。
- [x] 時間履歴host接続前のheadless navigation対照を実行し、Left折畳みのREDを回収した。公開KUC 0.4.2で全選択後の期待0..0に対し実14..14、本文/revision1/dirtyfalseは不変。Down/Undoは未到達で不具合と断定しない。実101/52秒、0 pass/1 fail/0 ignored・他25 filtered、compile46.62秒、前後ebec31bb/410e808c/d53cfdd5一致・postflight 0・functional_editorを含む残存0。target 5,105,240→5,927,440KiB、終了free 28,457,080KiB（`tmp/acceptance/history-navigation-control-20261021/`）。期待値を変える又は座標/selectionをKLEで補正する修正は行わない。
- [ ] `kuc-selection-collapse`: state=external_wait、kind=upstream_publication、observed_at=2026-10-21T00:07:28Z。[KUC #95](https://github.com/HiroyukiFuruno/katana-ui-core/issues/95)を正本として公開adapter/rootのselection折畳み修正を依頼した。二重起票#96はduplicate CLOSED、#95はOPENでread確認し、以後の整理はKUC主担当をsingle writerとして追加変更しない。UI折畳みの検査は公開修正版採用後に再実行するが、独立した検索/置換等のKLE作業を停止する理由にしない。
- [x] Format設定portの補正後freeze e6a36dab/0da25511/d53cfdd5で、strict host/reference Clippy両0、AST 2+再1、host 115件、旧KML参照7件が全passした。実exit 0/13秒・postflight 0・source/runner前後一致・残存0、target 5,085,440→5,105,240KiB、終了free 29,292,036KiB（`tmp/acceptance/format-settings-clippy-20261021/`）。親が各stageのraw結果を照合した。これは設定portと同値search helper修正の限定gateであり、Formatの保存・時間履歴・UI・全workspace・公開の合格ではない。
- [/] 設定portの初回offline gateは未取得smol_str 0.3.7でhost compile前に実101/7秒、AST 2+1のみpassとなった（`tmp/acceptance/format-settings-gates-20261021/`）。版を巻き戻さず同freezeで公開sourceをfetchした後の別gateは、AST 2+1、host 115件（設定10を含む）、旧KML参照7件が全passした。一方strict host Clippyは既存`search_events.rs::active_range`の不要なlazy closureを拒否し実101/97秒、reference Clippy未実行（`tmp/acceptance/format-settings-fetch-gates-20261021/`）。両postflight 0/source前後一致/残存0。後者target 4,060,216→5,085,440KiB、終了free 29,618,716KiB。`ok_or_else`を同じ型付きerrorの`ok_or`へ同値修正し、整形/diff-checkを通した。新snapshotで未達strictと同回帰を再検査する。
- [x] Format設定port用のhost依存edgeだけをoffline metadata更新し、実exit 0/3秒・postflight 0となった（`tmp/acceptance/format-settings-metadata-20261021/`）。構造監査で686 packagesの版/他entry不変、hostのKML/serde_json 2edge追加だけ、非lock source前後一致、target前後4,060,216KiBで増分0・残存0を確認した。df Availableは30,680,372→30,680,160KiBでありinode件数と混同しない。build/testの合格ではなく、新lockでhost unit/旧参照/AST/Clippyを別途実行する。
- [x] segment定数化後の凍結snapshot1111/195/rootでは、正式AST 2件と重複workspace1件、新metadata正負6、旧KML参照4、core 91 unit/42 doctest、履歴14、厳格core/reference/linter Clippy3段が全passした。実exit 0/15秒・postflight 0・前後source/runner SHA一致・残存0、target 4,021,608→4,060,216KiB、終了free 30,699,164KiB（`tmp/acceptance/format-metadata-count-20261021/`）。親がstage別raw logで件数を照合し、workerの誤った合算報告は採用しない。host接続/全rule変換/全workspace/実UIの合格ではない。
- [x] `docs/v0-1-0-functional-storybook-host-design.md`のFormat設定portを非公開hostへ追加した。選択/読込み/明示fallback記録/Ignore/disabled、実FS等の10回帰と旧KMLの独立default解決3回帰を検証した。default assetは固定元と同一SHA `28224d3c6f277e8ea39e01cf7b68deabad288655179793fa86317a78cd668287`。親reviewでexpect、過大fn/nest、弱いproperties検査、JSONC fixture、入力非破壊を修正した。host依存2edgeの限定lock更新・型・全host unit・旧参照・AST/Clippyは上記最新gateで成功。core/adapterへIOを追加せず、context Formatは保存・時間履歴接続までdisabledを維持する。
- [/] AST補正の実検査は実101/15秒となった（`tmp/acceptance/format-ast-correction-20261021/`）。新正負6、旧参照4、core 91 unit+42 doctest、履歴14は全pass、既存workspace ASTもpassした。標準ASTだけが新helperのsegment数3をmagic-numberとして拒否し、Clippy3段は未実行。前後1111/195/root一致/postflight 0/残存0、target 3,951,032→4,021,608KiB、終了free 30,813,980KiB。正規segment名の定数sliceとlen比較へ寄せ、重複した数値定義を除去した。閾値や対象を変えず、次の新snapshotではASTを先行して確認する。
- [/] 正規KML metadata pathに限る構造判定と正負6回帰を追加し、coreは絶対外部path/整形policy名へ明確化、fixture revisionは値4を保った名前付き定数へ変更した。親reviewでextern rename tupleの型誤り、parse失敗の偽成功、負例をまとめたassertの見逃しを修正した。通常rustfmt/diff-checkは成功したが、新AST unit/既存gate/Clippyは新しい検査枠での実行待ちである。前Bの失敗記録は保持し、再試行で上書きしない。
- [/] Format追加後の凍結1109/195/root snapshotでA依存取得は実0/4秒、Bは実101/32秒となった（`tmp/acceptance/format-prefetch-20261021/`、`format-gates-20261021/`）。旧KML 0.19.4参照4件、core 91 unitと42 doctest（5通常/37 compile-fail）、履歴oracle14件は全pass、failed/ignored 0。ASTはKMLの正規Markdown整形metadata APIをUI layoutとする字句誤検知とfixture revisionのmagic numberで2 tests failし、後続Clippyは未実行。両postflight 0・前後SHA一致・残存0。target 3,652,788→3,951,032KiB、終了free 30,888,920KiB。誤検知は絶対外部crateの正規API pathだけを構造識別し、偽装/相対path/UI引数の拒否回帰を追加する。禁止語・閾値・検査対象は削除しない。名称/正規path変更後の再検証は別snapshotで行う。Aのoffline dry-runはlock不変だが一部downgradeも提案したため、最新性の証明又は更新採用とは扱わない。
- [x] Format依存の追加と合わせ4workspaceをオンラインの最新互換解決へ更新し、各実exit 0、合計19秒、4lock以外のsourceとHEAD一致、postflight 0・残存0を回収した（`tmp/acceptance/format-dependency-update-20261021/`）。rootはcrc32fast 1.5.3/smol_str 0.3.7とKML 0.19.5/glob 0.3.4を採用し、parent oracleはdiplomat-runtime 0.16.1/rustls-webpki 0.103.16等も更新した。構造監査でrootのKUC 0.4.2/egui 0.36.2、独立referenceのKML 0.19.4固定とUI/KLE非依存を確認した。開始free 31,362,836KiB/target 3,652,788、終了free 31,358,980KiB/target同値。これはmetadata更新であり、build/test/互換性の成功ではない。
- [/] 全Git file setの差分で、最初のFormat workerが指定外の`src/markdown/formatting_tests.rs`にも重複を作成していたことを検出した。新API名・内容・生成時刻が当該作業と一致する未追跡ファイルだけをSHA付きで`tmp/trash/`へ保全移動し、正規crate内の修正済みtestは保持した（`tmp/acceptance/format-source-20261021/misplaced-worker-source-*`）。workerの自己申告だけを変更範囲の根拠にせず、metadata更新前のsource setを再固定する。
- [/] 純粋Formatをsourceへ追加した。親reviewで、runtimeへのlayout ID複製、空のdefault optionsを全rule無効とする誤fixture、外部KML helperだけを見る検査、過大fn/unwrap、MD013 metadataの誤前提を修正した。実KML metadataを用いるprivate policyを検査し、front matter fixtureをcrate内に置き、独立旧0.19.4 referenceと同じ本文・fix数を要求する。旧版referenceを既存full oracle gateへ追加し、隔離runnerのprepare fetchも追従した。Rustfmt/ShellCheck/diff-checkは成功したが、4workspace lock更新・型/unit/旧版実行・最新静的gateは未完了であり、hostのFormatはdisabledのままである。
- [ ] Formatの純粋core APIを先行設計どおり実装し、公開KML 0.19.5を使う。固定0.19.4/最新版0.19.5双方のlayout集合にMD013がなく、Formatではguardが無効果であるsource根拠を回帰へ固定する。readonly/disabled、実layout修正、非layout保持、options非破壊、CRLF/Unicode/VS16/no-opの実unitを検査する。旧版比較・設定I/O・保存失敗・checkpoint・実KUC commandは別タスクとして残し、core単体を全Formatの完成にしない。
- [x] 重複import修正後の同4段は実exit 0/25秒で完了した。host origin正負回帰13件、既存AST 2件と重複workspace 1件、同じ実egui履歴oracle14件が全pass、linter厳格Clippyもexit 0。0件の補助integration/docは別記し、成功件数を増やさない。前後1099/188/root一致・postflight 0・残存0、開始free 31,577,740KiB/target 3,502,248、終了free 31,424,064KiB/target 3,654,176を`tmp/acceptance/static-regression-importfix-20261021/`へ保存した。alias/shadow/union/非KUC renderer等を拒否し、コメント・内部可視性・nestを既存規則に合わせた。全UI/時間履歴host接続/全workspace gateの合格ではない。
- [/] 正負回帰から始める再検証は、patterns moduleの重複import E0252でcompile失敗し実101/4秒、テスト本体0件だった（`tmp/acceptance/static-regression-20261021/`、前後1099/188/root一致・postflight 0・残存0）。後続AST/oracle/Clippyは未実行であり、成功へ数えない。重複した末尾importだけを除去して整形検査を通し、同じ4段の実再検証を残す。
- [/] AST失敗のsourceを修正した。帰属をWHY blockへ保持し、oracle内部helperをpub(super)へ限定、全探索のmatchをprivate helperへ抽出して4x1296x4の母数を維持した。KUC表示DTOは正規originと曖昧bindingの保守的拒否を設計してから実装した。親reviewで、全ローカル名への過剰拒否、associated `::new`のAST分類、shadowされた無害名aliasの拒否漏れ、synのextern-crate rename型、Lifetime armの返り型、子test helper参照を修正した。単なる型名の例外やnamespace全体の許可にはせず、union同名型の負例も追加した。通常rustfmt/diff-checkは成功、型・正負の新回帰・既存AST・全探索再実行は未完了である。
- [/] 3段静的gateは90秒でcore＋adapter厳格Clippy 0、履歴oracle厳格Clippy 0、既存AST gate 101となった。`tmp/acceptance/static-gates-20261021/`に各実exitと前後1097/188/root一致・postflight 0・残存0を保存した。失敗はtimeline冒頭コメント形式、比較helperの過大なpub公開、全探索のnest 4、KUCの`TextSurfaceAnnotationPaint`を独自描画とする判定である。前3つは期待値/全探索母数を維持してsourceを修正する。表示設定DTOはoriginに基づくAST判定を設計し、同名のローカル描画・偽装import等の拒否回帰を維持する。skip/allow/閾値低下で通さない。新差分への再実行は未完了。
- [/] 履歴の独立oracle入口を設計後に追加し、既存の実egui baseline/identity/差分sourceを直接参照した。親reviewで子mod解決の失敗を検出し、子探索省略では通さず5つの明示pathで両入口の通常rustfmtを成功させた。実offline lock生成はexit 0、親/root manifest/lock不変。専用lockは86 packages、egui=0.36.2 registry、KUC/KatanA UI/eframe/winit/wgpuなし。実focused testは14件（参照11/差分3）全pass、0 failed/ignored、0 doctest、Cargo実0/29秒、前後1097/188/root一致・postflight 0・残存0（`tmp/acceptance/history-oracle-20261021/`）。差分は7時間列・4x1296の全探索・100超point比較を含む。元のfull oracle/gateと期待値は除外せず、専用Clippy等の静的gate、host接続、全UIは未完了である。
- [x] 時間履歴追加後のneutral coreをRust 1.99.1/`-D warnings`/locked/offline/1 jobで実行し、77 unitと42 doctests（通常5/compile-fail37）が全pass、0 failed/ignoredとなった。Cargo実exit 0/10秒、前後1094/188/root一致・postflight 0・残存0。`tmp/acceptance/core-timeline-20261021/`に保存し、開始free 34,157,352KiB/target 2,447,020、終了free 34,071,524KiB/target 2,530,804KiBを回収した。固定egui oracle、host時間履歴接続、最新Clippy/ASTと全UIは別の未完了gateであり、この成功へ含めない。
- [/] 診断を補強した実multipass二件は1 pass/1 fail、Cargo実101/9秒、前後1094/188/root一致・postflight 0・残存0となった（`tmp/acceptance/formal-multipass-diagnostic-20261021/`）。入力ありの具体的な拒否理由は`KUC text mutation did not include a final validated selection`、実eventは`TextInput("ok")`と`Change("ok")`のみでSelectionChangedなし。公開0.4.2と既存[KUC #88](https://github.com/HiroyukiFuruno/katana-ui-core/issues/88)の契約に一致し、Issueは現在OPENである。カーソル位置の推測や検査除外を追加しない。この入力回帰は公開修正版の採用後に再検証し、空入力multipassの実passと独立core/履歴/Format等の残作業を分ける。
- [/] headless後始末修正後も正式multipassは1 pass/1 failであり、実exit 101、8秒、postflight 0、前後1094/188/root SHA一致、残存0となった（`tmp/acceptance/formal-multipass-cleanup-20261021/`）。TexturesDelta panicは消え、本来の`Forward(Forwarder(OpaqueHostEffect))`が観測された。検査helperがhostに記録された具体的なeffect errorより先に返るため、元errorにhost errorと実typed eventsを付記する診断を補強する。KUCの不具合や同一入力の再適用と断定せず、実際の拒否理由を回収する。期待値や要求selectionを削除せず、次回も二件を同じ条件で確認する。
- [/] 閉じたframe修正後の実multipass二件は、空入力pass、入力ありは`TexturesDelta`未処理dropのpanicでfailとなった。Cargo実exit 101、180秒、1 passed/1 failed/0 ignored、compile 2m55s、24 filtered。前後1094/188/root SHAは一致し、開始free 36,490,952KiB/target 0、終了target 2,431,700KiB。`tmp/acceptance/formal-multipass-green-20261021/`というdirectory名をGREENの根拠にしない。macOS awk観測式のexit 2は元ログを保持して修正し、Cargoを再実行せず残存0/postflight 0を回収した。headless FullOutputの画像更新情報をrun_ui直後・結果処理前に解放するsource修正と整形は完了したが、本来の失敗原因と入力効果一回・最終locator・全UI合格は再実行まで未確定である。
- [x] 正式UI multipassの実行REDを回収した。上限300秒の一回でcompile成功、対象一件が`passes=2, receipts=1`でruntime失敗しwrapper 101、150秒、0 passed/1 failed/0 ignored。前後1094/188/root manifest/lockは一致し、postflight exit 0。`tmp/acceptance/formal-multipass-red-20261021/`へ保存し、実値150秒への訂正を含めKDV経由で枠を返却した。timeout/型エラーやKUC/nativeの失敗として扱わず、KLE harness/薄いadapterの修正を実行する。
- [/] REDに対して、閉じたKUC frame＋receiptを一回転送後に返すadapter APIとprovider/editorの委譲を追加した。harnessはpassごとのfresh leaseと最終frameを保持し、Context完了後にFnOnce locator callbackを一回だけ呼ぶ。最初の失敗を後続成功で消さず、private UI/geometryの複製や古いframe fallbackをしない。親reviewでResult aliasの挿入により既存receipt field契約の区切りを壊していた点を、検査を緩めずalias位置の修正で対処した。単独整形後のsource段階であり、新snapshotの実GREEN、入力ありmultipass、既存実KUC操作、AST/Clippy/互換APIを回収するまで完了にしない。
- [x] 固定入力のhost単体を合意した`gtimeout 300s`の一回だけ実行し、wrapper実exit 0、105 passed/0 failed/0 ignoredを回収した。build 1m46s、test 1.98s。前後のGit追跡/非ignored 1094 files、3 package 115 files、root Cargo/lockの集合・SHAは一致した。終了free 13,934,632KiB、target増分1,303,876KiB、実行残存0。終了観測が自身のrtk/bashを拾った別検査のexit 1は原ログを保持してcomm判定を修正し、Cargoを再実行せずpostflight exit 0を確定した。全証跡は`tmp/acceptance/host-gate-20261021/`へ保存し、KDV経由で枠を返却した。これは検索reset/error/annotation/scrollを含むhost型・単体の合格であり、timeline単体/oracle、正式UI/IME/媒体/全互換/公開の合格ではない。完了時点のsnapshotと以降の実装差分を分離する。
- [/] 正式KUC入力の上下移動・Undo復元のsource回帰を追加した。`abcdef\nx\nabcdef`で短行byte 8から下移動してbyte 15へ戻る通常経路と、安定後の入力→Undoを挟む経路を分け、本文/選択/revision/dirtyとUndo通知一回を要求する。親が初期フォーカス後の時刻逆行を修正し、10.0以降の単調列・13.0の安定frameを用いた。整形exit 0とSHAは`tmp/acceptance/history-navigation-source-20261021/`、実行RED/GREENは未回収。0.4.2の公開byte選択経路を確認したが、opaque UI状態の取得/復元は今回の調査で確認できた範囲に限って述べ、API不在・KUC不具合・公開blockerを断定せずIssueも追加しない。実操作と固定referenceを切り分けてから境界を判断する。
- [/] Docker CLIの非signal終了でもCID未確定を見失わないよう、`finish_client`で確定した実CIDのときだけPIDを消去する。元exit 0でもCID不明なら失敗、非zeroの元exitは保持し、後続cleanupはlockを保持する。親がunitの未使用な非zero分岐を直し、完全なCIDを指すsymlinkの拒否と、finalization前の実子回収回帰も保持した。最新`just isolated-runner-test`は6 tests、ShellCheckはexit 0（`tmp/acceptance/isolated-linux-20261021/normal-exit-parent-*`）。Mock/Dockerは使用せず、実daemonと割込みのITは別途残る。
- [x] `KATANA_REPO`未設定で`just update`の解釈が失敗する旧問題に、実Justfileのdry-run回帰を追加した。親reviewでwrapper出力の文字列切出しを除き、RTK設定を明示した決定的な期待値へ修正した。既存と合わせ`just isolated-runner-test` 4 testsがexit 0、証跡は`tmp/acceptance/just-entrypoints-20261021/`。実Cargo updateや依存の最新化は実行しておらず、その合格へ流用しない。
- [/] PR #16の公開状態をGraphQL原本で再取得した。Draft/OPEN、公開HEAD `3af8d35`、未解決P1 4件/P2 4件で、返信なし・全paginationなしを確認した（`tmp/acceptance/pr16-review-20261021/raw-threads.json`）。workerの要約本文を原文扱いせず、親が完全なcomment bodyから`current.json`を再生成した。ローカルのcfg正規化/継承、scope別Self index、重複採取抑止、profile partition、cleanup import、lockfile依存guard、KDV個別診断の修正箇所は照合したが、最新Rust検査/push/reply/resolve/Readyは未完了。
- [/] 隔離runnerのearly cancellationでCLIを先にkillする競合を親reviewで修正した。現在stageのhost側CID pathを保持し、有限時間でCID又はCLI終了を確認する。label照合した所有containerの停止後にCLIを回収し、CID未確定/daemon失敗では掃除の一度検索を成功根拠にせずlockを残す。実Bash子を使う欠落/不完全/symlink CIDのunitを追加し、既存と合わせ3 testsがexit 0（`tmp/acceptance/isolated-linux-20261021/parent-client-unit.log`）。テスト自身が読取専用repoへログを書く差分は親が除去した。ShellCheck成功だが、実daemonの起動競合/停止/残存確認は未実行であり、runtime安全性の合格ではない。
- [/] 正式UIのmultipass source回帰を空入力と選択置換の2経路へ拡張し、各passの実receipt・同じroot・単調presentation revision、一回callback、本文/revision/履歴の一回更新とidle不変を要求した。整形exit 0とsource SHAは`tmp/acceptance/multipass-source-20261021/`に保存したが、実行RED/GREENは未回収。旧specのhost状態禁止と公開前KatanA採用E2Eの循環条件を承認済み所有/公開順へ修正し、最終pass locatorを保持する薄いadapterの設計を先行した。shape数や独自rendererを媒体証拠にせず、凍結115ファイルは変更しない。
- [ ] Formatを固定sourceの全体変換・layout制限・MD013 Unicode guard・保存後checkpointの契約に沿って実装する。core/hostは未変更のまま、親がAPI名の似たKML formatterの追加正規化、保存失敗時の更新buffer/dirty残存、直接buffer代入とrevisionの差を確認し設計書へ記録した。固定lockのKML 0.19.4と現oracle 0.19.5の差を混同せず、時間履歴接続後に独立oracle/実保存/実KUCを回収する。現在disabledのFormatを提供済みと数えない。
- [ ] 正式UI harnessのmulti-passを検証する。固定eguiは最終passのpaintを採用するが、現行frame helperはOption lease/callbackを最初だけtakeしている。実Context discardによる回帰で各passのKUC receiptと新projection revisionを確認し、文書効果は一回、locatorは最終layoutへ結合する。source上の疑いを実画面不具合と断定せず、実行RED→修正→GREENを別々に回収する。host --lib短枠の依存sourceはこの作業で変更しない。
- [ ] `kuc-full-root-native-observation`: state=external_wait、kind=upstream_publication、observed_at=2026-10-20T17:35:55Z。[KUC #94](https://github.com/HiroyukiFuruno/katana-ui-core/issues/94)へconsumer-safe live rootの数値観測API、又は既存公開APIで同等に可能な利用サンプルを依頼した。結合fieldは既存型にあると親が確認し、存在しないと断定する説明は採用しない。専用sessionは自分のsurfaceで観測するため、別rootの値の貼替えをしない。KUC側は自動契約・既存厳格gate・registryで完結し、KLE自身の実機受入をKUCのClose条件へ課さない。自前root/media/host effectの結合作業と独立engine検査を停止する条件にはしない。
- [/] 個人clipboardを変更しないLinux隔離runnerをsourceへ実装し、公式Rust 1.99.1 multi-arch digest、just 1.59.0、Lefthook 2.2.0 binary SHAを公開metadataと照合した。親reviewでarm SHA誤記・entrypoint実行権・native target混在・tmpfs noexecを修正し、bridgeでのlocked依存取得とnetworkなし検査を分離した。source/git読取専用、private X11、専用Linux target/cache、CID/所有label照合、host clipboard/socket/IPC非共有を維持する。ShellCheck/bash -n、負の引数/Docker不在2 unit（10 subcase）、実Git/Lefthookを含むgovernance 35件が成功し、source SHA/exit/logを`tmp/acceptance/isolated-linux-20261021/`へ保存した。image build/実コンテナ/割込みrace/全件は未検証であり、これを全体gateや三OS/nativeの合格にしない。
- [/] 中立`EditingTimeline<S>`をsourceへ追加し、既存transaction履歴とhostを未変更で保持した。親がhas_undo前提・f32境界fixture・無効時刻時のpoint/flux/redo/last_time原子性とArc共有の検査を補強した。固定eguiを呼ぶ参考baseline 11件と差分時間列oracleは未実行。整形exit 0とsource SHAは`tmp/acceptance/timeline-source-20261021/`であり、型/unit/完全同等性/host接続の合格ではない。egui移植元の許諾はcrate内`THIRD_PARTY_NOTICES.md`へ保持したが、package listでの同梱確認は未実施である。
- [/] 正式KUC検索回帰へ、本文selectionの保持と同時にAX summary・一意scroll ack・idle時の重複/rejectなしを要求するsourceを追加した。invalid regexの同frame query→Enter順序・settled Enter無効化・4 controls無効・正確なAX診断・valid復旧も追加した。親が未使用import、次frame投影の不足、曖昧な診断検査を修正した。standalone整形/diff以外の実行検証は未完了。
- [/] 検索navigationのsourceをKUCのByteRange/Nearest scroll要求とannotationへ接続した。clear後も要求serialを維持し、overflowを状態変更前に拒否する。表示色はKUC standard styleから取得し、本文spansは変更しない。親reviewでnonempty結果のactive欠落を黙って通常表示する漏れを修正し、range/role/priority・readonly時の本文/履歴/dirty不変を追加した。型/unitは最新105件で成功した。過去86件へ追加成功を遡及せず、AST/Clippy/実KUC描画は引き続き未回収とする。
- [x] KLEの停止済みtargetだけを標準`rtk cargo clean`で回収した。削除前にKLE target参照なし・直下がCargo cacheのみであることを確認し、実exit 0、2,641 files/1.2GiB、df 12→13GiBを回収した。親がログとCargo/lock/Rust source hash差分0を確認し、`tmp/acceptance/cache-cleanup-20261021/`へ保存した。targetの削除後不在は想定結果であり、終了後lsofのpath不在警告を成功検査とは扱わない。検査ログと他repoは保持し、KDVの稼働を止めず、workerを閉じた。後続のKLE検査ではcache再生成が必要である。

## 2026-10-20 実装再開

- [/] 検索再計算の先頭reset/保存index巡回/stale拒否をsourceへ接続した。追加4回帰と不正regex時のnavigation capability/同batch Enterの追加3回帰は最新105件に含めて成功した。KUCのEnter/上下キーがbuttonのresult count判定とは別にnavigation capabilityで制御されるsourceも確認し、既知validation errorだけをno-opにした。未知欠落/staleは拒否のまま。親が借用競合と誤ったfixture前提を修正した。最新のAST/Clippy/正式UIは未回収であり、型/unit成功と区別する。
- [ ] Undoの経路分類を固定sourceへ再照合し、通常AuthorMarkdown/InsertRawMarkdown→update_buffer/pending cursorと、ReplaceText/format/diff review→record_external_changeを分けた。通常補助を即時checkpointと仮定する旧説明を設計書から修正した。連続補助・選択・無入力frameを含む時間列と各経路を比較し、現在のtransaction単位履歴を完全互換へ昇格しない。
- [ ] `kuc-file-choice-ui`: state=external_wait、kind=upstream_publication、observed_at=2026-10-20。公開0.4.2のModal/FileTreeは確認したが、利用中full-rootのpresentation/leaseに選択UIの合流slotを確認できないため、[KUC #93](https://github.com/HiroyukiFuruno/katana-ui-core/issues/93)へ汎用選択UIとopaqueな選択/取消/失敗契約を依頼した。KLEへwidget/native pickerを実装する案は却下した。画像意味/asset I/Oはhostに残し、このUI依存を検索・履歴・source解析等の独立作業の停止理由にしない。
- [/] 固定`DocSearchRefresh`の先頭index resetとstored indexによる巡回に合わせ、hostのselection由来active_positionとnavigationごとのrefreshを修正する。後方selectionからのquery、検索後の手動selection、本文変更時のresetの3回帰を先にsourceへ追加した。共有枠待ちが継続するためsource修正を先行し、修正前の実行REDは未回収と明示する。次の枠で追加回帰と全host unit/静的gateを回収し、実行前に完了/greenとしない。86件成功後の変更であり、scroll/highlight対selectionの差は別途残す。
- [/] 検索navigationによる本文selection更新を、既存KUCのTextSurfaceAnnotationとByteRange scroll要求による投影へ置き換えるsource作業を先行する。通常/active、close/invalid/本文変更、token一回性/単調性/overflow、selection/本文/履歴の不変と実KUC描画を検査する。独自palette・glyph span分割・座標計算・widgetを作らず、公開APIの宣言的dataを組み合わせる。index修正と合わせた最新型/unit/実KUC/媒体検査が完了するまで合格にしない。
- [x] KatanAの4工程終了と自所有cache回収後、開始freeの実測31GiBでKLE単独枠を使用した。Rust 1.99.1、`-D warnings`、locked/offline、1 jobの`kle-storybook-host --lib`は実exit 0、86 passed/0 failed/0 ignored。親がlog/exitを確認し、対象sourceとworkspace/lock SHAを`tmp/acceptance/latest-host-20261020/`へ保存した。終了free30GiB、workerを閉じ枠を返却した。これは保存したsource時点のhost型/unitの合格であり、後続の検索修正、正式UI/実clipboard/native IME/oracle/Clippy/公開の合格ではない。
- [ ] `actual_kuc_system_clipboard_copy_cut_paste_undo_redo`は実OS clipboardを変更するが、現sourceに元データ復元がない。個人環境で無保護に実行せず、実clipboardを隔離するdriver又は全advertised format/itemの退避・明示的復元・再照合を先に接続する。plain textだけの保存を画像/HTML/fileを含む復元と称さず、途中失敗時にも復元結果を回収する。testの削除/ignore/成功skip/偽backendで解消しない。host型/unitの先行検査はこの問題と分けて継続する。
- [/] Linux CIの実clipboard回帰向けにxvfb/xauthを追加し、全unit/ITとcoverageを独立X11環境で実行するよう接続した。三OS matrix、他OSの通常unit入口とcoverage閾値を保持し、親の構造YAML検査はexit 0（`tmp/acceptance/core-dto-20261020/ci-display-static.log`）。実CI・個人環境の安全な全体実行・native IMEの完了ではない。
- [/] 固定DocumentとKatanaApp更新経路の確認により、Undoで元本文へ戻ってもdirtyを維持する仕様差異を修正した。本文baseline比較をhost UI判定から外し、保存済みrevision/要求時pending revisionを導入した。Save失敗/Save後編集/最後のSave/再Save/clean saveの回帰と、固定Document実処理oracle・正式UIの期待を根拠付きで更新した。過去のUndo→clean期待は互換性の受入証拠から除外する。最新host/oracle/UI実行は共有枠解放後に行う。pure保存層は同じproduction moduleの8 unitとClippyを再回収し成功したが、これをhost全体の合格にしない。
- [x] coreのOS I/O境界lintをRED→GREENで補強した。既知clipboard/dialog backendとstd filesystem/process/network、package/workspace/target/dev/build aliasを拒否し、pure memory IOとhost arboardは許可する。stdlib aliasと中立core全sourceへの検査漏れを追加REDで確認して修正し、linter unit142件・AST2件・Clippyのexit 0をscope-finalログから回収した。UI識別子検査はsemantic 3領域のまま、OS I/O検査のみ中立core全体へ適用する。親の通常`just ast-lint`の2+1件成功は139件時点であり、最新scope修正後の通常入口は再実行待ち。記録は`tmp/acceptance/core-io-boundary-20261020/`。
- [/] 標準キーの実KUC回帰を、Enter、Home/End、選択/非選択のBackspace/Delete、Unicode grapheme削除、左右キーでの選択collapseへ拡張する。固定TextEditは通常Tabをfocus移動に使うため、未到達のcode_editor用Tab挿入branchを参照要件へ捏造しない。期待値をKUCの現在挙動へ合わせず、入力後selection欠落も推定で補わない。
- [x] 公開前DTO方針へ合わせ、ByteSelection/SearchOptions/SearchMatchと拡張するerrorをnon-exhaustiveにし、検索option constructor/builderへ外部hostを移行した。closed操作enumとUI所有は変更していない。timeline追加前のsourceでcore 55 unit、41 doctests（通常4/compile-fail37）、既存と同じdeny flagsのstrict Clippyを再実行し全exit 0。ログとsource SHAはcache回収前に`tmp/acceptance/core-dto-20261020/`へ保存した。ASTも当時2+1 tests成功。後続timeline/host/正式UI/oracle全比較は別途未完了。
- [x] ユーザーの旧差分破棄承認後、`issue/9-series-governance-hooks`のdirty worktreeとローカルbranchを削除し、親もworktree一覧とref不在を再確認した。実command/前後状態はcache回収前に`tmp/acceptance/governance-cleanup-20261020/`へ保存した。release差分とremoteは変更していない。KDVへの容量調整返信も承認後に送信し、その時点のKLE target保持と全体検査は未実行である事実を伝えた。後続のcache回収は10/21の記録へ分離する。
- [/] 通常clipboardはhost未接続と確定し、設計書で実OS port/遅延書込み/失敗時本文保持/複合I/O制限を先に固定した。registry最新arboard 3.7.0を確認し、非UI hostへ接続する。KUC要求のrangeを検証しcore snippet transactionを呼び、Text Changeの欠落caretを補完しない。実OSと正式UIの受入は未完了。
- [/] Clipboardのlazy arboard port、KUC要求→core transaction、遅延writeとstorage併用拒否、statusへ出す型付きI/O拒否を接続した。正式UIには実editor Copy→別rootのseed選択→故意に異なるPaste payload→Cut/Paste→Undo/Redoの1テストを追加した。OS clipboardを使うcaseは並列競合しないよう1件へ集約し、合成入力でありnative originの証明とは扱わない。fmt/AST 2+1 tests/strict OpenSpec/diffは成功したが、最新host型・unit・UIは未実行。
- [/] 空Undo/RedoでcoreのEmptyHistoryがnative window閉鎖へ伝播するsource経路を修正した。hostだけがこの型付き結果をno-opにし、staleは失敗のまま維持する。host回帰と実KUCのCmd+Z/Shift+Cmd+Z回帰sourceを追加し、ASTは成功した。最新unit/UIは未実行。
- [x] Cargo member外の`src/editing/transaction/selection_tests.rs`は、実crateへ統合済み7snippet回帰の旧未整形版であり、追加の機能を持たないことをdiffで確認した。単独ファイルを`tmp/trash/2026-10-20-2120-stray-selection-tests/`へ退避し、rootの`src`未追跡表示が解消した。実crateの回帰sourceは変更していない。
- [ ] 固定referenceが解決するegui 0.36.1 Undoerの時間ベース入力grouping（stable 1秒/auto-save 30秒）と100 undo point上限を、実locked実装と比較する。通常multilineで入力前後/無入力frameもfeedし、選択のみの変更がRedoへ影響すること、外部変更のbefore cursor記録をsourceで確認した。互換比較0.36.2とは区別する。`docs/v0-1-0-functional-storybook-host-design.md`へ責務と独立時刻列の比較条件を固定したが、実装・oracle・host/UI回収は未完了。現coreのtransaction単位・無上限Vecを踏襲済みと扱わない。
- [/] 同値置換修正後の旧fmt/AST/diffは当時exit 0、AST 2+1件の実行記録があるが、元の`target/kle-latest-static-20261020/`はcache回収済みで、現在の保存済み証跡にはその3ログがない。最新sourceの通常fmt/AST/diffを再回収する。oracleには既存12,720ケース全ての`Document::update_buffer` revision照合と同値/実変更2回帰を追加したが、最新の実行は未完了であり、source検査を実行成功と扱わない。
- [x] 同じ本文への置換で選択だけが変わる場合の余分なrevision/undoを修正した。固定KatanAの`Document::update_buffer`と`EditorUndoOps::record_external_change`の本文同一時skipに基づき、selection-only/noop/redo保持/MAX revision/同値検索置換を追加し、3件RED→最新core53件greenとstrict Clippy成功を回収した。固定reference全比較とUIは再実行待ち。
- [/] `docs/v0-1-0-functional-evidence-design.md`で入力frame/host effect/settled frameを区別する接続順を固定した。既定consumer planのNoHostEffectと事前leaseをlive editorの成功へ流用せず、公開opaque frame writerを使う。native専用rootの証拠をfunctional rootへ貼り替えない。設計段階であり新kindの実装・受入・媒体結合は未完了。
- [x] Save/context/floating/入力回帰追加後のsourceはfmt check、diff check、JOBS=1のAST 2+1 testsが成功した。source検査の成功を型検査・UI実行の代用にはしない。
- [x] 保存層のproduction source/同じunitをコピーせず通常moduleのsymlinkで限定probeから検査し、実temporary filesystem 8件とstrict Clippyが成功した。read-only属性でのatomic置換拒否、権限復元後retry、最後のSave値、外部変更・directory化での元本文保持、demo非上書きを含む。probeはUI/host全体の合格ではない。
- [/] 正式UIへmixed30操作（floating10/context3/code17）、context経由30操作、実ファイルSave/undo/redoとmemory/readonly disabledの3回帰を追加した。typed context commandの一回性と次frame AX本文を検査する。全てsource/fmt段階で、最新formal runは未実施。
- [/] Saveの実ファイル接続を独立hostへ追加中。core/adapterへIOは入れず、最後のSave時点の本文をbatch全semantic処理成功後に同directoryのtemporary fileからatomic persistする。外部変更・readonly・未知commandによるno-write、dirty/history、既存demo非上書きの実FS回帰を追加する。registry最新tempfile 3.27.0を確認しlock解決済み。native既定は専用demo file、メモリ文書は保存を利用可能と偽らない。最新build/host unit/UI Saveは未実施。
- [/] KUC context menuへMarkdown 14操作とcode 17種を接続し、選択commandを既存core経路へ一度だけ渡す実装を進める。root順序はSave/Format/Edit/Ingest、未接続I/Oはdisabledとして成功を偽装しない。KUC ContextTargetをhost byte範囲へ再計算せず、メニュー実入力と選択保持は別途回収する。全context互換の合格ではない。
- [x] 追加rootのAST巡回・負例、walk/root確認errorのfail-closed化、依存alias/target/dev/build境界を含むkle-linter unit 133件が成功した。構造ASTは命名修正後2 testsと統合1 testが成功（JOBS=1）。その後のcontext追加は別途再検査する。
- [x] 明示的snippet挿入をcoreの`EditTransaction::replace_selection`へ実装し、逆向き/Unicode/空snippet/read-only/stale/undo/redoの独立unit回帰を追加した。設計とcomponent仕様に境界を固定し、通常入力の欠落selection補完には使用しない。Rust 1.99.1の1 job core unitは48 passed / 0 failed / 0 ignoredで、新7回帰を含む。画像取得・保存・UI接続の完了とは扱わない。
- [/] hostの通常キー/newline/focus移動/resize/scroll/要求ackを非文書lifecycleとして分類し、未知semantic操作は引き続き失敗にするunit回帰を追加した。本文変更はChangeと最終selectionが揃う場合のみ一度適用する。最新unit実行は未完了。
- [/] 独立hostの禁止UI依存をCargo package alias、workspace alias、target/dev/build依存でも検出するよう構造TOML監査を補強した。通常のKUC依存許可と禁止依存6scopeの負例を追加し、sourceレビューとfmtを確認した。最新AST/unitは未実行。
- [x] 正式macOS Storybookで日本語/黄色starの表示、全選択時のKUC floating、実Bold変更と本文へfocusを戻した後のCmd+Z復元を観測した。画面と未合格事項は`tmp/acceptance/native-functional-20261020/{selection-toolbar.png,observation.json}`へ保存した。native IME/色pixel/三OS/動画合格ではない。
- [x] 空行欠落をKUC-only CLIでも数値再現した。`A\n\nB`のvisible/gutterは期待3行に対し2行、対照`A\nB`は2行で成功。初期本文はLF7個/8行に対し5行。依頼と受入条件をKUC #89へ追記し、既存の必須functional-release CLIはこの差異でもexit 1になる。
- [ ] `kuc-status-accessibility`: state=external_wait、kind=upstream_publication、observed_at=2026-10-20T09:58:33Z。[KUC #92](https://github.com/HiroyukiFuruno/katana-ui-core/issues/92)へ非interactive statusのAX公開を依頼した。noninteractive segmentにButton/Clickを偽装せず、実AX本文とstatusを別に検査する。KLE全体の作業停止理由にしない。
- [/] 幅960の修正後UI run2は5成功/3失敗（focus helperの最終完了判定）。検索navigation/単体・全件置換/readonly/閉じて再open保持は成功した。helperの判定修正とtyped event履歴化はsourceのみ完了し、最新全体runは未実施。幅1600での旧5成功は対照として保持し、960の免除には使わない。
- [ ] supported authoring 30ケース（non-code13+code17）をactual KUC floating/dropdownから実行し、coreの固定reference比較と結合して本文/選択/revision/history/dirty/AX値を検査する。descriptorの項目数だけでcode menuを合格にしない。型付きlifecycleを文書編集と誤判定するhostの修正とunit regressionも再実行する。
- [ ] IME composition/commit/cancelを未知errorにしていたhostの分類修正と3 unit regressionを再実行する。commit通知だけから本文/caretを補完せず、Changeと最終selectionが揃う時だけ編集する。正式のtyping/paste/IME合成入力回帰も追加してKUC #88をtmp限定検査にしない。
- [ ] 新しいCLI/Storybook integration tests/独立oracleを構造AST対象へ追加し、3rootの負例回帰・walk/root存在確認エラーのfail-closed化を検証する。旧AST成功は拡張後の合格へ流用しない。
- [ ] 固定referenceのpopupには`IngestImageFile`があり、現在のfloatingには未接続である。KUC Image controlと適切なhost I/O portを設計・接続し、画像取得/キャンセル/read-only/実結果を検証する。Link/Table/Rule等の追加配置を、参考popup完全踏襲と偽らない。
- [ ] context menu、syntax highlight、tab/source-address、diagnostics、viewport/split/preview等の残要件を、実host状態とKUC部品の組合せで実装する。canned scenarioや件数を機能実現の代替にしない。source-address leaseは公開re-exportから構築・root retainできる1 unitが成功し、private moduleコメントを理由に利用不能とした古い調査は採用しない。
- [/] 容量不足時に指示済みprivateの`just clean-all`を実行し、KLE26.2GiB/KUC10.6GiB等の再生成キャッシュを整理して47GiBの空きを確認した。総commandは他既存targetのinvalid CACHEDIR.TAG等でexit 1のため全repo整理成功とは扱わない。ソース差分は保持した。誤ったrootへ生成された自身の未使用dispatcherは作成担当の実ログで出自を確認し、SHA一致のまま`tmp/trash/2026-10-20-1854/`へ退避した。
- [ ] 共有ローカル枠はKDV session 55713のexit/空き容量回収→KatanA shadow再試行→KLE型/unit先行→KUC final release-checkの順へ再調整された。前バッチ終了と実測容量を確認してから単独で開始し、cloud review/CI待ちをローカル枠占有にしない。これは資源調整でありKatanA #336やKUC release-check合格をKLE実装の前提にしない。KUC PR #90のscope #85/#86を#88/#89/#91/#92解消又はregistry公開と誤認しない。

- [x] 最新coreに対して親が固定KatanA oracleをRust 1.99.1で再実行し、3 tests / 12,720 comparisonsが成功した（session 19746）。source-closure関連の最新457 testsも成功した（session 93095）。これはCI・全workspace・全操作受入を代替しない。
- [x] Storybook hostの検索scopeを固定referenceと対応するMarkdownTextへ修正し、実host queryイベントからURL/HTML属性を除外し本文・日本語⭐️・codeを含める回帰が成功した。case/whole-word/regexの意味論と検索置換は追加機能として区別する。
- [x] KUC status leaseへhost由来のdirty/cleanを接続した。descriptorと編集→undoの状態回帰は成功し、未保存文書を保存済みと偽らないUnmodified/Unsaved changesを使用する。正式UIのAccessKit値の観測は未完了であり別途残す。

- [x] neutral coreの編集transaction/undo/redo、Markdown操作、検索/置換を実装し、Rust 1.99.1でunit 41件とdoctest 37件が成功した。固定KatanA公開Markdown処理との独立比較は12,720ケースで一致した。これは論理編集処理の証拠であり、native IMEやStorybook全機能の証拠ではない。
- [x] 独立hostの初期検索結果を実計算へ変更し、空の検索summaryによるKUC初期描画失敗を解消した。hostの12 unit testsが成功した。行番号はKUC automatic gutter、操作アイコンはKUC catalogを使用し、独自描画を追加していない。
- [ ] 正式Storybookの実KUC操作回帰は5件中2件成功・3件失敗。Boldは本文/選択/履歴へ反映されるが、後続Undoとreplace-oneクリックはtyped eventが発生せず、replace-allは置換入力へのTab focusが成立しない。locator、clip/overflow、retained state、host接続を切り分けて修正する。直接engineを呼ぶ代替テストで成功扱いしない。
- [ ] KUC 0.4.2実行でcaretのみのfloating toolbar対象不在、非空selectionの対象存在を再現した。`tools/kle-kuc-contract-check`をstrict gateに適合させ、再現ログを回収した上で公開契約を確認する。現時点ではnative入力検証ではなく、egui RawInputを使う公開KUC実行検査である。
- [ ] `kuc-collapsed-caret-floating`: state=external_wait、kind=upstream_publication、observed_at=2026-10-20T09:24:45Z。[KUC #91](https://github.com/HiroyukiFuruno/katana-ui-core/issues/91)へ、collapsed caretでの表示設定・操作・readonly/focus/dismissal・既存selection-only互換の契約を依頼した。親のRust 1.99.1 `just kuc-functional-release-check`も対象不在/対照存在を出力してexit 1となった。`check -> kuc-functional-release-check`を公開ゲートへ接続し、ゲートまたは実verifier命令の削除を拒否する2回帰を追加した。release-gate関連92 testsは成功。独立した実装・修正・レビュー作業を停止する理由にはしない。
- [/] Floemの固定Git依存を公開HEAD `1351ffb162faeb8be983f1301d718a0d5fb59c27`へ更新し、Rust 1.99.1で対象adapter checkが成功した。全workspaceの最新検証と公開依存監査は引き続き必要。block 0.1.6のfuture incompatibility警告を解消済みとは扱わない。

- [x] ユーザー回答により所有を確定した。再利用するMarkdown編集・検索/置換・undo/redoはUIを持たないKLE本体、アプリ固有の文書状態と接続処理は独立した非公開Storybook host、全汎用UI/文字描画/IME/座標/hit testはKUCとする。詳細設計を`docs/v0-1-0-functional-storybook-host-design.md`とdesign.mdへ反映した。
- [ ] 承認済み所有に沿ってOpenSpec仕様と境界lintを更新し、coreへのUI混入とadapter/hostへの編集アルゴリズム複製を拒否する回帰を追加する。
- [x] KLE neutral coreに検証済み論理範囲、revision/read-only付き編集transactionと本文・選択を復元するundo/redoを実装した。不正境界・stale・外部更新・分岐後redoはcore unit regressionで検査し、UI/native/三OS合格とは区別する。
- [x] KLE coreの全Markdown操作/17 code kindを固定KatanA公開処理と12,720ケースで差分検証した。検索option、巡回、現在一致の単体置換/全件置換はlibrary利用で実装しcore unit regressionが成功した。検索の追加意味論を固定KatanAが実装済みであったと主張しない。
- [ ] 独立hostと正式StorybookをKLE engineへ接続し、実KUC入力から次frame本文/選択/履歴への効果を検査する。表示用sessionとdispatch件数を機能証拠にしない。
- [x] source-analysis.v4のscope/anchor結合後、最新の`just test`はRust 1.99.1でworkspace 845 tests、41 doctestsがexit 0となった（session 30342）。途中のscope-focused run 65796は期待error順序の差で1失敗した履歴を保持し、後続の最新全体成功と区別する。
- [/] 依存更新`just update`を実行し、egui/eframe 0.37.0も評価した。公開KUC 0.4.2はegui 0.36を公開引数に使い、実`cargo check -p katana-language-editor-egui --locked`（session 76385）がroot.showの3箇所で異なるUi型のE0308となったため0.37は不採用。検証を緩和せず最新互換0.36.2へ戻し、registry regex 1.13.1/pulldown-cmark 0.13.4の採用とlockfile再検証を進める。

- [x] Source Anchor Phase2とレビュー修正のbaselineでRust 1.99.1のworkspace 809 tests / 41 doctests、Python diagnostic 41 tests、strict Clippy、AST lint 3件、fmt-check、diff-checkが成功した。最初の全体検査はテスト文字列内コメントのstyle誤検出で失敗し、同一文字列をconcatで保った修正後に再実行した。以後のBranchSyntaxIndex/branch scopeの追加はこの成功結果に含めず、別途再検証する。
- [/] PR #16のcleanup importとlockfile-only監査を`b8c9000`、自repo packageとの区別を`075efd8`、KDV部分欠落診断を`e119c38`へcommitした。main再実行でgovernance 35 tests、diagnostic 41 testsが成功。未push・未reply/resolveであり、指摘解消の公開確認は未完了。
- [ ] PR #16の未解決レビューを修正・検証・push後、各threadへ根拠をreplyしてresolveする。旧指摘はcfg正規化（PRRT_kwDOSTfBTM6njdSl）、sourceに基づくprofile集合（PRRT_kwDOSTfBTM6njdSs）、inline moduleのSelf（PRRT_kwDOSTfBTM6njdSz）、cfg重複採取（PRRT_kwDOSTfBTM6njdS1）、KDVの部分欠落診断（PRRT_kwDOSTfBTM6njdS7）。最新HEAD reviewでcleanupの未import（PRRT_kwDOSTfBTM6uN_oc）、cfg祖先の非活性継承（PRRT_kwDOSTfBTM6uN_oi）、lockfile-only依存更新監査（PRRT_kwDOSTfBTM6uN_op）も追加された。通常CI greenを指摘解消や公開合格に置き換えない。
- [x] HEAD 3af8d35のrelease-preflight run 39375918918はsuccessで完了した。source-closureのexecution-record欠落と全機能未達は別途残る。
- [x] 非公開の`tmp/katana-reference-api-probe/`で固定KatanA revisionの公開MarkdownAuthoringOpsを直接呼び、選択された日本語⭐️のBold変換・byte cursorと17 code block種別を2テストで確認した。Rust 1.99.1の実Cargo test/fmt成功。egui-winitのGit patchは未使用でregistry 0.36.2が解決されており、旧GUI依存全体の完全再現や正式Storybookの合格ではない。
- [x] HEAD `3af8d350400beac9b4c020f4a34bcbc644dd333b`を実hook経由でpushし、Rust 1.99.1のstrict pre-push gateがexit 0となった。CI run 39375919033はmacOS/Windows/Linuxすべて成功。source-closure run 39375918763も三OS captureとanchor emit/validate/uploadが成功したが、execution-record未生成でrelease parityは不合格。通常CI成功と公開完了を区別する。
- [ ] `kuc-final-selection-notification`: state=external_wait、kind=upstream_publication、observed_at=2026-10-20T06:05:41Z。公開0.4.2のKUC通知だけでは入力後caretが9でなく3に残る失敗を再現し、[KUC #88](https://github.com/HiroyukiFuruno/katana-ui-core/issues/88)へ最小再現と受入条件を依頼した。独自caret計算を含んだ旧10件greenは受入根拠から除外する。通知修正版のregistry採用とno-local-math再検査だけがこの依存でblockedとなり、他の独立作業は継続する。
- [ ] `kuc-multiline-accesskit`: state=external_wait、kind=upstream_publication、observed_at=2026-10-20T07:08:35Z。[KUC #89](https://github.com/HiroyukiFuruno/katana-ui-core/issues/89)へhard改行と改行後selectionの修正を依頼した。公開KUC adapter単体で、単一行は成功、TextRun改行数が期待2に対し0、byte 2のanchorが日本語行でなく前行Aの末尾index 1になる2件の失敗を保存した。この契約のregistry修正版採用・再検査だけをblockedとし、ソース検証や他の独立作業は停止しない。
- [x] Source Anchor Phase2 Canonical Attachmentとbranch scopeをsource-analysis.v4へ結合した。必須source_anchors/branch_scopes、固定Gitでのproduction取得、同一JSON bytes/rootへの結合、公開validatorの全source file/AST site/owner/cfg再構築、not_capturedの公開拒否を実装し、workspace 845 tests/41 doctestsが成功した。T2/T3/全branch未解決や実入力証拠はこれで解除せず、新HEADでのCI・公開は未完了。
- [x] source-closure CIへ固定Gitからのanchor emit→canonical authorityによるvalidate→同一run catalog uploadを接続した。3step全体のexact shape・順序・authority/output・skip/shell/env・重複path/stepの改変拒否5テストが成功した。これはworkflow実装の検査であり、新HEADでの実CI成功は未確認。CIの実Rustは1.99.1であることをログで再確認し、同版でもstrict Clippy/fmtがexit 0となった。既存block 0.1.6のfuture-incompat警告は残っている。
- [x] 同じ非公開API試作へKUC検索projectionとtyped search/toolbarイベントを接続した。実KUCのquery入力・単体/全件置換・undo toolbar操作からhost本文/履歴と次frameのAccessKit値を検証し、Rust 1.99.0で9 tests/strict Clippy/fmtが成功した（`tmp/functional-host-api-spike/verification-undo.log`）。最初のliteral一致だけの単体置換、検索option未対応、置換ボタンに限ったread-only検査という制限を設計書に明記した。正式Storybook、production所有判断、全機能踏襲は未完了。
- [x] 認証source anchor catalogのphase1を実装した。生成側が余分な未関連factを残す不具合を修正し、fresh run 39369825320のcanonical source bytesと固定Git blobからemit/validateがともにexit 0となった（`target/source-anchor-smoke-39369825320/catalog-v2.json`）。31 files/423 reference candidates/77 unresolvedを保持し、要件passへ昇格しない。Source Anchor 9件、postcheck 6件、Rust 1.99.0の全779 tests/41 doctests/diagnostic 40件、strict Clippy、AST、fmtが成功した。宣言候補の意味分類と動作routeのphase2結合は未完了。
- [x] 公開KUC APIのhost結合試作を`tmp/functional-host-api-spike/`へ復元し、Rust 1.99.0でfmt、strict Clippy、3テストを実行した。実KUC入力eventから文書効果と次frameの実AccessKit値の完全一致、stale leaseと再消費拒否を確認した。synthetic RawInputであり実IME・正式Storybook・production所有境界の確定ではない。旧lock全文は復元できず再生成した。検証ログは同directoryの`verification.log`に保存した。
- [x] 旧run 39369825317のRust 1.99.1 Clippy失敗（単一要素loop）を修正し、HEAD 3af8d35のrun 39375919033で三OS成功を確認した。旧source run 39369825320および新run 39375918763のexecution-record欠落は別の未完了項目であり、KUC未公開を原因にしない。
- [/] Issue #9のguard/cleanupをprimaryのrelease branchへ再実装した。workspace/member依存の変更検出、実Open Issue、Git trailer、全push ref、公開tag/両registry crate/defaultへの包含、default同期を検査する。Lefthookのscript jobで空commit/変更なしpushも省略せず、実Git+実Lefthookを含む24回帰が成功した当時の記録である。公開後cleanupは未完了。旧dirty worktreeはその後ユーザー承認により破棄済みであり、上の10/20完了記録を参照する。
- [x] 公開KUC 0.4.2のmacOS producer ZIP/binary digestを照合し、OS日本語IMEで`にほんご`を変換・確定した。元artifact、process受領値、数値観測、公開verifier exit 0、未検証範囲を`docs/evidence/2026-10-20-kuc-native-macos/`へ保存した。seedの⭐️表示を⭐️の実入力証明にはしない。三OS/KLE編集/公開attestationは未完了。
- [x] 固定 source-closure と total semantic mapping から `emit-consumer-plan` を生成し、run ID / source-closure bytes hash / profile fingerprint を producer output まで保持する。profile plan は全 candidate の検証後に投影し、未検証の interaction を補完しない。mapping回帰8件・実KUC producer/source-plan回帰・strict Clippy・AST検査を確認した。
- [x] `validate-consumer-artifact` は同じ canonical 入力から期待 plan を再構築し、全 leaf / interaction / profile / run、KUC stage と root revision の順序、media / Unicode hash、receipt の一意性、path / symlink を検証する。2-stage metadata契約と改変拒否5テストを確認した。canonical record の生成・公開合格とは区別する。
- [x] execution kind を `katana_host` / `kuc_consumer_artifact` に分け、旧記録はhost扱い、未知kindは拒否、KUC実行ではhost coverageが成立しないことを3回帰で確認した。旧receipt形式を拒否する理由から、公開済みKUC #40待ちという誤った外部依存表示を除いた。workspace 706テスト成功、追加intake回帰5件成功。公開gateの新形式受入と全source completenessは未完了。
- [/] 三OS profile の受入結果を canonical execution / Storybook / release evidence へ結合する。`join-consumer-artifacts`と新bundle verifierを実装し、canonical source/mappingから各planを再構築する。profile間receipt再利用、source snapshot/ハッシュ不一致、出力配列不一致、既存出力の置換を拒否する。consumer契約37回帰が成功し、全体729件・doctest41件成功後の追加変更もfocused検証した。これは結合実装の検証であり、実三OSの全leaf生成・full release合格は未完了。run 39358275448は三OS source captureが成功し、KLEのexecution-record未生成で失敗したもので、KUC待ちではない。
- [x] 実run 39229018204のcanonical入力を新joinに渡すと、未解決inventory/T2/T3/structured populationを理由に拒否し、`target/rejected-incomplete-consumer-join`を生成しないことを確認した。既存資料の不完全な解析をpassingへ変換しない。
- [ ] `docs/v0-1-0-source-anchor-design.md`に従って宣言・straightline test・実分岐・未実装extensionを区別し、認証AST anchorと動作routeを生成側／検証側へ接続する。宣言だけで置換やショートカットを対応済みにしない。
- [ ] 同設計書のcfg scope検証に従い、inactive cfgのlexical子分岐へのprofile継承と公開validatorの独立再検証を実装する。現在のline-only spanで曖昧な祖先を推測せず、schema/revision・精密span・入れ子guard・未知predicateの保守的処理を先に固定する。non-cfg拒否の削除だけで検査を通さない。
- [x] 同設計書のMacro Token Recoveryを実装した。元TokenStreamからlist/repeatのvalue/countを巡回し、macro/callbackの未解決根拠とshadowing拒否を保持する。固定`view_commands.rs`の認証fixture（SHA-256 `f73e623798485c5e5e01ddf0cd3300590a957b1b9fe01d043715031aa7c7988a`）で16 itemと利用可否分岐をproduction visitorから採取し、focused 8件・AST/Clippyを確認した。sibling依存・skipはない。全要件の意味分類は未完了。
- [x] 同設計書のStructural Edge Recordingを実装した。既知control-flowだけを型付き経路で記録し、span/kind/symbol/edge IDと全branchを維持する。通常のNone-path edge、未知call、未知branch kindは未解決に残す。enum/通常経路/production visitorの回帰を追加し、validatorの除外追加やunclassified gate緩和は行っていない。
- [x] canonical bindingへ必須`kle.source-analysis.v2`を追加し、欠落・旧revisionのcatalogを拒否する3回帰を追加した。version値を完全性の証明には使わず、既存root/fingerprint/population検査を維持する。
- [ ] 単体/全件置換の実装と実入力検証を[Issue #19](https://github.com/HiroyukiFuruno/katana-language-editor/issues/19)で進める。[Issue #10](https://github.com/HiroyukiFuruno/katana-language-editor/issues/10)の既存sourceの有無の検証とは別の完了条件とし、不存在診断だけでユーザー要件を終えない。KatanA #336の採用後実行を実装開始の前提にしない。
- [ ] run 39229018204 の 283 candidates は全要件の完了母数ではない。未結合 requirement binding 10,213件、未結合 branch 8,342件、未解決 requirement 12件の意味分類を継続する。command inventory / 型宣言 / branch を持たない処理の参照分類と、実装がない user-mandated replace 機能は個別に扱う。件数の削減を完了条件にせず、各要件と実入力・効果の根拠を検証する。

## 2026-10-03 KUC v0.4.1 再開

- [x] 公開済み `katana-ui-core@0.4.1` を registry dependency として取り込み、lockfile を最新互換解決した。KUC V2 の可変 multi-leaf consumer plan を既存の contract artifact に接続し、focused KUC contract test を通過した。
- [x] source-closure / release workflow と publish blocker が KUC `v0.4.1` を固定参照することを検査した。KLE release parity は canonical source-closure artifact 不在で fail-closed することを確認した。
- [x] source-derived leaf と KUC V2 stage の profile-local producer contract を設計書に固定し、`kle.consumer-artifact-plan.v1` を受ける KLE producer を実装した。producer は重複 leaf、未知 interaction、profile drift、既存 output を拒否し、KUC が生成した numbered PNG、SHA-256、AccessKit、Unicode evidence だけを `kle-consumer-artifact-evidence.v1` へ記録する。
- [x] KUC Issue #81 の完了条件、`katana-ui-core@0.4.1` の公開registry、公開releaseを再確認した。KUC manifest の `native_ime_measured=false` は実機IME計測の未取得を表す制約であり、KLE consumer integration の再開条件ではない。
- [x] source leaf から KUC stage への境界と拒否条件を `docs/v0-1-0-source-kuc-mapping-design.md` に固定した。source candidate/action/branch/profile を推測で補完せず、全件一意かつ source SHA・branch span・excerpt hash が一致する semantic evidence を持つ mapping だけを受理する。
- [x] canonical leaf/source-closure/branch-catalog を再検証して、全 candidate の immutable source evidence を出力する `emit-generic-annotation-catalog` を追加した。この catalog は producer 入力ではなく、interaction class や passing status を含まないため、根拠のない semantic mapping を通過させない。
- [x] source-closure CI が固定 KatanA SHA の generic interaction annotation catalog を release parity gate より前に同一 run artifact として保存するようにした。catalog は未注釈 candidate の診断入力であり、release artifact や passing evidence には扱わない。
- [/] source-closure canonical join を実装中である。未解決 leaf を passing に昇格させず、verified generic interaction mapping がない限り producer workflow を起動しない。
- [/] `emit-consumer-plan` で canonical binding と total mapping を再検証し、profile-local producer wire plan を生成する。mapping の意味根拠、三OS実行、canonical join の完成とは区別する。
- [ ] 各 canonical source leaf の verified generic interaction mapping を source closure から生成し、macOS / Windows / Linux の KUC producer artifact を生成する。
- [ ] KUC producer artifact を source-closure が検証して `execution-record.json` / `storybook-artifacts.json` と canonical media へ結合し、既存 `kle-release` validator を通す。
- [/] Floem の最新公開revision `1351ffb162faeb8be983f1301d718a0d5fb59c27` を調査したが、依然 `wgpu 27 -> metal 0.32 -> block 0.1.6` を含む。Issue #15 の完了条件を満たす上流公開版が出るまで、release dependency gate は external wait とする。`[patch]`、監査除外、future-incompatibility の緩和は行わない。
- [ ] 実 KatanA host E2E、release gate、Draft PR review、公開、downstream adoption、Issue closure、branch cleanup を完了する。

## 2026-09-05 再開時の入口

- [x] カーソル下流の直接callHierarchy診断とmodifier参照を追加した。実LSP3rootから19target record/33callsiteを採取し、epaint8targetは固定Cargo.lockのarchive、tar member、展開済みbytes一致時のみsource identityとして認証する。target名の意味解決、再帰closure/native/KUC比較は未完了。

- [x] カーソル移動の限定参照を追加した。認証済みcursor_rangeへの実LSP4辺と構造化owner rangeを確認し、実eguiの選択解除/Shift選択/HomeEnd/command+A/未押下/Unicode位置の8参照を追加。main全体601成功/1失敗（検索Close）、静的検査/Python23/doctest41成功。全navigation分岐、KUC比較、native/AXの未解決範囲は保持する。

- [x] 外部仕様解析の完了誤判定を修正した。canonical/diagnostic共通producerで未採取の推移的semantic closureを保持し、全認証Rust sourceのSHAを出力する。公開validatorの外部依存未検査も修正し、RC/KLE公開/採用後の各modeで欠落・未完了を拒否する。main最終静的検査/41 doctests成功、全体593成功/1失敗（検索Close）。実診断r29/r30一致、114file/5symbol/14invocation。全semantic解析・実入力は未完了。

- [x] 色診断literal/hint要件を実装した。構造化field・escape付きreport、同一SourceFileのAST span原文、UTF-8/CRLF/複数行、empty/範囲外spanのfail-closedと部分結果破棄を検証。明示specのhsl/hsla検出漏れも修正。最終静的検査/41 doctests成功、全体573成功/1失敗（検索Close）。editor互換性や公開の完成ではない。
- [x] 旧theme5型とroot/types exportを除去した。10独立compile-failとstyle所有権ASTを検証し、literal color lintの案内をKUC/host境界へ同期。発見したallow/path名によるproduction検査回避も撤去し、属性/実SourceFile fixtureで回帰した。最終静的検査/41 doctests成功、全体559成功/1失敗（検索Close）。色roleと切替の実証拠は未完了のまま。
- [x] generic presentation field除去: EditorConfig/Inputのtheme/strings/localeを除去し、未接続の旧StorybookConfigFactoryを撤去した。6独立field拒否/constructor正例/ASTを検証、最終静的検査/31 doctests/native smoke成功、全体545成功/1失敗（検索Close）。色・翻訳・RTLの機能要件はKUC/hostの未完了証跡として維持する。
- [x] 限定依存更新: KUC registry `0.3.5 -> 0.3.6`、CI/ref、release-blocker契約を同期した。KUC #40のfull artifact未実装は完了扱いにしない。
- [x] 2026-09-07 compatible dependency update: `cargo upgrade -i` / `cargo update`でKUC registry requirementとlock解決を`0.3.6 -> 0.3.7`へ更新し、crossbeam / ipnet / redoxの最新互換版をlockfileへ解決した。release / source-closure workflowと公開契約も同じKUC版へ同期し、`cargo check --workspace --all-targets --locked`を通過した。KUC Storybook contractは`Continuation(Search(CloseNotApplied))`を再現して失敗し、KUC #44をKLEで隠蔽しない。Floem HEADは依然`wgpu -> metal -> block 0.1.6`を含みfuture-incompatibilityを残すため、依存更新をrelease完了とは扱わない。
- [x] 2026-09-10 compatible dependency update: 公開registry `katana-ui-core 0.3.8`へrequirementとlock解決を更新し、local KUC manifest実行をKLEのregistry consumer contract gateから除去した。macOSで`cargo run -p kle-storybook -- --contract-check`と`cargo test -p kle-storybook --locked kuc -- --test-threads=1`（4 passed）を確認した。KUC #40の`ConsumerArtifactPlanV1`はopaque presentation tokenを直接要求する一方、neutral host projection leaseからtokenを渡すpublic bridgeを提供しないため、KLEがtoken/RawInput/rendererを偽造せずにconsumer-defined full artifactを発行することはまだできない。この不足をKUC taskへhandoffし、三OS artifact evidenceは未完了のまま維持する。
- [/] 2026-09-12 registry dependency update: 公開registry `katana-ui-core =0.3.9`へexact pinとlock解決を更新し、`just update`で残る直接・推移依存も最新互換版へ更新した。KUC公開bridge `ConsumerArtifactStageBinding::from_host_projection_lease`だけでfull editor sequenceを組み立て、KLEがtoken/RawInput/renderer/font policyを所有しないconsumer artifact pathを追加した。`cargo test -p kle-storybook --locked -- --test-threads=1`は43 passed、source-closure/release-gate静的テストも通過した。しかしmacOSの実行`just kuc-contract-check`は公開KUC `ConsumerArtifactPlanIssuer::new()`のdefault Unicode optionsがunpinのため`ColorEmojiUnpinned { profile_id: "macos" }`で停止する。KLEでplatform font hashを補完せず、KUC taskへhandoffした。`release-blocker-audit`は`kuc-consumer-artifact`としてこの実行失敗を必ず列挙する。KUC修正版の公開とmacOS/Windows/Linuxの正確な`⭐️`色glyph・IME・計測・hit-test evidenceが揃うまで本項とreleaseは未完了。
- [/] 2026-09-14 KUC #57 acceptance: 公開registry `katana-ui-core =0.3.11`へのみ更新する。KLEはconsumer側からplatform policy/font hashを注入せず、`ConsumerArtifactPlanIssuer::new()`のdefault issuerを使う`just kuc-contract-check`で、full editor sequenceの日本語IME・正確な`⭐️` (`U+2B50 U+FE0F`)・計測・hit-test evidenceを再受入する。KUC Release v0.3.11 / crates.io の公開 checksum `45eacea577b7a36cbdc7aecbcabbe56ebce11239ae9e6d36f4f244fdabbf6557` を受領済み。実行結果と三OS evidenceは本行の後続検証で確定するまで未完了とする。
  - 2026-09-14 macOS registry consumer acceptance: `just kuc-contract-check` は exit 0。`kle-storybook --contract-check` が immutable artifact `target/acceptance/kle-storybook-consumer-artifact/run-61701-1789330717150407000` を生成し、focused KUC suite は 5 passed / 39 filtered / 179.05s で終了した。KLE は default issuer のみを用い、font/hash/platform policy を注入していない。Windows/Linux 実入力・色glyph evidence と KLE release gate は未完了のまま維持する。
- [/] 2026-09-30 registry dependency update: `katana-ui-core =0.3.17` と lockfile を更新し、`just check-types` と macOS の `just kuc-contract-check`（5 passed / 39 filtered）を再実行した。KUC #66 の Linux color-emoji hash 修正は `0.3.13` に公開済みである。KUC #65 は KLE の source-leaf inventory / fixture / host E2E responsibility を確認して close されたが、公開 `ConsumerArtifactPlanV1` は ten-stage `FULL_EDITOR_SEQUENCE` を各一度だけ要求するため、多数の source-derived leaf へ distinct stage を発行できない。この generic multi-stage API 要求は [KUC #79](https://github.com/HiroyukiFuruno/katana-ui-core/issues/79) として起票した。KLE はこの mismatch を fail-closed のまま追跡し、local renderer、synthetic stage reuse、path/git KUC dependency を追加しない。三OS実入力証跡、source-leaf/KUC-stage/execution-media record の一対一結合、canonical source-closure artifact、`kle-release` は未完了である。
- [x] 2026-09-30 Release workflow source-closure handoff: Release run は reusable `source-closure` を `needs` で実行し、同一 `github.run_id` の assemble artifact を download して canonical artifact directory を `release-check` へ渡す。artifact 名は failed job の re-run で再利用できるよう `github.run_attempt` を含めない一方、artifact 内容の `SOURCE_CLOSURE_RUN_ID` は attempt provenance を保持する。別 workflow run の artifact や未取得 artifact を release evidence として扱わず、tag audit は `git ls-remote` の `ref -> object-id` 解決で annotated/lightweight tag の両方を検証することを static regression で確認する。artifact 内容の leaf/KUC/execution/media 結合は KUC #79 と三OS実入力証跡が揃うまで未完了。
- [x] 2026-09-30 reusable source-closure native-host isolation: protected native host E2E は manual `workflow_dispatch` の明示 `run_native_host_e2e=true` だけで起動し、Release の reusable call では既定 `false` を用いる。KatanA #336 の公開後 physical host E2E を公開前 Release に混入させない。
- [x] 2026-09-30 native host artifact layout handoff: assemble job は canonical artifact とは別に native physical test が要求する `target/source-closure/{artifacts,profiles/macos-latest/probe.json}` layout を同一 run artifact として upload し、native job は同 layout をそこへ download する。artifact 名は `github.run_id` だけで固定し、failed-job rerun でも先行 assemble の layout を再利用する。source-derived target、context-menu manifest、macOS probe の未取得・別 run・環境変数注入を許可しない。
- [x] 2026-09-30 source-closure rerun consistency: capture ID は `github.run_id` に固定し、profile/assembled/native layout artifact は `overwrite: true` で同一 workflow run の full rerun を許可する。failed-job rerun で成功済み profile の capture ID を不整合にせず、再実行で artifact upload collision を起こさない。
- [x] 2026-09-30 physical launcher PID correctness: native workflow は fixed checkout を `KATANA_REPO=../katana` として渡す。`KatanACommand` は `cargo build` 後に実 KatanA binary を直接 spawn し、その PID だけを AX observation と terminate に使う。Cargo wrapper の PID を GUI process として扱わない。
- [x] 2026-09-30 native initial-window observation: KatanA process 起動と AX observer 登録の間に初期 window が作成済みでも、`AxApplicationElement` が `AXWindows` を fail-closed に照会して初期 window の存在を受理する。後続の native dialog は従来どおり新規 `AXWindowCreated` 通知だけを待機し、初期 window を dialog 成功へ流用しない。physical integration targets の compile と host crate unit を確認し、fixed revision checkout を要する actual physical execution は protected macOS runner の source-closure evidence に残す。
- [x] 2026-09-30 release source-closure predicate: reusable `source-closure` job は release job と同じ manual/release-branch merged predicate を持ち、通常の closed PR では三OS capture を起動しない。static release-gate regression で predicate 欠落を拒否する。
- [x] 2026-09-30 Unicode evidence structural validation: KUC consumer artifact の JSON を構造化して schema/version、`⭐️` VS16 grapheme、IME preedit/commit、正の caret/star bounds、star hit-test、色 pixel count を検証する。空 object/array や scalar 名の文字列一致だけでは通過しない。
- [x] 2026-09-30 KDV follow-up API audit hardening: KDV preset follow-up 判定は docs/comments/fixtures を含む再帰文字列検索を廃止し、`crates`/`tools` の対応 Rust module 内にある public API declaration だけを受理する。現行KDVで不足なら follow-up required を維持する。
- [x] 2026-09-30 KDV unrestricted API audit: preset API audit は `pub(crate)`、`pub(super)`、`pub(in ...)` を public API と見なさず、root `lib.rs` の `pub mod` export を持つ無修飾 `pub fn` だけを候補にする。root manifest を起点とする `cargo metadata` で active library target、`src_path`、KDVが解決する `katana-language-editor` package を特定し、一時外部 consumer の `cargo check` で API を検証する。temporary KDV fixture で unrestricted typed free function の成功、`pub(crate)` declaration、private module export、workspace member ではない crate、`impl` 内の `pub fn` の follow-up required を回帰する。具体的な戻り値と package identity は後続の型・identity audit で固定する。
- [x] 2026-09-30 KDV preset 型・package identity audit: KLE が公開しない `EditorSettings` を settings preset 契約から除去し、`settings::default_editor()` は KDV host-owned `ViewerSettingsState` を返す場合だけ受理する。`Strings`/`Locale` は KDV が metadata で解決した KLE source identity を consumer でも使用し、path source は同 path、registry source は exact registry version を指定して別 crate instance を作らない。unsupported source は fail-closed とする。fixture は不正 settings 型と registry identity 生成を回帰し、macOS native dialog は `AXSheet`/`AXDialog` role 又は `AXWindow` + `AXDialog` subrole だけを受理する。
- [x] 2026-09-30 KDV preset diagnostic cross-platform execution: Python contract test は Bash follow-up script を明示的に `bash` で起動し、`PATH` の tool 除外には `os.pathsep` を用いる。Windows で shell script を直接 exec して `WinError 193` となる経路を許可しない。
- [x] 2026-09-30 KDV preset no-rg isolation: no-`rg` regression は `rg` と同居する PATH directory を一括除外せず、必要な Shell/Cargo/Python/Unix utility だけを一時 PATH に明示する。Bash を失わせず、script が `rg` 非依存であることを検証する。
- [x] 2026-09-30 KDV preset Windows shell selection: Windows runner では WSL launcher ではなく Git for Windows の `bash.exe` を優先し、no-`rg` isolation 内の nested `bash` invocation も同一 Bash を利用可能にする。
- [x] 2026-09-30 KDV preset Windows executable isolation: no-`rg` isolated PATH の symlink 名は解決済み executable の suffix を保持し、Windows の `cargo`/`python3` native executable lookup を壊さない。
- [x] 2026-09-30 KDV resolved dependency identity: audited KDV library の resolve node を起点に `katana_language_editor` dependency package ID を特定し、workspace 全体の name-only 検索で別版・別source KLEを選ばない。
- [x] 2026-09-30 KDV resolved dependency alias: cargo metadata resolve node の dependency name は hyphen/underscore 双方を許容し、package ID の edge traversal を維持する。
- [x] 2026-09-30 native AX readiness: `AXWindowCreated` 後は source-derived locator と workspace frame を条件成立まで bounded retry し、window existence を UI subtree readiness と誤認しない。
- [x] 2026-09-30 idempotent release retry gate: `release-preflight-check` は初回公開前の `assert-crates-not-published` を維持する。Release workflow の `release-check` は remote tag が存在しないときだけ同 assertion を実行し、同一 HEAD を指す既存 tag だけが partial crates.io publication の idempotent resume へ進める。tag の不存在/不一致を公開済み crate で通過させない。
- [x] 2026-09-30 physical native dialog observation: initial KatanA window は `AnyWindow` observer で別途確認し、Open Workspace click 後の observer は `AXWindowCreated` callback が element の `AXRole` を読み `AXSheet`/`AXDialog` だけを native dialog と受理する。`AXWindow`/`AXPopover` 等では成功にしない。実 physical execution は source-closure 三OS artifact と fixed detached KatanA checkout が揃うまで未完了とする。
- [/] 2026-09-13 KUC #54 execution: registry source と checksum `1180cf3ff66d8f030179f60633aec012885047434676c85db4eca38f27d69d54` を lockfile で確認し、`just kuc-contract-check` は終了コード0で通過した。KUC public default issuer に対する consumer artifact は immutable run directory `target/acceptance/kle-storybook-consumer-artifact/run-3455-1789261055299844000` に出力され、`cargo test -p kle-storybook --locked kuc -- --test-threads=1` は 5 passed / 39 filtered / 113.07s。KLEはKUCが所有する retained action target だけを opaque binding に用い、font policy/RawInput/rendererを追加していない。macOS local accept は成立したが、Windows/Linux実入力と色glyphの独立証跡、KLE full release gateは未完了とする。
- [/] 2026-09-13 dependency compatibility blocker: `just release-blocker-audit` は KUC consumer artifact blocker を列挙しなくなったが、Floem main `778bb5f2aa08429e579ee2e6ac97e84fbf18b618` の `wgpu 27.0.1 -> metal 0.32.0 -> block 0.1.6` 経路を future-incompatibility として fail-closed で列挙した。Floem HEAD は同revisionであり、KLE local `[patch]`、監査除外、lint緩和は行わない。公開済み上流更新を取り込むため [Issue #15](https://github.com/HiroyukiFuruno/katana-language-editor/issues/15) を起票した。解消後は依存更新と全strict gateを再実行する。
- [x] 2026-09-20 source-closure / cross-platform gate repair: `--canonical-root artifacts` に対してpublication側が `artifacts/` を二重付加していたため、canonical destinationを `artifacts/v0-1-0/source-closure-input/<fixed-katana-revision>` に修正し、出力先を固定する回帰を追加した。Windowsではdiagnostic fixtureがUnix絶対pathをURI化しており、`Path.as_uri()`が相対pathとして拒否されたため、全fixtureをOS絶対file URIへ統一し、epaint URI parserもWindows drive pathを保持する。CIで次に検出したsource/archive認証の相違は、fixtureの`write_text()`がWindowsでCRLFを生成しtar memberのLF bytesと異なることによるため、fixtureも`write_bytes(utf8)`へ固定した。運用のbyte-exact認証は緩和しない。release-preflight/release workflowには固定KatanA SHAのread-only checkoutを加え、source-bound unit testの参照rootを保証する。さらにCIで検出したhard-coded local KatanA pathを固定revision cacheへ置換し、workflow checkoutとunit testの参照rootを同一化した。test-and-buildもKLEと固定KatanAを兄弟checkoutとして固定し、KLEのAST検査が外部参照を走査しないことをworkflow契約と4件の回帰で検証する。diagnostic 37件、workspace 649件/41 doctest、fmt、strict Clippy、AST、release-gate 50件、publication contract 5件は成功した。実3 OS workflow証跡はpush後に再評価し、Floem #15は未完のまま維持する。
- [x] 隔離probe: KUC `0.3.6` の `egui + text-raster` をRust `1.97.1`で実コンパイルし、`tinyvec 1.13.2`を確認。`1.12.0` pinは不要と判定。
- [x] `scripts/release/publish-crates.sh` を含む公開契約を KUC `0.3.6` に同期した。
- [x] R4 T1: 検証済み requirement source alias の入力 API と 7 回帰 tests を実装した。全 branch との結合・要件網羅性の証明は後続 T2 以降であり未完了。
- [x] test fixture の同時刻衝突と既存 path の誤削除を防ぐ排他的予約、および 2 回帰 tests を追加した。最終 fmt / workspace 380 tests / lint / AST 検査は合格。
- [/] R7 公開境界を実装する。KLE 公開前は source-derived 全 leaf、三 OS profile、KUC opaque receipt の `kle-release` evidence だけを fail-closed で検証し、KatanA #336 host E2E は final v0.1.0 公開後の `downstream-full` に分離する。KLE 所有の全 leaf 検証は減らさない。公開KUC `0.3.11` のgeneric consumer planは利用可能だが、現KLEはsynthetic stage IDを使いsource leafと結合していない。さらにv1 issuerは10 generic interactionを一度ずつしか許可せず、固定KatanAの多数のsource-derived leafへdistinct stageを発行できない。`docs/v0-1-0-full-storybook-artifact-design.md`でsource leaf、generic interaction、KUC stage、execution/media recordの一対一結合と三OS assembler契約を先に固定し、KUCのgeneric multi-leaf plan APIを [KUC #65](https://github.com/HiroyukiFuruno/katana-ui-core/issues/65) としてIssue化した。加えてCIのUbuntu実行では公開KUC `0.3.11` がLinux color emoji expected hash欠落でfail-closedしたため、KUC所有の修正を [KUC #66](https://github.com/HiroyukiFuruno/katana-ui-core/issues/66) としてIssue化した。公開KUC版を取り込みKLE join/producerとcanonical artifact生成を実装するまで、`kle-release` は現在も意図して失敗する。

最新の状態・作業順・検証結果は `docs/v0-1-0-resume-plan-2026-09-05.md` を参照する。
- [x] neutral provider接続: trait/errorをneutralへ一本化し、adapterは実KUC Leaseの等価制約と同一定義の再exportを使う。neutral consumer、型同一性、6 doctests、実KUC同期回帰を確認。全体unitは検索Closeで535成功/1失敗のため公開完了ではない。
- [x] provider定義所有権のAST検査: 正規neutral module外の同名trait/型の再定義を拒否し、re-exportと文字列は許可する。nested/private/raw identifier、tests名のpath、正規owner、通常rule runnerの適用を5回帰で検査し、mainのfmt/Clippy/AST再検証で成功。全機能互換や別名の意味的複製までを証明するものではない。
- [x] R4 T2/T3: source SHA / branch span / action definition-construction-dispatch の候補を結合し、未対応を保持する診断CLIを実装した。要件表の完全/相対/brace/directory参照も同じ診断へ接続し、145行・215 source bindingを出力した。候補をpassingへ昇格しない。
- [x] 追加差分の全体検証: workspace 426 tests、fmt、strict Clippy、AST、coverage (line 76.20%) が合格。固定ソース診断2回のJSON bytesが一致し、KatanA checkoutはcleanのままである。
- [ ] R4 T4: 44の未解決要件行、7,358の未結合構文候補、未解決action/外部依存を意味分類し、全source-derived leafへ接続する。診断件数を機能数や達成率に読み替えず、KUC #40 / KatanA #336待ちにはしない。
- [x] R4 T4 限定参照修正: preview/diagnostic の暗黙参照・誤パス、診断の参照上書き、完全修飾AppAction候補の欠落を修正した。最新428 tests/fmt/strict Clippy/AST合格。r9/r10診断はbytes一致、未解決要件参照23行・未結合構文7,285・修飾action未解決80件。意味解析と実装証拠の完成ではない。
- [x] R4 T4 join入力整合性: 全root14項目、source path/branch ID重複、未走査source参照を結合前に拒否する。空集合のroot変異と正常no-matchを検証し、435 workspace tests/fmt/strict Clippy/AST合格。
- [x] R4 T4 canonical joinの生成・整合性接続: materializerは構造化inventory/T2/T3から候補を生成し、全reportをleaf-manifestの必須payloadとして保持する。再構築照合、候補とleafの1対1 provenance、欠落/未知field拒否、未解決を残したrelease拒否を実装した。旧文字列joinはtest-only。459 workspace tests/fmt/strict Clippy/AST合格。意味分類・実入力・公開の完成ではない。
- [ ] R4 T4 semantic enrichment: 構造化候補を根拠付きのobservable leaf、KUC公開入力/opaque outcome/Storybook stageと結合する。現producerのunresolved action/UI/effectを実証拠なしでpassingへ変更しない。T3のsource facts全採取とartifact公開時の中断耐性も別途検証する。
- [x] R4 T4a action origin限定投影: 構造化candidateの検証済みdefinition/construction/dispatch factsからのみ`katana:AppAction::<variant>`をcandidate leafへ投影した。空/不正variant、candidate provenance改竄、重複を拒否する。handler/effect/KUC/Storybook/host evidence、terminal status、release validatorは変更していない。
- [x] R4 T4b unbound branch構造分類: materialize済み`BranchRecord`のsymbol/kind/condition/profile/cfg predicate/incoming edge factsを未結合記録へ保持した。各fieldのコピーとfingerprint変化を検査する。binding、reachable effect、KUC/Storybook/host evidence、candidate status、release validatorは変更していない。
- [x] R4 T4c unresolved scan edge構造分類: `SourceActionUnresolved`へ既存scan edgeのkindを専用fieldとして保持し、reason文字列を再解析せず分類する。空白のみのkindを拒否し、sort/fingerprint変化を回帰検査した。action route/effect/KUC/Storybook/host evidence、status、release validatorは変更していない。
- [x] R4 T4d unresolved scan edge詳細構造分類: scan stateの`ClosureEdge.to_symbol`を`source_edge_detail`として保持した。kind/detailの空白値を拒否し、sort/fingerprint/順序を回帰検査した。detailをtarget、解決、到達可能性、action route/effect/KUC/Storybook/host evidence、status、release validatorへ昇格していない。
- [x] R4 T4e lexical resolution結果構造分類: `LexicalResolution`由来のclosed statusをedge生成時に保持し、scan edgeへ転記した。unknown enum decodeを拒否し、sort/fingerprint/順序を回帰検査した。to_path、外部dependency、実行可能性、action route/effect/KUC/Storybook/host evidence、status、release validatorへ昇格していない。同名free functionの名前解決はshadowing scopeを証明できないため対象外とする。
- [x] R4 T4f source closure既走査target back edge: target pathが既に同一scan stateでrecord済みならpendingへ追加せず、false unresolvedを防ぐ。候補pathはcanonicalizeしてcase-insensitive filesystem上でもinventoryと同じ実体pathへ正規化する。既走査back edgeと正規化pathを回帰検査し、fixed KatanA r7で`local` false unresolved 0件を確認した。未走査/失敗target、source hash、edge kind/symbol/effect、実行到達性、action route/KUC/Storybook/host evidence、status、release validatorを変更しない。
- [x] R4 T4g external TextEdit builder-to-show entry: 明示的な`TextEdit::multiline`由来の同一closure scope局所bindingだけから`show`呼出しを採取し、egui source definitionとKatanA invocationを追加した。shadowing、outer/inner closure越境、別型の`show`を回帰で拒否し、fixed KatanA r10で`text_edit.rs:66`の1辺を確認した。一般型推論、macro越境、show内部の推移、input/IME/layout/effect、KUC/Storybook/host evidence、status、release validatorを変更しない。
- [x] R4 T4h-a external direct semantic edge: 認証済みegui sourceのseed definitionから、同一file free function、source集合で一意なassociated function、明示型parameter receiverのmethodだけを構造edgeとして採取し、fingerprint入力へ追加した。closure/untyped receiverを拒否する回帰を追加し、fixed KatanA r12で`load_state -> TextEditState::load`、`store_state -> TextEditState::store`、`show -> TextEditState::load`を確認した。全推移、input/IME/layout/effect、KUC/Storybook/host evidence、status、release validatorを変更しない。
- [x] R4 T4h-b same-scope exact initializer: 同一blockで先行する、source集合で一意かつ明示return typeが`Type`/`Self`の非chain associated callだけをplain bindingの型として保持した。shadowingで型を消去し、closure/untyped receiver/chainを拒否する回帰を追加した。fixed KatanA r13では`TextEditState::load(...).unwrap_or_default()`を型確定と誤認せず、direct edge数12件と`store_state -> TextEditState::store`を確認した。全推移、input/IME/layout/effect、KUC/Storybook/host evidence、status、release validatorを変更しない。
- [x] R4 T4h-c derived Option wrapper and clone chain: source集合で一意な`Option<Type|Self>` return、同一sourceの一意な`#[derive(Default)] struct Type`、引数なし`unwrap_or_default()`だけをplain bindingの型として採取した。さらに一意な`#[derive(Clone)]`を確認した同型の引数なし`clone()`一段だけをtype-preserving receiverとして許可し、全他chainを拒否する回帰を追加した。fixed KatanA r14で`TextEdit::show -> TextEditState::store`（builder.rs:951）を追加し、direct edge数13件・`complete=false`を確認した。全推移、input/IME/layout/effect、KUC/Storybook/host evidence、status、release validatorを変更しない。
- [x] R4 T4h-d unique Ui reference receiver: `TextEdit::show`の明示`&Ui` parameterから、source集合で唯一のnon-generic `struct Ui` と唯一のnon-generic inherent `Ui::ctx(&self)`だけをdirect edgeに採取した。trait/alias/複数候補、`&&Ui`、qualified/generic type、shadow、macro、destructuring、deferred scope、receiver chainを拒否する回帰を追加した。fixed KatanA r16で`TextEdit::show -> Ui::ctx`の4span（builder.rs:534/930/951/990）を確認し、`complete=false`を維持した。ctxの戻り値・その先の呼出し、input/IME/layout/effect、KUC/Storybook/host evidence、status、release validatorを変更しない。
- [x] R4 T4h-e inner Ui-to-Context receiver: `TextEdit::show`の明示`&Ui` parameterから、唯一のnon-generic inherent `Ui::ctx(&self) -> &Context`と唯一のnon-generic inherent `Context::method(&self, ...)`を確認した`ui.ctx().method(...)`の内側callだけをdirect edgeとして採取した。outer chainは解析せず、trait/alias/複数候補/generic/値receiver/shadow/macro/closure/patternを拒否する回帰を追加した。fixed KatanA r17で`TextEdit::show -> Context::layer_transform_to_global`（builder.rs:930-932）を確認し、`complete=false`を維持した。outer chainの結果、input/IME/layout/effect、KUC/Storybook/host evidence、status、release validatorを変更しない。
- [x] R4 T4h-f invoked local closure callback: `TextEdit::show`直下の一意なlocal closure bindingが、同一fileで一意なfree functionを呼び、同じblockから直接invokeされる場合だけcallback内のfree callをdirect edgeへ採取した。closureの実行回数、captured state、引数、branch、input/effectを解決せず、nested closure/macro及び同名bindingを受理しない。fixed KatanA r18で`TextEdit::show -> events`（builder.rs:565-582）を確認し、`complete=false`を維持した。
- [/] R4 T4h external direct semantic edge: 未分類wrapper/method chain、複数候補、cross-file unqualified function、field/tuple/pattern binding、shadowing/closure/macro/trait/dynamic dispatchの構造的な分類と、全推移への接続は未完了。T4h-a/b/c/d/e/fだけでsemantic closureを完了扱いにしない。
- [x] 構造化T2/T3の診断接続: `source_leaf_candidates`を実装し、全root/fingerprint/source SHA/span、重複・未知参照、精度過大表示を検査する。未結合項目も保持する。最終445 tests/fmt/strict Clippy/AST合格、実診断r14/r15のJSON bytes一致。canonical採用や実行証拠の完了ではない。
- [ ] R4 T4 外部semantic closure: 認証済み全114Rust fileのSHA保持と、5入口だけでcompleteにしない共通producer/public validatorを実装済み。`cursor_range.on_event`、input filtering、text mutationへの推移的解析と各branch/実行leaf照合は未完了。symbol evidenceは依然5入口に限定される。固定registry checksum/source SHAと各branch根拠が必要で、KUCの汎用実装をKLEへ複製しない。
- [x] 固定egui削除の限定実行参照: 検証専用dev-dependencyと実Context/RawInput/TextEdit/Stringによる8テストを追加した。lock identity、通常削除、選択、read-only、境界の本文不変/changed通知、VS16削除を確認した。KUCのgrapheme要件を弱めず、全delete-branch-familyや三OS実入力の合格証拠にはしない。最新全499 Rust testsと17診断tests、fmt/Clippy/ASTは成功。
- [x] 外部source identity: 固定Cargo.lockのSHAからregistry archiveを認証し、展開先の全Rust path集合とbytesを照合してからASTへ渡す。vendor用checksum台帳の必須化を撤回し、存在時のみ追加の厳格な整合性制約とした。不正path/link/破損footer/サイズ上限、追加・欠落・同時改変を回帰検証した。全486 tests/fmt/Clippy/AST合格、実診断r21でも認証済み5入口を採取した。同時filesystem差替え保護と推移的semantic closureは未完了で、この項目の完了を全機能踏襲と扱わない。
- [x] 外部shortcut入口の修正: 存在しないContext::consume_shortcutではなく、固定KatanAのContext::input_mut closureからInputState::consume_shortcutへ結合する。型由来・shadowing・module import scope・独立seed採取の回帰を追加した。一般Rust型推論と実入力を証明するものではない。
- [x] 固定KatanA invocation診断接続: 同じ固定blob照合済みbytesをvisitorへ渡し、本番Event::Pasteのtuple patternを採取する。未走査だったvendor egui-winitの入力rootを追加し、Git blob identityでdeclared moduleも走査する。491 tests/fmt/Clippy/AST、coverage77.65%、実診断r25/r26一致。14 invocationの採取は全推移解析や三OS実入力の完了ではない。
- [x] 外部pathの限定修正: checksum通常ファイル、POSIX相対path、symlink各要素、canonical containmentを事前検査する。実在する正しいSHAの外部sourceへのtraversal/symlink回帰を含め対象14 tests/main再検証合格。その後archive identityは上記工程で検証済み。同時差替え保護は引き続き未証明。
本書の過去の日付付き記録は当時の証拠であり、現在の合格を意味しない。
KUC 0.3.6 は公開済みで取り込みを開始する。KUC #40、canonical 全 leaf の証拠、
三 OS 実入力、正式公開と cleanup は引き続き未完了。KatanA #336 は公開後の別 Issue。
motion writer の長時間処理は GIF 量子化を実測し、同一出力のビルド最適化を確認した。
tinyvec `1.13.2` は実コンパイルに成功したため非互換の旧断定を撤回する。

## Branch Rule

- **標準ブランチ**: `release/v0.1.0`
- **作業ブランチ**: KatanAシリーズは`release/*`のみ。master直編集、新規worktree作成、通常作業のstash退避は行わない。

---

## 0. katana editor parity 要件を固定する

- [/] 0.1 KatanA が現在持つ editor 要件を可視化し、要件定義書 `docs/v0-1-0-editor-requirements.md` を作成する。初期台帳は作成済みだが、source-derived closure が未生成で、document search と別系統の workspace search（File Name / Markdown Content、include/exclude、history、result select/jump）、host action/data refresh を含む完全な source universe は未確定である。
- [/] 0.2 要件定義書と OpenSpec specs/tasks の差分をなくす。strict validation が OpenSpec 文書構造しか検査せず、canonical source closure/branch/leaf/execution/artifact manifest も未実装のため、完全同期は未達である。
- [/] 0.3 要件ごとに対応する自動検証を紐付け、検証不能な項目を release blocker として残さない。各要件の最低 leaf 表と release blocker は記録済みで、2026-08-27 に `katana-parity-check` の 192 tests は通過した。しかし canonical source-closure provenance は dirty KLE worktree を fail closed し、KUC manifest/lock 不整合により `just check` の KUC contract gate が失敗し、fixed KatanA revision は public KLE bridge を持たない。全 leaf の executable evidence は未接続である。
- [x] 0.4 要件書の short source reference を固定KatanA source identity に閉じる。2026-09-04 に machine-resolvable path の release-gated coverage audit に加え、`docs/v0-1-0-editor-requirement-source-aliases.json` が主表の短縮参照70件を requirement-ID 単位で固定 revision の exact source path へ分類した。`RequirementSourceAliasLedger` は missing/duplicate/stale/unused/external-boundary 偽装、source-universe/root-manifest 未到達を fail-closed にする。alias bytes は capture CLI の必須入力、root provenance の独立 evidence/fingerprint、materialized root identity、Justfile/workflow release-contract regression に接続し、改竄後の hash を合わせても checker ledger と異なる input を拒否する。source-closure 137件、release-gate 40件、AST lint、strict Clippy を通過した。canonical terminal artifact、三OS Storybook、KatanA host E2E の代替ではない。

---

## 1. neutral interface を確定する

- [x] 1.1 `LanguageEditor` trait と DTO（`TextContent` / `EditorConfig` / `CursorPosition` / `Selection` / `EditorEvent` / `EditorOutput`）を本実装向けに拡張する
- [x] 1.2 `katana-language-editor` の `cargo tree` に `egui` が含まれないことを確認する
- [x] 1.3 KatanA が interface crate のみを依存しても型エラーが出ないことを確認する
- [x] 1.4 `EditorConfig` のフィールドは theme / strings / typography / spacing / settings / syntax_highlighter を `Option` ではなく必須として持つ
- [x] 1.5 全 DTO に `#[non_exhaustive]` を付けて将来追加可能にしつつ、必須フィールドの追加で SemVer break が起きないこと（または起きる場合は意図的であること）を docs に明示する

---

## 2. テーマ DI を定義する

- [x] 2.1 `Theme { colors: ColorTokens, dark: bool }` と `ColorTokens`（前景・背景・選択・キャレット・ガター・ハイライト各種 / セマンティック alias 含む）を neutral crate に定義する
- [x] 2.2 `EditorConfig::theme: Theme` を **non-nullable** で受け取る（`Option<Theme>` を許容しない）
- [x] 2.3 host (KDV) 側で `kdv-presets` を提供する前提を docs に明記し、KLE 内に default preset を持たないことを確認する
- [x] 2.4 egui 実装は注入された `Theme` のみで描画し、`egui::Visuals::default()` 直参照を持たない

---

## 3. i18n DI を定義する

- [x] 3.1 `Locale`（言語コード + direction LTR/RTL）と `Strings`（editor が出す全 UI テキストのキー集合）を neutral crate に定義する
- [x] 3.2 `EditorConfig::strings: Strings` / `EditorConfig::locale: Locale` を **non-nullable** で受け取る
- [x] 3.3 host (KDV) が **en preset** を必須で渡す前提を docs に明記し、KLE 内に default 文字列を持たないことを確認する
- [x] 3.4 editor 実装にユーザー可視文字列リテラルが残らないことを CI で検査する（手動レビューでも可、後続 task でルール化）

---

## 4. タイポグラフィ / スペーシング DI を定義する

- [x] 4.1a 旧Typography/Spacingの型定義とroot/types exportを除去した。4独立compile-fail、neutral consumer、同名型再導入のAST拒否を検証した。main最終静的検査/10 doctests成功、全体543成功/1失敗（検索Close）。KUC描画/設定/計測自体の検証とは分離し、4.1全体は未完了。
- [/] 4.1 旧 neutral `Typography`（font family を含む）/`Spacing` は KUC `PlatformFontCatalog` と root-owned layout より前の残骸である。Spark は font discovery/fallback/raster/layout policy を KUC へ移し、KLE config が font family/spacing/pixel policy を所有しないことを AST/API で検証する。2026-08-23: KUC public text-command rootは同一frameの実測metricsを本文、automatic gutter、search input、primary/floating command chrome、context menuへ接続し、RawInputで開いたcontext menuを含むadapter 145件、KUC core 226件、text-raster 27件、format、対象crate strict clippyを通過した。KLE config除去、視覚数値gate、3 OS color glyph、Storybook/host integrationは未達のため本項は未完了。
- [/] 4.2 旧 `EditorConfig::typography` / `spacing` 必須 API は KLE に generic visual policy を残すため完了扱いにしない。host は KUC root に generic presentation capability を渡し、KLE は保存・解釈・fallback しない。
- [/] 4.3 旧 KDV preset 必須化は KLE v0.1.0 の source-of-truth ではない。KDV/KUC 共通の font/visual capability は KUC contract で閉じ、KLE release は KDV-specific preset を前提にしない。
- [x] 4.1/4.2/6.4 限定field除去: EditorConfig/Inputのtypography/spacing/settings fieldと利用側生成を除去し、ASTにprivate/raw identifierを含む再導入拒否を追加した。2026-09-05除去時532 tests/静的検査/coverage77.91%成功。公開型全体は未除去であり、続くStorybook同期修正後の最新全体結果は検索Closeの1失敗 (KUC #44) を含むため、全gate合格としない。

---

## 5. Host 制御 API を公開する

- [/] 5.1 旧 `EditorScrollControl` は KLE に logical row/offset/pixel/range を持たせるため v0.1.0 opaque-root 境界に違反する。Spark は KLE API/実装/テストを削除し、KUC retained scroll と host-issued opaque target のみへ置換する。API 定義済みは完了根拠にしない。
- [/] 5.2 旧 `EditorWriteAccess` は KLE content/range/origin mutation を許すため違反する。Spark は KUC single-consumption input transport と unchanged KatanA host mutation route へ置換し、KLE local write API を残さない。
- [/] 5.3 旧 `EditorViewControl` は KLE focus/read-only state を公開・保持するため違反する。Spark は KUC retained focus/input policy と host-projected capability に置換し、KLE は opaque event transit のみとする。
- [/] 5.4 旧 `EditorHistoryControl` は KLE history ownership を許すため違反する。Spark は KUC generic retained history UI と KatanA authoritative history route へ置換し、KLE の undo/redo state/API を除去する。
- [/] 5.5 旧 `EditorSelectionControl` は KLE cursor/selection/range ownership を許すため違反する。Spark は KUC retained selection と host-authoritative semantic selection route へ置換し、KLE selection API を除去する。
- [/] 5.6 旧 `EditorSearchControl` は KLE query/match/replace/regex semantics を許すため違反する。Spark は KUC `SearchControlStrip` retained UI と one-time transport、KatanA document search host route へ置換する。Replace / Replace All は固定 KatanA source に一般 UI/action route がないため、KatanA host 追加仕様判断まで release blocker とし、KLE local replace/search semantics や KUC への Katana 固有 API 持込みで埋めない。
- [/] 5.7 旧 `EditorClipboardControl` と host-injected `ClipboardBackend` は KLE clipboard ownership を許すため違反する。Spark は KUC payload-minimized transaction と unchanged KatanA native acquisition route へ置換する。
- [/] 5.8 旧 diagnostics/decorations sink は KLE diagnostic/range/hover ownership を許すため違反する。Spark は KUC generic panel/gutter presentation と opaque host-issued targets に置換する。
- [/] 5.9 旧 `EditorAccessibility` は KLE accessibility-tree responsibility を許すため違反する。Spark は KUC root-owned AccessKit snapshot/validation に置換し、KLE accessibility state/API を除去する。
- [/] 5.10 旧 egui MVP の部分対応を `EditorError::Unsupported` に退避させる方針は v0.1.0 full KatanA editor parity と矛盾するため完了扱いを取り消す。Spark は `crates/katana-language-editor-egui/Cargo.toml` の MVP description、`unsupported_controls.rs`、`host_controls.rs`、`search_control.rs`、`tools/kle-storybook/src/host_runtime_helpers.rs` の `Unsupported` success expectation を source-derived actual KUC/KLE/host path に置換する。KatanA source-derived feature または user-mandated replace/replace-all で `Unsupported` を返す release path、又はそれを成功とする test は AST/contract/release gate で fail する。Floem への将来移譲を根拠に v0.1.0 を部分実装にしてはならない。

---

## 6. 設定 IF を定義する

- [x] 6.1a 旧settings7型とroot/types exportを除去し、14独立compile-failとAST再導入拒否を検証した。既存apply_settings検査は未解決型に依存せず、mainの正例exit0/負例E0407で確認。最終静的検査/24 doctests成功、全体544成功/1失敗（検索Close）。hostのautosave/shortcutとKUC表示設定の動作証跡は未完了のまま。
- [/] 6.1 旧 `EditorSettings` は autosave/shortcut/word-wrap/tab/line/font semantics を KLE に集約するため current boundary に違反する。generic KUC input policy と KatanA host document policy を混在させず、KLE state/API から除去する。
- [/] 6.2 旧 `AutosavePolicy` は KatanA document/file lifecycle であり KLE v0.1.0 の API ではない。KLE に timer/dirty/write policy を残さない。
- [/] 6.3 旧 `ShortcutMap` は KatanA `shell_ui_shortcuts` の context/arbitration/modifier-specificity を KLE に複製させるため違反する。KatanA host router と KUC retained text-input reservation の source-derived proof へ置換する。
- [/] 6.4 旧 `EditorConfig::settings` 必須 API は 6.1 と同じ責務混在を固定するため、KUC/host の各 ownership へ解消するまで完了扱いにしない。
- [/] 6.5 旧 `apply_settings` runtime API は KLE generic/document state mutation を許すため違反する。KUC retained presentation policy 又は KatanA host state の各々の既存 route に置換し、KLE に update store を残さない。
- [x] 6.6 限定入口除去: `LanguageEditor::apply_settings`とFloem/interface診断hostの実装・呼出しを除去し、compile-fail doctestを通常unit-test/CIへ接続した。2026-09-05最終526 Rust tests、17 Python、doctest1、fmt/Clippy/AST、coverage77.84%成功。設定DTO/field残骸、KUC/host設定routeと全leaf証明は未完了で、6.5全体を完了にはしない。

---

## 7. ast-lint 拡張: 色リテラル禁止ルール

- [x] 7.1 `kle-linter` に `prohibited-color-literal` ルールを追加する
  - 検出対象（最低限）: `egui::Color32::*`、`#xxx` / `#xxxxxx` / `rgb(...)` / `rgba(...)` 文字列リテラル、`Color::rgb(...)` 系コンストラクタ、Floem 移行後の `floem::peniko::Color` リテラル
  - 例外: `kdv-presets` 配下、テストコード、明示的 `#[allow(kle_lint::prohibited_color_literal)]`
- [/] 7.2 `crates/katana-language-editor*` 配下に新ルールを適用し、違反ゼロにする。2026-08-14 の `just ast-lint` は KLE local `platform_text_surface.rs` を含む責務/色リテラル違反で失敗している。
- [ ] 7.3 `kle-linter` の CI が新ルール込みで通ることを確認する

---

## 8. Floem 移行準備（git dependency 固定）

- [x] 8.1 `crates/katana-language-editor-floem/` skeleton crate を新規追加し、workspace member に加える
- [x] 8.2 ルート `Cargo.toml` の `[workspace.dependencies]` に `floem = { git = "https://github.com/lapce/floem", rev = "<pinned-sha>" }` を追加し、**crates.io の floem は使用しない**ルールを docs / project.md に明文化する
- [x] 8.3 skeleton crate は neutral 契約がコンパイルできることだけを保証し、本実装は v0.2.x で行う旨を README に明記する
- [x] 8.4 `cargo tree -p katana-language-editor-floem | grep floem` が git source を指していることを確認する

---

## 9. KatanA editor 実装を移管する（KatanA full editor parity）

- [/] 9.1 KatanA `katana-ui` editor の UI-framework 非依存契約と egui adapter 範囲を `katana-language-editor` / `katana-language-editor-egui` へ移管する。KLE が KUC generic surface を実消費しない限り完了扱いにしない。固定 KatanA revision は requirement-source であり、KLE の公開前 runtime dependency にはしない。KLE release evidence は source-derived leaf ごとの KLE public input、KUC frame/AccessKit、KLE observable result/no-mutation で閉じる。KatanA の採用・依存更新・actual host E2E は KLE 公開後に [KatanA #336](https://github.com/HiroyukiFuruno/KatanA/issues/336) で扱う downstream task であり、KLE v0.1.0 の blocker にしない。KLE から KatanA を直接変更しない。
- [x] 9.2 `EditorConfig` 経由の設定注入を確立し、`katana-ui` のグローバル設定依存を排除する
- [/] 9.3 絵文字フォント管理（macOS / Windows プラットフォーム差異）は KUC の generic contract を source of truth とし、egui crate は adapter として利用する。KUC runtime は追加済みだが、KDV direct `cosmic-text` 残置、KLE same-surface input、KUC/KLE/KDV guard が未完了である。
- [/] 9.4 `MarkdownSyntaxHighlighter` / `EditorLayouter` / `EditorConfig::syntax_highlighter` の fixed KatanA revision における実 editor call path を、source-universe generated closure で先に解決する。2026-08-14 の static source search では `TextEditRenderer` が layouter を渡さず、全 production `katana-ui/src` で `EditorLayouter` / `MarkdownSyntaxHighlighter` の construction/call を発見せず、唯一の `syntax_highlighter` use は default empty spans を確認する `types.rs` test だった。よって generator が macro/trait/extern edge を解決するまでは `unreachable_helper` candidate とし、syntax-visible parity を推測してはならない。resolved edge が確認された場合だけその exact branch を KUC semantic-span binding へ接続する。到達不能が証明された定義は source hash/span/rationale 付き helper として記録し、KLE local highlighter を追加しない。
- [/] 9.5 egui crate 内に色リテラルが残らないことを `kle-linter` で検証する。KLE local `platform_text_surface.rs` が残る間は `prohibited-color-literal` / KUC ownership 違反が残るため、KUC binding migration と同時に違反ゼロへ戻す。
- [/] 9.6 KatanA editor toolbar / context menu / authoring command / image ingest / markdown format action の全 action contract を KLE 側で表現し、host adapter で実行できることを検証する。neutral contract と KLE/KUC の実入力は一部存在するが、KatanA 実ホストでの入力から authoring 14 操作・code kind 17 種・ingest/format/save の実副作用までの evidence は未完了である。直接 `UpdateBuffer` 注入又は action 等価比較だけを完了根拠にしてはならない。
- [/] 9.6a neutral `EditorActionRequest` と Storybook action callback coverage で save / format / image ingest / authoring command / diagnostic fix / view mode / split direction を検証する。旧 callback coverage は残るが、current KUC root/actual KatanA host effect を欠くため release evidence ではない。
- [/] 9.6b authoring transform 後の pending cursor restore を `EditorCursorRestoreControl` と Storybook contract で検証する。Storybook contract だけでは KatanA 実 cursor/undo effect を証明しない。
- [/] 9.6c KatanA authoring command inventory、code block kind inventory、toolbar/code-block menu state、suppression reason を neutral contract と Storybook contract で検証する。inventory は source-derived closure と exact KUC/KatanA proof へ置換が必要である。
- [ ] 9.6d clipboard file URL paste を payload-free correlated clipboard transaction と KLE public-input/KUC receipt/no-replay evidence で検証する。`IngestClipboardFileUrls { urls }`、画像 bytes/file-list/URL を KLE/KUC action/event/state に持つ既存 release path を削除する。OS clipboard の raw-image/file-list/file-URL priority と KatanA document effect は、公開済み KLE を採用する KatanA #336 の downstream host E2E で検証する。Storybook callback/downstream adapter probe は KLE release evidence ではない。
- [ ] 9.6e authoring toolbar の cursor anchor / viewport clamp placement を neutral contract、Storybook contract、downstream adapter probe で検証する。KLE local coordinate/placement contract は KUC ownership に反するため削除する。
- [/] 9.6f authoring toolbar / code-block menu の focus retention、editor focus close、outside click close lifecycle を neutral contract、Storybook contract、downstream adapter probe で検証する。旧 probe は KUC retained root と actual KatanA host effect を欠く。
- [/] 9.6g KatanA editor の save / format / image ingest / authoring / diagnostic / view-split typed action callback を downstream adapter probe で検証する。downstream adapter probe は actual KatanA host evidence ではない。
- [/] 9.7 KatanA editor の line number / diagnostic gutter / hover popup / fix review 起動 / problems panel 連携を KLE contract と egui adapter で検証する。KLE/KUC contract は部分実装だが、KatanA 実 adapter が不在のため source-derived runnable host-effect evidence は未完了である。
- [/] 9.7a diagnostic gutter line から popup item を生成し、fix / fix-all / docs action callback を Storybook contract で検証する。current Storybook gutter contract が失敗し、KatanA review/browser effect も未証明である。
- [/] 9.7b line number gutter state と gutter-line click action callback を Storybook contract で検証する。KUC opaque-root record と KatanA scroll effect が未接続である。
- [/] 9.7c problems panel の open/scope/status count と visible fix-all action callback を neutral contract、egui adapter、Storybook contract で検証する。actual KatanA diagnostics/review effect が未証明である。
- [/] 9.7d line number gutter の hovered line state を neutral contract、egui adapter、Storybook contract、downstream adapter probe で検証する。downstream probe は actual host evidence ではない。
- [/] 9.7e diagnostic gutter popup hover suppression / open-close lifecycle を neutral contract、egui adapter、Storybook contract、downstream adapter probe で検証する。current KUC root record と host action proof が未成立である。
- [/] 9.7f diagnostic gutter popup visual model と fix/fix-all/docs action labels を neutral contract、egui adapter、KUC DiagnosticsList Storybook contract、downstream adapter probe で検証する。generic KUC root and actual host review/browser proof が未成立である。
- [/] 9.8 KatanA editor の view mode / split direction / preview scroll sync / select-and-jump / doc search navigation を KLE contract と downstream KatanA integration で検証する。KLE contract/downstream probe は KLE-owned actual KatanA host-E2E の代替ではなく、source-derived runnable host-effect evidence は未完了である。
- [/] 9.8a neutral navigation contract で preview/editor scroll source、programmatic line scroll source suppression、select-and-jump PreviewOnly fallback、doc search navigation fallback を Storybook contract で検証する。current KUC record and actual KatanA coordinator proof が未成立である。
- [/] 9.8b KatanA 風 downstream adapter probe で navigation/view action roundtrip を `katana-language-editor-egui` 経由で検証する。downstream adapter probe は actual KatanA host evidence ではない。
- [/] 9.9 KatanA editor の dirty buffer / save / undo / external change / reference document read-only / multi-document scoped state を KLE contract と downstream KatanA integration で検証する。direct buffer mutation 又は simulated host-state reflection は KLE-owned actual KatanA host-E2E evidence を代替せず、実ホスト検証は未完了である。
- [/] 9.9a neutral document state contract で dirty state、save clean transition、reference read-only guard、external-change undo pending、workspace/document scoped identity を Storybook contract で検証する。actual KatanA document/file/undo effect が未証明である。
- [/] 9.9b KatanA 風 downstream adapter probe で dirty/save/external undo/reference read-only guard を `katana-language-editor-egui` 経由で検証する。downstream adapter probe は actual KatanA host evidence ではない。
- [ ] 9.9c `TabToolbar` の editor-frame sibling route を KUC opaque root に追加する。generic KUC `BreadcrumbNavigator` / `SourceAddressBar` は controlled opaque descriptor と one-time opaque record を持ち、KLE は candidate target を非観測で一度だけ転送する。submitted source text も non-Clone/non-Serialize one-shot transit として KLE が観測せず host へ渡し、host だけが `OpenUrl` を解決する。KLE は path split/tree lookup/URL validation/history/fetch/source payload/browser state を持たない。virtual/no-workspace/breadcrumb candidate、source input/button/Enter/blank/history の retained root/AccessKit leaf と、actual KatanA `SelectDocument` / `OpenUrl` document/browser/filesystem/network effect を source-derived host E2E で別々に検証する。
- [ ] 9.9d `docs/v0-1-0-neutral-host-request-design.md` に従い KLE host request surface を閉じる。`HostCommand { command }`、authoring の任意 command string、`EditorAuthoringCommand` / `EditorCodeBlockKind` / `EditorAuthoringMenu*`、diagnostic documentation の `url`、clipboard file URL payload を release path から除去する。authoring は host-projected opaque target/revision/correlation を KLE が一度だけ forwarding し、source closure が KatanA `MarkdownAuthoringOp` / `CodeBlockKind` と actual host effect を結ぶ。KLE に closed Markdown enum 又は code-kind catalogue を導入しない。payload-bearing `EditorEvent` / `SearchQuery`、scroll/jump/gutter line/anchor models を KLE persistent API から除去し、document edit、document search、viewport/gutter/select-and-jump、source-address、generic tab-group rename を `EditorAction` 外の non-Clone/non-Serialize 一回消費 transport として KUC event から exact KatanA host bridge へ直送する。Replace / Replace All は固定 KatanA source に一般 route がないため user-mandated extension blocker として別扱いにし、KLE state/manifest/log/Storybook に raw input・query・content・origin・coordinate を保存しない。KUC retained UI は action にしない。AST、generated source-target closure、stale/duplicate/source-specific no-mutation、raw value absence を strict gate にする。
- [/] 9.9e document TabStrip の full host request family を実装する。select/previous/next、close/other/all/left/right、pin/restore、reorder/group drag、create/add/remove/rename/recolor/ungroup/close/collapse group を host-projected opaque tab/group/placement/swatch target と revision/correlation だけで KatanA action に total map する。名称だけは non-Clone/non-Serialize one-shot group-name request、色は host-issued swatch ID とし、KLE は `PathBuf`、tab index、group membership、group name/color、drag geometry、popup/input/palette、persistence を持たない。dirty confirmation-enabled close は current KatanA pending-state/no-document-mutation branch を証明し、renderer のない `ForceCloseDocument` control を KLE/KUC に追加しない。KatanA tab overflow は host request ではなく KUC retained horizontal scroll/active reveal として別 leaf にする。KUC retained menu/inline-edit/palette leaves と every host effect/no-op/stale branchを独立 strict leaf として検証する。
  - 2026-08-26: KUC-private retained overlay が tab の secondary-click menu、submenu tree、separator、current-frame AccessKit、artifact front layer、group popup の host-projected swatch を実装した。rename は独自文字列処理を持たず、既存 KUC `TextSurface` / platform-raster adapter の IME preedit/commit、グラフェム選択、caret、focus、AccessKit TextInput を使用する。RawInput の二次クリック、メニュー項目 primary press/release、スウォッチ primary press/release、rename 入力 focus、IME preedit/commit の `日本語 + ⭐️` artifact、未変更 Enter の no-op、変更 Enter による one-shot proposal、同一 frame の rename/recolor で recolor だけを forward する優先規則、AccessKit の close request/recolor proposalを adapter 実根で検証した。overlay 背景は入力を占有せず、KUC-private press capture が同一 control の primary press/release だけを一回 proposal に変換する。adapter package は192 unit tests、contract suites、strict clippy、diff checkを通過した。KLE transit、KatanA host effect、pointer palette/rename全分岐、drag、dirty close、stale/rejection、3 OS emoji、full Storybook は未達であり、本項は未完了である。
- [ ] 9.9f preview side rail を KLE の部品として実装しない。KUC `PreviewSideRail` の opaque item/panel/source-target/revision/correlation event を一度だけ host bridge に forward し、KLE は TOC/export/story/tools 名、hover timer、panel/overlay geometry、export format、document path、TOC line/scroll state、KatanA `AppState` mutation を持たない。rail/panel mechanics は KUC retained effect、refresh/search/export/story/tools/meta/TOC host outcomes は source-derived unchanged KatanA route として分離し、actual RawInput/AccessKit/opaque frame/declared-effect proof で固定する。

---

## 10. KDV 型 Storybook live harness を実装する

- [x] 10.1 `tools/kle-storybook/` を workspace member として追加する
- [x] 10.2 `just storybook` を interactive window 起動コマンドとして追加し、smoke test alias にしない
- [x] 10.3 `just storybook-window-smoke` / `just storybook-interaction-check` / `just storybook-emoji-check` / `just storybook-contract-check` を追加する。2026-09-30に、0件で成功する `emoji_roundtrip` filter と mode を無視する `--emoji-check` を削除し、KUC artifact の実生成と exact `U+2B50 U+FE0F` evidence validator の実在テストへ置換した。
- [/] 10.4 Storybook は `EguiLanguageEditor` 実体と document state を host し、`--interactive` 起動時に実際の `eframe` + `show(ui)` パスを開く。`--smoke`/`--motion-artifact` は同一 public `show` call の KUC TextSurface/CommandChrome artifact と actual root bounds を KUC public compositor へ渡す。`minifb`/fallback renderer/shape count/fixture glyph は release evidence から完全に除去する。KUC task 3.1g-12 と KLE 11.0f2/f3a が未完了のため現状は未完了である。
- [/] 10.5 props / state / event / action / callback の roundtrip を Storybook crate tests で検証する。2026-08-14 の full `kle-storybook` 再実行は 22 件中 12 件成功・10 件失敗で、diagnostic gutter が actual `show` frame を生成しないため roundtrip と artifact が失敗した。全 stage が current KUC record/AccessKit/host effect を通過するまで完了扱いにしない。
- [ ] 10.5a current Storybook gutter failure を KLE local fixture で修繕しない。`StorybookGutterContract` は `set_content` / `set_cursor` / diagnostics / hovered-row 更新後に `latest_kuc_frame` を読むため stale frame を検査している。Spark は KUC opaque-root RawInput scenario に置換し、same-frame root record/AccessKit の gutter target と actual event/effect を検証する。local post-mutation `show`、assertion 緩和、callback counter、fixture artifact はすべて不合格とする。
- [/] 10.6 manual hit-test reconstruction、文字列 parse による action synthesis、KLE/KUC contract bypass を `kle-linter` で禁止する。2026-08-14 の静的確認で fallback renderer、pixel-based jitter fallback、`egui` shape count を motion/smoke acceptance が参照している。compiled acceptance path と AST/lint の両方から除去されるまで完了扱いにしない。
- [ ] 10.7 release readiness 用に Storybook full-spec live acceptance artifact を生成する。toolbar の 5 groups / 12 trigger（inline 4、heading 3、list-quote 3、code dropdown 1、image 1）、context-menu の save/format/horizontal-rule/link/table/clipboard-image と 14 authoring trigger、17 code kinds、file/clipboard-image/file-URL の3 image ingest route、document search/open/query/next/prev/close、user-mandated replace blocker 表示、line gutter、document tab、breadcrumb virtual/no-workspace/menu/candidate、source address input/button/Enter/blank/history、selection/read-only、Japanese/`⭐️` VS16、KUC records/AccessKit と class-appropriate host callback evidence を一つの actual RawInput script/manifest に出力する。source address submit は actual KatanA `OpenUrl` route、breadcrumb selection は actual `SelectDocument` route を同じ execution record に持つ。KUC task 3.1g-13 の actual ContextMenu adapter 前に KLE local menu を追加しない。既存 fallback renderer の artifact は release evidence ではない。2026-08-23: 実装前設計としてKUC `FullTextCommandSurfaceScenario`がraw fixture/layout/RawInput/artifactを所有し、KLE Storybookはscenario ID/opaque lease/receiptだけを中継する境界を固定した。現行KLE `host_types_presentation.rs`の短文・selection byte range・viewport・常時floating組立はこの設計に違反する残骸であり、KUC scenario実装後に削除する。
  - 2026-09-04: published `katana-ui-core@0.3.5` の public replay は固定8 `FullTextCommandSurfaceScenarioId` に閉じており、source-derived full-editor leaf を KUC-owned stage として要求できない。KLE local RawInput/renderer/fixture reuse は不許可であるため、generic consumer-defined artifact plan を KUC #40 に起票した。公開 registry capability と三OS proof が得られるまで、本項は fail-closed のままとする。
- [x] 10.7d full-spec root の実装順とownershipを `docs/v0-1-0-kuc-full-editor-root-integration-design.md` に固定した。KUCがfull-root projection/event/layout/retained state/AccessKitを所有し、KLEはopaque lease/transitだけを持つ。既存KUC TabStrip、TextViewport、Breadcrumb、Status、Diagnostics、Previewの再利用可否と不足adapterを監査し、KUC root contract -> TabStrip -> Breadcrumb/SourceAddress -> Status/Diagnostics -> Viewport -> scenario gate -> KLE transitの順で実装する。これは設計完了であり、10.7のfull-spec実装・fixed-host evidenceは未達である。
- [ ] 10.8 Storybook 用の deterministic motion artifact（numbered PNG + GIF + manifest + MP4 review video）を `--motion-artifact` で生成し、interactive window と同じ editor surface/render path から full editor input / line number / markdown controls / document search / replace blocker state / document tab / breadcrumb / source address / interaction callback をフレーム列で自動検査する。MP4 は decoded frame hash が compositor PNG sequence と一致することを検証する。別 fallback renderer の pixels、fixture-only canvas、egui shape count は acceptance evidence にしない。
- [ ] 10.9 KLE-Storybook は KUC platform text-raster runtime を通る same-surface artifact で日本語/`⭐️`/variation selector/color glyph を検証する。current source audit で `setup_fonts` path は存在しないため、KLE-specific font setup/OS font fallback を新設せず、KUC adapter migration の acceptance 根拠にも使わない。
- [ ] 10.9a KUC `PlatformTextRasterizer` の platform font discovery を generic process-shared catalog へ移す。現行 TextSurface/CommandChrome/ContextMenu の各 constructor ごとの `FontSystem::new` / `load_system_fonts` 再走査を排除し、per-surface text/glyph/texture/selection cache は独立のままにする。KUC の test-only instrumentation で同一 catalog を使う独立 root/concurrent construction の system-font discovery 回数を一回と検証し、Japanese IME、exact color `⭐️` VS16、ZWJ、pixel determinism、cache isolation/root disposal を全て維持する。`⭐️` は単独 authoritative grapheme crop の chromatic pixel/hash と same-config `☆` control との差分で検証し、`🔥⭐️` のような混在 fixture 全体の色ピクセル数を受理しない。時間閾値、KLE cache、coverage/lint の緩和は代替にしない。
- [ ] 10.9b `docs/v0-1-0-kuc-font-catalog-design.md` に従い、KUC `PlatformFontCatalog` が `FontSystem`、candidate font load、locale/emoji-family fact だけを catalog key ごとに共有し、`SwashCache`、raster/texture cache、text/selection/IME/focus/scroll/AccessKit state を surface ごとに隔離する。TextSurface/CommandChrome/ContextMenu の同一 retained root と独立 root/concurrent construction が一つの catalog を注入・再利用すること、mismatch が typed error になること、catalog 以外の direct `FontSystem::new` を AST で拒否することを strict test で確認する。
- [ ] 10.9c KUC `PlatformFontCatalog` は macOS/Windows/Linux の各 release profile で actual color-emoji face を resolver/provisioning により fail-closed に確定する。macOS `Apple Color Emoji`、Windows `Segoe UI Emoji`、Linux verified provisioned color face の family/face identity/file SHA-256 を root record に残し、各 profile で exact `⭐️` (`U+2B50 U+FE0F`) の isolated chromatic crop と same-config `☆` control の hash/pixel delta を strict test、KUC root、Storybook artifact、KLE/KatanA join により個別検証する。現行 KUC CI で Windows を除外している `storybook-check`/AST lint は profile runtime proof の免除根拠にせず、Windows KUC-root artifact を必須化する。`SansSerif`、missing face、profile skip、KLE/KDV fallback、aggregate emoji fixture、code-point-only assertion は fail とする。
- 2026-08-21: macOS 下層 strict test `platform_emoji_uses_color_pixels_when_apple_color_emoji_is_available` は Apple Color Emoji 必須かつ `⭐️`/`☆` 同一config差分で pass。これは KUC raster の単一OS証拠であり、KUC root artifact、KLE/KatanA join、KDV、Windows、Linux が未実施のため task は未完了。
  - 2026-08-26: KUC retained root のunicode evidence は exact `⭐️`/`☆` crop、font face SHA-256、root RGBA/record、AccessKit snapshot hash に加え、actual `MultilineTextInput` のvalue/scalar sequence/role/boundsを同一root artifactへ結合してmacOSでpassした。KUC CIはmacOS/Windows/Linuxの各profileでmissing face/captureをskipせずfailにするstrict release testとLinux color-emoji provisioningを持つ。Windows/Linuxのremote native artifact、KLE/KatanA execution join、および公開済みKUC revisionに対する再現実行は未実施であるため、taskは未完了とする。
- [ ] 10.7a `FullEditorScenarioManifest` を KLE Storybook の唯一の stage source として実装する。各 `step_id` は source-derived parity leaf（user-mandated replace-current/replace-all を含む）一つ、KUC current-frame record/hit/action、AccessKit node、KUC-composited visible assertion、class-correct input-origin、KLE public opaque transit の receipt 又は no-mutation outcome を持つ。`editor_direct_ui`/host-continuation/user-extension は public `RawInput -> EguiLanguageEditor::show` を必須とする。KatanA-owned shortcut/document/file effect は KLE 公開後の KatanA #336 で physical host trace として検証し、KLE Storybook に host simulator を置かない。aggregate selector、source marker、fixture-only state、Storybook-only actionは一つでも代替にしない。
  - 2026-08-22: host-only manifest の基盤と document-find 全leaf、Replace / Replace All の未達 blocker、workspace modal tab（pointer / keyboard / AccessKit）、File Name filter family（query / include / exclude / match-case / match-word / valid regex / empty / invalid regex / no-workspace）、Markdown Content family（query / Enter / lost-focus refresh / history select-remove-clear-empty / no-workspace / no-result）、File Name / Markdown Content の valid・missing result select/jump、基本 authoring toolbar 14 trigger を登録した。各 leaf は KUC root / AccessKit / KLE transit / class-appropriate effect の4層を必須化している。ただし host-only manifest は実行証跡ではない。selection/read-only/IME/undo を含む authoring lifecycle、code 17 kinds、image、diagnostic、navigation、実KatanA host effect は未登録又は未実行のため、本項は未完了である。
- 2026-08-22: KUC public root の search event transport は opaque target/correlation を actual host effect へ運べないため、token 内に process-local target を保持する暫定 bridge は撤去した。generic opaque host transport の設計・physical RawInput/AccessKit・stale/disabled/no-leak・actual host effect の同一record検証が先行条件であり、SearchStrip 表示又は callback を本項の証拠にしてはならない。
  - 2026-08-22: source audit で `SanitizedDocumentRootFactory` / `RootEventForwarderBridge` が Search だけでなく Command / ContextMenu の sanitized capability transport を outer forwarder 前に直接 `invoke_once` していることを確認した。後段 token は actual host dispatch port を持たず、KLE opaque relay 境界に反する。KUC `KucOpaqueHostEffectBatch` の core は追加済みだが、sanitized bridge 全 class を batch attach + actual-host dispatch へ移行し、RawInput/AccessKit と forwarder-error/no-mutation を確認するまで、本項・SearchStrip・Storybook evidence は未完了である。
  - 2026-08-22: KUC adapter は Command / ContextMenu / Search の direct invoke を `KucOpaqueHostEffectBatch` に移し、actual host dispatch port と 130 adapter tests を通過した。ただし KLE public root は wire-only `EguiTextCommandSurfacePresentationToken` しか受けず、opaque callback registry を渡す lease が存在しない。wire token と non-wire host projection lease の分離、KLE AST prohibition、public KLE -> actual host E2E が次の先行条件であり、KUC adapter 成功だけを KLE/Storybook の実効果証拠にはしない。
  - 2026-08-22: KUC に non-wire `EguiTextCommandSurfaceHostProjectionLease` と generic `KucRootEffectRouter` を追加した。router context は class count だけではなく Text / Toolbar / Floating / Search / ContextMenu の KUC generic event payload snapshot を持ち、query / replacement / option value を actual host router が選別できる。current KUC adapter library は 132 pass、clippy `-D warnings`、format check を通過した。KLE provider/binding はまだ wire token のままで、lease root の actual `show -> router -> outer forward -> actual dispatch` 統合証拠、KLE AST guard、KatanA host E2E は未実施である。
- [ ] 10.7b KDV の interactive/window-stage/headless-live acceptance separation を editor surface に適用する。interactive、headless acceptance、motion runner は同じ retained public `show` / KUC component-tree contract version を宣言して照合する。headless runner は KUC actual RawInput/AccessKit/artifact records を oracle とし、KLE は current opaque descriptor/event の one-time transit だけを行う。KLE local state/callback、coordinate/glyph/line/hit-test/action synthesis、egui shape count、minifb/fallback/fixture renderer を compile/AST/runtime gate で拒否する。
- [ ] 10.7c Storybook/host-E2E は workspace search を document search の aggregate で代替しない。File Name / Markdown Content の tab switch、filename query と include/exclude/match option/invalid regex/no-workspace/no-result、Markdown query/Enter/history select/remove/clear/no-workspace/no-result、filename result の actual `SelectDocument`、Markdown result の actual `SelectDocumentAndJump` を個別 leaf として実入力・KUC root/AccessKit・class-appropriate KatanA effect に結合する。query、regex、history、path、line、range、result list は KLE persistent state/record/manifest に保存せず、KLE local filesystem/search/parser/result-jump 実装を禁止する。
- [ ] 10.8a KDV の artifact/checksum/freshness discipline を full editor stage に実装する。stage ごとの numbered KUC-composited PNG、contact sheet、manifest、SHA-256、GIF、MP4 を生成し、MP4 decode frame hash と PNG sequence の一致、PNG header/dimension/non-empty/duplicate/staleness、KUC compositor provenance を自動検証する。静止画・動画は review artifact であり、同一 `step_id` の KUC record/AccessKit/actual KatanA host effect がなければ release evidence にしない。
  - 2026-08-22: SearchStrip の public KLE root physical input (`1/2 -> 2/2 -> 1/2`) と
    KUC-composited GIF89a 3 frame artifact は追加済み。ただしこれは Storybook host
    effect の evidence であり fixed KatanA host E2E ではない。toolbar/code dropdown/
    context-menu の physical scenario は KLE fixed-coordinate prohibition を満たす KUC
    generic interaction locator が未実装のため未着手であり、表示 artifact を completion
    に数えない。
  - 2026-08-22: KUC worktree に未追跡 `interaction_locator.rs` の未接続骨格があるが、
    root module/public frame/actual RawInput bridge に未接続であり adapter の 134 tests、
    strict clippy、format が green でも検証対象外である。opaque one-shot RawInput apply、
    current-frame actual response/AccessKit construction、root/revision/correlation/double-use
    rejection、toolbar/floating/dropdown 17/search/context の strict physical test が揃うまで
    本 task の implementation/evidence として採用しない。
  - 2026-08-22: 後続差分は locator を root module と facade へ接続し 137 tests を通したが、
    `clippy -D warnings` が unused `mut` で失敗した。さらに current-frame component record
    の利用だけで AccessKit target との同一frame照合と actual-root physical scenarios が不足する。
    strict clippy、actual root RawInput、AccessKit、opaque effect を同一 correlation で結合する
    17 code leaf を含む test が揃うまで、この差分も採用・evidence昇格しない。
  - 2026-08-22 fixed KatanA source audit: Storybook toolbar は 12 action と `text, markdown,
    bash, zsh, mermaid, drawio, plantuml, json, yaml, toml, rust, typescript, javascript, python,
    html, css, sql` の 17 code-kind 定義を持つ。しかし physical RawInput/leaf AccessKit/
    opaque effect/fixed-KatanA-host-E2E はいずれも未証明である。context Save、conditional
    Format、14 Markdown operation、Ingest の Storybook context-menu projection は未実装である。
    locator 完成後も、表示定義を physical scenario や host E2E の代替にせず、toolbar/floating/
    dropdown/context の generic KUC capability -> KLE one-shot relay -> actual host effect を各 leaf
    で接続する。
  - 2026-08-22 host-E2E bridge audit: KUC locator は KUC current-frame target から KUC root
    用 `RawInput` を構成するが、fixed KatanA の toolbar は fixed app の egui click から直接
    `AppAction` を生成する。両者を identity-preserving に接続する adapter は存在しない。
    current `katana-host-e2e` の physical AX/AccessKit proof は Open Workspace bootstrap までで、
    KUC locator -> fixed KatanA toolbar effect の証拠ではない。`trigger_action`、`pending_action`、
    direct `AppAction`、fixture state mutation、fixed coordinate、Storybook hash/counter、
    `request_action` contract test をこの gap の代替に禁止する。次 batch は KLE opaque one-shot
    relay と fixed host の natural UI route を action identity を復号せず結合し、14 authoring、
    17 code-kind、context leafごとに buffer/selection/dirty/preview/AccessKit/no-mutation を
    actual process で検証するまで未完了とする。
  - 2026-08-22 locator collision design correction: same current frame の enabled target が
    identical pointer-interactable bounds を持つ場合、pointer `RawInput` は selector を識別不能で
    ある。KUC は AccessKit action injection で通過させず `Ambiguous` / no-mutation として
    fail-closed にする。actual root overlay fixture はこの invariant の physical
    RawInput/AccessKit/event/effect no-mutation を検証し、production layout overlap の回帰を
    検出する。二 target が各自の opaque pointer event を発行できるという旧 test 前提は誤りで
    あり、採用しない。

---

## 11. KUC 汎用 UI contract への寄せ込みを評価・実装する

- [/] 11.0 KLE migration readiness gate。KUC `TextSurface` の `surface_bounds` / `viewport_bounds` / actual scroll paint-hit-IME-AccessKit、controlled presentation synchronization、automatic numbered gutter、caller-defined sparse visual role、`FloatingCommandToolbar` の self-measured actual floating/dropdown/tooltip contract、controlled `CommandChromeSearchStrip`、consumer-safe retained root surface、visible dropdown item precedence は KUC real-egui test と guard まで確認済みである。ContextMenu の nested/overflow は、submenu 遷移後に stale `smooth_scroll_delta` を再適用して hit target がずれる KUC 汎用不具合を current-frame `RawInput::events` の wheel だけを適用する形で修正した。KUC actual RawInput の三経路は component evidence に限られ、Save / conditional Format / Edit / Ingest、nested code kinds を含む KLE-owned actual `KatanaApp` host E2E の全 leaf 通過は未証明である。KLE UI に座標補正又は擬似 action を追加してはならない。KUC thin binding、Storybook、KLE host E2E、AST gate が未完のため、本項全体は未完とする。
- [ ] 11.0a `docs/v0-1-0-neutral-host-request-design.md` が本節の旧 neutral API より優先する。KLE text binding は opaque KUC root descriptor と single-consumption transport の機械的 forwarding だけを持ち、char/byte/grapheme/range、controlled value、selection/clipboard/history/content/origin、pixel/line/scroll/IME rectangle を計算又は保持しない。AST guard で全てを拒否する。
- [ ] 11.0b KLE syntax/search/diagnostic binding は host-projected opaque semantic span/annotation/target/revision を KUC root へ forwarding するだけとし、injected highlighter、search engine/query/match、gutter line/range、generic color/row/texture/geometry renderer を持たないことを compile/AST/real-egui test で検証する。
- [ ] 11.0c KLE authoring/search binding は KUC root-owned `FloatingCommandToolbar` / `SearchStrip` / `EguiCommandChromeAdapter` に host-projected presentation を一度 forwarding し、KUC event を closed request 又は single-consumption transport として host bridge へ直送するだけとする。KLE persistent `KucCommandChromeBinding`、neutral action/search state、`egui::Area`、button inventory、local form state、popup coordinate、icon fallback を削除した同一 migration diff を実施する。
- [/] 11.0d KUC `TextSurface` の controlled presentation synchronization を完了する。KUC source value、UTF-8 byte selection/caret、read-only/input policy、span/annotation、accessibility DTO と state identity synchronization は実装済みで、focus/drag/scroll/IME/raster state を再生成しない KUC actual-egui/AccessKit test が通る。KLE widget がこの component を実消費し、Japanese/`⭐️`/ZWJ IME preservation を同じ実 surface で検証するまで完了扱いにしない。
- [ ] 11.0d1 KUC `TextSurfaceFocusRequest` の opaque token/requested focus state を KLE `EditorViewControl::focus` / `blur` が転送する。KLE は egui focus memory 又は KUC core action を直接操作せず、KUC output の actual focus fact だけで `focused` を更新する。same token の user-origin focus 保持、new token の request/surrender、Japanese/`⭐️`/IME/preedit/selection/scroll/raster state preservation を KUC actual RawInput と KLE integration で検証する。
- [ ] 11.0e KUC automatic numbered gutter は host-projected opaque marker/target/revisionのみを受ける。KLE は `TextRange`/byte range/start-anchor/line/priority を変換・計算せず forwarding だけを行う。KUC が line number、logical row、row bounds、diagnostic marker SVG raster/hit target、AccessKit、scroll alignment と stable priority resolution を所有する。KLE `LineGutterModel` を削除する同一 migration batch と actual KatanA gutter effect evidence まで完了扱いにしない。
- [ ] 11.0e1 KUC `TextSurface` は opaque host-projected scroll/source target と request token の controlled acknowledgement を持つ。KUC が current layout の row/range-to-rect、scroll mutation/clamp、user wheel 復帰、same-token no-op、新 token の置換、acknowledgement/rejection event を所有し、KatanA host が logical anchor/source mapping を所有する。KLE は char/byte/range/relative pixel/alignment を変換せず opaque event を一回 forwarding する。KLE `scroll_by_pixels`、local line-to-pixel calculation、egui `ScrollArea`、local pixel accumulator は release blocker とする。
- [/] 11.0e1a KUC `RelativePixels` の f32 transport、KUC-owned scale/rounding/clamp、non-finite typed rejection、frame-derived `visible_logical_rows` は KUC core/actual RawInput/AccessKit/artifact/AST gate まで完了した。KLE `scroll_by_pixels` の opaque-token forwarding と `visible_range` の KUC frame record consumption は未実装である。KLE は i32 conversion/residual、`lines()`/newline enumeration/row visibility calculation を持たない。
- [ ] 11.0e2 KLE TextSurface binding は KUC `TextSurfaceEvent` を one-time content/clipboard/history/context/gutter/viewport transport 又は opaque acknowledgement として host bridge へ転送する。KLE neutral host control、content/selection/cursor/gutter row/scroll state を保持せず、KUC post-frame fact を再導出しない。real `RawInput` と actual KatanA host integration test で検証する。
- [ ] 11.0e3 KUC automatic gutter active/hover contract を KLE thin binding に接続する。KLE は KUC frame 前に line count/source/cursor/hover set を使わず、host-projected opaque marker presentation と current-frame opaque target だけを forwarding する。`gutter_lines()`、`request_gutter_line()`、logical-row scroll、neutral DTO copy を KLE public/core から除去する。`LineGutterModel`、line enumeration、row geometry、local active/hover/diagnostic calculationを同じ deletion batchで除去し、Japanese/`⭐️` VS16/caret/hover/marker/scroll/source-update の public RawInput/AccessKit/artifact/host-E2E test と AST rule で固定する。
- [ ] 11.0g `EguiLanguageEditor::show` を retained KUC opaque-root の direct path へ置換し、`EditorResult<()>` を返す。KLE は host-projected root envelope と one-shot input transit を非観測で渡し、KUC current-frame record/AccessKit/error outcomeをそのまま返送する。document identity、content、selection、cursor、focus、event semantic mapping、KUC error reinterpretation を KLE に実装せず、old renderer を呼ばない。
- [ ] 11.0g1 11.0g の cutover interface を atomic migration batch として実装する。`EguiLanguageEditor` は KUC `SanitizedDocumentRoot` 一個だけを retained runtime object とし、current-frame `SanitizedDocumentRootInput` を consuming `synchronize` / one `show` / one `forward_events_once` に渡す。KLE field/getter/queue/manifest/debug に snapshot、selection、cursor、query/match、gutter、scroll/focus request、authoring/menu、KUC child output、artifact aggregate、egui response を残さない。KUC rejection は一回の `EditorError::Internal` 変換だけを行い、legacy renderer/blank/synthetic event/fallback を使わない。input/closed frame を clone/serialize/replay する経路と、KUC root以外の retained generic component を AST/compile test で拒否する。
- [ ] 11.0g2 11.0g1 と同じ migration batch で legacy `LanguageEditor` control surface を opaque host-frame injection / one-shot host bridge に置換する。`EditorWriteAccess`、`EditorSelectionControl`、`EditorSearchControl`、`EditorScrollControl`、`EditorGutterControl`、`EditorAuthoringControl`、local undo/event queue はKLE runtimeに残さず、各 host semantic operation は current projection の opaque target/correlation又は dedicated nonpersistent input transport だけで到達する。KatanA はread-onlyなので、source-compatible KLE-only callerは移行完了/host parityの根拠にしない。
- [ ] 11.0h legacy `EditorViewControl` / `EditorScrollControl` の KLE-owned focus/scroll API を opaque KUC root event/record と host-projected request に置換する。KLE は local focus mutation、logical row/UTF-8/range/pixel/visible-range calculation、`Unsupported` を除去する。
- [ ] 11.0i KLE public widget の real `RawInput` integration test を追加する。Japanese/`⭐️` VS16/IME/identity/selection/cursor/focus/scroll/visible rows/gutter/AccessKit/artifact/KUC adapter failure を検証し、fallback surface が描画されないことを AST と runtime evidence で固定する。
- [ ] 11.0j direct KUC path が検証された後、legacy TextSurface/gutter source は削除 checkpoint まで保持したまま compiled KLE module graph から切り離す。KLE runtime は local renderer field/call を持たず、strict Clippy の dead-code suppression を追加しない。source-level AST blocker は deletion checkpoint まで残る。
- [ ] 11.0k KUC `EguiTextCommandSurface` adapter が TextSurface / toolbar / search / floating / ContextMenu の retained root artifact を generic single opaque output として所有する。KUC public contract は root identity/bounds、KUC 内部で検証済みの layer provenance、final `ArtifactCompositeFrame` RGBA/dimension/hash、current text-command record と AccessKit evidence を同一 frame で返す。child order と child paint plan は KUC 内部 detail であり、consumer に公開しない。missing/duplicate/out-of-order child、record/pixel mismatch は KUC typed error として publish 前に reject する。`docs/v0-1-0-kuc-text-command-root-design.md` の output shape、private child-plan boundary、same-frame composition、typed error、KLE/Storybook prohibition に従う。KLE `EguiKucArtifactAggregate` の root-order reconstruction と Storybook `rgba_to_window_pixels` を KUC output の opaque consumer に置換する。KLE は host-projected opaque envelope と one-shot transit以外の presentation mapping、paint order、RGBA/window pixel conversion、artifact child synthesis を持たない。
- [ ] 11.0k1 11.0k の KUC opaque full-editor root は generic retained `TabStrip` を含む。tab descriptor、active/dirty/pinned/close capability、tab/menu/drag/AccessKit event、focus/order/group presentation は KUC が所有し、KLE は host-projected opaque envelope と one-shot record を非観測で転送するだけとする。KLE の local tab rendering、KatanA document descriptor/action mapping、tab hit-test、tab order/drag geometry、tab menu は AST と public RawInput/AccessKit/root-frame test で拒否する。KatanA document/group/persistence/filesystem effect は actual host E2E でのみ完了とする。
- [ ] 11.0k1a current KUC `WorkspaceTabBarOptions` の flat group / single `group_id` model と sanitized tab projection の nested group contract を整合させる。adapter が group hierarchy を flatten/drop する、KLE が hierarchy/active/order/drag/palette state を補完する、egui response/opaque target を tuple/public API に漏らす方法は禁止する。KUC core は nested generic retained TabStrip model、actual RawInput/keyboard/AccessKit rendering、overflow/menu/drag/rename/recolor/close/collapse family、closed root record/event transport を所有し、sanitized root は同一 frame に実描画して only closed output を返す。pointer select だけの adapter test、core action 直接呼出し、未使用項目の lint suppression は完了根拠にしない。
- [ ] 11.0k1b `SanitizedTabGroup` を label/order/icon-only descriptor のまま採用しない。opaque group target と generic capability を public input に追加し、KUC だけが group select/collapse/menu/rename/recolor/close/ungroup/drag event を current revision/correlation とともに closed transport へ出す。KLE は target の意味、group id、label text、palette、rename text、order、nested membership を read/retain/serialize/replay してはならない。group action target を tab target、label、order、tree traversal から導出する fallback は AST/runtime test で拒否する。
- [ ] 11.0k1c sanitized TabStrip adapter の structural render id は KUC-private widget identity に限定する。structural id を host target 又は forwarded event として出す、opaque tab/group target を label/order/path/tree traversalから再導出する、core `WorkspaceTabBarEvent` を KLE transport へそのまま流す、tab/group event を root output/one-time transport から落とすことは禁止する。KUC は render id -> original opaque target の private mapping を retained root 内だけに持ち、physical pointer/keyboard/AccessKit input から closed target event を一回だけ root transportへ結合する。nested parent relationshipは current KUC core model に渡し、flat renderer が child hierarchyを並列 root group として描画することを RawInput/AccessKit testで拒否する。
- [ ] 11.0k2 11.0k の KUC opaque full-editor root は generic retained `StatusStrip` と `DiagnosticsPanel` を含む。status/activity/dirty/diagnostic count、panel visibility、stable scope key、file/diagnostic disclosure、fix preview/capability と pointer/keyboard/AccessKit event は KUC が所有し、KLE は host-projected opaque envelope と one-shot record を非観測で転送するだけとする。KLE/Storybook の `egui::Panel`、status/list/scope widget、KatanA diagnostic/status DTO/action mapping、label-to-scope conversion、linter filter/batch、preview line calculation、browser URL/path/fix payload保持は AST と public RawInput/AccessKit/root-frame test で拒否する。KatanA linter/document/review/browser state/effect は actual host E2E でのみ完了とする。
  - [/] 2026-08-26: KUC current-source integration sequenceを設計固定した。既存core `StatusBar` / `DiagnosticsList` を再利用し、KUC retained adapter -> optional root slot -> closed artifact/AccessKit -> generic one-shot transport -> RawInput scenario の順に実装する。KLE は model/action/key/bounds/paint plan をimport・decode・保持しない。これは設計完了であり、adapter/root実装、host effect、3 OS emojiは未達である。
- [ ] 11.0k3 11.0k の KUC opaque full-editor root は generic retained `WorkspaceViewport` / `SplitViewport` / `PreviewViewport` を含む。CodeOnly/PreviewOnly/Split、axis/order、resize/ratchet、scroll/hover/anchor、overlay/focus、document-frame/browser/failure input、one-time opaque preview record と AccessKit/artifact は KUC が所有し、KLE は host-projected opaque envelope を非観測で転送するだけとする。KUC は KDV に依存せず、KLE/Storybook は KatanA descriptor/KDV DTO mapping、Markdown parser、KatanA egui preview copy、KDV painter/browser raster、geometry/anchor/scroll cache、fixture bitmap を持たない。Markdown text は KDV `PreviewSurfaceImage`/`ViewerNode.rect` でなく semantic node/span/source target を KUC が PlatformFontCatalog で layout/raster/hit-test する。opaque raster は external document/PDF/media/diagram/browser に限定する。`docs/v0-1-0-kuc-preview-viewport-design.md` の stale/mixed/capability error、same-root RawInput/AccessKit/frame contract を満たすまで完了扱いにしない。
- [ ] 11.0k4 11.0k の KUC opaque full-editor root は generic retained `BreadcrumbNavigator` と `SourceAddressBar` を含む。KUC input は revisioned opaque segment/candidate/history/status descriptor のみであり、path/URL/filesystem/network/response payload/KatanA/KDV/KRR/browser type を受け取らない。KUC は breadcrumb/menu/address text/preedit/history disclosure/overflow/focus/AccessKit/artifact を保持し、KLE は selected opaque target を非観測で一度だけ転送する。submitted text だけは `EditorAction` 外の non-Clone/non-Serialize one-shot valueとして KLE が観測せず hostへ渡し、host だけが `OpenUrl` を解決する。KLE state/manifest/log/Storybook に保存しない。URL validation、history dedup、file access、HTTP、source document、browser session/error/status は actual KatanA host effect でのみ完了とする。KLE/KUC `UrlTabState` setup、URL parser、HTTP stub/mock、source payload、tree lookup/path split、coordinate/geometry は AST と public RawInput/AccessKit/root-frame/host-E2E test で拒否する。
- [/] 11.0k4a KUC `SourceAddressStrip` は presentation-only input/history/candidate retained state、focus/open/disabled transition、targetless generic event と non-Clone/non-Debug/non-Serialize の consume-only `SourceAddressSubmission` を実装した。2026-08-23 に target/display/draft の `Debug` 漏出を拒否し、entry の Serialize を持たせない strict core test 4件、KUC core 全230 unit testsを通過した。native egui adapterは撤去し、shared `PlatformFontCatalog`/metrics/text-raster と同一 live/artifact paint plan に入力・履歴・候補・submitを載せた。Source Address contract 8件、root unit 30件、adapter package clippy `-D warnings` を通過し、`⭐️` VS16/`☆`差分、buttonのactual composite差分、port欠落/拒否/transport別の複数submitを検証した。KUC host facade は non-wire lease を retain/synchronize の同一 retained root に消費し、JSON wire を変更しない。追加必須 gate は facade 経由の real input で異なる二つの draft を別 transport として一回ずつ KUC-private port へ送ること、public frame/debug/receipt に raw draft を出さないこと、KLE AST が `SourceAddress*`/port/adapter/URL/OpenUrl を拒否し opaque host lease だけを許可することである。KLE opaque transit、actual KatanA `OpenUrl` effect、fixed-host evidenceは未実装であり、11.0k4を完了扱いにしない。
- [x] 11.0k4a1 2026-08-23: preloaded draft/button click を facade input evidence として不受理にした。空の `SourceAddressProjectionLease` に physical pointer focus、`RawInput::Text`、Enter を与える経路を KUC common `TextSurface` の focus ownership と Source Address nested input hit route を修正して成立させた。`source_address_strip_contract` 9件は standalone の focus/draft/submit、`host_root_facade_contract` 17件は retained root の異なる二 transport による二 draft を KUC-private port だけへ一回ずつ dispatch し、public frame/record/debug/receipt への raw draft 漏出を拒否する。`text_surface_interaction_contract` 15件、adapter package clippy `-D warnings`、fmt、diff check も通過した。これは KUC host facade の physical-input/non-leak slice に限る。history/candidate/IME/AccessKit の全状態、KLE opaque transit、actual KatanA `OpenUrl` effect、fixed-host evidence、full-spec Storybook は未完了のままであり、11.0k4 を完了扱いにしない。
- [x] 11.0k4a2 `docs/v0-1-0-storybook-full-spec-design.md` の `Navigation Input Scenario Boundary` に従い、KUC `FullTextCommandSurfaceScenarioFactory` に generic `NavigationInput` scenario を追加した。KUC が同一 opaque lease 内で Source Address input/physical pointer/text/Enter/private one-shot acknowledgement port を完結させ、KLE/Storybook は generic scenario ID、opaque transit receipt、KUC artifact/AccessKit のみを消費する。raw text/URL/path/SourceAddress 型/port/OpenUrl を KLE/Storybook に導入していない。KUC scenario physical/non-leak、`source_address_strip_contract` 9件、`host_root_facade_contract` 17件、`text_surface_interaction_contract` 15件、adapter package 全件、clippy `-D warnings`、fmt/diff check、KLE Storybook 29件、KLE AST、OpenSpec strict validation を通過した。複数 TextSurface 間で native focus を奪い返さない generic focus ownership を同時に修正し、検索→置換の actual IME physical regression も package gate で通過した。fixed KatanA actual `OpenUrl` host effect、全 editor leaf、OS 3 profile emoji は別 blocker のままとする。
- [ ] 11.0k5 11.0k の generic retained `TabStrip` は select/previous/next、overflow、close variants、pin/restore、context menu、drag reorder/group move、group create/add/remove/rename/recolor/ungroup/close/collapse、inline rename、opaque swatch palette、keyboard/AccessKit alternative を持つ。KUC は text/drag/palette/geometry/retained state を所有し、KLE は host-projected opaque tab/group/placement/swatch target と revision/correlation を非観測で一度だけ転送するだけとする。group-name text は non-Clone/non-Serialize one-shot host submission、color は host-issued swatch ID とし、KLE `PathBuf`/index/group state/hex/popup/text input/local persistence を AST で拒否する。各 source branch の actual KatanA handler/persistence/no-op/stale effect を source-derived host E2E で証明する。
- [ ] 11.0k5a `docs/v0-1-0-kuc-full-editor-root-integration-design.md` の `Tab Strip Root Integration Plan` に従い、既存 `SanitizedDocumentRoot` を KLE/public host root に接続せず、generic `CloseableTabStrip` adapter と opaque route table だけを `EguiTextCommandSurfaceHostRoot` の non-wire `TabStripProjectionLease` private child へ移植する。KUCはroot-first layout、private one-shot tab port、physical/keyboard/drag/AccessKit/artifact/no-leak/stale/duplicate/disabled gate、generic `WorkspaceTabs` scenario を所有する。KLE/Storybookはopaque lease/closed receiptのみを扱い、tab/group target、ID、index、path、label、color、drag geometry、state、local persistenceを持たない。11.0k5の全tab/group leafとactual KatanA persistence effectが通るまで未完了とする。
  - [ ] 11.0k5a1 KUC root boundaryから `Workspace*` / `CloseableTab*` alias、serializable ID/hex color/raw group-nameを排除し、generic descriptor、opaque capability target、non-wire consuming `TabStripProjectionLease`、private one-shot `TabStripEventPort` を定義する。既存 core は内部実装に留め、root/KLE public API・Debug・record・receipt・JSON へ既存型、target bytes、structural ID、label/order/path/group membershipを出さない。compile/source scan と opaque/no-readback testを追加する。
    - [/] 2026-08-23: KUC に generic descriptor、opaque target/correlation/swatch、full operation capability、non-wire consuming lease、proposal nonce ごとの one-shot port を追加した。port/operation は KUC generic public API に存在するが、payload は非 readback、KLE/Storybook の import/保持は `tab-strip-ownership-boundary` AST で拒否する。KUC strict clippy、focused tab-strip tests、fmt/diff check は通過した。root への消費、physical select/collapse proposal、artifact composition は 11.0k5a2 の初期 slice として実装済みだが、reject rollback、closed root receipt、全操作、actual KatanA effect は未実装であり、11.0k5a1 を完了扱いにしない。
  - [ ] 11.0k5a2 `EguiTextCommandSurfaceHostRoot` の factory/synchronize/root compositionを拡張し、TabStripを同一 retained rootの最初の領域として mount する。KUCはphysical inputからsealed `TabStripProposal`を抽出するだけで、active/collapse/order/pin/membership/color/close/restoreのhost-authoritative presentationをlocal actionでcommitしない。proposal rejection/stale/duplicate/missing port/invalid dropはlast accepted projectionへrollbackし、同一root identityのstrictly newer leaseだけがfinal stateを更新する。二重root/二重transportを拒否し、no-tab root byte compatibility、revision conflict/stale/duplicate/identity mismatch、root-first bounds non-overlap、artifact/AccessKit parent-child orderを実測テストで検証する。
    - [/] 2026-08-23: optional lease を factory/synchronize/root composition へ接続し、TabStrip を root-first rectangle と artifact layer に mount した。physical select と group collapse は proposal port へ一度だけ届き、newer lease なしに accepted presentation を local mutation しない root test を追加した。generic SVG/currentColor icon catalog を KUC に追加し、opaque localized presentation を受ける previous/next を root に実装した。enabled previous は一度だけ proposal を送り、disabled next は physical pointer sequenceでも無送信である。host-projected trailing affordance は normal tab の `RequestClose` と pinned tab の `SetPinned(false)` を physical input から別々に one-shot forward する。renderer は descriptor から proposal を直接組み立てず、KUC-private route table が opaque target/correlation を保持して select/collapse/previous/next/close/unpin を解決する。current-frame entry は `egui::Response` ID、actual bounds、localized AX label、disabled state を登録し、pointer、focused Enter/Space、AccessKit Click はその一経路だけで proposal を解決する。physical RawInput test は actual AX node/bounds、disabled AX no-op、pointer+Enter同一frameの一回だけの forward、public frame/opaque target non-leak を検証する。KUC root frame の AccessKit snapshot hash は全 current-frame evidence を含み、opaque target は hash inputにも出さない。fixed KatanA source に合わせ、tab overflow は popup/proposal ではなく KUC retained horizontal `ScrollArea` と active-tab reveal に訂正した。狭幅 physical frame で `request_active_reveal` と horizontal wheel input が proposal なしに clipped artifact だけを変えることを検証した。strictly newer plain root token は prior TabStrip lease を clear し、その visible-state change を facade result に反映する。2026-08-23 の fixed-source re-audit を requirements/design に反映し、context-menu の exact order（Right は Left より先）、virtual/pinned/group predicates、group popup の outside-primary close、rename/recolor same-frame precedenceを source-span として固定した。KUC route table は context-menu/group-popup の projection entry を opaque parent target と結合して close scopes/restore/pin/create/move/remove/ungroup/close/recolor proposalへ変換し、wrong-context operationには routeを作らない focused testを追加した。これは overlay renderer、submenu、rename/palette physical UI、dismissal、artifact z-order、rejection rollback、fixed-host effect の完成を意味しない。dirty confirmation、close scope/restore/menu、focus traversal、root-first bounds の厳密 non-overlap、lease revision conflict/stale/duplicate/identity、missing/rejecting port rollback、no-tab byte compatibility、AccessKit parent-child order、closed receipt は未実装のため本項は未完了である。KUC generic keyboard/AccessKit coverageはfixed KatanA tab keyboard parityの主張ではない。
  - [ ] 11.0k5a3 KUC private route table と sealed proposal transportを、select/previous/next/overflow/close variants/restore/pin/unpin/group create-add-remove-collapse-rename-recolor-ungroup-close/reorder/group move/dragに接続する。one-shotはroot全体でなくproposal/correlation単位とし、target導出、raw core event forward、disabled/stale/unknown/duplicate/replay、missing/rejecting port、raw name/color/ID/debug leakをfail-closed testで拒否する。group-nameはIME/Enter/Escape/outside/focus returnを持つnon-Clone/non-Serialize one-shot値、paletteはopaque swatch targetに限定する。
  - [ ] 11.0k5a4 KUC `WorkspaceTabs` full-surface scenarioを追加し、KUC内部でpointer、keyboard、drag、AccessKit、artifact、motionを全操作 familyへ対応づける。KLE Storybookはgeneric scenario ID、opaque continuation、closed receiptだけをrelayし、tab group text/geometry/target/stateをfixture、manifest、video metadata、debugへ持たない。GIF/MP4 decoded frame/hash、KUC Japanese/IME/`⭐️` color glyph evidenceを同じ root artifactで検証する。
    - [/] 2026-08-26: KUC `WorkspaceTabs` scenarioを同一retained rootへ追加し、本文、既存generic Markdown command surface、opaque `TabStripProjectionLease`、physical pointer drag、root-composited ghost/indicatorを一つのartifactに結合した。KLE Storybookはscenario IDとopaque lease/receiptだけを中継し、motion artifactの既定frame数をKUC planから導出して固定値による欠落を拒否する。92 frame PNG/GIF/MP4とmanifestを生成し、WorkspaceTabs focused testとKLE Storybook args testを通過した。これはgeneric scenarioの局所証拠であり、全tab/group operation family、keyboard/AccessKit、stale/reject rollback、KatanA host persistence effect、3 OS color emojiは未完了のままとする。
    - [/] 2026-08-26: default workbench composition を設計固定した。`WorkspaceTabs` は KUC 内で tabs、Markdown chrome、line gutter、document-find query/result/highlight、platform raster を一つの root artifact に合成する。Replace / Replace All は fixed KatanA host route 不在のため visible disabled の release blocker とし、KLE local semantics で補完しない。floating/context/code/read-only/IME は physical state-dependent overlay scenario として別途維持する。これは host effect、全操作 family、3 OS emoji の完了根拠ではない。
  - [ ] 11.0k5a5 固定KatanA sourceの tab source branchesを個別にactual host E2Eへ結び、document selection/scroll、close-confirm/force-close、pin/group persistence、reorder/group move、disabled/virtual no-op を物理入力、current-frame AccessKit target、natural action/handler/final stateで証明する。KUC/Storybook/scratch cloneの成功を代替根拠にしない。
- [/] 11.0k6 `docs/v0-1-0-kuc-root-emoji-evidence-tightening-design.md` に従い、KUC retained text-command root は root lifetime で単一の generic `PlatformFontCatalog` を共有する。TextSurface / CommandChrome / SearchStrip / ContextMenu は同じ policy、resolved color face、raw file SHA-256、catalog fingerprint を使い、個別 catalog discovery を作らない。`⭐️` (U+2B50 U+FE0F) / `☆` の crop は別 rasterizer で再描画せず、同一 RawInput trace の final root composite RGBA から KUC 内部だけで採取し、face SHA、catalog fingerprint、root RGBA/record/AccessKit hash と canonical artifact に結合する。KLE/KDV/Storybook への font path/family/pixel/child geometry 公開、font fallback、OS skip、文字列一致だけの合格を禁止する。macOS/Windows/Linux は実 profile artifact がなければ release gate を fail-closed にする。2026-08-22: shared-catalog root regression、current macOS root glyph evidence 4 tests、Apple Color Emoji pixel/hash control test、strict KUC clippy/fmt は通過。Windows/Linux provisioned profile artifacts は未取得のため release blocker のまま。
- [/] 11.0k7 `docs/v0-1-0-kuc-root-motion-artifact-design.md` に従い、KUC Storybook は closed `FullRootArtifact` receipt の順序だけを受けるgeneric GIF/MP4 writerを所有する。writerはKUC生成済みPNGのprovenance/SHA/dimension/unique stage/non-emptyを検証し、KUC管理のencoder/decodeでMP4 frame count/dimensionをfail-closedに検証する。KLE Storybookはpublic opaque root receiptを渡すだけとし、RGBA/PNG/gif/ffmpeg/compositor/fallback/handwritten glyphを保持しない。2026-08-23にKLE receipt stageをKUC連番へ戻し、KUC motion catalogueの完整 cycleだけを受け付けるようにした。KUC/KLE motion plan test、GIF/MP4 artifact生成、`ffprobe`の76 frame/1280x720確認、KLE AST lintは通過した。一方、full-surface数値gate、MP4 decoded-frame hash gate、Windows/Linux profile artifact、fixed KatanA host effectは未達であり、release evidenceではない。
- [/] 11.0k7a `docs/v0-1-0-kuc-full-editor-root-layout-design.md` §11に従い、KUC `FullTextCommandSurfaceScenarioFactory` を40行以上の汎用fixtureと状態遷移付きfull-surface scenarioへ拡張する。KUCがselection/floating lifecycle、find result/close、context submenu、readonly mutation拒否、actual resize/scroll/IMEを所有し、real-egui/AccessKit/RGBA artifactの数値gateを先に追加する。KLEはopaque scenario lease/stage/receipt relayだけを保持し、fixture text、selection/coordinates、font、markdown/host semanticsを追加しない。2026-08-23に42行のCJK/ASCII/Markdown/VS16 fixtureと6 scenarioのKUC catalogueを追加し、KLEはscenario ID/lease/stage/receiptだけをrelayする。motion planはselection、physical focus press/release、find input/IME/next/previous/close、context secondary pointer/Escape/focus return、primary dropdown trigger/itemの各aim/press/releaseとsettleを含む38 frame catalogueの完全な倍数以外をfail-closedにする。KUC scenario testはfocus後のactual scroll、resize、IME preedit/commit eventとstate、context close後のfocus return、dropdown open/select/close、unchanged redrawのlayout/composite byte stabilityを検証する。full-surfaceの全scenario AccessKit/RGBA gate、resize canonical canvas、fixed KatanA effectは未達である。
- [/] 11.0k7b `docs/v0-1-0-kuc-full-editor-root-layout-design.md` §11.6に従い、KUC automatic gutterは実測label幅だけでなくgeneric minimum hit column/paddingを所有し、40行scenarioで52px以上のgutterと本文との非交差をreal-egui/RGBA recordで検証する。KUC scenarioのprimary/floating command chromeは`CommandChromeIcon`による12個のgeneric rich-authoring affordanceをicon-only/tooltip/accessibility/group layoutで描画する。KLEはgutter width、padding、icon、command inventory、label、geometryを供給または補正しない。2026-08-23にexternal-consumer buildのKUC contractで、12操作すべてがAccessKit由来のopaque requestから対応する`CommandActivated`を一度だけdispatchすることを検証した。固定KatanA常設toolbarとの突合で`TaskList`が`Quote`と一致しないことを検出し、KUC generic icon/actionを`blockquote`へ置換して順序をtestで固定した。KUCの同一metrics-frame接続と40行fixtureは存在するが、全12操作のRGBA/AccessKit/full-surface gateは未実装である。固定Katana button inventory/effectはsource-derived native host E2Eまで未証明のrelease blockerとする。
- [/] 11.0k7c `docs/v0-1-0-kuc-full-editor-root-layout-design.md` §11.7に従い、KUC selection scenarioはfixed presentation selectionではなくsame retained rootへのphysical pointer press/move/releaseからselection/floating transitionを生成する。各stageでdocument/gutter/primary chromeを維持し、floating panelのbackground/border/corner radius/inner padding/group spacing/anchor/clamp/outside/Escape/focus returnをKUC paint plan/RGBA/AccessKit/root recordで検証する。KLEはpanel style、range、pointer座標、anchorを持たずopaque stageを適用するだけとする。2026-08-23にcurrent-frame KUC locator由来のphysical press/move/releaseと、実selection/floatingのfail-closed確認を追加した。outside/Escape/focus return、panel RGBA/AccessKit、full-surface維持の数値gateは未達である。
- [/] 11.0k7c1 §3.5.2-3.5.3のKUC `KucOpaqueTextSelectionDriver` / `KucOpaqueMotionContinuation`を実装する。current-frame locatorがactual text-surface recordからprivate hit areaを導き、KUC-issued motion frameだけが`capture_continuation`でdriverのstart/advance/acknowledgeを指定する。KLEはopaque continuationを保持・transitするだけで、selection range、pointer/rect、phase、callback resultを保存又は解釈しない。press/move/releaseは別frame、root mismatch/replay/order/final non-empty selection/floating欠落はfail-closedとする。2026-08-23にKUC public-root contract test、collapsed selection catalogue、KLE current-root artifact callback relayまで実装し、root mismatch/replay/order/empty selection/floating不在をtyped failureにした。KUC/KLE ASTとtarget testは通過したが、real-egui/AccessKit/RGBA/GIF/MP4 decodeの同時gateおよびfixed KatanA host effectは未達である。
- [/] 11.0k7d §3.5.4に従い、KUC `find` scenarioをstatic presentationからsame-retained-rootのopaque find traceへ拡張する。KUCがquery text inputのgeneric AccessKit target、opaque focus request、IME preedit/commit、next、previous、close、fixture-owned generic match/current annotation、disabled Replace/Replace All rejection、event/record/composite correlationを所有する。KLE/Storybookはopaque generic continuationをone-shot relayするだけとし、query/control ID、pointer、range、search state、replace mutationを持たない。2026-08-23にKUC external-consumer contractでquery focus、IME commit、next、previous、CloseRequested、disabled Replace/Replace All rejection、Close後のsearch target不在を検証し、KLE Storybookのopaque relayで76 frame/1280x720 GIF/MP4を生成した。最新artifact fingerprintはGIF `ffdf967a7707399d8cac8e9758d22c95f15146b9efba08e41ff0e0c91722e67b`、MP4 `2e5b2fba97d07071f42656fa98d92adadbe42367b06477d180ecb7eab27d54c2`、canonical manifest `7bb5b53c1be49cb83b7bf261624cc4b29d88fe1d6ec1f082a17477223d5c76a1`、manifest file `b07312749a5aed4fbcb7a125923f7c7c0fe35a58c35f43420b66c297311a4149`。fixture annotationはKUC paint/RGBAのvisual contractであり、固定KatanAの検索意味論やhost effectの証拠ではない。full-surface numeric/RGBA/AccessKit gate、MP4 decoded-frame hash、fixed KatanAのdocument find host effectは未達のrelease blockerとする。
- [/] 11.0k7e 外部consumerが全6 KUC full-surface scenarioをopaque leaseだけでrenderし、closed root recordの1280x720 dimensions、RGBA hash、paint-plan hash、record hash、AccessKit snapshot hashが非空であることを検証する。これは各scenarioのsame-root artifact/AccessKit生成の最低gateであり、KLEはrecord内のgeometry/RGBA/AccessKit payloadを読まない。2026-08-23にKUC external-consumer contract 9 testsで通過した。pixel occupancy、text height、match/currentの色差、floating/contextの全状態、resize canonicalization、MP4 decoded-frame hash、3 OS profile、fixed KatanA host effectは別gateであり、本項の成功で代替してはならない。
- [/] 11.0k7f KUC internal full-surface testで、resting/findのsame-style final composite RGBAを比較し、fixture-owned `generic-search-current` と `generic-search-match` のpaint colorがfind frameでのみ増えることを検証する。paint planの存在、text string、hashだけで合格にしない。KLEはcolor、annotation rect、pixel countを観測又は保存しない。2026-08-23にfocused KUC testで通過した。これはfixture visual contractだけを検証し、host query semantics、3 OS profile、fixed KatanA host effectを代替しない。
- [/] 11.0k7g KUC `context` scenarioをsecondary pointer openだけで終わらせず、same retained rootでEscape closeとtext focus returnまでのopaque stageとして追加する。open frameのcontext record/RGBA/AccessKit、close frameのmenu不在、Closed event、focus returnをKUC testで検証し、motion catalogueは新しい完全cycle以外をfail-closedにする。KLEはcontext item、pointer、menu geometry、close reasonを持たずopaque stageをrelayするだけとする。2026-08-23にKUC internal scenario 18 testsでopen composite、Escape close frame、Closed event、subsequent text focus returnを確認し、external consumer 9 testsでopaque transport経由のClosed eventだけを確認した。KLE Storybookは29-frame cycleの倍数58 frameを生成し、公開frame 016/017でmenu open/closeを限定目視した。固定KatanAのcontext-menu操作/host effectは別未達blockerのままとする。
- [/] 11.0k7h `docs/v0-1-0-kuc-full-editor-root-layout-design.md` §11.3.1に従い、KUC `CommandChromeDropdown`のgeneric language-choice profileをfull-surface scenarioへ接続する。KUCが17個のvisible language label、opaque target、pointer/keyboard/AccessKit open/select/Escape/outside/focus-return、same-root record/RGBA/AccessKit/event transportを所有する。KLEはitem count、label、target、pointer、menu geometry、close reason、selectionを読まずopaque stage/receiptだけをrelayする。2026-08-23にKUC primary dropdown triggerをgeneric `DropdownTrigger`としてAccessKit/locatorへ公開し、foreground layerへ移してtoolbar child clipを排除した。current locatorのopaque clickはaim/press/releaseを別frameで発行し、毎frameでKUC内のAccessKit targetを再解決する。KUC retained rootがAccessKitを自律有効化し、artifact compositorもforeground dropdownを本文後に合成する。full-surface 38-frame catalogueはtrigger/itemの各aim/press/releaseとclose後のsettleを実行し、opened/closed final composite RGBA hashの差、17候補表示、ItemActivated closeをKUC internal testで検証する。external consumer 12 testsでactual rootにおける17候補のclosed/open、pointer選択、ArrowDownによる最終候補到達、Enter選択、Escape後のtrigger focus return/reopenを検証し、KUC package 164 unit + 101 integration tests、strict clippyを通過した。KLE Storybookは76-frame GIF/MP4を生成し、MP4 decodeで1280x720/76 frameを確認した。未達: fixed KatanA `CodeBlockKind`、Markdown transform、undo/dirty/preview/cursor effectとnative host E2E。これらをKUC/KLEへ持ち込まず、固定host E2Eの未達blockerに残す。
- [ ] 11.0k5a 11.0k5 の visible tab/group operation は capability boolean だけで local English/action/target/value を推測しない。KUC sanitized input に localized visible/tooltip/accessibility/empty/error text と opaque target/revision/correlationを明示し、KUCが close/menu/inline IME/palette/drag/keyboard/AccessKit を retained state として所有する。structural render id、tab/group index/order/path/membership、color string、raw group-name text、egui response は public KLE transport/receipt/manifest/Debug に漏らさない。select/collapse foundation を close/menu/rename/recolor/drag/overflow/restore/pin complete と誤認しない。
- [ ] 11.0k5b host effect を伴う close/pin/restore/reorder/group operation は KUC current projection を先行 mutate しない。KUC は non-mutating generic intent を opaque closed transport に一度だけ入れ、tab/group descriptor は host が次 revision projection で確認するまで保持する。dirty confirmation、force-close、persistence、document selectionを KUC generic core state/action に読み込ませず、`TabClosed` 等の local successを host effect の証拠にしない。KUC retained state は menu/focus/hover/inline UI に限定し、physical input、stale/duplicate、unchanged descriptor、host E2Eを検証する。
- [ ] 11.0k6 11.0k の KUC opaque full-editor root は generic retained `PreviewSideRail` と internal `OutlineNavigator` を含む。opaque rail-item/panel/source-target/outline-item descriptor、capability、icon/label/AX data、button/tooltip/focus、host-projected generic leading/trailing pinned placement、overlay anchor/clipping、hover-switch delay/cooldown、sibling exclusion、outside/Escape、empty content、TOC row event、hierarchy/accordion/expand-collapse/active target/scroll-into-view、same-frame artifact/record/AccessKit を KUC が所有する。既存 KUC `structured::CollapsiblePanel`、`disclosure::HoverCard`/`Popover`、generic `TreeView`/disclosure substrate を拡張・合成し、file-specific `FileTree` API や並列 panel/hover/tree 実装を公開 root に複製しない。KUC input/output は TOC/export/story/tools/format/path/line/outline index/anchor/source priority/KatanA/KDV/KRR/browser/slideshow type を含まない。KLE/Storybook の local rail/panel/outline/`egui::Area`/timer/geometry/`TocPosition`/format/path/line/anchor/force-open/host-state mutation を AST と public RawInput/root-frame test で拒否する。rail/panel/outline mechanics は unchanged-host retained evidence、opaque host target は actual KatanA route/relay effectを必須とする。
- [ ] 11.0f KUC CommandChrome/Search controlled synchronization を完了する。Search は既存 KUC `structured::SearchControlStrip` と command-chrome search adapter を opaque root 内で拡張・再利用し、host-projected opaque presentation/capability と KUC one-shot records は KLE を非観測で通過するだけとする。KLE は selection/read-only/search value/result/action/group/item を同期又は保持しない。KUC-owned focus/dropdown/tooltip/input identity を保持し、KLE local label switch、button inventory、second SearchStrip/form store、`egui::TextEdit` は禁止する。
- [ ] 11.0f0 KUC public boundaryに opaque `CommandChromePresentation` を追加する。opaque command/group/item/**host-target** id、order、localized label/tooltip/accessibility text、KUC `UiIconProps`、search strings/capabilities/icons は host/Storybook が注入し、KLE は target/presentation を解釈せず KUC one-shot record と同じ revision/correlation で一度だけ transit する。`EditorConfig::Strings` 又は command id からの KLE label/icon/group switch、`EditorAuthoringCommand` / `EditorCodeBlockKind` collection、unknown injected command omission、blank/fallback controls を AST/contract test で拒否する。neutral crate に KUC concrete type 又は KatanA Markdown enum を漏らさない。
- [ ] 11.0f1 `KucCommandChromeBinding` を egui crate に追加し、KUC task 3.1g-15 の single retained text-command surface model を host-provided opaque presentation と editor-domain visibility policy だけで同期する。KLE は individual floating toolbar/search strip/adapter、KUC `TextSurfaceFrameRecord` caret/viewport bootstrap、old pixel DTO、panel size/clamp、command label/icon/group inventory を持たない。
- [ ] 11.0f2 KUC command/dropdown/search event を opaque host target forwarding 又は single-consumption document-search transport として forwarding する。host-injected item-to-target relation は opaque host target（KatanA toolbar の `IngestImageFile` を含む）だけを target とし、authoring target は unchanged host projection lookup が `AppAction::AuthorMarkdown` へ解決する。KLE command-id/label/icon switch、`EditorAuthoringCommand` / `EditorCodeBlockKind`、Markdown/code-kind enum、query/options/match/current-index/range/byte conversion/content mutationを持たない。Replace / Replace All は KatanA host 追加仕様判断まで blocker とし、active-match scroll は host-projected opaque source targetに置換する。KUC task 3.1g-16 が generic dropdown hit-regionを受入れるまで最終 item をKLEで補正しない。5 groups / 12 toolbar trigger、14 context authoring trigger、17 code kinds、file/clipboard-image/file-URL の3 image ingest route、unknown injected action、disabled/read-only、outside/Escape/focus return、Japanese/`⭐️`、RawInput/AccessKit/artifact/actual KatanA effectを検証する。
- [ ] 11.0f2b document search host transport を KUC current-projection capability に固定する。generic root batch 内の raw `CommandChromeSearchEvent` と sanitized search transport の二重配送を除去し、各 operation target の host-issued one-shot capability が current revision/correlation を解決する。KLE は opaque root の show/forward のみを行い、target/action table/query/replacement/resolver registry/retry queueを保持又は readbackしない。Japanese/`⭐️` VS16/ZWJ の query IME、next/previous/options/closeをphysical RawInputで起動し、KLE release では capability一回、receipt一件、raw root event不在、stale/duplicate/failure no-mutationかつ再送不能、Debug/manifest漏洩なしをKUC/KLEで個別検証する。host の Markdown-aware result/range、replace-one/all、document mutation/undo/scroll は KatanA #336 の公開後 host E2E DoD とする。
- [x] 11.0f2b1 KUC foundation: raw search channel を root batch から一回だけ detach し、canonical sanitized transport にした。target-scoped `FnOnce` capability、opaque rejection、outer forwarder 前の capability dispatch、newer projection 後の old-frame `StaleFrame` guard、Japanese IME exact `⭐️` callback/Debug leak guardを実装した。physical RawInput/AccessKit の enabled leaf 10件（query、replacement、replace-one/all、next/previous、match-case、whole-word、regex、close）ごとに、exact callback一件、raw root search event不在、receipt一件、outer forwarder一件、replay禁止、text leafの日本語/`⭐️` VS16/ZWJ Debug非漏洩を検証した。disabled/target不在、wrong capability kind、callback rejection、newer revision後のstale frameも fail-closed で確認済み（`cargo test -p katana-ui-core-egui-adapter sanitized_ --lib --locked`: 83 passed、all-target clippy `-D warnings`/fmt passed）。KLE thin transit、actual KatanA host effectは parent 11.0f2b の未完条件として別途残る。
- [x] 11.0f2b1a regex enabled target は KUC generic projection から導出し、physical RawInput click の `Regex(true)`、one-shot/replay reject、root-batch non-inclusion、opaque Debug、wrong capability kind no-callback を追加検証した。さらに match-case/whole-word/regex の host-projected initial/acknowledged boolean state を target/capabilityと同じ projection fingerprintへ含め、target不在時の unchecked/disabled、same-revision conflict、newer-revision acknowledgementをKUC RawInput/AccessKit testで確認した。KLEがstateを保持しない controlled generic inputはKUC範囲で成立した（83 passed、all-target clippy/fmt passed）。
- [ ] 11.0f2c command/dropdown activation を target-scoped one-shot capability に正規化する。KUC が toolbar/floating/dropdown/context の KUC-private structural render IDから original opaque targetへ戻し、generic `SanitizedCommandActivationTransport`だけを closed root transportへ入れる。raw `CommandChromeToolbarEvent` / floating event / dropdown child eventを generic root batch/fingerprint/cardinality/outer forwarderに残す、KLEがcommand id/label/group/icon/dropdown index/Markdown/code-kindをreadback又はaction mapする、KUCにKatanA enum/path/clipboard payloadを入れる方法は禁止する。physical RawInput/keyboard/AccessKitのdirect/dropdown、disabled/hidden/unknown、outside/Escape/focus、callback rejection、stale/duplicate/outer forwarder failure、Japanese/`⭐️`/ZWJ Debug/manifest leakをKUC個別leafで検証し、14 Markdown/17 code-kind/3 ingest routeのhost effectは後続KLE/KatanA E2Eへ結合する。
- [x] 11.0f2c1 top toolbar foundation: `SanitizedCommandActivationTransport` が top `CommandChromeToolbarEvent` を root batch から detach し、opaque target-scoped `FnOnce` capability として outer forwarder 前に一度だけ dispatch する。dropdown を持つ command は `SplitSecondary` とし、physical RawInput primary click が direct target のみを、physical secondary click + AccessKit child activation が dropdown target のみを各一回起動することを別 callback で検証した。disabled/hidden/missing/rejected/stale/replay、keyboard one-shot、raw batch非包含、opaque Debug leakも KUC sanitized root test 89件、fmt、all-target clippy `-D warnings` で独立再確認済み。floating toolbar は未接続のため parent 11.0f2c は未完とする。
- [x] 11.0f2c2 context-menu foundation: KUC-private structural item ID から opaque target-scoped `FnOnce` capability を解決し、context raw event を root batch から detach して canonical closed transport だけに入れる。actual RawInput の secondary open -> pointer leaf、nested submenu child、keyboard、AccessKit の各 route を一回だけ callback/forward/replay reject まで検証した。disabled/invisible は callback/event を作らず、missing/rejected/reentrant は typed fail-closed、parent submenu capability は child leaf 選択で不発、target/label は Debug/receipt/transport に非漏洩とした。独立実行で `context_menu_` 4件、`sanitized_` 94件、all-target clippy `-D warnings` は通過した。KUC worktree 全体の fmt gate は他の未整形差分を含むため未達であり、floating toolbar、KLE thin transit、actual KatanA host effect は parent 11.0f2c の未完条件として残す。
- [ ] 11.0f2b2 KLE production cutover は `KucRootBinding` を唯一の retained render object として atomic に置換する。host-projected opaque root input / one-shot forwarder を release path の唯一の入口とし、`KucTextSurfaceBinding`、KLE local content/selection/search/authoring/diagnostic/pixel state、`latest_kuc_*`、child aggregate/output reconstruction、direct egui input/context helper を同一 release graph から除去する。既存 `LanguageEditor` / `Editor*Control` / `EguiLanguageEditor::show(ui)` の semantic compatibility wrapper は release path、Storybook、host-E2E から到達不能に隔離し、source/dependency AST gate と actual RawInput one-call/one-forward recordで検証する。KUC full-root operation contract が先に揃わない限り partial wiring/fallback/feature flag を作らない。
- [ ] 11.0f2a KUC task 3.1g-14 と consumer-safe retained model の 3.1g-15、および visible dropdown item precedence の3.1g-16が完了するまで、KLE は TextSurface と CommandChrome を sequential に同じ `egui::Ui` へ描画して search-strip を root 外へ配置してはならない。KLE は generic single-surface `EguiTextCommandSurfaceAdapter` の controlled input/output を一度だけ domain map し、root/child rect、height reservation、`Ui` child creation、search widget/overlay、floating anchor/viewport bootstrap、dropdown hit-test/event synthesisを持たない。public `show` の actual RawInput/AccessKit で Japanese/`⭐️`/IME/edit/toolbar/document search/replace blocker/focus/outside/Escape/artifactのreachable boundsを検証する。
- [ ] 11.0f3 Storybook の `authoring_contract` から `EditorFloatingMenuPlacement`/`EditorPixel*`、`EditorAuthoringMenuState`、文字列 command/code-kind assertion を削除し、実 KUC floating record/artifact/opaque-target callback assertion に置換する。host presentation は KatanA の 14 Markdown commands/17 code kinds/image ingest/full toolbar group を opaque targets として注入し、actual RawInput の selection/dropdown/outside/Escape/focus-return/disabled/read-only/document search/replace blocker を public editor composition で実証する。full Storybook document search と replace blocker state、same-surface GIF/manifest/video まで繋がる前に source-file-only assertionへ後退させない。
- [/] 11.0f3a KUC task 3.1g-12 の public artifact compositor が完了した後、KLE egui crate が one public `show` call の latest KUC TextSurface/floating/search artifact を read-only aggregate として公開する。single root `show` と aggregate API、Japanese/`⭐️`/selection/search/optional-child clear の actual RawInput record/artifact contract は実装済み。KLE は plan merge、canvas union、pixel blend、texture sampler、glyph/fallback renderer を持たず、Storybook は actual RawInput/eframe root bounds を unchanged `ArtifactCanvasBounds` として KUC compositor に渡す。Storybook の public compositor RGBA/PNG/GIF/manifest/MP4 evidence と fallback/shape-count/manual compositor AST rejection が残る。
- [ ] 11.0f3a-1 public `show` の KUC root evidence を、Japanese/`⭐️` VS16 の色付き RGBA texture、IME/focus/selection/scroll/AccessKit、gutter active/hover/diagnostic marker、unchanged frame/artifact ownershipまで強化する。文字列又は AccessKit label だけを emoji 表示証跡にしない。現行 KUC は opaque root を未公開で、KLE の aggregate/string/shape check は有効な色グリフ証跡ではない。
- [ ] 11.0f3a-2 11.0f3a-1 を通した同一変更で、孤立した KLE-local `PlatformTextSurface`、`LineGutterModel`、`widget_text`、`widget_gutter` と専用 tests の6ファイルを削除し、KLE direct text-raster dependency を除去する。旧 renderer の移動・互換 fallback・AST exclude は禁止する。
- [ ] 11.0f3a-3 `kle-linter` に旧6ファイル名、`PlatformTextSurface`、local raster/texture/gutter renderer の crate-wide residual guardを追加し、KUC thin binding 以外の再導入を failする。
- [ ] 11.0f3b KUC task 3.1g-17 の retained text-command-context root が完了した後、KLE egui binding は KUC TextSurface-derived `ContextTargetRequested` fact と host-injected opaque context-menu tree をその単一 root に同期し、typed item event を neutral target map に一度だけ map する。KLE local right-click/keyboard coordinate、menu/Area、submenu/focus/AccessKit、paint/artifact/compositor order を追加しない。Save、host capability が editable `.md` / `.markdown` の時だけ存在する FormatDocument、14 authoring action、nested 17 code kind、file と clipboard-image の2 visible ingest itemを data-driven map する。clipboard file URL は clipboard-image handler の第三 host outcomeとして実 KatanA adapterで検証し、KLE menu leafを追加しない。public RawInput right-click/keyboard/AccessKit/submenu/disabled/hidden/outside/Escape/focus-return/colored-star artifact test と Storybook same-surface evidence を必須化する。
- [ ] 11.0f3b-1 ContextMenu の viewport overflow は KUC が所有する。KUC public frame record は current menu bounds 内で実際に hit-test 可能な item だけを返し、offscreen item は KUC scroll/focus/AccessKit state を経て新しい record へ更新する。KLE は座標補正、疑似 item selection、手動スクロール、menu bounds 外の record 利用を禁止する。KUC は長い direct submenu の最後の leaf と nested 17 code-kind submenu の最後の leaf を pointer/keyboard/AccessKit open の物理入力で検証し、KLE-owned host E2E は KatanA の実階層（Save / conditional Format / Edit / Ingest）と全 leaf を同じ public record のみで検証する。
- [ ] 11.0f4 KUC floating toolbar の panel measure/placement を完了する。KLE は current KUC `TextSurfaceFrameRecord` 由来の anchor/viewport facts と visibility policy だけを渡し、KUC が panel dimensions、clamp、outside/Escape、focus return を所有する。KLE popup-coordinate algorithm は AST で拒否する。
- [/] 11.0f4a floating toolbar は top toolbar の projection を暗黙複製しない。KUC sanitized root input は top/floating を別々の opaque command projection と controlled visibility policy として保持し、KUC-private structural IDs から各 original target-scoped capability へ一度だけ戻す。input/fingerprint/presentation mapping と top/floating event routing は実装済みで、pointer、keyboard、current-frame AccessKit node click の各物理入力が floating capability だけを一回実行し、top callback不発、root raw event 非包含、forward一回、replay拒否、target/label/geometry/child構造の公開 Debug/transport 非漏洩を確認した。actual RawInput の二段階 drag により non-empty selection から test-only floating record が出現し、collapsed selectionで消失する。disabled/hidden/missing capability、callback rejection、newer revision後のstale frameも fail-closed とし、native egui focus response が消費した `Enter`/`Space` を KUC keyboard router が再配送しない回帰を追加した。Escape/outside dismiss は same-frame floating消失、次empty frameのTextSurface focus returnまで実証した（`sanitized_` 102件、all-target clippy）。KUC は actual selection/caret/viewport record から measure/placement、outside/Escape、focus return、dropdown/AccessKit を所有する。KLE は pixel/caret/viewport/ID/label/indexを readback せず、各 host-provided opaque descriptor と visibility policy の transit に限る。generic root の read-only controlled policy は revisioned input、physical focus後の Text/IME no-mutation、selection維持、AccessKit read-only、enabled opaque command の意味非推測まで `sanitized_` 106件と all-target clippyで確認した。実 selection 後の floating public frame/record/Debug は injected Japanese/`⭐️`/opaque target/child geometry/artifactを公開せず、test-only geometry helperの production accessor不在を同じ suite と clippyで確認した。KLE binding、actual KatanA host effect を固定してから本項を完了にする。
- [ ] 11.0f5 KLE の `EditorFloatingMenuPlacement` / `EditorPixelPoint` / `EditorPixelRect` / `EditorPixelSize`、`EditorAuthoringMenuState::toolbar_placement`、pixel placement constants/module を KUC placement engine へ移行して削除する。KLE は editor-domain visibility/selection/read-only policy のみを保持し、KUC frame record 由来の anchor/viewport facts を転送する。KLE public/core に panel position/size/coordinate algorithm を残さない。
- [ ] 11.0f6 authoring control presentation を host-provided data-driven input に置換する。KLE local `command_label` switch、固定 command inventory、未知 command omission、local icon selection を削除し、opaque command/group/item id、order、localized label/tooltip/accessibility data、adapter-bound host icon props を KUC CommandChrome へ転送する。KatanA の全 group/17 code kinds と unknown opaque command の actual-egui/AccessKit test を必須化する。
- [x] 11.1 KLE の emoji / IME / grapheme caret / text area interaction 要件を KUC 既存 contract と照合する
- [x] 11.2 KLE 側で ad hoc 実装しそうな UI 汎用部を洗い出し、KUC 側に寄せるべきものを記録する
- [/] 11.3 KUC 側に追加が必要な場合は、Katana 固有 namespace を入れずに local KUC repo へ実装する。`kuc-command-chrome-runtime` の generic dropdown runtime/component/actual-egui/guard、TextSurface の scroll paint-hit-IME-AccessKit/gutter/annotation/selection/caret 座標契約、range-anchored marker の SVG bounds/hit/AccessKit/artifact、KUC CommandChrome standalone same-surface artifact、controlled scroll/focus request/acknowledgement、f32 `RelativePixels`/visible logical rows、public generic artifact compositor、consumer-safe retained root surface と visible dropdown item precedence は確認済みである。ContextMenu の generic overflow は 480x220 の KUC RawInput component evidence を持つが、KLE-owned actual `KatanaApp` host E2E（KatanA 実階層、全 leaf）は未証明である。KUC が stale smooth-scroll delta の再適用を修正し、KLE の座標・scroll・action workaround は追加していない。KLE の実 component consumption、Storybook、KLE host E2E、AST gate は未完了である。
- [/] 11.4 KLE は KUC の theme / font / TextSurface / text span / action / hit target / coordinate contract を利用し、egui fallback を正当化しない。temporary `PlatformTextSurface` / `LineGutterModel` / `authoring_helper.rs` と Storybook fallback が残るため未完了である。
- [/] 11.5 KUC に寄せた挙動は KUC 側 contract test と KLE 側 integration/storybook test の両方で検証する。CommandChrome、range-anchored gutter marker、controlled scroll/focus、f32 `RelativePixels`/visible logical rows の KUC core/actual-egui/AccessKit/artifact/guard は完了したが、KLE integration と KLE Storybook evidence は未完了である。
- [ ] 11.6 KDV の `emoji_text` / OS emoji font-family / text-raster 相当の重複実装を KUC platform text-raster runtime 利用へ移し、KLE/KDV が別々の emoji segmentation、font lookup、raster cache を持たないことを確認する
- [/] 11.7 main/orchestrator は Spark 実装結果を KUC/KLE/KDV の責務境界でレビューし、KLE-only または KDV-only の emoji 表示対策を差し戻す。KLE-owned `authoring_helper.rs` と Storybook fallback を boundary violation として差し戻し済みであり、KUC command chrome への置換まで未完了である。
- [ ] 11.8 `⭐️` は入力文字列保持だけでなく、KUC platform text-raster runtime の color glyph output、variation selector の保持、grapheme measure/hit-test を通って実 editor surface に表示されることを KUC/KLE/KDV tests と same-surface Storybook artifact で検証する
- [/] 11.9 Storybook gate (`kuc-contract-check`) と KUC `text_area_contract` は `Type("\\nemoji ⭐️")` と `ImeCommit("⭐️")` で `TextAreaEvent::EmojiInput { grapheme_count: 1 }` を必須化する。KLE same-surface consumption、exact VS16 color-glyph artifact、KLE-owned actual `KatanaApp` IME host E2E、full editor Storybook が未完のため、完了扱いにしない。
- [ ] 11.10 Storybook motion artifact のframe schedule/provenanceはKUC `FullTextCommandSurfaceMotionPlan`だけが所有する。KLEはKUC-issued scenario/stage/provenanceを不透明にrelayし、`RawInput::default()`、KLE stage label、任意のminimumへの丸め、unclassified/idle frameを生成しない。要求frame数が全scenario catalogue未満ならfail-closedとし、GIF/MP4/manifestの全frame数とKUC provenanceの一致をstrict testで検証する。artifactはfixed KatanA host E2Eの代替にしない。
- [ ] 11.11 `docs/v0-1-0-kuc-text-emoji-root-migration-design.md` の境界監査を実装開始ゲートにする。KUC single opaque root frame、`PlatformFontCatalog` の一回限り discovery/load と face SHA、三OS isolated `⭐️` versus `☆`/Japanese/IME/ZWJ proof、KUC full-root Storybook と deterministic manifest が揃うまで、KLE-local surface/aggregate/fallback の置換実装を開始しない。KLE/KDVの重複実装、child artifact再公開、shape-count/minifb/fixture証拠、KatanA変更は不受理とする。

## User Review Phase: boundary corrections

- [/] Design and plan the KUC full editor root layout contract in `docs/v0-1-0-kuc-full-editor-root-layout-design.md`. The design fixes KUC-owned generic slots, measured viewport propagation, command-family mount uniqueness, overlay/focus/IME/artifact contracts, the KLE opaque boundary, Storybook fixture states, and strict verification including separate fixed KatanA host E2E. The first KUC-only measured viewport propagation slice is implemented; three focused real-egui resize/scroll/slot tests pass. KUC text-raster now has an isolated runtime metrics foundation (determinism, scale, Japanese/ASCII/VS16 input preservation; 27 focused tests and strict crate clippy), but root/style/gutter/search/chrome/floating propagation remains unimplemented. The 2026-08-23 public-root motion artifact removed the duplicate primary toolbar but remains visually unacceptable: sparse fixture, initial floating selection, text/gutter readability, search decoration, mount identity, and fixed-host evidence remain open release blockers. No KLE coordinate/font workaround or KatanA-specific API is permitted.
- [/] 「完璧でないなら停止しない」。未達の release precondition、source closure、KUC root、KLE thin binding、full-spec Storybook、strict verification のいずれかが残る間は KLE の完了・承認・リリース可能を報告しない。KatanA actual host E2E は公開後の KatanA #336 DoD として別に追跡する。Spark 実装枠が利用不能な間も、orchestrator は source audit、設計、台帳是正、静的/実行検証を続ける。画面、スクリーンショット、動画、旧 Storybook callback、source-only/downstream simulator は完了根拠にしない。
- [ ] KatanA-compatible authoring toolbar / document search / replace の UI は KLE の独自部品として実装しない。KUC `CommandChrome` / `FloatingCommandToolbar` / `CommandChromeSearchStrip` / SVG raster / egui adapter を設計・実装した後、KLE は opaque descriptor/event の非観測 one-time transit のみを持つ。暫定 `authoring_helper.rs` は release 前に削除する。
- [ ] KatanA-compatible multiline text surface / line gutter / range annotation / IME / selection / generic accessibility UI は KLE の独自部品として実装しない。KUC `TextSurface` / shared egui adapter / TextArea / selection / ScrollArea / ContextMenu / DiagnosticsList を設計・実装した後、KLE は opaque descriptor/event の非観測 one-time transit のみを持つ。暫定 `platform_text_surface.rs` / `line_gutter.rs` と generic egui overlay を release 前に削除する。
- [ ] KatanA が持つ syntax highlighting、normal text copy/cut/paste、shortcut arbitration/conflict/read-only、undo/redo、native IME/ZWJ selection、AccessKit、document find/replace UI、未登録 rendering integration target は full source inventory から個別 feature として再分類し、KUC/KLE/KatanA host owner と runnable evidence が固定されるまで未完了とする。`Unsupported`、host-state hook、KLE-only event injection、source-file existence は完了根拠にしない。
- [/] `tools/katana-parity-check` の fixed 26-row `FEATURES` matrix と fixed 48-ID `LegacyLeafCapabilityAudit` を acceptance route から除去し、`command-chrome` / `text-surface` / `editing-history` / `accessibility-tree` / `find-replace-ui` を含む generated source closure を唯一の requirement-to-owner-to-evidence contract にする。2026-08-21 の実査で `main.rs` が両固定 inventory を実行していることを確認した。unknown feature id、missing source mapping、host-only/UI-only evidence、open blocker を fail し、要件行を減らして pass させない。2026-08-23: production main route から固定 matrix、CapabilityManifest、legacy leaf inventory を完全隔離し、generated six source-closure artifacts と execution record のみを leaf acceptance 入力とした。historical 解析は `#[cfg(test)]` に限定した。2026-08-26: canonical root にKLE/KUCのfull Git SHAとuntrackedを含むclean status evidenceを追加し、dirty treeをartifact生成前にrejectする86件のsource-closure testを通過した。workflow/Justfile materialize CLIはexact `--canonical-root` をstatic contractで検証する。ただしKUCの新規generic root実装は未commitであり、workflowはKUC SHAを全jobへ固定していない。actual source closure CI、3 OS capture、fixed host E2E、emoji proof は未達のため [x] にはしない。
- [x] fixed KatanA revision fixture は live `master` を参照 revision に昇格させず、固定 commit の clean detached checkout を使う。2026-08-21 に fixture unit test が case ごとに full `git clone --no-local` を行い長時間化することを確認した。process-local `OnceLock` の immutable cache を一度だけ固定 revision で clone/detach し、read-only seal 後に fixture で共有する。cache canonical root、HEAD、fixed source bytes、fixture cleanup 非干渉、foreign/wrong revision rejection を `source_closure` 29件で検証済み。shared mutable checkout、live-tree reuse、revision/tree SHA 検証の省略、test timeout の緩和を導入せず、immutable verified cache 又は最小 fixture tree を設計して同一固定 source bytes を検証する。
- [ ] Storybook の full-spec surface は KatanA の toolbar group、selection/read-only disabled state、code-block dropdown、image ingest action、document-search query/previous/next/close/count/highlight、replace/replace-all を実 KUC root と opaque KLE transit として提供し、各操作を real-egui event と actual host resolution/effect で検証する。MVP canvas や fallback artifact は完了根拠にしない。
- [ ] KUC `UiIconProps` の公開 SVG raster runtime と additive `CommandChromeAction` icon contract がない間、KLE/KDV に SVG parser、raster cache、文字アイコン代替を追加しない。KatanA icon assets は host-provided props として注入する。
- [/] KLE 側だけの font fallback 調整で `⭐️` 表示を良しとしない。OS 依存 emoji 表現は KDV 既存実装から KUC の汎用 contract へ移し、KLE/KDV は adapter として使う。KDV の `emoji_text` は KUC alias だが、direct `cosmic-text` 残置と KLE same-surface evidence があるため未完了である。
- [/] Storybook screenshot は判断材料に留め、合否根拠は KUC contract test、KLE input/layout integration、KDV migration test、acceptance artifact gate に置く。
- [/] main/orchestrator は Spark の実装境界違反を監視し、KUC に置くべき汎用 UI が KLE/KDV に重複実装された場合は完了扱いしない。KLE `authoring_helper.rs` と Storybook fallback は KUC migration 完了まで release blocker である。
- [/] 入力文字のガタつきを目視だけで良しとしない。Storybook motion artifact に `motion_artifact_input_line_stable_jitter_detection` / `motion_artifact_caret_bbox_tracks_model_position` / `motion_artifact_japanese_and_star_glyph_bboxes_are_stable` / `motion_artifact_line_numbers_and_markdown_helper_bboxes_are_stable` を追加し、入力行 top/bottom、prefix left/right、実 caret bbox、入力済み日本語/⭐️ glyph bbox、line number bbox、Markdown helper bbox のフレーム間安定性を数値検査する。
- [ ] interactive Storybook の入力文字ガタつきは旧 `setup_fonts` / `ctx.set_fonts` 仮説で処理しない。2026-08-14 の current source audit では当該実装 path が存在しないため、列挙済み test 名も完了根拠ではない。Spark は KUC opaque full-root の continuous public RawInput trace を各 release profile で実装し、append/IME commit/selection edit 中の unchanged prefix glyph/hit bounds、line-gutter bounds、root bounds、catalog fingerprint が exact に不変であり、caret bbox が同一 frame の KUC authoritative caret/hit record と一致することを検証する。KLE request reconstruction、child artifact、shape count、fallback pixels、time threshold、目視は受理しない。
- [/] `motion-artifact` が `EguiLanguageEditor::show` の shape count だけを確認し、動画 pixels を `StorybookFallbackRenderer` から作っていた。これは live editor の証拠ではないため、fallback pixels を acceptance から除外し、KUC platform text-raster runtime を通る同一 editor surface の artifact と数値 contract を release gate にする。

---

## 12. KatanA full editor parity audit / integration

- [ ] 12.1 `katana-ui/src/views/panels/editor/**` と `katana-ui/tests/integration/editor/**` を source of truth として全機能を再棚卸しし、syntax highlighting、clipboard text、shortcut、native input composition、未登録 test target を含む `docs/v0-1-0-katana-editor-full-parity-audit.md` に記録する
- [ ] 12.1a KatanA editor capability manifest を 26 top-level group と strict leaf case の表として、source path/line と decisive symbol、KUC/KLE/KatanA owner、KLE public actual-input evidence、KLE-owned actual KatanA host-E2E evidence の一対一表にして `tools/katana-parity-check` と audit document に追加する。leaf case は最低でも toolbar 5 groups / 12 trigger、context authoring 14 trigger、17 code kinds、file/clipboard-image/file-URL の3 image route を別々に解決する。KatanA は read-only reference とし、KatanA source edit 又は未存在 adapter module を証拠要件にしない。source-only/host-only/Storybook-only/simulator-only evidence、empty `remaining_gap`、未実行 host-E2E を fail し、将来の test 名を実行済み根拠にしない。
- [ ] 12.1b KatanA context menu を Save、editable Markdown extension 条件付き Format、14 authoring、17 code kinds、file image、clipboard image、clipboard file URL paste に分解し、actual right-click/keyboard/AccessKit、enabled/read-only/payload-none、typed host action、artifact、KatanA file IO の個別 evidence を割り当てる。KUC actual ContextMenu adapter 以前に KLE local menu を実装しない。
- [ ] 12.1c KatanA toolbar popup を pointer selection、focus change、outside editor click、diagnostic suppression、viewport clamp、code dropdown close に分解する。Escape は KatanA source に明示根拠が確認できないため、採用する場合は KUC generic keyboard behavior による user-mandated additional behavior と明示し、Katana source parity と偽装しない。
- [ ] 12.1d `find-replace-ui` を confirmed KatanA find/navigation/highlight と、user-mandated additional capability の visible replace/replace-all に分離して matrix/audit/Storybook を更新する。後者を v0.1.0 から削除せず、real provider capability、content effect、scroll/highlight、actual input/AccessKit/artifact、KLE-owned actual `KatanaApp` host-E2E evidence を同じ strict gate に置く。
- [ ] 12.1e text clipboard/cut/copy/paste、undo/redo、native IME composition、AccessKit を egui implicit behavior 又は KLE-only event injection から分離し、actual input と real document state を持つ individual runnable KLE-owned actual `KatanaApp` host-E2E case にする。Japanese/`⭐️` VS16/ZWJ/read-only/shortcut conflict を必須 case とする。
- [ ] 12.1f document lifecycle を `ContentChanged -> dirty -> preview/search/diagnostics refresh -> save/format -> workspace/document scoped undo` の actual KatanA host scenario として実証する。KLE contract、host simulator、source-only test のいずれも単独では completion evidence にしない。
- [ ] 12.1g KLE-owned host-E2E registration を検証する。KatanA reference の `integration/editor/mod.rs` 配下 source-only module、将来の KatanA adapter、又は `ui_integration_parallel.rs` registration を KLE parity の runnable evidence として登録してはならない。release gate は KLE `tools/katana-host-e2e` の実行結果と KatanA source revision/manifest snapshot を要求し、KatanA repo は編集しない。
- [ ] 12.1h `editor-shortcuts`、`image-ingest`、`dirty-save-refresh` の source inventory を KatanA 実装まで拡張する。最低限 `state/command_inventory/edit_commands.rs`、`state/shortcut_context.rs`、`shell_ui/shell_ui_shortcuts.rs`、`app/action/clipboard_image.rs`、`app/action/clipboard_file_url.rs`、`app/action/clipboard_image_macos.rs`、`app/action/process_markdown_formatting.rs`、`app/action/refresh_content.rs` と decisive function を `katana-parity-check` が source/audit/matrix 一対一で検査する。新しい source-only row を runnable evidence と誤認せず、KLE-owned actual `KatanaApp` host E2E 不在時は blocker のままにする。
- [ ] 12.1i search の visible-text/code-only と URL/HTML attribute exclusion、open focus/Enter/Shift+Enter/Up/Down/Escape/zero-result disabled transition、image-payload-over-text-paste と `file://` ingest/no-payload-or-error no-mutation、official diagnostic start-line/same-line aggregation/non-fixable display、Format extension/inline-selection/clipboard-payload enablement を個別 capability row にする。各 row は KatanA source path/line、KUC/KLE/KatanA ownership、public KLE RawInput/AccessKit/artifact、real KatanA host transition の evidenceを必要とし、visible control、source-only、Storybook-only を完了根拠にしない。
- [ ] 12.1j actual `RawInput::Paste` を KUC `ClipboardRequested` と opaque revision/correlation、host-owned document/selection/content snapshot resolution の controlled transaction として実装する。KLE は correlation を一度 forwarding するだけで token/document/content snapshot/char-range/payload を保持又は置換しない。host `Text` は KUC の一度の content transport を acknowledge し、image と画像 `file://` は `IngestClipboardImage` 一度だけを発火して host external change を待つ。KLE/KUC に OS clipboard、`file://`、extension、画像保存を実装しない。Japanese/`⭐️` VS16/ZWJ、通常 text/非画像 URL、payload-none/error、disabled/read-only、stale correlation、document switch、duplicate resolution を public RawInput と real host E2E の両方で厳格に検証し、AST で KLE/KUC の OS/image acquisition と persistent snapshot/range 混入を禁止する。
- [ ] 12.1k `katana-parity-check` を group-level selector 検査から source-derived leaf contract へ拡張する。少なくとも ContextMenu の root order `Save -> conditional Format -> Edit -> Ingest`、親子 path、Format visibility、enabled/read-only、14 direct authoring leaf、17 nested-code leaf、2 visible ingest leaf、physical secondary/keyboard/AccessKit route、KUC overflow refreshed-record invariants を別 leaf にする。clipboard acquisition (`clipboard_image.rs` / `clipboard_file_url.rs` / conditional macOS handler)、shortcut arbitration (`edit_commands.rs` / `shortcut_context.rs` / `shell_ui_shortcuts.rs`)、dirty/format refresh (`process_markdown_formatting.rs` / `refresh_content.rs`)、diagnostic dispatch と AccessKit の decisive source/function も source/audit/matrix 一対一で fail-closed にする。top-level group の green、source-only、Storybook-only、simulator-only、empty `remaining_gap` は leaf completion を満たさない。
- [ ] 12.1l `find-replace-ui` の KatanA find/navigation/highlight と user-mandated visible replace/replace-all を manifest、audit、Storybook、KUC contract 上で別 leaf にする。replace/replace-all を KatanA origin と偽装せず、KUC CommandChrome component、actual RawInput/AccessKit、content mutation、scroll/highlight、artifact、KatanA host-effect evidence を全て要求する。
- [/] 12.1m parity leaf manifest の各行に、KatanA `path:symbol` marker、visible/menu path、state condition、neutral relay 又は shortcut execution mode、KUC/KLE/KatanA owner、class-correct input-origin locator、expected actual KatanA document/state/file effect、executed KLE-owned host-E2E locator を構造化して保持する。`editor_direct_ui`/host-continuation/user-extension は public `RawInput -> EguiLanguageEditor::show`、KatanA-owned `editor_shortcut` は physical KatanA RawInput/router/action trace と same-run KUC root/AccessKit focus/retained input の相関を持ち、KLE mounted-causality を記録してはならない。どれかが欠ける leaf、top-level group の集約、shared selector、Storybook-only/source-only/simulator-only evidence を fail-closed にする。`docs/v0-1-0-editor-requirements.md` の 2026-08-14 leaf table を最小集合として、text/IME、document/history、toolbar lifecycle、context enablement、clipboard/image acquisition、search transition、diagnostic aggregation、shortcut priority、view/split persistence を別 row に維持する。2026-08-14 に Spark が schema の途中差分を残し、`cargo test -p katana-parity-check --locked` は `leaf_inventory_tests_rejections.rs` の sibling module import (`E0432`) で失敗した。さらに、途中差分の `visible_menu_path <- selector`、`state_condition <- "always"`、`typed_kle_request_or_state <- source marker`、`expected_actual_katana_effect <- host effect description` は leaf 固有の source evidence ではないため採用不可である。Spark 実行枠の回復後、compile blocker とこれらの共通テンプレートを先に除去し、各 leaf を exact source branch と executed evidence で個別に埋める。現時点の途中差分は完了根拠にしない。
- [/] 12.1n source-universe gate を先に完成させる。2026-08-14 に actual KatanA revision `4f6a6287c650a38633c7baeb544a92e739c68567` で editor 28、integration test 8、cross-module 21 の initial seed set を `docs/v0-1-0-katana-editor-source-universe.md` に記録したが、同日監査で `views/top_bar/search_logic.rs`、`views/app_frame/tab_toolbar.rs`、`app/action/{dispatch,dispatch_tertiary,process_helpers,process_diagnostics}.rs`、`app/{document,diff_review,preview}.rs`、`app_action{,_types}.rs`、state/theme/linter paths の到達漏れを発見した。従って「計57」は不正確であり、完了根拠ではない。Spark は revision/file SHA-256/AST branch catalog/leaf manifest の相互差分に加え、UI host、action dispatch/handler、data-refresh、generic presentation、test-oracle edge をたどる generated source closure を `katana-parity-check` へ実装する。各 file は decisive function/branch へ展開し、editor behavior leaf 又は非機能 helper の理由を一意に記録する。現行の `REQUIRED_LEAF_COUNT = 48` authoring-only manifest、absent `kle_downstream_adapter.rs` の deferred 扱い、shared actual-input selector/harness は全て不合格とする。missing reference file、未展開 decisive branch 又は closure edge を fail-closed に検出する。KatanA を編集して reference を合わせることは禁止する。
- [/] 12.1n0 `docs/v0-1-0-source-closure-operational-input-design.md` に従い、`SourceClosureInput` の versioned canonical non-generated input、固定 KatanA provenance、三 GitHub profile probe、raw evidence SHA、profile matrix merge、`generated_at_utc` の非同一性扱い、immutability、fail-closed lifecycle を先に契約化する。次の実装 batch は本設計の field-to-capture mapping と Windows/Linux 欠如・不一致 rejection を満たすまで materializer/六 artifact 実装へ進めない。設計書だけでは実装完了・三 OS 実行完了・UI/emoji parity 完了と扱わない。actual-root binding は `ActualReferenceVerifier` が supplied read-only git checkout の固定 revision、typed tree capture、実 bytes SHA、tree fingerprint を scan 前後に検証し、24件の source-closure 回帰テストで確認済み。2026-08-23: run-scoped `target/source-closure/<run-id>` staging、macOS/Windows/Linux の exact profile set、cross-run、partial、symlink、checksum rejection を実装し、assembled input path、validation receipt、independent loader verification まで確認済み。canonical publication は固定 revision の `artifacts/v0-1-0/source-closure-input/<fixed revision>` に temp sibling copy、再 hash、atomic rename を行い、mismatch/no-overwrite を拒否する。三 OS の実 capture、固定 KatanA host effect、emoji proof は未達。
- [/] 12.1n1 `docs/v0-1-0-parity-manifest-schema.md` に従う `source-closure.json`、`action-origins.json`、`branch-catalog.json`、`leaf-manifest.json`、`execution-record.json`、`storybook-artifacts.json` を `katana-parity-check` の唯一の canonical input/output として実装する。六つは KatanA revision/tree、KLE/KUC tree、user-mandated extension ledger、generator fingerprint を一致させる。source closure の unresolved edge、action origin の unresolved/duplicate/invalid extension、branch catalog の unclassified branch、leaf manifest の aggregate/shared selector/source-marker/state `always`、execution の event drop/duplicate/simulator/local completion、artifact の KUC opaque-root/proof/hash 不一致をすべて fail-closed にする。旧 static count や互換 manifest は同時には受理しない。2026-08-21 時点で `source-closure.json`、AST-derived `branch-catalog.json`、AST-derived `action-origins.json` の immutable triple publication は実装済みであり、cfg/if/match は全件 `unclassified`、action origin は definition/construction/dispatch/unique-handler/body/input-candidate/terminal-candidate の source fact を持つが、physical input、origin classification、inter-handler route、final host effect は未証明の `unresolved` のまま validator が reject する。profile schema は `katana_revision` を含むよう改訂し、fixed revision の read-only cloneから新形式macOS raw capture（`/tmp/kle-source-closure-20260821-r2`、profile fingerprint `sha256:e7b12c5636f48e98ba73c0d358f6ea91a20b4fc658a802a4ac3c22ad8d203280`）を再生成済みである。Windows/Linux profile が無いため provenance merge/materialization は意図どおり未実行である。leaf/execution/Storybook artifact の生成と canonical acceptance cutover は実装済みだが、actual canonical artifact が不在のため runtime runner は 3 blockers で fail-closed となる。2026-08-23: canonical immutable publication artifacts は固定 revision 配下に実装し、temp sibling copy + rehash + atomic rename と mismatch/no-overwrite rejection を確認した。assembled input path、validation receipt、independent loader verification も確認済み。source closure CI、3 OS capture、fixed host E2E、emoji proof は未達であり、本項は未完了のままとする。
  2026-08-28: validator は既知 leaf を参照する artifact の存在だけでなく、leaf-manifest の全 leaf に execution-record entry と Storybook artifact entry があり、各 `execution_id` / `storybook_stage_id` が一致することを必須化した。さらに各 leaf の `required_profile_ids` が execution と Storybook artifact の双方で macOS / Windows / Linux 全件を被覆しない場合を reject する。各 Storybook artifact は canonical root 相対の regular media file と実 SHA-256 一致も必須で、missing/tampered media、path traversal、symlink を reject する。missing leaf/profile coverage、stage mismatch、media mismatch の回帰を追加し、focused 15件・`katana-parity-check` 全208件・strict clippy を通過した。これは generated canonical artifact の完全性条件であり、未生成の actual three-profile artifact を補完するものではない。
- [/] 12.1n1a fixed-reference external UI dependency index は `egui` の lock package/source/checksum、AST-derived dependency symbol/span、KatanA AST invocation edgeを `source-closure.json`へ記録する。欠落・曖昧・未読込・macro/dynamic・非`Context` receiver・hash mismatch は `complete=false` と unresolved evidence に留め、visual/emoji parity、leaf、host effectを満たさない。2026-08-21にsource-closure focused 61 tests、strict clippy、changed-file rustfmtは通過したが、actual fixed referenceが5 invocation edgeを満たすか、三OSのtext/emoji実行証跡、leaf joinは未完了である。
- [/] 12.1n1b source/branch/action factsからdeterministic candidate identity/fingerprint/provenanceを作る generated leaf joinを追加した。KUC component、KLE opaque transit、actual host execution/effect、Storybook stageの不足はcandidateごとにunresolved evidenceへ残り、candidate statusはcanonical validatorで必ず拒否される。2026-08-21にsource-closure 71 testsとstrict clippyは通過したが、completed leaf、execution record、Storybook artifact、actual host effectは未実装である。
- [/] 12.1n2 `docs/v0-1-0-source-closure-generator-design.md` の六 phase を Rust `syn` AST、module/import/item index、conservative method/callback/macro resolution として実装する。`AppAction` は definition/dispatch/handler/final effect を別 edge にし、全 construction site を backward trace して action origin を一意分類する。`docs/v0-1-0-user-mandated-leaves.json` は唯一の non-source input として requirement anchor/KUC component/host route/fingerprint を検証し、wildcard/count/category/未登録 extension を拒否する。動的又は曖昧な edge を推測・握り潰ししない。全 direct source/action-route seed の mutation、alias/trait/macro/cfg/early-return/unresolved edge、artifact/event/effect fingerprint mismatch の fail-closed test を追加し、static `INVENTORY_FILES`、token scanning、deferred nonexistent adapter を同時に受理しない。2026-08-23: run-scoped staging、exact profile set/cross-run/partial/symlink/checksum rejection、assembled input、validation receipt、independent loader verification、canonical immutable publication の mismatch/no-overwrite rejectionを generator/materializer 側の静的契約として確認した。parent verification は git diff check、fmt、`katana-parity-check` 183 tests、AST lint、strict workspace lint、OpenSpec strict validation passed。source-closure CI の committed/pushed workflow 実行、三 OS actual capture、固定 KatanA host effect、emoji proof は未達。
- [ ] 12.1n3 KatanA `Cargo.lock` で固定された behavior-bearing external UI dependency を source closure に含める。少なくとも `egui 0.36.1` の package/source/checksum/source-file hash/symbol と KatanA `TextEdit::multiline`、`TextEdit::{load_state,store_state}`、`Event::Paste`、`Context::consume_shortcut` の invoking edge を `external_ui_semantic_dependency` として生成する。外部 UI API は native host-boundary の省略対象ではない。lock/source/symbol/leaf replacement の不一致又は未解決を fail-closed とし、KLE egui fallback、推測した既定挙動、source-only dependency test を受理しない。
- [ ] 12.1n4 source closure は KatanA document `TabBar` の mount、`tab_item`、context menu、drag、group header/popup、navigation と全 emitted `AppAction` を定義/dispatch/handler/final state・persistence effect まで辿る。document tab と workspace-tab shell を source span で区別し、各 select/close/restore/pin/reorder/group/collapse/inline-rename branch を individual leaf にする。dirty close の `pending_close_confirm` は KLE root UI origin を持たない `ForceCloseDocument` continuation として action-origins に `unmounted_editor_state_continuation` を記録し、pending-state/no-document-mutation leafを検証する。KUC generic `TabStrip` root record/AccessKit/actual input と KLE actual host E2E effect が揃うまで、tab group/operation count、source-only handler、fixture mutation、KLE local force-close dialogを受理しない。
- [/] 12.1n5 source closure は KatanA `StatusBar`、`ProblemsPanel`、scope、diagnostic renderer、bulk fixes、fix preview と全 emitted action を mount/input/definition/dispatch/handler/final state・review/browser/persistence effect まで辿る。ready/error/warning/success/info、dirty/activity、panel open/close、OpenTabs/ActiveTab、expand/collapse、official/hidden、zero/nonzero、location/docs/entry-file-visible fix、preview present/missing/invalid/truncated を individual leaf にする。KUC generic StatusStrip/DiagnosticsPanel root record/AccessKit/actual input と class-appropriate declared effect が揃うまで、status text count、source-only handler、simulator/fixture mutation を受理しない。panel/scope/disclosure は `kuc_retained_ui_effect` と unchanged host observation、jump/fix/docs は actual host E2E を必須とする。export activity 等の app-shell sibling は source span の非 editor rationale を必須とする。2026-08-26: local KUC に `EguiStatusBarAdapter` と `EguiDiagnosticsListAdapter` の Raster/AccessKit/action/compositor slice、`StatusDiagnosticsProjectionLease`、public facade-only root composition を追加した。Japanese/`⭐️`、generic status segment press、progress/icon/tooltip/popover、diagnostic severity/item/quickfix、virtualized viewport scroll と standard keyboard action を actual RawInput、AccessKit、one-shot opaque transportで確認した。diagnostic locator は表示 label/path/raw ID を出さない stable opaque identity を使い、offscreen targetを拒否する。generic per-entry code-diff fix preview は pointer/keyboard/AccessKit と outside/Escape close、one-shot root transportで確認した。generic stable-scope selector は label/path conversionなしに membership を絞り込み、pointer/keyboard/AccessKit、stale/disabled reject、root locator、one-shot transportまで確認した。KLE AST は Status/Diagnostics child model/action/event/adapter を拒否し、更新後の KLE Storybook 全30件と92-frame motion artifact gateが通過した。ただし全 individual leaf、fixed-host effect、3 OS emoji evidence は未実装であり、本項は完了ではない。
- [ ] 12.1n6 source closure は KatanA `central_content`、`SplitMode`/`PreviewOnly`、horizontal/vertical split、preview content、Markdown section route、KDV document-surface worker/frame/command/failure、KDV/KRR browser session/input/navigation/frame/failure、fullscreen/slideshow を mount/input/branch/typed event/host state/native boundary/test-oracle まで辿る。CodeOnly/PreviewOnly/Split、axis/order、resize/ratchet/persist、scroll/hover/source target/task、document/browser/fullscreen/slideshow を individual leaf とし、KatanA `Cargo.lock` resolved `katana-document-viewer 0.5.2` の package checksum/API symbol/file hash と non-rendering KLE-to-KUC projection probe を manifest 化する。Markdown text projection は KDV `PreviewSurfaceImage`/`ViewerNode.rect` を reject し semantic node/span/source target を KUC PlatformFontCatalog layout/raster/hit-test に接続する。local KDV `0.2.8` checkout は API evidence に使わない。KUC-to-KDV dependency、KLE local preview renderer/fixture bitmap、aggregate `preview` case、source-only effect は fail-closed とする。
- [ ] 12.1n7 source closure は `view_commands`、preview side tools/Tangochou、`AppAction::{ToggleSplitMode,ToggleCodePreview,SetViewMode,SetSplitDirection,SetPaneOrder,ToggleScrollSync,ToggleTaskList,ToggleSlideshow,ToggleSlideshowHoverHighlight,ToggleSlideshowShowDiagramControls,RefreshDiagrams}` と Escape/close route を definition/dispatch/handler/final state/native effect まで展開する。`RefreshDiagrams` は `shell_ui/shell_ui_update.rs` の theme-update/no-pending enqueue と manual virtual-document refresh の `editor_host_continuation` として backtrace し、pending preservation、cache reset、active/no-active、virtual manual/non-manual を individual leaf にする。`ToggleCodePreview` の三遷移、visible `SetViewMode` 三遷移、direction/order の両方向、sync の両方向、valid/stale task、windowed/already-fullscreen open、restore/preserve close、設定の両方向を individual leaf とし、aggregate cycle/control は受理しない。KLE/KUC は KatanA task parsing/global index/source offset/layout persistence を実装せず、KUC retained viewport leaves と host/native leaves を declared-effect class で分離する。さらに current KatanA が `katana-language-editor` を依存に持たず中央/横split/縦splitで legacy `EditorContent::new` を直接生成することを manifest admission gate に記録し、KatanA が read-only の間は KLE -> actual KatanA rendered-editor effect を成功として記録する execution record を fail-closed にする。
- [ ] 12.1n8 source closure は KatanA lock-resolved `egui 0.36.1` `TextEdit` external semantic dependency を `TextEdit::multiline` invocation から `EventFilter`、`events`、mutating-key handler、cursor-range navigation/pointer helper、IME/accessibility outputまで展開する。`Copy/Cut/Paste/Text/Enter/Tab/Shift+Tab/undo/redo/Delete/Backspace/Ctrl-H/K/U/W/selection navigation/pointer/IME` の every match arm/modifier/selection/read-only/OS predicate を individual leaf にする。KatanA が `code_editor()`/`lock_focus(true)` を使わず default `EventFilter { tab: false }` のため Tab/Shift+Tab は text indentation ではないことを manifest と test に固定し、KUC generic focus route/no-text-mutation と surrounding host routeを検証する。外部 crate source version/checksum/file hash/symbol の不一致、static family count、ASCII-only case、KLE local string/byte/clipboard/geometry implementation、egui fallbackは fail-closed とする。
- [ ] 12.1n9 `docs/v0-1-0-user-mandated-leaves.json` の `replace.current` と `replace.all` だけを `user_mandated_extension` origin として生成する。ただし固定 KatanA source に一般文書 Replace / Replace All の UI/action route が存在しないことを一次事実にし、`AppAction::ReplaceText` / `DocumentEditOps::handle_replace_text` は lint/review single-span route として分類する。ユーザー明示のテキスト置換は削除しないが、KatanA host 追加仕様判断が完了するまで release blocker とする。KLE match/range/byte conversion/content mutation、KLE local replace/search semantics、source-origin UI claim、KUC への Katana 固有 API、unregistered extension、aggregate replace-all count、Storybook-only callback を fail-closed にする。
- [ ] 12.1n10 source closure は KatanA `PreviewSidePanels` と TOC/export/story/tools submodules を direct editor root として展開する。TOC capability、pinned-left/pinned-right、hover open/dismiss/cooldown、empty-source、hierarchy leaf/parent selection、accordion disclosure、expand/collapse-all、CodeOnly/PreviewOnly/Split anchor-priority/fallback、`state/toc.rs` candidate stability/click suppression/generation/reset、active auto-scroll/vertical guide/empty-outline、rail seven control、Export/Story/Tools open/close/hover-delay/sibling branches、four export formats、story toggles/slideshow、tools commands、active/no-active metadata、TOC row/view-mode scroll guard を action origin/branch/leaf/effectまで個別に辿る。KUC retained panel/outline mechanics と actual host effect/UI input relay を declared-effect class で分離し、KLE local rail/panel/outline/timer/format/path/line/anchor/scroll/`TocPosition`/`TocState`/direct `AppState` mutation、shared hover/export selector、action-only fixtureを fail-closed にする。
- [ ] 12.1n11 source closure は current `CommandInventoryItem` 全件を availability、declared shortcut、`shell_ui_shortcuts` priority/context/reservation と action origin/handler/effectまで展開する。save/close/restore/document-search/refresh/image-ingest と全 authoring shortcutは individual `editor_shortcut` leaf、workspace/application-only commandは source-spanned `host_only` recordにする。一 action の menu/shortcut 複数 originを独立記録し、static count、action definitionだけ、shared keyboard trace、host-only省略を fail-closed にする。
- [ ] 12.1n12 source closure は `TabToolbar` の `Breadcrumbs` / `BreadcrumbMenu` と `UrlSourceBar` / `OpenUrl` を editor-frame root として展開する。breadcrumb は virtual final label、slash/backslash/empty segment、no-workspace label、workspace final/non-final、empty/nested directory candidate menu、file candidate selection/close を個別 branch とし、選択時は `SelectDocument -> dispatch -> handle_action_select_document -> DocumentOps::handle_select_document` の existing/new/image/preview/search/diagnostics/temporary-workspace continuationまで辿る。source address は text/preedit/focus、button submit、lost-focus Enter、blank rejection、history absent/open/select-without-submit と、`OpenUrl` の `file://` recognition、invalid URL、local validation/canonicalization/openability/canonical-url failure、local document/HTML/read failure、HTTP pending、HTML browser-source success/failure、binary surface success/failure、collector error/timeout/disconnect/multiple pendingを individual leaf とする。KLE path/URL/tree/history/payload/response parsing・state/fixture、direct `UrlTabState` mutation、KatanA/ehttp/KRR/browser mock、shared `OpenUrl` selectorを fail-closed にする。
- [/] 12.1n13 source closure は KatanA/KUC release matrix の `macos-latest`、`windows-latest`、`ubuntu-latest` ごとに実行する。profile record は actual `rustc -vV`、full `rustc --print cfg`、Cargo feature/dependency graph、lockfile/tree hash と active/inactive `cfg` edge を持ち、三 profile の classified union 以外を受理しない。少なくとも `clipboard_image_macos` mount、clipboard image macOS fallback/non-macOS absence、reveal-in-OS 三 branch、update installer macOS/non-macOS、production-only dispatch callback を source-span classified branch として保持する。profile-only macro/trait/callback/external UI edge、missing runner、default-host reuse、inactive branch omission、aggregate cross-platform result を fail-closed とする。各 generated artifact/execution/media stage は profile fingerprint を持ち、emoji leaf は profile-specific KUC resolved color face/file SHA-256 と isolated `⭐️` versus `☆` proof を必須とする。2026-08-23: workflow は macOS/Windows/Linux の三 artifact を明示的に個別 download し、merge-multiple を使用せず、同一 run の staging/canonical package を upload する構造を持つ。source-closure CI は committed/pushed workflow から実行しておらず、actual three-OS capture、fixed KatanA host effects、emoji proof は未達。parent verification の full `just check` は workspace tests 309件到達後、KUC Storybook compile 中の disk exhaustion で subsequent rerun が blocked となったため、pass と扱わない。
- [ ] 12.1o KatanA source-derived leaf と user-mandated visible replace/replace-all について `EditorError::Unsupported` を release-path から排除する。少なくとも `katana-language-editor-egui` の `unsupported_controls.rs` / `host_controls.rs` / `search_control.rs`、Storybook の `host_runtime_helpers.rs`、crate MVP description を AST で検出し、該当 capability が actual KUC component、KLE opaque one-time transit、KatanA host effect を持つまで fail-closed とする。`Unsupported` を期待する test、Floem future-work、source-only evidence は completion 根拠にならない。
- [ ] 12.2 各 KatanA editor feature を KLE neutral contract、egui adapter、KUC runtime、KatanA host adapter のいずれで満たすか再分類する
- [ ] 12.3 すべての feature に runnable 自動検証を割り当てる。Storybook 表示だけ、`Unsupported` のみ、docs のみ、または source-file existence で KatanA 既存機能の代替完了にしない
- [ ] 12.4 KLE-owned release evidence が、read-only local `katana-ui` を path dependency として用い、KLE public input から source-derived leaf ごとの declared effect を通せることを、全 feature の runnable evidence と open blocker がない状態でのみ通過する release blocker として検証する。`in_process_host_effect` / `native_external_host_effect` は既存 editor integration tests と同等の KatanA document/state/file effect を通し、`kuc_retained_ui_effect` は current KUC root/AccessKit transition と bootstrapped read-only KatanA no-mutation observation を通す。KatanA 側を編集して adapter を追加することは本作業の対象外とする。
- [/] 12.4a `tools/katana-downstream-check` で KatanA 風 downstream adapter が diagnostics/problems、navigation/view、document state を `katana-language-editor-egui` 経由で駆動できることを検証する。host-state simulator のみは actual KatanA host evidence ではないため、source-derived leaf E2E が未完了の間は部分完了とする。
- [/] 12.4c `tools/katana-downstream-check` で KLE action/report を KatanA host state 相当の view mode / split direction / scroll / document search / dirty-save / Problems scope / ingest / authoring / diagnostics state machine へ反映できることを検証する。source-derived KatanA leaf effect と physical KUC input が未証明の間は部分完了とする。
- [/] 12.4d `tools/katana-parity-check` で KatanA baseline の runnable wrapper command と source-only editor module を audit document と照合し、source-file existence を KLE integration evidence と誤認しないことを検証する。2026-08-27 に checker 自体の 192 tests は通過したが、canonical source-closure は dirty KLE provenance を fail closed し、fixed KatanA host bridge/effect evidence は未接続のため部分完了とする。
- [/] 12.4e `tools/katana-downstream-check` の host-state simulator で save / format / file image ingest / clipboard image ingest / clipboard file URL ingest / diagnostic fix-all / view toggle の host-owned side-effect intent が KLE action stream から欠落しないことを検証する。simulator evidence は source-derived actual KatanA side effect の代替ではない。
- [/] 12.4f `tools/katana-downstream-check` で KatanA 風 host event drain が `EditorEvent` の content / origin / cursor / selection / diagnostics / action を host state へ反映できることを検証する。actual KatanA state/file IO と source-derived leaf case が未接続の間は部分完了とする。
- [/] 12.4g `katana-parity-check` は Storybook/artifact work より先に KLE-owned declared-effect target、KatanA source revision/manifest snapshot、各 leaf の source/class-correct input origin/KUC root/AccessKit/class-appropriate effect 証拠を検査し、欠落なら release-check を停止する。`editor_direct_ui`/host-continuation/user-extension は KLE public RawInput、KatanA-owned `editor_shortcut` は physical KatanA router trace と same-run KUC focus record を用い、KLE mounted-causality を偽装しない。`kuc_retained_ui_effect` は bootstrapped KatanA no-mutation observation を必須とする。KatanA adapter module の不在を blocker と誤認しない。
- [ ] 12.4ac KLE-owned release harness は local read-only `katana-ui` を path dependency とし、input-origin class ごとの実経路を実行する。`editor_direct_ui` / `editor_host_continuation` / `user_mandated_extension` は public KUC root `RawInput` / AccessKit record、nonpersistent KLE opaque-transit、unchanged host target resolution、既存 read-only observer による実 KatanA buffer/dirty-save/authoring/search/diagnostic/document effect を revision/correlation で結合する。`editor_shortcut` は KatanA physical `RawInput` / shortcut router / action / handler effect と同じ run の KUC focus 又は retained-input record を結合し、KLE が router を駆動した、又は KLE が mount されたとは主張しない。`KatanaApp::trigger_action`、direct `AppAction` injection、KLE semantic action/event queue は禁止する。KUC-retained UI leaf は KatanA action を発行せず、valid bootstrap 後の unchanged host observation を記録する。KatanA revision/manifest と source snapshot を記録し、egui versions を隔離して release blocker として実行する。clipboard case は payload-free KUC request -> KLE opaque one-shot transit -> KatanA raw-image/file-list/image-file-URL/text acquisition priority、image asset/Markdown host external change、failure/stale/read-only no-mutation を証明する。`katana-parity-check` は未実行 class-appropriate evidence を fail とする。KatanA adoption は明示承認後の別 gate であり、本 task は KatanA を編集しない。
- [ ] 12.4ac1 release host-E2E は通常の mutable `tools/katana-host-e2e/Cargo.toml` を証拠に使わない。`docs/v0-1-0-external-host-e2e-design.md` の Fixed Read-Only Build Selection に従い、compiled manifest rootから導くstandard sibling checkoutのfixed detached clean revision、source-closure profile checksum、canonical provenance fingerprint、KatanA vendor patch source を検証してから隔離 harness をbuild/runする。`--katana-source`又は外部path selector、通常manifestへのfallback、KatanA worktree edit、source mismatch/dirty/profile missingのskipはfailとする。
- [ ] 12.4ad source-derived leaf を `kuc_retained_ui_effect`、`in_process_host_effect`、`native_external_host_effect` に明示分類し、`docs/v0-1-0-external-host-e2e-design.md` を実装契約として release gate に組み込む。KUC retained UI は current root/AccessKit transition と valid bootstrap 後の unchanged host observation を必須とし、KatanA action/direct AppState mutation を禁止する。現行 `ActionBridge` の `UnsupportedAction` / `ExternalHostIntentUnavailable`、headless `pending_dialog_action`、ignored OS clipboard test は完了証跡にしない。file picker、raw image、file list、percent-encoded image `file://` は、KatanA を編集せず隔離した macOS Accessibility/Pasteboard driver で actual KUC root RawInput -> nonpersistent KLE opaque transit -> unchanged KatanaApp host resolution/frame -> same-run asset/link/dirty/explorer 又は no-mutation を証明する。file picker は non-headless KatanA action と AX notification-driven separate worker により real dialog を選択し、`pending_dialog_action` や fixed sleep/retry loop を最終証跡にしない。固定待機・座標クリック・手動操作・KLE/KUC payload 注入・clipboard 非復元・skip は fail とする。
- [ ] 12.4ae KLE の release path から `EditorAction` と KatanA `AppAction` の意味的な total mapping を除去し、closed neutral opaque host-target resolution に置換する。KUC retained UI leaf（Problems panel/scope/disclosure、breadcrumb open/close、source-address edit/history、tab/rail/outline mechanics 等）は host mapping を持たず root transition/no-mutation record とする。host-effect leaf は KUC が host-projected opaque target/revision/correlation を発行し、KLE が非永続で一度だけ転送し、host だけが source-derived KatanA action/handler/effect を解決する。diagnostic fix/docs、gutter activate、scroll sync、select-and-jump、document selection、buffer edit、document search、text clipboard/history を個別 leaf として解決し、host-effect leaf に `UnsupportedAction` を許容しない。Replace / Replace All は固定 KatanA source に一般 UI/action route がないため、user-mandated extension blocker として KatanA host 追加仕様判断まで未完了にする。`HostCommand`、任意 authoring command string、`EditorAuthoringCommand` / `EditorCodeBlockKind` / `EditorAuthoringMenu*`、diagnostic `url`、`IngestClipboardFileUrls { urls }`、KLE persistent content/query/origin/line/anchor API を廃止する。authoring は host-projected opaque target/revision/correlation を一度だけ forward し、host だけが `MarkdownAuthoringOp` / `CodeBlockKind` を解決する。document edit、document search、viewport/gutter/select-and-jump、source-address、group-name submitted text は `EditorAction` 外の一回消費型 transport として exact KatanA route にだけ直送し、KLE は保存・解析・coordinate/range conversion・retry・artifact/log serialization をしない。payload-free ClipboardRequested -> opaque correlated host resolution -> host external document update/no-mutation transaction へ置換し、旧 release path を AST で拒否する。KatanA-specific action/payload/URL parsing は KLE/KUC に追加しない。
- [ ] 12.4ae1 source-closure generator は `AppAction` の definition/dispatch/handler だけで KLE feature を生成しない。全 reachable construction site を backward trace して `editor_direct_ui`、`editor_shortcut`、`editor_host_continuation`、`user_mandated_extension`、`unmounted_editor_state_continuation`、`host_only`、`unresolved` に一意分類した generated `action-origins.json` を出力する。`user_mandated_extension` は fingerprinted `docs/v0-1-0-user-mandated-leaves.json` の exact entry/KUC RawInput/AccessKit と、固定 source にrouteが無い場合の KatanA host 追加仕様判断 blocker を明示している時だけ許可する。dirty close の `CloseDocument -> pending_close_confirm -> ForceCloseDocument` は mandatory regression: current renderer/shortcut 無しの `ForceCloseDocument` を unmounted とし、KLE/KUC local confirmation UI を AST/source-manifest で拒否する。origin 不明、重複分類、action-only fixture、source span 無し、unregistered extension は fail とする。
- [ ] 12.4af `tools/katana-host-e2e` を action-only bridge から source-derived neutral relay へ置換する。direct-root leaf は public KUC RawInput/AccessKit record、KLE one-time nonpersistent transit、unchanged host resolution/effect を revision/correlation で結合する。ordinary user text transport は KLE が内容/origin/cursor/selection/range を保持せず `UpdateBuffer -> handle_update_buffer` へ一度だけ到達し、host external/disk update は KatanA -> KUC root の一方向 projection、clipboard は payload-free correlated host transaction、command/diagnostic/navigation/save/refresh/format は host-issued opaque target の host-only resolution とする。KatanA `editor_shortcut` は physical router mode と same-run KUC focus recordを結合し、KLE relay/mount causality を主張しない。silent drop、duplicate update、cross-document write、wrong-direction host external replay、direct `AppAction` injection、KLE content/query/range/action persistence を fail とし、downstream simulator/Storybook counter を evidence にしない。KLE `search_control.rs` の local `replace` / `replace_all` content mutation は削除対象だが、固定 KatanA source の一般 replace route 欠落を KLE/KUC local semantics で補完しない。visible replace / replace-all は KatanA host 追加仕様判断と actual host effect が揃うまで release blocker とする。
- [ ] 12.4af1 12.4ac/12.4ad/12.4af および既存 host "resolution" の表現を、source-derived physical KatanA UI input relay として実装する。KUC RawInput -> KLE opaque transit の後、host bridge は correlation/revision/source UI locator だけを記録し、unchanged KatanA の actual pointer/key/IME/AccessKit route を semantic dynamic targeting で駆動する。KatanA が自然に出した action/handler/frame/effect だけを記録し、`KatanaApp::trigger_action`、direct `AppAction`/`pending_action` assignment、action-map unit test、fixed coordinate、raw input replay without current target、KatanA adapter/patch を AST/E2E で拒否する。actual UI relay が到達不能な leaf は source span と理由を記録して release fail とし、KLE/KUC implementation 又は simulator で補完しない。
- [ ] 12.4af2 physical host-input driver は KatanA `FullOutput` から同一 frame の AccessKit snapshot を evidence-only に保持し、source manifest の role と host-projected accessible-name hash で current target を一意に発見してから event を送る。frame/node/role/name/bounds hash、source input span、natural action/handler/final effect を同じ execution record に結合する。`with_markdown_editor_document`、direct document/view fixture、`pending_action_for_test()`、pending `AppAction` を final result とする file URL/paste test は migration residue として置換し、physical workspace/document bootstrap と final asset/Markdown/dirty/no-mutation effect を検証する。KLE/KUC は coordinate、semantic input、`AppAction` を生成・保存せず、発見不能/曖昧/無効 target は fail-closed とする。
- [ ] 12.4ag `docs/v0-1-0-external-host-e2e-design.md` の Host Bootstrap Contract を実装する。release host-E2E は物理 workspace/document を KatanA source-derived workspace-open、document-selection、required view/split/search の physical UI routes で開いた後に KLE RawInput を開始し、bootstrap input/action/frame chain を execution record に残す。`app_state_mut()`、direct `Document` creation、`open_documents` / `active_doc_idx` / view/search/diagnostic state の直接変更、`AppAction::OpenWorkspace` 等の直接 action injection を `tools/katana-host-e2e` で AST 拒否し、read-only test hook は既実行 host effect の観察補助以外に使わない。
- [ ] 12.4ag1 macOS physical workspace bootstrap を `docs/v0-1-0-external-host-e2e-design.md` の Executable Physical-Bootstrap Plan に限定して実装する。fixed detached KatanA の通常 `KatanA` binary を別processで起動し、execution-local `CARGO_TARGET_DIR` / `KATANA_CONFIG_DIR` を強制する。OS AX API でKatanA windowと当該controlを前frameのsemantic role、固定KatanAに同梱される全localeの `menu.open_workspace` から生成したソート済み・重複なしのname digest集合、ownershipから一意解決し、real KatanA UI input -> real `rfd` folder dialog -> OS AX dialog selection -> real workspace scan completion -> fresh AX snapshotで対象Markdown tree entryをphysical select -> real document activationの順に証明する。config/workspace fixture/process/AX pre-post/final effectの各digestを一recordに結合し、fixed coordinate、sleep/poll retry、raw label/locale/path/text、default user config、direct `AppAction`/`pending_action`/`AppState` mutation、KatanA edit、missing AX authorizationのskipをfail-closedにする。正規3OS source closureが未取得であるため、このhost E2Eは未達であり、macOS実装やbootstrapの存在だけを完了根拠にしない。これはbootstrapだけであり、KLE token、Storybook、markdown/search/replace/emoji leafの完了根拠にはしない。Windows/Linux native driverとprofileは別未完了taskとして残す。
- [ ] 12.4ag1a physical bootstrap target は `KATANA_OPEN_WORKSPACE_ROLE` / `KATANA_OPEN_WORKSPACE_NAME` 等のraw環境変数、test fixture、user-configから受け取らない。fixed source-closure generator がrevision/profile/source-span付き role digest と、固定KatanAに同梱される全localeの `menu.open_workspace` から生成したソート済み・重複なしのname digest集合を含むtarget recordを発行し、host runnerはchild launch前にそれを検証してinternal locatorを構成する。正規3OS source closureが未取得であるため、このtarget recordによるhost E2Eは未達のまま扱い、raw label/PID/coordinate/path/localeをevidenceやpublic APIへ出す経路、未生成recordのmanual setup、stale/mismatch fallbackはAST/E2Eでfail-closedにする。
- [ ] 12.4ag1b physical native test の現行 `KATANA_FIXED_SOURCE` / `SOURCE_CLOSURE_PROFILE` / `KATANA_NATIVE_TARGET_RECORD` / `KATANA_WORKSPACE_FIXTURE` path env は外部path入力禁止に反するため release blocker とする。次実装は compiled-in canonical workspace layout と manifest root から導く標準 `target/source-closure`、および fixed ref を配置した standard run root のみを読み、native test 内部で一意の workspace fixture を生成する。profile/record の path、raw target/PID/coordinates/fixture path を env、CLI、user config、test fixture 引数から受け取らず、raw値を evidence/public API に出さない。3OS closure assembled artifact は同一 workflow run で protected macOS self-hosted runnerへ渡し、PR任意コードを同 runnerで実行しない（protected dispatch/release only）。runner protection、AX/input authorization、artifact transfer、source/profile/record mismatch、target lookup、final host effect の欠落は skip ではなく fail とする。workflow の構造実装は存在するが、protected actual native run、3OS closure artifact の同一run転送、AX complete bootstrap、final host effect が未証明であるため、本項は `[ ]` release blocker のまま維持する。
- [ ] 12.4ah KLE-owned release harness は KUC StatusStrip/DiagnosticsPanel の public RawInput/AccessKit event を class-appropriate evidence に接続する。ready/error/warning/success/info、dirty/activity、open/close、両 scope、expand/collapse/file disclosure、zero/nonzero、preview、hidden/disabled/stale は `kuc_retained_ui_effect` として same-root transition と unchanged host observation を実証する。location jump、entry/file/visible fix、docs は host-issued opaque target を一度だけ transit し、host alone が `SelectDocumentAndJump`、`ApplyLintFixesForFiles`、`OpenLinterDoc` と実 document/review/browser effect に解決する。KLE linter batch/path/URL/payload/action生成、直接 `AppState` mutation、simulator counter、source-only panel test は拒否する。
- [ ] 12.4ai KLE-owned release harness は KUC WorkspaceViewport/PreviewViewport の public RawInput/AccessKit event を source-derived KatanA view/preview evidence に接続する。generic resize/retained layout/overlay/focus leaves は same-root KUC transition と bootstrapped unchanged host observation を持ち、view mode/axis/order/scroll/select-and-jump/task/document-frame/browser/fullscreen/slideshow host leaves は exact KatanA state, KDV session or native effect を持つ。direct `AppState` mutation、KLE coordinate/scroll/anchor computation、KatanA egui preview copy、KDV private API/fixture bitmap、simulator counter、fixed wait は拒否する。
- [ ] 12.4aj KLE-owned release harness は KUC `BreadcrumbNavigator` / `SourceAddressBar` の public RawInput/AccessKit event を source-derived editor-frame evidence に接続する。breadcrumb virtual/no-workspace/final-label/menu-empty/nested-directory/file-selection と source text/preedit/history absent/open/select/button/lost-focus Enter/blank を individual `kuc_retained_ui_effect` root transition と unchanged bootstrapped host observationで証明する。file candidate は exact KatanA `SelectDocument` dispatch/handler/document/preview/search/diagnostics continuation、source submit は `file://` local document/HTML/error と real-HTTP pending/HTML/binary/error/timeout/disconnect/browser effect を個別に持つ。KLE は opaque target又は非観測 one-shot text transitだけを一度通し、host alone が actionを解決する。real loopback HTTP transport と real temporary file は許可するが、KatanA/ehttp/KRR/browser mock、direct `UrlTabState`/tree/document mutation、KLE URL/path/payload implementation、fixed wait、simulator counter は拒否する。
- [ ] 12.4ak KLE-owned release harness は document search の action-shape gap を actual KatanA UI host-input relay で閉じる。`DocSearchQueryChanged` が query payload を持たず既に `DocSearchBar` が更新した KatanA state を読むこと、close/Escape も UI state branch であることを source closure に固定する。KUC `SearchStrip` の query/close one-shot transport は KLE を non-Clone/non-Serialize で一度だけ通り、bootstrap 済み unchanged KatanA `DocSearchBar` の実 input/focus/close route へリレーされる。open/toggle/focus、empty/filter/nonempty-no-result、button/Enter/Shift+Enter/arrow directions、zero-match no navigation、wrap、Escape lost-focus predicate、editor/preview scroll を individual leaf にし、KUC RawInput/AccessKit、relay fingerprint、KatanA UI effect を join する。direct `SearchState`/`AppState` assignment、action-only query fixture、fixed coordinate/mock/raw-query artifact、KLE search parsing/range/cache/retry は AST/E2E で拒否し、actual UI relay が不能なら fail-closed とする。KatanA source edit は本 task の解決策ではない。
- [ ] 12.4al KLE-owned release harness は KUC `PreviewSideRail` / `OutlineNavigator` の public RawInput/AccessKit event を source-derived side-rail evidenceに接続する。TOC unavailable/available、pinned leading/trailing、hover open/dismiss/cooldown/empty-source、hierarchy leaf/parent selection、accordion disclosure、expand/collapse-all、active target source-priority/stability/click-suppression/generation/reset/auto-scroll/vertical guide/empty outline、each button pointer/keyboard/AX route、panel open/close/hover delay/sibling replacement/outside/Escapeは same-root retained transition と unchanged bootstrapped KatanA observationを持つ。refresh、search、HTML/PDF/PNG/JPG export、story setting/slideshow、tools view action、metadata、TOC row selectionは exact unchanged KatanA handler又は actual KatanA UI input relayの effectを持つ。host semantic timing is driven by deterministic monotonic input-frame timestamps, never sleep/retry. KLE/KUC direct `AppState` mutation、`TocPosition`/`TocState`/format/path/line/anchor payload、coordinate/timer fixture、mock/export counter、fixed waitはAST/E2Eで拒否する。
- [ ] 12.4am KLE-owned release harness は generated command-inventory shortcut leaves を physical key RawInput から KatanA の actual shortcut router/action/handler/effectまで実行する。KatanA は現 revision で KLE を mount しないため、shortcut leaf は `katana_shortcut_router` mode として、same-run の KUC root/AccessKit focus 又は retained-input record を revision/correlation で結合するが、KLE RawInput が router を駆動したとは主張しない。各 active context、availability、text-entry reservation、modifier specificity、first-match/no-double-dispatch、save/close/restore/search/refresh/image ingest/authoring shortcutを個別証明し、workspace/application shell commandは source-spanned host-only recordだけを持つ。KLE/KUC shortcut parser/router、shared keyboard fixture、direct action injection、static command count、mounted KLE integration claimは拒否する。
- [ ] 12.4i KLE-owned host-E2E で KUC root public input / opaque one-shot transit から view mode / select-and-jump / dirty-save-refresh / multi-document state を実 KatanA host state と file IO まで明示的に検証する。KLE は view/document/range semantics を構築せず、KatanA source は marker としてのみ使い、KatanA test module の追加はしない。
- [ ] 12.4j KLE-owned host-E2E の independent KatanA oracle と real buffer transform assertion で、KUC-origin opaque authoring target が KLE one-time transit を経て host-only `AppAction::AuthorMarkdown` 解決へ接続されることを検証する。KLE は authoring request enum/string/payload 又は direct action injection を持たない。
- [ ] 12.4k KLE-owned host-E2E で KUC-origin opaque target が host-only resolution を経て `ToggleCodePreview` / `ToggleSplitMode` / format route の KatanA 実 host state と markdown format file IO へ接続されることを検証する。KLE は action type、format semantics、file IO を持たない。
- [ ] 12.4l KLE-owned host-E2E で、日本語と exact `⭐️` VS16 が public KUC root input、nonpersistent KLE transport、KatanA 実 buffer の順に同じ code point sequence で保持されることを検証する。KLE font fallback/normalization/text buffer は存在させない。
- [ ] 12.4m KLE-owned host-E2E で、reference/read-only document state が write を拒否し、KatanA 実 buffer を変更しないことを検証する。
- [ ] 12.4n KLE-owned host-E2E の fresh-document cases で、source closure が生成した opaque authoring target/revision/correlation から KatanA host projection lookup と `AppAction::AuthorMarkdown` 経由で全 14 Markdown operation と全 17 `CodeBlockKind` が実 buffer を固定期待値どおり変換することを検証する。KLE `RunAuthoringCommand`、command string、code-kind enum 又は直接 `AppAction` injection は拒否する。
- [ ] 12.4o KLE-owned host-E2E で、KUC-origin opaque format target の unchanged KatanA 外部変更が workspace/document scoped `TextEdit` undo state に記録され、2文書それぞれが自分の before-format content へ戻ることを検証する。KLE `FormatDocument` API/semantic action は存在させない。
- [ ] 12.4p KLE-owned host-E2E で、KUC root の一回限り ordinary-content transport が KatanA 実 dirty state、preview hash、doc-search matches、diagnostics timestamp、save/file IO を更新することを検証する。KLE content event/state は完了根拠にしない。
- [ ] 12.4q KLE-owned host-E2E で、KUC diagnostic/problems の opaque target が unchanged host resolution を通じて KatanA 実 `AppAction::ApplyLintFixes` に接続され、lint-fix diff review 起動と confirm 後の実 buffer 更新まで行うことを検証する。KLE diagnostic action/payload は存在させない。
- [ ] 12.4r KLE-owned host-E2E で、public KUC RawInput が opaque authoring target/revision/correlation を一度だけ発行し、unchanged KatanA host authoring path が no-selection / selection-range の pending editor cursor restore を記録することを検証する。KLE の cursor state、command string 又は direct action injection は拒否する。
- [ ] 12.4s KLE-owned host-E2E で、KUC generic file-image opaque target と payload-free clipboard paste request が KatanA 実 `process_image_ingest` に接続され、asset file 生成、markdown link 挿入、dirty state、explorer refresh side effect を検証する。KLE image/clipboard-file-URL intent/payload/API は存在させない。clipboard image は raw image、file list、file URL、macOS pasteboard、supported extension、payload-none/error、read-only を host backend contract と実 host-E2E に分け、ignored live OS clipboard test を完了根拠にしない。
- [ ] 12.4b KLE-owned host-E2E が KUC root event の opaque one-shot transit と host-only resolution により KatanA `KatanaApp` の view mode / scroll / dirty-save / Problems scope へ反映することを検証する。KLE semantic event/action、direct `AppAction` injection、KatanA repository への adapter 追加は不要かつ本作業スコープ外とする。
- [ ] 12.4x KLE-owned host-E2E により、KUC public composition / IME commit から `⭐️` VS16 の KatanA 実 `KatanaApp` buffer 反映と dirty mark を検証する。KLE/KUC raw injection だけ又は KatanA source-only test は完了根拠にしない。
- [ ] 12.4h `tools/katana-parity-check` は source-closure leaf / execution の blocker が残る場合は fail し、open blocker を許容しない release readiness gate であることを保証する。checker はコンパイル可能で strict 184 tests pass だが、source closure artifacts、execution evidence、fixed host E2E が unavailable のため release gate は fail-closed のままであり、未達である。
- [/] 12.4t KLE-owned host-E2E で line-gutter visibility と code-block menu open/select/close を KatanA source marker、KLE public RawInput、real KatanA host effect の三点で検証する。候補名の列挙又は KatanA source-only test は証拠ではない。
- [/] 12.4u KLE-owned host-E2E で toolbar popup の selection/focus/outside editor click/viewport clamp/code dropdown close を三点証拠で検証する。KatanA `toolbar_popup` unit test は source marker の補助情報に限定する。
- [/] 12.4v KLE-owned host-E2E で context-menu / search / navigation / view modes / layout persistence を三点証拠で検証する。KatanA adapter module の有無を根拠にしない。
- [/] 12.4w KLE-owned host-E2E で select-and-jump / scroll-sync を KatanA 実 UI/coordinator effect まで検証する。
- [ ] 12.4y generated source closure で KatanA `layout.rs` / `syntax.rs` / `EditorConfig::syntax_highlighter` の actual editor reachability を先に fail-closed で判定する。runtime/macro/extern edge を含む到達 path がある場合だけ、その exact syntax branch を KLE public RawInput、KUC span/AccessKit record、actual KatanA host-E2E を持つ独立 leaf にする。到達不能が証明された定義は hash/span/rationale 付き helper として catalog に残し、syntax-rendered parity を主張しない。いずれの場合も KLE 独自 highlighter、egui layout、font/color fallback を追加しない。
- [ ] 12.4z KatanA の text clipboard / cut / copy / paste と `ShortcutMap` conflict/read-only behavior を独立 feature として KLE contract、actual host-E2E、release gate に追加する。KatanA `edit_commands` availability、Recording > Modal > Editor > Preview > Global context priority、editor text-entry shortcut preservation、modifier specificity、first-match-only dispatch を host-E2E で個別に検証し、KLE は host shortcut router を再実装しない。
- [ ] 12.4aa KatanA `editor/rendering.rs` の source-only tests を source marker として inventory に登録し、`katana-parity-check` が KLE public RawInput と actual host-E2E の実行を検査するよう更新する。KatanA test target の登録又は編集は要求しない。
- [ ] 12.4ab 日本語 / `⭐️` / ZWJ grapheme 選択で authoring transform と IME composition を実 KatanA UI input path から検証し、host-state hook や KLE-only event injection を唯一の完了根拠にしない
- [ ] 12.4ao `docs/v0-1-0-editor-interaction-source-audit.md` の固定KatanA source監査を実装契約へ反映する。document findのopen/query/next/prev/close、workspace Markdown search、line gutter、常設toolbar、selection floating toolbar、context menu、code-block menu全17種、file/clipboard image ingestを各UI trigger・handler・precondition・close/focus・host effectの個別leafとして登録し、source markerだけでは完了扱いにしない。KUCはgeneric input/text/raster/AccessKit/popup/menuを所有し、KLEはopaque composition/one-shot transitだけを所有し、KatanA固有の検索・authoring transform・document/file IOはhostに残す。
- [/] 12.4ao0 `docs/v0-1-0-fixed-katana-host-observability-design.md` に従い、`katana-host-e2e` は変更不能な固定KatanAのための disposable workspace/isolated config bootstrap、current-frame source-derived editor AccessKit locator、physical pointer/keyboard/AX activation、correlated external host-effect observerを所有する。in-process `KatanaApp`、`RawInput`、pending action、座標、fixed wait、KLE/KUC projection/payload injectionをevidence pathから拒否する。2026-08-23: phase 1 は固定 source の `GlobalWorkspaceState` JSON schemaで isolated `KATANA_CONFIG_DIR/workspace.json` を作成・write/readback検証し、native command前に必ず準備する。75 host library tests と full AST gate は親再検証済み。current-frame editor locator、physical input、external host effects、macOS/Windows/Linux artifactは未実装のまま。
- [/] 12.4ao0a 固定 revision の editor body は無名 `MultilineTextInput` で、親 `ScrollArea`/`Frame` も無名、`egui::Id` はnative AX identityではない。roleのみの選択は衝突するため、source-closure と host harness は geometry/document value/推測label/RawInput/internal idを使う editor locator を拒否し、native current-frame observation がsource-derived correlationを証明するまで `TargetMissing`/`TargetAmbiguous` を fail-closed blocker とする。2026-08-23: observation-only candidate audit はrole/name/description/ancestor/stateをredacted digestとして記録し、source revision/span/role不一致、無名候補、重複候補をtyped failureにする。native AX adapterはOpen Workspace button recordから分離した context-menu surface `MultilineTextInput` contractをgeneric `AXTextArea` translationへ接続し、run固有workspace basename相関、bounded redacted traversal、zero/multiple/attribute/unsupported typed failureを実装した。physical integrationは観測を呼ぶが、2026-08-23 parent実行ではsource-closure target artifact不在のため2 testが`target_record path does not exist`でfail-closed。実native candidate artifact、activation、physical input、external effectは未達であり、KLE/KUCまたは固定KatanAにlabel/semanticsを追加しない。
- [/] 12.4ao4 `docs/v0-1-0-search-host-boundary-design.md` に従い、KLE core/Storybook のlocal query match/range/regex/navigation/replace/document mutation/active-index/text stateを削除し、KUC generic search-control presentation/eventとKLEのopaque one-shot transitだけに移行する。KLE release は public input、one-shot receipt/replay rejection、disabled/no-mutation、`⭐️` U+2B50 U+FE0F を証明し、KLE/KUC/Storybookに host workaround を置かない。2026-08-23: KLE executable `find`/`find_next`/`replace`/`replace_all` と Storybook local algorithms/state/text hostを削除。AST search-host boundary ruleはlocal semantic state/algorithm/mutationとcore routeを拒否し、generic editing utilityはsearch routeから到達不能にする。Markdown-aware match/range/navigation/refresh/scroll/undo/replace の実 document effect は KatanA #336 の公開後 host E2E DoD とする。
- [/] 12.4ao5 `docs/v0-1-0-authoring-host-boundary-design.md` に従い、KLE core/egui/Storybook から `EditorAuthoringCommand`、`EditorCodeBlockKind`、authoring menu/cursor/selection state、authoring command/code-kind string mapping、`RunAuthoringCommand` と local Markdown transform を除去する。KUC generic command chrome/context menu/floating popup のhost-projected presentationとopaque one-shot eventだけを用い、KLEはreceipt/correlation以外の意味状態を持たない。2026-08-23: KLE core public authoring types/lifecycle/control/re-export、`RunAuthoringCommand`、`HostCommand`、`AuthoringTransform` origin、local command/code-kind labelsとStorybook KatanA action enumerationを削除し、Storybook contractをreceipt-onlyへ変更。authoring AST ruleは全KLE/KLE-egui/Storybook pathでcore type/mapping/transform/popup stateを拒否し、visual catalog/opaque receiptを許可する。parent/worker verification: core 20 tests、Storybook 42 tests、full formatter、full AST workspace、strict kle-linter clippy passed。KUC generic interactive leaf coverage、全14 operation/17 code kind/toolbar/context/floating lifecycleのphysical fixed KatanA buffer/undo/dirty/preview/file E2Eは未達。
- [/] 12.4ao6 `docs/v0-1-0-kle-opaque-host-action-boundary-design.md` に従い、残るKLE `EditorAction`/`EditorActionRequest`/`EditorActionSource`/`EditorActionControl`/`EditorEvent::ActionRequested` とaction payload（save/format/image/clipboard/diagnostic/problems/gutter/scroll/jump/view mode）を削除し、KLE/KLE-egui/StorybookをKUC rootのopaque one-shot receiptだけへ移行する。意味actionのcompatibility wrapper、KatanA `AppAction` mapping、document/path/URL/range/cursor/coordinate payload、counter-only successを追加しない。各固定source leafはphysical KatanA inputからfinal external effectまたはno-mutation typed blockerまでを別途host E2Eで証明する。2026-08-23: action semantic API removal is partial, not complete. KLE core/egui/Storybook `EditorAction` family and authoring, scroll/gutter/diagnostic/Problems/navigation/view semantic contracts were removed; action-host-boundary AST passes. Remaining fixed-host effects and full opaque boundary are unproven.
- [ ] 12.4ao1 固定KatanA sourceに一般文書Replace/Replace AllのUI/action routeが存在しないことをrelease gateで明示的に検出する。`AppAction::ReplaceText` と `DocumentEditOps::handle_replace_text` はlint/review等の単一span置換であり、一般検索置換の完了根拠にしない。KLE側のlocal `replace` / `replace_all`、query/range/content mutation、KatanA-specific action mappingを禁止し、host仕様が確定するまでReplace/Replace Allを未達blockerとして保持する。
  - [/] 2026-08-28: `katana-parity-check` の source-closure input は user-mandated JSON を hash のみで受理していたため、schema、固定2 leaf の順序、`katana_direct_ui_origin=false`、generic `SearchStrip`、単一span `ReplaceText` resolver、KLE ownership prohibition を strict に検証するよう更新した。さらに fixed KatanA source の全 Rust file を read-only scan し、`ReplaceText` の qualified/unqualified construct が action type と dispatch 以外に存在せず、`ReplaceAll` は全 source で不在、dispatch/handler は host-owned span replacement、document search に replace control がないことを fail-closed に検証する。実ドキュメントを読む regression を含め201 checker tests、strict clippy、AST lint が通過した。
  - [ ] 固定KatanA sourceから一般文書Replace/Replace Allのcontrol/action originが不在であることを生成closureで明示し、KatanA hostの追加仕様とactual host E2Eが成立するまでrelease blockerを解除しない。
- [ ] 12.4ao2 authoringの14操作（inline 4、structure 8、reference 2）と`CodeBlockKind` 17種を、selection/no-selection、reference/read-only、UTF-8/IME、cursor restore、dirty/undo/previewの実KatanA buffer effectまで個別検証する。toolbar/context/floating popupのpointer/keyboard/AccessKit、outside/Escape close、focus handoff、viewport clamp、diagnostic suppressionを分離し、KLE/KUC単体のaction・候補列挙・Storybook表示を完了証拠にしない。
- [ ] 12.4ao3 image ingestをfile picker、clipboard raw image、clipboard file list、percent-encoded image `file://`、ordinary text paste、payload-none/error、read-only、unsaved documentに分離し、asset file、Markdown link、dirty、Explorer refresh、no-mutation/errorを実hostで検証する。OS clipboard依存のignored test、`pending_action`、固定座標、fixed wait、手動操作、KLE/KUC payload注入は完了証拠にしない。

- [ ] 12.4ap KUC/KLE root integration design を固定する。KUC generic root と platform raster が owner であり、KLE は token / `show` / one-shot transit だけを所有する。現行KUC transportはopaque forwardだけ可能でhostがgeneric eventを一回消費するpublic dispatcherを持たないため、先にKUCへgeneric dispatch primitiveを追加する。KLE child render、font/emoji fallback、local search/replace semantics、host state mutation、KUCへのKatana固有API持込みは禁止する。現状は KUC generic root はあるが KLE main editor `show` と host effect の接続がなく、Storybook counter-only forwarder は不合格であることを design gate に記録する。2026-08-23: この前提のKUC slot-mount identityは実装済み。legacy tokenの両slot同居は同一familyとしてfail-closed、distinct versioned familyだけを許可し、retained root更新でtext/selection/scroll/focus/compositionを保持する。adapter全144件、KUC core 226件、format、adapter strict clippyは通過したが、KLE root integrationとactual host effectは未着手のため本項は未完了のままとする。2026-08-26: KUC `FullTextCommandSurfaceScenarioSession` を追加し、generic text/selection/search/replacement input の次frame projectionをKUC内でのみ保持する。physical IME commit後のone-shot dispatch、monotonic lease revision、Japanese/`⭐️` VS16/ZWJ の保持、replacement inputがtextを変更しないことをKUC testで固定した。KLE Storybookはこのsessionのopaque leaseのみをretain/synchronizeし、direct root context、counter-only router、fixture/presentation payloadをASTで拒否する。これはgeneric Storybook UIの入力維持に限り、KatanA search/replace/buffer/undo/file effectとfixed-host E2Eの未達を解消しない。
- [ ] 12.4aq KUC/KLE root integration implementation を行う。最初にKUCがopaque transportを一回だけgeneric text/search/command/context-menu dispatcherへ展開するpublic contractを実装し、host-issued opaque target/revision/correlation以外のKatana固有action/document/path/URL/range/replace semanticsを持ち込まない。KUC private sanitized style builderはgeneric `TextCommandSurfaceStyle` factoryへ移し、sanitized rootとStorybook hostが同じKUC theme/font/raster factoryを共有する。次にKLEはKUC `EguiTextCommandSurfaceRootFactory` のopaque tokenをdecode/clone/serialize/inspectせず、actual main editor `show`で受け取り、一回だけreal host forwarderへ渡す。KUC root frame record/hash、AccessKit record、KLE transit receipt、host effect correlationを同一execution correlationに結合し、KUC `SanitizedDocumentRootFactory` の再導入、KLE local renderer/fallback、fixture callback、counter-only adapterを追加しない。
- [ ] 12.4ar KUC/KLE root integration evidence を作成する。成功条件は actual main `show`、non-counter real host forwarder、KUC root / AccessKit / host effect が同じ correlation で結合されることである。valid KUC presentation tokenはhostがKUC generic modelから生成するため、KLE test/runtimeへchild model constructor又はopaque payload組立を持ち込まない。現行Storybook `main` はproviderを注入せず`MissingHostProjection`で停止するため、同じpublic frame loopへgeneric projectionとreal host forwarderを注入するまでlive harnessと扱わない。KLE binding leaf、provider注入済みStorybook live frame、provider不在`MissingHostProjection`、固定KatanA実hostの入力・文書効果・日本語/`⭐️` code-point保持を別々のstrict testで検証し、source inventory 全件を満たすまで完了扱いにしない。source/import/call、fixture callback、Storybook-only、screenshot/video、画面確認だけでは完了にしない。

---

## 13. v0.1.0 release

### 2026-08-23 Latest Verified Physical-Parity Status

- [/] Local gate progression passed: formatter/check, strict clippy,
  workspace tests (305), AST checks, KUC contract checks, and Storybook motion
  public-root checks.
- [/] `just check` remains failed because
  `katana-host-e2e-context-menu` returns fixed-host `UnavailableBridge`.
  There is no public fixed-KatanA document bootstrap/editor-target input route,
  and no fake bridge is allowed. The failure is fail-closed and is not parity
  evidence.
- [/] 2026-08-26: host-E2E source selection now requires an explicit
  `KATANA_REPO` Git worktree and rejects the former stale `/tmp` source path.
  Against fixed KatanA revision `4f6a6287c650a38633c7baeb544a92e739c68567`,
  `katana-repo-adapter-check` proves that KatanA lacks the KLE/KUC
  dependencies, downstream adapter wrapper/source, Linux/Windows mounts, and
  CI clone/ref wiring. The resulting `UnavailableBridge` is current evidence
  of absent real-host adoption, not a KLE parity success.
- [/] Three-profile source closure and actual fixed KatanA effects remain
  unproven. General document Replace / Replace All remains a host-contract
  blocker. No v0.1.0 release completion is claimed.
  2026-08-28: KatanA #336 confirms KUC v0.3.1 is an intermediate release.
  Downstream adoption requires the published KUC #22 generic full-editor root
  with macOS/Windows/Linux exact color-emoji evidence. A local KUC worktree,
  path/git dependency, or the v0.3.1 gate alone is not release readiness.
  On the same date, `.github/workflows/source-closure.yml` was present only as
  an untracked local file and `gh workflow list` had no `source-closure`
  workflow. Its native job also executes only `physical_open_workspace`, not
  the full editor leaf/E2E matrix. Neither the local workflow file nor an
  Open-Workspace smoke is accepted as three-profile closure or editor parity
  evidence. The local workflow now requires all capture, assembly, and native
  host jobs to resolve the tag derived from the workspace `katana-ui-core`
  dependency version (`v0.1.4` at this current path-dependency revision);
  static gate regressions reject a missing checkout or an unpinned `master`
  checkout. This checkout is CI dependency resolution and provenance only,
  never registry/public-release evidence; KLE must update the contract with its
  registry dependency in KLE issue #8.
  Publication now requires the materialized source-closure tree, copies it into
  the canonical source-closure publication, and verifies its tree fingerprint
  before and after the copy. The native parity command receives that exact
  canonical artifact directory rather than the checker default. This makes the
  generated source/branch/action evidence observable to the native gate while
  retaining failure for the still-absent generated leaf manifest, execution
  records, and Storybook media artifacts; partial source materialization is not
  accepted as parity.
  The materializer now serializes its source-derived leaf-join candidates as
  `leaf-manifest.json` with their `candidate`/unresolved facets preserved. This
  makes missing leaf ownership and evidence observable from canonical output;
  it does not synthesize terminal statuses, execution records, or Storybook
  media, so the strict validator continues to reject the incomplete closure.
  A local macOS capture against fixed KatanA revision
  `4f6a6287c650a38633c7baeb544a92e739c68567` recorded 1,093 Rust source files,
  155 active cfg edges, and 389 inactive cfg edges. It is one native profile
  only. Requesting `windows-latest` on that macOS host was rejected with a
  rustc-host mismatch, confirming that local OS masquerading cannot fill the
  Windows/Linux evidence gap.
  The local workflow contract now requires a subsequent
  `KATANA_REPO=../katana just katana-parity-check` step, and the checker rejects
  its removal. This closes the CI design gap but cannot provide execution
  evidence until the workflow is tracked, merged, and run against the required
  three-profile inputs and actual KatanA bridge. KLE issue #11 owns that
  tracked-workflow, execution, and full-host-E2E condition.
  2026-08-28: the source-closure validator now rejects a manifest unless every
  source-derived leaf has its declared execution and Storybook stage, complete
  macOS/Windows/Linux profile coverage, a relative regular numbered PNG stage
  under the artifact root, validated PNG chunk structure (IHDR/IDAT/IEND and
  CRC32), and a matching SHA-256. Missing leaf/stage/profile/media, invalid
  media format, and tampered media regressions are covered;
  `katana-parity-check` had 213 passing tests, with formatter, strict Clippy,
  AST lint, and OpenSpec strict validation passing. These are checker-contract
  tests only: no canonical full-leaf
  artifact, tracked three-profile workflow run, or actual KatanA host evidence
  exists yet.
  2026-08-28: the former workflow seed of only
  `views/panels/editor/text_edit.rs` was rejected as source-universe
  incomplete. `docs/v0-1-0-source-closure-roots.json` now fixes the reference
  revision and distinguishes the required direct editor/integration/tab-bar
  directories from individually declared app/state/preview roots. The
  assembler expands only those roots against the pinned KatanA checkout,
  canonicalizes/sorts the resolved Rust paths into `SourceClosureInput`, and
  rejects missing roots, symlinks, mixed `--seed-path` bypasses, or a workflow
  without the manifest. Two resolver regressions and a workflow mutation test
  cover this contract. A subsequent exact path comparison against the
  source-universe ledger added the four required KatanA test-oracle roots
  (`doc_search_tests`, `document_edit_tests`, and both diff-review test files);
  the deliberately nonexistent `tests/integration/editor/kle_downstream_adapter.rs`
  remains excluded and fail-closed. `katana-parity-check` has 216 passing tests, formatter,
  strict Clippy, AST lint, and OpenSpec strict validation passing. This is a
  source-root admission repair only: the generated closure still has candidate
  leaves and no three-profile execution/media or KatanA host evidence.
  The root admission now also captures the raw
  `v0-1-0-katana-editor-source-universe.md` bytes in provenance and carries
  their SHA-256 into every `ManifestRoot`. The fixed-revision root manifest
  stores the same SHA-256; assembly rejects a document/manifest/provenance
  mismatch before expanding any seed. A drift regression proves that changing
  one side alone is rejected. The source-universe capture and the fixture
  evidence writer were split into cohesive modules to retain the AST file-size
  boundary. `katana-parity-check` has 217 passing tests, formatter, strict
  Clippy, AST lint, and OpenSpec strict validation passing. This strengthens
  source authority only and remains separate from actual leaf execution,
  Storybook media, KUC release, and KatanA host adoption.
  The local `Justfile` recipes were also corrected from their stale
  parameterized single `--seed-path` invocation to the same root-manifest,
  source-universe, and fixed KatanA checkout contract used by CI. The release
  gate now rejects either recipe if provenance omits the source-universe input
  or assembly bypasses the manifest. The `just --list` parse check and the
  source-universe SHA-256 equality check passed; `katana-parity-check` has 218
  passing tests with formatter, strict Clippy, AST lint, and OpenSpec strict.
  The release-blocker audit also fails as required: `v0.1.0` has no remote tag,
  GitHub Release, or crates.io publication; every KUC dependency is still a
  local path source; and KatanA tag-dependent evidence is unavailable. The
  historical audit additionally recorded duplicate KDV follow-up issues #21, #22, and #23; KDV adoption is downstream and no longer participates in the KLE release audit.
  KDV is a sibling repository, so this KLE worktree does not modify or close
  them without an issue-owned downstream task.
  2026-08-28: source-universe document に記された各 Rust path は tokenized
  ledger との exact comparison で manifest expansion に含まれることを要求し、
  `editor/**`、`tests/integration/editor/**`、`top_bar/tab_bar/**` は individual
  file root へ劣化させず、対応する directory root の存在を必須化した。固定
  KatanA checkout との監査で未解決の document reference はゼロである。
  documented path omission と documented directory-root omission の回帰を含め、
  `katana-parity-check` は 220 passing tests、formatter、strict Clippy、AST
  lint、OpenSpec strict validation が通過した。さらに source-universe の
  `{dispatch,dispatch_secondary}.rs` のような brace route を実在 path に展開し、
  片方の root omission を同じ ledger validation で reject する。拡張後の
  `katana-parity-check` は 221 passing tests、formatter、strict Clippy、AST
  lint、OpenSpec strict validation が通過した。brace の一方だけを manifest
  expansion に残しもう一方の実在 file を外す regression も ledger validation
  が reject し、拡張後の `katana-parity-check` は 222 passing tests となった。
  `assemble-input` の CLI allowlist が Justfile/CI の `--source-universe` を
  誤って reject していたため修正し、同 option が次の必須引数検証へ到達する
  regression を追加した。fixed KatanA checkout で actual Justfile recipe を
  実行すると `unknown source-closure option` ではなく、未生成 run の
  `root provenance is missing` で fail-closed になることを確認した。修正後の
  `katana-parity-check` は 223 passing tests である。
  manifest の全 file root が source-universe の direct/brace source route に
  必ず根拠付けられる reverse validation と、checked-in document/manifest を
  結合する regression を追加した。資料にない root は reject し、既存 fixture
  でも missing-file が undocumented-root より先に診断されることを維持した。
  checked-in directory roots についても complete-directory marker を満たす
  regression を追加し、双方向契約後の `katana-parity-check` は 226 passing
  tests である。
  これは source-root admission の強化に限られ、terminal leaf execution、
  three-profile media、KUC 公開、actual KatanA host effect は未達のままである。
  2026-09-04: `SourceRequirementsLedger` を release gate に接続し、Editor Parity
  Requirements section で machine-resolvable な KatanA UI source が
  source-universe の direct root 又は explicit directory root に必ず包摂されることを
  検査するようにした。初回監査で workspace search の `search.rs` /
  `search_tabs/**`、slideshow の `modal.rs` / `controls.rs`、source-address の
  `state/url_tab.rs`、HTML browser の `content_html_browser.rs`、view-mode card の
  `tangochou.rs` が root manifest から漏れていることを検出した。fixed revision
  `4f6a6287c650a38633c7baeb544a92e739c68567` で全 source の実在を確認し、
  source-universe/root manifest/sha256 を更新した。相対 `app_frame`、`top_bar`、
  `preview_pane`、integration-test path は KatanA UI crate 内の明示 namespace として
  正規化し、KUC/KLE source や曖昧な basename を KatanA evidence として採用しない。
  source-closure suite 133 passed、strict Clippy、formatter、OpenSpec strict、
  `git diff --check` が通過した。`just release-verify` は workspace 369 passed、AST、
  KUC contract 3 passed、Unicode glyph contract 13 passed、motion contract 1 passed の後、
  canonical source-closure artifact 未生成で RC parity が fail-closed した。この修正は
  coverage admission の是正であり、terminal leaf、three-profile Storybook artifact、
  KUC #40、Floem #1086、KatanA #336 host E2Eのいずれも未達である。

- [/] 13.1 `cargo fmt` / `cargo clippy --workspace -- -D warnings` / `cargo test --workspace` が、KUC binding migration と fallback 削除を含む current worktree で通る。2026-08-23にformat check、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked -- --test-threads=1`（296 passed, 14 suites, 131.94s）を通過した。追加で `cargo llvm-cov report --summary-only --fail-under-lines 64` は 74.17% lines で通過した。2026-08-28 の source-root admission 更新後にも、出力を保存した `cargo test --workspace --locked -- --test-threads=1` は 14 suites / 361 passed / 0 failed で完走した。workspace Clippy の唯一の warning は KLE lint ではなく `katana-language-editor-floem -> floem -> wgpu -> metal -> block v0.1.6` の future-incompatibility である。`release-blocker-audit` は毎回まず `cargo check --workspace --all-targets --locked` を実行して Cargo report を fresh にした上で、これを `future-incompatibility` blocker として fail-closed にし、互換な dependency update を完了するまで v0.1.0 公開を許可しない。これはcurrent local worktreeの品質gateであり、fixed-host E2E、three-profile emoji、source closure execution、release publicationを通過した意味ではない。
  - 2026-09-04: pinned Floem main は `wgpu 27.0.1 -> metal 0.32.0 -> block 0.1.6` を通常 dependency として保持し、`--no-default-features` でも回避できない。latest compatible update が存在しないことを確認し、[Floem #1086](https://github.com/lapce/floem/issues/1086) に upstream fix を起票した。KLE local patch、warning suppression、feature-only graph removal は不許可である。
- [/] 13.2 `kle-linter` の `prohibited-color-literal` / KUC ownership / Storybook fallback を含む全ルールで違反ゼロをcurrent sourceで再検証する。2026-08-23に `cargo test -p kle-linter --locked` はunit 47件とworkspace AST 2件の計49件を通過し、`just ast-lint` も同じworkspace検査を通過したが、これは過去sourceの証拠である。2026-10-23のv60は実101/postflight0、修復後のcurrent成功は未取得なので完了を解除する。compiled graph から外れた source を AST 対象外にする、`allow`/exclude を追加する、test expectation を弱める対応は禁止する。KUCの実raster/physical-input、fixed-host E2E、three-profile emojiの未証明も別途残る。
- [ ] 13.2a AST failure を責務移行と同じ batch で解消する。`platform_text_surface.rs` は分割して温存せず KUC root consumer へ置換する。`kuc_artifact_aggregate*.rs` は KUC opaque frame 到着後に消し、`direct_text_surface_actual_input_context_menu.rs` / `direct_text_surface_integration_tests.rs` は KUC root の leaf-scoped RawInput scenario に責務分割する。`tools/kle-storybook` の `window_renderer.rs` / `window_renderer_fallback.rs` / `window.rs` / `tests_motion.rs` と shape-count/minifb/fallback route は KUC composited frame encoder に置換する。`storybook_command_chrome_presentation.rs` の local palette/geometry は KUC presentation data へ移す。`leaf_inventory_*` は generated closure/leaf schema の cohesive module に再構成し、E0432/import、file/function length を lint 抑制なしで解消する。comment style と named constants は残った real module でのみ通常修正する。`diagnostics/visual.rs`、`localization.rs`、`clipboard_paste_control.rs` 等の残る責務違反も、同じ release gate で focused helper に分離する。
- [ ] 13.2b `docs/v0-1-0-current-implementation-migration-ledger.md` の current residue を owner ごとの atomic batch で移管する。KUC opaque root/catalog、KLE aggregate/local surface/search、Storybook compositor/fallback/palette、host bridge unsupported path、parity checker static/legacy adapter path を compatibility wrapper や source exclusion なしで置換する。各 row は replacement の strict test/AST 条件を通すまで physical deletion に進まず、旧経路を release evidence として受理しない。
- [x] 13.2c KUC `just ast-lint` を release gate として復旧する。2026-08-26 時点で `kal` が `i64` を超える literal の解析で panic していたため、同値の byte construction にして 469 件の実違反を可視化した。違反は magic-numbers 378、file-length 33、type-separation 21、pub-free-fn 13、comment-style 12、その他 12 であり、`docs/architecture/ui-separation/ast-lint-remediation-plan.md` に KUC generic ownership を壊さない分割設計を固定した。設定緩和、source root 除外、`allow`、fallback、KLE/KatanA 固有 API の KUC 流入は不受理とする。`source_address_strip` / `status_bar` / `diagnostics_list` / `tab_strip_retained` を types/raster/paint/interaction/adapter の cohesive module に順次分割した。2026-08-27 に KUC `just ast-lint`、`just check`（2,187 tests）、`just storybook-regression`（77 pages / 403 live interactions）、`just release-readiness-check` を通過した。これは generic KUC quality gate の完了であり、dirty KUC worktree の ownership/publication audit、released version の KLE pin、actual KatanA host effect は別の未完条件として残る。
- [/] 13.3 Storybook live harness と、KUC platform text-raster runtime を通る same-surface acceptance artifact が通る。2026-08-23に static root の120回反復をacceptance経路から除去し、`--live-acceptance-artifact` はKUC `FullTextCommandSurfaceMotionPlan` の完結した76-frame周期を必ず使うようにした。`target/acceptance/kle-storybook-live-acceptance/` にGIF/MP4/manifest/76 per-frame receiptを生成し、manifestで23種のPNG hashと76件のKUC provenanceを記録した。`cargo test -p kle-storybook --locked -- --test-threads=1` は28件通過。ただしこのartifactはKUC/KLE surface証跡に限定され、three-profile color emoji、platform font identity、fixed KatanA host E2Eの代替ではない。
  2026-08-28 に `storybook-motion-artifact-gate` を終了コード 0 で再実行し、92-frame の GIF/MP4/manifest と、KUC motion plan と idle-frame 非混入を照合する focused test（1 passed, 178.32s）を取得した。これは KLE/KUC Storybook の再現性証跡であり、KUC #22 の公開済み cross-platform color-glyph proof、three-profile source closure を満たしたことにはならない。KatanA #336 の real-host effect は KLE 公開後の downstream DoD である。
  同日の scenario manifest focused suite（20 passed）を再監査した結果、現行 motion catalog は document find、workspace search、14 authoring toolbar trigger、Replace blocker だけであり、KatanA 全 editor leaf を列挙していない。従って生成済み動画は partial local evidence に限定し、full Storybook / full parity の根拠から除外する。full Storybook は canonical source closure の全 leaf を input とし、各 leaf の KUC root frame、host transit、actual KatanA effect、artifactを同一 correlation で結べるまで未完了とする。
  誤解を招く pre-release の `--live-acceptance-artifact` CLI mode と
  `storybook-live-acceptance-artifact` recipe を削除した。残る
  `storybook-motion-artifact` は partial/non-release と明示し、削除した
  alias には回帰 test を追加した。重複した concurrent invocation を停止後、
  `kle-storybook` full suite は単独 process の完了を観測したが、実行基盤が
  terminal output/exit status を返さなかったため pass evidence には数えない。
  focused alias test、Storybook Clippy、AST lint は通過した。これは evidence
  naming の是正のみであり、full Storybook requirement を縮小しない。
- [ ] 13.4 release tag `v0.1.0` を切り GitHub Release を作成する（post-release 用 `just release-completion-audit` で tag / GitHub Release / crates.io 可視化を read-only 監査する。tag / Release / crates.io が未作成のため未完了。`just release-blocker-audit` は `remote-tag` / `github-release` / `crates.io-core` / `crates.io-egui` を同時に列挙し、現時点の失敗証跡は `docs/v0-1-0-release-readiness.md` に固定済み）。2026-09-04 に single registry crate `katana-ui-core@0.3.5` へ更新し、KLE は `egui` / `text-raster` feature を使用し、Storybook だけが `storybook-artifacts` を選択する。path/git KUC dependency は release path から除去済みである。KUC #34 の公開 API `write_opaque_variable_viewport` により、Katana editor の resize/IME/日本語/`⭐️`/search/Markdown 操作を一つの連続動画として提供する KLE Storybook を 46-frame full plan で検証した。KLE は split video、固定 viewport 入力改変、local raster/compositorで代替しない。`release-blocker-audit` は registry source、feature set、dependency resolution と future-incompatibility を fail-closed で監査する。
- [/] 13.4a R7 の KLE release gate は `docs/v0-1-0-release-integration-design.md` と `docs/v0-1-0-kle-release-evidence-design.md` に従う。`katana-parity-check --mode kle-release` は `downstream_required` と legacy `ExecutionRecord` 不在を要求し、canonical source-closure JSON 実バイト列 hash、profile matrix と profile ごとの fingerprint、leaf/stage/profile 全組、KUC opaque trace/media/AccessKit/one-shot receipt を結合する。候補の path/hash/symlink/coverage 偽装は拒否し、KUC #40 published producer が未提供の間は候補が整合していても必ず失敗する。`rc` は advisory precheck、`downstream-full`（互換 alias `full`）は公開後の legacy host evidence gate である。
- [ ] 13.5 [KatanA #336](https://github.com/HiroyukiFuruno/KatanA/issues/336) は KLE final `v0.1.0` 公開後、exact final registry dependency を採用して実 editor host E2E を行う downstream DoD とする。`downstream-full` は同じ leaf ごとの passing host evidence と legacy execution ID を要求するが、KLE final tag / GitHub Release / crates.io 公開の前提にはしない。KLE は公開済み version、migration note、source-derived requirement ledger と KLE release evidence を handoff artifact として提供する。
- [ ] 13.6 KDV 側に theme / i18n / typography / settings の preset がそろっていない場合は、KLE v0.1.0 公開後に KDV 側 Issue で整備する。KDV の採用状態、重複 Issue、preset 実装は KLE の tag / GitHub Release / crates.io 公開を待たせない。
