## ADDED Requirements

### Requirement: 独立したStorybook hostがKLE engineとKUC UIを接続しなければならない

2026-10-20のユーザー承認に基づき、独立した`publish=false` host MUST own
アプリ固有の文書状態、revision、選択、KLE engine/historyの保持とcommand接続を担う。
再利用する編集処理はKLE coreを呼び、全UI部品と文字描画はKUCを使う。
以前のStorybook文書状態禁止はlauncherに適用し、この独立hostの状態保管を禁止しない。
host/launcher MUST NOT implement widget、glyph fallback、座標/hit test又は
KLEのMarkdown/検索/置換/履歴アルゴリズムの複製を持つ。

#### Scenario: 実際の編集結果を次frameへ反映する

- **WHEN** ユーザーがKUCの入力、検索/置換又はMarkdown補助を操作する
- **THEN** hostはKLE coreの結果を一度だけ文書へ適用し、次revisionをKUCへ同期する
- **AND** 自動検査は本文、選択、検索結果、dirty、undo/redoの効果を照合する
- **AND** canned session、no-op callback、dispatch counterを動作の代用にしない

#### Scenario: authoring配置と検索の開閉を実操作で検証する

- **WHEN** 本文を選択して補助ツールバーを操作する
- **THEN** floatingはinline 4、heading 3、list/quote 3、code dropdown 1、image 1の12 triggerをKUC部品で提供する
- **AND** Link/Table/Horizontal ruleはKUC context menuから利用でき、code submenuの17種を実操作で検査する
- **AND** 常設primaryは履歴と検索を提供し、全authoring操作を重複表示しない
- **WHEN** 初期状態からSearchを開き、入力後に閉じて再度開く
- **THEN** query、option、replacementを保持し、非表示の間は検索controlを操作できない
- **AND** 幅960で実操作を検証し、広いwindowへ変更するだけで狭幅の失敗を免除しない

#### Scenario: context menuのcommandとlifecycleを分離する

- **WHEN** KUCが現在rootのcontext commandを選択する
- **THEN** hostはtoolbarと同じcore経路へ一度だけ渡し、未知のcommandを拒否する
- **AND** root順序Save/Format?/Edit/Ingest、Edit直下14操作、code submenu 17種を維持する
- **AND** 開閉、highlight、submenu、type-ahead、無効項目拒否で文書や履歴を変更しない
- **AND** KUC context targetをhostが座標又はgraphemeからbyte選択へ再計算しない
- **AND** 未接続の保存・formatter・画像取得を成功扱いせず、disabled状態を公開合格にしない

#### Scenario: 通常clipboardを実host I/Oへ接続する

- **WHEN** KUCが現在文書のCopy/Cut/Paste要求と論理byte選択を通知する
- **THEN** hostは境界と現在selectionを検証し、native hostだけで実OS clipboardを取得/書込みする
- **AND** Cut/Pasteの本文変更はKLE coreのtransactionを呼び、空Pasteは範囲を削除しない
- **AND** readonly/未接続/取得失敗/書込み失敗/staleでは本文と履歴をcommitしない
- **AND** Copy/Cut書込みはbatch検証後に遅延し、未知commandの後に外部書込みを残さない
- **AND** 保存とclipboard書込みの複合batchを原子的に処理できない場合は、外部書込み前に型付き拒否して未達として記録する
- **AND** synthetic入力やpending値のunitを実OS clipboard又は全機能互換の証拠にしない

#### Scenario: 実clipboardの自動受入を個人環境から安全に分離する

- **WHEN** 同一root/leaseの二回のCopyを実OS backendで検証する
- **THEN** 個人clipboardの全形式を保全できない試験は隔離GitHub-hosted macOSの必須native gateで実行する
- **AND** 資格不足は外部I/O前に失敗し、ignore/成功skip/環境偽装で通さない
- **AND** 各Copy前に別sentinelの実read-backを確認し、一回のCopyで選択文字列へ変わることを独立に検証する
- **AND** 通常all-features/coverageは当該一件だけを安全に分離し、他feature/target/test/既存coverage基準を維持する
- **AND** 元25 IDの通常base24とnative1のdisjoint union、新補完ID包含、exact一件pass/0ignoredを検証する
- **AND** 同SHA/run/attemptのnative実stepとreceiptの成功がCI/preflight/Releaseへ結合されるまで公開しない
- **AND** root入力回帰とhost-private notice guard-unitの合成を区別し、unitを実root/物理OS証拠へ読み替えない
- **AND** このmacOS componentを三OSの物理IME/emoji/clipboard/source leaf/media受入の代わりにしない

#### Scenario: KatanAの未保存状態を保存済みrevisionで踏襲する

