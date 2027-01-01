# Filename Search

## 固定参照と対象

KatanA4f6a6287c650a38633c7baeb544a92e739c68567の次をread-onlyで確認した。

- `crates/katana-ui/src/views/modals/search_tabs/filename_tab.rs:FilenameTabOps::show_filename_tab`
- `crates/katana-ui/src/views/modals/search_tabs/utils.rs:SearchUtilsOps::build_regexes`
- `crates/katana-ui/src/shell_logic/logic.rs:ShellLogicOps::collect_matches`
- `crates/katana-ui/src/shell_logic/mod.rs:ShellLogicOps`

UI-free KLE coreには文字列のquery/filter compileとmatchだけを置く。
hostは既存tree、Path/file-name/relative-pathの抽出、結果順、params cache、file選択とexistsを所有する。
KUCはquery/options/include/exclude入力、検証状態の表示、結果list、focus/keyboard/AXを所有する。
adapter/launcherにquery/regex/path/result storeを置かない。KUC #99のUI接続とは独立した単位とする。

## 本文検索と共通化しない挙動

- include/excludeはglobやCSVではなく、カンマで分割した正規表現である。
  各segmentをtrimし、空segmentを無視する。escaped commaやcharacter class内のcommaも
  分割される。妥当なsegmentを保持し、不正segmentが一つでもあればvalid=falseになる。
- include/excludeのregexは常にcase-sensitiveで、queryのmatch-case設定を継承しない。
- queryはliteralならescape、regexなら原文。word指定は非group化の前後word-boundary。
  match-caseの反転をRegexBuilderのcase-insensitiveへ渡す。
- queryはfile name又はrelative pathのどちらかに一致すればよい。名前だけ・相対pathだけに
  対象を狭めない。queryが空ならquery filterなし。
- 固定collect_matchesは不正query regexをNoneにしてquery filterを適用しない。
  include/excludeはその場合も適用する。これを空結果へ置き換えない。
  新coreはtypedなquery errorを保持・公開し、この互換挙動を隠れた成功へしない。
- includeはcompiled regexが空なら無制限、そうでなければいずれかの一致が必要。
  excludeは一致が一つでもあれば拒否する。部分的に不正なlistでも妥当なregexは有効。
- 対象はtreeのFile entryで、拡張子制限はない。Directory自身は候補にせずchildrenを辿る。
  元tree順・重複を保持し、sortや本文検索のglobal50件上限を追加しない。

これらは固定実装の互換契約であり、一般的に推奨する新検索仕様という意味ではない。
別のinvalid-query policyへ変える場合は、互換からの変更として別途判断する。

## Core API

公開先は`search::filename`。

- FilenameOptionsはnon_exhaustiveな3bool DTO、new/Default（全false）と既存と同じwith builder。
- FilenameQuery::compile(query, include, exclude, options)はSelfを返す。
  RegexErrorは消去せず、query_errorとinclude_issues/exclude_issuesから取得する。
- is_match(name, relative_path)はbool。FS/path解決/tree走査、UIや結果保持を実装しない。
- with_query(self, query, options)はcompiled filter/issueを保った新query planを返す。
  複数queryでfilterを再利用する中立操作であり、frameや入力世代の状態はcoreへ置かない。
- has_include_patterns/has_exclude_patternsはcompiled listの有無を返す。
  hostはraw queryとこの値から固定modalのempty-input branchを判断できる。
- FilenamePatternIssueはprivateなsegment index、trim済みpattern、regex::Errorを持ち、
  read-only getterを公開する。indexは空segmentも含む元split位置であり、UI geometryではない。

query regexとlistはcompile時に一度構築する。不正queryもtyped errorを持つ有効な
compatibility planとして返す。未知のI/O/program errorをfallbackへ写すAPIにはしない。
public structの内部Vec/Regexをmutable公開せず、新しい外部依存も加えない。

workspace-contentと同じraw query buildだけはprivate helperへ抽出してよい。
空query→Ok(None)、literal escape、非group化word境界、case設定、RegexErrorを保ち、
既存WorkspaceContentQueryの空query/noise flag/全回帰を変更しない。
文書内SearchEngineのgroup付きword境界とは共通化しない。

