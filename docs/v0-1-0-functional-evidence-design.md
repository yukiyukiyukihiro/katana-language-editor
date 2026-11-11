# Functional Editor Evidence

## 状態と境界

本書は実装前の接続設計であり、公開合格・native入力・媒体生成の実績ではない。
既存の全要件、source completeness、三OS、exact VS16 color glyph、実入力、
動画、公開のDoDを変更しない。KatanA #336は公開後の別gateのままとする。

KUCはUI、描画、glyph/計測/hit testと汎用artifact writerを所有する。
KLE parity toolは要件/source leafと実行結果の結合・検証を所有し、UIを実装しない。
独立hostはcoreの実結果と実ファイル等のアプリ効果を観測する。
期待値からhost状態や描画frameを生成して実操作の代わりにしない。

## 公開APIで確認した事実

KUC 0.4.2の`ConsumerArtifactPlanIssuer::issue_v2`は`NoHostEffect`以外を拒否する。
`IssuedConsumerArtifactPlan::execute_next`はprivateの既定dispatcherでforwardし、
任意のlive host dispatcherを引数に取らない。全leaseは最初に発行される。
このcontract用planや固定`kuc.rich.inline-strong` targetを、全編集の証拠へ昇格しない。

2026-10-27にはregistry KUC0.5.0でも同じ制約を確認した。issuerは
`OpaqueForwarding`を拒否し、executionの既定dispatcherはhost effectを観測しない。
別Contextのconsumer stage PNGへfunctional rootのreceiptを同じleaf IDで添付するだけの
修正は採用しない。同じ文字列run/leafを付けてもroot同一性の証明にはならない。
registry0.5.1でも`types/issuer.rs::issue_bindings`がNoHostEffect以外を拒否することを再確認した。
この汎用UI契約をKLEの本文・検索・Undo等の効果へ読み替えず、実host経路を使用する。

一方、KLEの`KucRootBinding::show_write_artifact_with_opaque_frame`は公開済みの
KUC frame writerと実host forwarderを接続する。処理順はsynchronize、show、
artifact write、event forwarding、locator callbackである。
`KucRootBindingReceipt`はroot identity/revision、record/AX hash、forwarding情報を持つ。
この既存経路を使い、KLEへ別rendererやcompositorを作らない。

通常のlive hostには公開`synchronize_with_lease`を使い、各frame直前のhost状態から
新しいleaseを発行する。KUC内部の事前発行plan専用preserve-state APIを呼んだり、
そのprivate性だけから通常の同期APIが使えないと結論しない。

## 入力と結果Frame

artifact writeはhost effectより先に行われるため、入力frameを結果frameと混同しない。
一つのsemantic stageは次を別々に保持する。

1. 認証済みsource leaf/profile、case ID、実行前host状態。
2. KUC locatorが生成した入力継続、各入力frameのroot receiptとtyped event。
3. host effectの成功・期待された拒否・protocol failure、および実行後host状態。
4. 更新済みhostから発行した次leaseと、入力のないsettled frameのartifact/receipt。
5. 実行後の本文・選択・履歴・dirty・検索状態・実ファイルを独立した期待値と比較した結果。

presentation revisionと文書revisionは別物として検証する。leaseを全て先に発行せず、
古いhost preimageを将来stageの効果へ使わない。expected core変換結果は比較専用であり、
hostへ適用してから画面を撮影する操作に置換しない。

eguiの再layoutで同じ入力frameに複数passが生じた場合も区別する。固定egui 0.36.2の
`FullOutput::append`は最後のpassのpaintを採用し、後続passのRawInput eventsは空になる。
検査harnessがOptionのleaseを最初のpassだけで消費して後続passを描画しない構成を、
最終描画の証明に使わない。各passのKUC receipt、live hostからの新projection revision、
文書効果の一回性を確認し、操作locatorは最終layoutに結合する。
まず実Contextのdiscard要求で複数passを発生させる回帰を追加し、現行sourceでの
未検証RED候補と、実行後の修正・合格を分けて記録する。このharness検査自体は
glyphの正確性、native origin又は全editor機能の証明にはならない。

