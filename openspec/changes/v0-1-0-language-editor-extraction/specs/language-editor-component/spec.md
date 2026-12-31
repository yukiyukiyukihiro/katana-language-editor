## ADDED Requirements

### Requirement: 再利用する編集ロジックをUI非依存のKLE coreへ所有させなければならない

2026-10-20のユーザー承認に基づき、KLE neutral core MUST own Markdown変換、
文書検索、単体/全件置換transaction、undo/redoの再利用可能な処理を提供する。
以前の「Markdownのドメイン知識を持たない」「固定hostのみが検索/履歴を実装する」
という制限は本coreには適用せず、opaque relayであるadapterに適用する。
core MUST NOT depend on KUC/egui又はwidget、font、glyph layout、IME composition、
caret座標、hit test、AccessKit生成、OS/file IOを実装する。

#### Scenario: clipboardと外部I/Oの境界違反を拒否する

- **WHEN** neutral coreがclipboard/native-dialog backend又はstdのfilesystem/process/network経路を導入する
- **THEN** 依存manifestとsemantic sourceの構造検査は、aliasやtarget/dev/build依存でも違反を拒否する
- **AND** 独立hostのarboard利用、純粋メモリIO、書式化、論理文書範囲を誤拒否しない
- **AND** renderer/IME境界の既存検査を削除又は緩和しない

#### Scenario: 仮想workspaceの正規crate外sourceを拒否する

- **WHEN** 仮想workspaceのroot `src/`へ正規crate外のRust sourceが混入する
- **THEN** 通常のAST gateはnested/ignored sourceも含めて配置違反を拒否する
- **AND** 正規crate内のsourceは当該配置違反にせず、既存の意味論・I/O・UI境界検査を維持する

#### Scenario: 検証済みの編集を一度だけ適用する

- **WHEN** hostが本文、方向付き論理byte選択、revision、read-onlyを渡して編集を要求する
- **THEN** coreはUTF-8境界と範囲を検証し、変更前後の本文と選択を持つtransactionを返す
- **AND** 適用先の本文/選択/revisionが異なる場合とread-onlyの場合は変更せず型付きerrorを返す
- **AND** KUCが通知していない入力後caretをbyte数から補完しない

#### Scenario: 選択だけのsnapshot更新は本文を共有する

- **WHEN** hostがDocumentSnapshotのwith_selectionで方向付きbyte選択だけを切り替える
- **THEN** 本文のArcを共有し、本文/revision/read-onlyは変更しない
- **AND** 範囲外またはUTF-8途中は元snapshotを変更せず型付きで拒否する
- **AND** readonly文書の選択観測を本文編集として拒否したり、文書revisionを増やしたりしない

#### Scenario: undo/redoと外部更新の整合性を保持する

- **WHEN** transactionを適用したhostがundo又はredoする
- **THEN** 本文と方向付き選択を原子的に復元し、revisionを単調増加させる
- **AND** 外部更新との不一致は履歴を消費せず拒否し、分岐編集後に旧redoを再適用しない
- **AND** no-op、revision overflow、不正Unicode境界も検査する
- **AND** 本文が同じで論理選択だけ変わるtransactionはrevision/transaction履歴を変更せず、frameの時間履歴とは区別する

#### Scenario: 固定KatanAの時間ベース履歴をUI非依存で提供する

- **WHEN** hostが入力前後とidle frameに同じ又は単調増加する秒時刻とstateを渡す
- **THEN** coreはUI型・OS時計に依存せず、固定eguiの100 point/安定1秒/変化中30秒と同じcheckpoint遷移を行う
- **AND** 選択を含むstateの同値性、外部before checkpoint、重複抑止、空Undo/Redo、分岐後Redoと保持上限を固定実装との時間列比較で検証する
- **AND** 非有限・負・逆行時刻はpoint/flux/redo/前回時刻を変更せず型付きerrorで拒否する
- **AND** 本文revision/dirtyはpayloadの同値判定と分離し、selection-onlyの復元を本文変更と扱わない
- **AND** engine単体追加やsource-only fixtureをhost接続・実入力・完全互換の合格にしない

#### Scenario: hostが明示的にsnippetを挿入する

- **WHEN** hostが検証済みsnapshotと取得済みsnippetを渡して選択範囲への挿入を要求する
- **THEN** coreは正規化した論理byte範囲を置換するtransactionを返し、結果selectionを挿入末尾へ畳む
- **AND** 日本語とVS16付きemoji、逆向き選択、空snippet、read-only、no-op、staleとundo/redoを検査する
- **AND** この明示的操作をKUC入力の未通知caretの補完に使用せず、file/clipboard IOやUIをcoreへ追加しない

