"""Private release contract candidate. No process, filesystem, or network I/O."""
from __future__ import annotations

from dataclasses import dataclass
import hashlib
import json
from pathlib import PurePosixPath
import posixpath
import re
from typing import Mapping

class PolicyError(ValueError):
    """A fail-closed KUC contract violation."""

SOURCE = 'registry+https://github.com/rust-lang/crates.io-index'
PACKAGE = 'katana-ui-core'
REQUIRED_FEATURES = frozenset({'egui', 'text-raster'})
TABLES = {'dependencies': None, 'dev-dependencies': 'dev', 'build-dependencies': 'build'}


def _require(condition: bool, message: str) -> None:
    if not condition:
        raise PolicyError('KUC release contract: ' + message)


def _object(value: object, label: str) -> dict:
    _require(type(value) is dict, label + ' must be an object')
    return value


def _text(value: object, label: str) -> str:
    _require(type(value) is str and bool(value), label + ' must be a nonempty string')
    return value


def _array(value: object, label: str) -> list:
    _require(type(value) is list, label + ' must be an array')
    return value


def _strings(value: object, label: str) -> tuple[str, ...]:
    values = tuple(_text(v, label) for v in _array(value, label))
    _require(len(set(values)) == len(values), label + ' contains duplicates')
    return values


def _fields(value: object, expected: set[str], label: str) -> dict:
    data = _object(value, label)
    _require(set(data) == expected, label + ' has missing or unknown fields')
    return data


def _sha(value: object) -> str:
    _require(type(value) is str and re.fullmatch('[0-9a-f]{64}', value) is not None,
             'invalid SHA256')
    return value


def _kind_target(kind: object, target: object) -> None:
    _require(kind is None or type(kind) is str and kind in ('dev', 'build'),
             'invalid dependency kind')
    _require(target is None or type(target) is str and bool(target),
             'invalid dependency target')


def _canonical_path_requirement(value: object) -> str:
    if value == '*':
        return '*'
    _require(type(value) is str, 'unsupported path dependency version requirement')
    match = re.fullmatch(r'([\^=]?)(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)', value)
    _require(match is not None,
             'unsupported path dependency version requirement (forwarder dependency): ' + value)
    operator, major, minor, patch = match.groups()
    return ('=' if operator == '=' else '^') + f'{major}.{minor}.{patch}'


def _path(value: object) -> str:
    value = _text(value, 'manifest path')
    path = PurePosixPath(value)
    _require(not path.is_absolute() and '..' not in path.parts and str(path) == value
             and path.name == 'Cargo.toml', 'invalid relative manifest path')
    return value


def _json(raw: bytes) -> object:
    def pairs(items: list) -> dict:
        result = {}
        for key, value in items:
            _require(key not in result, 'duplicate JSON key: ' + key)
            result[key] = value
        return result

    def constant(value: str) -> None:
        raise PolicyError('KUC release contract: nonfinite JSON value ' + value)

    _require(type(raw) is bytes, 'JSON boundary must be bytes')
    try:
        return json.loads(raw.decode('utf-8'), object_pairs_hook=pairs, parse_constant=constant)
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise PolicyError('KUC release contract: malformed JSON') from exc


@dataclass(frozen=True)
class MetadataContext:
    cargo_version: str
    host: str
    platform: str
    profile: str
    features: tuple[str, ...]
    all_features: bool
    no_default_features: bool


def _context(value: object) -> MetadataContext:
    data = _fields(value, {'cargo_version', 'host', 'platform', 'profile', 'features',
                           'all_features', 'no_default_features', 'locked',
                           'no_deps', 'format_version'}, 'metadata context')
    for name in ('all_features', 'no_default_features', 'locked', 'no_deps'):
        _require(type(data[name]) is bool, 'context boolean type: ' + name)
    _require(data['locked'] and not data['no_deps'], 'full locked metadata required')
    _require(type(data['format_version']) is int and data['format_version'] == 1,
             'metadata format must be integer 1')
    return MetadataContext(*(_text(data[k], k) for k in
                            ('cargo_version', 'host', 'platform', 'profile')),
                           _strings(data['features'], 'context features'),
                           data['all_features'], data['no_default_features'])


