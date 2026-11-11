# 文書タブ並べ替え保存処理: 採用設計

2026-10-22、親が下記v2全文・v1のJ1-J13・独立reviewを確認し採用した。設計時点の未実装表記は履歴であり、実装/検査/公開成功を意味しない。

独立P2も採用: CaptureLayerは実event metadataのfield名集合を保存し、全Ok caseで厳密に`{message, metric}`と比較する。余分なfieldを許さない。typed receiptは実emitの代替にしない。KRR renderer/cacheやKUC UIは実装しない。

---

# I3 v2: 実DEBUG emit → CLEANUP → SAVE

結論: P1を採用し、receiptだけを原典emitの代替にするv1案を撤回する。既存modelのOk直後に本物の`tracing::debug!`を1回実行し、その後に既存CLEANUP/SAVEを各1回呼ぶbounded host glueを設計する。実装・依存変更・テスト実行は今回は行わない。

## 正本と修正範囲

`design.md`/`report.md`/`handoff.sha256`はv1として不変保存する。v2はmetric transport、依存、観測oracleを置換する。v1のJ1-J13の具体的な手書きmodel/保存値とfixture条件は引き継ぎ、本書の実event条件を追加する。矛盾時は本書を優先する。

[/] P1: buffered typed receiptは、その場の実tracing emissionではない。禁止例は「receiptを返したのでemit済みとする」。採用例は「model Ok後に実debug macroを実行し、receiptは補助情報として返す」。新logger依存不要というv1結論も取り下げる。

固定原典は`4f6a6287c650a38633c7baeb544a92e739c68567`。`crates/katana-ui/src/preview_pane/diagram_cache/metrics.rs:47-52`の全文を直接確認し、`emit_tab_switch_skipped`は次の実emitを行うと確定した。metric文字列は同:21。checksum計算、cache変更、counter加算、renderer呼出しはこの関数にはないが、**実emitはある**。

```rust
tracing::debug!(
    metric = DiagramCacheMetric::SkippedByTabSwitch.as_str(),
    "diagram svg cache"
);
```

`app/action/process_reorder.rs:17-19`はmodel→metric hook→cleanup→save、`preview_pane/diagram_cache/store.rs:122-124`は上記emitへの委譲。原典がtracingのsubscriber/filterに従う点も維持する。macro呼出し1回と、任意のproduction subscriberへの配送保証とは区別する。

## 最小型・所有

新提案signatureはv1から変更しない。

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentReorderDiagnostic {
    TabMoveChecksumSkipDeclared,
}
impl DocumentReorderDiagnostic {
    pub fn metric_name(self) -> &'static str;
    pub fn message(self) -> &'static str;
    pub fn scope(self) -> &'static str;
}
#[derive(Debug)]
pub struct DocumentReorderReport {
    pub model_outcome: TextReorderOutcome,
    pub diagnostic: DocumentReorderDiagnostic,
    pub persistence: Result<WorkspaceSaveReport, DocumentAdmissionError>,
}
impl WorkspaceNavigationCoordinator {
    pub fn apply_document_reorder(
        &mut self,
        from: usize,
        to: usize,
        new_group_id: Option<Option<String>>,
        save: GroupLifecycleSave<'_>,
    ) -> Result<DocumentReorderReport, TextReorderError>;
}
```

receipt getterのliteralは順に`diagram_cache_skipped_by_tab_switch`、`diagram svg cache`、`host_reorder_glue_only`。scopeは原典eventの追加fieldではなく補助返却値だけ。receiptはemit callを通った経路の補助情報で、sinkで観測済み/DEBUG有効/renderer未実行を保証する型にはしない。

同じ`self.registry`と既存`GroupLifecycleSave`を再利用する。groupsをmodelへ可変再借用し、その借用終了後にcleanupへ再借用、SAVEへ共有再借用する。新registry/nav field/borrowbundle再設計/Observer/callback portは不要。production loggingはnonpublished host自身の責務で、core/KUCへ移さない。

## Exact順序とdomain

1. `save.groups.reorder_document(&mut self.registry, from, to, new_group_id)?`を1回。三値intentをflattenしない。
2. 同じruntime入口で次の実macroを1回実行する。report構築時/return後/SAVE内へ移動しない。
3. 補助diagnosticを1個構築する。
4. `save.groups.cleanup_empty_groups(&self.registry)`を1回。
5. 既存`save.store.save(&self.registry, &*save.groups, save.documents, save.workspace, save.settings_save_error)`を1回。Resultをそのままreport.persistenceへ保持する。

```rust
tracing::debug!(
    metric = "diagram_cache_skipped_by_tab_switch",
    "diagram svg cache"
);
```

新`workspace_navigation_coordinator/group_reorder.rs`に置き、targetは指定せず実際の`module_path!()`、すなわち`kle_storybook_host::workspace_navigation_coordinator::group_reorder`とする。`katana_ui`など他crateの偽targetを名乗らない。原典と同じDEBUG/metric/messageを維持し、原典にないkind/content_checksum/success fieldを追加しない。wrapper/caller/SAVE側で同じeventを再emitしない。

| model結果 | 実emit / CLEANUP / SAVE |
| --- | --- |
| MoveProcessed | 各1回。adjacent 0→1も含む |
| SamePositionProcessed | 各1回。pin stable sort/三値group処理は既存model |
| DemoMoveSkipped | 各1回。helperのskipはouter tailを止めない |
| InvalidDifferentPositionSkipped | 各1回。空0→1/MAX→0も同じ |
| InvalidSamePosition { from, to, len } | 全て0。receipt/reportなし、モデル/ghost/空group/設定/error slot/実FS不変 |

固定原典の同位置範囲外は直接index panicでtail未到達。現hostのtyped Errは正規UI domain `from<len && to<=len` 外での意図的差であり、全入力完全互換とは称さない。

SAVEのErrを`?`で返してoutcome/receiptを消さない。防御AdmissionErrもnested Resultのまま保持する。Ok内stage Failedを含め、IO/serialize失敗でmodel/cleanup/pin/activeをrollback/retryしない。AdmissionErrの人工的な不正型やfake FSを作らず、通常型では非到達であることと伝播をsource確認する。

CLEANUPは既存のopen lossy集合retain→空group除去。model前や保存成功後へ移さない。recent、Rc/本文/履歴/selection/dirty/readonly/revisions、nav sidecarは保存対象の既存変更以外保持し、close/open/本文saveをしない。I1内部settings→global→V2順序も変更しない。

## 依存の最小案と公開更新工程

これは将来のmanifest差分案であり、本作業ではmanifest/lockを編集しない。

```toml
# root [workspace.dependencies] への将来追加
tracing = { version = "0.1.44", default-features = false, features = ["std"] }
tracing-subscriber = { version = "0.3.23", default-features = false, features = ["registry", "std"] }

