# 文書タブグループ操作と保存の採用設計

親は固定原典と現hostの所有境界を確認し、独立reviewのP0-P3なしを読了して本I2設計を採用した。2026-10-22のSOURCE FREEZEはcontroller41689のactual4/KRR own-yield/postflight0回収後に解除済み。これからbounded実装・実検証を行う。本文の設計時点の未実装表記は履歴として保持し、I3-I6・KUC UI・公開完了とは区別する。

---

# I2 Lifecycle → SAVE 限定設計

結論: 既存WorkspaceNavigationCoordinatorの単一registryをそのまま使い、caller所有groupsとI1保存contextの借用bundleを受ける公開host入口を1つ追加する。既存modelを1回呼んだ後、unknown/空/no-opも含め必ず既存AppGroupStore::saveを1回呼ぶ。SOURCE GLOBAL FREEZE中の設計のみで、実装・検証許可やI1検査成功を意味しない。

## 1. 最小の型・所有点

以下は実装候補signatureであり、実sourceには未追加。公開先はnonpublished kle-storybook-hostだけ。core/KUC APIではない。

```rust
pub enum GroupLifecycleAction {
    Rename { id: String, name: String },
    Recolor { id: String, color_hex: String },
    Ungroup { id: String },
    RemoveMember { path: PathBuf },
    ToggleCollapse { id: String },
    Close { id: String },
}

pub struct GroupLifecycleSave<'a> {
    pub groups: &'a mut TextTabGroups,
    pub store: &'a AppGroupStore,
    pub documents: &'a mut CallerOwnedDocuments,
    pub workspace: &'a WorkspaceSaveInput,
    pub settings_save_error: &'a mut Option<String>,
}

impl WorkspaceNavigationCoordinator {
    pub fn apply_group_lifecycle(
        &mut self,
        action: GroupLifecycleAction,
        save: GroupLifecycleSave<'_>,
    ) -> Result<WorkspaceSaveReport, DocumentAdmissionError>;
}
```

- navigationが既に所有する`self.registry`を唯一の文書列とする。registry移設、新規registry、groupsの二重保持、navigationの新field/Default変更は不要。callerは当該workspaceに対応する唯一のgroupsを所有し、既存I1のstore/documents/workspace/error slotも所有する。
- bundleは1回の呼出し中だけの借用。`self`とcaller所有値は別所有物であり、registryへの可変借用を外へ公開しない。`documents`の完全性・権威性・排他所有、数値保証の起点がcaller Value以降というI1/P3契約を継承する。load/新settings型/移行は追加しない。
- 入口はprivate helper `apply_group_model(&mut self, action, groups: &mut TextTabGroups)`を直呼びする。helperはenumをmatchし、下表の既存methodへ委譲するだけ。members/active/recent/pin/cleanup規則を再実装しない。
- model借用を終えたら、同じgroupsを`&*save.groups`として再借用し、既存`save.store.save(&self.registry, &*save.groups, save.documents, save.workspace, save.settings_save_error)`を1回直呼びしてResultをそのまま返す。helper側へ渡す時は`&mut *save.groups`として再借用する。
- Fn/port/callback、Rc/RefCellの新state、clock、open/本文engine/UI/KUC stateを追加しない。SAVE途中にmodel/navigationを呼び戻す入口は作らない。同期call中はcallerへ制御を返さず、snapshotは変更後の同一registryからI1が取得する。

想定する将来差分はnavigation rootのchild module宣言とreexport、`workspace_navigation_coordinator/group_lifecycle.rs`、必要なら同dirのtypes/test子file、lib.rsの最小exportだけ。現navigation rootは167行なのでmodel/IO処理をrootへ詰め込まない。既存groups/I1/toolingは変更せず、fn30/file200を維持する。これは親review後に別途承認する実装範囲案であり、今回の編集許可ではない。

## 2. 一意の処理順とerror契約