#### Scenario: 解決済み画像参照のMarkdown構文をcoreで構築する

- **WHEN** hostが解決済みの画像参照文字列をMarkdownへの挿入に渡す
- **THEN** coreの`MarkdownEditor::insert_image`は固定sourceどおりの`![](reference)`を構築し、既存の明示snippet transactionで論理選択範囲を置換する
- **AND** OS path、画像bytes、UUID生成、file/clipboard IO、UIをcoreへ追加せず、参照文字列のencode/sanitizeを暗黙に追加しない
- **AND** ASCII/Unicode/VS16、正向き/逆向き/空選択、read-only/stale/overflowとUndo/Redoを検証する
- **AND** この純粋挿入の成功を画像取得・保存・KUC picker接続の完了としない

#### Scenario: 検索とMarkdown互換性を結果で検証する

- **WHEN** hostがKLE engineを呼び、検索option、巡回、単体/全件置換又はMarkdown補助を実行する
- **THEN** 最終本文、選択、履歴と拒否条件を自動検証する
- **AND** Markdown全操作と17 code kindは固定KatanA実処理との比較を行う
- **AND** 構築成功、dispatch件数又は一部操作の成功を全機能互換と扱わない

#### Scenario: 新しい編集DTOの外部構築互換性を保つ

- **WHEN** consumerが方向付き選択又は検索optionを構築する
- **THEN** `ByteSelection::new`と`SearchOptions::new`/`Default`/option builderを提供する
- **AND** 公開入力DTOと検索結果matchはnon-exhaustiveとし、外部struct literal依存を許さない
- **AND** 戻り値専用のmatchはconsumerに構築を要求せず、入力範囲検証をconstructor禁止の代用にしない
- **AND** 将来拡張する編集/検索errorもnon-exhaustiveとし、closedなMarkdown操作setは変更しない
- **AND** constructorの成功と外部literalのcompile拒否を両方検査する

### Requirement: opaque provider契約の定義元をneutral crateに一本化しなければならない

KLE MUST define `HostProjectionProvider` と `HostProjectionProviderError` をneutral
crateだけに置く。providerは関連型`Lease`/`Error`とretain/synchronize操作を持ち、
vendor型、payload表現、Clone/Debug/Serialize要件をneutral traitへ追加してはならない。
egui adapterは同一定義を再exportし、実KUC leaseとの型等価制約をMUST enforceする。
旧neutral DTO/controlの残存は別の未完了移行であり、一本化だけで全境界完了としない。

#### Scenario: adapterがprovider契約を再定義する

- **WHEN** 正規neutral module外のproduction Rustに同名trait又は型の定義を追加する
- **THEN** 通常のASTゲートはprivate/nested/raw identifierでも拒否する
- **AND** 同一定義のre-exportとコメント・文字列内の名前は拒否しない
- **AND** この構文検査を別名の意味的複製や機能互換性の証明として扱わない

#### Scenario: UI依存を持たないconsumerがprovider契約を実装する

- **WHEN** consumerがneutral crateだけに依存し、自身のopaque lease/error型を指定する
- **THEN** KUC/eguiを参照せずコンパイルでき、Clone/Debug等の不要なtrait実装を要求されない
- **THEN** このcompile-only確認をKatanA実入力や全機能互換の証拠にしない

#### Scenario: egui editorへ異なるlease型を渡す

- **WHEN** consumerがKUCのconcrete leaseと異なる関連型を指定したproviderを渡す
- **THEN** public editor/bindingの構築はコンパイルエラーになる
- **THEN** AnyやStringへの変換、同名の別trait、fallback実装で受け入れない

#### Scenario: 実KUC leaseを消費してframeを表示する

- **WHEN** public editorがproviderからretain又はsynchronize leaseを取得する
- **THEN** leaseを所有権移動し、同じleaseの再利用は型システムで拒否する
- **THEN** 既存のtyped stale/errorと一度だけのevent forwardingを保持し、実KUC回帰で検証する

### Requirement: adapterは投影同期後・入力転送前の観測境界を提供しなければならない

egui adapterは公開された入力前の状態を観測する入口を MUST 提供する。 一回使用leaseを
KUC rootへ同期した後、そのrootの公開before observationをfallible observerへ渡す。
成功時だけ同じrootでshow/forwardを実行し、
KUC closed frameと元receiptを返す。adapterが時計、timeline、本文効果、UI stateの解釈を
実装してはならない。既存のobserverなし経路も同じ同期driverを使い、不要なbefore snapshotを
生成してはならない。この入口だけで通常hostの時間履歴を完成扱いしてはならない。

