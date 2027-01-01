# Native Test Reporterの限定段階

## 境界

`v0-1-0-native-test-execution-design.md`のUnit 3を次へ進める。
今回作るのは実unittest callbackのsource結合observerであり、process起動、checkoutの
body実行許可、OS cleanup、native execution receipt、CI unionを提供しない。
collection run_leafを任意bodyのsupervisorへ流用しない。既存codec/auditの拒否を緩めない。
最初はreview済みの小さい実tempFS fixture suiteだけを同一processで実行して回帰する。
全checkout bodyは所有者とprocess graphの別review・実supervisorが完成するまで起動しない。

## 実測を採用する範囲

`tmp/acceptance/subtest-callsite-probe-20261022/observations_v2.json`は
CPython3.14.3/macOSで5 wrapper→5 constructor→4成功/1skip callbackをID結合した。
同一行の2contextもAST列13/32で区別できた。V1はwrapperを落とした不完全観測であり、
source結合不可能の根拠にはしない。V2は他Python版/他OS/full typed bindingの証明ではない。
version名だけで他処理系へ互換認定せず、必要なcode/frame/positionが一致しなければ拒否する。
他OS/CI/使用Python版は最終DoDに残し、Mac限定へのscope変更にはしない。

## 内部APIと返却

新internal moduleの`observe_suite(inventory, plan, suite, bindings)`を限定候補とする。
bindingsはreview済みloaderが生成した実test objectとsource ID/実method codeの一対一表。
bodyの名前/qualname/params/実行順だけからsourceを推定しない。bindingsとinventoryの
definition hash、実file bytesとmethod AST、planのnative集合を実行前に照合する。
一般公開APIやCLI成功receiptへは接続しない。返却はimmutable observationで、
events、producer_errors、実unittest counts、profile復元結果、runtime、前後source hashを持つ。
countsの合格だけで成功を判断せず、eventsは別の既存auditへ提示する資料に限る。
collectionを捏造して既存5引数APIへ通すことは禁止する。

## 実callbackとsource callsite

- 本物のTestResult subclassを使い、start/stop/addSuccess/addFailure/addError/addSkip/
  addExpectedFailure/addUnexpectedSuccess/addSubTestを実callbackから採る。
  各superは一度だけ呼び、標準suiteの順序・setUp/tearDown/cleanupの意味を変えない。
- class/module setup errorの実ErrorHolderは既存source IDへ偽装せずharness eventとする。
  module/class ownerはsource universeと実fixture実行の照合が必要で、表示文字列だけで
  任意のsource ownerを受理しない。結合不能はproducer errorで非成功にする。
- `TestCase.subTest`の実contextmanager helper RETURNで、code identityとlocal `func`が
  保持したgenerator functionであることを照合する。同じhelper codeの他contextmanagerを除く。
  caller code/filename/f_lastiのinstruction positionsを、実fileの該当method内のAST Call
  spanへ一意結合し、inventoryのast.walk順callsite/context_hashと同一であることを確認する。
- helperの戻りcontextmanager/genframeから、実 `_SubTest.__init__` RETURNのself/parent/
  caller generator frameへ結び、Resultへ渡る同一SubTest objectまで追跡する。
  参照を保持してID再利用を防ぐ。nested/同一行/skipも同じ規則で結合する。
  missing/複数一致/別code/未知threadをparamsやn番目から補完しない。
- paramsはconstructorで実stdlib ChainMapを観測し、重なりは実scope優先順位でflattenする。
  exact built-in型だけを既存TypedValueへsnapshotし、型/順序/bytes/float/list/tupleを保つ。
  arbitrary repr/str/__iter__/__bytes__等のユーザーhookによるfallbackは使わない。
  未対応object、cycle、型/上限違反はproducer errorとして成功主張へ使わない。
  profile callback内ではI/O・assert・テスト失敗の送出をせず、内部エラーを記録する。

## 失敗と資源と復元