| Action → 既存model | literal順序・no-op条件 | 変えないもの |
| --- | --- | --- |
| Rename → groups.rename | FIRST id一致のnameを入力のまま置換 → 必ずSAVE。unknown/同名でもSAVE | SECOND同id、他field、文書列/active/pin/recent。trim/空名拒否/demo禁止を足さない |
| Recolor → groups.recolor | FIRST id一致のcolor_hexを入力のまま置換 → 必ずSAVE。unknown/同色でもSAVE | 他field/SECOND/registry。色検証/正規化/demo禁止を足さない |
| Ungroup → groups.ungroup | id一致groupを全件除去 → 必ずSAVE。unknownでもSAVE | 全文書/active/pin/recent、他id group(空/ghost含む)。文書を閉じない |
| RemoveMember → groups.remove_member | Path.to_string_lossyで全groupから全一致member除去 → 全EMPTY除去 → 必ずSAVE。対象不在でも既存EMPTY除去/SAVE | open集合によるCLEANUPはしない。他member/元順、registry/pin/recent。canonicalizeしない |
| ToggleCollapse → groups.toggle_collapse | FIRST id一致collapsedを反転 → true化した時だけ既存active調整 → 必ずSAVE。unknown/空/展開時もSAVE | 他group、文書順/pin/recent。確定bool入力に変えず既存toggle契約を保つ |
| Close → groups.close_group | FIRST members取得 → 非空時だけ文書を元列順でclose/recent追加/keep/active選択 → 全id一致group除去 → 必ずSAVE。unknown/空FIRSTでも外側SAVE | 他id groupのmember/空groupは掃除しない。本文save/dirty確認/pin拒否を足さない |

EMPTYはmembers空groupの除去だけ。CLEANUPはopen集合にないmemberを消した後EMPTYであり、I2 adapterが一律に呼んではならない。rename/recolor/collapseもdemo idを拒否しない。UI capability判定の新規導入はI2範囲外。

- collapse true化時: raw activeがNoneなら参照index0。参照がない/当該group外ならactive不変。当該group内なら元文書列の最初のgroup外index、外がなければNone。展開時はactiveを復元しない。helper内returnはadapter全体のreturnにしない。
- close: FIRST membersのlossy一致文書を元列順で閉じ、各(path,pin)をrecentへ追加する。満杯ならfrontを1個popしてbackへpush、上限10、dedupしない。keepを代入後、旧active PathがkeepにあればFIRST同値、なければkeep末尾、keep空ならNone。FIRST groupが空なら文書/active/recentを一切触らず、同id全groupだけ消す。
- pinned/dirty/readonlyの本文もclose対象になる。本文FSを保存せず、dirty確認UIも呼ばない。pin値はrecentへ記録するだけで、sort/unpinしない。閉じていない文書のhost/Rc/編集状態を作り直さない。
- navigationのview_modes/search_modal_open/scroll_to_lineはI2で更新しない。select_filename/activate_text/set_active_view_modeを経由しない。active_path/active_hostは既存registry由来に変わり、active_view_modeは既存getterが新activeから導出する。sidecarの追加cleanupやscroll補正は原典group handlerにないので足さない。
- modelはunitを返す。model no-op/unknown/空/dirty/pinでSAVEを省略しない。1回の入口あたりstore.save直呼び1回、settings試行もI1が1回行う。保存成功だけを条件にmodelを確定する方式ではない。
- IO失敗はI1がOk(report内Failed)として後段保存先へ継続する。I2はreportをそのまま返し、groups/registry/recent/activeをrollbackせず、再SAVE/retryもしない。settings error clearはI1のsettings成功時だけ。
- 既存storeの防御的DocumentAdmissionErrorはそのままErrで返す。callerは受付済みCallerOwnedDocumentsを供給するため通常到達しないが、model後のstore呼出しでErrになってもmodelを戻さない。I2独自のValue再構築/事前検査で操作やSAVE callを飛ばさない。

## 3. Literal実FS回帰matrix (将来のnative Rust定義、今回は未実行)

各行は独立した実tempdirと実file-backed navigationを使う。A/B/C/Dはfixtureが生成する実絶対Path、`pA`等はそのdisplay文字列。無指定の文書pin/dirtyはfalse、groupはname=id/color_hex="#112233"/collapsed=false、SECONDと明記した第2要素のnameは"SECOND"とする。g1/g2はid=gの別要素を表す。期待値は下表の元列/値を手書きし、production model/transformをoracleに使わない。全groupの5fieldとVec順を保存前後/実V2で比較する。

共通settings/globalは採用済みv2の完全文書fixtureを各test supportへ置き、既存実FS全文とcaller Valueの一致を検査する。I1 private test moduleやregistry::testsのpub(super) helperはimportしない。navigation子孫testから`nav.registry`の既存public methodとcrate State APIを使い、registryのprivate records/activeへ兄弟アクセスしない。

