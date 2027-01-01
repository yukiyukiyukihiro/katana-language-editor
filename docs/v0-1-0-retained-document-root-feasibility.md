# 文書別Opaque Root保持の実現性調査

## 結論

**非公開app hostが文書ごとにprovider/editorと、その内部のKUC所有opaque rootを保持し、
active文書だけshowする案は、公開KUC 0.4.2/KLEの所有権・signature上の候補として成立する。**
root再生成だけを唯一案にしない。ただし現providerをそのまま複数生成するだけでは不十分である。
固定identity、egui Context内のnative focus、切替時に消すstate、遅延効果、履歴時点の復元を
別々に検証する必要があり、本案の採用、KUC #97不要/解決、全互換はまだ判定しない。

文書の寿命にわたる**現在のroot保持**と、Undo/Redoの各時点に結び付いた
**UI選択stateの捕捉・同値比較・復元**は異なる契約である。0.4.2のrootを保持することだけで
affinity/preferredXが実装されるわけではなく、過去のUI選択stateも自動では復元されない。
これをKLE core/adapterへのUI state複製や、hostからのKUC内部参照で補わない。

判定日: 2026-10-22。状態: **親レビュー済みの実現性調査。実装・実行なし。**
親判断は所有/signature上の候補成立と不足の分離までであり、root保持方式の採用や
spike実装の承認ではない。特に切替のframe境界queueは固定sourceとの順序比較前の
候補である。IME commitの破棄、scrollのline 0代用、UI履歴のbyte選択への縮退は採用しない。
本書だけを新規作成し、既存source/docs/tasksは編集しない。Rust/Cargo/build/test、GUI、
VM/Docker、他chat、KRR停止要求、cache操作、新worktree、stash、commit/pushは実行しない。
以下のspikeは次段の承認対象であり、今回実行する手順ではない。

## 読取対象と固定性

最初に既存navigation設計のH3/H4/H8/K6/K8と、functional hostの所有表・
「実TextEditのframe参照とUI状態の所有」を読んだ。後者のユーザー承認済み境界を維持する。
先行案の「切替ごとの再生成」は未承認候補であり、本書も既存設計を書き換えない。

| 対象 | 今回確認した版・範囲 |
| --- | --- |
| KLE | `/Users/hiroyuki_furuno/works/private/katana-language-editor`、HEAD `075efd8a47fd789f5a4cd2e7bdf225f2afae28fc`、`release/v0.1.0`。既存未コミット差分を含む作業ツリーを読む。HEADの内容と同一とは扱わない |
| KUC042 | `/Users/hiroyuki_furuno/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/katana-ui-core-0.4.2`。以下U番号のpathはこのroot相対 |
| registry同定 | KLE `Cargo.toml:42` は `=0.4.2`、`Cargo.lock:3600-3603` はcrates.io、checksum `ad058bdba7893e82f89758817e62ee24ab6a5b494674a1488b61c2e354bf5a69`。KUC `.cargo_vcs_info.json` は `2a891ac60cd421216ee648d60148356490d599b0`。今回再download/registry公開状況照会はしない |
| 固定KatanA | `/Users/hiroyuki_furuno/works/private/katana` のcommit `4f6a6287c650a38633c7baeb544a92e739c68567`をpath指定で読取。checkout HEADのsourceと混同しない |
| 固定egui | 固定KatanA lockのegui/epaintは **0.36.1**。ローカルregistryの同版TextEdit/state/cursor sourceを照合。KLE manifestの0.36.2や先行文書の互換版回帰結果とは区別 |
| KDV | 今回は不要として未参照。別repo編集・Issue投稿なし |
| KUC #97 | 要求内容はfunctional host設計の境界を参照。Issueの現在状態・未公開KUCの変更は照会せず、0.4.2だけを判定対象とする |

### 根拠索引

pathとsymbolは実sourceの到達先である。private実装の読取は公開契約の効果を判断するためだけに
使い、consumerからその型/fieldへアクセスする実装案にはしない。

