# Native Test Executionの段階設計

## 対象と到達点

runner platform revision C Unit 3を、既存Unit 1/2を削らず進める。
最新Mac collection保存snapshotは213定義/199 native対象/222入力/6子実0である。
これはテスト本体、任意子孫回収、他OS、通常入口、CI union、公開の成功ではない。
件数を固定閾値にせず、current inventory/policy/collectionの集合を契約にする。

KLE core/adapter/KUC/所有権backend/Justfile/CIはこの単位では変更しない。
KRRへ停止や枠確保を要求せず、同一repoの小さい内部Python moduleへ限定する。
実行中のbulk-closeのRust sourceと重ねない。

## 安全境界を混同しない実装順

1. **受動的event検査**: 計画・collectionとevent streamの形式/集合/順序を検査する。
   これはprocessを起動せず、実行成功receiptを発行しない。手作りJSONの正例は
   構造の例にすぎず、registry/exit/wait/cleanupの実証とは呼ばない。
2. **実reporter**: 本物のTestResultからstart/stop/outcome/subTest/harness errorを採取する。
   実temporary test treeのbody/setUp/tearDown/cleanupで回帰する。実checkoutの全bodyを
   いきなり起動せず、収集許可とbody実行の安全許可を別にする。
3. **実supervisor**: 対象bodyのprocess graphと各native OSの安全契約をreviewした後に、
   実childの起動/wait/stream/取消し/cleanupと前後入力closureを別経路で採取する。
   その記録をevent artifactと結合して初めてnative receiptを組み立てる。
4. **CI union**: 実CIが提供するrun/attempt/job identity/resultとartifact digestを独立照合する。
   通常ローカル入口へremote receipt待ちを追加せず、cross_os_complete=falseを保持する。

既存childless collectionのrun_leafは、子孫を作るテスト本体の安全な所有者であるとは
限らない。Darwin generic guardを緩めず、private LOCAL controllerも汎用backendへ転用しない。
受動的検査だけを実装してUnit 3全体や通常unit-testの修復完了と呼ばない。

## 受動的event検査の限定API案

初稿の3引数案は、末尾の独立review採用契約で置き換える。
`validate_events(inventory, policy, plan, collection, raw: bytes) -> None`。
不正は既存InventoryErrorで拒否する。成功時の返却はNoneで、pass/native_complete/
cross_os_complete/cleanup_completeなどの成功認証fieldを生成しない。
入力schemaと最大bytes/event数を明示し、strict JSONのduplicate key/非有限値拒否を使う。
独立High reviewで確定した末尾のschema・型・callsite結合を使用する。

- planはcurrent OSのrequired pairs、collectionはkind=collectionを維持して検査する。
  source/inventory/policy digestと全native IDの一致を要求する。foreignをskip成功へ変換しない。
- eventには連続seq、source_id、kind、限定payloadを持たせる。未知field/ID/重複seqを拒否する。
  start/stopは各required IDにつき一回で、stop後のoutcomeや同時二重startを拒否する。
- unittestのtest failureとtearDown/cleanup errorが同一testへ複数通知され得るため、
  outcomeを必ず一件と仮定しない。passだけ一件、または非成功outcome列という実契約を
  reporter実測で確定する。失敗を一件に潰したり後のcleanup errorを捨てたりしない。
- setUpClass/module failure等のErrorHolderは通常source IDへ捏造せず、harness errorとして
  保持し非成功にする。start未到達のrequired IDも欠落のまま失敗にする。
- skip、expectedFailure、unexpectedSuccess、failure、error、cancel、timeout、
  未完stop/終了後eventは成功認証へ使えない。生記録としては失敗を失わず保持する。
- subTestは実source callsiteと型を保持したparametersを義務表へ結合する。同じparamsが
  複数callsiteにある場合にparamsだけで混同せず、未解決義務や曖昧なcallsiteは拒否する。
  失敗subTest後に親testがpass扱いになる等、親子集計の不一致も拒否する。

event列の構造が妥当なことと、全test成功は分離する。失敗列はdiagnosticとして保存し、
success admissionでは拒否する。具体的な返却/例外の区別は実装前reviewで固定する。
以下の独立review採用契約に限って実装する。既存完了条件の緩和ではない。