| ID | 入力とoperation | 手書き期待 (全行で変更後snapshot→実SAVEを確認) |
| --- | --- | --- |
| L1 | docs[A,B,C],active1、g1(name="N",color="raw",false,[pA]),g2(idもg,name="SECOND",[pB]),h(empty)。Rename(g," ") | FIRST名だけ" "。SECOND/h保持、docs順/active1/pin/recent不変。V2 groupsの全5field同値。Recolor(g,"not-a-color")はFIRST色だけ変える別case |
| L2 | L1でunknown rename/recolor、同名/同色、id demoのrename/recolor | unknown/同値でもSettingsSerialize/SettingsWrite各1、V2Write1。demoもFIRST更新。demo扱い/空名/色の新規拒否なし |
| L3 | docs[A,B,C],active1、g1[pA],g2同id[pB],h[],k[ghost]。Ungroup(g) | groups=[h[],k[ghost]]、docs全件/active1/pin/recent不変。unknownではgroups全件不変だがSAVE。Ungroup(demo)も同規則 |
| L4 | g[pA,pA,pB],h[pA],empty[],k[ghost]。RemoveMember(A) | groups=[g[pB],k[ghost]]。Aの文書/pinは残る、h/emptyのみ除去。RemoveMember(unknown)なら元g/h/k保持・emptyだけ除去。open集合cleanupを足すとkが消える反例 |
| L5 | docs[A,B,C],active1(B)、g(false,[pA,pB])、同idSECOND(collapsed=false,[pC])。Toggle(g) | FIRST=true、SECOND=false、active2(C)、docs順/pin/recent不変。次のToggle(g)でFIRST=false・active2のまま。activeが既にCならtrue化でも2のまま |
| L6 | docs[A,B],active1、g(false,[pA,pB])。Toggle(g)→Toggle(g) | true化でactive=None、展開後もNone。別caseでNone active+g(false,[pA])を操作するとindex0=Aを調べactive1(B)。empty/missing/非member/空registryのno-opでもSAVE |
| L7 | docs[A(true,dirty),B(false),C(true),D(false)],active3(D)。g[pA,pC,pD],h[pA,ghost],oldempty[]。recent=[q0..q8] | Close(g)でdocs=[B],active0、gだけ除去、h/oldemptyは残す。recent=[q2,q3,q4,q5,q6,q7,q8,(A,true),(C,true),(D,false)]。本文A/B/C/D disk bytes全て不変、dirty確認なし |
| L8 | docs[A,B,C],active1、FIRST g[],SECOND同id[pA],h[pB]。Close(g) | groups=[h[pB]]、docs全件/active1/recent不変。FIRST非空[pA]、SECOND[pB]なら閉じるのはAだけ、同id両方削除、B/Cはkeep |
| L9 | Close未知id / 空registry / 全文書members / active keep内(B) / active None | unknownは全model不変でもSAVE。全closeはdocs[]/activeNone。Bがkeepにあればその新index、old active消滅/Noneならkeep末尾。Noneは既存collapse-allで到達させる。raw範囲外/同値文書重複のmodel回帰は既存registry子孫側の証拠と区別 |
| L10 | L1-L9各action後にsettings実directory衝突 | model mutation→SettingsWrite Failed→Global/V2実write成功。変更後groups/active/pinを実V2で比較。recent/dirty/host変更をrollbackせず、後段成功でsettings errorを消さない。復旧後の次action成功でsettings error clear |
| L11 | 各action×global衝突/V2衝突/no workspace/temp/global未登録 | I1の既存save分岐を実IOで通す。global失敗でもV2へ、V2失敗でもsettings/globalは保持。no workspace/tempはsettingsだけ、未登録はglobal不変でV2保存。全分岐でmodel変更は残る |
| L12 | public apply_group_lifecycle入口とnavigationの既存active getters | 同一registryのsnapshot/生存host Rc/本文履歴selection/saved/pending/projection revision/recent(操作で変わる分以外)を比較。navigation sidecar3種は前後不変。閉じたhostは事前Rc cloneで本文未saveを確認し、再openしない |

L7のq0..q8は実fixture Path/pin tupleの略号で、q4だけpin=true、他はfalseとして9件を各tupleで列挙する。Close後settings.open_tabs=[pB]/active_tab_idx=0、V2.tabs=[(pB,false)]/active_path=pB、groups=[h[pA,ghost],oldempty[]]を手書き期待にする。公開activate/force_close/toggle_pinでrecentをseedする。L6/L9の非空None activeは既存collapse-allで作る。fixture準備時の操作/SAVEは被検操作のbaseline取得より前に終える。duplicate group/memberはcallerのTextTabGroups::newで構成でき、第二registryやproduction setterは不要。

各actionにつき、既存reportのSettingsSerializeを1件だけ含むこと、成功時全stage順と失敗/skip理由、実file read-backを結合する。FS mtimeや架空callback traceだけで順序/回数合格にしない。設定の許可3leaf以外はcaller Valueと独立maskで比較する。I1のraw wire/key/Serialize Err防御branchを再設計・fake実行しない。

