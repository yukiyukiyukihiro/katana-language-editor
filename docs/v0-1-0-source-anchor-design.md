# Source Anchor Contract

## 目的

要件の参照先が宣言又は分岐を持たない処理であることと、その要件の動作が
実装・検証されていることを分離する。source解析の不足をKUC待ちにせず、
宣言だけを動作の証拠に昇格させない。

## 一次情報

固定KatanA revisionは`4f6a6287c650a38633c7baeb544a92e739c68567`。
requirement ledger、source universe、canonical source SHAを引き続き使用する。
branchlessな参照も要件の母集団から除外しない。

既存の12件の`no branch found in source file`には次が含まれる。

- `state/command_inventory/view_commands.rs`のコマンド宣言。
- `state/command_inventory/file_commands.rs`のコマンド宣言。
- `app_action_types.rs`のaction型宣言。
- `tests/integration/editor/layout_persistence.rs`のテスト関数。

これらはsource存在の根拠になるが、実入力・dispatch・文書効果を証明しない。

## 境界

解析・証拠結合はKLEのparity toolが所有する。UI、入力処理、描画、font、
emojiを解析toolに実装しない。KUC/KatanAのsourceは読み取り専用とする。

## Source Anchor

分岐以外のsource事実には架空の`branch_id`を与えず、別のtyped recordを使う。

- `declaration`: enum variant、個別のcommand inventory item等のAST宣言。
- `straightline_test`: ASTで特定できるテスト関数。実行結果とは区別する。
- `behavior_branch`: 既存のbranch catalogと厳密に一致する分岐。
- `unmet_extension`: 要求された動作に対応する既存source routeがない状態。

各recordはrequirement ID、source path、source SHA、AST owner、行範囲、
原文excerpt SHA、semantic roleを持つ。source SHAだけの一致、名前検索だけ、
件数だけ、説明文だけではアンカーを受理しない。source bytesを固定revisionから
認証し、ASTから同じrecordを再生成して検証する。

canonical artifactへ組み込む際は、生成側と検証側が同じschemaとfingerprintを
使用する。古いartifactにdefaultで空の証拠を与えて合格させない。

## 要件と動作

宣言アンカーは要件の補助根拠であり、動作leafとは別の集合に保持する。
コマンドには宣言とdispatch先の分岐・効果を結ぶ明示routeが必要である。
各コマンド、各状態、各profileの不足は個別に残す。テスト関数のアンカーは
そのテストの登録・実行・合格やKLE hostでの動作を代替しない。

`replace.current`と`replace.all`は`AppAction::ReplaceText`の存在だけでは
実現済みにしない。検索UI、対象range/revision、単体・全件置換、no-matchの
効果が実装・検証されるまでuser-mandated extensionとして未達を保持する。

## 実装順と検証

1. 固定source bytesからASTアンカーを生成し、改変・曖昧・欠落を拒否する。
2. 要件ごとの宣言／テスト／動作routeを結合する。未知のbranchless参照は拒否する。
3. producerとpublic validatorに同じ契約を接続し、fingerprintと改変回帰を検証する。
4. 必要な動作leaf、KUC入力・効果、三OSの実行証跡を結合する。

sourceへの参照が解決しても、unbound branch、unmatched route、未実装extension、
実入力・効果・媒体の証跡不足が残る限りrelease completenessは不合格とする。
283 candidatesや診断件数を全機能の母数・達成率に読み替えない。

## Macro Token Recovery

`view_commands.rs`は宣言だけのファイルではない。固定sourceの`vec!`内に
`is_available` callbackの`if`があるが、通常のsyn visitorはmacroのtokensを
式として巡回しない。したがって現在の`no branch found`には解析漏れが含まれる。

限定recoveryは`vec![a, b,]`と`vec![value; count]`の二形式をsyn parserで
解析する。元TokenStreamを使い、文字列化・再構築によってspanを失わせない。
repeat形式も構文を一度だけ採取し、countの評価や実行回数の推測をしない。
`$(...)*`等のmacro定義用repetitionを通常のvec式として解釈しない。

bare `vec`のlocal macro定義、import alias、glob等の名前解決の曖昧さを
検出した場合はrecoveryしない。未知macroのbodyは解釈しない。安全に解析できた
場合もmacro boundaryとcallback boundaryの未解決根拠を保持する。
構文採取だけでstandard macroへの解決・入力由来・host effectを認定しない。

本番visitorの既存branch/call/action収集へ接続し、元sourceのcondition/body
spanとexcerpt SHAを検証する。macro parse failureは元macro spanと理由を
明示的に記録する。list/repeat、空list、nested macro、shadowing、malformed
tokens、日本語/VS16を含むspan、決定性、実固定sourceの利用可否分岐を回帰にする。
producerとvalidatorが同じ採取規則を使い、旧catalogをそのまま合格させない。

## Structural Edge Recording

現在の`ScanState::add_edge`は`to_path = None`を一律に未解決へ記録するため、
パスを必要としない`if`、`return`、`cfg`等も未解決source依存と混在する。
run 39229018204にはこの構造edgeが11,032件あり、callの26,235件とは区別する。

