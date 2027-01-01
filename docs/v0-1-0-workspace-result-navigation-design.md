# Workspace Result Navigation Audit

## 状態

固定sourceの事実を確定する監査であり、実装開始済み・UI完成の宣言ではない。
referenceはKatanA4f6a6287c650a38633c7baeb544a92e739c68567である。
cache/matcher単位の成功をresult選択・文書mount・scrollの成功へ転用しない。

## 確認した呼出route

| Origin | Dispatch/effect |
| --- | --- |
| filename_tab.rs:104-110 | clickedかつpath.exists()のときだけSelectDocument(path)を発行する。missing/exists失敗ではactionを作らない |
| md_tab.rs:91-116 | clickedでSelectDocumentAndJump(path,line,byte_range)を発行する。filename側と異なりexists gateを置かない |
| app/action/dispatch.rs:35-41 | SelectDocumentAndJumpのbyte_rangeを明示的に捨て、pathとlineだけをhandlerへ渡す |
| app/action/process_document.rs:148-167 | 文書select後にsearch modalを閉じる。jumpはPreviewOnlyのときだけCodeOnlyへ変え、scroll_to_line=Some(line)を設定する |
| app/document.rs:19-124 | raw PathBuf一致の既存documentはbufferを再読込せずactivateする。新規はload_or_createの実結果で追加し、読取失敗は旧documentを保持してerror statusにする |
| views/panels/editor/logic_scroll.rs:6-70 | TOC target優先/Top、通常target/Center、既消費line抑制、存在しないlineはscrollしない。glyph/rectangleはUI側で解決する |

従って、検索結果のbyte範囲を常に文書選択へ適用したり、highlight/caret移動を
このactionの固定効果と断定したりしない。snippet側の強調と文書内range選択は別である。
同じpathを選択した場合、未保存bufferとundo等のdocument stateを再生成しない。
handlerはselectの返却値を持たないため、load失敗でも後続modal close/jumpのコードへ進む。
この外側の効果を単なるtransactional open成功の条件へ黙って変更しない。

## 既存KLE/KUC境界との接続

独立hostのFunctionalEditorHostは一文書を保持し、with_fileで実StorageStateを読む。
新規with_fileはcanonicalizeを行うため、raw pathによる既存文書lookupと混同しない。
現在の単一文書hostをそのまま置換してdirty bufferを捨てる実装は禁止する。
application document registry/active document/view-modeは独立hostの責務であり、
公開coreやadapter/launcherへpath、document list、jump stateを持ち込まない。

公開KUC0.4.2のTextSurfaceScrollTarget::LogicalRowとCenter alignmentは利用可能である。
lineからchar/byte/rectangleへの変換はKUCに渡し、KLE側へ再実装しない。
KUCのtoken/ack/dedup contractとdocument switch時のresetを確認してから接続する。
既存search_navigationのByteRange/Nearestをそのままworkspace line jumpへ使わない。

## 次の設計・実装単位

### 実アプリ所有者のSelectDocumentAndJump終端

2026-10-27に親が固定dispatch.rs/process_document.rsを再取得し、byte_rangeの明示破棄と
load結果に依存しないmodal close/PreviewOnly→CodeOnly/行要求を再確認した。
byte範囲を文書selection/historyへ適用すべきという調査提案は原本と反するため採用しない。