## Host側で残る互換契約

fixed modalはraw queryが空、compiled include/excludeが両方空の場合に結果をclearする。
core matcher自体のunfiltered inputはcollect_matches同様に全候補matchであり、UIのclearと別である。
paramsはquery/options/include/exclude/root。変更なしでは再検索せず、tree/file変更だけでは
cacheを無効化しない。workspaceなし・nonempty inputでは既存resultsをclearしない分岐もある。
これらをこのcore単位の実装へ紛れ込ませず、host接続時に明示して検証する。
非UTF-8のfile name/relative pathは固定hostのto_string_lossy、path separatorはnative表示であり、
coreは渡された文字列を再正規化しない。入力文字列から実pathを再構築しない。

### 独立hostの実装単位

`tools/kle-storybook-host/src/filename_search.rs`と子moduleに、KUC UIとは独立した
`FilenameSearchState`を置く。既存KatanA crateへ依存せず、host-owned
`FilenameEntry::{File(PathBuf), Directory(Vec<FilenameEntry>)}`と
`FilenameWorkspace { root: PathBuf, tree: Vec<FilenameEntry> }`を受け取る。
Directoryのpath自体はcollectorが参照しないため保持しない。FSを再走査してtreeを作らない。

固定modalはquery UI後・filter UI前にinclude/excludeをcompileし、filter UI後の
raw文字列をcache keyにする。この入力世代差も完全互換の対象とし、暗黙に修正しない。
hostの`FilenameFilterSnapshot::compile(include_before, exclude_before)`は変更前filterを
空queryでcoreにcompileし、typed issueとcompiled patternの状態を保持する。
`update`はこのsnapshotを消費し、変更後query/options/include/excludeとworkspaceを受け取る。
snapshot内のplanにwith_queryで変更後query/optionsを適用するが、filterを再parseしない。
cache keyは変更後raw文字列、全3flag、workspace rootだけである。
結果Vecとcache keyはprivateにし、results()はread-only sliceを返す。
coreのFilenameQueryを保持し、query_errorと各filter issueをread-onlyに公開する。
同じparamsでは結果/treeを変更しないが、filter検証状態は当該snapshotへ更新する。
変更時にkeyを更新し、次を明示的に返す。

| Outcome | 効果 |
| --- | --- |
| Unchanged | key一致。treeのみの変更では旧結果を保持する |
| Cleared | raw query空かつcompiled include/exclude空。workspace有無によらず結果を空にする |
| Recomputed | その他でworkspaceあり。DFS順でFileだけをcore matcherに渡し結果を置換する |
| RetainedWithoutWorkspace | その他でworkspaceなし。keyは更新するが旧結果は保持する |

別の外側routeである固定`state/search.rs:SearchState::clear_workspace_scoped_results`は
query/historyを保ったままlast_params/resultsをclearする。対応するhost method
`clear_workspace_results()`はkeyをNone、resultsを空にし、現在plan/診断を保持する。
modalのworkspaceなしbranchの暗黙効果として呼び出さず、外側のworkspace lifecycleから
明示的に呼ぶ。clear後の同一入力はkey未登録のため再評価する。このmethodの単位回帰と、
外側の本文検索cache/履歴/KUC入力を含む実lifecycle結合は別の検証単位である。

`FilenameDialogSession::clear_workspace_results()`はこの既存host methodを明示的に委譲し、
dialogのquery/options/include/excludeと検索planの現在診断を変更しない。workspace切替側が
このAPIを呼んだ後、同一入力で新workspaceを渡すとcache missとして再計算し、新しいtreeの
結果へ置換する。回帰はsessionの実host APIを通じ、clear前の結果/cache、clear後の保持状態、
同一入力・置換workspaceでの再計算を一続きで検査する。tree変更だけによる暗黙のcache無効化や、
検索入力のresetは追加しない。