| ID | source / symbol | 読取で確定したこと |
| --- | --- | --- |
| D1 | KLE `docs/v0-1-0-workspace-navigation-coordinator-design.md` H3/H4/H8/K6/K8、Root switching | providerのhost固定、root retained、文書local revision、identity/resetの問題 |
| D2 | KLE `docs/v0-1-0-functional-storybook-host-design.md` 所有表、実TextEditのframe参照とUI状態の所有 | 汎用UIはKUC、意味履歴はcore、本文とopaque UI snapshotの結合は非公開host、adapterはrelay |
| L1 | `crates/katana-language-editor/src/host_projection.rs::HostProjectionProvider` | vendor型を中立化せずassociated Leaseを保持するtrait |
| L2 | `crates/katana-language-editor-egui/src/{root_editor,host_projection_provider,kuc_root_binding}.rs` | editor -> binding -> private rootの所有。毎showでlease同期後root show/一回forward |
| L3 | `tools/kle-storybook-host/src/provider.rs::LeaseProvider::{new,editor,issue}`、`host.rs::allocate_projection_revision` | editorはprovider cloneを所有。cloneは同じRc State、projection counterも共有 |
| L4 | 同host `projection.rs::LeaseFactory::{issue,text,lease,batch_effect}`、`search.rs::presentation` | target/text ID固定、search IDも `kle.search`。routerは特定State/revision/projectionをcapture |
| L5 | 同host `effects.rs::HostEffectApplier::{apply_batch,check_revision,check_projection}`、`event_batch.rs::from_context` | document/projectionの一致を検査するがactive epoch検査なし。EventBatchにroot metadataを残さない |
| L6 | 同host `text_document_registry.rs`、`storage_host.rs`、`clipboard{,_effects}.rs` | raw Path一致でhost再利用、新規のみfile読取、clipboardは既定disabled、明示system接続あり |
| L7 | 同host `history_effects.rs`、`text_lifecycle.rs` | Undo/RedoはEditingHistory。scroll ACKは通知扱い、rejectはこの通知集合にない |
| U1 | `src/egui/text_command_surface.rs` public re-export、`text_command_surface/host_root/{types,factory_api,lease_api,token_api}.rs` | consumer-safe facade、lease/token/factoryの実可視性 |
| U2 | 同 `host_root_facade.rs:24-85`、`host_root_process.rs::synchronize/synchronize_with_router` | 同rootのidentity変更拒否、leaseはstrictly newer、showはrouterを呼ぶ |
| U3 | 同 `host_root_surface.rs`、`synchronization.rs` | root初期viewport offsetは0、presentation同期は既存text/chromeへ。search/floating/contextのNone経路あり |
| U4 | `src/text_surface/{state,props,surface_controlled}.rs` | scroll/token/pointer anchorを保持。presentationにscroll offset/preferredX/affinity/snapshotはない |
| U5 | `src/atom/text_area/{state,actions}.rs` | TextAreaStateはbyte selection/caret/composition/focus等。input policy同期はfocus/composition保持 |
| U6 | `src/egui/text_surface/{model,keyboard,events,adapter,controlled_focus}.rs` | 上下は現在caret rectのXからhit test。native response自動ID、focus requestは入力処理後に発行 |
| U7 | `src/text_surface/{surface_interaction,surface_scroll,focus_request,surface_focus}.rs` | pointer releaseでanchorを消す。scroll token消費、focus ACKはrequest発行の記録 |
| U8 | `src/egui/text_command_surface/{root,root_event}.rs`、`root_event/{api,batch,transport}.rs` | frame metadata、one-shot transport、router/dispatch/host effectの順序 |
| U9 | 同 `host_root_record.rs`、`interaction_locator/{locator,click,continuations}.rs`、`src/egui/opaque_motion_receipt.rs` | 公開record、opaque locator継続、opaque artifact receiptの可視性 |
| F1 | 固定 `crates/katana-ui/src/{editor_undo.rs,views/panels/editor/text_edit.rs}` | workspace/path別TextEdit ID、ContextにUI履歴/cursorを保存、外部変更checkpoint |
| F2 | 固定 `crates/katana-ui/src/{app/document_scroll.rs,state/scroll.rs,state/toc.rs,app/document.rs}` | active raw path変更時だけlogical scroll/TOC reset。TextEdit stateを削除する処理ではない |
| F3 | 固定 `crates/katana-ui/src/views/panels/editor/{ui,logic_scroll}.rs` | ScrollArea IDは `editor_scroll`、offset入力は条件付き。通常jump Center、TOC Top |
| E1 | registry egui 0.36.1 `src/widgets/text_edit/{state,builder}.rs`、`src/text_selection/cursor_range.rs`、epaint 0.36.1 `src/text/cursor.rs` | persistされたcursor/Undoer、focus時の前後feed、h_posとprefer_next_row |

## 公開型と利用できるSignature

以下は型名を省略せず接続を示したsignature要約。記載のないreset/snapshot APIを想定しない。
U1のpublic re-exportによりprivate module配下でも以下の型/methodは外部consumerから到達可能。

| 型 / method | 可視性と所有契約 |
| --- | --- |
| `EguiTextCommandSurfaceHostProjectionEncoder::token(revision: u64, target: impl Into<Vec<u8>>, presentation: EguiTextCommandSurfacePresentation, style: TextCommandSurfaceStyle) -> Result<EguiTextCommandSurfacePresentationToken, serde_json::Error>` | public。hostが公開presentationをencodeし、payloadを復号せず渡す |
| `EguiTextCommandSurfaceHostProjectionLease::new<R: KucRootEffectRouter + 'static>(token, router: R) -> Self` | public。token/routerをmove。`from_router(token, Box<dyn KucRootEffectRouter>)`と`with_*` child leaseもpublic |
| `EguiTextCommandSurfaceRootFactory::new() -> Self` / `retain_with_lease(&self, lease) -> Result<EguiTextCommandSurfaceHostRoot, EguiTextCommandSurfaceRootFactoryError>` | public。root/leaseはClone提供なし。rootはprivate `HostRootProcess`を所有し、そのfieldはconsumerから不可視 |
| `EguiTextCommandSurfaceHostRoot::synchronize_with_lease(&mut self, lease) -> Result<bool, EguiTextCommandSurfaceRootFactoryError>` | public。rootを交換せず新しいleaseをmoveして同期。`synchronize(token)`もpublicだがrouter更新を伴わない |
| `EguiTextCommandSurfaceHostRoot::show(&mut self, ui: &mut egui::Ui) -> Result<EguiTextCommandSurfaceHostRootFrame, EguiTextCommandSurfaceRootFactoryError>` | public。Context引数をconstructorで固定しない。実行Context間の移動が安全という保証ではない |
| `EguiTextCommandSurfaceHostRootFrame::{record,interaction_locator,forward_events_once}` | public。最後は `&self, &mut F`、`F: KucRootEventBatchForwarder`、結果はforwarding receipt/error。frame自身はUI選択snapshotではない |
| `synchronize_with_lease_preserving_state` / `show_output_for_test` / `HostRootFrame::text_scroll_y` | **pub(crate)**。同梱sourceにあっても外部KLEで使えない。snapshotやscroll getterの代用にしない |
| `HostProjectionProvider::{retain_lease,synchronize_lease}(&mut self) -> Result<Self::Lease, HostProjectionProviderError<Self::Error>>` | KLE public、中立coreはassociated type/errorだけ。KUC型やUI stateを追加しない |
| `EguiTextCommandSurfaceEditor<Provider>::new(provider) -> Result<Self, EguiTextCommandSurfaceEditorError<Provider::Error, Infallible>>` | KLE public。`Provider: HostProjectionProvider<Lease = EguiTextCommandSurfaceHostProjectionLease>`。providerを所有 |
| 同editor `show(&mut self, &mut Ui, &mut F)` / `show_with_closed_frame(...)` | public。前者はbinding receipt、後者は `(EguiTextCommandSurfaceHostRootFrame, KucRootBindingReceipt)`。root/providerのmutable getterやdeactivate APIなし |
| `HostProjectionBinding::new(provider)` / `KucRootBinding::new(initial_lease)` | public。前者はproviderとbinding、後者はprivate rootを保持。どちらを使うかは一択で、同一文書に別々のlive rootを二重生成しない |
| `LeaseProvider::new(host: FunctionalEditorHost)` / `editor(&mut self)` | 非公開package内のpublic API。editor生成時のprovider cloneは同じ文書Stateを指す。外のprovider変数をBへ変更してもeditor内のcloneはAのまま |