# tools/kle-storybook-host/Cargo.toml の将来追加
[dependencies]
tracing.workspace = true

[dev-dependencies]
tracing-subscriber.workspace = true
```

既存dependencies節へ1行追加する意味で、節全体の置換ではない。runtimeはtracingのみ、subscriberはhost dev-only。attributes/log/log-always/ANSI/fmt/json/env-filter/timeは本案に不要。直接tracing-core依存も不要。既存依存とのfeature unionは残るため、default-features=falseでworkspace全体のlog/attributesを無効化できるとは主張しない。

2026-10-22観測時の公式公開情報とローカルregistry sparse index/Cargo.tomlはtracing 0.1.44、tracing-subscriber 0.3.23で一致し、両index末尾候補はnon-yanked、両manifestのrust-versionは1.65.0。workspace MSRV 1.95.0を超えない。subscriberのtracing-core ^0.1.35、tracingの^0.1.36は現lock 0.1.36と互換。現lockのtracingは既に0.1.44である。

一次資料: [tracing 0.1.44](https://docs.rs/crate/tracing/0.1.44)、[tracing-subscriber 0.3.23](https://docs.rs/crate/tracing-subscriber/0.3.23)。featureの一次根拠はローカルregistryの両Cargo.toml、具体的な観測path/checksumはreport-v2.mdに固定する。これは現時点の候補評価で、未実行の依存解決/推移MSRV/コンパイル成功を意味しない。

- [ ] 実装許可後に直接依存とdev依存を追加し、公開registryの当日最新互換・yank状態/lock変更と推移依存のMSRVを確認する。新dev依存のsharded-slab/thread_local等は実解決後に記録する。
- [ ] feature unionでmax_level/release_max_levelがDEBUGをcompile-outしないことを確認し、実capture陽性を必須にする。失敗をreceipt/feature緩和/無条件successで隠さない。
- [ ] release依存更新工程にこの直接依存追加、推移/lock監査、既存品質ゲート維持を記録し、全host/strict Clippyをsource writer終了後に実行する。ゲートを下げない。

## 本物subscriberによる自動oracle

将来unit/native testは`tracing_subscriber::registry().with(CaptureLayer).with(LevelFilter::DEBUG)`と`tracing::subscriber::with_default(subscriber, || nav.apply_document_reorder(...))`を使う。scoped/thread-localなのでglobal subscriber初期化・環境変数変更をしない。registry/dispatcher/filterは実ライブラリを使用し、テストのCaptureLayerは標準`Layer::on_event`/`Visit`で実eventを収集するだけ。独自Subscriber/logging framework、fakeObserver、production callback APIは作らない。

CaptureLayerは所有した保存先Pathと`Arc<Mutex<Vec<CapturedEvent>>>`を持ち、nav/groupsへの参照を持たない。on_eventは実metadataのtarget/levelと実eventのmetric/messageを記録する。metricはrecord_str、messageはrecord_debugで受けたformat値をそのまま比較し、欠落fieldや不一致をreceiptから補完・正規化しない。

各event受信時、その場で実settings/global/V2の旧bytesまたは不在/実directory状態をreadして結果を保存する。baselineは呼出し前の実FSから取り、少なくともJ1/J2では保存後の期待全文がbaselineと異なるfixtureにする。on_event中はassert/panic/tracing再発行をせず、read Resultも収集してclosure後に判定する。applyを呼びながら収集mutexを保持しない。sinkはmodel/CLEANUP/SAVEへ再入しない。

必須assertはown module target、level=DEBUG、metric=`diagram_cache_skipped_by_tab_switch`、message=`diagram svg cache`、対象event総数=1、受信時FS=旧値、return後FS=各case手書き期待。countはmetric一致eventだけを都合よく数えるのでなく、専用I3 targetの全eventを収集して余分なeventも検出する。テスト用positive subscriberで0件なら失敗である。

旧bytesの自動観測はemitがSAVE前である証拠。model→emit→CLEANUPは同じ直列sourceのcall site確認で補完する。navをalias参照するsinkで借用を壊さない。stage件数と単一SAVE call siteも確認し、返却reportだけから重複SAVE不存在を推測しない。

## 実FS + literal受入表

v1 section 4のB0、root `a`、手書きV2先`settings/workspaces/af63dc4c8601ec8c.json`、完全caller Value/非target深層保持、metadata全5field/順序、recent seedはそのまま適用する。以下は**将来のRust定義/実行条件**で、定義済み/実行済みとの主張ではない。全Ok行に上記実captureと補助receipt literalの両検査を課す。

| ID | 実FS/model oracle | 実emit oracle |
| --- | --- | --- |
| J1 | B0 1→3: docs[A,C,B], raw2/pathB, g[A,B,B],h[B,C]。保存後3文書全文期待 | DEBUG1、受信時3保存先旧bytes、保存後は変更値 |
| J2 | 1→1 Some(None): g[A],h[C]。Some(Some(g)): g[A,B],h[C]。ghost-only targetはg[B],h[C] | 各独立case1。model前cleanup反例も保持 |
| J3 | 3→0、0→4、MAX→0: invalid differentでもg[A,B,B],h[B,C]を保存 | 各1、skipをno-tailにしない |
| J4 | 空0→1: groups/tabs=[], raw null | 1、空でもemit |
| J5 | len3 3→3/MAX→MAX、len0 0→0: exact Err、全state/FS/error不変 | 0、receipt/CLEANUP/SAVEも0 |
| J6 | metadata Demo different: docs/pin/active保持、g[Demo],h[C]、tabs[B,C]/raw1/pathB、実A bytes不変 | 1、DEBUG/field/旧bytes観測 |
| J7 | metadata Demo same: h[C]、tabs[B,C]/raw1/pathB | 1、J6と異なる保存全文 |
| J8 | 非連続pin[F,T,F,T]、A 0→4: [B,D,C,A]/[T,T,F,F]/raw3/pathA、g[A] | 1、既存公開pin/prepareでfixture到達 |
| J9 | settings実directory衝突、global/V2は失敗呼出し直後readback、settings error/dir保持 | 1、受信時dirと他旧bytes。失敗後もreceipt保持 |
| J10 | global衝突とV2衝突は別case、後続/先行の成功保存を全文readback | 各1、非rollback/自動retryなし |
| J11 | no workspace/tempはsettingsのみ、未登録global不変/V2保存 | 各1、skip対象FSの不変も確認 |
| J12 | dirty/readonly/selection/history/effect/Rc/recent/sidecar保持、load後削除/外部変更もreopenしない | 各Ok1、runtime本文IOを増やさない |
| J13 | activeNone、1→3でもNone/settings null/V2 null | 1、勝手なactive修復なし |

J6/J7はcfg(test) metadata unit fixtureであり、**real Demo loader/E2Eではない**。v1の限定registry子module helperで実load済Aのraw_pathだけを固定`Katana://Demo/a.md`へ置換する将来案を維持する。storage/host/pin/activeは変えず、実storage/save IOは使うがloader検証済みとは称さない。production setter、任意raw引数、commercial runtimeのテスト都合変更は追加しない。cfg(test)宣言と限定test fileだけを将来差分に含める。

## 着手可否・残DoD

本P1修正後のbounded実装案として着手可能。将来差分はnav child/reexport、group_reorder本体/型/テスト、限定cfg(test) fixture、host/root依存宣言とその解決lockに限定する。既存17reorder定義を再実装せず、I1/I2/model/cleanup本体を修正しない。今回は設計artifact以外の書込みはしない。

未完: Rust定義/borrow/visibility/feature解決、J1-J13全subcaseの実FSと実subscriber自動観測、全host/strict Clippy/既存17回帰。原典相当eventを実emitしても、actual renderer/KUC同一run、cache再計算削減、UI stale/drag/opaque terminalは証明しない。これらは未達と区別し、I3 logical glueを一括停止する新前提にしない。core/KUC/UI/時計/open/metrics基盤/rendererコピー/他repo依存拡張は不要。