producer内で構造edgeと解決を要する依存edgeを型付きで区別する。
branch/CFG専用の記録経路は既知のcontrol-flow kindだけを受け取り、通常の
source/semantic依存は従来どおり未解決として保持する。未知のkindを構造edgeへ
変換しない。共通のedge ID、元span、kind、symbol、全edgeの採取は維持する。

validatorで既存の未解決edgeを名前によって除外する修正は行わない。
正しいproducerで再生成されたartifactだけが構造edgeの誤分類を解消できる。
branch catalogの全件採取とunclassified gateは維持し、構造が採取できたことを
behavior分類や実行成功に置き換えない。unknown call、macro boundary、module、
import、external UI semantic evidenceの未解決は削除・分類しない。

構造edgeはpath unresolvedを増やさないこと、未解決callは残ること、全branchは
引き続きunclassifiedであること、同一入力でbranch IDとspanが変わらないことを
回帰にする。この修正をsource completenessや全動作踏襲の完了とは扱わない。

## Analysis Revision

今回の採取規則の変更はcanonical bindingの必須`source_analysis_revision`で識別する。
現行値は`kle.source-analysis.v4`とし、producerが設定し、public validatorが厳密一致を
要求する。構造edge採取で導入したv2、anchor結合段階のv3、欠落・未知revisionは拒否し、
旧artifactにdefaultを付けて受理しない。
共有ManifestRootのschemaとは別の解析契約のversionであり、全recordの既存root
整合・source/hash・未解決population検査は維持する。

この識別子は旧catalogの誤った再利用を防ぐためのもので、version文字列だけで
解析完全性・実行・署名やprovenanceを証明したとは扱わない。各実証gateを別途通す。

## Authenticated Anchor Catalog

source anchorはbranch IDを捏造せず、別の`kle.source-anchor-catalog.v1`として
生成する。入力はcanonical source-closure、checked-in requirement alias ledger、
固定revisionのGit blobである。working treeの内容や名前検索だけを採用しない。
各参照fileの元UTF-8 bytesをGitから読み、canonical file SHA-256と照合する。

catalogはsource-closureの実bytes hash、ManifestRoot、alias ledger hash、各fileの
path/hash/元source、AST由来anchorと未解決構文を保持する。公開検証側は既に認証された
canonical source-closureをauthorityとして受け取り、embedded sourceをfile hashで
結び直し、ASTを再解析してanchor全件・span・excerpt hashを再生成し、一致を要求する。
artifactから期待source hashを読み戻すだけでは認証にしない。

AST factはenum variant、function/test declaration、struct constructionを区別する。
aliasの参照先fileに存在するfactは、その要件を実装するとの証明ではなく、意味を
確認するための候補である。同じfileを参照する複数要件へ候補を関連づけても、
その全要件の動作routeが成立したとは扱わない。候補catalogだけでT2/T3の
未結合状態を解除せず、個別nodeと入力・効果の意味的な対応を次段で証明する。
test declarationはtestの実行・合格やbranchlessの証明ではない。struct constructionも
型解決・callback実行の証明ではない。owner、node kind、byte/line/column spanと元nodeの
SHA-256を保持し、同一ownerの複数nodeは元spanで区別する。

macro内の構文採取は既存vec recovery parserを共用する。独自の再tokenizeや
第二のmacro parserは追加しない。shadowing、未知macro、parse失敗、callbackの
未確定性は記録に残し、macroの不存在や実行可否を推測しない。

CLIを`emit-source-anchors`/`validate-source-anchors`として追加し、旧source解析の
問題を再現できる固定sourceと改変拒否を検証する。この段階ではcanonical leafや
release gateのunresolvedを減らさない。次段でproducer/public validatorへ正式結合し、
宣言から入力・dispatch・効果へのrouteがない限り行動要件は未達のままにする。

受入は、固定Git blobとの不一致、file追加/欠落/重複、未知field、別root、alias差替え、
anchor/node/span/excerpt改変を拒否すること、Unicode/CRLFの元bytesとspanを保つこと、
同一入力の決定性、branchlessな宣言/testを偽branchへ変換しないことである。

## 次段: 要件の意味参照の認証

2026-10-22の独立High review後、まず別schema
`kle.requirement-reference-catalog.v1`の宣言出現catalogへ限定する。
同一fileに型宣言があることやlifetime-only implだけを条件に候補を絞らない。
UniqueSyntacticCandidateは構文上の候補数でありsemantic resolvedではない。
全145行の元row/未trim cellと各出現の文書/cell内byte spanを保持し、
既存lines/trim後の文字列から位置を検索し直さない。候補は構造化ancestor、
implのself/trait/generic/where/negativeの全文脈とspan/hashを持つ。
DocumentEditOps::handle_replace_textの二出現はtrait/implの両候補を残す。
checker固定requirements/alias、canonical closure/anchorの実bytes SHAとManifestRoot、
固定SDKのCargo.lock SHAへ結び、validatorは提出owner/spanで選別せず再生成する。
独立emit/validate診断CLIまで接続するが、旧inventory unresolvedやbranch/route/behavior、
公開schemaは変更せず、diagnostic_only=true/execution=false/passing=falseを固定する。
実装詳細と正負の受入は`tmp/acceptance/requirement-reference-catalog-design-20261022/plan.md`に記録した。