入力ありの回帰では、選択置換前の空履歴から一件の履歴が作られる変化を使う。
最終callbackの公開locatorが新たに有効になったUndoを利用可能として返すことも要求する。
callback回数が一回でも、入力前の最初のpassで呼ぶ実装はこの条件を満たさない。
opaqueなlocator内部のfingerprintや座標を読み出して照合する方法には置き換えない。

修正方針は、各passの直前にlive hostからleaseを発行し、KUCが返す閉じたframeと
一回転送後のreceiptを保持する薄いadapter経路とする。Contextが最終passを確定した後に
そのframeの公開locatorを一回だけcallbackへ渡す。公開locatorはCloneではないため、
内部targetや座標を複製して寿命を延ばす実装は採用しない。既存FnOnce callbackを
FnMutへ変えて全passで呼ぶ方法、旧leaseの再利用、再layout無効化も採用しない。
2026-10-20T20:28:50Zの固定snapshotで実行REDを回収した。コンパイル後に対象一件が
`passes=2, receipts=1`で失敗し、wrapper 101、150秒、前後1094/188/root SHA一致だった。
証跡は`tmp/acceptance/formal-multipass-red-20261021/`。これはKLEの正式harnessの問題であり、
KUC不具合又はnative入力失敗として転記しない。

追加する薄いAPIは`KucRootBinding::show_with_closed_frame(lease, ui, forwarder)`とし、
KUC所有の`EguiTextCommandSurfaceHostRootFrame`と既存receiptの組を型付きResultで返す。
lease同期、KUC show、event一回転送の順を維持し、未転送frameは返さない。
provider bindingと公開editorにも同名の委譲と対応するResult aliasを追加する。
既存の即時opaque callback APIは同じ一回転送経路へ委譲し、既存callerの動作を変えない。
frameのprivate output、geometry、glyph、UI状態をKLEの型へ複製してはならない。
この所有権はテストだけでなく、本番の媒体採取でも最終passの実frameを確定まで保持する
ために必要であり、テスト用widgetやfake rendererを商用codeへ導入する変更ではない。

harnessは各pass直前にproviderからleaseを発行し、最後の閉じたframeと全receiptを保持する。
Context終了後のcallbackは最終frameのlocatorへ一度だけ渡す。途中の失敗を後続passの
成功で消さず、最終frame取得失敗時は以前のframeへfallbackしない。
この修正後に旧経路との一回転送、stale/重複lease拒否、callbackの最終pass結合を検査し、
完了済みRED snapshotとは別のsource SHAでGREENを回収する。

2026-10-27のfunctional input harness修正では、pass内のinspector呼出しを除き、
`Context::run_ui`終了後の最後の閉じたKUC frameだけにFnOnce inspectorを渡す。
各pass開始時にframeを破棄して古いframeへのfallbackを防ぎ、最初の型付き失敗は保持する。
inspector前後の公開frame/pass counterとdiscard request数を照合し、callback自身が
再入・discardを起こした場合も成功にしない。通常の再layoutと、この観測中の失効は別である。
実Contextのbegin-pass callbackで最初だけdiscardを要求し、2pass後の一回観測、実文字置換、
履歴一回、最終locatorのUndoを検査する。source変更は実行GREENではなく、全pass receiptの
永続化や全source leaf/native/mediaの結合が済んだ意味でもない。

authoring 30操作のmatrixは全editor要件の母数ではない。画像、入力、clipboard、
検索/置換、保存/format、診断、tab/source、view/split等の要件は個別に残す。

## 結合Record

### 各passの一回転送と最終媒体の保持（2026-10-27）