@dataclass(frozen=True)
class ReleaseContract:
    schema_version: int
    release: str
    package: str
    exact_registry_version: str
    source: str
    checksum: str
    direct_features: tuple[str, ...]
    resolved_feature_union: tuple[str, ...]
    manifests: tuple[tuple[str, str], ...]
    lock_sha256: str
    metadata_context: MetadataContext


def parse_contract(raw: bytes) -> ReleaseContract:
    data = _fields(_json(raw), set(ReleaseContract.__dataclass_fields__), 'contract')
    _require(type(data['schema_version']) is int and data['schema_version'] == 2,
             'unsupported schema version')
    for key in ('release', 'exact_registry_version'):
        _require(type(data[key]) is str and re.fullmatch(r'\d+\.\d+\.\d+(?:-[0-9A-Za-z.-]+)?', data[key])
                 is not None, 'invalid exact version: ' + key)
    _require(data['package'] == PACKAGE and data['source'] == SOURCE, 'wrong package or registry')
    manifests = _object(data['manifests'], 'manifests')
    _require('Cargo.toml' in manifests, 'root manifest pin missing')
    direct = _strings(data['direct_features'], 'direct features')
    resolved = _strings(data['resolved_feature_union'], 'resolved feature union')
    _require(REQUIRED_FEATURES <= set(direct), 'egui/text-raster required in contract')
    _require(set(direct) <= set(resolved), 'direct features missing from approved union')
    return ReleaseContract(data['schema_version'], data['release'], PACKAGE,
                           data['exact_registry_version'], SOURCE, _sha(data['checksum']),
                           direct, resolved,
                           tuple(sorted((_path(p), _sha(s)) for p, s in manifests.items())),
                           _sha(data['lock_sha256']),
                           _context(data['metadata_context']))


@dataclass(frozen=True)
class ValidationReceipt:
    contract: ReleaseContract
    metadata_sha256: str
    metadata_context: MetadataContext

    @property
    def package(self) -> str:
        return self.contract.package

    @property
    def exact_registry_version(self) -> str:
        return self.contract.exact_registry_version


def _toml(raw: bytes) -> dict:
    # TOML の重複拒否は標準 parser に委ね、3.9 の import 時には要求しない。
    import tomllib
    _require(type(raw) is bytes, 'TOML boundary must be bytes')
    try:
        return tomllib.loads(raw.decode('utf-8'))
    except (UnicodeDecodeError, tomllib.TOMLDecodeError) as exc:
        raise PolicyError('KUC release contract: malformed TOML') from exc


def _tables(document: dict):
    for table, kind in TABLES.items():
        if table in document:
            yield kind, None, _object(document[table], table)
    for target, tables in _object(document.get('target', {}), 'target').items():
        _text(target, 'target expression')
        for table, kind in TABLES.items():
            if table in _object(tables, 'target tables'):
                yield kind, target, _object(tables[table], table)


def _identity(alias: str, spec: object) -> str:
    _text(alias, 'dependency alias')
    if type(spec) is str:
        return alias
    return _text(_object(spec, 'dependency').get('package', alias), 'dependency package')


def _overrides(document: dict) -> None:
    for entries in _object(document.get('patch', {}), 'patch').values():
        for alias, spec in _object(entries, 'patch entries').items():
            _require(_identity(alias, spec) != PACKAGE and alias != PACKAGE,
                     'KUC patch override forbidden')
    # source-qualified Package ID Spec の独自解釈で迂回を作らない。
    _require(not _object(document.get('replace', {}), 'replace'),
             'release replace override forbidden')


