# Native Test Collection

## 目的と非目的

runner revision C Unit 2の最小実装設計である。Unit 1の正規source IDと、実native
unittest loader/TestProgramから収集したTestCase objectを照合する。
Unit 1の静的176 ID/468 pairや専用20成功はcollection/body実行の証明ではない。
本単位はcollection-onlyで、test method/setUp/tearDownを実行しない。
runtime execution、process-tree containment、全OS、CI、公開gateの成功は生成しない。

公開KLE/core/adapter/KUCには変更を入れない。KRR/他repo/VM/Docker/cacheを操作しない。
通常Rust検査は現在の保護条件では起動しない。

## APIと入力拘束

`collect_native(root: Path, plan: NativePlan, output: Path) -> CollectionRecord`。

rootはcanonicalな対象checkout。現在のinventoryとstrict JSON policyからplanを再構成し、
受け取ったplanの全内容・inventory/policy digest・実OSを照合する。callerのOS文字列だけで
別OSを名乗らない。outputはrootのignoredな専用ディレクトリ配下に新規作成し、symlink、
既存結果の再利用、root外解決を拒否する。unitでは実temporary rootを使用できる。
出力ignoreに利用するroot `.gitignore`もsource/admission/contextのhash集合へ含める。
tmpを再包含し得るnegationやroot wildcardは曖昧なまま許可せず、tmpと非交差が明確な
root literalの例外だけを許可する。既存ignoreルールを削除してcollectorを通さない。

親は収集前後の宣言input closureを実hashし、path/bytesの変化を拒否する。
このclosureと、将来execution時に読むignored素材/registry/実process証跡は別である。
旧比較の200入力が全runtime入力であるとは宣言しない。

## 実collectorとmain-only hook

通常discoveryはfresh Python childで本物の`unittest.TestLoader.discover`を呼ぶ。
TestSuiteを走査し、実TestCase instanceのmethod、定義file/qualname、runtime IDを記録する。
定義hashは元file全体のASTからqualnameと実codeのfirst lineで一意に特定する。
multiline literalの内容やindentを変えるmethod文字列のdedentを行わない。
AST cacheは一回のsuite走査内だけで共有し、source変更検査の代わりにしない。
既知decoratorは`inspect.unwrap`で元methodを確認する。source外/未知definition、
import error/_FailedTest、重複、missing、0 native selectionは明示拒否する。
body/setUpを起動してからcollection成功と呼ぶ実装は禁止する。

main-only五scriptは既存のplatform guardとLocal* wrapperを維持し、最後の
`unittest.main()`だけを小さい`run_main_suite()` helperへ置換する。
helperは通常起動時には本物の`unittest.main()`へ委譲し、既存CLI/body/assert/cleanupを
変更しない。collectorの明示contextがある場合だけ、本物のTestProgram/loaderへ
collection-only runnerを渡し、suiteからTestCaseを列挙して終了する。
helperをimportするbinding、platform guard、wrapper、entry順序はASTで検証する。

**実行前の必須安全条件**: main-only childを起動する前に、実sourceがcollection hookへ
到達する承認済みentryであることを確認する。古い`unittest.main()`直呼びのscriptへ
contextだけ渡してはならない。その場合はbodyが実行され得るため、起動前に拒否する。
Unit 1が歴史的な直呼びfixtureを扱う場合も、collector側はhook必須条件を追加する。
parentの一覧やexpected IDをchildへ渡して、それを観測値としてコピーさせない。

独立High reviewのP1三件を実装前に取り込む。

- module import、package初期化、importlibで読むhelper、class/default/decorator評価、
  TestCase constructor/MROとloader hookを含め、現在のcollection経路をsource reviewする。
  既存inventoryの再計算だけを安全性の承認とせず、review済みinput集合/hashを別の
  `collection-admission.json`へ固定する。起動時にこれを自動再生成してはならない。
  自己参照するadmission file自身はそのhash集合から除外し、通常のinventory/contextでは
  admission fileのbytesも拘束する。未知差分やconstructor/body呼出しへの変更はimport前拒否。
  初回実checkoutのadmission作成はsource実装の親High review後に行い、人間へ再承認を求めない。
- stdlib bootstrapはtesting path追加前に行い、本物のTestLoader/TestProgramとstdlib originを
  固定する。`-I -S -B`だけをshadow防止と見なさず、実import search rootとstdlib/local helperの
  originを照合する。stdlib名shadowの未知追加をimport前に拒否する。
  `spec_from_file_location(...).loader.exec_module(...)`で明示生成されたloaderも対象とする。
  `-B`だけでは既存pycの読取を防げないため、child専用の新規/非symlink/空cache prefixを
  起動時の`-X pycache_prefix=...`へ固定し、bootstrapで実値と新規性を確認する。
  普通のlocal importのSourceOnlyは維持し、既存checkoutのcacheを削除しない。
  現collection sourceにはexplicit SourcelessFileLoader/marshal実行がないことをreviewし、
  それらの経路追加はadmission差分として再reviewする。任意loader全般の安全性を名乗らない。
  有効mtime/sizeのheaderを持つ異なるcodeの既存pycを置いた実tempFS回帰で、動的loaderが
  admitted sourceだけを実行し、旧cacheとmarkerが変わらないことを確認する。
