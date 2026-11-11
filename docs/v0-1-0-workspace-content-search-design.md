# Workspace Content Search

## 対象と境界

v0.1.0のworkspace Markdown検索のうち、UI/FS非依存の本文検索をKLE coreへ実装する。
既存の文書検索SearchEngineは変更しない。公開先は`search::workspace_content`。
FS/path/候補tree/検索履歴/結果ジャンプ/文書状態は非公開host、画面・入力・文字・計測はKUC。
coreへ文書identity、ファイル操作、KUC/egui型、独自UIを持ち込まない。
この単位だけでworkspace UI、Storybook、全editor互換が完成したとは扱わない。

## 固定参照

KatanA `4f6a6287c650a38633c7baeb544a92e739c68567`の
`crates/katana-core/src/search/mod.rs::WorkspaceSearchOps::search_workspace`に対応する。
設計診断は`git --no-replace-objects show <fixed>:<path>`で行い、worktree HEADとは区別した。
formal比較は既存fixed-revision oracleと認証済みprovenanceを用いて別途回収する。

既存workspace treeのMarkdown候補、path順sort、disk読取、読取不能skip、
全file共通上限、UIの上限50、同一paramsの再実行抑止はhostの別契約である。
候補生成・ignore・symlink・workspace切替の仕様を推測して再帰走査を追加しない。

## 本文検索契約

- 空文字queryは空結果。空白queryをtrimしない。
- literalはregex::escape、regexは原文pattern。case-insensitiveはcase_sensitiveの反転。
- whole-wordは固定参照どおりpatternの前後にword boundaryを付け、alternationをgroup化しない。
  既存文書検索のnon-capturing group付き処理と無理に共通化しない。
- str::lines()ごとにRegex::find_iterを実行し、複数行を越えるmatchを作らない。
- `#[allow(`を含む行はquery.to_lowercase()にallowがなければ除外する。
- 行順と行内match順を保ち、remaining_limit件で打ち切る。0は空結果。
- 0始まり行番号、行内UTF-8 byte範囲、改行を含まない元行snippetを返す。
- 不正regexは既存SearchError::Regexを返す。hostが参照の空結果へ写す際は明示的な
  互換処理とし、未知のエラーを隠さない。今回はhostを接続しない。
- 空queryと、非空zero-width regexを区別する。queryは一度compileして再利用できる。

## APIと構成

WorkspaceContentOptionsはnon_exhaustive、pub boolのcase_sensitive/whole_word/regex、
全falseのDefault、const newと既存規約と同じ3 builderを持つ。
WorkspaceContentQuery::compile(query, options)はResult<Self, SearchError>を返す。
queryはRegexとnoise判定を所有し、search_text(text, remaining_limit)で結果Vecを返す。
WorkspaceContentMatchはnon_exhaustiveでpub line_index/byte_range/snippetを持つ。
既存SearchMatch同様、結果生成はcoreが行い、外部構造体literalを必要としない。

既存regexを使い、新しい依存は追加しない。実装・型・責務別testを小型moduleへ分離し、
各file200行以下、nest3以下を維持する。文書検索・置換・選択policy・historyは変更しない。

## 検証と完了条件

case/whole-word/regex、literal escape、非group化alternation、空/空白、不正regex、
limit境界、zero-width、末尾改行・空行・CRLF、日本語/VS16 starのbyte範囲、
noise除外/解除、URL/HTML/code fenceのraw検索、複数行regex拒否を独立期待値で検査する。
public constructor/builderのdoctestとnon_exhaustive compile-failを加える。

実tempFSと明示workspace treeを作り、固定WorkspaceSearchOpsとのpath/order/line/range/
snippet比較を行う。tree外・削除済み・無効UTF-8・diskと未保存buffer差も別途対象にする。
Mockや移植実装から自己生成した期待値は差分検証の代わりにしない。

比較harnessは実Workspace/TreeEntryへ実tempFSの候補を渡し、固定WorkspaceSearchOpsを呼ぶ。
core側のadapterも同じ候補の実本文を渡すが、このtest用接続をproduction hostの
FS走査や未保存buffer選択、UI/E2Eの実装証拠にはしない。oracleのtempdirには既にlock内に
存在するtempfile3.27.0を直接dev-dependencyとして指定する。coreの依存追加は行わない。

2026-10-22のHigh独立設計reviewでP0/P1なしを確認し、親がこのcore限定契約を採用した。
DoDは本体回帰・doctest・AST・strict Clippy・既存非退行と実tempFS oracle比較の回収。
source-onlyや単体成功だけでは完了にしない。全UI/三OS実IME/公開/cleanupは別途未完とする。

## 次段: 独立hostのdisk検索

非公開hostに`WorkspaceContentSearch::search(candidate_files, query, options, limit)`を置く。
既存の公開free function禁止を維持し、host APIは型のassociated methodとして公開する。
candidate_filesはアプリが既存workspace treeから取得したfile path一覧であり、
このmethodでdirectory走査、workspace生成、symlink解決やcanonicalizeを行わない。
一覧以外のfileを発見しない。callerが渡したfile候補だけを対象とし、extensionが
ASCII大小文字非区別のmd/markdownであるpathを選び、PathBuf順にsortする。
固定treeは重複を排除しないため、重複候補も保持する。trusted host APIであって
root内sandboxを保証するAPIではない。相対pathはcallerの既存path契約どおり扱う。

queryはcoreで一回compileする。不正regexはSearchErrorとして返し、FS読取を行わず、
成功した空結果と取り違えない。固定参照の不正regex空結果へのUI互換表示は、
将来のmodal接続時に明示的に行う。空query又はlimit0は空reportで読取不要とする。
空queryはoptionsによらず有効で、limit0でも非空の不正regexは型付きerrorにする。

std::fs::read_to_stringで実disk本文を読む。未保存の文書stateを読み替えず、
読取不能（削除、無効UTF-8、directoryなど）は固定参照どおり検索対象からskipする。
ただしhost reportにはpathと実io::Errorを保持し、失敗を観測不能にしない。
上限到達後の候補は読まず、その読取失敗を捏造しない。
結果はhost-owned pathとcoreのline/byte range/snippetの組で、全file共通limitを守る。
file保存、文書選択、履歴、UI通知、result jumpは行わない。

新しい依存は追加しない。既存lib re-exportと独立moduleに限定し、既存FunctionalEditorHost
文書storeやadapter/launcherへpath一覧や検索意味処理を埋め込まない。
実tempFSでsort/duplicate/extension/limit/read failure、disk対未保存本文、
日本語/正確なVS16 starのbyte範囲と検索前後file bytes不変を検査する。
既存固定oracleのtest-only FS loopをproduction host呼出しへ置換する場合は、
同じ実KatanA比較を保持し、adapter側で二重実装した検索結果を期待値にしない。
型・unit・正式AST/strict Clippy・固定oracleを回収するまで実装完了にしない。

独立High reviewではこのdisk検索境界にP0/P1なしを確認した。
2026-10-22のoracle直接依存実験では、参照KDV0.5.12のKUC=0.4.1と
現hostのKUC=0.4.2が競合し、Cargoが参照KDV/office2pdfをdowngradeした。
この解決は採用せず、manifest/test adapterとlock476a6ed3…769d7を復元した。
固定sourceの比較を理由に参照側の依存を下げない。実hostとの比較は分離した
依存グラフで行う必要があり、既存11件のtest-only adapter比較をその代わりにしない。