#### Scenario: 同期された文書を入力前に観測する

- **WHEN** 実host文書が前回の投影後に変更され、callerが次の入力前観測を要求する
- **THEN** 新しいleaseの同期後に得たKUCの不透明なbefore observationをそのまま渡す
- **AND** 観測後にだけ入力を一回転送し、本文効果とclosed frameのafter phaseを検査する
- **AND** staleな前回投影のsnapshotを現在本文と組み合わせてはならない

#### Scenario: 観測またはprovider同期に失敗する

- **WHEN** observerが拒否する、またはproviderが実borrow conflictでleaseを発行できない
- **THEN** observer errorと既存frame/provider errorを型付きで区別する
- **AND** show/forwardを続けず、本文・選択・文書revision・dirty・Undo/Redo状態を変えない
- **AND** 発行/同期済みleaseの消費や投影revisionをrollbackしたとは報告しない

### Requirement: LanguageEditor trait と SyntaxHighlighter 注入で言語非依存エディタを提供しなければならない

システムは、`LanguageEditor` trait（neutral interface）、`SyntaxHighlighter` trait（言語非依存ハイライト契約）、`EditorConfig`（`syntax_highlighter` を含む）、`HighlightedText` DTO を `katana-language-editor` neutral crate として提供し、ホストが `MarkdownSyntaxHighlighter` 等を実装して注入できるようにしなければならない（MUST）。

#### Scenario: KatanA が Markdown highlighter を注入する

- **WHEN** KatanA が `MarkdownSyntaxHighlighter` を実装し `EditorConfig::syntax_highlighter` に渡す
- **THEN** `katana-language-editor` は注入された highlighter を使ってシンタックスハイライトを適用する
- **THEN** `katana-language-editor` 自体は Markdown のドメイン知識を持たない

#### Scenario: katana-language-editor は egui に依存しない

- **WHEN** `cargo tree -p katana-language-editor` を実行する
- **THEN** `egui` は含まれない

### Requirement: katana-language-editor-egui が KUC-backed full editor implementation を提供しなければならない

システムは、retained KUC `TextSurface` / `CommandChrome` / `ContextMenu` root を使う editor widget と、行番号・syntax span・Japanese IME・exact `⭐️` VS16 color glyph・diagnostics・search/replace・AccessKit を `katana-language-editor-egui` impl crate として提供しなければならない（MUST）。KatanA は host presentation と typed host action を注入して widget を利用できる。KLE 独自の `egui::TextEdit` renderer、font workaround、又は fallback pixel path を持ってはならない（MUST NOT）。

#### Scenario: editor を egui 上に表示する

- **WHEN** ホストが `EguiLanguageEditor::show(ui)` を呼ぶ
- **THEN** KUC retained root surface が一度だけ描画される
- **THEN** 行番号・シンタックス span・IME/emoji・command chrome・context menu・AccessKit が同じ KUC frame record と composited artifact に現れる

#### Scenario: KUC platform text contract

- **WHEN** ユーザーが日本語入力 / カラー絵文字を使う
- **THEN** KUC platform text raster と IME contract が exact code-point sequence、selection/caret、color-glyph pixel、AccessKit を同じ frame で返す
- **THEN** `⭐️` を `☆` 又は monochrome substitute に置換してはならない

### Requirement: KLE configにgeneric UI設定の二重所有を残してはならない

KLE MUST NOT `EditorConfig` / `EditorConfigInput` に `typography` / `spacing` /
`settings` / `theme` / `strings` / `locale` を保持する。private fieldやOption、別名storeへの退避でも同じである。
theme/string/locale/font/spacingのgeneric実行責務はKUC root、semantic descriptorは
hostに置く。旧configの残存fieldや公開設定型も移行対象であり、fieldの除去だけで
config全体の責務解消と見なしてはならない。未接続の旧Storybook factoryも再利用しない。

#### Scenario: 旧設定fieldをconfigに再追加する

- **WHEN** neutral crateの対象config structへ禁止6fieldのいずれかを追加する
- **THEN** AST lintが実fieldの再導入を拒否する
- **THEN** raw identifierやprivate可視性でも拒否し、無関係なstructや文字列は誤検出しない

#### Scenario: 旧style DTOの再導入を拒否する