2026-10-21の診断では145要件のうち23行に`::`を含む未分類参照、
5件にbranchless bindingが残った。この数は未実装機能数ではない。
現行の`cell.contains("::")`を削除して合格にする変更は禁止する。
次段はsource参照の正確さを証明するもので、入力・効果・三OS実行の代用ではない。

既存anchor catalogは候補のまま保ち、別の型付きreference catalogを追加する。
catalogは要件文書、alias ledger、canonical source closure、anchor catalogの実bytes
SHAとManifestRootへ結ぶ。参照は要件IDと元source cell中のbyte spanを持ち、
`file`、`directory`、`local_symbol`、`locked_external_symbol`を区別する。
宣言/test/data構築の役割も独立に記録する。未知・曖昧な参照を自由文reasonだけで
resolvedへ変換しない。aliasの存在は参照先fileを示すだけでsymbolを証明しない。

hashの相互一致だけを信頼起点にしない。公開validatorはartifactとは独立に認証した
固定revisionのGit blob authorityを必須入力とし、source fileとCargo.lockの元bytesを
そのauthorityへ照合する。authorityをcatalog自身や同時提出された未認証closureから
作らない。外部crateは認証したlockからregistry checksumを取得し、archiveのchecksumと
抽出したsource bytesを検査する。source/lock/catalogを同時改変して全hashを再計算する
負例も拒否する。既存closureの自己整合性検査だけでこの条件を達成したとは扱わない。

local symbolはcanonical file SHA、正確なowner/name/kind、node/span/hashを指定し、
公開validatorが認証済みsourceのASTから再構築する。同名候補が複数あるときは
完全修飾ownerと元spanはnode identityにのみ使い、artifact側に候補選択を委ねない。
validatorが固定した要件文の各参照出現から候補集合を独立に生成し、唯一候補のみ認証する。
追加の選択情報が必要な場合は、レビューしたhash固定の参照ledgerに置く。
ledgerにも指定がない又は候補が複数あるときは未解決とする。trait implはtrait identityも
ownerに含め、同名の別trait/兄弟module/fixtureにある有効nodeへの差替えも拒否する。
候補anchorの前提処理として、implのownerは認証元sourceのAST spanからself typeと
trait path（negative implも含む）の元構文を保持する。型名のidentifierだけへ縮約して
異なるtrait/type引数を同一ownerにしない。これは構文上の候補identityでありimport/
alias/型同一性の意味解決ではない。generic implのunresolvedは残し、候補だけで要件を
resolvedへ移さない。旧ownerへ一致するようvalidatorを緩めず、元ASTから再構築する。
source cellの全参照を再列挙し、取りこぼし、
重複、余分な参照、別要件への付替えを拒否する。fileだけの参照をsymbol参照へ
推測で昇格しない。マクロ/trait/型解決で確定できないものは未解決として残す。
抽出は元bytesの参照出現一覧を返し、集合化して重複出現を失わない。
Unicode/CRLF、同一参照の複数出現、複合参照と未知構文を独立した回帰に含める。

registry外部symbolは固定KatanAのCargo.lockにあるpackage ID/version/registry checksumと
実crate source bytes、利用側のimport/call siteを結ぶ。現在の互換版egui0.36.2ではなく、
固定lockのegui0.36.1をauthorityとする。参照先宣言だけを見つけても、利用側の型解決や
推移的な意味closureを証明したことにはしない。既存external UIのcomplete=falseを
このcatalogの名前一致で解除しない。未認証外部sourceの任意path指定は禁止する。

固定KatanA内の別workspace crateはregistry originと区別する。
2026-10-21のsource再確認では、layout reopenの文書種別判定は
`crates/katana-core/src/workspace/mod.rs`の`TreeEntry::path_is_document`に依存し、
定数はpdf/docx/xlsx/pptxである。旧612-file UI closureにはこのcore fileがない。
同一固定revisionのGit blobとworkspace Cargo manifest、呼出側を認証して結ぶまでは
この意味依存を未取得として残す。registry checksumを捏造したり、UI宣言だけで
core側の意味closureを取得済みにしない。別crate root/同名symbolの負例も必要とする。

参照認証の結果と、行動要件のbinding状態は別fieldにする。認証した宣言から
実操作のconstruction/dispatch/effect、必要なbranch/leaf/executionへのrouteがない限り、
行動要件は未達のままである。branchlessを偽branchへ変換せず、branchを持たない
enum/data/testも母集団へ保持する。ReplaceText宣言が見つかっても、追加要件である
検索stripの置換UIや置換後selectionの互換性を実装済みにしない。

実装は(1)純粋な参照型・独立再構築と改変拒否、(2)実sourceによる23行/5件の分類、
(3)canonical attachmentとsource analysis revision更新の順に分ける。
旧artifactへdefaultを付けず、正式結合まではdiagnostic_onlyを維持する。
負例は欠落/重複/余剰参照、偽symbol、曖昧owner、別source/lock/crate checksum、
node/span改変、未知field、fixtureをproduction効果へ付替えるケースを含める。
既存branch数、未結合route、実行/媒体/公開gateをこの変更の都合で減らさない。