`EguiTextCommandSurfaceRoot`等のdoc(hidden)低層型がpublicでも、child modelの取得やUI stateを
KLEへ持ち出す接続を採用しない。本案はconsumer-safe HostRoot facade/KLE editorだけを使う。

## 保持Ownership

次は未実装のapp host内構成案。新しい汎用UI、第二の文書store、UI snapshot DTOを作らない。

```text
非公開app host / Workspace session
  +-- 既存TextDocumentRegistry
  |     +-- raw Path A -> FunctionalEditorHost A -> Rc<RefCell<State A>>
  |     +-- raw Path B -> FunctionalEditorHost B -> Rc<RefCell<State B>>
  |          State: 本文/byte selection/revision/EditingHistory/storage/clipboard
  +-- 文書slot表 [workspace identity + raw Path + open generation]
  |     +-- slot A -> EguiTextCommandSurfaceEditor<LeaseProvider>
  |     |              -> HostProjectionBinding { provider A clone, binding }
  |     |                   -> KucRootBinding -> opaque KUC HostRoot A
  |     |                                         -> KUC所有UI state/adapter
  |     +-- slot B -> 同様にprovider B clone / opaque root B
  +-- active slot key / activation epoch / pending outer action
  +-- 文書key・epoch付きone-shot forwarding / evidence correlation
  +-- 一つのegui Context: focus/pointer/IMEなどnative共有状態

active=A: Aだけshow。Bは所有し続けるがshow/入力/通常lease発行をしない。
A -> B -> A: Aのeditor/provider/rootは同一object。再開leaseだけ新しくする。
```

hostはopaqueな値を所有するだけで、その中のcaret geometry、affinity、texture、composition等を
読まない。registry hostのRc cloneは本文storeの複製ではない。slot表は文書keyとopaque editorを
結ぶhost側の接続所有であり、公開core/adapterにregistryやactive pathを持ち込まない [D2,L1-L6]。

slot keyは本文hashやcanonical pathだけにしない。同文面の別raw pathは別文書であり、
workspaceが異なる同pathも固定TextEdit IDでは異なる [F1]。raw Path判定とfile I/Oのcanonicalizeを
混同しない。close/reopenにはopen generationを与え、古いroot/効果/locatorとの再結合を防ぐ。
固定側のclose後のTextEdit persisted state寿命は本調査では確定していないため、close/reopenの
履歴破棄を互換と断言せず、通常のA->B->Aと別caseにする。

### IdentityとRevision

1. 文書slot生成時に一意でstableなroot target/text state IDを割り当て、そのrootの寿命中は固定する。
   search等のhost設定可能なchild IDもslotで分離する。現L4の固定 `kle.storybook.document` /
   `kle.search`は変更候補であり、現コードのまま接続済みとはしない。
2. Aのlease revision列とBの列は別rootなら独立でよい。例: A retain=1/show=2、B retain=1/show=2、
   A resume=3。BのcounterをAに移さず、inactive中にAを1へ巻き戻さない。
3. 同rootへ同値/古い**lease**は `DuplicateLease`。identity変更は新revisionでも `IdentityChanged`。
   plain tokenのequal revisionは同値ならfalse、内容が違えばRevisionConflictであり、leaseと区別 [U2]。
4. host文書revision、projection revision、KUC state revision、root内frame serial、activation epochは
   別物。state revisionは入力なしで変化しない場合があり、activation counterに流用しない。
5. `LeaseProvider` cloneのprojection counterは文書State内で共有される。別cloneの不要なlease発行も
   `latest_projection_revision`を進め、既に生成した効果をstale化する。slotごとに発行責任を一本化する。
   一つのhostに複数live rootを作るspikeにはしない。counter overflowは変更前に型付き拒否する。

### 同一Contextの複数Root

