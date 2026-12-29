"""旧原本・承認済み遷移と負例の照合。"""

from copy import deepcopy
import hashlib
import json
from pathlib import Path
import tempfile
from typing import NamedTuple
from unittest.mock import patch

from .. import msrv_files as F
from . import fixture_source_repairs as repairs, msrv_fixtures as relocation


def reviewed_fixtures(root):
    path = root / 'scripts/testing/runner_platform/resources/sdk-alias-reviewed-fixtures.json'
    raw = path.read_bytes()
    if hashlib.sha256(raw).hexdigest() != '354913594c6754fc881b1555a5ed533a5736ff3cd9a9cc08d32bb8be901cab20':
        raise ValueError('reviewed SDK fixture identity differs')
    return json.loads(raw)


def check_relocation(self):
    original = {'a/b': {'tilde~key': ['old', {'x/y': 7}]}, 'tail': ['keep']}
    changes = [
        {'pointer': '/a~1b/tilde~0key/0', 'before': 'old'},
        {'pointer': '/a~1b/tilde~0key/1/x~1y', 'before': 7},
        {'pointer': '/tail/0', 'before': 'first'},
        {'pointer': '/tail/0', 'before': 'last'},
    ]
    relocated = {'a/b': {'tilde~key': ['new', {'x/y': 9}]}, 'tail': ['changed']}
    relocated_before = deepcopy(relocated)
    with patch.object(relocation, '_restore_from_map', wraps=relocation._restore_from_map) as recursive:
        restored = relocation._restore(relocated, '', changes)
    mappings = [call.args[2] for call in recursive.call_args_list]
    self.assertGreater(len(mappings), 1)
    self.assertTrue(all(mapping is mappings[0] for mapping in mappings))
    self.assertEqual(restored, original | {'tail': ['last']})
    self.assertEqual(relocated, relocated_before)


def verify_negative_cases(self, root, run, repair_manifest, original_raw, records, transitions):
    def encoded(value):
        return json.dumps(value, allow_nan=False).encode('utf-8')

    self.assertEqual(repairs.validate_manifest(encoded(repair_manifest), original_raw), repair_manifest)
    # loaderの認証拒否と、hashに依存しないschema拒否を別々に通す。
    authenticated_raw = repairs.normal.authenticated_bytes(
        F.safe(root / repairs.REPAIRS / 'manifest.json'), repairs.MANIFEST_SHA256)
    with tempfile.TemporaryDirectory(dir=run / 'scratch') as directory:
        fixture_root = Path(directory)
        for relative, raw in ((repairs.ORIGINAL, original_raw),
                              (repairs.REPAIRS / 'manifest.json', authenticated_raw)):
            target = fixture_root / relative
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(raw)
        self.assertEqual(repairs.load_manifest(fixture_root), (repair_manifest, original_raw))
        (fixture_root / repairs.REPAIRS / 'manifest.json').write_bytes(authenticated_raw + b' ')
        with self.assertRaisesRegex(ValueError, 'fixture controller changed: manifest.json'):
            repairs.load_manifest(fixture_root)
    for raw in (original_raw + b' ', original_raw[:-1]):
        with self.assertRaisesRegex(ValueError, 'fixture repair bytes differ'):
            repairs.validate_manifest(encoded(repair_manifest), raw)

    mutations = []
    for location in ('manifest', 'baseline', 'diff_format', 'entry', 'before', 'after', 'diff'):
        nodes = {'manifest': repair_manifest, 'baseline': repair_manifest['baseline'],
                 'diff_format': repair_manifest['diff_format'], 'entry': repair_manifest['entries'][0],
                 **{key: repair_manifest['entries'][0][key] for key in ('before', 'after', 'diff')}}
        for missing in (None, *nodes[location]):
            value = deepcopy(repair_manifest)
            node = {'manifest': value, 'baseline': value['baseline'],
                    'diff_format': value['diff_format'], 'entry': value['entries'][0],
                    **{key: value['entries'][0][key] for key in ('before', 'after', 'diff')}}[location]
            if missing is None:
                node['foreign'] = 'not admitted'
            else:
                node.pop(missing)
            mutations.append(value)
    for key, bad in (('schema', 'unknown'), ('schema', True), ('entries', {}), ('baseline', []),
                     ('diff_format', None)):
        mutations.append({**deepcopy(repair_manifest), key: bad})
    for key, bad in (('entries', True), ('entries', 163), ('sha256', '0' * 64), ('size', 44213)):
        value = deepcopy(repair_manifest)
        value['baseline'][key] = bad
        mutations.append(value)
    for key, bad in (('context', True), ('context', 4), ('encoding', 'latin-1'),
                     ('engine', 'patch'), ('headers', 'foreign'), ('lineterm', 'CRLF')):
        value = deepcopy(repair_manifest)
        value['diff_format'][key] = bad
        mutations.append(value)
    for path in ('foreign.py', '../test_audit.py', '/test_audit.py', True):
        value = deepcopy(repair_manifest)
        value['entries'][0]['path'] = path
        mutations.append(value)
    for entries in (repair_manifest['entries'][:-1], repair_manifest['entries'] + [repair_manifest['entries'][0]],
                    [repair_manifest['entries'][0]] * 4, [None] * 4):
        mutations.append({**deepcopy(repair_manifest), 'entries': entries})
    for key in ('before', 'after', 'diff'):
        for field, bad in (('sha256', True), ('sha256', 'A' * 64), ('sha256', 'a' * 63),
                           ('sha256', 'g' * 64), ('size', True), ('size', -1),
                           ('size', '1'), ('size', 1.5)):
            value = deepcopy(repair_manifest)
            value['entries'][0][key][field] = bad
            mutations.append(value)
        value = deepcopy(repair_manifest)
        value['entries'][0][key] = []
        mutations.append(value)
    for field, bad in (('sha256', '0' * 64), ('size', repair_manifest['entries'][0]['before']['size'] + 1)):
        value = deepcopy(repair_manifest)
        value['entries'][0]['before'][field] = bad
        mutations.append(value)
    for value in mutations:
        with self.assertRaises(ValueError):
            repairs.validate_manifest(encoded(value), original_raw)
    manifest_raw = encoded(repair_manifest)
    for raw in (b'{"schema":"sdk-fixture-repair-v1",' + manifest_raw[1:],
                manifest_raw.replace(b'"size": ', b'"size": 0, "size": ', 1)):
        with self.assertRaisesRegex(ValueError, 'duplicate JSON key'):
            repairs.validate_manifest(raw, original_raw)
    for relative, record in records.items():
        for index, key in enumerate(('before', 'after', 'diff')):
            altered = list(transitions[relative])
            altered[index] += b'\n'
            with self.assertRaisesRegex(ValueError, 'fixture repair bytes differ'):
                repairs.validate_transition(record, *altered)
            resealed = deepcopy(record)
            resealed[key] = {'sha256': hashlib.sha256(altered[index]).hexdigest(), 'size': len(altered[index])}
            with self.assertRaisesRegex(ValueError, 'fixture repair canonical diff differs'):
                repairs.validate_transition(resealed, *altered)


