# 静的inventoryのローカルimport解決

相対importを宣言済みASTだけで正規解決する。未知の継承を無視するfallbackは採用しない。
KUC/KatanAは編集せず、既存の収集・MRO・constructor拒否条件を維持する。

## 原因と禁止事項

現在のast_inventory.resolveはbindingのmodule文字列を単にpathへ置き換える。
event_records.EventClaimRejectedから.common.InventoryErrorと、event_test_support.EventFixture
から.collection_test_support.CollectionFixtureの相対importを実packageで解決できない。
通常のroot inventoryが拒否されており、KLE検査側の不足として対処する。

75新IDの準備に使われたin-memory fallbackはauthoritativeな結果として採用しない。
test methodがないから未知の継承を無視する例外、検査除外、未知classのplain扱い、
monkeypatch済みbuilderでの受入、admission自動更新は禁止する。

## 確定する解決規則

1. ASTのmoduleと現sourceのpackageを共有する純粋helperで解決する。
   importlib.util.resolve_nameとPurePosixPathによる文字列・構造処理を使い、
   import_module/find_spec/exec/evalや対象moduleのimportは行わない。
2. 探索対象は宣言済みtrees mapだけ。通常importはPython FileFinderと同じく
   package/__init__.pyをmodule.pyより先に選ぶ。両方の併存自体は曖昧ではなく、
   既存workspace_content_oracle_producerのpackageとCLI shimを削除・改名しない。
   この規則は通常importのAST解決だけで、明示filepath loaderの参照を勝手にpackageへ変えない。
   相対importのpackageは現sourceの親directoryから得る。root越え・空packageの
   相対importは拒否し、別の絶対importへfallbackしない。
3. resolveのMRO、rows_forのimported TestCase拒否、collection_safetyの
   constructor/MRO検査で同じ解決規則を使う。既知classを再帰して全baseを確認する。
   cycle/未知base/metaclass/動的class/継承testの明示mapping要件を緩めない。
4. sourceのmodule scopeにclass/import/function/代入等の同名bindingがあれば、SAFE_BASESの名前だけで
   builtinと見なさない。既存builtin許可と今回の入力fixtureに必要なbytesを、
   真にshadowされていないときだけ扱う。bytes自体をTestCaseと認証しない。
   関数内の同名localをmodule bindingと混同しない。helper内の同名class重複も曖昧として拒否する。
5. plain dataclassは引き続き非TestCaseのデータとして解析できる。
   ただしrunnable TestCaseのMROにdecorated mixinが入る場合は、生成constructorを
   ASTの空bodyだけで安全とせず起動前拒否する。既存magic/constructor禁止を維持する。
6. 名前のreexport、属性base等を今回無制限に解釈する仕様へ広げない。
   宣言された既存bounded文法で証明できない継承は明示拒否する。

## 実装と回帰

- 書込範囲は新しい純粋import解決helper、ast_inventoryとcollection_safetyの
  最小接続、凝集した新規静的回帰moduleのみ。既存unit body/assertionは変更しない。
- 正例はpackage内相対import、二段の相対継承chain、alias、package/__init__参照、
  既知exception/data classと新EventFixtureの宣言解析。parserと実tempFSだけを使う。
- 回帰では同名package/moduleの両方を宣言し、package側classだけを選ぶことと、
  package側がTestCaseならimported Caseとして拒否することを確認する。
  controlled tempFSに対するPathFinder.find_specのoriginをunitだけで照合してよいが、
  targetのimport/execやproduction helperでのfind_specは行わない。marker未実行も確認する。
- 負例はroot越え、未解決・循環、imported zero-method TestCase、
  継承test、local/importでshadowされたbuiltin名、相対継承先のconstructor/magic、
  runnable decorated mixin。既存拒否を残し、marker未実行を確認する。
- unmodified build_inventory(ROOT)でcurrent event75 IDを列挙できることを
  診断として回収する。件数は最新source集合から得て固定閾値にしない。
  新resolver自身のtest IDもpolicyと設計表へ同じbatchで追加する。
- 既存57・codec34・audit41・新resolver回帰のcombined実行、source前後一致、
  import-time review後の明示admission更新、fresh native collectionを別々に回収する。
  診断だけをbody実行やCI/native3OS/公開の成功へ変換しない。

親はこのbounded設計に沿った実装修復を承認する。最初に実装可能性を再点検し、
満たせない新たな曖昧性は検査を緩めず報告する。file200・関数30行を維持する。
Rust/Cargo/KRR/VM/cache/他repo/他chat/Git操作は今回の対象外。

## 初回root診断からの設計修正

最初の31専用unitは実0だったが、root診断は既存のpackage/CLI shim併存を拒否して実1。
「併存は曖昧」とした親の初稿がPythonの通常import規則と一致していなかった。
CPython3.14.3のimportlib/_bootstrap_external.py:1378-1400でpackage優先を読取確認し、
collection_bootstrap.OriginsもPathFinderを使用することを確認して上の規則へ修正した。
旧31件・root失敗は履歴として残す。衝突用unitの誤った期待だけを修正・補強し、
その他の拒否・既存132件・policy・admissionを維持してfresh再検証する。
