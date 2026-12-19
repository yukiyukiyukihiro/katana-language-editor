# Workspace検索のglobal action接続

## 範囲と原本

状態: 設計レビューでP1を検出したため、以下は未承認の初期案である。
末尾の是正項目を解決してから実装する。source追加を機能完成へ数えない。

設計段階。KUC0.6の公開APIを使うが、まだ入力・効果・全機能の成功を示さない。
固定KatanA 4f6a6287 のstate/command_inventory/view_commands.rs、shortcut_context.rs、
views/modals/search.rs、views/app_frame/global_menu_view.rsを根拠とする。
workspace検索はprimary+Shift+Fで、初期タブはfilename、再表示では現在タブを保持する。
primary+Pはcommand paletteでありfilename検索へ流用しない。
modal/shortcut記録中のGlobal shortcut抑止を維持する。
StorybookでKUCのcommand menuを提供することを、KatanA native View menuの完全再現と呼ばない。

## 所有境界

- KUC: global menu、shortcut照合、修飾キー、focus、IME、modal描画と入力、commit guard。
- 非公開host: action targetとToggleSearchModal意味、owner/binding/revision検査、適用と診断。
- launcher: KUC callbackをhostのtyped relayへ中継しreceiptを保持するだけ。意味を解釈しない。
- KLE core: UIを追加しない。global menu/キー処理やworkspace状態を所有しない。

KucGlobalShortcutの定数設定と、raw inputを読んでキー照合する処理を区別する。
必要なAST変更はこの公開config引数だけへ閉じ、Key/Modifiersの一般利用やwidgetを解禁しない。

## 公開APIと配送

公開contextにはglobal_action_events accessorがない。存在を仮定してコードを追加しない。
実eventはtransport.dispatch_onceのdispatch_global_action_events callbackで一回受領する。
一方、contextのclass_dispatchesにはGlobalActionの件数があり、元leaseのhost routerは
その同じframeについてopaque host effectを返せる。

text/no-active両leaseの共通組立てに同じglobal projectionを付ける。
対象はworkspace検索一件、primary+Shift+F、Any focus policy。modal中は提供を無効化する。
targetはroot内で安定させ、lease revisionを埋め込んで毎pass変えてはいけない。
pressとreleaseを別frameに分けた実menu入力を検証し、同frame clickだけで済ませない。

## 同じframeへの結合

単にlauncherへ「現在のowner port」を渡すだけでは、古いrootと新しく発行した未同期leaseを
混ぜる危険がある。元leaseのrouterが所有するWorkspaceEffectScopeを使用する。

1. global件数が非ゼロの同じcontextを受けたhost routerが、発行時scopeと件数を持つ
   private pending deliveryを作り、同じframeのopaque effectへ強参照で保持する。
2. host relayが保持するのはそのdeliveryのWeakだけとする。liveな別deliveryの上書きは禁止。
   effectが転送前失敗/attach失敗で破棄されれば、Weakは失効し後続frameへ漏れない。
3. launcher callbackは実Vec<KucGlobalActionEvent>をrelayへ渡すだけ。relayはlive delivery、
   件数と一回受領を検証し、意味効果をまだ適用しない。eventを合成しない。
4. opaque effectで実eventを一回取得し、未知target/未提供操作/古いscope/bindingを先行検証する。
   空のmailboxや件数だけを実操作成功へ読み替えない。
5. 既存document→dialogの効果をそのまま実行し、成功した時だけglobal意味操作を適用する。
   先行効果失敗時はglobalを実行せず、元の失敗を残す。

RelayのWeakはUI保持状態ではなく、同一配送のhost closureへの一時的な結合である。
draft/focus/cursor、UI座標、別のnonce engine、第二のdocument storeを置かない。
KUCのglobal guardとmoveによる一回転送を維持し、この結合を認証署名とは呼ばない。
no-active時はtext専用guardで拒否せず、workspace/navigation bindingとprojectionを検査する。
既存ownerのmodal open setterと既存dialogを再利用し、query/options/選択タブを初期化しない。

## 実装順と受入

最初にhostの意味delivery/relayと失敗原子性を実装し、次にleaseへの公開config、最後に
launcher callbackと通常frame loopへ接続する。sourceだけの段階を機能完成へ昇格しない。
変更はprivate host projection/scope/route/emptyとlauncherの中継・実root回帰へ限定する。
新規の汎用UIやKUC/KatanA編集を行わない。

検証対象はtext/no-active、正規修飾と余分な修飾、IME/modal抑止、選択タブ保持、別frameの
menu press/release、同frame編集/dialog/globalの順序、古いroot/lease/binding、owner消滅/
借用、未知target、重複callback、未転送effect破棄、先行effect失敗、診断保持である。
通常provider再同期を毎pass挟み、KUC commit後の実owner状態・本文・保存を比較する。
focus移行と複数event順序は実rootで原本と比較し、不明を上流API不足と断定しない。
検索hint/filter表示のKUC #124と独立して進め、これだけでfull editor互換とはしない。

## 設計レビューの未解決事項

2026-10-28 Einstein Highの読取reviewで以下を検出した。上流API不足とはしない。

- P1: global付きframeは現在のbindingの描画直後forwardではKUCに拒否される。
  KUCのpass commit後、同じroot/frameをforward_global_events_onceで一回転送する入口を
  egui bindingの薄いlifecycle中継として設計へ含める。non-global既存経路は保持する。
- P1: 初期案のdocument→dialog→globalを原本互換とみなさない。原本はupdate時に
  shortcut/pending actionを処理してからpanels/modalを描く。両順のText+shortcutを実rootと
  原本で比較し、失われた入力順を件数/targetから再構成したと主張しない。
- P1: ownerの可変借用とguardを副作用前に確保し、後段の再借用失敗をなくす。
  既存外部IOはrollback不能部分を明記し、部分適用を全体成功へ読み替えない。
- P1: delivery状態をempty→armed→received→consumedとし、effect破棄でWeakが失効する
  こと、live delivery競合、空callback、attach/別callback/source-address失敗を検証する。
- P2: shortcut記録中の抑止と、menu+shortcut/重複Key/既存pendingとの原本仲裁を確定する。
  同一Vecを順にtoggleして二重反転させない。原本のpending一件規則を再利用する。

次の設計作業はcommit後転送の公開facadeとcaller境界、元入力の配送先、借用/IOの順序を
具体化し、通常rootの回帰条件へ落とすことである。判断をユーザーへ差し戻さず原本から決める。

## 文書検索と未保存クローズ待ちの境界

この節は上記のworkspace検索ではなく、実装済みの本文検索 `Primary+F` の接続に適用する。
固定KatanA `4f6a6287` の `state/command_inventory/view_commands.rs:75-94` は本文検索を
Globalとし、`state/shortcut_context.rs:58-65,93-102` は未保存クローズの要求が残っていれば
ModalとしてGlobalを許可しない。対象タブが現在の一覧に残っているかではなく、要求の有無で判断する。

非公開Storybookホストは、確認待ちの間だけKUCに本文検索のショートカットを提供しない。
描画時には提供していても、配送前に確認待ちとなった場合は、正規の通知を一度照合した後で
本文検索の意味操作を適用しない。未知・重複・提供されていない通知は従来どおり拒否する。
プログラムからの直接操作やKUCのキー照合は変更しない。確認画面が存在するとは主張しない。
