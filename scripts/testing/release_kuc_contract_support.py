"""Manifest and feature helpers for KUC contract validation."""
from __future__ import annotations

from release_kuc_contract_types import PACKAGE, PolicyError, ReleaseContract, _array, _object, _require
from release_kuc_contract_types import _strings, _text

TABLES = {'dependencies': None, 'dev-dependencies': 'dev', 'build-dependencies': 'build'}


def _toml(raw: bytes) -> dict:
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
    hidden = {item[4:] for items in features.values() for item in items if item.startswith('dep:')}
    for _, _, entries in _tables(document):
        for alias, spec in entries.items():
            if type(spec) is dict and spec.get('optional') is True and alias not in hidden:
                features.setdefault(alias, ('dep:' + alias,))
    return features


def _validate_feature_map(document, package, node, aliases, contract) -> bool:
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
