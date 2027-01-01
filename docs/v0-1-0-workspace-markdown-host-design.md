# Workspace Markdown Search Host

## 固定参照と境界

KatanA4f6a6287c650a38633c7baeb544a92e739c68567の
`views/modals/search_tabs/md_tab.rs:MdTabOps::{show_md_tab,refresh_results}`と
`state/search.rs:SearchState::clear_workspace_scoped_results`をread-onlyで確認した。
本文matcher/QueryHistoryはUI-free core、disk/query cache/result/historyは独立host、
historyの選択index/draft/focus/keyboard/描画はKUCが所有する。
KUC #99の検索結果UI接続と、実diskを使うこのhost単位を混同しない。

2026-10-27の公開0.5.1照合では、検索結果modalのquery上下キーは結果行へ向かい、
原本history.rsの履歴cursor/draft復帰policyを公開APIで選べない。
この汎用UI契約は[KUC #120](https://github.com/HiroyukiFuruno/katana-ui-core/issues/120)へ
依頼した。#110の文書内検索位置移動とは別であり、独自キー監視やcursor/draft状態を
hostへ複製して解決しない。履歴termと検索engineの接続は独立して進める。
これはsource/API比較であり、現在sourceの実キー入力で失敗を観測済みとは扱わない。

## 共有するhost workspace snapshot

非公開hostの`WorkspaceSearchEntry::{File(PathBuf), Directory(Vec<WorkspaceSearchEntry>)}`と
`WorkspaceSearchSnapshot { root: PathBuf, tree: Vec<WorkspaceSearchEntry> }`を
`workspace_search.rs`へ置く。既存FilenameEntry/FilenameWorkspaceはこの型へのpub use aliasとし、
同じtreeをfilenameとMarkdownで使う。workspaceをFSから再構築せず、候補はFileだけを
DFSで取得する。Markdownのextension選別/sort/disk読取/global limitは既存
`WorkspaceContentSearch::search`だけに委ね、matcherを複製しない。
workspace snapshotはhost dataであり、公開KLE coreやadapter/launcherへ持ち込まない。

## 入力と状態

`WorkspaceMarkdownSearchState`はprivateなlast key、report、QueryHistory、
Option<SearchError>のquery validationを保持する。結果/履歴/診断はread-only getterで公開する。
keyはraw query、全3flag、Option<root PathBuf>のみ。tree/disk変更だけでは再検索しない。
input DTOはquery/options/Option<&WorkspaceSearchSnapshot>である。
triggerはPassive/InputChanged/HistoryNavigated/Submitted/HistorySelectedの閉じたenumとし、
KUCの実eventを受けたhostが選ぶ。Submittedは固定modalのlost-focus+Enterに対応する
通知であり、hostがkeyboard/focus状態を再推定する許可ではない。
queryの実文字列は入力後の値を渡す。KUCのhistory cursor/draftは保持しない。

## 更新条件

HistorySelected以外ではkey一致なら常にUnchangedである。key不一致かつquery非空、
又はInputChanged/HistoryNavigated/Submittedならrefreshする。Passiveでquery空なら
keyが異なっても状態を変更しない。単なるEnterを同一条件の再検索へ改変しない。
HistorySelectedは固定recent-term clickと同じくkey一致でも明示refreshする。
同frameに通常updateとrecent-term selectがある場合は、callerがその順で2回呼ぶ。

refreshは次の優先順に従う。

| Branch | key/results/history |
| --- | --- |
| raw query空 | keyを現在値にし、reportとvalidationをclear。historyは保持 |
| query非空・workspaceなし | keyをNone、reportとvalidationをclear。historyは保持 |
| query非空・workspaceあり | actual disk検索をlimit50で実行し、key/reportを置換。raw queryを上限10でremember |

workspaceなしの非空入力はkey未登録のままなので、次のPassiveでも同じbranchを評価する。
空文字とtrim-empty文字列は別である。空白queryは検索するが、core QueryHistoryの
trim-empty ruleによりhistoryへ追加しない。

## エラーとhistory

固定WorkspaceSearchOpsは不正regexを空結果にし、そのqueryもhistoryへ記録する。
hostはSearchError::Regexだけを既知のvalidation branchとして保持し、空reportと
現在keyへ更新してhistoryにも記録する。型付きerrorを消さず、成功matchと呼ばない。
その他の予期しないSearchErrorは呼出元へ返し、key/report/historyを部分更新しない。
読取不能は既存host reportの実io::Errorを保持する。追加診断を参照実装の成功hitへ混ぜない。

remove_history(term)/clear_history()はcore QueryHistoryへ委譲するだけであり、
query/key/reportを変更しない。UI navigation resetはKUCへの別操作である。
clear_workspace_results()はkey/reportをclearし、historyと現在のvalidationを保持する。
query/input自体はcaller/KUC側の既存値を維持し、次の非空Passiveで新treeを再検索する。
これは固定外側clearのfilename/Markdown component部分であり、両者を呼ぶ実lifecycleの
結合は別gateとする。

## 実装・検証計画

### 公開dialog eventから既存検索engineへの結合

非公開hostの`WorkspaceMarkdownDialogSession`は確定済みquery/optionsと既存
`WorkspaceMarkdownSearchState`を保持する。UI draft、履歴cursor、focus、キー処理は持たない。
`apply_input_frame`は期待revisionとworkspace snapshotを受け、全eventのrevision/mode/
option/操作を状態変更前に検証する。modeはhost所有のopaque `markdown-content`、
3optionの識別はfilenameと同じprivate `SearchDialogOption`を共有し、定義を二重化しない。
eventからmode targetを取り出す閉じたenum照合も`search_dialog_event`で共有し、
mode固有の受入判断・error型・検索triggerは各host sessionへ残す。

この入力単位で扱うのはQueryChanged/OptionChanged/SearchRequestedのみとする。
結果選択、mode切替、履歴操作、closeは別の外側routeで扱い、この単位で成功no-opにしない。
入力変更があればInputChanged、入力変更なしの検索要求はSubmitted、それ以外はPassiveとし、
最終query/optionsを既存engineへframeあたり一回だけ渡す。文字列の一致からキー起点を推測しない。
同keyのSubmittedでも強制再検索はしない。不正regexは既存InvalidQuery/typed validation/
履歴記録をそのまま保持する。予期しない検索errorではquery/optionsの変更も確定しない。
include/excludeはMarkdown modeでは提供せず、不正入力をfilenameのfilter処理へ流さない。

query/options/searchのread-only getterとworkspace結果の明示clearを持つ。検索algorithm、
limit50、history cap10、disk読取とcache判定は既存engineへ委譲し、再実装しない。
回帰はKUC event→実tempFS検索で日本語/VS16のhitとbyte範囲、全3flag、invalid regex、
同key submitの旧disk結果保持、clear後再計算、空入力、stale/future/mode/option/未知操作の
全frame原子拒否を検査する。既存filename protocolの正負回帰も保持する。
入力接続だけで共通modal・結果jump・三OS/UI・公開の完了にはしない。

### 履歴行と既存history処理の接続

`WorkspaceMarkdownDialogSession::project_history(revision)`は既存engineの履歴termを
順序通りKUCのSearchResultRowへ投影し、同じrevisionとordinalを持つopaque targetから
元termへ戻すprivate対応表を返す。labelのdecodeやUI indexからtermを再構築しない。
targetはhistory専用domainを持ち、別revision/別row/未知targetを混同しない。
履歴行はqueryが空の時だけ共通modalへ添付する。投影用データの生成と表示条件は別であり、
KLEへ履歴cursor/draft/キー処理/描画を追加しない。

`apply_history_event`は単一のKUC履歴通知、対応表、期待revision、workspaceを受ける。
対応表とeventのrevision、Markdown mode、操作種別、opaque targetを先に検査してから
既存engineへ委譲する。HistorySelectedは元termをHistorySelected triggerで検索し、
成功時だけqueryを確定する。同keyでも原本同様にdiskを再検索し、typed validationと履歴を保持。
HistoryDeleted/HistoryClearedは既存QueryHistory処理へ委譲し、query/options/検索結果/
cache/validationを変更しない。通知の失敗を成功no-opへ変換しない。

対応表は発行時のtermを束縛するが、rootの現行投影認証やone-shotを代替しない。
同frameの通常入力→履歴操作の原本順、空query時だけ履歴を表示する条件、mode/close、
現在scope認証は外側の共通modal結合で検証する。単一event APIをその完成とは数えない。
実tempFS回帰ではterm順/上限10/日本語とVS16、選択時の同key再検索、削除/消去での全検索
状態保持、stale/future/別mode/未知target/別操作での全状態不変を独立期待値で検査する。

1. この設計をHigh reviewし、固定update条件/force select/history時機を確認する。
2. shared host treeとfilename aliasesを導入し、filenameの40定義を削らず保持する。
3. Markdown cache/history orchestrationを既存disk関数とcoreだけで実装する。
4. real tempFSでlimit50、raw/Unicode/VS16、全flag/root、tree/diskのみ変更時のcache、
   same-key Submittedの非refresh、HistorySelectedの強制refresh、empty Passive対入力changed、
   workspace離脱/復帰、history raw順序/cap10/blank/remove/clear、invalid regex、outer clearを検査する。
5. formal AST、Clippy、unit、固定参照との実比較、filename非退行を回収する。

型/実行未検証のsource追加だけでは完了にしない。tempFS unitはKUC UI、実入力、
source leafの意味分類、同一run媒体、三OSや公開の証明ではない。文書jumpも次の別単位とする。
関数30行/ファイル200行、抑制/skipなしを維持し、KRRの停止やcache削除を要求しない。
