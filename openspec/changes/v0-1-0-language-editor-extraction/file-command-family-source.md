# FileCommands 全6件 Source-Only 契約設計

## 結論

**branchless登録専用の `FileCommandFamilySourceV1` を追加し、全6登録→variant→dispatch/fallback→guard付きterminal handlerを固定sourceから再導出する。既存structured branchへ偽装しない。** SaveSourceDraftの改名・6倍展開ではない。既存33pin、47登録/5producer、raw8・structured182・unbound7659・tab22・unassessed160と全理由を保持する。

一次入口は `file-command-source-gap.md`（読取時SHA256 `4165c036490753e8acdf16df13e54628e291ab1c84f79f67a939db0463e46cf5`）。本書ではactive PC実装とrepo内 `fixed-katana-source/crates/katana-ui/src/` を追加読取した。固定revisionは `4f6a6287c650a38633c7baeb544a92e739c68567`。本担当はactive編集、検査/Cargo/原本アプリ実行、他repo/他chat操作をしていない。以下は実装設計であり、collector成功・compile・SDK実行成功の報告ではない。

本cutが閉じるのは当該referenceの**source配線**だけ。KLE実装とのbehavior join、実行case、writer/media/native資格は別の既存義務であり、KatanA完全踏襲のDoDを縮めない。新しい本人確認・authority待ちは追加しない。

## 現コードから確定する境界

PC pathの基点は `tools/katana-parity-check/src/source_closure/`。

| 現owner | 再利用と不足 |
| --- | --- |
| `static_command/registration.rs:12-27,111-149` | 全47/5producerとFile6 ID/order、各7fieldのsiteを導出済み。ただしfield意味を専用照合するのはSaveだけ。 |
| `static_command/source.rs:29-57,84-105,151-173` | immutable33fileのSHA照合、全親fingerprint、Save1+raw4の結合を再利用。現draftはDiagnosticOnly/NotExecuted/NotAuthenticated/Ineligible。 |
| `static_command/action_sites.rs` / `ast.rs` / `owners.rs` | definition/construction/dispatch/pattern、UTF-8 AST byte sliceとwhole-file/excerpt SHA、owner/re-exportを再利用。文字列containsを証明にしない。 |
| `requirement_diagnostic/file_command_route/command_dispatch.rs:24-37,67-109` | 全47の3stage/fallback照合とOR arm識別がある。現在DTOはSerialize中心でterminal handler/guardのproofではない。型付きsource APIを凝集helperとして公開し、既存診断wireは不変とする。 |
| `source_anchor/typed_context.rs:6-30,123-126` | typed collectorの既存APIとowned evidence/ImplContext/owner_pathsを再利用。新family専用のAST文法はcollectorの代替でもbranch生成器でもない。 |
| `static_command/selection.rs:85-97` | Save用winnerにActiveDocumentを固定。全6の共通契約にはそのまま使えない。現Save V1は変更せず、共通selection AST検査とcommand別eligibilityを分離する。 |
| `requirement_binding/reference_roles/evidence.rs:46-51` | FileCommandsのroute確認後links空で返す。`source_reference_closure/solver.rs`はOpen、`routes.rs`は実branch/T2/T3/structuredが必要。これらへ偽branchを供給しない。 |

raw T3のFile zero-ref4件はopen_file_current_workspace/close_workspace/save/restore_closed。nested2件のopen_workspace/close_documentは現在その母集合に入らない。**6登録・4raw route・1既存Save proofを別domainとして保持**し、nestedを解けたからraw T3を6へ再分類しない。

## 有限6件の入力

原本pathは以下すべて `crates/katana-ui/src/` 配下。登録は `state/command_inventory/file_commands.rs:12-65`。group=File/context=Globalは全件に必須。表のindexは実AST順から導出し、期待列と比較する。任意のbranch ordinalを使わない。

