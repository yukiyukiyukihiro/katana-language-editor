"""候補作成と親検証で共有する固定入力。"""

from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
BASE = ROOT / 'tmp/acceptance/resolver-frame-builder-v1'
CONTROLLER = ROOT / 'scripts/testing/git_object_sdk/controller'
GUARD = CONTROLLER / 'resolver_guard.py'
CORRECTION = BASE.parent / 'dependency-resolver-next-preparation-20261024/PARENT-CORRECTION.md'
HISTORY = BASE.parent / 'gix-087-migration-evaluation-20261024/source-before.json'
OFFICIAL = {
    'katana-ui-core': BASE.parent / 'dependency-latest-audit-20261023/raw/20261023T145634Z-katana-ui-core.index.jsonl',
    **{name: BASE.parent / ('gix-087-migration-evaluation-20261024/registry/' + name + '.index.jsonl')
       for name in ('gix-odb', 'gix-pack', 'gix-zlib')},
}
CURRENT_SOURCE = BASE / 'CURRENT-SOURCE.json'
ADMISSION = ROOT / 'scripts/testing/runner_platform/collection-admission.json'
EDITS = {'Cargo.toml': (b'version = "=0.4.3"', b'version = "=0.4.4"'),
         'tools/katana-parity-check/Cargo.toml': (b'version = "=0.86.0"', b'version = "=0.87.0"')}