最初の実装単位は参照出現の純粋な抽出に限定する。要件ID、cell内の半開byte span、
元表記、構文上の候補種別を保持し、元bytes切片との一致と出現順/反復を検査する。
backtick code spanと裸の参照を区別し、brace内のcommaを別参照の区切りへ変えない。
file/directory/symbol/fileとsymbolの複合を候補として分類し、brace展開は行わない。
実要件の`text_edit.rs:TextEdit::multiline`と`file.rs::symbol`の両表記を複合候補として
保持する。単一colonを行番号や所有解決へ推測せず、suffixの構文も検査する。
完全修飾名の認証やlocal/external所有の判定、名前解決はこのlexerの仕事ではない。
未知構文、閉じていないcode span/brace、空cellは明示的な未分類として保持する。
この段階では既存inventory/T2/T3/revisionへ接続せず、`::`の未解決を削除しない。

## 次の実装単位: 固定Git object authority

純粋lexerの19回帰と既存parity649/strict Clippyは検査済みだが、
`source_anchor::validation::validate_authority`は現在、提出されたclosure bytesの
自己整合性を検査する。`authenticated`という既存error文言を、固定Git blobとの
独立照合を完了した証明として使わない。source/lock/catalogを同時に再hashする攻撃は
前述のGit object authorityと結ぶまで未対応である。

最初の範囲は非公開parity tool内の読み取り専用SDK adapterに限定する。
Git object formatやpack/delta/checksum処理は手書きせず、既存SDKの公式APIを使う。
SDK featureと公開版/MSRVは一次資料とmetadataで確認してから固定する。
この単位は既存fixed-reference取得後のobject読み取りであり、isolated runner全体の
Git取得・Docker SDK移行、UI、host文書I/Oの方針変更を含めない。

- production constructorはartifactからpinを受けず、既存の固定revision定数と
  独立して取得したreference repositoryへ結ぶ。公開可能な任意mapやcatalog自身を
  authorityに変換するconstructor、test専用の公開合格経路は作らない。
- repositoryのcommit objectを固定IDで取り出し、SDKのchecksum検査後にdecodeする。
  認証済みcommitのtreeから各path componentを辿り、各treeと最後のblobのchecksumも
  SDKで検証する。blobだけの再hashをcommit/path chainの証明にしない。
- `Cargo.lock`とRust sourceはGit objectの元bytesを返す。worktreeの変換済みbytes、
  index、HEAD/ref名、artifact内のsource hash、同名の別fileを代用しない。
  中間componentのsymlink/submodule、最終tree/symlink/submodule、無効pathは拒否し、
  最終modeは通常blob又は実行可能blobに限る。
- SDKのopen設定は外部command/filter/networkを使わない最小構成にする。
  replace/graft/alternate/環境設定による別objectへの差替えを適用しないことを
  公式APIで確認する。排除できない入口は明示拒否し、未確認を安全と扱わない。
- privateな認証済み値から返すsource bytesは、artifact側の再hashと独立させる。
  テストの正例は実Git objectをSDKで作成し、テストが別に保持する期待pinへ結ぶ。
  負例は改変source/lock、別commit/path、tree chain改変、危険mode、replace等を含める。

このadapter単位では既存解析revision、T2/T3、参照未解決、branchless、release判定を
変更しない。固定lockを実objectで読むcallerへ接続して型と実行を検証し、次に
source anchor/reference catalogの公開validatorへ独立authorityを必須入力として接続する。
後段が未接続の間は、既存closureを独立認証済みと呼ばない。

着手前にSDKの実APIと最小featureを照合し、独立reviewでtrust boundaryと
負例を確認する。依存更新のmetadata/lock作成、実SDK回帰、正式AST/unit/Clippyは
それぞれ明示された検査枠で実行し、未実行を完了にしない。

### SDK Adapterの最小化

2026-10-21に公式sparse indexで確認したgix最新stableは0.89.0、MSRVは1.88で、
workspaceの1.95.0を引き上げる必要はない。公式crate archiveのSHA-256も照合した。
ただし高水準Repositoryはlocal config/ref/replace設定まで読むため、この用途では
採用せず、同じ公開SDK stackの`gix-odb 0.86.0`、`gix-object 0.66.0`、
`gix-hash 0.28.0`の読み取りAPIを最小feature/SHA-1で使う方針とする。
default/network/command/filter/checkout featureを追加しない。

ODBの`at_opts`へ独立したobject directory、SHA-1、空のreplacement集合、
明示current_dirを渡す。ref名やGit環境の解決、repository configの読み込みを
認証経路に含めない。alternateはSDKが読む入口であるため、許可済みの固定referenceの
local object directoryに限定し、alternate/commondir/graft等の差替え入口を明示拒否する。
object cacheは使わず、読み出したbytesはSDKの`Data::verify_checksum`で検証する。

独立reviewのP1を受け、SDKの`alloc_limit_bytes`は既定の無制限を使わず、
名前付き定数256MiBを明示する。commit/tree/blobのheader宣言sizeをSDK APIで先に
検査してから内容を取得し、取得bytesにも同じ上限を適用する。0.86.0の実sourceは
loose読出しでもreserve前にallocation上限を検査するが、この設定を総メモリ上限や
mmap総量の制限とは呼ばない。checkoutの比較用読出しはFile handleへ制限付きreadを
行い、上限+1 byteで超過を判定する。照合した所有bytesを再読出しで差し替えない。
上限超過はsource欠落へ変換せず、その認証全体を失敗とする。