def _declaration(spec: object, contract: ReleaseContract) -> tuple[str, ...]:
    if type(spec) is str:
        spec = {'version': spec}
    data = _object(spec, 'KUC declaration')
    _require(set(data) <= {'package', 'version', 'features', 'default-features', 'optional', 'registry'},
             'KUC declaration has forbidden source or unknown fields')
    _require(data.get('version') == '=' + contract.exact_registry_version,
             'KUC declaration must pin exact contract version')
    _require(data.get('registry', 'crates-io') == 'crates-io', 'KUC alternate registry forbidden')
    for key in ('default-features', 'optional'):
        if key in data:
            _require(type(data[key]) is bool, 'invalid KUC boolean: ' + key)
    return _strings(data.get('features', []), 'dependency features')


def _feature_map(value: object) -> dict[str, tuple[str, ...]]:
    return {_text(name, 'feature name'): tuple(sorted(_strings(items, 'feature mapping')))
            for name, items in _object(value, 'feature map').items()}


def _manifest_feature_map(document: dict) -> dict[str, tuple[str, ...]]:
    features = _feature_map(document.get('features', {}))
    # Cargo は dep: で明示的に隠していない optional 依存へ暗黙 feature を補う。
    hidden = {item[4:] for items in features.values() for item in items if item.startswith('dep:')}
    for _, _, entries in _tables(document):
        for alias, spec in entries.items():
            if type(spec) is dict and spec.get('optional') is True and alias not in hidden:
                features.setdefault(alias, ('dep:' + alias,))
    return features


def _validate_feature_map(document: dict, package: dict, node: dict,
                          aliases: set[str], contract: ReleaseContract) -> bool:
    expected = _manifest_feature_map(document)
    _require(_feature_map(package.get('features')) == expected,
             'metadata feature map differs from authenticated manifest')
    active = set(_strings(node.get('features'), 'consumer resolved features'))
    _require(active <= set(expected), 'consumer resolved features outside manifest feature map')
    forwards_kuc = False
    for values in expected.values():
        for value in values:
            alias, separator, feature = value.partition('/')
            if separator and alias.removesuffix('?') in aliases:
                forwards_kuc = True
                _require(bool(feature) and feature in contract.resolved_feature_union,
                         'forwarded KUC feature outside approved union')
    return forwards_kuc