| index / ID | exact AppAction | label closure末尾 / availability | default shortcuts | dispatchとterminal入口 |
| --- | --- | --- | --- | --- |
| 0 file.open_workspace | PickOpenWorkspace | menu.open_workspace.clone / Always | primary+O | primary `dispatch.rs:9-18`→結果handler `:176-187`→WorkspaceOps::handle_open_explorer→WorkspaceOpenHandlersOps |
| 1 file.open_file_current_workspace | PickOpenFileInCurrentWorkspace | action.open_file.clone / Always | 空配列 | primary fallback `:116`→secondary OR arm `:8-10`→`file_open.rs:156-188`→FileOpenOps::open_in_current_workspace |
| 2 file.close_workspace | CloseWorkspace | menu.close_workspace.clone / WorkspacePresent | primary+Shift+W | primary `dispatch.rs:47`→同file `:135-149` handle_action_close_workspace |
| 3 file.save | SaveDocument | menu.save.clone / ActiveDocumentPresent | primary+S | primary `dispatch.rs:77`→DocumentOps for KatanaApp::handle_save_document `document.rs:156-205` |
| 4 file.close_document | CloseActiveDocument | menu.close_document.clone / ActiveDocumentPresent | primary+W | primary `dispatch.rs:49-53` if-let active idx→`process_document.rs:179-199`→DocumentOps wrapper→DocCloseOps |
| 5 file.restore_closed | RestoreClosedDocument | menu.restore_closed.clone / RecentlyClosedNonempty | primary+Shift+T | primary fallback→secondary `:34`→`process_tabs.rs:138-168` handle_action_restore_closed_document |

labelの完全形は `|| I18nOps::get().<表の末尾>()` 相当の実ASTから取得する（表記省略はvalidatorの省略を許さない）。IDを含む7field集合をexactで検査し、欠落/追加/重複fieldも拒否。空shortcutは正規登録であって欠落ではない。variant宣言6件はunit、canonical AppAction owner/re-exportと対応するaction constructionを全件照合する。

eligibility入力は `WorkspacePresent/ActiveDocumentPresent/RecentlyClosedNonempty` の独立3bool、8状態×6command=48組。これはsource predicateの有限検査入力であり、KatanA状態を実行して通した証拠ではない。SaveのActiveDocumentをAlways2件へ混入させない。

共通shortcut契約はNotRecording、Global context条件、当該commandのeligibility、current OS overrideがdefaultを置換、parse/editor reservation/consume、modifier数降順のstable orderとinventory順、first-match break、pending→take→processを保持。`shell_ui_shortcuts.rs:30-78` と `shell_ui_update.rs:50-83` をexact sourceで結ぶ。native_actionによる上書きも残し「必ず勝つ」としない。空defaultでもOS overrideから選択可能であることをsource条件として表現する。palette/native menuの全入口をshortcut経路で証明した扱いにしない。

## nested / terminalの閉じたsource文法

汎用collectorのnested/indirect拒否を解除しない。専用helperが許可するのは固定6件で実在するif/if-let/let-else/match/OR arm、return、call/assignmentとその順序のみ。各nodeにFixedAstSite、親node、then/else/match-case辺、bindingとargumentの由来を付ける。unknown構文・owner曖昧・余分な処理・辺欠落はErr。cfg付きtarget/局所shadow/generic aliasを名前一致だけで通さない。guardはbool説明文でなく元condition AST全体と評価順を保存する。

1. **OpenWorkspace:** headlessならpending=PickOpenWorkspace→pick_directory、非headlessならopen_folder_dialog_result→結果handler。Picked(path)→同pathのopen_explorer、Cancelled→無作用、Unavailable→同pending→pickerを全て保持。さらに `shell_ui_update.rs:88-124` のtake_picked→pending_dialog_action.take→handle_file_dialog_action→PickOpenWorkspaceを結ぶ。同期dialogの取消と遅延pickerでpath未取得を同一にしない。
2. **OpenFileCurrent:** secondary OR armの他方NewWorkspaceはsource上の対照として残すが7番目の登録にしない。渡されるactionのCurrent identityを保持し、headless pending→pick_file、通常結果、Picked内部Current/New/_、Cancelled、Unavailableを全て照合。遅延dialog consumerもCurrentをopen_in_current_workspaceへ渡す。`file_open.rs:44-70` はinvalid file→警告return、workspaceなし→temporary、その他select_document(path,true)。temporaryではparentなし拒否、pending_workspace_file_open→temporary root→open_explorerを保持する。
3. **CloseWorkspace:** save_workspace_stateを全resetより先に要求。workspace.data=None、documents/active/groups/view/split/recently_closed、diff_review/searchのclearとstatusまでordered statementsで照合。bulk document closeを同等ownerとしない。
4. **Save:** 既存save_routeのguards/order/owner proofをそのまま再利用。activeなし、clean、virtual dirty解除return、fs.save_document Err/status/return、成功status→HTML条件refresh→RefreshDiagnosticsの全経路を保持。失敗を成功へ正規化しない。
5. **CloseDocument:** outer active Some(idx)/Noneを保持し、idxをterminalへforward。handlerではshould_confirmのsettings→bounds→dirtyの短絡順、bounds&&pinnedで先にreturn、その後confirmならpending_close_confirm=Some(idx)、それ以外force_close_document(idx)。`document.rs:122-124` のwrapperを越えて `doc_close.rs:8-47` の範囲guard、remove/group掃除/recently_closedのpin保存/diagnostics/active再計算、保存とpreview cleanupまでsourceを結ぶ。pinnedをdirty-confirmの後へ移さない。
6. **RestoreClosed:** pop_back None→return、Some(path,pin)→select_document(path.clone,true)→該当docのpin更新→active_path保存→pin順sort→active_path/positionのnested再検索→active idx→save_workspace_state。select_documentの呼出しだけで読込成功を断定しない。`document.rs` の実handler本体をsource evidenceとして保持し、load failureを成功に読み替えない。

