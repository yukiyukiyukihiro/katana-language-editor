# 公開rootのタブ順序契約と外部consumer回帰

## 目的と所有

完全踏襲のタブ投影は、状態操作の実装だけでなく、固定KatanAの並びを実KUC rootで
表示できることを要する。描画・配置・font/emoji・focus・hit testはKUC、文書とgroupの
状態・順序を決めるアプリ規則は独立host、adapterはopaque relayのままとする。
独自tab widget、偽group、空header、座標の描画補正で順序差を埋めない。

## 固定要件

KatanA commit4f6a6287c650a38633c7baeb544a92e739c68567の
crates/katana-ui/src/views/top_bar/tab_bar/items.rsのcollectは、次の順序を生成する。

1. 全pinned文書を文書順で出す。
2. group順に全headerと非pinned member文書を文書順で出す。
3. 非pinnedかつ非groupの文書を文書順で出す。

空groupを落とさず、重複membershipを独自にdedupeせず、path表示文字列の既存照合を
変更しない。表示用の自動load、raw active indexのclampもしない。

## 公開0.4.4での懸念

TabStripProjectionはroot tabs/groupsを別vectorに保持し、公開builderの呼出し順を
統一列としては保持しない。retained_state.rsのshowは全root tabの後に全groupを描く。
そのためpinned/group/member/ungroupedを必要とする場合に、ungroupedがgroupより
前に出ると予測する。これはsource上の診断であり、外部実行による確認はまだない。
順序を合わせるための偽groupや独自rendererは採用しない。

## 実装計画

1. 既存workspace_projection_candidate integration targetに、KUC公開APIだけを使う
   外部consumer回帰moduleを追加する。製品host/core/adapterは変更しない。
2. 同じfixtureでtab-only陽性controlと、固定原本のmixed順序検査を置く。
   同一rootの公開AccessKit labelとboundsを読み、描画上の順序を比較する。
   node列挙順、Debug/hash、private target、shape件数は根拠にしない。
3. viewport幅は4要素をスクロールなしで観測できる固定条件とし、label重複・欠落を
   拒否する。公開boundsによる観測は検査専用であり、製品の座標再計算へ移さない。
4. KUC componentの投影検査なのでhost操作を成功したことにはしない。入力は送らず、
   実KUC rootの表示だけを観測する。text areaは空のreadonly/disabledである。
5. main側の既存非競合controllerでnice19/jobs1/offline/既存600秒/容量床を維持して
   実行する。KRRを停止・調整せず、検査上限・期待順序を変更しない。
6. 不一致が実証された場合は、既存KUC Issueのscopeを確認し、依頼と完了条件だけの
   Issueへ外部consumerのsource/実結果を渡す。KUCを直接編集しない。

## 合格と未達の区別

tab-onlyの実成功とmixedの実失敗を回収できれば、consumer観測と制約の診断となる。
mixed検査の期待順序を現実装へ変えたり、should_panic/ignoreで緑にしたりしない。
回帰自体の実行成功は、full tab/group・操作・保持状態・色・dirty表示・timeline・三OS・
公開の成功ではない。公開rootのgeneric ordered items等で正しい表示が可能になった後、
独立hostのactive/empty両出口へ正しい投影を接続し、全操作・次frameの実効果を検証する。

## 2026-11-09の再検証

現行ワークスペースのKUC依存は公開0.6.1。保存済みの
`workspace_projection_candidate` テスト実行ファイルで `public_tab_root::`
の2件を再実行し、通常タブのみと、pinned / group / member / ungroupedの
混在表示順の両方が合格した。検査は公開AccessKitラベルとboundsを使用する。
実行ファイルSHA-256は
`45d09fb0db416e30fab94fcfd93802d2b15c8f5f996bb6f370b160e635814786`。
ログは `tmp/acceptance/kuc-v0.5.0-adoption-20261026/tab-domain-KCGFUy/public-order.log`。

これは保存済みバイナリによる表示順の再検証であり、現行HEADの全ゲートや
タブグループ操作、実入力、三OSでの合格は意味しない。