`use_multi_pack_index=false`を明示し、必要objectの取得/checksum/decode失敗は
必ず拒否する。SDKはindex読込失敗後にも同OIDの別コピーを探索し得るため、成功を
ODB全体の無破損証明に拡張しない。認証対象は最終的に固定chainへ一致した同じ所有bytes
だけであり、未認証bytesへのfallbackを設けない。拒否する入口はsymlink_metadataで
存在/型/検査不能を判定し、dangling symlinkを不存在として許可しない。

treeはSDKの全体decodeを使ってエラーを保持し、該当path entryの重複を拒否する。
高水準`Tree::find_entry`はparse errorをfilterするため、単独では認証に使わない。
modeはSDK値で通常blob/executableを厳密に検査し、blobのSDK parserを手書きで代用しない。
同一pinの認証済みobject bytesを所有化するため、artifact改変は同時再hashでも
固定commit chainへ一致しない。外部processによる同時変更に対するfilesystem全体の
原子的snapshotや、SHA-1自体の衝突耐性を新たに証明したとは主張しない。

初回実装は`fixed_reference`内のprivate adapterと回帰へ閉じる。
取得済み固定referenceの`Cargo.lock`を実Git blobとして読み、worktree bytesとの
一致を確認するcallerまで接続する。任意pinのconstructorは本番公開せず、
実ODB fixtureのprivateテストconstructorだけで異なる期待pinを検査する。
source catalog/public validatorへの必須入力接続は次の単位であり、この初回だけで
source全件の独立認証や23行の意味解決を完了扱いしない。

### Packed allocationの検証範囲

保存したgix-odb 0.86.0とgix-pack 0.76.0の追加読解では、Storeの上限が
packの`with_alloc_limit_bytes`へ渡る経路を確認した。headerのDELTA読取りは固定長の
先頭bufferで最終サイズを得るもので、base本体の展開や上限検査そのものではない。
find側はbase/intermediate/resultと、復元作業領域・命令列合計を検査してから
制限付き確保へ進む。同一packの巨大baseを、最終サイズが小さいという理由だけで
無制限に展開する経路は、この版の読解では確認されなかった。

受入では巨大データを生成せず、既存の198/200byteの実packを通常上限で読めることと、
最終payloadより大きいが復元作業領域より小さい上限でdelta読取りが拒否されることを
同じfixtureで検査する。headerだけの拒否をfindの上限作動の証明にしない。
実解決されたgix-packのversion/checksumを読解済み版へ照合し、差異があれば再読解する。

これは静的な経路確認であり、実SDK結合のテストは未実行である。pack外baseのコピーは
通常の`Vec::resize`も使うため、厳密な全確保容量の上限までは未証明である。
任意cache、総RSS、mmap、zlib内部を含むprocess全体の256MiB保証へは拡張しない。

### 次の小単位: Catalogへの独立認証接続

先行SDKのlock解決・実コンパイル・loose/packed回帰を回収してから接続する。
現状のcatalog検証は、提出closure・embedded source・再構築ASTの相互整合性であり、
本文と全hashを同時に変更した入力を独立に拒否する根拠ではない。
独立High reviewでもこの点と生成側のnative `git show`残存をP1として確認した。

`source_closure`内限定の`SdkSourceRoot`がprivate readerを所有し、固定pinのopenと
所有blob bytesの読出しだけを提供する。任意pin、artifact内の認証flag、SDK失敗時の
native Git/config/環境へのfallbackは追加しない。parent moduleが200行を超える場合は
facadeを責務別moduleへ置き、整形や空行削除で上限を回避しない。

生成は型付きrootから期待alias pathの元bytesを読み、そのbytesからUTF-8/hash/ASTを
構築する。検証の認証入口でも同じ固定SDK rootを必須とし、checked-in alias ledgerが
定める集合について、SDK bytesとembedded UTF-8 bytesの完全一致、両者のSHAと
closure file SHAの一致を確認してから既存の全件AST比較へ進む。
source-universe全体やT2/T3、branch分類の完了へは拡張しない。

emitの既存`--katana-repo`は維持する。validateには同名の省略可能optionを加え、
省略時は既存のコンパイル時local pathをSDKで直接openする。不在時は明示失敗とし、
clone、`KATANA_REPO`読込み、`just update`への新たな必須環境条件は追加しない。
wire formatは変えず、既存root/alias/未知field/追加・欠落・重複の拒否を保持する。

最重要負例は、本文・catalog・closure・ASTと全hashを整合させ直した入力の拒否である。
実固定chainの生成→serialization→認証検証、明示/省略root、重複option、別pin/path、
symlink/submodule/tree/missing object、Unicode/CRLFの元bytesも回帰へ含める。
既存の純粋再構築helperを認証入口と呼ばず、test fixtureの成功を公開合格に流用しない。
既存canonical bindingから呼ぶ整合性helperをtest専用に変更するには呼出し側の移行も
必要であり、今回の狭いCLI接続だけでrelease入口へのauthority伝播まで済んだとしない。
`ActualReferenceVerifier`のHEAD/worktree照合とLeaf release入口の独立認証は、
明示的な後続P1として保持し、全体の`independent-git-object-authority`を閉じない。

### 次の小単位: materializerの参照bytes