## 実supervisor前の未解決条件

bodyが作る直子/子孫/別process group、各所有者とsignal/wait契約、test timeout時の
tempFS保持、reviewed source外のregistry素材/fixture/実process入力を個別に監査する。
許可不能なbodyを黙って除外せず、未完のnative義務として残す。
collection admissionの自動更新や、typed cleanup fixtureによる実回収成功の偽装をしない。

ローカルnative receiptとCI unionはいずれも実OS、Python、arch、run/attempt、dirty bytesを
含むsource closure、collector/event/transport digest、実wait、postflightの結合を持つ。
同じHEADだけ、exit0だけ、testsRunだけ、stdout中のOKだけでは受理しない。
取得不能なjob identity/result、旧attempt、別source、欠落OSは失敗として保持する。

## 回帰と完了条件

受動的な負例はID削除/同数入替、重複/順序/型/未知field、foreign混入、欠落stop、
class error、複数cleanup error、subTest callsite/型/義務欠落を個別にする。
本物のreporterは実tempFS/body/cleanup/exitを使い、Mock runnerを成功証拠へ使わない。
当該新unit自身もpolicyと設計一覧へ明示登録し、旧57回帰/旧義務を維持する。
source review、専用unit、fresh native collection、実OS実行、CI結合を別々に回収する。
製品Rust/full native入力/media/coverage/MSRV/公開gateは別途全て維持する。

## 独立High review後の確定契約

`tmp/acceptance/native-test-execution-design-review-20261022/review.md` のF1-F5を
全採用する。初稿と矛盾する場合はこの節を優先する。受動的段階のみ実装を承認し、
実reporter/supervisor/receipt/CIの実装・実行を抱き合わせない。

### APIと入力join

- `inspect_events(inventory, policy, plan, collection, raw: bytes) -> EventAudit`。
  EventAuditはdeep immutableな内部値で、raw_sha256/events/violationsだけを持つ。
  Violationはcode/event_seqs/source_ids。元順と全outcome/detailを残す。
- `validate_events` はinspection一回、違反なしならNone。違反があれば
  `EventClaimRejected(InventoryError)`を送出し、同じauditを`.audit`へ保持する。
  decode/schema/input join不能はInventoryErrorとraw digestで拒否する。
  Noneは提示された成功主張の形式的整合だけを表し、実行成功認証ではない。
- inventory/policy/plan/collectionを既存schemaへ通し、plan_nativeを再計算して
  planとcanonical bytesで完全比較する。実OSや実checkoutのfreshnessは認証しない。
  collectionの全digest、前後source、candidateのdefinition/hash/runtime alias/mode、
  discover一組+native main-only scriptの全children、native ID、foreign pairを再joinする。
  同数ではなく集合完全一致。実collectorを呼ばず静的join層だけを使う。

### Event wireと適用する上限

単一UTF-8 JSON document。全key required、未知keyは全階層拒否。
Envelopeはschema_version=1、kind=native_test_events、host_os、python、
source_digest/inventory_digest/policy_digest/plan_digest/collection_digestとeventsを持つ。
digestはlowercase64hex、実schema enum/constにもexact型を要求する。

Eventは次のclosed shapeだけで、seqは配列indexと等しい非bool整数とする。

| kind | seq/kind以外のfield |
| --- | --- |
| start/stop | source_id |
| outcome | source_id,outcome,detail |
| subtest | source_id,callsite,context_hash,params,outcome,detail |
| harness | scope,owner,outcome,detail |
| end | reason |

親outcomeはpass/failure/error/skip/expected_failure/unexpected_success。
subtestはpass/failure/error/skip、harnessはerror/skip、scopeはmodule/class/runner。
end.reasonはfinished/cancelled/timeout/producer_error。harness/endへsource_idを捏造しない。
Detailはpass/unexpected_successが空object、skipがreason文字列、その他は
exception_type/message/traceback文字列。例外classをimportしない。
paramsはPython識別子keyから次のTypedValueへのmapとする。