**workspace async継続もcallだけで終えない:** `workspace/mod.rs:85-100` のtrait wrapper/re-export→`open/handlers.rs:12-49` の旧workspace保存、search clear/loading/channel/cancel token、workerのFilesystemService::open_workspace引数とOpen-tag/path/result送信→`workspace/poll.rs:34-86` のOpen/Ok→finish、Err/Empty/disconnect、rx解除→`handlers.rs:52-91` のworkspace/doc reset/session helper呼出し/pending file選択までを証明する。`poll_and_prepare:52`→WorkspaceOps::poll_explorer_loadのedgeも必須。

terminal境界は上記アプリhandlerと継続の**source宣言**まで。FilesystemService/OS dialog/設定永続化/preview engine/workerの実成功、全mediaのbehaviorはそこから推論しない。session復元とsave_workspace_state等の内部calleeは正規owner/signature/呼出し位置をtyped照合し、service境界として明記する。境界外calleeの全実装意味を証明する型名にはしない。この範囲は元DoDの代替ではなく、全6commandのsource結合を実装する有限責務である。

## 型とidentity

新凝集module `static_command/family/`。以下はprivate型の契約案で、public SDK/APIを増やさない。

```rust
enum FileCommandKey { OpenWorkspace, OpenFileCurrent, CloseWorkspace,
    Save, CloseDocument, RestoreClosed }
enum Eligibility { Always, WorkspacePresent, ActiveDocumentPresent,
    RecentlyClosedNonempty }
struct FileCommandFamilySourceV1 {
    parents: FamilyParents,
    inputs: FamilySourceBundle,
    selection: FamilySelectionProof,
    commands: [CommandSourceProof; 6],
    legacy_raw_routes: Vec<RawT3RouteRef>, // exact4、元順/identity
}
struct CommandSourceProof {
    key: FileCommandKey,
    registration: OrderedRegistration,
    eligibility: Eligibility,
    variant: FixedAstSite,
    dispatch: Vec<DispatchSourceStep>,
    program: GuardedSourceProgram,
    owner_links: Vec<FixedAstSite>,
}
```

`GuardedSourceProgram` はordered node/edge表。各nodeはunique ID、source site、厳密な有限kind（Condition/Match/Call/Assign/Return/DeferredEmit/DeferredReceive）を持つ。辺はThen/Else/Case/Next/ArgumentOrigin/DeferredChannel。callはreceiverのcanonical type/trait owner、実callee定義、引数のbinding-originを持つ。固定shape検証で全statementを消費したことも比較し、hash/件数だけで同数foreignや余分な副作用を見逃さない。明示service boundaryのcalleeには内部実行成功属性を持たせない。

`FamilyParents` はsource final bytes hash、branch catalog hash、requirements hash/正確なrow+reference+occurrence、T2/T3/structured fingerprintとidentity集合hash、fixed revision、固定file manifest hashを保持。registration identityはproducer path/owner/index/global index/construction/7field site、command identityはそれとdefinition/dispatch/guard/terminal/owner集合からcanonical serializeで計算する。family identityはschema+parents+全6の元順+selection+raw4から計算する。branch_id fieldは**持たない**。実branchとの補助joinがあれば別のExactParentBranch variantに限定し、実parentで一意照合する。

