# KUC 0.6 ドラッグ意味接続設計

## 範囲と状態

実装前の設計。0.5版のタブ接続/仲裁文書を削除せず、この節で0.6の契約差分を明示する。
既存の文書group reorder engineを再利用し、描画、ghost、座標、drop点、hit testはKUCに置く。
非公開hostだけが意味的な開始元、寿命、候補採用、既存保存処理への配送を所有する。
設計時点ではドラッグは未提供だった。実行結果は末尾の再検証を参照する。

## 原本照合

固定KatanA 4f6a6287 のcrates/katana-ui/src/views/top_bar/tab_bar/drag.rs:14-106と
tab_item/mod.rs:37-44,90-94,155-162を使う。詳細な原本導出は既存
v0-1-0-document-group-reorder-design.mdのS4-S10とUI Admission表に残す。

- raw pathのKatana://Demo/ prefixはドラッグ開始不可。pinnedと他のvirtualは可能。
- collapsedの非pinned memberは可視列へ戻さない。demoはdrop先候補には残る。
- Beforeは対象の可視出現直前、Afterはその直後、Endは可視列末尾。
  末尾以外の物理toは次の可視出現の物理index。Afterを物理index+1にしない。
- slot両隣のraw pathを含む最初のgroupを所属先とし、端/共通groupなしは明示解除。
  virtual sourceは常に明示解除。pinnedは既存stable sortに委譲する。
- 非隣接移動だけでなく、同位置/隣接でも所属変更が必要ならfrom→fromを採用する。
  変更不要、cancel、drop候補なしは先行する操作候補を消さない。

## 寿命と配送

KUCのStartDragは開始時に直接配送され、終端は元のport/correlationを保持する。
根拠は公開0.6のtab_strip_retained/{interaction,drag_origin,lease_state}.rs。
renameの確定pass後の遅延通知と同じ配送時点であると仮定しない。

FinishDragにはsourceがないため、Startを成功no-opにしない。hostはroot、semantic
generation、Record UUIDと表示出現を結び、終端かcancelで一回消費する。
通常lease発行だけでは失効せず、binding/topology変更では失効する。
値比較だけをABA対策と呼ばず、既存owner mutation入口で明示失効する規則を監査する。
DragTerminalに限る旧revisionの配送は、対応した開始系列と同じtopologyを確認して許可する。
普通の旧lease操作を許可したり、KUCのnonce検査を別実装へ置き換えたりしない。

起点は0.6の公開TabStripProposalOriginを使う。nonce/label/座標から推測しない。
原本のstrip→前/次navigation→有効drag→非pinned末尾closeの採用順を、既存単一待機枠へ
結合する。適用は次UI更新冒頭、対象/世代を再検証して既存apply_document_reorderを一回呼ぶ。
metric→cleanup→saveの重複実装や、UI更新とContext最終passの同一視をしない。

## 実装前に解く項目

現在のopaque targetはRecord UUIDとgroup IDに依存し、同じgroup IDが複数ある場合の
出現を区別できない。原本の同ID handler意味を変更せず、catalogの出現ordinalをopaque
generationへ含める設計と、mutation失効/再生成の正負回帰を先に固める。
曖昧入力を黙って別slotへ変換したり、実装容易性のため原本の入力domainを狭めたりしない。

KUC nearest policyはviewportと交差するtabを使い、見える最後が論理末尾でなければAfterを
返す。原本の全rectとのスクロール時の同値性は未確認。実root入力で照合し、必要ならその
具体的差分だけをKUCへ依頼する。現時点で新blockerと断定しない。
InGroup/NewGroupはnearest policyの意味変換へ混ぜず、未提供を明示拒否する。

## 検証と変更境界

対象はprivate hostのtabs/{catalog,presentation,retained,dispatch}とpending_tab_action、
既存mutation失効の入口、それらの回帰。core、KUC描画、reorder engineは複製しない。
可視/物理順、重複出現、collapsed、pin、demo/virtual、端、同位置所属変更、cancel、
root切替、close/reopen、ABA、nonce重複、terminal二重配送、競合候補、保存失敗を検証する。
直接proposal単体、通常provider再同期を含む実root入力、source leafと媒体結合は別のゲート。
全ての正負回帰を実行するまで、設定追加や設計のみでドラッグ完成とはしない。

## 2026-11-09の公開root再検証

保存済みのStorybook hostテスト実行ファイルで、公開KUC rootを使うドラッグ10件が
合格した。通常の並べ替えと保存、固定順、折りたたみ中の可視境界、デモ用と通常の
仮想タブの違い、キャンセル、描画pass破棄後の一度だけの適用を含む。

同じ実行の公開root回帰全体は41件合格、3件失敗。失敗はいずれも
`Add to Group` のAccessKit操作項目が公開されないためであり、
[KUC #129](https://github.com/HiroyukiFuruno/katana-ui-core/issues/129)で追跡する。
ログは `tmp/acceptance/kuc-v0.5.0-adoption-20261026/root-membership-ljq9Ic/results.log`。
この結果は保存済みバイナリと合成入力に限り、現行ソースの全ゲート、三OS実入力、
スクロール時の全境界、source leafと媒体の完全結合の合格には使わない。