def _validate_forwarder_links(manifests: dict, member_paths: dict, packages: dict,
                              nodes: dict, forwarders: set[str]) -> None:
    forwarder_ids = {member_paths[path] for path in forwarders}
    expected_declarations = []
    expected_edges = []
    for path, pid in member_paths.items():
        for kind, target, entries in _tables(manifests[path]):
            for alias, spec in entries.items():
                if type(spec) is not dict or 'path' not in spec:
                    continue
                destination = posixpath.normpath(posixpath.join(
                    str(PurePosixPath(path).parent), _text(spec['path'], 'local dependency path'),
                    'Cargo.toml'))
                if destination not in forwarders:
                    continue
                target_id = member_paths[destination]
                target_package = packages[target_id]
                expected_declarations.append((pid, alias, target_id, kind, target))
                _require(_identity(alias, spec) == target_package.get('name'),
                         'forwarder package mapping mismatch')
                declarations = [d for d in _array(packages[pid].get('dependencies'), 'dependencies')
                                if _object(d, 'dependency').get('path')
                                == target_package.get('manifest_path', '')[:-len('/Cargo.toml')]]
                matching = [d for d in declarations
                            if (d.get('rename') or d['name']) == alias
                            and d.get('kind') == kind and d.get('target') == target]
                _require(len(matching) == 1,
                         'forwarder dependency declaration missing/duplicate')
                dep = matching[0]
                features = set(_strings(spec.get('features', []), 'forwarder features'))
                _require(set(_strings(dep.get('features'), 'metadata forwarder features')) == features,
                         'forwarder dependency features mismatch')
                _require(dep.get('source') is None
                         and dep.get('path') == target_package.get('manifest_path', '')[:-len('/Cargo.toml')]
                         and _canonical_path_requirement(dep.get('req'))
                         == _canonical_path_requirement(spec.get('version', '*'))
                         and type(dep.get('optional')) is bool
                         and dep['optional'] == spec.get('optional', False)
                         and type(dep.get('uses_default_features')) is bool
                         and dep['uses_default_features'] == spec.get('default-features', True),
                         'forwarder dependency identity/flags mismatch')
                _require(features <= set(_manifest_feature_map(manifests[destination])),
                         'forwarder requested feature missing from manifest map')
                _require(pid in nodes and target_id in nodes, 'forwarder resolve node missing')
                expected_edges.append((pid, alias.replace('-', '_'), target_id, kind, target))
                _require(features <= set(_strings(nodes[target_id].get('features'), 'forwarder active features')),
                         'forwarder requested features not resolved')

    declaration_aliases = {pid: {alias for consumer, alias, *_ in expected_declarations
                                 if consumer == pid} for pid in member_paths.values()}
    forwarder_paths = {packages[member_paths[path]]['manifest_path'][:-len('/Cargo.toml')]:
                      member_paths[path] for path in forwarders}
    actual_declarations = []
    for pid in member_paths.values():
        package = packages[pid]
        for value in _array(package.get('dependencies'), 'dependencies'):
            dep = _object(value, 'dependency')
            alias = dep.get('rename') or dep.get('name')
            local_path = dep.get('path')
            if alias not in declaration_aliases[pid] and local_path not in forwarder_paths:
                continue
            _text(alias, 'forwarder declaration alias')
            _kind_target(dep.get('kind'), dep.get('target'))
            actual_declarations.append((pid, alias, forwarder_paths.get(local_path),
                                        dep.get('kind'), dep.get('target')))
    _require(len(actual_declarations) == len(set(actual_declarations))
             and set(actual_declarations) == set(expected_declarations)
             and len(actual_declarations) == len(expected_declarations),
             'forwarder dependency declaration set mismatch')

    edge_aliases = {pid: {alias for consumer, alias, *_ in expected_edges if consumer == pid}
                    for pid in member_paths.values()}
    actual_edges = []
    seen_edges = set()
    for pid in member_paths.values():
        for edge_value in _array(nodes[pid].get('deps'), 'forwarder edges'):
            edge = _object(edge_value, 'edge')
            target_id = edge.get('pkg')
            alias = edge.get('name')
            if alias not in edge_aliases[pid] and target_id not in forwarder_ids:
                continue
            _text(alias, 'forwarder edge alias')
            _text(target_id, 'forwarder edge target')
            key = (pid, alias, target_id)
            _require(key not in seen_edges, 'forwarder resolved edge mismatch: duplicate forwarder edge')
            seen_edges.add(key)
            kinds = _array(edge.get('dep_kinds'), 'forwarder edge kinds')
            _require(bool(kinds), 'forwarder resolved edge mismatch: forwarder edge kinds empty')
            for item in kinds:
                item = _fields(item, {'kind', 'target'}, 'forwarder edge kind')
                _kind_target(item['kind'], item['target'])
                actual_edges.append((pid, alias, target_id,
                                     item['kind'], item['target']))
    _require(len(actual_edges) == len(set(actual_edges))
             and set(actual_edges) == set(expected_edges)
             and len(actual_edges) == len(expected_edges),
             'forwarder resolved edge mismatch')