検証済み型 `ValidatedFileCommandFamily` はprivate constructor、serdeなし。`derive(verified_sources, actual_parents, requirements)` のみで生成する。保存されたfamily JSON、6 IDの定数表、SaveDraftだけから生成不可。ErrorはMissing/AmbiguousOwner/ForeignParent/Population/Shape/Hashを区別し、catch→Openや空proofへfallbackしない。

## 固定source入力とembedded / SDK

既存 `pins::FILES` 全33 tuple/order/hashと旧command aggregate pinは不変。必要追加は別 `family/pins.rs` の補助manifest10件とする。下表は今回読んだrepo内fixtureのSHAで、blob認証の代用ではない。実装時は同revisionの `SdkSourceRoot::read` により確認し、fixtureの値を無審査に正例扱いしない。

| `crates/katana-ui/src/` 配下 | SHA256 |
| --- | --- |
| app/action/file_open.rs | `c588c5ebf9387bf771adefac6fb8a2e71c83dca30f8c0f86305552b8be099fa6` |
| app/action/process_document.rs | `db321433bc6083cf1040223c88fccf2d9b0460e1b522189ca3418bf5266ea408` |
| app/action/process_tabs.rs | `91cd1cdc2936b85cf045d8d7740010211a1a8c43fd101bde698ff14a868d82ff` |
| app/workspace/mod.rs | `c2e433dff43897a35fbdf7c6fc23ef97febbf4ccc62d39903a7685e036099dd4` |
| app/workspace/open/mod.rs | `dc09565bbc19956a508a0c097b6d0ba2995103a9d5d7b3dcec5aac3fe72d2275` |
| app/workspace/open/handlers.rs | `d43fcc41b18f9ea513e3ecb0664e7a583426dacfe8b5e5c1a124ddfc363637b1` |
| app/workspace/open/session.rs | `c73ba1f73e2e88664b1969124f8f06608d057afee544407cfe4119768217428c` |
| app/workspace/manage.rs | `69aaefda615db43bc22ebcce1f4ca6975d0a65dc3ade5958f159e0f540ef1777` |
| app/workspace/poll.rs | `a027ec71f797a16c9de80ce276fd00c7359f1e4180a642baf10bbc3a45e89d49` |
| app/doc_close.rs | `c1723c2fdb336b0f0f96752c3dbc1f5f374766f272672db7e94927443f570738` |

入力集合は33+10=43file。既存原本root以外を探索せず、manifest外path/duplicate/欠落を拒否。App/action/workspace/openのmod/use/re-export、trait impl、KatanaApp/AppState field型と変数由来をこの集合内で検査する。root ownerの同名偽装はallowしない。固定字面だけのownerラベルを付けない。

`FamilySourceBundle` は43fileのpath/hash/UTF-8 fullbytesのexact集合を保つ。branch_scopesに同pathの認証済みbytesがあれば全bytes一致を要求する。scopeにない追加sourceをbranch scopeへ追加してraw母数を変えず、family bundleにのみ保持する。embeddedではbundle全43のpin/SHA/fullbytes/AST再導出と保存proofの全比較、SDKでは提供された**同SDK**から全43を毎回readしbundleと全bytes比較する。fallbackでdefault SDKへ切り替えない。既存root/source/branch/semantic/authority検査も全て残す。

SdkSourceRoot::readは固定Git tree読取り (`fixed_reference/authority.rs:98-101`) であり、worktree fresh検証と同じ意味ではない。checkoutモードは既存 `checkout::read_and_verify/verify_fixed_blob` の照合を保持する。SDK/blobとcheckout/実行証拠を混同せず、いずれの既存検査もbundleで省略しない。tokenをfinal source/branch/binding bytesへbindする現 `ValidatedReferenceClosure::require_bytes` の連鎖を維持する。

## 最小schema接続

