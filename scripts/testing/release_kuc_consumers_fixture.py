"""Synthetic 9.8.7 structure only, never a real Cargo resolution."""
import hashlib
import json

from release_kuc_contract import PACKAGE, SOURCE


BASE = ['egui', 'text-raster']
EXTRA = 'storybook-artifacts'
ADAPTER = 'crates/katana-language-editor-egui/Cargo.toml'
STORY = 'tools/kle-storybook/Cargo.toml'
DOWNSTREAM = 'tools/katana-downstream-check/Cargo.toml'


def raw(value):
    return json.dumps(value, sort_keys=True).encode()


def sha(value):
    return hashlib.sha256(value).hexdigest()


def three_consumers():
    context = dict(cargo_version='unit-only-cargo', host='unit-host', platform='all-targets',
                   profile='unit-profile', features=[], all_features=False,
                   no_default_features=False, locked=True, no_deps=False, format_version=1)
    lock = ('version = 4\n[[package]]\nname = "katana-ui-core"\nversion = "9.8.7"\n'
            'source = "' + SOURCE + '"\nchecksum = "' + 'a' * 64 + '"\n').encode()
    contract = dict(schema_version=2, release='1.2.3', package=PACKAGE,
                    exact_registry_version='9.8.7', source=SOURCE, checksum='a' * 64,
                    lock_sha256=sha(lock), metadata_context=dict(context))
    metadata = dict(version=1, workspace_root='/unit-only',
                    packages=[dict(id='opaque-registry-unit', name=PACKAGE,
                                   version='9.8.7', source=SOURCE)], resolve={})
    manifests = {
        'Cargo.toml': b'''[workspace]
members = ["crates/katana-language-editor-egui", "tools/kle-storybook", "tools/katana-downstream-check"]
[workspace.dependencies]
katana-ui-core = { version = "=9.8.7", features = ["egui", "text-raster"] }
''',
        ADAPTER: b'''[package]
name = "katana-language-editor-egui"
version = "1.0.0"
[features]
default = []
storybook-artifacts = ["katana-ui-core/storybook-artifacts"]
[dependencies]
katana-ui-core = { workspace = true }
''',
        STORY: b'''[package]
name = "kle-storybook"
version = "1.0.0"
[features]
default = []
native-acceptance = []
[dependencies]
katana-language-editor-egui = { path = "../../crates/katana-language-editor-egui", features = ["storybook-artifacts"] }
katana-ui-core = { workspace = true, features = ["storybook-artifacts"] }
''',
        DOWNSTREAM: b'''[package]
name = "katana-downstream-check"
version = "1.0.0"
[dependencies]
katana-language-editor-egui = { path = "../../crates/katana-language-editor-egui", version = "1.0.0" }
katana-ui-core = { workspace = true }
'''}
    kuc = metadata['packages'][0]
    kuc_id = kuc['id']
    def dep(features):
        return dict(name='katana-ui-core', source=kuc['source'], req='=9.8.7',
                    rename=None, kind=None, target=None, features=features,
                    optional=False, uses_default_features=True, registry=None)
    def edge(name, pid):
        return dict(name=name, pkg=pid, dep_kinds=[dict(kind=None, target=None)])
    shapes = [(ADAPTER, 'adapter', 'katana-language-editor-egui', BASE,
               {'default': [], EXTRA: ['katana-ui-core/' + EXTRA]}, ['default', EXTRA]),
              (STORY, 'storybook', 'kle-storybook', BASE + [EXTRA],
               {'default': [], 'native-acceptance': []}, ['default']),
              (DOWNSTREAM, 'downstream', 'katana-downstream-check', BASE, {}, [])]
    metadata['workspace_members'] = [pid for _, pid, *_ in shapes]
    metadata['packages'] = [kuc]
    metadata['resolve']['nodes'] = [dict(id=kuc_id, features=BASE + [EXTRA], deps=[])]
    for path, pid, name, features, mapping, active in shapes:
        metadata['packages'].append(dict(id=pid, name=name, version='1.0.0', source=None,
            manifest_path='/unit-only/' + path, features=mapping, dependencies=[dep(list(features))]))
        metadata['resolve']['nodes'].append(dict(id=pid, features=active,
            deps=[edge('katana_ui_core', kuc_id)]))
    metadata['packages'][2]['dependencies'].append(dict(
        name='katana-language-editor-egui', source=None, req='*', rename=None,
        kind=None, target=None, features=[EXTRA], optional=False, uses_default_features=True,
        registry=None, path='/unit-only/crates/katana-language-editor-egui'))
    metadata['resolve']['nodes'][2]['deps'].append(edge('katana_language_editor_egui', 'adapter'))
    metadata['packages'][3]['dependencies'].append(dict(
        name='katana-language-editor-egui', source=None, req='1.0.0', rename=None,
        kind=None, target=None, features=[], optional=False, uses_default_features=True,
        registry=None, path='/unit-only/crates/katana-language-editor-egui'))
    metadata['resolve']['nodes'][3]['deps'].append(edge('katana_language_editor_egui', 'adapter'))
    contract.update(direct_features=list(BASE), resolved_feature_union=BASE + [EXTRA],
                    manifests={p: sha(v) for p, v in manifests.items()})
    return contract, manifests, lock, metadata, context
