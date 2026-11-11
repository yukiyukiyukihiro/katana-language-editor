# Query History

## 対象と所有

固定KatanA4f6a6287c650a38633c7baeb544a92e739c68567の
`crates/katana-core/src/search/types.rs:SearchHistory`に対応する履歴操作を追加する。
履歴instance、workspaceとの関連、永続化、modalの上限10と記録するタイミングは独立host。
UI-free KLE coreは再利用するquery履歴の操作だけを提供する。
KUCは表示、履歴のhover/選択、keyboard navigation、focus、IME、AccessKitを持つ。
adapter/launcherにはqueryや履歴を保持させない。undo/redoのEditingHistoryとも別の型にする。

これは先行のworkspace-content設計にある「履歴はhost所有」のinstance/data責務を
移すものではない。UI index、current selection、popup stateをcoreへ追加しない。
QueryHistory型だけを作り、未接続のhost/KUC modalや履歴永続化を完成扱いにしない。

## 公開API

`search::query_history::QueryHistory`、privateな`Vec<String>`を持つ。
Debug/Clone/Default/PartialEq/Eqとnewを提供し、外部のstruct literalやmutableなVec参照は
提供しない。既存EditingHistoryのprivate storeとconstructorに合わせる。

- `new() -> Self`は空履歴。Defaultと同じ。
- `terms(&self) -> &[String]`は保持順のread-only view。
- `remember(&mut self, term: &str, max_items: usize)`は固定push_termと同じ操作。
- `remove(&mut self, term: &str)`は固定remove_termと同じ完全一致削除。
- `clear(&mut self)`は全消去。

rememberはtrim後が空なら何もしない。空の入力ではmax_items=0でも既存履歴を消さない。
非空queryはtrimせずraw文字列の完全一致だけを除去し、先頭へ追加してmax_items件へtruncate。
case、空白、Unicode正規化、VS16を同一視しない。max_items=0で非空を記録すると空履歴になる。
max_itemsは呼出ごとに変えられ、上限変更はrememberが実際に記録する時だけ反映する。
removeは存在しない場合や空履歴でも無変更。clearは冪等。
capacityは保持する履歴件数のpolicyを意味し、Vecの内部allocation容量は公開契約にしない。

UI/file/OS依存、新規crate、検索実行、文書mutation、保存は加えない。
memory allocation以外の失敗条件や独自fallbackは導入しない。

## 検証

空/空白/Unicode空白、rawの前後空白、完全一致重複の先頭移動、大小文字の区別、
max0/1/10/usizeMAX、途中でのcapacity増減、空query時のcapacity維持、remove/clear、
clone独立、正確な⭐️と⭐/☆の区別を独立期待値でunit検査する。
公開constructor/terms/remember/remove/clearのdoctestも加える。

既存のstandalone authoring oracleで、実固定SearchHistoryと実QueryHistoryへ同じ
remember/remove/clearの列を渡し、各step後の全順序と全raw文字列を比較する。
期待値を移植実装から生成せず、既存referenceの直接依存graphのままで行う。
hostやKUCの新規依存をoracleへ加えないため、先行のKUC版競合は発生させない。

独立事前review、core/unit/doc/AST/strict Clippy、固定oracle比較、既存非退行を回収するまで
完了にしない。空履歴UI・keyboard操作・記録タイミングと上限10のhost接続は別未完。
