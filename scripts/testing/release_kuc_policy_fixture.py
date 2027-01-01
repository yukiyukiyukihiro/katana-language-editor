"""Finite parser/policy units. All versions, hashes and graph data are synthetic."""
import copy
import hashlib
import json

from release_kuc_contract import PACKAGE, SOURCE


def raw(value):
    return json.dumps(value, sort_keys=True).encode()


def sha(value):
    return hashlib.sha256(value).hexdigest()


def fixture():
    context = dict(cargo_version='unit-only-cargo', host='unit-host', platform='all-targets',
                   profile='unit-profile', features=[], all_features=False,
                   no_default_features=False, locked=True, no_deps=False, format_version=1)
    manifests = {
        'Cargo.toml': b'''[workspace]
members = ["a", "b"]
[workspace.dependencies]
katana-ui-core = { version = "=9.8.7", features = ["egui", "text-raster", "unit-feature"] }
''',
        'a/Cargo.toml': b'''[package]
name = "unit-a"
version = "1.0.0"
[dependencies]
katana-ui-core = { workspace = true }
''',
        'b/Cargo.toml': b'''[package]
name = "unit-b"
version = "1.0.0"
[target.'cfg(unix)'.build-dependencies]
renamed-kuc = { package = "katana-ui-core", version = "=9.8.7", features = ["egui", "text-raster", "unit-feature"] }
'''}
    lock = ('''version = 4
[[package]]
name = "katana-ui-core"
version = "9.8.7"
source = "''' + SOURCE + '''"
checksum = "''' + 'a' * 64 + '''"
''').encode()
    kuc_id = 'registry-unit-opaque-id'
    def dep(rename=None, kind=None, target=None):
        return dict(name=PACKAGE, source=SOURCE, req='=9.8.7', rename=rename, kind=kind,
                    target=target, features=['egui', 'text-raster', 'unit-feature'], optional=False,
                    uses_default_features=True, registry=None)
    def edge(name, kind=None, target=None):
        return dict(name=name, pkg=kuc_id, dep_kinds=[dict(kind=kind, target=target)])
    metadata = dict(version=1, workspace_root='/unit-only', workspace_members=['a', 'b'],
                    packages=[dict(id=kuc_id, name=PACKAGE, version='9.8.7', source=SOURCE,
                                   dependencies=[]),
                              dict(id='a', name='unit-a', manifest_path='/unit-only/a/Cargo.toml',
                                   dependencies=[dep()], features={}),
                              dict(id='b', name='unit-b', manifest_path='/unit-only/b/Cargo.toml',
                                   dependencies=[dep('renamed-kuc', 'build', 'cfg(unix)')], features={})],
                    resolve=dict(nodes=[dict(id=kuc_id, features=['egui', 'text-raster', 'unit-feature', 'unit-transitive'], deps=[]),
                                        dict(id='a', features=[], deps=[edge('katana_ui_core')]),
                                        dict(id='b', features=[], deps=[edge('renamed_kuc', 'build', 'cfg(unix)')])]))
    contract = dict(schema_version=2, release='1.2.3', package=PACKAGE,
                    exact_registry_version='9.8.7', source=SOURCE, checksum='a' * 64,
                    direct_features=['egui', 'text-raster', 'unit-feature'],
                    resolved_feature_union=['egui', 'text-raster', 'unit-feature', 'unit-transitive'],
                    manifests={}, lock_sha256=sha(lock),
                    metadata_context=context)
    return contract, manifests, lock, metadata, copy.deepcopy(context)