- **WHEN** hostで編集後にUndo/Redoし、読み込み時又は保存時と同じ本文へ戻る
- **THEN** 固定KatanAのupdate_bufferどおりdirtyを維持し、本文比較だけでcleanへ戻さない
- **AND** 保存成功時だけ要求revisionを保存済みにし、その後の編集を誤ってcleanにしない
- **AND** 初期/本文同一no-op/空履歴操作はdirtyを進めず、cleanなSaveはfileを書かない
- **AND** 保存失敗時には本文/履歴/保存済みrevisionをcommitしない
- **AND** 固定Document実処理、host、KUC表示の各検証を分ける

### Requirement: KLE は KDV 型の live Storybook harness を提供しなければならない

`katana-language-editor` workspace は `tools/kle-storybook` を提供し、KLE editor を interactive に操作できる Storybook harness を持たなければならない（MUST）。Storybook は static mock や screenshot-only の展示ではなく、props / state / event / action / callback を実際に通す live harness として実装しなければならない（MUST）。

#### Scenario: interactive Storybook を起動する

- **WHEN** 開発者が `just storybook` を実行する
- **THEN** KLE Storybook の interactive window が起動する
- **THEN** この recipe は smoke test alias ではなく、実際の操作画面を起動する

#### Scenario: headless smoke で window 描画を検証する

- **WHEN** 開発者が `just storybook-window-smoke` を実行する
- **THEN** Storybook は headless/smoke mode で起動し、editor fixture が描画されたことを検証する
- **THEN** 出力 artifact が空でないことを機械的に確認する

#### Scenario: interaction roundtrip を検証する

- **WHEN** 開発者が `just storybook-interaction-check` を実行する
- **THEN** Storybook は editor の入力、選択、scroll、search、diagnostics、clipboard action を state/event/action/callback 経由で検証する
- **THEN** UI 文字列や style_class の parse で action を復元しない

#### Scenario: pending cursor restore を検証する

- **WHEN** 開発者が `just storybook-contract-check` を実行する
- **THEN** Storybook は authoring transform 後に必要な pending cursor restore が selection/cursor event として復元されることを検証する
- **THEN** byte offset と char-index を混同した復元は contract failure になる

#### Scenario: KatanA editor action callback を検証する

- **WHEN** 開発者が `just storybook-contract-check` を実行する
- **THEN** Storybook は save、format、image ingest、authoring command、diagnostic fix、view mode、split direction の action request が `EditorEvent::ActionRequested` として流れることを検証する
- **THEN** hostはMarkdown編集にKLE coreを呼び、file IOとpreview切替のアプリ固有実行はhostに残す
- **AND** UI部品はKUCだけに置き、KLE coreへKatanA固有依存を入れない

#### Scenario: diagnostic popup contract を検証する

- **WHEN** 開発者が `just storybook-contract-check` を実行する
- **THEN** Storybook は gutter line から diagnostic popup item が生成されることを検証する
- **THEN** fix、fix-all、docs の action request が `EditorEvent::ActionRequested` として流れることを検証する

#### Scenario: gutter line click contract を検証する

- **WHEN** 開発者が `just storybook-contract-check` を実行する
- **THEN** Storybook は active / diagnostic gutter line state を検証する
- **THEN** gutter line click が `ActivateGutterLine` action callback として流れることを検証する

### Requirement: Storybook は KUC の汎用 UI contract を bypass してはならない

KLE Storybook は、KUC が提供する text area / text span / theme / font / action / hit target / coordinate contract を利用しなければならない（MUST）。KLE Storybook 側で manual hit-test reconstruction、文字列 parse による action synthesis、KUC contract の bypass を実装してはならない（MUST NOT）。

#### Scenario: manual action synthesis を AST lint で禁止する

- **WHEN** Storybook 実装に manual hit-test や style string parse による action synthesis が混入する
- **THEN** `kle-linter` の Storybook contract rule が違反として報告する
- **THEN** `just storybook-contract-check` または `just ast-lint` が fail する

#### Scenario: KUC hit target を使って click を処理する

- **WHEN** Storybook window で editor gutter、selection、toolbar、diagnostic marker などの interactive target を click する
- **THEN** click は KUC/KLE の typed action contract を通って処理される
- **THEN** Storybook 固有の座標補正や action 再構築に依存しない

### Requirement: Storybook acceptance artifact を release readiness に含めなければならない

KLE は release readiness で Storybook の live acceptance artifact を生成し、interactive harness が release 時点で動作する証跡を残さなければならない（MUST）。

#### Scenario: release readiness で Storybook artifact を生成する

- **WHEN** release readiness gate を実行する
- **THEN** Storybook smoke / interaction / emoji / contract check が通る
- **THEN** live acceptance artifact が `target/acceptance` 配下へ生成される