functional passの内部戻り値はclaim結果と既存`KucRootBindingReceipt`を共に返す。
既存のbool callerはclaim値だけを利用するが、入力harnessは全passの実receiptを保持する。
最終frameが存在し、全receiptが同root/consumed onceかつpresentation revision昇順で、
最後のreceiptと最終KUC frameのidentity/revision/record/paint/AXが一致する場合だけ媒体を書く。
rootのstate revisionは文書revisionではないため、文書効果の期待値へ転用しない。

KUC writer出力に並ぶ`<stage>.forwarding.json`は
`kle.functional-frame-forwarding.v2`のKLE-owned補助記録とする。検索ビューと所有者のbinding epochを記録するが、ファイル保存状態の証明には使わない。KUC manifestや媒体は再構成せず、
KUC writerが返したPNG/record/AX hashと全pass receiptの公開accessor値だけを保存する。
create-newで既存sidecarを置換せず、失敗時は部分artifactを成功にしない。run/leafやnative originを
推測して補完しない。このsidecarだけではcanonical execution kindや公開gateを通過しない。
source leaf/profile/run/case、host前後状態と期待値比較、settled frame、native transcriptへの
後続結合は必須のまま残す。

入力とsettledの対応は、保存されたstage IDから`functional-stage-index.json`へ記録する。
schemaは`kle.functional-stage-index.v1`、input_originは`synthetic_raw_input`とし、
各rowは実行したsemantic stage名、実writerへ渡したinput/settled IDとKUC由来のdimensions
（`[width, height]`）を持つ。
IDをframe番号から再計算せず、各writer保存成功後に収集する。全stageの文書/disk検査と
KUC motion encoderの成功後にcreate-newで保存し、途中失敗時はindexを完成させない。
これは補助indexであり、run/leaf/profile/nativeを補完したりpassing flagを追加したりしない。
canonical source bindingと新execution kindのvalidatorを接続するまで公開証拠として受理しない。

保存後の補助frame intakeは同じindex形式を読み取り、別のcandidate形式を生成しない。
`source-closure validate-functional-frames --artifact-dir <directory>`を独立した診断入口とする。
index、KUC manifest、forwarding、PNGは安全なroot内の通常fileに限定し、symlink、相対path逸脱、
重複stage、未知schema/field、空stage/pass列、非数値/逆行frame serialを拒否する。
実PNG bytesのSHA-256を再計算し、manifest/forwardingと照合する。寸法、record/pixel/AX hash、
同root、全passの一回転送とframe/presentation連続性、input後とsettled前後のhost値の一致を検査する。
settledの全passはevent cardinality 0とする。入力originは現行schemaのsynthetic_raw_inputに限定し、
os-native等への名称変更でnativeを認定しない。host値と期待値の独立比較は最終execution層に残す。
成功時もcoverage/status passing/native fieldを出さず、既存release gateへ入力しない。
初版のbytes照合だけではPNG decodeは未検証であり、追加必須とする。
実glyph/動画/OS由来/同run/source leaf結合は、この補助整合検査だけの証明範囲ではない。
通常file/path検査は既存artifact readerを共用し、診断入口のために別の安全性規則を複製しない。

タブグループの再展開は、折りたたみと異なりactive文書が変わらないため、
`kle.functional-deferred-tab-index.v3` として明示的に分離する。v3はinput/apply/settledの
三frame、同root、必須のworkspace effect、保存前後の一致を検証する。active文書の状態は
全frameで不変とする。このケースではactive文書は対象グループの外側にあり、
保存上許される変更は対象グループの `collapsed: true -> false` だけとする。
固定KatanAのtoggle実装に照合し、折りたたみ用v1/v2のactive切替条件は維持する。
この媒体は合成入力の診断であり、実OS入力や公開の受入証跡には昇格させない。
品質CIではOSごとに新規出力先を使い、文書切替を伴う折りたたみ、再展開、全タブを
隠す折りたたみを個別に生成する。3ケースすべての整合検査と固定原本への
source bindingの生成・再照合が成功した場合だけ、
そのOSの診断成果物をアップロードする。既存のテスト失敗を上書きせず、
三OSで生成できても実IME入力やKatanA実ホストの受入完了とは扱わない。

