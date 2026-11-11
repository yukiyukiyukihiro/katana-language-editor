# タブグループ作成・追加と保存値の事前設計

## 固定sourceと境界

固定KatanA `4f6a6287c650a38633c7baeb544a92e739c68567` の
`crates/katana-ui/src/app/action/process_groups.rs` と
`crates/katana-ui/src/state/document.rs` を一次情報とする。
既存lifecycleの7操作と90test定義を保持して、独立非公開hostのgroup値を拡張する。
KLE core/adapter、KUC、KatanA、依存manifest/lockは変更しない。汎用UIはKUCのままである。

対象は固定handler中の文書openより前のin-memory状態と、group保存値のserde互換である。
clock、inline rename UI、workspace保存、open_multiple、実path rename、KUC root接続を
実装済みとは呼ばない。準備APIの結果は成功receiptでも、I/O完了eventでもない。

## 作成・追加のAPI

`TextTabGroups::prepare_create(&mut self, id: String, name: String, color_hex: String,
members: Vec<PathBuf>, registry: &mut TextDocumentRegistry) -> PreparedTextGroupCreation`。
返却値は`group_id: String`と`to_open: Vec<PathBuf>`だけを持つ非公開hostの値とする。
idは外側hostが固定形式`group_{timestamp_micros}`で生成したものを入力する。
このmodelはclockを読まず、idをsanitize/dedup/採番しない。clock生成の実装は後続で残す。

1. 全membersをlossy文字列へ変換し、元順・重複を保持する。
2. 全既存groupからこの文字列に一致するmemberを全件除く。
3. 各入力PathにつきPath equalityで最初に一致するopen Recordだけをunpinする。
   並べ替えず、active raw indexを変更しない。同Path別Rcの後続pinを解除しない。
4. 空groupを全件削除してから、新しいgroupを末尾へ追加する。
   新groupのcollapsedはfalse、members/name/color/idは入力どおりであり、空groupも作れる。
5. open RecordにPath equality一致がない入力Pathだけを元順でto_openへ返す。
   入力重複を除去せず、存在確認・canonical化・load・file kind判定をしない。

`TextTabGroups::prepare_add(&mut self, id: &str, members: Vec<PathBuf>,
registry: &mut TextDocumentRegistry) -> Vec<PathBuf>`。
上記1-3をtarget検索より先に実行する。id一致かつ非demoの最初のgroupだけに
member文字列をextendする。見つかった場合だけ、idがtargetと一致又は非空のgroupを残す。
同idの空SECOND groupも残り、別idの空groupは削除される。
unknown/demoでは既に行った除去/unpinを戻さず、既存空groupも削除しない。
見つかったか否かにかかわらず上記5のto_openを返す。全状態no-opの拒否にはしない。
display nameがDemoでもidがdemo以外なら通常targetとして扱う。

文書数/元順/active/全host Rc/全DocumentState/effect error/queueはpin変更以外保持する。
この2 APIではFS/保存/dirty確認/preview cleanup/undo操作を行わない。
共有helperはmembers除去とFIRST unpin、未open入力抽出だけに限定し、UI/rootへ漏らさない。

## 外側hostで残す順序義務

Createの外側はclock生成→準備→inline_rename_group=Some(group_id)→save→
to_open非空ならopen_multipleの順。Addは準備→save→非空open_multipleの順。
未存在/demo targetでもsaveとopen判定に到達する。to_openが空だからsave不要とはしない。
準備のVecを逐次loadしながらdedupすると固定handlerの先行一括抽出と異なるので禁止する。
これらを満たすcoordinatorとFS/virtual/document-kind入力は後続の未完gateとして残す。

## Group保存値の互換

`TextTabGroup`へ固定source同様Serializeとcustom Deserializeを実装する。
既存serde/serde_json依存を使い、新依存を足さない。TextTabGroups自体はserde化しない。
JSONのid/name/membersは必須。collapsed省略はfalse、nullや誤型は既存serdeのエラーとする。
color_hex/colorはOption<String>で、省略/nullはNone。未知fieldは固定helper同様無視する。
member順序/重複、空値、id/name/色の任意文字列をnormalizeしない。

color_hexのSomeはその値、Noneは`#4A90D9`を初期値とする。
旧colorが既知なら明示hexにも優先し、未知/空旧colorなら初期値を維持する。