候補のnameはfile_name().unwrap_or_default().to_string_lossy()、relativeは
strip_prefix(root).unwrap_or(path).to_string_lossy()で、native separator/raw PathBufを
保持する。sort/dedup/cap、canonicalize、exists/content read、画面部品は追加しない。
queryはname OR relativeに照合するが、include/excludeはrelativeだけに照合する。
例えばdir/foo.rsへのinclude `^foo\.rs$`は不一致である。
file選択時のexists/文書open/KUC接続は次の別単位であり、このcacheの成功で代用しない。

空query・空filterからincludeへrsを入力したframeでは、変更前snapshotが空のためclearし、
変更後rsをkeyへ保存する。次frameのsnapshotはrsだがkey一致なので結果は空のまま。
続くquery/options変更で初めてrs filterの再検索を行う。逆にrsから空へ削除するframeでは、
旧rs filterで検索して空keyを保存し、次の同一frameでも結果を保持する。
invalid→valid/valid→invalid変更についても、snapshotの検証状態と変更後keyを分離して
連続frameごとに検証する。KUC wiringはfilter入力前にsnapshotを取る責務を持つhostから
このAPIを呼び、coreやadapterへUI frame stateを導入しない。

回帰では全flag/root/include/exclude/query変更、同root tree変更、workspace離脱/復帰、
空/invalid-filter clear、invalid-query recompute、Directory/file順/重複/65件、outside-root、
非UTF8 pathとVS16を独立期待値で検査する。実tempFSのないtree単位試験は
FS/UI/実入力/公開証拠へ昇格しない。既存本文検索hostの挙動を変更しない。
事前reviewで検出した入力世代差は、上記の連続frame回帰を満たすまで修復済みとしない。

## KUC入力から既存cacheへの接続

公開 KUC 0.6.1 の `SearchModePresentation` を使い、query/include/exclude の
hint と Markdown 履歴見出しを mode ごとに渡す。固定 KatanA の locale と
search tab の値を Storybook の英語既定値に使い、hint を操作名には流用しない。
include/exclude の表示状態はそれぞれ既存検索診断から投影し、regex を再解析しない。
表示文言や検証状態が変わったときは既存の projection revision で再同期する。
色、描画、フォーカス、IME、履歴見出しの配置は KUC が所有する。

非公開hostの`FilenameDialogSession`が確定済みquery/options/include/excludeと
既存`FilenameSearchState`を所有する。KUCの入力draft、focus、caret、選択描画を
複製しない。入力frameはKUCの`SelectionDialogEvent`列と表示時の期待revisionを受ける。
全eventのrevision、mode、option、操作種別を先に検証し、不正な列は状態変更前に拒否する。
この段階で扱うのはquery/include/exclude/optionsだけで、結果選択や閉じる操作を
成功no-opへ読み替えない。外側のnavigation接続は別タスクとして残す。

frame開始時のinclude/excludeからsnapshotを一回作り、検証済み入力を順に適用してから
既存cacheを一回更新する。空event列も次frameとして更新し、原本の同params cacheと
filter入力世代差を保持する。queryのregex失敗とfilter issueは既存planから型付きで公開し、
入力protocol errorと混同しない。FS/treeはcallerが供給し、session内で再走査しない。

結果投影は既存検索結果からKUCの`SearchResultProjection`を作る。タイトル/control名/
option名はcallerのlocalization設定として受け取り、描画やwidgetは作らない。
各行は表示revisionと行番号から作ったopaque targetと、元のraw PathBufをhost内で
対応付ける。同名・重複pathも別行targetを保ち、表示labelからpathを再構築しない。
labelは固定`relative_full_path`同様、rootをstripできる時だけ相対化してdisplayする。
KUCの`searched && results.is_empty()`が空結果表示を制御するため、filename modeの
`searched`はraw queryが非空の時だけtrueとする。初期状態とfilterだけの空結果に
「結果なし」を表示せず、空白queryは原本同様に非空として扱う。