全タブが対象グループに属する場合も別ケースとして扱う。固定原本
`4f6a6287c650a38633c7baeb544a92e739c68567` の `process_group_lifecycle.rs`
では、折りたたみ時にグループ外の最初のタブがなければactive indexが `None` になる。
この分岐の証跡では、input時のactiveがグループ内、apply/settled時はactiveなし、
保存後の `active_path` がJSON nullで、対象グループのcollapsed以外の保存状態は不変である
ことを検証する。全タブが対象グループのメンバーであることも独立に照合し、外部タブが
残るfixture、空文字列での代用、activeを維持するsnapshotを拒否する。
対象グループの保存済みメンバーに未オープンのパスが残ること自体は許容し、
入力時のactive pathは開いているタブの集合にも含まれることを求める。
このケースのschemaは `kle.functional-deferred-tab-index.v4`、source bindingの識別子は
`tab-group-collapse-clear-active` とする。effectの適用先は `Host::None` のbinding epochと照合する。
inputとapply、inputとsettledの両方で、復号済み画素hashとAccessKit snapshot hashが
それぞれ変わることも必要とする。差分hashだけをタブ非表示の証明とは扱わず、
Storybookの実rootでメンバーが消え、再展開用のヘッダーが残ることを検査する。
再起動は別のrootで検証する。固定原本の `workspace/open/session.rs` は、保存値がnullでも
復元対象のタブが残っていれば先頭タブを選ぶ。折りたたみ直後のactiveなしとは区別し、
再起動後の選択を同一rootの3フレームに混ぜない。
v1/v2の二文書切替、v3の外部active維持は変更しない。別ケースの識別子、実rootの三frame、
同一runの保存結果および固定原本とのbindingを揃えてからCIへ追加する。

2026-10-27の追加設計では、PNG decodeもintakeへ必須化する。既存image0.25.10の
PngDecoder::read_imageはnext_frameで終了しIENDまでのfinishを呼ばないため、終端まで検証する
公開png0.18.1のReaderを直接利用する。同版は既存lockにもあり、cargo searchと公式docsで確認した。
独自PNG parser/rendererは作らない。DecodeOptionsでCRC/Adler検証を有効にし、既定の
補助chunk CRC失敗の読み飛ばしも無効にしてread_infoする。申告寸法との一致と
static PNGであることを確認する。全rowを逐次展開して全画素dataをデコードし、finishでIENDまで
検査した後、借用Cursorの消費位置が実bytes末尾であることも確認する。
大きな全画面bufferを新規確保せず、libraryの既定memory limitも解除しない。
APNG、非PNG、CRC/Adler/圧縮data破損、終端切れ、末尾余剰、寸法偽装を拒否する。
hashを両sidecarで再計算して辻褄を合わせた不正PNGも負例へ含める。
正例fixtureは公開encoderで実PNGを作り、終端直前のtEXt chunkも含める。
IHDRのCRC、IENDのCRC、tEXtのCRCは別々に破損させ、header/endのdecode拒否と
CRC診断を確認する。寸法変更で偶然拒否される負例でchecksum検証を代用しない。
追加前の層のpixel_hashはmanifest/forwarding間の照合だけであり、デコードした
RGBAからの再計算ではない。公開KUCのpixel_hash生成とPNG writerの色形式を照合してから
後続で接続し、PNGの完全性をKUC画素一致へ読み替えない。
この追加後もglyphの正確性、媒体の実機由来、source/run/leaf結合の証明にはならない。