- **WHEN** consumerがneutral root又はtypes moduleからTypography又はSpacingをimportする
- **THEN** 各型・各パスの独立したcompile-fail検査で拒否する
- **AND** neutral内の同名struct/enum/type aliasの再導入はASTゲートで拒否する
- **AND** フォント・余白・計測・hit testの機能要件はKUC/hostで引き続き検証対象とする

#### Scenario: hostのpresentationを実KUC rootで扱う

- **WHEN** hostが既存KUC公開契約へrevisioned projectionを渡す
- **THEN** KLEはopaque relayだけを行い、KDV固有presetやKLE defaultで補完しない
- **THEN** 必要なdescriptor不足や未検証leafを構築成功だけで合格にしない

### Requirement: Floem 実装は git dependency 固定で取り込まなければならない

`katana-language-editor-floem` crate は `floem` を **git dependency**（`{ git = "https://github.com/lapce/floem", rev = "<pinned-sha>" }`）として取り込まなければならない（MUST）。crates.io 公開版（`floem = "0.2.0"` 等）は main 進行と乖離しており、theme / editor view / styling API を満たさないため使用してはならない（MUST NOT）。

#### Scenario: workspace に Floem skeleton crate が存在する

- **WHEN** `cargo metadata` を実行する
- **THEN** `katana-language-editor-floem` が workspace member として登録されている
- **THEN** v0.1.0 段階では skeleton（コンパイル可能）であり、本実装は v0.2.x で完成する

#### Scenario: Floem が crates.io 由来にならない

- **WHEN** `cargo tree -p katana-language-editor-floem` を実行する
- **THEN** `floem` の source は `git+https://github.com/lapce/floem` を指す
- **THEN** `crates.io-index` 由来の `floem` は依存ツリーに現れない

### Requirement: 初版の配布経路と非公開 Floem の将来互換性を分けて検証する

v0.1.0 の公開対象は `katana-language-editor` と `katana-language-editor-egui` のみとする（MUST）。
Floem は非推奨かつ `publish = false` とし、workspace の検査から外してはならない（MUST NOT）。

#### Scenario: 非公開 Floem にのみ既知の警告がある

- **WHEN** macOS で固定 Floem だけが crates.io の `block 0.1.6` に到達し、全体検査で同版の `static of uninhabited type` だけを報告する
- **THEN** 警告原文を残し Floem #1086 の未解消事項として扱い、Floem を合格・公開扱いにしない
- **THEN** 公開2クレート・KUC・検証ツールを含む他の全メンバーの将来互換警告はゼロでなければならない

#### Scenario: 依存境界や検査結果が未確定

- **WHEN** 公開範囲が変わる、他の経路に当該依存が混入する、未知の警告がある、または今回の検査結果を特定できない
- **THEN** 公開を拒否する。過去の報告、機能の無効化、他のOSの成功で代替しない

### Requirement: Neutral interface は host 制御 API を公開しなければならない

`katana-language-editor` neutral crate は、host が editor を外部制御するための trait 群を公開しなければならない（MUST）。最低限以下を含む：`EditorScrollControl`、`EditorWriteAccess`、`EditorViewControl`（read-only / focus）、`EditorHistoryControl`、`EditorSelectionControl`、`EditorSearchControl`、`EditorClipboardControl`、`EditorDiagnosticsSink`、`EditorDecorationsSink`、`EditorAccessibility`。

#### Scenario: host が外部から editor をスクロール・書き込みできる

- **WHEN** host が `EditorScrollControl::scroll_to_line(42)` と `EditorWriteAccess::insert_at(pos, "...")` を呼ぶ
- **THEN** editor は対応する位置までスクロールし、指定位置にテキストを挿入する
- **THEN** これらの API は public で、UI フレームワーク非依存の DTO のみを引数に取る

#### Scenario: v0.1.0 target API has no Unsupported escape

- **WHEN** host が v0.1.0 target API を呼ぶ
- **THEN** KUC/KLE/host の実装済み typed path が実行される
- **THEN** `EditorError::Unsupported`、future Floem、又は host fallback を成功結果として使用してはならない

### Requirement: Neutral interface に UI フレームワーク型を漏らしてはならない

`katana-language-editor` neutral crate の public API は、`egui` / `floem` / `cosmic-text` / `vello` などの実装型を引数・戻り値・関連型に含めてはならない（MUST NOT）。

#### Scenario: cargo tree で実装依存が漏れていない

- **WHEN** `cargo tree -p katana-language-editor` を実行する
- **THEN** `egui` / `floem` / `cosmic-text` / `vello` / `wgpu` が現れない

