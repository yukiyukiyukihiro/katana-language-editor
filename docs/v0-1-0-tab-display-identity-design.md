# タブ表示対象と操作認可の分離

## 原因

2026-10-30のhost全件検査で、外部rename/recolor後に開いたgroup popupが消える
3件を再現した。公開属性更新は古いretained sessionを失効させるため、次の発行で
session identityが変わる。表示targetにもそのidentityを含めていたので、同じgroupを
別の表示対象としてKUCへ渡していた。

公開KUC 0.6.0の`TabStripRetainedState::synchronize_lease`は、同じopaque targetを
新projectionで探してpopupを保持する。この既存機能を使い、popup stateや描画部品を
KLEへ追加しない。

## 境界

- 表示targetのnamespaceは認可identityと別のprivateな表示世代とする。新規sessionでは
  新しい認可identityを初期値に使い、属性更新の明示的な引継ぎだけで前の表示世代を継ぐ。
- 実root、navigation binding、catalogの構造が一致する場合だけ表示世代を継ぐ。
  構造比較はsemantic keyのcloneへgroup name/colorだけを写して全体をEq比較し、
  新しいfieldを追加しても照合対象から落とさない。元の認可keyは書き換えない。
- proposal認可は従来のretained session identity/correlation、owner stamp、projection、
  semantic key、request generationで検証する。公開属性更新での失効を取り除かない。
- rootが異なる場合は表示targetも異なる。重複するgroup/doc occurrenceの識別は既存の
  catalog indexを維持する。今回、構造変更・並べ替えでの保持規則は拡張しない。
- `finish_attribute`を公開更新へ流用して旧認可を延命しない。古いqueued rename/recolor、
  drag、inline requestは引き続き拒否し、新しい操作を巻き添えで失効させない。
- 通常発行とhistory候補/rollbackの発行は同じ表示namespaceを用いる。

## 属性更新だけの引継ぎ

公開`apply_group_lifecycle`のRename/Recolor開始時に限り、現在のsessionがactiveか、
直前の成功した属性更新による未消費の引継ぎがある場合だけ、前sessionを捕捉する。
従来の認可失効を先に実行し、操作が成功した場合だけ前sessionへ表示世代の一回引継ぎを許可する。
失敗・構造変更・inline request等の通常invalidateは引継ぎ許可も必ず消す。

成功判定は、対象IDが操作前から存在すること、`run`の外側成功、`binding_epoch`成功、
内側の操作結果成功、`WorkspaceSaveReport::has_failed()`がfalseであること、操作後の
対象属性が要求の確定値と一致することをすべて要求する。外側/内側のOkだけでは許可しない。
既存setterが正規化する属性は、その既存domain処理の確定値で照合し、別parserを追加しない。
対象ID不在、保存失敗、binding faultでは引継ぎを発行しない。成功した同値更新は、ID存在と
後条件を満たすno-opとして許容する。捕捉したsessionと現在の保持slotの同一性も検査する。

新session選択時にこの許可を一回だけ取り出し、root/binding/構造の照合後に表示世代を移す。
新しい認可identity/correlationは通常どおり発行し、古いsessionをactiveに戻さない。
属性更新を複数回描画なしで行う場合は引継ぎ可能だが、途中で削除・追加等を一度でも行えば
許可が消える。削除・同ID再作成の後でさらにRenameしても、元sessionがinactiveで許可なしなら
表示世代を復活させない。失効後の新しい描画から始まる操作は新世代だけを使用する。

443の実入力で、旧queued操作の拒否が既にinactiveな旧認可を再度full invalidateし、
新しい属性更新が準備した表示引継ぎも消す経路を確認した。旧queued拒否は一致するactiveな
認可だけを失効させる。既にinactiveな認可の拒否は、新しい表示引継ぎを取り消さない。
公開の構造操作・inline request・一般invalidateによる許可消去は引き続き維持する。
この区別は旧操作の許可やエラー分類を変更せず、拒否後もsourceは変更しない。

root固定だけのnamespace案は不採用。削除・同ID同位置で再作成したgroupに古いpopupが
新しいport/correlationで接続され得るという事前レビューP1を、この一回引継ぎで防ぐ。

## 変更範囲

1. `tabs/retained.rs`へ表示世代とprivateな引継ぎ許可を追加し、認可identityとは別に生成する。
2. `tabs/retained/issuance.rs`と限定helperで許可消費/構造比較を行う。通常invalidateは許可も消す。
3. 公開group lifecycleの属性成功時だけ許可を渡す。構造操作の元の失効動作は変えない。
4. 通常catalogと`tabs/retained/history_restore.rs`のtarget生成へsessionの表示世代を渡す。
5. target occurrenceの回帰へ、同じproviderでの公開属性更新後に表示targetを保持しつつ
   correlationは更新する検査を追加する。別provider/rootと重複occurrenceの分離を維持する。

汎用UI、KUC、KatanA、toolbar配置、古い操作の拒否基準、既存テストの期待値は変更しない。

## 検証

- pinned KUCの同期契約と、古いproposalがtargetだけでは認可されない配送順を事前レビューする。
- 実rootでpopup保持、外部rename時のdraft更新、外部recolor時の操作保持を確認する。
- 古いqueued操作の拒否、新操作の一回適用、同一frame rename/recolorの仲裁を再検証する。
- provider再同期の前に旧queued操作が拒否されても、成功した属性更新の表示引継ぎは
  残ることを検証する。既存のcurrent-menu検査は属性更新で閉じることを前提にせず、
  実Escapeで閉じてから新しいメニューを開く。元の旧操作拒否・通知一回・新操作一回のassertは維持する。
- 削除→同ID同位置の再作成→Renameを描画なしで行っても、旧popup/draftが新しいgroupへ
  接続されないことを実rootで回帰する。失敗した属性更新と別rootの引継ぎも拒否する。
- 重複occurrence、別root、drag認可、単一history復元6件も再検証する。
- AST/Clippy、host全件、app全件と残る元gateを維持する。保持3件の成功だけを全体完了にしない。

435までのapp検査と411-434のhost集計は修正前sourceの結果として保持する。
修正後は新しいsource/binary inventoryを取得し、旧結果を現sourceの合格へ流用しない。