1. 新family wire schemaは `kle.file-command-family-source.v1`、用途はsource-only、execution=false、profile_authenticated=false、behavior/native未証明を明示する。旧SaveDraftV1とその診断wireは不変。
2. source reference closureを **`kle.source-reference-closure.v2`** とし、`SourceDisposition::StaticCommandFamilyVerified { family: Box<FileCommandFamilySourceV1> }` を追加する。RoutesVerifiedへ偽branchを押し込まない。新 `ReferenceRole::StaticCommandFamilyOrigin` /対応EvidenceRoleをFileCommandsのexact key一件にだけ使い、旧route候補空linksを成功とみなす一般例外を作らない。
3. 8 raw records/12 reviewed evidence sitesと理由は保存。derived roleの内訳はv2でprovenance6/route1/static-family1/transport4に変わることをschema変更として明記する。siteの追加はfamily内に閉じ、raw8/旧12siteを削除・重複させない。`SubjectRelation::ExactStaticCommandOrigin` を加え、requirement ID・selector=FileCommands::get・path/hash/実occurrence一致だけに付ける。同fileの他referenceはFileProvenanceContextのまま。
4. canonical `SOURCE_ANALYSIS_REVISION` は新source契約を示すv11へ明示更新する。未公開source-v1/v10を新しいproduction認証の互換経路として増設しない。既存公開HostEffect v1/NoHostの正例は別契約であり、必要なsource producerを更新して維持する。v2 production入口は全family Captured必須。missing/unknownschema/空reasonをserde defaultやNotCaptured fallbackで通さず、旧source payloadをv2の8closedへ自動昇格しない。
5. solverはexact FileCommands keyに限りfamilyを再導出して照合し、そのrecordをsource-closedにする。現7closed/1Openから8source-closedへ進むのは全43入力/全6/全辺/親/保存proof一致後のみ。raw unbound/zero-ref/structured unresolvedは残し、completenessの他条件、semantic `behavior_and_execution_not_proven`、KLE join不足、実行/media/native gateは解除しない。
6. canonical capture/construction→embedded再導出→SDK再導出→finalbytes token→staged writer / Full / KleRelease / consumerの既存token伝播に載せる。savedwireだけを見てOpenを消すconsumerを追加しない。source tokenなし診断はconservativeのまま。canonical leafやbehavior検証済みstatusを新規生成しない。

## 最小実装順と担当task

すべて将来のsource_closure内実装。各production file<=200、各fn<=30を前提に責務で分割し、macro/allow/excludeで逃げない。今回は未着手。

| 順 | bounded owner / files案 | 完了条件 |
| --- | --- | --- |
| A | `static_command/family.rs`、`family/{model,inputs,pins,identity}.rs`、private登録 | 43file認証と全親結合、旧33/aggregate/raw集合不変。新型はsource-only/private、旧Save API不変。 |
| B | `family/{registration,eligibility,selection}.rs`、必要な既存registration/selection private helper共有 | 全6/7field/元order・48 eligibility入力、全47競合順とOS overrideを検査。Save固定ActiveDocumentを共通化しない。 |
| C | `family/{dispatch,program,owners}.rs` とdiagnostic command_dispatchのcohesive型付きAPI | 全6 variantとprimary/secondary/fallbackを正しいownerへjoin。既存raw47診断wire/legacy4field view/pin不変。 |
| D | `family/handlers/{workspace,file_open,save,close_workspace,close_document,restore}.rs`、`family/continuations/{dialog,workspace}.rs` | nested2含む全guard/引数/無作用/エラー/遅延辺とterminal完備。Save専用collector再利用。A-Cだけではfamily完了にしない。 |
| E | `requirement_binding/reference_roles/{model,pins,evidence}.rs`、`source_reference_closure/{model,solver,validated}.rs`と新family helper | 明示v2/v11、exact keyとoccurrence、再導出token。旧公開HostEffect v1の正例は保持し、source-v1を新認証へ流用しない。v2 genuine Captured正例で初めて8source-closed。 |
| F | `canonical_leaf_binding/{construction,validation,sdk_validation,reference_validation}.rs`、必要なstaging/analysis/Full/consumer token plumbingとtests | 同finalbytes/providerのembedded/SDK真陽性先行→否定、全既存gate保持。execution0とraw母数/理由不変を回収。 |

次workerの最初のbounded cutはA+B+Cのtyped derivationと正負unitまで。続くDで全6terminalを閉じ、E+Fで上位へ接続する。中間cutをfamily reference解決と報告しない。全体の初回上位正例は全6 genuine familyを使い、AlwaysRejectやSave-only stubをproductionに入れない。

## 有限検査計画

いずれも実装後main回収。今回未実行。既存IDs/assertions/populationsを変更しない。

