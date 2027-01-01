"""Unit-fixture-only authentication of the eleven reviewed source repairs."""

import difflib
import hashlib
from pathlib import Path
import re

from .. import msrv_files as F
from . import normal_entry_fixtures as normal
from .fixture_partitions import historical_source


ROOT = Path(__file__).absolute().parents[4]
RESOURCES = Path('scripts/testing/runner_platform/resources')
REPAIRS = RESOURCES / 'sdk-fixture-repair-v1'
ORIGINAL = RESOURCES / 'sdk-alias-reviewed-fixtures.json'
MANIFEST_SHA256 = 'c688a52273ea27942261b9a68ae083123aafd269a62bf83ff21c09de392356d0'
BASELINE = {'sha256': '354913594c6754fc881b1555a5ed533a5736ff3cd9a9cc08d32bb8be901cab20',
            'size': 44212, 'entries': 164}
DIFF_FORMAT = {'context': 3, 'encoding': 'UTF-8', 'engine': 'stdlib difflib.unified_diff',
               'headers': 'a/<repo-path>, b/<repo-path>', 'lineterm': 'LF'}
PATHS = frozenset('scripts/testing/git_object_sdk/' + name for name in (
    'prefixedsupport/normal_entry_fixtures.py',
    'prefixedsupport/resolver_normal_fixtures.py',
    'prefixedsupport/resources/resolver-normal/pins.json',
    'prefixedsupport/msrv_fixtures.py',
    'test_audit.py', 'test_frame_builder.py', 'test_acceptance_adapter.py',
    'test_collector_adapter.py', 'test_collector_raw_binding.py',
    'test_git_v2.py', 'test_git_v3.py'))


def shape(value, fields):
    if type(value) is not dict or set(value) != set(fields.split()):
        raise ValueError('fixture repair fields differ')


def descriptor(value):
    shape(value, 'sha256 size')
    if (type(value['sha256']) is not str or
            re.fullmatch('[0-9a-f]{64}', value['sha256']) is None or
            type(value['size']) is not int or value['size'] < 0):
        raise ValueError('fixture repair descriptor differs')


def require_bytes(raw, expected):
    descriptor(expected)
    if (type(raw) is not bytes or len(raw) != expected['size'] or
            hashlib.sha256(raw).hexdigest() != expected['sha256']):
        raise ValueError('fixture repair bytes differ')


def baseline_rows(raw):
    require_bytes(raw, {key: BASELINE[key] for key in ('sha256', 'size')})
    value = F.decode(raw)
    rows = value['original164']
    if type(rows) is not list or len(rows) != BASELINE['entries']:
        raise ValueError('fixture repair original164 count differs')
    result = {}
    for row in rows:
        shape(row, 'path sha256 size')
        path = row['path']
        if type(path) is not str or path in result:
            raise ValueError('fixture repair original164 path differs')
        result[path] = {key: row[key] for key in ('sha256', 'size')}
        descriptor(result[path])
    return result


def entry_shape(record):
    shape(record, 'path before after diff')
    if type(record['path']) is not str or record['path'] not in PATHS:
        raise ValueError('fixture repair path differs')
    for key in ('before', 'after', 'diff'):
        descriptor(record[key])


def validate_manifest(raw, original_raw):
    # 認証hashとは独立に形式を検査し、陰性vectorがhash拒否だけで隠れないようにする。
    original = baseline_rows(original_raw)
    value = F.decode(raw)
    shape(value, 'schema baseline diff_format entries')
    if type(value['schema']) is not str or value['schema'] != 'sdk-fixture-repair-v1':
        raise ValueError('fixture repair schema differs')
    baseline = value['baseline']
    shape(baseline, 'sha256 size entries')
    descriptor({key: baseline[key] for key in ('sha256', 'size')})
    if type(baseline['entries']) is not int or baseline != BASELINE:
        raise ValueError('fixture repair baseline differs')
    format_ = value['diff_format']
    shape(format_, 'context encoding engine headers lineterm')
    if (type(format_['context']) is not int or
            any(type(format_[key]) is not str for key in DIFF_FORMAT if key != 'context') or
            format_ != DIFF_FORMAT):
        raise ValueError('fixture repair diff format differs')
    entries = value['entries']
    if type(entries) is not list or len(entries) != len(PATHS):
        raise ValueError('fixture repair entry count differs')
    seen = set()
    for record in entries:
        entry_shape(record)
        path = record['path']
        if path in seen or record['before'] != original[path]:
            raise ValueError('fixture repair duplicate path or original descriptor differs')
        seen.add(path)
    if seen != PATHS:
        raise ValueError('fixture repair path domain differs')
    return value


def load_manifest(root):
    root = F.safe(root, directory=True)
    original = normal.authenticated_bytes(F.safe(root / ORIGINAL), BASELINE['sha256'])
    raw = normal.authenticated_bytes(F.safe(root / REPAIRS / 'manifest.json'), MANIFEST_SHA256)
    return validate_manifest(raw, original), original


def validate_transition(record, before, after, diff):
    entry_shape(record)
    for key, raw in (('before', before), ('after', after), ('diff', diff)):
        require_bytes(raw, record[key])
    path = record['path']
    canonical = ''.join(difflib.unified_diff(
        before.decode('utf-8', errors='strict').splitlines(keepends=True),
        after.decode('utf-8', errors='strict').splitlines(keepends=True),
        fromfile='a/' + path, tofile='b/' + path, n=3, lineterm='\n')).encode('utf-8')
    if diff != canonical:
        raise ValueError('fixture repair canonical diff differs')
    return True


def load_transition(root, record):
    entry_shape(record)
    root = F.safe(root, directory=True)
    if root != ROOT:
        raise ValueError('fixture repair must read the actual source root')
    # 参照pathを入力から受け取らず、固定domainとSHA導出名だけを読む。
    objects = root / REPAIRS / 'objects'
    before = normal.authenticated_bytes(
        F.safe(objects / (record['before']['sha256'] + '.data')), record['before']['sha256'])
    diff = normal.authenticated_bytes(
        F.safe(objects / (record['diff']['sha256'] + '.diff')), record['diff']['sha256'])
    after = historical_source(root, record['path'], record['after']['sha256'])
    validate_transition(record, before, after, diff)
    return before, after, diff


def check_source(root, relative, expected):
    raw = historical_source(root, relative, expected)
    if hashlib.sha256(raw).hexdigest() != expected:
        raise ValueError("original fixture bytes differ: " + relative)
