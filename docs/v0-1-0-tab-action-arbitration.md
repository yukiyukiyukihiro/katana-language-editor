# タブ操作の同一更新内の採用順

## 判定範囲

固定KatanA `4f6a6287c650a38633c7baeb544a92e739c68567` と、公開registryの
KUC 0.5.0をソース照合した結果。実入力・Rust test bodyの実行結果ではない。
現在のKLE単一待機枠は個々の意味要求を次UI更新へ渡すが、受信順だけでは本表の完成にならない。

## 原本の処理順

| 段階 | 処理と採用値 | 固定ソース |
| --- | --- | --- |
| strip | draw item列を順に処理し、tab/group/header/popupが共有のtab_actionを更新 | `views/top_bar/tab_bar/mod.rs:130-173`, `strip_renderer.rs:54-58` |
| navigation | strip後に前、次の順で処理。成立した選択は先行のtab_actionを上書き | `tab_bar/mod.rs:83-92`, `nav.rs:12-15,38-47,70-79` |
| drag | resolveがSomeの場合だけ先行のtab_actionを上書き。Noneなら先行候補を残す | `tab_bar/mod.rs:95-106` |
| trailing close | close_idxがあれば最後にCloseDocumentへ上書き | `tab_bar/mod.rs:107-110` |

上記の相対pathは全て `crates/katana-ui/src/` 以下。

`tab_item/mod.rs:79-88`は未固定tabの末尾closeをclose_idxへ渡す。
pinnedの同じ末尾controlはTogglePinをtab_actionへ置くので、末尾control全体を
一律に最上位closeとして扱わない。`tab_item/mod.rs:98-114`ではcontext menuを
tab_actionへ直接渡し、成立した通常tab選択があればその後にSelectDocumentへ更新する。

したがって、menuのCloseDocumentと末尾closeは同じ意味操作でも異なる段階にある。
グループpopup内のHeader/Rename/Recolor/Ungroup/Close順だけを守っても、この全体順にはならない。

## 公開KUCで保持される情報

公開crateの `src/egui/text_command_surface/` 以下を確認した。

- `tab_strip_route_table/build.rs:43-50`は未固定tabの末尾controlをRequestCloseへ対応付ける。
- `tab_strip_route_table.rs:240-244`はcontext menuのRequestCloseも同じrouteへ対応付ける。
- `tab_strip_route_table/proposal.rs:11-13`は両routeを同じRequestClose(tab target)へ変換する。
- `tab_strip_proposal_port/model.rs:78-111`の公開proposalはnonce/correlation/operationを持ち、
  操作起点を返すaccessorを持たない。nonceは通知の重複防止であり、起点分類に転用しない。
- `tab_strip_retained/interaction.rs:239-252`は内部route解決後にproposalを発行する。

