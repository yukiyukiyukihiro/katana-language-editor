"""Bidirectional path-forwarder and resolved-edge checks."""
from __future__ import annotations

import posixpath
from pathlib import PurePosixPath

from release_kuc_contract_support import _identity, _manifest_feature_map, _tables
from release_kuc_contract_types import _array, _canonical_path_requirement, _fields
from release_kuc_contract_types import _kind_target, _object, _require, _strings, _text


def validate_forwarder_links(manifests, member_paths, packages, nodes, forwarders) -> None:
    forwarder_ids = {member_paths[path] for path in forwarders}
    expected_declarations, expected_edges = [], []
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
                _require(len(matching) == 1, 'forwarder dependency declaration missing/duplicate')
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
        for value in _array(packages[pid].get('dependencies'), 'dependencies'):
            dep = _object(value, 'dependency')
            alias, local_path = dep.get('rename') or dep.get('name'), dep.get('path')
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
    actual_edges, seen_edges = [], set()
    for pid in member_paths.values():
        for edge_value in _array(nodes[pid].get('deps'), 'forwarder edges'):
            edge = _object(edge_value, 'edge')
            target_id, alias = edge.get('pkg'), edge.get('name')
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
                actual_edges.append((pid, alias, target_id, item['kind'], item['target']))
    _require(len(actual_edges) == len(set(actual_edges))
             and set(actual_edges) == set(expected_edges)
             and len(actual_edges) == len(expected_edges),
             'forwarder resolved edge mismatch')
