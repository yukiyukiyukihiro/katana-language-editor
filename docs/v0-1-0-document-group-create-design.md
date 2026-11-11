# I5: create の実装前設計

固定KatanA `4f6a6287c650a38633c7baeb544a92e739c68567` の
`crates/katana-ui/src/app/action/process_groups.rs` を一次情報とする。
本書は設計であり、実装・型成立・UI互換・検証成功の証拠ではない。

## 順序と責務

原典のcreateはUTC clockのtimestamp_microsを1回取得し `group_{整数}` を生成する。
ID重複回避、counter、UUID、単調増加補正を追加しない。prepare_createで全groupから
member文字列除去・Path同値FIRSTのみunpin・空group除去・新group appendを行う。
新groupはcollapsed=falseで、空のname/color/memberも独自に正規化しない。
その後KUC所有のinline rename開始→SAVE0→未open先頭をForeground→残件FIFO。
既存pendingの順序・重複・first失敗後enqueue・SAVE失敗後継続はPhase Cと同一。

変更先は非公開Storybook hostの新group_creation子moduleのみを基本とする。
KLE core/adapterにclock、tab UI、rename/focus/buffer/menu stateを追加しない。
timestampは既存lockfileのchronoをhostで利用し、時計アルゴリズムを再実装しない。
workspace依存宣言は親が他依存更新と合わせて整合させ、最終release前に最新版を調査する。
実public入口は必ず実Utc clockを呼ぶ。固定timestampの関数はprivateの純粋ID変換または
privateの処理補助だけとし、任意IDのpublic create APIを実clock対応と偽らない。

## KUC接続の未完を隠さない

公開KUC 0.4.2のTabStripRetainedState初期overlayはClosedで、from_lease/showはcrate-private。
group popupのrename_placeholderはKUC内状態を許可する投影であり、作成直後に対象groupの
inline編集を開く命令や、opaque提案からアプリ側renameへ到達する意味的portの代わりではない。
公開rootからの正当な接続を確認するまではInlineRename未配送をreportで明示し、
ローカルOption<String>のUI状態、独自TextEdit、KUC sourceの直接編集で代替しない。
この未配送がある間、createの全互換・full Storybook・release完了とはしない。
KUC #101既存依頼との重複を確認し、不足があればIssue経由で依頼する。

hostのみの実装を先行する場合もinline未配送がSAVE前に必要な効果であることを保持する。
実作用なしのcallback/receiptを配送成功の証拠にしない。KUC効果順序の実証はI6で別途必要。

## Phase Cとの共有境界

候補Cのadd_group_and_openにcreateを偽装しない。prepare_createとprepare_addは異なる。
prepare後のSAVE0・先頭Foreground・残件enqueueの直列処理だけをprivate helperへ共有できる。
共有変更はCの独立レビューと統合後に最小差分で行い、全C回帰を再実行する。
modelのto_open算出は同期SAVE中にregistry集合不変という既採用条件下のみ原典と同値。
生成ID、実I1 save結果、実B選択結果、実queue追加、InlineRename未配送を結果で区別する。

## 必須検証

- UTC正負/ゼロのtimestamp整数とgroup_書式、同一timestampの同一IDを純粋関数で確認。
- 実clock入口は呼出し前後のUtc timestamp範囲内のIDであることを検証し、固定待機しない。
- empty/duplicate/raw alias/nonUTF8 member、既存demo/空group/duplicateID、FIRST unpinを確認。
- dirty/readonly/pin/activeNone/recent/全slot現在payloadと両Rcを保持し、本文の自動保存なし。
- SAVE0に実settings JSON自身を選ぶCと同じ実FS順序oracleを使用し、完全caller JSONを比較。
- 新規成功/先頭IO失敗/reference Unsupported/SAVE失敗でも残件FIFO、既存pending優先、1poll1件。
- InlineRename未配送を明示したまま全結果を検査し、UI配送成功のassertを置かない。
- old532 test IDs、A/B/C全回帰、公式fmt/strict Clippy/AST/全release gateを維持する。

KRR停止要求・他chat調整・共有cache削除・別repo source編集は対象外。