- **旧基準:** 元static_command/Save positive・negative、command_dispatch47、raw4、legacy wire、original fixed aggregate pin、source-referenceのSDK/embedded正例・byte/reason・12辺欠落+foreign+duplicate=14否定を保持。新schemaの正例も先に成功させる。旧snapshotの期待値を黙って新数値へ置換しない。
- **登録母数:** 6×7fieldの各42siteについて一箇所変異、全6それぞれ欠落/重複/foreign置換、隣接5swap、別producerへの移動、Save一件だけ、同数foreign6、extra field。各mutationは元site exact1/non-noopをassert。SHA早期拒否だけでcollectorを検査した扱いにせず、pure AST層の拒否とpin層の拒否を別testにする。
- **eligibility:** 上記48組の期待表。AlwaysにActive条件混入、workspace/active/recently_closed取違え、empty shortcut削除、OS override無視、context/group/label誤owner、stable-order/first-match/pending条件消失を拒否する。
- **dispatch:** 6件のdefinition/construction/dispatch/pattern一致、secondary2件のprimary fallbackとOR armのCurrent action保持。6 variantの入替、wrong owner/別impl/foreign alias、同名foreign AppAction、重複arm、fallback missing/wrong arg、条件guard追加、if-let idxの別変数化を拒否する。
- **OpenWorkspace有限入口4:** headless、native Picked/Cancelled/Unavailable。遅延dialogはpath有無×pending有無の4状態をWorkspace/Currentそれぞれ（8入力）検査し、takeの短絡順も保存。worker consumerはrxなし/OpenOk/RefreshOk/result Err/Empty/Disconnectedの6形を照合。RefreshをOpen成功へ流用しない。
- **OpenFile:** headless/native3結果とPicked内部Current/New/_を全て照合。Current terminalはinvalid、workspaceあり、workspaceなし+parentなし、workspaceなし+parentありの4path。pending action/path由来、temporary後のworkspace finish→pending file選択を欠落変異にする。Newは原本対照であって新登録ではない。
- **CloseDocument有限11入力:** activeなし1、active範囲外×confirm設定2、active範囲内×confirm設定/dirty/pinnedの8。範囲外でdirty/pinを読まない短絡、pinned優先、confirm/force、同idxを検査。outer active guard、bounds、dirty、pinの各消失/反転、順序swap、force wrapper/terminal欠落は拒否。
- **Save有限6path:** activeなし、clean、dirty virtual、fs Err、成功HTML、成功nonHTML。既存Save assertionsに加えfamily入口でも全意味を保持。CloseWorkspaceは保存順序と全reset/status site各一箇所欠落/foreign置換を拒否。
- **Restore有限7shape:** popなし1、popあり×（pin target有無2）×（active_pathなし/ありpositionなし/ありpositionあり3）の6。sort前active_path保存/後position再検索、pin保持、save順序、load failureを成功と断定しないsource edgeを検査。これらはAST経路検査で、実FS状態を走らせたcaseではない。
- **graph否定:** 6command各terminal/owner/argument edge、2遅延dialog consumer、worker emit/receive/finish辺を全件enumerateして一本ずつ欠落。missing/duplicate/同数foreign/順序入替/unknown構文は全て失敗。全statement消費の検査を外したcount-only正例は禁止。
- **上位cohort:** 提供SDKとembedded両方で真正全6 Captured positive-first→各command欠落/1byte/空reason/wrongparent/wrongowner/foreignbundle/同数差替え/guard/continuation変異。SDK-AのtokenをBへ、final source/branch/binding bytesの改変、提供SDK失敗からdefault fallback、warm再検証でsource driftを拒否。新bundleに未知/欠落/重複fileや無認証bytesを入れない。
- **不変条件:** raw8/182/7659/22/160の全identity集合/理由/order、rawT3 File4/全47、元33tuple/hash/SDK aggregate pin、semantic private/nohost/behavior/native残義務、consumer/stagedのfinalbytes照合をbefore/after比較。source8closedと全release成功を同義にしない。

## 納品と残検証

本設計の納品は完了。currentの不足owner、有限6入力、型、source境界、schema変更、実装順と正負cohortを確定した。実装・compile・AST・テスト・SDK認証の正式回収は未実施。本調査で新たなauthority待ちを設けず、mainが同一repo内の既存提供SDKと固定pinを使ってAから実装できる。source-onlyの設計納品を親goal/完全KatanA parity/公開0.1.0完了とは扱わない。