constructorにsingle-root/global singleton制約はなく、値として複数保持できる [U1,U2]。
しかし**別root identity = 別native focus ID**とは限らない。U6のtext responseは
`ui.allocate_exact_size(..., Sense::click_and_drag())`の自動IDで、U3/compositionのchild UIは
rect指定だけ。root identityがそのnative responseのIDへ必ず流れるとは確認できない。
同じ描画slotに交互showすると同じegui IDを再利用する可能性がある。

外側のstable document scope (`Ui::push_id`等)でopaque editor呼出しを包む案はspike候補とする。
これはchild widgetをhostが描くことではないが、scopeだけでIME/pointer capture/全childのIDが
独立するとは断定しない。公開KUCのlocator/入力効果で確認し、KUC内部のresponse/fieldをhostから
読む回避策は使わない。一画面に二root同時表示する案は今回の採用対象でない。

## 固定KatanAとの寿命比較

| state / 操作 | 固定4f6a6287の実source | 文書別root保持 / 再生成との比較 |
| --- | --- | --- |
| 文書identity | F1のIDは `("editor_text_edit", workspace_root?, document_path)`。F2のactivateはraw Path一致 | 同文面別pathを同rootへ束ねない。A->B->AでAのUI選択/Undoerを再び参照する構造に、保持案は近い。本文同値だけで同一UI stateとはしない |
| UI選択 / UI履歴 | TextEditStateをContextのIDへpersist。cursorはCCursorRange、Undoer payloadはcursor+String。document scroll resetから削除しない [E1,F1,F2] | root再生成は現在のKUC interaction stateを失う。保持なら既存stateは残るが、KUCに固定Undoer同等の履歴がある証拠ではない |
| affinity / preferredX | epaint `CCursor::prefer_next_row`、egui `CCursorRange::h_pos`。外部変更cursor clampはindexだけ変更し残りを保持 [F1,E1] | U5はbyte start/end/caret、U6の上下はcurrent rect.xを使う。固定版のh_posと同じ保持契約をこのrootに認定しない。root保持による発現/欠落は実入力対照が必要 |
| focus | TextEditはdoc別ID、入力/前後Undo feedはinteractiveかつそのIDがfocusを持つframeのみ。F2のswitch handler自体に旧TextEditの明示blur処理はない | native Context focusとKUC retained focusedは別。非表示ならshowによるblur同期も進まない。再表示時の古いfocusedからfocus再取得する分岐もある [U6]。保持/再生成ともnative focus安全性を自動保証しない |
| IME | 固定TextEditは `owns_ime_events(id)`を照合し、所有しない場合cursor purposeをSelectionへ戻す [E1] | U5のpolicy/presentation同期はcomposition保持。非表示にしただけでcancelされない。固定側のnative所有処理を、KUC側でも実装済みと読み替えない |
| logical scroll / TOC | raw active path変更時にScrollStateを初期化しsync_overrideのみ保持。TOCはdefault。通常/TOC target、last、echo/mapper/max/anchors等を消す [F2] | rootを保持する場合もhostのswitch resetは必要。Aへ復帰した場合も直前Bとpathが違うためreset対象。同path再選択やload失敗ではresetしない |
| 表示offset | F3は固定 `editor_scroll` ScrollArea。通常は保持stateを使い、Preview sourceの同期条件下だけ `vertical_scroll_offset`を明示。描画結果のoffsetでeditor_yを再更新 | F2の `editor_y=0`だけで次の実viewportが必ずtopになるとは言えない。KUCはroot内scroll_x/yを保持し、再生成は0初期化。どちらが固定の実表示効果に合うかは別のoracleが必要 |
| jump request | 通常はlast更新後に行解決/Center、TOCはTop。無効行でも通常lastは既に更新 [F3] | KUCのtoken/ACKは別の寿命。line 0へのscrollをswitch resetの代用品にしない。source lineとKUC LogicalRowは空行/末尾改行/折返しで同値未証明 [D1] |
| 同path / 失敗 | raw path同一ならscroll resetなし。新規load失敗は旧active保持 [F2] | 同pathに毎回root再生成するのは過剰。失敗で旧rootを消さない。新規mount失敗を既に生じたcoordinatorのmodal/mode効果の成功巻戻しと呼ばない |

「固定側では全UI stateをswitch時にresetする」「文書ごとに全scrollを復元する」のどちらも
sourceからは導けない。**doc別UI cursor/historyと、globalなscroll/TOC resetは混在する寿命**である。

## 保持とResetの公開契約

下表の「なし」はconsumer-safe HostRoot/editor経由で今回確認した0.4.2の範囲を指す。
低層TextSurface/TextAreaに同名操作があるだけでは、opaque rootから呼べるとはしない。