KUCのSearchRequestedは有効なrevision/filename modeを検査した上で、同じframeの
入力変更と一緒に既存cacheを一回評価する要求として扱う。filenameは原本で自動検索する
ため、同paramsでの強制cache破棄・再走査は追加しない。未知操作の成功no-op化とは区別し、
query変更との同時配送・変更なしでの結果保持・不正revision/modeの原子的拒否を回帰する。

生成したleaseと結果対応表は一つのhost投影結果として返す。結果選択は表示revision、
filename mode、対応表内targetを検査し、実在pathだけをnavigationへ渡す。
消失pathは原本の`path.exists()`同様に選択なしで、未知targetや別revisionは型付き拒否とする。
投影生成と選択解決だけでWorkspaceAppOwner/launcherの接続完了にはしない。

### 実アプリ所有者への選択配送

固定filename_tabは結果の実在確認後に`AppAction::SelectDocument`を発行する。
したがって、独立coordinatorの低位`select_filename`成功だけでアプリ互換を証明しない。
非公開hostの`WorkspaceAppOwner::select_filename_result`は投影時の対応表とKUC eventを
受け、既存resolverでrevision/mode/target/実在を検査してから、既存の
`select_document(path, SelectionIntent::Foreground)`へ一回委譲する。
文書再利用・group/expanded directory・設定保存・モーダルcloseと元reportを複製しない。
消失pathはNone、protocol拒否は型付きerrorとし、どちらもownerを変更しない。
owner faultと元DocumentSelectionReportを区別して返し、失敗を成功へ変換しない。
これはアプリ意味操作の結合であり、rootの現行lease認証・一回配送・launcher配線は
既存scopeを通す別の必須工程として残す。古い対応表だけで現行UI認証済みとはしない。
実FS回帰では既存/新規の選択と消失・不正eventの無変更を、実owner/storeを使って検査する。

modeのopaque byte定義はfilename identity、3optionは両検索modeで共有するhost内の
search_dialog_option moduleだけが所有し、入力照合・結果投影・選択照合で共用する。
回帰の期待byteは独立した定数として照合し、
emit側とconsume側が同時に誤って変化した場合も検出する。

macOSの実FS probeでは`file\\xff.md`の作成はEILSEQ（92）で拒否された。
このOS挙動を握りつぶして成功にせず、Unix共通では実在するUTF-8置換文字の
別fileを作り、lossy labelが同じでも元のraw path以外を選ばないことを検査する。
Linuxでは実在する非UTF-8 fileの正常選択も追加検査する。元の`path.exists()`による
拒否と表示名からの誤path再構築を区別し、本文・emoji・三OS実入力の受入基準は変えない。

回帰では実KUC event DTO→session→既存core matcherの結果を独立期待値と比較する。
これは入力データ結合の試験であり、実UIの入力、結果選択後の文書open、三OSの
実IME、公開を検証した証拠にはしない。未知mode/option、stale、途中の不正eventで
query/options/filter/resultが部分更新されないことも検査する。

## 検証と計画

1. 事前review後、coreのquery/options/list errorsとprivate raw regex helperを実装する。
2. 独立期待値で8option、name対relative path、literal/regex/word、invalid queryのfilter無効化、
   include OR/exclude priority/case-sensitive、空/空白/comma/partial-invalid、Unicode/VS16を検査する。
3. fixed公開ShellLogicOps::collect_matchesへ実TreeEntryと独立したregex listを渡し、
   実FilenameQueryの各candidate matchと全結果順/重複を比較する。oracleのregexへの直接edgeは
   既に解決された同版だけを追加し、歴史的KUC/KDV等のgraphは変えない。
4. private build_regexesの挙動は独立期待値とsource参照で検査し、公開oracleでそのprivate関数を
   呼べたと偽らない。parser部分とmodal全体の実入力証拠は区別する。
5. core unit/doc、固定oracle、正式AST/strict Clippy、workspace-content非退行を回収する。

shell_logic/mod.rsとlogic.rsは明示source rootsへ加える。mixed logic.rsのhash/export/tooltipを
丸ごとeditor実装済みに分類せず、各source spanと実際の呼出routeに従って判定する。
canonical source意味分類、host/KUC実操作、三OS/media、公開までのDoDは維持する。
