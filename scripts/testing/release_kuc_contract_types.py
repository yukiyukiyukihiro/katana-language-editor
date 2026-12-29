"""KUC contract schema and authenticated JSON primitives."""
from __future__ import annotations

from dataclasses import dataclass
import json
from pathlib import PurePosixPath
import re


class PolicyError(ValueError):
    """A fail-closed KUC contract violation."""


SOURCE = 'registry+https://github.com/rust-lang/crates.io-index'
PACKAGE = 'katana-ui-core'
REQUIRED_FEATURES = frozenset({'egui', 'text-raster'})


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
                           'all_features', 'no_default_features', 'locked', 'no_deps',
                           'format_version'}, 'metadata context')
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
                           _sha(data['lock_sha256']), _context(data['metadata_context']))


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