| state | rootを保持した場合 | 公開APIからの制御 / 足りない点 |
| --- | --- | --- |
| byte selection / 本文 | 次leaseのpresentationでhost snapshotへ同期 | 公開 `selection_start/end/value`。論理byte selectionは設定できるが、UI affinity/preferredX/過去stateの復元とは別 |
| focus | retained boolとnative Context focusが残りうる | `TextSurfaceFocusRequest::new(token, false/true)`をpresentationへ設定可能。ただしACKは発行の証拠だけで、actual focus/cancelの証拠ではない。U6では入力処理**後**にnative requestを発行し次回用pendingを残す。切替直前に一回設定すれば同frame入力を封鎖できる契約ではない |
| IME/preedit | synchronizeは保持、inactiveはイベント処理しない | `ime_enabled=false`/readonly/disabled同期はcompositionを消さない [U5]。低層CancelComposition/cancel_ime_compositionは存在するがHostRootに公開cancel/deactivateはない。IME停止済みの成功fallbackにしない |
| drag / pointer anchor | PointerReleaseを受けなければ残る | 低層layout PointerReleaseでanchor消去 [U7]。opaque facadeから直接release/resetするmethodなし。inactive中にreleaseを取り逃すcaseを残す |
| scroll offset / bounds | offset/bounds/last tokenを保持。本文変更時だけbounds無効化 | presentationにabsolute offset/reset flagなし。初期TextSurfaceViewportのscroll_offsetはrootの初期生成後に投影されない [U3,U4]。`scroll_request=None`は要求を外すだけでoffset/last token resetではない |
| scroll要求 / ACK | last token一致は再実行しない。boundsなしなら未消費、解決時は失敗でも先にtoken保存 | 公開token/ACK/Rejectedで識別可能 [U7]。host自身のpending/last lineはresetできるがroot内dedupe stateを消すAPIなし。別activationに一意tokenを使い、late ACKを消費対象にしない必要がある |
| search / floating / context | query/control/closed_selection/context_target/dropdown等が残りうる | 公開presentationのsearch/floating/context_menu=Noneで各modelを外す経路あり。context adapter clearは次show時 [U3,context_menu.rs]。toolbar=Noneもmodel除去。ただし全popup/focus/dragを原子的に消し、必要なUI履歴だけ保存する包括resetではない |
| UI履歴 / snapshot | 現在rootのinteraction stateだけが存続 | HostRootはsnapshot capture/restore/equality/Cloneなし。U7のHistoryRequestはhostへの通知で、L7は中立EditingHistoryへ。root保持をUI Undo履歴の保持・復元APIと呼ばない |
| pending host effect / closed frame | rootをdropしても既に取り出したframe/transportのFnOnceは生存可能 | move/one-shotは二重実行を防ぐが、inactive/旧activationの実行を自動拒否しない。host側の文書key/epoch検査が必要 [U8,L5] |

`focus_request`や`None`投影は実在する部分制御として評価する。一方、「何も公開されていない」
とも「これでswitch reset全体が可能」とも断定しない。安全なdeactivateが公開契約で成立しない
場合はKUC側の不足として親レビューへ戻し、KLEの独自UIやprivate field書換えへ進まない。

## KUC #97を分けて判定する

| 問い | 0.4.2 sourceからの評価 | 実測まで残すもの |
| --- | --- | --- |
| A->B->AでAの現在rootを残せるか | 所有/signature上は可能。snapshotのexport/importを必須とはしない | 同一Context、synchronize後、inactive中の入力安全性、resetすべきstateとの両立 |
| affinity/preferredXはroot保持だけで守れるか | 固定版と対応するfield/移動契約を確認できない。U6のcurrent-X経路はpersistent h_posの証拠にならない | 短行経由の上下移動、折返し境界、対照ケースの実root入力結果 |
| Undo後に古いUI選択stateへ戻れるか | 同じmutable root一個を残すだけでは各履歴pointのUI値を保持しない。既存hostは本文/byte selectionだけをEditingHistoryへ戻す | UI selection snapshot、確定frame feed、同値性、one-shot restore、snapshot再利用。別の公開契約で足りる可能性も検証対象 |
| opaque frame/locatorをsnapshotに使えるか | frameはrecord/event transport、locatorは物理入力継続用。UI選択stateをrestoreするAPIではない | 文書/epochを越えたlocator再利用を拒否する実入力回帰 |
| #97不要/解決か | **未判定**。現在rootの保持でexport不要になる限定ケースと、時間履歴の契約不足を分ける | Issueのlive状態、追加公開契約、実root回帰は未確認。新Issue投稿も行わない |

root保持を試すためだけに#97公開を前提条件にする必要はないが、spikeの成功で#97の全要求を
除去することもない。保持案とsnapshot契約は排他的な二択ではない。

## Inactiveと非同期効果の保護案

以下は**追加が必要なhost接続契約案**で、現L5にある機能ではない。

| 危険 | 現sourceの保護と限界 | spikeで要求する具体的保護 |
| --- | --- | --- |
| Aのlate batchがBへ適用 | routerはAのRcをcaptureするので変数Bへは通常向かわない。ただしAがinactiveでもrevision/projectionが一致すればAを変更できる | route時とFnOnce実行直前の両方でdoc key/open generation/activation epochを確認。拒否時はA/B本文・履歴・selection・dirty・clipboard/FSが全て無変更 |
| A->B->Aの古いbatch | 文書revisionはselection-onlyで変わらない場合がある。新lease発行前なら旧projectionも一致する | root identityとは別のactivation epochを単調更新し、同じAでも旧epochを拒否。overflowは切替前に拒否 |
| late scroll ACK / rejected | 現L7はACKを通知として無視し、workspace token完了を照合しない | tokenをdoc/open generation/activation/request sequenceへ結び、現在pendingとの一致時だけ完了。Bのpendingや再開Aの新要求を旧ACKで消さない。reject/無効行を成功扱いしない |
| 同frameの切替とText/IME/command | U6はRawInput eventsをcloneして読む。one-shotは各batch単位であり二root間の入力排他ではない | 一つのContext frameのowner slotを固定し、一回のRawInputをA/B双方へshowしない。outer switchはframe境界へqueue。入力とswitchの順序を固定source対照で検査し、IME commitを任意に捨てるpolicyは作らない |
| discard/multipass | L2は各showで直ちにforward。最終frameを選んでも先行passの効果が自動rollbackされるわけではない | 全passで同じowner/epoch、host効果の確定一回性を別に検査。source closureやartifactを最終passへ結べても編集の二重確定を見逃さない。足りない場合はtyped failureとして止める |
| inactive focus / IME / drag | showしなければ新しい入力は渡らないが、失われたblur/releaseも届かずretained stateが残る | 公開focus requestの段階差、native IME commitの所属、release後再開を実入力で判定。外側ID scopeだけを安全性証明にしない |