| type | その他のfieldと値 |
| --- | --- |
| none | なし |
| bool | value: exact bool |
| int | value: `0` または `-?[1-9][0-9]*` の最大4096桁文字列 |
| str | value: string |
| bytes | value: lowercase偶数桁hex文字列 |
| float | value: 有限float.hexの完全roundtrip、またはnan/+inf/-inf文字列 |
| list/tuple | items: TypedValue配列 |
| dict | items: key/valueを持つobject配列、双方TypedValue |

dictは順序を保持しduplicate typed key拒否。未知objectのrepr/str fallbackは禁止。
型付きnan等の文字列データと、JSONの非有限number tokenを区別する。

raw16MiB、events100000、JSON深度32、全node1000000、object key256、params64、
typed container256要素/深度8、identifier/callsite/python/exception_type4096 UTF-8 bytes、
その他value/message/traceback/reason文字列各64KiBを上限とする。切捨てない。
JSON/typed depthはそれぞれrootを1と数え、decoded nodeはcontainer・全key・全valueを数える。
int4096桁は符号を除く数字数。codecはseqのexact非負intまで検査し、indexとの連番一致と
endの一意/最終位置はauditのsemantic違反として全eventを保持する。native ID集合の所属も
codecではなくauditで検査し、well-formedなforeign/unknown IDを診断から消さない。
独立codec review F2の処理系依存を解消するため、JSON整数tokenは符号を除き256桁を
資源上限とする。専用parse_intで変換前に適用し、超過はraw digest付きInventoryError。
範囲内の非負seqは巨大・不連続でもauditまで保持する。TypedValue.intは文字列なので
既存4096桁上限を維持する。処理系の整数安全制限を変更・無効化せず、nativeの有効な
最大100000 eventの連番義務やエディターの完全踏襲要件は変更しない。
raw長とUTF-8と文字列/escapeを考慮するdepthをdecode前に検査する。
duplicate key/非有限token/1e999を拒否し、decode後のnode/型/boundsも検査する。
共通schema未対応keywordへ安全性を委ねず、専用の小さいstrict codecで検査する。
raw numeric値は外側seq等の必要型だけとし、boolをint扱いしない。

### 失敗を失わない状態機械

各native source IDはunseen→active→stopped。同時activeは一つ。
unknown/foreign ID、二重start、active外outcome/subtest/stop、stop後/end後eventを
全違反として列挙し、元eventを消さない。endは一回かつ最後、欠落はincomplete_stream。
failure+tearDown error+複数cleanup errorは順に全て保持し、同文のerrorも重複除去しない。
failed subTestのみ・親outcomeゼロも正当な失敗診断として保存する。
harness error/skipはclass/module/runnerの失敗で、fake test startを補わない。
module/class ownerはinventoryで静的に得る所有者、runner ownerはrunnerとする。

成功主張の形式条件は全native IDのstart/stop各一回、親passちょうど一回、
他outcome/harnessなし、全必須subTest一回ずつpass、最後end.finished。
失敗subTestと親pass併存はparent_pass_conflict。cancel/timeout等でstopを合成しない。
stop通知を実cleanup/wait/子孫不存在の証明にしない。

### subTestの型とcallsite

identityはsource_id/callsite/context_hash/typed_params。inventoryとpolicy双方へ結合する。
paramsやn番目だけでcallsiteを推定しない。legacy literal caseのcanonical JSON objectで
valueがNone/bool/int/strのscalarだけの場合に型付き期待へ一意変換して照合する。
compound/bytes/float/nested/explicit/unresolved等の未証明bindingは
obligation_binding_pendingとして成功主張を必ず拒否し、義務そのものは削らない。
全current policyを成功認証できない中間段階であることを表示し、全Unit 3完了にしない。
未来の実producerによるsource span/AST callsite tokenとnested/skipの結合、全explicitの
source-bound typed bindingは別設計・実証のpendingとする。

### 実装分割

まずprocess/実test importなしのstrict codec+TypedValue validationを小moduleと専用unitで
実装する。次に独立joinとimmutable診断/状態機械、scalar義務照合を追加する。
新test自身のpolicy/設計表登録、旧57維持、最終source reviewとfresh collectionを回収する。
分割途中にproduction admissionを毎回自動更新せず、review済み差分を親が一度ずつ明示する。
codecのJSON正例はstructural fixtureだけで、実registry/process/exit/cleanupの証明ではない。