def protected(self, pins, reviewed):
    authorized = {'scripts/testing/git_object_sdk/' + name for name in (
        'README.md', 'acceptance.py', 'msrv_capture.py', 'msrv_capture_context.py',
        'msrv_git_collect.py', 'msrv_git_verify.py', 'msrv_join.py', 'msrv_state.py',
        'test_lock_sources.py')}
    self.assertEqual(len(pins), 164)
    self.assertEqual(len(set(pins) - authorized), 155)
    protected = {p: h for p, h in pins.items() if p.startswith("scripts/testing/git_object_sdk/") and (
        "/test" in p or "/contracts/" in p or "/controller/" in p or "/prefixedsupport/resources/" in p)}
    self.assertTrue(protected)
    return {name: reviewed[name] if name in authorized else sha for name, sha in protected.items()}


class Baseline(NamedTuple):
    root: Path
    protected: dict
    manifest: dict
    original_raw: bytes
    records: dict
    transitions: dict


def baseline(self, source):
    root = Path(source).resolve().parents[3]
    from runner_platform.collection_admission import admission
    from runner_platform.collection_contract import ADMISSION
    fixture = reviewed_fixtures(root)
    pins = {row['path']: row['sha256'] for row in fixture['original164']}
    admission(root)
    reviewed = {row['path']: row['sha256'] for row in json.loads((root / ADMISSION).read_bytes())['files']}
    targets = protected(self, pins, reviewed)
    repair_manifest, original_raw = repairs.load_manifest(root)
    records = {row['path']: row for row in repair_manifest['entries']}
    transitions = {}
    for relative, record in records.items():
        transitions[relative] = repairs.load_transition(root, record)
        self.assertTrue(repairs.validate_transition(record, *transitions[relative]))
    check_relocation(self)
    return Baseline(root, targets, repair_manifest, original_raw, records, transitions)


def check_source(self, base, relative, expected):
    if relative in base.records:
        self.assertTrue(repairs.validate_transition(base.records[relative], *base.transitions[relative]))
    else:
        repairs.check_source(base.root, relative, expected)


def reject_changes(self, run, base):
    verify_negative_cases(self, base.root, run, base.manifest, base.original_raw, base.records, base.transitions)