def validate_release_contract(contract_raw: bytes, manifests_raw: Mapping[str, bytes],
                              lock_raw: bytes, metadata_raw: bytes, *, release: str,
                              metadata_context: dict) -> ValidationReceipt:
    contract = parse_contract(contract_raw)
    _require(type(lock_raw) is bytes and type(metadata_raw) is bytes,
             'lock/metadata boundary must be bytes')
    _require(release == contract.release, 'release mismatch')
    _require(_context(metadata_context) == contract.metadata_context, 'metadata context mismatch')
    pins = dict(contract.manifests)
    _require(set(manifests_raw) == set(pins), 'manifest inventory mismatch')
    for path, raw in manifests_raw.items():
        _require(type(raw) is bytes and hashlib.sha256(raw).hexdigest() == pins[path],
                 'manifest SHA mismatch: ' + path)
    _require(hashlib.sha256(lock_raw).hexdigest() == contract.lock_sha256, 'lock SHA mismatch')
    manifests = {p: _toml(raw) for p, raw in manifests_raw.items()}
    lock = _toml(lock_raw)
    metadata = _object(_json(metadata_raw), 'metadata')
    _require(type(metadata.get('version')) is int and metadata['version'] == 1, 'metadata version mismatch')
    root = manifests['Cargo.toml']
    workspace = _object(root.get('workspace', {}), 'workspace')
    shared = _object(workspace.get('dependencies', {}), 'workspace dependencies')
    for document in manifests.values():
        _overrides(document)
    root_declarations = 0
    for alias, spec in shared.items():
        if _identity(alias, spec) == PACKAGE:
            root_declarations += 1
            _require(type(spec) is not dict or 'optional' not in spec,
                     'workspace KUC dependency cannot be optional')
            _require(set(_declaration(spec, contract)) == set(contract.direct_features),
                     'workspace direct features differ')
    _require(root_declarations > 0, 'root KUC declaration missing')

    locked = [_object(p, 'lock package') for p in _array(lock.get('package'), 'lock packages')]
    kuc = [p for p in locked if p.get('name') == PACKAGE]
    _require(len(kuc) == 1, 'lock must contain exactly one KUC package')
    _require(all(kuc[0].get(k) == v for k, v in
                 {'version': contract.exact_registry_version, 'source': SOURCE,
                  'checksum': contract.checksum}.items()), 'lock registry/version/checksum mismatch')

    packages = {}
    for p in _array(metadata.get('packages'), 'metadata packages'):
        p = _object(p, 'metadata package')
        pid = _text(p.get('id'), 'package ID')
        _require(pid not in packages, 'duplicate metadata package ID')
        packages[pid] = p
    candidates = [p for p in packages.values() if p.get('name') == PACKAGE]
    _require(len(candidates) == 1, 'metadata must contain exactly one KUC package')
    package = candidates[0]
    _require(package.get('source') == SOURCE and package.get('version') == contract.exact_registry_version,
             'metadata KUC identity mismatch')
    package_id = package['id']
    # Cargo ID は opaque。name/version/source を持つ package record から同一 ID を比較する。
    members = _strings(metadata.get('workspace_members'), 'workspace members')
    _require(bool(members) and all(p in packages for p in members), 'missing workspace package')
    workspace_root = _text(metadata.get('workspace_root'), 'workspace root').rstrip('/')
    member_paths = {}
    for pid in members:
        path = _text(packages[pid].get('manifest_path'), 'member manifest')
        prefix = workspace_root + '/'
        _require(path.startswith(prefix), 'workspace member outside root')
        relative = _path(path[len(prefix):])
        _require(relative not in member_paths, 'duplicate member manifest')
        member_paths[relative] = pid
    expected_members = {p for p, d in manifests.items() if 'package' in d}
    _require(set(member_paths) == expected_members, 'workspace manifest coverage mismatch')
    nodes = {}
    resolve = _object(metadata.get('resolve'), 'full metadata resolve')
    for node in _array(resolve.get('nodes'), 'resolve nodes'):
        node = _object(node, 'resolve node')
        nid = _text(node.get('id'), 'node ID')
        _require(nid not in nodes and nid in packages, 'duplicate or unknown resolve node')
        nodes[nid] = node
    _require(package_id in nodes, 'KUC resolved node missing')
    _require(set(_strings(nodes[package_id].get('features'), 'resolved features'))
             == set(contract.resolved_feature_union), 'resolved feature union mismatch')

    consumers = 0
    forwarders = set()
    for path, pid in member_paths.items():
        document = manifests[path]
        p = packages[pid]
        _require(_object(document.get('package'), 'manifest package').get('name') == p.get('name'),
                 'workspace package name mismatch')
        expected = {}
        expected_flags = {}
        for kind, target, entries in _tables(document):
            for alias, spec in entries.items():
                if type(spec) is dict and spec.get('workspace') is True:
                    _require(alias in shared, 'workspace dependency inheritance missing')
                    inherited = shared[alias]
                    identity = _identity(alias, inherited)
                    if identity == PACKAGE or _identity(alias, spec) == PACKAGE:
                        _require(set(spec) <= {'workspace', 'features', 'optional'},
                                 'invalid KUC workspace inheritance override')
                        if 'optional' in spec:
                            _require(type(spec['optional']) is bool, 'invalid inherited optional')
                        features = set(_declaration(inherited, contract)) | set(
                            _strings(spec.get('features', []), 'inherited features'))
                        base = inherited if type(inherited) is dict else {}
                        flags = (spec.get('optional', False), base.get('default-features', True))
                    else:
                        continue
                else:
                    identity = _identity(alias, spec)
                    if identity != PACKAGE:
                        continue
                    features = set(_declaration(spec, contract))
                    base = spec if type(spec) is dict else {}
                    flags = (base.get('optional', False), base.get('default-features', True))
                _require(REQUIRED_FEATURES <= features, 'consumer required features missing')
                if path == 'Cargo.toml':
                    _require(features == set(contract.direct_features), 'root direct features differ')
                _require(features <= set(contract.resolved_feature_union),
                         'consumer features outside approved union')
                expected[(alias, kind, target)] = features
                expected_flags[(alias, kind, target)] = flags
        declarations = {}
        for dep in _array(p.get('dependencies'), 'metadata dependency declarations'):
            dep = _object(dep, 'metadata dependency')
            if dep.get('name') != PACKAGE:
                continue
            _require(dep.get('source') == SOURCE and dep.get('path') is None
                     and dep.get('registry') in (None, 'https://github.com/rust-lang/crates.io-index')
                     and dep.get('req') == '=' + contract.exact_registry_version,
                     'metadata dependency source/version mismatch')
            alias = dep.get('rename') if dep.get('rename') is not None else PACKAGE
            _text(alias, 'dependency rename')
            _kind_target(dep.get('kind'), dep.get('target'))
            key = (alias, dep.get('kind'), dep.get('target'))
            _require(key not in declarations and key in expected, 'unexpected metadata KUC declaration')
            _require(type(dep.get('optional')) is bool
                     and type(dep.get('uses_default_features')) is bool
                     and (dep['optional'], dep['uses_default_features']) == expected_flags[key],
                     'metadata dependency optional/default-features mismatch')
            _require(set(_strings(dep.get('features'), 'metadata direct features')) == expected[key],
                     'metadata direct features mismatch')
            declarations[key] = dep
        _require(set(declarations) == set(expected), 'metadata consumer declarations missing')
        _require(pid in nodes, 'workspace resolve node missing')
        if expected:
            if _validate_feature_map(document, p, nodes[pid],
                                     {alias for alias, _, _ in expected}, contract):
                forwarders.add(path)
        edges = {}
        for edge in _array(nodes[pid].get('deps'), 'resolved dependency edges'):
            edge = _object(edge, 'resolved dependency edge')
            eid = _text(edge.get('pkg'), 'edge package ID')
            name = _text(edge.get('name'), 'edge name')
            relevant = eid == package_id or any(name == a.replace('-', '_') for a, _, _ in expected)
            if not relevant:
                continue
            _require(eid == package_id, 'KUC edge connects a different package ID')
            kinds = _array(edge.get('dep_kinds'), 'edge dep_kinds')
            _require(bool(kinds), 'empty KUC edge dep_kinds')
            for item in kinds:
                item = _fields(item, {'kind', 'target'}, 'edge kind/target')
                _kind_target(item['kind'], item['target'])
                key = (name, item['kind'], item['target'])
                _require(key not in edges, 'duplicate KUC edge kind/target')
                edges[key] = eid
        normalized = {(alias.replace('-', '_'), kind, target) for alias, kind, target in expected}
        _require(len(normalized) == len(expected), 'ambiguous normalized KUC aliases')
        _require(set(edges) == normalized, 'KUC consumer edge kind/target coverage mismatch')
        consumers += bool(expected)
    _require(consumers > 0, 'no workspace direct KUC consumer')
    _validate_forwarder_links(manifests, member_paths, packages, nodes, forwarders)
    return ValidationReceipt(contract, hashlib.sha256(metadata_raw).hexdigest(),
                             _context(metadata_context))
