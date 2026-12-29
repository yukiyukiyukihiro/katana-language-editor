"""Authenticated manifests, lockfile, and metadata contract validation."""
from __future__ import annotations

import hashlib
from typing import Mapping

from release_kuc_contract_forwarders import validate_forwarder_links
from release_kuc_contract_support import _declaration, _identity
from release_kuc_contract_support import _manifest_feature_map, _overrides, _tables, _toml
from release_kuc_contract_types import PACKAGE, SOURCE, ValidationReceipt, _array, _context
from release_kuc_contract_types import _fields, _json, _kind_target, _object, _path, _require
from release_kuc_contract_types import _strings, _text
from release_kuc_contract_types import parse_contract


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
    shared = _object(_object(root.get('workspace', {}), 'workspace').get('dependencies', {}),
                     'workspace dependencies')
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
    for package in _array(metadata.get('packages'), 'metadata packages'):
        package = _object(package, 'metadata package')
        pid = _text(package.get('id'), 'package ID')
        _require(pid not in packages, 'duplicate metadata package ID')
        packages[pid] = package
    candidates = [p for p in packages.values() if p.get('name') == PACKAGE]
    _require(len(candidates) == 1, 'metadata must contain exactly one KUC package')
    package = candidates[0]
    _require(package.get('source') == SOURCE and package.get('version') == contract.exact_registry_version,
             'metadata KUC identity mismatch')
    package_id = package['id']
    members = _strings(metadata.get('workspace_members'), 'workspace members')
    _require(bool(members) and all(p in packages for p in members), 'missing workspace package')
    workspace_root = _text(metadata.get('workspace_root'), 'workspace root').rstrip('/')
    member_paths = {}
    for pid in members:
        path = _text(packages[pid].get('manifest_path'), 'member manifest')
        _require(path.startswith(workspace_root + '/'), 'workspace member outside root')
        relative = _path(path[len(workspace_root) + 1:])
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

    consumers, forwarders = 0, set()
    for path, pid in member_paths.items():
        document, current = manifests[path], packages[pid]
        _require(_object(document.get('package'), 'manifest package').get('name') == current.get('name'),
                 'workspace package name mismatch')
        expected, expected_flags = {}, {}
        for kind, target, entries in _tables(document):
            for alias, spec in entries.items():
                if type(spec) is dict and spec.get('workspace') is True:
                    _require(alias in shared, 'workspace dependency inheritance missing')
                    inherited = shared[alias]
                    if _identity(alias, inherited) != PACKAGE and _identity(alias, spec) != PACKAGE:
                        continue
                    _require(set(spec) <= {'workspace', 'features', 'optional'},
                             'invalid KUC workspace inheritance override')
                    if 'optional' in spec:
                        _require(type(spec['optional']) is bool, 'invalid inherited optional')
                    features = set(_declaration(inherited, contract)) | set(
                        _strings(spec.get('features', []), 'inherited features'))
                    base, flags = inherited if type(inherited) is dict else {}, (
                        spec.get('optional', False), (inherited if type(inherited) is dict else {}).get('default-features', True))
                else:
                    if _identity(alias, spec) != PACKAGE:
                        continue
                    features = set(_declaration(spec, contract))
                    base, flags = spec if type(spec) is dict else {}, (
                        (spec if type(spec) is dict else {}).get('optional', False),
                        (spec if type(spec) is dict else {}).get('default-features', True))
                _require({'egui', 'text-raster'} <= features, 'consumer required features missing')
                if path == 'Cargo.toml':
                    _require(features == set(contract.direct_features), 'root direct features differ')
                _require(features <= set(contract.resolved_feature_union), 'consumer features outside approved union')
                expected[(alias, kind, target)], expected_flags[(alias, kind, target)] = features, flags
        _validate_consumer_metadata(current, nodes[pid], expected, expected_flags, contract, package_id)
        if expected and _validate_consumer_features(document, current, nodes[pid], expected, contract):
            forwarders.add(path)
        consumers += bool(expected)
    _require(consumers > 0, 'no workspace direct KUC consumer')
    validate_forwarder_links(manifests, member_paths, packages, nodes, forwarders)
    return ValidationReceipt(contract, hashlib.sha256(metadata_raw).hexdigest(), _context(metadata_context))


def _validate_consumer_metadata(package, node, expected, expected_flags, contract, package_id):
    declarations = {}
    for dep in _array(package.get('dependencies'), 'metadata dependency declarations'):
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
        _require(type(dep.get('optional')) is bool and type(dep.get('uses_default_features')) is bool
                 and (dep['optional'], dep['uses_default_features']) == expected_flags[key],
                 'metadata dependency optional/default-features mismatch')
        _require(set(_strings(dep.get('features'), 'metadata direct features')) == expected[key],
                 'metadata direct features mismatch')
        declarations[key] = dep
    _require(set(declarations) == set(expected), 'metadata consumer declarations missing')
    edges = {}
    for edge in _array(node.get('deps'), 'resolved dependency edges'):
        edge = _object(edge, 'resolved dependency edge')
        eid, name = _text(edge.get('pkg'), 'edge package ID'), _text(edge.get('name'), 'edge name')
        if eid != package_id and not any(name == a.replace('-', '_') for a, _, _ in expected):
            continue
        _require(eid == package_id, 'KUC edge connects a different package ID')
        for item in _array(edge.get('dep_kinds'), 'edge dep_kinds'):
            item = _fields(item, {'kind', 'target'}, 'edge kind/target')
            _kind_target(item['kind'], item['target'])
            key = (name, item['kind'], item['target'])
            _require(key not in edges, 'duplicate KUC edge kind/target')
            edges[key] = eid
    normalized = {(alias.replace('-', '_'), kind, target) for alias, kind, target in expected}
    _require(len(normalized) == len(expected), 'ambiguous normalized KUC aliases')
    _require(set(edges) == normalized, 'KUC consumer edge kind/target coverage mismatch')


def _validate_consumer_features(document, package, node, expected, contract):
    return _validate_feature_map(document, package, node,
                                 {alias for alias, _, _ in expected}, contract)


def _validate_feature_map(document, package, node, aliases, contract):
    from release_kuc_contract_support import _validate_feature_map as check
    return check(document, package, node, aliases, contract)