既存profileが非Noneなら実行前に拒否し、他profilerを無断置換しない。
自分のprofileをfinallyで同一identityへ復元し、stdlib helper/generator/constructor codeの
前後identityと実method/source bytesも確認する。変動したrunは非成功のまま保持する。
既存codecの16MiB/100000events/typed boundsを再利用し、途中truncateして合格させない。
保持するhelper/frame/SubTestにも明示上限を設け、超過はproducer errorとする。
失敗と複数cleanup errorは元順で別eventに残し、skip/expectedFailureもpassにしない。
例外detailの取得失敗・上限超過も隠さず記録し、完成した成功envelopeを捏造しない。
cancel/例外退出/producer失敗にend.finishedや欠落stopを合成しない。

## 実装前reviewと実回帰

この候補API、ErrorHolder owner結合、profile lifetimeとtyped snapshotの設計を
独立High reviewして確定するまでproduction observerは実装しない。
回帰は実tempFSで標準unittest fixtureを実行し、正常、body失敗、setUp失敗、
tearDown失敗、複数cleanup失敗、class/module setup失敗、class cleanup失敗、
skip、expectedFailure/unexpectedSuccess、nested/同一行subTest、非ASCII前置のcolumn、
同params別callsite、順序変更、tuple/list/bytes/float/非有限typed値、unsupported/cycle、
profile既存/復元、位置欠落/曖昧/別method、boundsを個別に照合する。
実processを起動しないfixture限定の単位とし、Mock runner・加工済みJSONを実callbackの
成功根拠にしない。新test自身のID/policy/doc/admission reviewも必要とする。
独立source reviewと専用unitを回収しても、全body/native3OS/CI/公開は未完のまま残す。

## 独立High review後の修復契約

`native-test-reporter-design-review-20261022/review.md`のF1-F7を全採用する。
初稿と矛盾する場合はこの節を優先する。実装着手の承認は修正版の再review後とし、
今回のタブグループ実装をこのreporter待ちで停止しない。

### 入力と返却を閉じる

内部API候補を次へ置き換える。
`observe_suite(inventory, policy, plan, suite, bindings, *, root, unit, limits)`。
rootはreview済み実tempFS、policy/inventoryは既存schema、planはplan_native再計算と
完全一致が必要。unitはmode/script/source_idsのclosed recordで、空でないnative部分集合。
全suite leafと全bindingはunitへ完全一致し、重複object/source、foreign、unknownを拒否する。
初期fixtureはそのtreeの全nativeをunitに含める。将来subsetを扱っても全planを縮めず、
未観測native IDを必ず返す。unit選択やconstructor成功はbody起動許可ではない。

bindingは保持したcase/class/module、bound methodのself/function/code、定義file/AST hash、
runtime ID、collection mode、review済みloaderの実bytes読込記録を持つ。
caseのeq/hashやqualname/filename単独を身元確認に使わない。保持参照のidとisで照合し、
normal/main-only aliasは既存collection joinのexact規則を維持する。
標準run/dispatch/subTestの未知override、dynamic descriptor、未知suiteはbody前に拒否する。
各startと前後で実function/code identityも照合する。

返却kindは`reporter_observation`。deep immutableなpure dataに限り、input digests/unit/
runtime、events/events_complete、producer_errors/run_error、実counts/counts_complete、
profile_before/owned_before_restore/restore_error/restored_identity、前後sourceとidentity、
実limits使用量、observed/unobserved native source IDsを分離して保持する。
object/frame/例外を返却しない。合格bool/native receiptや既存wire envelopeを返さない。
本物のcollectionとinput joinを検証する後続層だけが、完全観測/復元/入力一致を条件に
既存wireへ結合する。observerのerrorを無視してeventsだけを成功claimへ流すことは禁止する。

### Ownerとtyped値の実結合

ErrorHolder callbackはexact標準holder objectを、標準suiteの
`_addClassOrModuleLevelException` frameのlocal errorとis照合する。
保存したresult/suite/code identityをframe chainで確認し、探索上限64内の実handlerから
class setupはcurrentClass、class teardown/cleanupはpreviousClass、module setup/teardownは
実moduleと登録currentModule/previousModuleを得て、loaderの実class/module表へ結合する。
表示名や直前activeから推測せず、結合不能/複数一致はrunner ownerへ逃がさない。
最後のteardownとmodule切替は旧ownerへ帰属し、未開始testのstartを合成しない。