この小単位の実受入はCatalog接続の検証と合わせて回収する。KRR優先で実行が待機中でも、
独立High review後のsource-only実装は先行できる。`ActualReferenceBinding`にも同じ固定
`SdkSourceRoot`を保持させる。captureされた全pathの期待SHAはworktreeの再読込みではなく、固定commitの
SDK blob bytesから計算して提出tree SHA/fingerprintへ照合する。seed包含とpath重複拒否は
維持する。既存のroot/HEAD検査を残す場合も補助の配置条件であって認証根拠とは扱わない。

materializerの主source読込みはbindingから所有bytesを受け取り、同じbytesをUTF-8判定・
parse・SHA計算へ使う。先にworktreeをparseして後から別readのhashだけを検査する順序を
残さない。bindingは未capture pathを拒否し、scanned SHAの提出captureとの一致も保つ。
checkout pathはmodule解決の配置情報としてのみ使い、parserへ渡す内容の出所と混同しない。

独立High reviewのP1により、認証キーは要求されたrepo-relative pathのまま保持する。
現在の`ast_scan/visit.rs`、qualified-name候補探索、scanner queueのcanonicalizeによって、
`a.rs`を別のcaptured `b.rs`へ差し替えない。配置確認はroot配下の各componentがsymlinkで
ないこと、正規化結果が要求された論理pathと一致することを検査し、返す値も元の論理pathを
維持する。別pathへ変わる候補を認証済み候補へ昇格しない。既存のOption型解決ではその候補を
未解決として保持し、releaseで既存の未解決拒否を弱めない。主scannerの境界では明示errorとする。
これは全面resolver移植とは分けて先行可能なpath同一性の修正であり、SDK bytes移行完了を
意味しない。Unix symlinkの実fixtureと正常/欠落/foreign path/中間componentの回帰を追加し、
他OSの実行結果は個別に回収する。read-only共有cacheへ異常系を書き込まない。
正常に存在しない候補と、不正なsymlink/foreign path/読込みerrorは区別する。
前者だけは既存のmodule候補探索を継続できるが、後者で別の`a/mod.rs`や短いqualified
候補へfallbackしてはならない。root自体の`/var`と`/private/var`等の正規化は許容しても、
root配下のrepo-relative keyは不変とする。

これは全ての補助読込みの移行完了ではない。lexical resolver、native target、context menu、
branch span/guard等の別読込みは個別に追跡し、未移行経路を同じtokenで認証済みにしない。
Leaf admissionには別途型付きauthorityを伝播し、既存のembedded consistency-only helperを
公開合格根拠として呼ばないよう移行する。純粋fixture検査は整合性検査として残せるが、
release入口のSDK open/認証をtest-only分岐や失敗時fallbackで迂回しない。

受入は固定実rootの正常capture、本文/提出hash/fingerprintの同時改変拒否、未capture path、
SDK object改変/欠落、worktreeだけを変更しても異なる本文をparseしないことを分けて検証する。
read-only参照cache自体は変更せず、異常系は所有fixtureで行う。Catalog CLIだけのgreenを
この項目や全source-universeの完全性へ加算しない。実装前にこの単位の独立設計reviewを行う。

### Leaf公開入口の固定SDK認証

`ActualReferenceBinding`は検証済みoperational inputとcapture集合を持つmaterializerの境界であり、artifact群だけを読む公開validatorへ仮のoperational inputを生成して渡さない。
独立設計reviewに基づき、公開validatorの`KleRelease`と`Full`では既存の固定`SdkSourceRoot::open_default()`を直接必須とする。任意revision、環境による切替、native Git fallback、test-only認証回避は追加しない。`Rc`は従来の整合性診断であり、公開合格には昇格しない。

canonical bindingの認証は、Capturedのsource anchorsとbranch scopesの両方を要求する。anchorsはalias ledger集合、branch scopesはclosure files全集合の元bytes・embedded UTF-8・SHAを固定SDKと照合する。aliasに含まれないfileも対象とし、既存の集合・順序・AST・span・条件・projectionの検証は残す。SDK認証を先に実行し、整合性検証の失敗も独立に収集する。NotCaptured、SDK open/read失敗は公開拒否となる。

この段階ではlocale/JSONをRust-only capture集合へ混入しない。native target/context-menuの補助入力認証は別タスクとする。private object authorityの公開範囲を広げず、既存facadeだけを使う。

回帰は固定実sourceの正例、全hashを整合させたanchor偽造、alias外のbranch-scope本文と全hashの同時改変、NotCapturedの両公開mode拒否、Rcとの区別を含める。既存のpath/追加/欠落/重複/並び替え/edge/span改変回帰も維持する。これらの実行前に公開入口の認証完了とは記録しない。

### Materializerのbranch span読込み

公開materializerからのbranch catalog生成には`ActualReferenceBinding`を明示的に要求する専用入口を用い、各edgeの元pathをbindingから一度だけ読み、その所有bytesをUTF-8・CFG・条件/spanの抽出へ使う。主scannerとbranch解析の間にworktreeを再読込みしない。
純粋fixtureと`diagnostic_only=true`の要件診断には従来の配置readerを残せるが、公開materializerはその入口を呼ばない。構築処理をprivateなreader引数付きhelperへ分け、公開経路での任意reader注入を許さない。
実固定sourceから非空のbranch集合を作る正例と、所有cloneのbranch元本文を改変した後もSDK由来の同じ条件/spanが得られる回帰を追加する。同じ改変が従来FS readerでは拒否されることも確認し、branchなしの空比較で成功しない。未capture path、SDK失敗、UTF-8失敗は引き続き明示拒否とする。