KUC root metadataはrouterの公開 `KucRootEventBatchContext::{root_identity,state_revision,
correlation_fingerprint,text_events,...}`から取得できる。ここを非公開hostが使うのは契約内だが、
opaque transportのpayloadを復号してadapterで文書を選び直すのは不可。
既存EventBatchはroot metadataを落とし、text/search/toolbarへ分類して適用する [L5]。
cross-classの物理時系列がその分類順と一致するとは限らず、同frame回帰で実source効果を照合する。
forward成功やdispatch件数だけでは効果成功にならず、Forwarder error後の再forwardも
AlreadyConsumedになる [U8]。無条件retry/成功への丸めをしない。

### Clipboard Port

`activate_text`が新規生成するhostはclipboard disabled [L6]。
公開 `FunctionalEditorHost::with_system_clipboard(self) -> Self`は同じRc Stateへsystem backendを
設定するため、Opened時にactive hostのcloneへ一度接続する案が取れる。registry本体の本文を
複製する必要はない。ただしactivationごとの再接続はbackend/pending状態を置換しうるので行わない。

KUCの `Paste(_)`入力はそのpayloadを直接挿入せず、ClipboardRequestedとなりhost portから
readする [U6,L6]。AでCopy、BでPaste、A復帰後Cut/Undo/Redoを同じ実OS clipboardで確認する。
read-onlyのCut/Paste拒否、Copy許可、未接続/取得失敗/書込失敗、空文字列を無変更として検査する。
late batchのepoch検査はclipboard/FS flush**前**に必要。既存のSave+clipboard複合write拒否を
弱めない。実clipboard回帰は隔離OS又は全format/item復元・再照合driverで行い、今回実行しない。

## 最小Spike計画

親レビューで採用する最小単位は、**非公開hostの二文書slot + 公開KLE editor + 公開KUC 0.4.2**
の比較入口とする。現sourceの実装は一切開始しない。将来の書込範囲・frozen解除を別途確定する。
KUC private test helper、KLE独自widget/座標計算、UI state DTO、fixture成功値は使わない。

### 準備と実行順

1. 二つの実UTF-8 file A/Bを同一workspaceへ作り、既存registryで開く。同文面/異pathの対照も作る。
   unique root/text/search identityをhostの公開projection入力から発行。slotにはeditor一個だけを保持。
   doc-specific UI scope案も明示し、scopeあり/なしを混同しない。
2. 同じegui Context/実rootでactive slot一個だけshowし、A/Bの公開host状態とframe receiptを記録する。
   KLE `show_with_closed_frame`は一回forward済みなので二度forwardしない。遅延transportの負例は
   公開forwarderが受け取った実transportを保留する別caseで作り、host/private KUC stateを捏造しない。
3. 公開 `KucInteractionLocator::begin_text_focus/begin_text_selection/begin_click`等のopaque継続と
   正規RawInputのkey/text/pointer/IMEを使用。低層apply_actionやcursor/座標のhost直注入はしない。
   rootを触らない間のBの実host効果で、非表示Aの不変を検査する。
4. 下表をstrict assertし、成功した限定case、失敗した契約、観測不能な量を分ける。
   合格期待値を0.4.2の実結果へ書き換えず、固定source効果との不一致を保存する。
5. synthetic入力/制御時刻の契約回帰後、macOS/Windows/Linuxで実native入力/IME/clipboardを回収する。
   それまでは三OS/UI互換、非gap、公開完了としない。検査コマンドは次段で既存Justfile入口を読んで
   決定し、本書作成中にはRust/Cargo/build/testを起動しない。

### 実入力とStrict Assert