内部routeの文字列・座標・labelや非契約の描画順から起点を推測する処理はKLEへ置かない。
UIに由来する起点をKUCが保持し、原本に由来するアプリ操作の採用規則をhostが適用する。
起点通知の公開契約は [KUC #117](https://github.com/HiroyukiFuruno/katana-ui-core/issues/117) へ依頼した。
同Issueは依頼と自動検証可能な完了条件のみを持ち、KUCへKatanA固有の順位処理は求めない。

## 実装と検証の境界

- 個別操作の受付・適用・元report保持と、全体のphase採用を別に検証する。
- 新KUC公開後は末尾closeとmenu closeの起点を公開root入力で照合し、原本のphase採用を結合する。
- drag Noneが先行候補を消さないこと、前/次、tab/group、drag、末尾closeの競合、
  同一更新内の複数候補と次更新の独立性を正負両方で検査する。
- 現在追加した未提供操作15variantの拒否回帰は、未実装drag等の成功証拠ではない。
  未提供の通知が既存の保留操作・文書・保存を壊さない境界だけを検査する。
- 単体closeのmenuと末尾buttonの各root回帰も、同時成立のphase採用の成功とは区別する。

全phase互換、dragの実効経路、三OS/nativeの完全性および公開は、現在未達である。

## 0.6 の起点を使う段階間仲裁案

2026-10-28。公開0.6.0には`TabStripProposalOrigin`があるため、上記0.5.0の
起点不足は現状へ適用しない。先に段階間の仲裁を独立実装する。ドラッグ自体は別タスクである。

- strip < navigation < drag < trailing closeの順とし、同順位では現在の受信順を維持する。
- navigationは公開Navigation起点のSelectPrevious/SelectNext、末尾closeは公開
  TrailingControl起点のRequestCloseだけとする。pinnedのSetPinnedはstripのままである。
- drag段階は有効なreorder候補に限る。未提供操作、cancel、候補なし、Unchangedは
  先行候補を消さない。nonce、label、座標から段階を推測しない。
- 非公開hostの現在の単一待機枠へ段階メタデータを付ける。既存dispatchのtarget/提供条件を
  検査した結果がqueuedの場合だけ採用を判定し、低順位候補は現在枠を厳密に保持する。
  その通知結果は実際に予約していないためUnchangedとし、Queuedと誤報しない。
- 検査前に現在枠を破棄しない。小さい意味操作の待機値だけをcloneして検査前値を保持し、
  拒否・無変更・低順位なら復元する。文書、履歴、保存、UI状態はclone/再実行しない。
- 公開の直接queue APIは従来の意味操作の置換を維持し、起点メタデータをリセットする。
  通常portだけが検査後に段階を記録する。適用時には枠と段階を共に消費する。
- popup内部の既存Header/Rename/Recolor/Ungroup/Close順位と、選択済みactionへの認可は
  変更しない。無視した候補へ旧認可を移さず、既存KUC nonce台帳を再利用する。

書き込みはprivate hostのpending値/queue入口、WorkspaceTabPort適用、必要なClone実装と
回帰に限定する。新public DTO、KUC UI、二つ目の待機枠、reorder engineは追加しない。
正常な異順位の逆順配送、同順位、pinned末尾、無変更、未提供、旧token、適用後の独立性、
保存結果を検証する。正常provider/rootによる競合入力も別途検証する。

これは段階間の候補選択に限る。strip内の原本draw順の完全性、KUC127の同pass遅延Rename、
ドラッグ開始系列の寿命、全描画phaseの実入力互換を達成したとは扱わない。
実装前レビューで候補検査/復元の副作用とqueue入口の網羅を確認してから実装する。

### 実装前レビューの採用事項

privateな`PendingTabActionSlot { action, phase }`に同居させる。別のowner fieldには分離せず、
共通applyはslot全体を消費し、group専用applyでvariant不一致ならslot全体を復元する。
現在のmem::take入口はこの二つであり、全直接queueもslotの意味操作APIへ集約する。

popup候補が内部優先順位で無視された場合を、Queuedと記録してはならない。
既存の公開queueの戻り値は変えず、portは選択済みactionとの一致を検査した後に
Queued・段階・認可を確定する。未選択ならUnchangedとして旧slotを保持する。
これをclone/復元の二重適用防止と、直接queue/専用applyの全variant回帰で検証する。

### 通常rootの競合入力回帰

別frameの間でowner更新を意図的に止めて競合を作る手順は、通常更新のE2Eと呼ばない。
同じ確定frameへ、実AccessKit treeから得た操作可能なnode IDの標準Click要求を二つ渡す。
Next tabとpinnedのUnpinの組を入力順の両方向で検査し、navigationを勝者とする。
複数通知の到達、適用前の文書不変、単一待機枠、次の通常updateで一回だけ選択される効果、
pin・本文・diskの不変を検査する。AT入力自体が未到達なら失敗し、別入力で埋めない。

これは実KUC rootへのheadless入力回帰であり、OSのAT/IME実入力の証拠ではない。
ASTの閉じたtest-driver面へ必要な標準ActionRequest/Clickだけを追加し、UI widget、
renderer、別Action、偽KUC capabilityを許可しない。既存拒否ケースも維持する。