## Phase 2: Canonical Attachment
### 補助入力の固定SDK認証

native target/context-menu、branch-scope生成、External UI lock/invocationは独立した後続単位として認証する。実装前の独立High reviewはP0=0/P1=3であり、以下の全entry/blob認証、集合上限、lock証拠照合/失敗伝播を反映してから着手する。source-only変更の成功をruntime・全機能・公開の成功へ拡張しない。

既存SdkSourceRootへ`directory_paths(path)`を追加し、固定commitからSDKでdecode/検証したdirectory直下のregular blob keyを返す。全entryでUTF-8/normal component/重複/modeを検査し、modeは既存read_pathと同じ100644/100755だけを許す。全blobの存在/kind/size/checksumを逐次検証し、全本文を同時保持しない。symlink/submodule/tree、不正名、不在/壊れたobjectはhard errorとする。最大4096entry、key一つ4096UTF-8 bytes、key合計8MiBを超過すると拒否し、切詰めで成功しない。既存のobject単位256MiBも維持し、process全体の容量保証とは呼ばない。

commit/tree traversalは既存private authority内でSDK decodeを共用し、独自Git parser、任意pin、authority型の公開、native Git/環境/worktree fallbackを追加しない。localeはこの認証済み全集合から従来と同じ`.json`を取り`languages.json`を除きsortする。metadataだけを一覧源にして未記載localeを落とさない。

native/context/branch-scopeは既存の指定rootから固定SDKをopenする。materializerはbindingのcanonical rootを渡し、別default rootは使わない。Rust-only capture mapへlocaleやCargo.lockを入れず、binding.read_sourceのcapture必須条件も緩めない。branch-scopeのnative git showだけをSDK readへ置換し、wire format・集合・hash・AST再構成は維持する。

External UIのlockは同じrootのSDK bytesから読み、verified inputのkatana_external_uiにある正規path `provenance/external-ui/KatanA-Cargo.lock` のEvidenceRef一件とSHAを照合する。欠落/重複/不一致はhard errorとする。invocationのRust本文はbinding.read_sourceで取得し、SDK/read/hash/UTF-8認証失敗をResultとしてmaterializerまで伝播させ、意味未解決へ降格しない。意味的なAST解釈不能は未解決のまま保持し、registry archive/checksum/実source比較も残す。provenance captureのlockも固定SDKで読み、実cargo解決や同一runの証跡は別途必要とする。

回帰はdirectoryの正例/重複/mode/path/checksum/上限ちょうどと超過、固定実locale10件とmetadata除外、owned cloneでのlocale本文改変/削除/追加の無効化、SDK object欠落拒否を含める。native/context/branch/invocation/lockをowned cloneで変更しても固定bytes由来の結果となること、全hashを整合させた提出偽装を拒否することも検査する。共有sealed rootは変更しない。
branch-scope生成の移行回帰は、worktree改変だけでなくowned cloneのGit replace refでも行う。SDKで生成した別commitへ固定pinのreplaceを設定し、従来git showの実拒否と、新しいSDK生成の元本文/元hash保持を区別する。productionの任意pinやtest bypassを追加せず、replace/fixture objectの作成は所有cloneの単体fixture内だけに限定する。
External UIの既存operational fixtureは汎用external-ui.txtだけなので、新しいlock認証の正例には使わない。基底fixtureにも固定SDK lockの実bytesを正規EvidenceRef pathで加え、root fingerprintを正しく再計算する。fakeなKLE/KUC revisionやprofileは依然syntheticのままであり、native/provenance完了へ昇格しない。欠落/偽装/重複の負例は実Loaderを通る部分とLoader自身の拒否を区別する。


phase1のcatalogを別添のまま合格根拠にはせず、canonical leaf bindingへ必須の
`source_anchors` fieldとして組み込む。source analysis revisionを
導入時は`kle.source-analysis.v3`へ更新した。現在は前述のbranch scope必須化を
含む`kle.source-analysis.v4`に統合済みであり、v3を含む旧revisionと欠落fieldを拒否する。
wire上は`captured`と`not_captured`を明示的に区別する。後者は診断用の未取得状態で
あり、理由の如何によらずrelease completeness errorとする。省略時defaultや
test専用の公開合格経路は追加しない。

実materializerは固定Git blobからcatalogを生成し、source-closureの実公開JSON
bytes hashと同一ManifestRootへ結ぶ。serializerは既存publicationと一致させ、
in-memoryの別表現や手製のhash期待値に置き換えない。公開validatorはcaptured
catalogのembedded source全件をcanonical source authorityで照合し、元ASTから
fact・span・hash・未解決構文を再生成して検査する。未知field、file/nodeの追加・
欠落・重複、別source/root/alias、改変したspan/hashを拒否する。

既存の部分graph診断やunit fixtureはnot_capturedを表現できるが、これを実入力や
公開合格の証拠にしない。admissionを通すpositive fixtureは、独立したsource bytesと
hashに整合するcaptured evidenceを供給する。実production materializerが
not_capturedへ落ちるfallbackは禁止する。