実ownerの`select_document_and_jump(path, line)`は既存`run`境界を通し、
coordinatorの`select_document(path, Foreground, context.selection())`を一回呼ぶ。
その返却outcomeにかかわらず、既存modalを閉じ、activeのPreviewOnlyだけCodeOnlyへ変え、
scroll_to_lineを設定する。元DocumentSelectionReport/保存報告/owner faultを維持する。
低位のactivate_textだけではgroup/祖先展開/設定保存を通らないため、その経路だけを
アプリ互換の証拠にしない。後段jump効果はcoordinatorのprivate helperを低位経路とも共用する。
filenameのexists gateは追加しない。失敗時も元buffer/history/selectionは変更せず、
後段のmode/line効果は原本通り残す。line→pixel/rectangle変換はKUCの責務のままとする。
結果行opaque targetからの認証付き配送とLogicalRow発行/ack、実UI/三OSは別必須工程である。
独立reviewで旧owner `select_markdown_hit`も低位activateへ到達できると判明したため、
同名のowner入口は`select_document_and_jump`へ委譲し、同じDocumentSelectionReportを返す。
未公開host内のAPI移行であり、公開KLE crateのAPIは変えない。coordinator単体の低位APIと
その既存回帰は保持し、実アプリownerの入口だけを一元化する。
同じ迂回が可能で呼出元のない旧owner `select_filename` wrapperは除去する。
filenameの実アプリ経路は認証後の結果解決からforeground選択へ渡す既存入口を使い、
exists gateを二重に適用してrace時の効果を変えない。低位coordinatorのAPIは保持する。
回帰は実owner/tempFSで全view mode、既存dirty host保持、新規open/保存、missing未読込slot、
新規読取失敗、readonlyを扱い、byte選択への意図しない変更がないことを独立期待で検査する。

1. 独立hostのdocument registry、raw path identity、既存dirty/undo保持、active switchを設計する。
2. filename exists gateとMarkdown無gate、実load失敗とmodal close/view-modeの効果を分ける。
3. KUC0.4.2のLogicalRow/Center、TOC priority、重複token/ack、switch resetの公開契約を照合する。
4. 事前review後に実file/buffer保持のhost回帰を実装し、既存KUC rootへ接続する。
5. 実結果行inputから文書mount/scroll/AX/mediaまでの三OS同一run証拠を回収する。

KUC検索modal公開rootの接続はIssue #99で追跡する。未公開の部品をKLEへコピーしない。
KatanA #336の採用は公開後の別gateであり、独立hostで必要な公開前の効果を免除しない。

## 第一実装単位: Text Document Registry

非公開hostへUIを持たないTextDocumentRegistryを置く。privateなVec recordは入力raw
PathBufと既存FunctionalEditorHostを保持し、active indexもprivateとする。挿入順と
固定DocumentOpsのPathBuf PartialEq lookupを維持する。公開getterはreadonlyなactive
path/host、open count等だけとし、adapter/launcherへregistry/pathを移さない。

activate_text(path, read_only)は既存recordなら同じRc-backed hostをactivateし、disk存在や
内容を再確認しない。新規は既存with_fileの実読取が成功してからrecordを追加する。
失敗はtyped HostErrorを返し、registry/active/既存bufferを変更しない。reuse時のread_only
指定で既存documentの方針を上書きしない。Opened/Reusedを区別し、file loaderを複製しない。

activate_filename(path, read_only)は固定filenameと同じPath::exists gateを先に評価する。
falseはMissing/actionなし・registry無変更、trueはactivate_textへ委譲する。実読取失敗を
missing成功へ隠さない。既にmemory上にあるdeleted pathでも、filenameからはMissing、
無gateのactivate_textではReusedとなる。この差を明示回帰にする。

この単位はtext documentの保持/再利用だけである。binary/viewer document、close/tab UI、
modal close、view-mode、LogicalRow scroll、KUC input接続を完了扱いしない。load失敗後の
固定外側handler効果をregistryのtransactional errorへ置き換えない。新規caret位置は
既存with_fileの値を使うに留め、固定UI互換を証明したとはしない。

事前review後、実tempFSでempty/挿入順/複数file切替/raw identity/typed load error、
実core編集後のselection/revision/dirty/undo/redo/read_onlyとRc identity保持を検査する。
外部disk変更・削除後のreuse対filename exists gate、missing/directory/無効UTF8の実error、
失敗時のactive/path/count/既存host不変、file bytes無変更を検査する。
編集は既存State/core operationを呼ぶunitで、KUC実入力を行ったと偽らない。
商用処理にtest用setter/fault hookを足さず、型/AST/Clippy/実FS testは正式枠で回収する。