### Requirement: MUST Storybook はフルエディターの実コンポーネントを同一 root で提供しなければならない

MUST NOT: KLE Storybook は部分的な text fixture、静的 gallery、又は操作を省いた MVP を
editor として提供してはならない（MUST NOT）。各 scene は KUC の retained full-editor
root を KLE の one-shot binding を通じて実行し、source-derived parity leaf を一つずつ
実入力で再生する live harness でなければならない（MUST）。公開前の独立hostは、
承認済みの文書状態・外部I/O・KLE engine接続を実行し、callback件数だけで効果を
代用してはならない（MUST NOT）。KatanA固有の採用・実ホストE2Eは公開後の
KatanA #336として独立して検証し、KLE公開前の循環依存にしてはならない（MUST NOT）。

#### Scenario: full editor controls を操作する

- **WHEN** interactive 又は headless Storybook が full-editor scenario を実行する
- **THEN** 行番号・diagnostic gutter・検索・replace-current/replace-all・floating Markdown toolbar・context menu・17 code kinds・tab/group・breadcrumb/source address・Problems/status・preview/split の current root が同時に存在する
- **THEN** 各操作は Pointer、keyboard、又は AccessKit の物理入力から current KUC root record と AccessKit snapshot を更新する
- **THEN** 独立hostは承認済みの文書・選択・検索状態とKLE engineを保持し、KUCへ宣言的projectionを渡す
- **AND** launcher/adapterは編集状態又は描画childを再構成せず、汎用UI、座標、hit test、文字描画はKUCだけが所有する

#### Scenario: 同一入力の再layoutで最終passと操作効果を照合する

- **WHEN** 実egui Contextが同じ入力frameを複数passで再layoutする
- **THEN** 各passは同じretained KUC rootを最新host由来の一意なleaseで描画し、実receiptを保持する
- **AND** locatorの利用は最終passに対応し、一回限りのcallbackを破棄passごとに再実行しない
- **AND** 本文・選択・revision・履歴への入力効果は一度だけ適用され、次のidle frameでも重複しない
- **AND** 最初のpassのreceiptや媒体を最終passの証拠として流用しない

#### Scenario: source-derived leaf を省略しない

- **WHEN** acceptance manifest を生成する
- **THEN** `docs/v0-1-0-editor-requirements.md` の source-derived leaf と user-mandated replace leaf の各々に、一意の `step_id`、入力 origin、KUC record、AccessKit evidence、visible assertion、class-appropriate host-effect evidence がある
- **THEN** aggregate count、source marker、fixture 状態、pending action、又は Storybook-only callback は leaf の合格証拠にならない

#### Scenario: 外部UI入口の採取を全leaf解析の完了としない

- **WHEN** 固定KatanAが依存するeguiの入口定義と呼出しを採取したが、推移的な意味解析とreplacement leaf結合が未完了である
- **THEN** canonicalとdiagnosticの双方で未完了状態と理由を保持する
- **THEN** RC、KLE公開前、KatanA採用後のvalidatorは外部依存の欠落・未完了・未解決・replacement leaf不在を拒否する
- **THEN** 認証済みRust sourceのSHAは入口定義の有無で省略せず、全source採取を全symbol解析の証明としない

### Requirement: MUST Storybook の媒体成果物は KUC の実コンポジットから生成・照合されなければならない

MUST: Storybook は各 acceptance stage の KUC full-root final composite を唯一の画像出所として、
numbered PNG、contact sheet、GIF、MP4、manifest、SHA-256 を生成しなければならない
（MUST）。`egui::FullOutput.shapes`、shape count、minifb、手書き raster、fallback font、
fixture renderer、又は独自座標・glyph 再構成を媒体の出所としてはならない（MUST NOT）。

#### Scenario: 動画と連番フレームを機械照合する

- **WHEN** motion artifact gate を実行する
- **THEN** PNG header、dimension、non-empty、duplicate、sequence order、freshness、KUC compositor provenance を検証する
- **THEN** MP4 を decode した各フレーム hash は対応する PNG sequence と照合され、欠落・余剰・不一致は gate failure になる
- **THEN** exact `⭐️` VS16、Japanese、ZWJ、IME/caret の visual evidence は KUC PlatformFontCatalog の resolved-face fingerprint を含み、`☆`、mono fallback、code-point assertion は不合格になる

#### Scenario: fallback renderer を拒否する

- **WHEN** Storybook 又は release artifact の compiled dependency graph に fallback renderer、manual hit-test、shape-count acceptance、文字列/座標からの action synthesis が存在する
- **THEN** `kle-linter` の AST rule と runtime provenance gate が fail する
- **THEN** fallback path が未実行であっても release evidence としては不合格になる