params wrapperはexact標準`unittest.case._OrderedChainMap`だけを許可する。
mapsはexact list、各mapはexact dict、keyはexact strの有効識別子とする。
mapsを内側から走査して初出keyの値とdict挿入順を保持し、任意Mappingのitems/iterを呼ばない。
constructor RETURN時のself.params/parent/local paramsのidentityとgenerator graphを確認する。
値はexact built-inだけをsnapshotし、祖先cycleを拒否する一方、非循環の共有参照は許可する。
callback時にも同じno-hook規則でparamsを再照合し、変化は非成功にする。
途中変更して復元する敵対的bodyまで検出する保証ではない。
nested scopeのflattenと静的call自身のkeyword、tupleの旧list化は異なるので、
実観測ができても既存`obligation_binding_pending`や期待policyを自動解消・生成しない。

### Profileと実通知の寿命

existing profile/nested observerは開始前に拒否する。実行直前、各result callback入口、
suite退出で自分のprofile identityを確認し、finallyの復元前ownership/復元error/
復元後identityを分離する。最後にNoneへ戻せたことだけで完全観測としない。
callback実threadも照合するが、sys profileだけで未知threadの無通知動作まで監視したとは
主張しない。初期対象は協調的な単一thread fixtureで、全thread profilerを無断変更しない。
instructionは保存codeのexact offset/UTF-8 byte spanで結合し、nearest offsetへ丸めない。

helper→enter/constructor→callbackを別状態として保持する。未enterのhelper、
expectedFailure内subTest、inner failure/skip後のouterなど正当な通知不在を区別する。
全helperへcallbackを要求したり、不在pass/skip/stopを作ったりしない。
実通知されたcallbackの未結合/重複はproducer errorで、未観測義務はauditで未達のまま残す。
instance/class cleanupの実通知列はLIFO順・同文も別件で保持する。
module cleanupは標準unittestが全cleanupを実行後に先頭例外だけを通知するため、
その通知だけを記録し、全module例外を採れたとは主張しない。stdlibのpatchはしない。
正常suite return後の最終teardownまで観測してからfinishedを付ける。失敗のある正常returnも
finishedにはなり得るが、auditは非成功を保持する。timeoutはsupervisor実入力なしに作らない。

### 確保前の予算とsuperのdetail経路

既存event_limitsをsnapshot/append前に適用し、hex/UTF-8/整数文字列の膨張も確保前に
検査する。整数安全制限は変更しない。追加上限は同時pending context4096、run全体の
helper/constructor各100000、owner frame64、producer診断256件とし、limitsへ記録する。
既存上限より緩い設定を禁止し、診断枠超過もoverflow指標と不完全性として残す。

detailはsuperのtraceback加工前に予算付きで一回取得する。内部resultの
`_exc_info_to_string`はこの取得済みbounded診断経路へ接続し、無制限formatterを再度呼ばない。
初期messageはreview済みexact例外型/有限入力のみ。未知例外のstr/locals/任意formatを呼ばず、
取得不能を局所診断と非exportable observationへする。resultの診断文字列をwire完全detailと
混同しない。addDurationもtest表示hookへ到達しない内部有界記録とする。
superは実callbackにつき一回、途中例外はrun_error/counts_complete=falseで保持する。
超過後はprefixとproducer error、events_complete=falseを残してfinishedを付けず、
counts成功からexport可能へ戻さない。保持不要のframe参照は解放する。
これはproducer記録だけの予算で、bodyのhard memory/time上限ではない。

修正版回帰はF1-F7の正負境界を全て含む。特に別instance/alias/override拒否、
同名class別module・最終cleanup旧owner、nested shadowing/型/共有とcycle、detail予算境界、
profile途中置換と復元失敗、unused/expectedFailure context、module cleanup一通知を分離する。