| case | 入力と対照 | 必須assert / 実source effect |
| --- | --- | --- |
| A->B->A | AへText入力/方向付き選択、Bへ別入力、A復帰して続けて入力/Undo。保持案と再生成案を同じ入力で比較 | A/Bの実本文、anchor/focus、revision、dirty、Undo/Redo結果が文書別。Aのroot identityは復帰時同一、presentation revisionは増加。BへのA漏洩なし |
| 同文面異path | 同じbytesのA/Bを開きAだけ編集/Undo、workspace別同pathも別case | content hashで統合されず、片側のみ実本文変更。root/child identityと保存先の混同なし |
| preferredX対照 | `abcdef\nx\nabcdef`で全選択からLeft、Right 6回、Downでbyte 8、さらにDownでbyte 15を期待。切替なし / A->B->A / Undoありを分ける | 長い行の希望Xを短い行末へ縮めない。Undoありは本文+byte 8復元後Downでbyte 15。固定TextEdit 0.36.1対照と比較。現在のbyteだけが合っても完全互換にしない |
| 時間履歴 | 初期focus frame後、RawInput時刻10.0から単調、11.0でDown、13.0のfocused idle後 `?`、Command-Z、Down。unfocused idleも対照 | idleのfeed有効性、checkpoint/Redo、本文/選択/dirtyを照合。保持/切替と時間履歴を同じ成功判定にまとめない。実時間sleepなし |
| 折返しaffinity | 固定幅でwrap境界へ実キー移動、選択、A/B切替、戻って上下/Shift移動。固定版と同じ入力・幅・font前提 | 次の実キー入力後のselection/挿入位置を比較し、byte同値でも異なるaffinityを区別。公開観測で識別不能ならassert可能と偽らず観測不足として止める |
| scroll/reset | 長文を実wheelで移動、同path再選択、別path/復帰、load失敗。通常jump/TOC jump、空行/末尾改行/無効行を分離 | 固定handler直後のlogical resetと描画後offsetを別々に採取。sync_override保持、last/target寿命、Center/Top/無効行効果を比較。line 0へ強制scrollする代替禁止 |
| focus/IME | A preedit中に切替、inactive中commit/cancel、B search focus、A復帰、window focus喪失/回復 | 実本文へのcommit一回/所属文書、未確定文字の誤挿入なし、B入力がAへ入らない。focus ACKだけを合格根拠にしない。native三OSは後段 |
| drag/popup | Aでpress/drag継続中切替、Bでrelease、A復帰。検索/toolbar dropdown/context/floating open中も同様 | 次のpointer移動で古いanchorから選択が伸びない。popupが他docの選択に作用しない。正しい残留/閉鎖期待値は固定対照から取得し、全消去を勝手に要求しない |
| pending/late/sameframe | Aの実transportを保留してB切替後実行、Aへ復帰後も実行。旧ACK、switch+Text/IME/toolbar/searchの同frame、discard/multipass | 旧epochは外部I/O前にtyped拒否してA/B不変。現在ownerの入力は一回だけ正しく適用。新pendingを旧ACKで消さず、二重host effect/二root消費なし |
| lease拒否 | 同identityのequal/older lease、別identityのnewer leaseを公開encoderから渡す | 実 `DuplicateLease` / `IdentityChanged` をassert。retained rootの元doc効果を失わない。success/skipへ丸めない |
| clipboard | Aで実Copy、BでPaste、Aへ戻りCut/Undo/Redo。read-only/未接続/空/失敗、late batchを含む | 正しいOS文字列と実本文/selection/history/dirty、外部I/Oなし拒否。Fake clipboardやPaste event payloadだけの結果で実port接続を証明しない |

スクロール等の内部量が公開recordに出ない場合、hostがKUCを覗いて検査を作らない。
KUC所有の検査/証跡契約又は実入力後の公開意味効果で厳格に観測できるかを先に確定する。
動画/SSは補助であり、期待値や実source効果の代用にしない。

### Artifact Correlation

各run/stageに `(source HEAD + 作業ツリーdigest, KUC版/checksum, 固定KatanA SHA,
OS/profile, workspace/doc key, open generation, activation epoch, root identity,
文書before/after revision, presentation revision, state revision, input sequence,
pass/final-pass識別, stage ID)`を結ぶ。値の意味を混ぜず、inactive rootには架空frameを作らない。

KLE binding receiptの `root_identity/presentation_revision/state_revision/record_hash/
paint_plan_hash/accessibility_snapshot_hash/correlation_fingerprint/event_batch_fingerprint/
event_cardinality/consumed_once`と、同じshowで得たclosed frame recordを照合する [L2,U9]。
本文変更が描画後のforwardで起きるため、描画frameとafter文書状態を同時点と偽らず、
次lease/次確定frameへの連結も記録する。

`storybook-artifacts`有効時の
`OpaqueRootArtifactReceiptWriter::write(&frame, output_dir, stage_id)`はpublicだが
`OpaqueRootArtifactReceipt::artifact()/motion_semantics()`はpub(crate)、consumer getterはstage_idのみ。
hostで中身を解釈せず、同一frameをwriterへ渡してstage/closed recordと結び、KUC側検証器へ
opaque receiptを渡す。KLE artifact便宜methodはwrite後forwardであり、forward失敗時に
画像が既に存在しうる。artifact存在やone-shot receiptだけでhost効果成功としない。

correlationは意味的UI stateの同値性でもactivation nonceでもない。root state revisionが同じでも
複数frameを描けるので、それだけで一回性を判定しない。locator継続にはroot/frame serial検査が
ある一方、非表示中にAのserialが進まなければ古い継続がdoc再開で無効になるとは限らない [U9]。
hostは切替で旧継続を破棄し、再開後の新確定frameから入力要求を取り直す。

## 選択肢比較と残不足

| 案 | 有利な点 | 不足 / 判断 |
| --- | --- | --- |
| switch毎にprovider/editor/root再生成 | root内IME/drag/token/popupをまとめて捨てやすい | native Contextと既出transportは別寿命。Aの現在UI state喪失、固定doc別UI履歴との差。唯一案にしない |
| 文書別provider/editor/root保持、activeのみshow | 現在UI stateのexport/import不要、document-local revisionを同rootへ自然に接続 | inactive transientとresetを分離できるか未検証。**最小spikeの比較対象**であって採用確定ではない |
| 同一rootのprovider.hostだけ切替 | object数を減らせる | editor内provider clone、固定identity、revision衝突、interaction混在。global counterだけでは直らず現契約のまま採用不可 |
| 文書別root保持 + 公開transient reset / opaque履歴契約 | 文書寿命とactive/frame/履歴point寿命を分けられる可能性 | 必要なreset集合と追加公開契約は実入力で確定。#97又は別契約の要否を親レビューへ戻す |