### Requirement: Workspace本文検索は固定参照の行単位契約を維持しなければならない

neutral coreはUI/FS非依存のWorkspaceContentQueryを提供しなければならない（MUST）。
文書内Markdown検索へ混同せず、固定参照のraw行・noise除外・非group化word境界を保つ。
詳細設計は`docs/v0-1-0-workspace-content-search-design.md`を正とする。

#### Scenario: 独立hostは候補一覧からdisk本文を検索する

- **WHEN** アプリが既存workspace tree由来のfile候補、query、options、global limitを渡す
- **THEN** 非公開hostはmd/markdown候補をASCII大小文字非区別で選び、重複を保ったpath順で実disk本文を読む
- **AND** 本文検索はneutral coreを使い、limit到達後のfileは読まない
- **AND** 読取不能はskipと実errorをreportし、不正regexは読取前の型付きerrorにする
- **AND** directory走査、未保存bufferへの差替え、保存、UI、文書jumpを実行せず、この単位をworkspace UI完成としない

#### Scenario: 固定参照と同じ行内検索結果を返す

- **WHEN** hostがcompile済みqueryへUTF-8本文と残り件数上限を渡す
- **THEN** 行順・行内順で0始まり行番号、UTF-8 byte範囲、元行snippetを返す
- **THEN** 行を越えるmatchを作らず、空queryまたは上限0は空結果となる
- **THEN** 日本語・VS16を改変せず、既存文書検索と置換の意味を変えない

#### Scenario: 不正regexと空検索を区別する

- **WHEN** 不正regexをcompileする
- **THEN** SearchError::Regexを返し、coreで成功した空結果へ隠蔽しない
- **THEN** 非空zero-width regexは空queryと区別して行内matchを返す

#### Scenario: Core単位の成功をworkspace全体の完成と誤認しない

- **WHEN** coreの検索回帰が成功する
- **THEN** FS/path/候補tree/履歴/結果ジャンプとKUC UIの未実装を完了扱いしない
- **THEN** 固定oracleの実tempFS比較と既存品質gateも回収するまで当該単位を完了にしない

### Requirement: Query履歴はUI非依存のraw文字列操作として再利用できなければならない

neutral core MUST provide QueryHistoryの履歴操作。instance/dataの保管とworkspace関連は
独立host、UI選択/keyboard/focus/表示はKUCが所有しなければならない（MUST）。
詳細は`docs/v0-1-0-query-history-design.md`を正とする。

#### Scenario: 固定SearchHistoryのraw query順序とcapacityを保つ

- **WHEN** remember/remove/clearが呼ばれる
- **THEN** trim-empty無変更、raw完全一致dedupe、先頭追加、呼出毎capacityでtruncateを行う
- **AND** case/Unicode/VS16/前後空白を同一視せず、空query時はmax0でも既存履歴を消さない
- **AND** read-onlyなtermsを公開し、外部からstoreのmutable参照やUI indexを取得できない

#### Scenario: 履歴algorithmの検査とUI完成を区別する

- **WHEN** core回帰と実固定SearchHistoryの各step比較が成功する
- **THEN** hostの記録タイミング/永続化/上限10やKUCのhistory UI入力を完成扱いしない

### Requirement: Filename検索は本文検索と異なる固定filter契約を保持しなければならない

neutral core MUST provide UI/FS非依存のFilenameQueryと型付きvalidation情報。
詳細は`docs/v0-1-0-filename-search-design.md`を正とし、UI/host効果と区別する。

#### Scenario: Queryとinclude/excludeを固定順で適用する

- **WHEN** file nameとrelative pathをFilenameQueryへ渡す
- **THEN** queryはname又はrelativeに一致、include/excludeはrelativeだけに適用する
- **AND** include/excludeは単純comma分割のcase-sensitive regexで、空segmentを無視し部分不正でも有効segmentを保持する
- **AND** 不正queryはtyped errorを公開しつつ固定参照のquery predicate無効化を維持する
- **AND** glob/CSV化、whole-wordのgroup化、文書検索scopeへの変更を行わない

#### Scenario: Matcherとhostの結果運用を混同しない

- **WHEN** unfiltered query又は明示treeのfilename候補を処理する
- **THEN** coreはunfiltered matchを返すが、modalのempty-input clearはhostの別契約とする
- **AND** tree順/重複/全拡張子を保持し、本文検索のsort/50件上限をfilenameへ流用しない
- **AND** hostのcache/noworkspace/存在検査/結果選択とKUC表示は別途実装・検証する