- review済みchildless collectionだけを起動し、既存のchildless `run_leaf` の有限deadline・
  bounded stream・launch中のcancel保護・直子terminate/kill/waitを再利用する。
  private macOS controllerを汎用cleanupへ転用せず、独自のprocess-group killも追加しない。
  回収不能は失敗として残し、任意descendant回収やcleanup成功receiptを生成しない。
  失敗時のログ書込やsource-after採取が失敗しても、元のtyped exceptionと
  `cleanup_complete=False`を上書きしない。二次失敗は元exceptionへ付記し、未回収の
  workspace保持判定を維持する。成功時の証跡欠落もfail-closedとする。

childは標準Pythonのisolated/no-site/no-bytecode条件と検証済みtesting import pathで起動する。
CLI sentinel `--kle-collect-only=<contextpath>`を必須とし、envだけで収集modeへ切り替えない。
古いunittest.main直呼びでも未知flagとしてbody前に拒否される二重防護にする。
helperはsentinel/context不正を通常実行へfallbackせず、正しい収集flagの時だけ
本物のTestProgramへcollection runnerを渡す。通常flagなしは従来CLIへ委譲する。
contextはnonce、root、許可script/collector種別、出力先とsource指紋だけを含む。
未知mode/field、欠落context、record欠落、異なるnonce/source/scriptは非0/明示拒否とする。
collect-onlyのexit0やtestsRun=0を実行成功receiptへ変換するfieldやflagを設けない。
通常起動にcollection contextを暗黙注入しない。

## OS義務の照合

通常discoveryの候補には自OSで実行しないforeign bodyも含まれる。全候補を既知source IDへ
照合し、policyに従うnative requiredとforeign assignmentを両方記録する。
main-onlyは自OSのrequiredだけで実guardを通して収集し、foreign OSでplatform guardを
偽装してM19を列挙しない。foreignが収集されないことをruntime skip/passへ計上しない。
required候補の欠落や宣言skipは不成立である。未知候補をfilterして消さない。
Macで収集してWindows/Linux収集済みとは扱わない。

CollectionRecordは専用kind/schema、実OS/Python、actual候補・alias・native/foreign照合、
source/policy/plan digest、個別childの実exitと前後sourceを持つ。
`collection_only=true`、`cross_os_complete=false`を固定し、pass/cleanup/native実行完了の
証明を持たない。既存のNativePlan/Diagnosticとはshapeを混同しない。

## 書込範囲と検証順

新規runner_platform/native.py、reporter.pyと必要な小さい内部module、専用unitを追加する。
Unit 1のschema/main-entry validator/policy/必要な既存unit fixtureの最小更新、上記の
collection admission入力、および
五scriptのmain helper import/callだけを許可する。既存19 bodyを移動/削除しない。
Justfile/CI/hooks/ownership backend/Rust/他repoはこの単位では変更しない。

まず独立High設計reviewで安全なcollection契約を確認し、source実装へ進む。
実temporary test treeと本物のPython childで、body marker未生成、正常収集、alias、
hook欠落起動前拒否、import error、unknown/duplicate/missing、foreign/requiredの
扱い、context/source/OS不一致と収集中のsource driftを検証する。Mock collectorを使わない。
期限切れ回帰はimport内の待機へ到達した実markerも確認し、起動直後に期限が来ただけで
無限importからの回収を証明したとしない。
利用可能なnative Macでは実checkoutのcollectionも回収し、他OS未実証を残す。
新unit自身をexplicit policyへ登録し、Unit 1の全20回帰を削らず再実行する。
固定sleep・timeout延長・別OS偽装で緑にしない。

状態: 独立High reviewのP1三件を上記へ反映し、親はcollection-onlyの実装を承認した。
reviewは`tmp/acceptance/native-collection-design-review-20261022/review.md`。
親Highによる明示admissionとMac実収集は、2026-10-22の保存snapshotで回収した。
`tmp/acceptance/native-collection-parent-admission-20261022/current-macos-5/` は親実0、
213定義/候補、199 Mac対象、6子実0、222宣言入力前後一致を記録した。
追加のtest-only readinessは独立High review後の8pathだけを明示repinしている。
これより前の4番frameは旧200定義/218入力の履歴証拠として維持し、初回の失敗も消さない。
いずれもcollection-onlyであり、他OS・test body execution/CI・公開の受入は未完了である。