| 優先度 | 根拠不足 / 残不足 | 判断を進める最小証拠 | 今回の状態 |
| --- | --- | --- | --- |
| P1 | retentionを完全なUI履歴復元とする根拠なし [U4-U7,L7] | preferredX/affinity/Undo対照、公開UI snapshot等の実契約 | 未実測。#97不要/解決を宣言しない |
| P1 | inactive IME/drag/focusの安全な停止と再開 [U5-U7] | 実root切替入力、native三OS、必要ならKUC所有deactivate契約 | facadeに包括APIなし。実装採用前gate |
| P1 | logical resetと実viewport offsetの同値性 [F2,F3,U4] | 固定sourceのhandler効果と実描画結果、KUC側の公開観測 | line 0代替/全scroll復元とも未採用 |
| P1 | active epoch / late ACK / pending / multipass [L5,U8] | 実transportと実host effectを使う拒否/一回性回帰 | 現revision検査だけでは不足 |
| P1 | native Context identity分離 [U6] | document scope付きA/B同一Context、focus/search/IMEの実効果 | root identityだけでは未証明 |
| P1 | 新規registry文書clipboard / artifact結合 [L6,U9] | 実OS port、同showのclosed frame/receipt/実文書効果 | 接続候補のみ。実I/O/媒体未採取 |
| P2 | close/reopen/workspace切替でのUI履歴寿命・root資源上限 | 固定close pathの限定調査、実使用量と破棄後の所有確認 | A->B->Aとは別。LRU evictionで保持DoDを黙って削らない |
| P2 | KUC LogicalRowとsource lineの対応 | 空行/末尾改行/折返しを含むplatform layout契約回帰 | 既存D1の不足を維持 |

根拠がある最小提案は「保持案を再生成案と同条件で比較するspike」である。
公開APIだけでは安全なtransient reset又は必要な観測を構成できないと判明したcaseは、
不足として親レビューへ返す。独自汎用UI、private accessor、byte/座標の推測補完、
品質gate緩和、unsupportedの成功fallbackで合格にしない。

## 読取Snapshotと引渡し

以下は2026-10-22 10:27 JST時点のSHA-256。既存未コミットsourceを参照したため、
親レビュー前にHEADだけでなくこれらのdigestも再確認する。既存workerの変更を凍結解除しない。

| KLE相対path | SHA-256 |
| --- | --- |
| `docs/v0-1-0-workspace-navigation-coordinator-design.md` | `c0d8981069a48ca1d8b6cb909839c97838049d16710837bcd016f941fbb1e5d3` |
| `docs/v0-1-0-functional-storybook-host-design.md` | `a3a2fa3b1e6825b95e27e47613c3cb2bdfc7eea9630a3a96f3ce411cdede0f11` |
| `crates/katana-language-editor-egui/src/host_projection_provider.rs` | `3639a39ad26de277a19e944223e72d5c058e34d17b7bf3e638b09a915b4e0648` |
| `crates/katana-language-editor-egui/src/kuc_root_binding.rs` | `37e6f316203205335ed2158e89ab62ce49f1fe7da01f8dc0184a49802a195a31` |
| `crates/katana-language-editor-egui/src/root_editor.rs` | `aa5e7a9784a00080c15c86e33d4724cf7604b24a371bb6ad3fe14939ca9539be` |
| `tools/kle-storybook-host/src/provider.rs` | `ace728f9af827a384dc4ffe2d228459bcc88812cebaea0926e05c0eb3b145545` |
| `tools/kle-storybook-host/src/projection.rs` | `d0d95ca969353c71cd85fff7b4cbaeae0501dc360f34fef9f6960e856992c87a` |
| `tools/kle-storybook-host/src/host.rs` | `add736c4c7d06eca098a8a4561f5a97d356cfcc8cd7760b048d86b142f3b93bd` |
| `tools/kle-storybook-host/src/effects.rs` | `3c363d3243920981937362349910181fe720d5af92f9cd3e058d94624a99ce62` |
| `tools/kle-storybook-host/src/text_document_registry.rs` | `4f49e3e0bdf9d92c2b5579ce525c76989dada45b67dafb89dfbda0e5b48f0058` |
| `tools/kle-storybook-host/src/event_batch.rs` | `bcca964e90634523f8716649fe86d7f8c152a1b091c6ae77f33fdebb03ef1a57` |
| `tools/kle-storybook-host/src/history_effects.rs` | `145fb2e694c0425a271b88c697244f35d5a5ab35aa34ecd31e0425a881c8eb5e` |

| 調査DoD | 証跡 / 状態 |
| --- | --- |
| 具体型/constructor/method可視性 | 本書「公開型と利用できるSignature」とU1/U2/U9。source読取済み、compile検査なし |
| 保持ownership / 固定寿命比較 | 本書diagram、Identity、固定KatanA比較、Reset表。実装なし |
| 最小spike / 実入力 / strict assert / 実source effect | 本書spike表。計画作成済み、全case未実行 |
| 根拠不足 / 残不足 | 本書P1/P2表。未実測を合格へ変更していない |
| 書込境界確認 | 上記12ファイルのSHA-256を執筆後に再取得し全件一致。本書は新規未追跡ファイルで、既存差分をcommit/stashせず保持 |
| 引渡し | 親は実現性調査をレビュー済み。保持方式やspike実装の採用は未決定であり、三OS/UI/非gap/公開完了の証拠ではない |

今回の書込許可は本書一件に限定されるため、global終了hook台帳を含む他ファイルは更新しない。
session `01a16133-5c17-77d1-ab02-7ea7b127f282`、cwdは本書冒頭のKLE root。
調査・文書化と、次段の実装/実入力検証を混ぜずに引き渡す。