この段階ではT2/T3の意味分類・branchless宣言の動作route・unclassified populationを
解除しない。既存release gateを一つも外さず、not_capturedの公開拒否、同一sourceの
実生成→serialization→公開検証、旧artifact拒否の回帰を追加する。次段で型付き宣言
referenceと行動routeを結ぶまで、declared capabilityをimplemented扱いにはしない。

## 次段のcfg scope検証

現行`branch_catalog/record.rs`は`kind == cfg`だけにinactive profileを記録する。
そのため、無効なcfg itemの内側にある通常の分岐へ条件が継承されない。
さらに`leaf_validation.rs`はnon-cfg branchのinactive predicateを拒否する。
この不整合はKUCの公開待ちではなく、source解析・検証モデルの課題として修正する。

修正はvalidatorの拒否条件を削除するだけでは行わない。元sourceを再解析して
分岐のlexical ancestorと各cfg attributeの所有nodeを確定し、実profileが採取した
inactive cfg edgeのidentity/predicateへ結ぶ。入れ子のguardは積み重ね、いずれかの
ancestorが無効ならそのprofileでinactiveとする。未知predicate・未確定の所有nodeは
active/未解決のままにして、除外へ推測変換しない。

同じ行に複数nodeがある場合も一意に照合できるbyte/column付きspanが必要である。
現在のline-onlyなBranchRecordへ名前や近い行だけで結ばず、必要なschema/revisionの
変更と旧artifact拒否を先に確定する。生成側と検証側は同じ認証sourceからguardの
祖先関係を復元し、誤ったancestor、span、profile、predicate、重複・欠落を拒否する。
inactiveの修正をunclassified/T2/T3の全件処理や動作証拠の省略には使わない。

### Producerの実装と残る受入条件

AST owner stackからplain `cfg`だけを採取する`CfgScopeIndex`を追加した。
同一行の入れ子・兄弟、local statement、`cfg_attr`、コメントと文字列を区別する。
materializerは分岐のある各fileを一度だけ読み、scope indexをfile単位で共用する。
各分岐の元のcolumn付きspanから包含guardを取得し、実profile captureと一致する
guardのinactive情報を継承する。これはproducerの修正であり、まだ公開受入ではない。

公開側の次の接続では、以下を同時に満たす。既存non-cfg拒否だけを削除しない。

1. canonical sourceの全fileの元UTF-8 bytesをfile SHAへ結合する。branchless fileも
   保持し、分岐表が主張するfileだけを母集団にしない。一部のinactive fileだけを収録し、
   未収録branchをactiveへ補完しない。
2. branchごとの元column付きspanを必須証拠とし、ASTの同kind nodeから独立に
   照合する。line-only範囲、名前検索、条件文字列の一致だけでは照合しない。
3. 元bytesからowner/guardを再構築し、profileのguard identityと照合する。
   同一profileで複数guardが無効な場合も個々の根拠を保持し、profile partitionと
   guard証拠の重複検査を区別する。任意のpredicate文字列で除外できる形にしない。
4. schema/analysis revisionを更新し、scope証拠欠落・source同時改変・span差替え・
   兄弟guard差替え・profile省略・未知predicateを拒否する回帰を追加する。

この接続が完了するまでPRのcfg祖先継承P1は未解決のまま保持する。

### Branch Scope Catalogの接続計画

次の解析revisionは`kle.source-analysis.v4`とし、canonical bindingへ必須の
`branch_scopes`を追加する。値は`captured`又は理由付き`not_captured`を明示し、
公開時は後者を必ず拒否する。旧artifactへdefaultで証拠を補充しない。
診断用の部分fixtureでは未採取を明示できるが、そのfixtureを公開受入に使わない。

`kle.branch-scope-catalog.v1`は実source-closure bytes hash、同一root、canonical sourceの
全fileの元bytes/hash、各branchの元ClosureEdge（column付きspan）を保持する。
producerは固定Git blobから生成する。公開validatorはcanonical file hashから
元bytesを認証し、BranchSyntaxIndexの同kind/同spanとcfg ownerを再構築して
branch/profile metadataを再生成・比較する。元ASTから独立に得た全site集合との一致を
要求し、分岐表と証拠から同じnodeを削除する改変も拒否する。owner・CFG predicate・
match ordinal・span内fileも再確認する。outcomesや実行成功はこのcatalogの
認定対象にせず、既存の意味分類・実行gateを維持する。

実装順は型とcapture/validator、canonical/materializerへの必須接続、同profileの
複数guardを含むpartition整合、改変拒否と正例、全ゲート再検証の順とする。
RCの未採取状態でnon-cfg除外を受理しない。公開側の独立再構築が失敗した場合も
後続のpresence検査やconsumer処理へ成功扱いで流さない。

このcatalogが認定するのは、独立に検証されたcanonical source/profile入力との整合である。
入力profileの実コンパイル設定やnative実行自体を、この再構築だけで証明したとはしない。
とくに単独の`rustc --print cfg`をCargo featureやtest unitの設定証明に読み替えず、
実際の対象unit・feature・build条件との結合はsource-input/実行provenance側で確認する。