同日後続の画素照合設計: 公開KUC0.5.1のFullRootArtifactWriterは元RGBA列をSHA-256で
照合してから、image PngEncoderへRgba8として渡す。検証側はこのwriterの出力契約に限り、
static/non-interlaced/RGBA8のPNGを受理して、変換なしのdecoded row列を順にSHA-256へ渡す。
終端・CRC・末尾までの完全性検査が完了してから、そのhashをmanifestのpixel_hashと比較する。
forwardingとmanifestの相互照合も残す。色変換、premultiply補正、手製画素、tolerance、
別frameのhashを補完しない。別色形式やinterlaced入力は無変換で同一列と証明できないため拒否し、
汎用PNG viewerの受入範囲へ拡張しない。必要bufferはlibraryのrow単位に限定する。
同じ偽pixel_hashを両sidecarに入れた負例と、正しい実RGBA hashの正例でこの追加を検証する。
実Rust検査が通るまで実装済みsourceを画素一致の実証と呼ばない。
この接続と正負回帰のsourceは追加済みだが、Rust bodyはまだ未実行である。

intakeの接続回帰は実Storybook/実parity checker binaryを使用する。新規の作業ディレクトリに
原文2fileを作り、実motion producerが返す`Incomplete(MotionArtifact)`をそのまま要求する。
実indexの全5段階・全10frameと、settled hostの独立した本文/方向付き選択/revision/dirty/
readonly/undo-redo期待値、実disk不変を照合した後、実intake CLIを実行する。
生成と検査のstdout/stderr/exitは保存し、模造binaryや固定の成功artifactで代用しない。
host pathは同OS上の期待された文書fileと照合する。Windowsのcanonical verbatim prefix等を
文字列差だけで誤拒否しないため、異表記時は絶対path・同一parent directory・同一file・
同OSのfilename同値性を確認する。別directoryのhardlinkや同文の別fileを受理せず、
記録値の書換えや欠落pathの補完は行わない。
この回帰も合成入力の補助記録経路であり、product側のIncompleteを成功へ変更せず、
native、全case/leaf、canonical provenance、動画の公開合格を意味する出力は作らない。

frame採取の直前と最終pass終了後・inspector実行前に、同じworkspace ownerの実active文書を
読み取って補助記録へ含める。Textはraw path/本文/方向付き論理byte選択/文書revision/
read-only/dirty/undo・redo件数、Unloaded/None/InvalidRawは区別したtagで表す。
期待値で本文を生成せず、選択通知を入力byte数から補完しない。borrow失敗は型付き入力失敗とし、
別ownerの状態や前frameの値を代用しない。通常interactive表示ではこの記録を作らない。
この前後観測は独立した期待値比較でもsettled frame認証でもなく、両方の後続検証が必須である。

stage保存はKUC writerより前に安全なstage名と既存PNG/manifest/forwardingを確認する。
KUC writerはPNG/manifestを書いた後に返るため、sidecarのcreate-newだけでは既存成果物を守れない。
実ディレクトリ内で`<stage>.claim`をcreate-newして一回の保存権を取得し、同じstageへの
複数producerを排他する。claim後も既存3fileを再確認し、claimは失敗後も残して同stageの再試行を拒否する。
claimは実行/媒体の成功証拠ではない。既存stageの3fileを上書きせず、部分stageも別stageとして保存し直す。
outputが既存の通常fileである場合は、従来どおり公開KUC writer自身のtyped作成失敗へ委譲し、
成功用の出力先へ置換しない。symlink出力rootは拒否し、path/nameを黙って修復しない。

functional hostの実行と既存consumer-contract evidenceをkindで区別する。
新kindを既存公開validatorが受理できると仮定せず、producerとvalidatorを同時に設計する。
限定probeのために第三のcandidate形式を増やさない。実frameの補助index/forwardingと、
canonical source bindingを持つ最終functional execution形式を接続する二層とし、
一操作の実装時点から最終形式の同じ検証を使う。全leaf/profileのcoverageとnative必須条件が
揃わなければ公開gateは失敗のままとする。既存consumer kindへの偽装や、source/実効果の
欠落をcandidateという名称で受理する別経路を追加しない。
stageには少なくとも次を結合する。