| 旧color | 結果hex |
| --- | --- |
| Blue | #4A90D9 |
| Red | #D94A4A |
| Green | #4AD97A |
| Yellow | #D9A04A |
| Purple | #9B59B6 |
| Gold | #F1C40F |
| Teal | #1ABC9C |
| Grey / Gray | #95A5A6 |

大小文字や空白を補正しない。Serializeはid/name/color_hex/collapsed/membersの現行5fieldを
固定の宣言順で出し、旧color keyを出さない。serde失敗をdefault groupへfallbackしない。
Vecのdeserialize→TextTabGroups::newでsnapshotを取り込めるが、workspace保存/復元完了の
証明ではない。UIの色swatchをこのmodelが生成することもない。

## Path参照置換

`TextTabGroups::replace_member_paths(&mut self, previous: &Path, next: &Path)`は
group memberだけを固定DocumentStateの該当loopどおり更新する。
previousのlossy文字列に一致する全memberをnextのlossy文字列へ置換し、元順/重複と
id/name/color/collapsedを保持する。Path equality/canonical化/FS処理を使わない。
tab view/split状態、registryのraw Path、実rename/persistenceは別の未完coordinator義務である。

## 回帰と実装順

独立High設計review後だけコードを追加する。既存7操作/90定義・assertを変更しない。
module/type export接続、TextTabGroupへのserde derive/custom impl以外は新childへ閉じる。
file200行/function30行以下、allow/exclude/Mock/skip/unwrap/expectを追加しない。

- createの旧空group削除→新空group保持、末尾追加、入力name/color/重複id/member保持をliteral比較。
- create/addの正常/unknown/demo、同nameDemoとid demo、duplicate id FIRST/SECOND、
  空入力と空target、別group空削除の条件差を、全group5fieldと元順で比較する。
- private pin fixtureでFIRST Path同値だけunpin、元順/active None・有効・無効保持を確認する。
  public pin sort後の状態も別literalで比較し、全Rc/dirty/逆選択/実履歴/readonlyを保持する。
- loss文字列でmember除去しPath同値でunpin/open判定する違いをdot/parent/Unix loss衝突で分離。
- to_openは実欠落/削除/外部bytes変更の有無に関係なく既load集合だけで決める。
  未open重複、既open Path同値alias、raw非UTF8の元順をliteral比較しdisk不変を要求する。
- serdeは全既知旧color×hex省略/null/明示値、unknown/case/空、collapsed省略/true/false、
  required欠落/誤型/null、unknown fields、全5fieldの実serialize/deserialize往復を検査する。
- path置換はall一致/非一致/重複/同値raw差/Unix loss衝突を比較し、disk/registry不変を要求する。
- 対象fmt/独立最終reviewの後、型/全host unit/正式AST/strict Clippyを実回収する。
  sourceやserdeだけの合格をfull group/UI/全OS/公開の完了にしない。

## 独立High設計reviewの採用事項

`document-group-preparation-design-review-20261022/review.md` のR1-R3を全採用する。
`app/workspace/manage.rs`の固定saveはopen集合を変更しないためto_open抽出を前倒しできる。
後続coordinatorでもprepareからopen dispatchまでopen集合を変えず、save callbackの再入や
集合変更を許可しない。save不成功/対象workspaceなし/temporary rootでも後続open判定へ進む。
saveが読む状態は変更後group/pinと未openの文書集合であることを実経路で比較する。
unknown/demo Add、to_open空でもsave試行を省略しない。このIO順序は今回のmodel完了へ含めない。

Serializeは往復と別にraw JSON文字列を手書き期待へ完全一致させる。
例は`{"id":"g","name":"","color_hex":"not-a-color","collapsed":false,"members":["b","a","b"]}`。
JSON Valueの等値だけでは5key/順序/旧color非出力を検査したとは認めない。
Deserializeはraw入力から直接行い、中間Value/Mapで重複keyを消さない。
color_hex:123とcolor:123は他方に既知色があってもErr、collapsed:null/文字列false、
members内null/整数もErrとする。既知keyの重複は同値でもErr、未知fieldの任意JSON値は
無視する固定helperの性質を別例で確認する。Optionの省略/nullの正常例は維持する。

reviewの具体oracle表とFIRST別Rc/publicpin/非空queue・effect・実history/readonly、
path/disk/serde境界を回帰へ採用する。期待の遷移をproduction helperで生成せずliteralを使う。
限定source実装を承認する。型/全host unit/AST/Clippy、独立最終source review、
外側clock/IO/KUC/全family/全OS/公開は未完のまま維持する。