### L7 fixture準備補記

recent9件はdocs本体の準備より先に、実q0..q8 fileを1件ずつ公開activateで開き、q4だけtoggle_pinしてforce_closeする。各close直前のpinとclose後のrecent全tupleを確認し、[q0(false),q1(false),q2(false),q3(false),q4(true),q5(false),q6(false),q7(false),q8(false)]を得る。その後docs A/B/C/Dを開き、recentを追加するcloseを挟まない。

非contiguous pinsはA/Cだけtoggle_pinすると列がA,C,B,Dにsortされるため、その方法を使わない。元列A,B,C,DからA/B/Cを順にpinし、列A,B,C,D・pins[true,true,true,false]を確認する。fixture専用の空TextTabGroupsで`empty_groups.prepare_add("missing", vec![B.clone()], &mut nav.registry)`を呼び、戻り値が空であること、列A,B,C,D・pins[true,false,true,false]を独立assertする。missing groupへのprepare_addでもBだけunsorted unpinされる既存公開APIを利用し、modelの再実装/private Record操作は行わない。被検groupsのg/h/oldemptyとは別の空groupsなのでそのmembersを変更しない。最後にAをdirty化、Dをactiveにして全baselineを取得する。

根拠は現host `text_document_registry/pin.rs:8-18`(toggle後stable pin sort)、`text_document_registry/groups/preparation.rs:31-47,58-67`(group検索より先にunpin、sortなし)。この準備呼出しはI2被検operationでもI4 open実装でもなく、L7 fixtureだけに限定する。

## 4. Exact source

固定原典はKatanA `4f6a6287c650a38633c7baeb544a92e739c68567`。下記Git objectをreadonlyで直接読んだ。`UI/`=crates/katana-ui/src/。

| 固定path:inclusive span | 根拠 / blob |
| --- | --- |
| UI/app/action/process_groups.rs:111-121,123-147 | remove/rename/recolorのmutation→無条件save。blob 6d87bc8948d08b1fab6571680923f26bbef70e42 |
| UI/app/action/process_group_lifecycle.rs:5-50 | FIRST members/元列recent/active/全id除去/save。blob 7eb79f7839ae9528b4e0f5790469efb5a8d97c4a |
| 同:52-88 | toggleとcollapse時active規則/save。同blob |
| UI/app/action/dispatch_tertiary.rs:93-111 | ungroup全id除去→save、inline clearは独立action。blob 47f438c1b4de46ecc99319e37475a864bbed554a |

現host根拠は`tools/kle-storybook-host/src/`以下。source読取hashはreport.mdに記録する。

| path:inclusive span | 接続根拠 |
| --- | --- |
| workspace_navigation_coordinator.rs:33-40,83-116,118-145 | 唯一のprivate registry、active getters/既存navigation処理。I2はselect/activateを経由しない |
| workspace_group_store/mod.rs:19-23,39-73 | 現WorkspaceSaveInput、save(&TextDocumentRegistry,...)->Result<Report,AdmissionError>、同registry snapshot/保存順 |
| workspace_group_store/documents.rs:17-34,45-77 | caller Value契約、shape済documents、許可leafだけ更新 |
| workspace_group_store/persistence.rs:10-122 | 現settings/global/session保存、error slot更新、段階継続/防御branch。I2は変更しない |
| text_document_registry/groups/edit.rs:3-15; membership.rs:4-18 | FIRST rename/recolor、全member/EMPTY、全id削除。saveなし |
| text_document_registry/groups/collapse.rs:4-37; close.rs:4-50 | 実modelのtoggle/active、FIRST close/keep/recent/全id削除。saveなし |
| text_document_registry/recently_closed.rs:5-27 | 実recent max10/front pop/back push |

## 5. 未完・受渡し条件

最新の親通知ではSOURCE FREEZE RELEASED。ただし本担当はartifact onlyのままであり、親review/独立review後の別送bounded実装許可を受けてからI2を実装する。今回は型成立/実FS/Lintを検証していない。親のcandidate-v3/prepare33805/全hosttest/strict Clippyの進行や成功を本設計の証拠にしない。

I3 reorder/checksum-skip/metricは明示範囲外・未完。I4 open、I5 inline/clock/意味的KUC配送、I6 load/実app adapter/任意精度rawも未実装のまま。既存I1修復の正しさ、17FS定義の実行成功、全host受入も本書では未認定。