- canonical source bytes hash、analysis revision、requirement/leaf/profile/run/case ID。
- root identity、presentation/document revision、入力とsettled frameそれぞれのrecord/AX hash。
- KUC writer manifest、PNG/pixel hash、typed forwarding結果とhost effect結果。
- host前後状態、外部効果の実ファイルdigest、期待値と比較した結果。
- 必要なleafではnative transcript/producer/runner/challengeとUnicode evidenceのdigest。

validatorはartifact内の自己申告hashを期待値として使わず、実ファイルから再計算し、
認証済みcanonical input、KUC receipt/writer形式、同じrunのprovenanceと照合する。
recordを別root/別leaf/別profileから借用したり、拒否やno-opを編集成功へ変換しない。
期待されたread-only拒否等は、その拒否を要求する専用caseだけで合格にできる。
未知commandや欠落selectionを期待された拒否へ分類し直してはならない。

### 公開用の結合境界

レビュー済みのcanonical leafを宣言済みeffect kindで分割する。KUC内で完結するleafは
既存consumer plan・intake・joinを使用し、host effectをその経路に渡さない。
host effectのleafは、入力frame、実際に受理・適用されたhost操作、保存後の状態、
settled frameを専用producerで記録する。タブグループでは単一ファイル作成・追加と
ディレクトリ作成・追加を別leafとして扱い、直接host queueの回帰をツリー行入力の
証拠にしない。必要なKUC実入力が未提供の場合はそのleafを未達のまま残す。

最終validatorは各producerの記録を独立に検証・再構成した上で、同一runの
`(leaf_id, profile_id)` 集合がレビュー済みleafの要求集合に完全一致することを確認する。
経路間の重複、別runの記録、host効果や入力frameの欠落を拒否する。
この接続の実装・三OSでの実行完了までは既存の公開拒否を維持する。

全宣言要件と到達可能leafの対応を検証し、未分類/T2/T3/branchless参照を削らない。
構造アンカー、callback件数、構築成功、画面の見栄えだけを機能の証明にしない。

## Native Unicodeと媒体

公開KUCのproducerが出力するUnicode JSONをKLEが受け取る境界では、IMEの配列を
Unicode scalar列として検査し、星のhit testのbyte rangeをVS16付きgraphemeへ結合する。
単に配列が非空、又はtarget名がstarであるだけでは合格させない。この整合性検査は
KUCの描画・計測・hit test処理を再実装せず、OS入力の出所を認定するものでもない。

2026-10-27のregistry0.5.1監査で、実`EguiTextCommandSurfaceHostRootFrame::observe_unicode`
と`KucLiveUnicodeObservation::native_observations`が公開済みと確認した。
星/対照glyphの同一frame観測、crop/計測/caret/hit test/AXとhashはKUCに任せる。
native_observationsは同一frameの元のKUC forwarding receiptを要求するが、監査時のKLEは
その値をsummaryへ要約して捨てていた。これはKLEの接続不足であり、新KUC公開待ちとはしない。
KucRootBindingReceiptは一回転送で得た元のopaque KUC receiptも所有し、借用accessorで渡す。
元receiptをsummaryやframe ID文字列から再構成せず、三つの既存frame/artifact経路を同じ所有権規則へ揃える。
このsource修復とbridgeは追加済みだが、正式Rust検査と実行合格はまだ回収していない。
この変更だけではOS input originを認定しない。Storybook native-acceptance featureでKUCの
native-ime-evidence APIを有効にし、後続に同runのtrusted OS transcript/producer/verifier結合を残す。
接続確認の`synthetic-unicode-observation` caseは実rootへ合成preedit/commitで日本語を追記し、
同rootの星/対照glyphと実receiptをKUC native_observationsへ渡す。色・root/frame対応は検査するが、
合成入力をOS入力と認定せず、専用sessionの別rootや独自cropで代用しない。製品の公開判定は未完了のままとする。

KUC 0.4.2の`KucNativeUnicodeEvidenceSession`は専用evidence surfaceを自身で作り、
`run_frame(RawInput)`自体はnative originを証明しない。専用rootの結果を、
functional editorのrootで入力・描画した証拠として貼り替えない。
既存full-root frameとtrusted OS event-loop transcriptを結ぶ公開経路は引き続き調査対象であり、
未確認を直ちにKUCの不足又は新しい公開待ち条件とは断定しない。

2026-10-21のsource確認では、`NativeObservationHashes`にroot/frame IDと
receipt/root/frame hash、`NativeFrameObservations`にもroot/frame IDがある。
従って「結合field自体がない」とは扱わない。当時未確認だったfunctional rootからの
数値観測取得は、現在は上記0.5.1公開APIで接続する。未完了なのはそのruntime検証と、
実OS transcript/同runのproducer・verifierへの結合である。独自crop/計測/座標補完や
別rootの値の貼替えで代用しない。

日本語の実IME、`U+2B50 U+FE0F`の色pixelと`☆`対照、計測、hit test、AXは、
対象editor rootの同じrun/frame群へ結合する。別canvas、別font policy、
RawInputのnative偽装、KLE内のglyph/caret/座標補完を使わない。

動画は実際に操作した同じeditorの入力前後を含め、対応するframe記録へ結合する。
既存のKUC-owned writer/encoder/verifierを再利用し、画像列の手動合成を追加しない。
動画自体もdecode可能性、長さ、frame数、内容を検証し、未検証fileの存在を成功扱いしない。
スクリーンショットと動画はユーザーの判断材料であり、自動意味検証の代替ではない。

実frameの検査では、manifestとforwarding sidecarのhash文字列同士が一致するだけでは不足する。
KUC writerが書いたPNGの実bytesからSHA-256を再計算して双方へ照合する。
入力/settled pair、opaque click全frame、単体frameの検査は同じtest helperを使い、
PNGのみ又はsidecarのみを改変した実FSの負例を持つ。この照合は媒体のfile整合性だけを検査し、
PNG decode、正確なglyph、native origin、canonical leaf同一性の代替にはしない。

## 実装順

### 実クリック継続の媒体接続

入力harnessの既存`input_click`はKUC locatorのopaque continuationを完了まで進めるが、
途中のObservedFrameを捨てている。各continuationの実frameをContext終了後に受け取り、
次の入力を実行する前にKUC writerへ渡せるprivate callbackを追加する。
既存`input_click`は同じdriverへ観測なしで委譲し、クリック手順を二重実装しない。
callbackはhostの共有参照と、実結果を取り出した後のObservedFrame<()>のみを受ける。
closed KUC frame/owner/context/全pass receipt/host前後状態は所有権をそのまま移動し、
座標、glyph、locator内部、clickの段数をKLE側で複製・推測しない。

callback失敗は型付きInputFailureとして直ちに返す。frameの後から古いlocatorを使って
残りのcontinuationを再開したり、失敗した媒体を成功扱いしない。
共有host参照でもContext/RefCellを介した変更は可能なので、callbackの前後で同owner/Context、
frame/pass/discard epochと実文書状態を照合する。最後のcontinuationでも照合を省略せず、
callback失敗を後続の照合結果で上書きしない。これはUI状態の複製ではなく実行記録の寿命検査である。
Bold/Undo/Redoは固定source由来の本文・選択・文書revision・履歴・実diskを検査した上で、
各入力frameと空入力settled frameの実writer出力を検査する。callback失敗時の未クリックも検査する。
これはcanonical source leaf/native/三OS/動画の全受入ではなく、そのproducerを実rootへ接続する工程である。

1. 最新functional hostの型検査、unit、正式UI操作を回収して不具合を修正する。
2. 一つの実authoring操作で入力frameとsettled frame、実host結果、writer receiptを結合する。
3. 改変・別root・別leaf・別profile・revision不整合・receipt再利用の負例を追加する。
4. canonical mappingと全要件の分類を進め、native provenanceの接続を実行で確認する。
5. 三OSの全必要leaf、媒体、全gate、PR/release/publishを回収する。

1操作のprototypeや限定probeの成功を、後続段階の完了として報告しない。
