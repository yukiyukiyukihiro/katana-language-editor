"""Finite parser/policy units. All versions, hashes and graph data are synthetic."""
import copy
import hashlib
import json
import unittest

from release_kuc_contract import PolicyError
from release_kuc_contract import PACKAGE, SOURCE, parse_contract, validate_release_contract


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


class ContractTests(unittest.TestCase):
    def setUp(self):
        self.c, self.manifests, self.lock, self.metadata, self.context = fixture()

    def invoke(self, repin=True):
        if repin:
            self.c['manifests'] = {p: sha(v) for p, v in self.manifests.items()}
            self.c['lock_sha256'] = sha(self.lock)
        return validate_release_contract(raw(self.c), self.manifests, self.lock,
                                         raw(self.metadata), release='1.2.3',
                                         metadata_context=self.context)

    def reject(self, message):
        with self.assertRaisesRegex(PolicyError, message):
            self.invoke()

    def test_fixture_only_positive_all_consumers_rename_build_target(self):
        self.assertEqual(self.invoke().exact_registry_version, '9.8.7')

    def test_contract_duplicate_keys_nested_and_nonfinite(self):
        values = {
            'duplicate-schema': b'{"schema_version":1,"schema_version":1}',
            'duplicate-nested': b'{"x":{"a":1,"a":2}}',
            'nonfinite': b'{"x":NaN}', 'invalid-utf8': b'\xff',
            'array-root': b'[]', 'incomplete-object': b'{',
        }
        for case in ('duplicate-schema', 'duplicate-nested', 'nonfinite',
                     'invalid-utf8', 'array-root', 'incomplete-object'):
            value = values[case]
            with self.subTest(case=case), self.assertRaises(PolicyError):
                parse_contract(value)

    def test_contract_strict_types_unknown_missing_fields(self):
        self.invoke()
        values = {
            'schema-bool': ('schema_version', True), 'schema-v1': ('schema_version', 1),
            'release-latest': ('release', 'latest'),
            'version-equals': ('exact_registry_version', '=9.8.7'),
            'features-string': ('direct_features', 'unit-feature'),
            'features-bool': ('direct_features', [True]),
            'union-duplicate': ('resolved_feature_union', ['unit-feature', 'unit-feature']),
            'checksum-uppercase': ('checksum', 'A' * 64), 'package-other': ('package', 'other'),
            'source-git': ('source', 'git+unit'), 'extra-field': ('extra', 'unsupported'),
        }
        for case in ('schema-bool', 'schema-v1', 'release-latest', 'version-equals',
                     'features-string', 'features-bool', 'union-duplicate',
                     'checksum-uppercase', 'package-other', 'source-git', 'extra-field'):
            field, value = values[case]
            c = copy.deepcopy(self.c)
            c[field] = value
            with self.subTest(case=case), self.assertRaises(PolicyError):
                parse_contract(raw(c))
        c = copy.deepcopy(self.c)
        del c['checksum']
        with self.assertRaises(PolicyError):
            parse_contract(raw(c))

    def test_context_strict_locked_full_types_and_unknown(self):
        for field, value in [('locked', False), ('no_deps', True), ('all_features', 1),
                             ('format_version', True), ('features', ['x', 'x']),
                             ('host', None), ('extra', 'x')]:
            with self.subTest(field=field):
                self.setUp()
                self.c['metadata_context'][field] = value
                self.reject('context|metadata|must|duplicates')

    def test_context_actual_mismatch(self):
        self.context['platform'] = 'other-platform'
        self.reject('context mismatch')

    def test_release_mismatch(self):
        self.c['release'] = '1.2.4'
        self.reject('release mismatch')

    def test_all_raw_sha_boundaries_and_inventory(self):
        self.invoke()
        for boundary in ('manifest', 'lock', 'inventory'):
            with self.subTest(boundary=boundary):
                self.setUp()
                self.invoke()
                if boundary == 'manifest':
                    self.manifests['a/Cargo.toml'] += b'\n'
                elif boundary == 'lock':
                    self.lock += b'\n'
                else:
                    del self.manifests['b/Cargo.toml']
                with self.assertRaisesRegex(PolicyError, 'SHA mismatch|inventory mismatch'):
                    self.invoke(repin=False)

    def test_contract_relative_manifest_path(self):
        for path in ('/Cargo.toml', '../Cargo.toml', 'a/../Cargo.toml', './Cargo.toml', 'x.txt'):
            self.setUp()
            self.invoke()
            self.c['manifests'][path] = 'a' * 64
            with self.subTest(path=path), self.assertRaisesRegex(PolicyError, 'manifest path'):
                parse_contract(raw(self.c))

    def test_root_pin_and_all_consumer_pin_versions(self):
        for path in ('Cargo.toml', 'b/Cargo.toml'):
            self.setUp()
            self.manifests[path] = self.manifests[path].replace(b'=9.8.7', b'=9.8.6')
            self.reject('exact contract version')

    def test_root_and_member_path_git_registry_unknown(self):
        additions = {
            'path': b'path = "/unit"', 'git': b'git = "https://unit.invalid"',
            'registry': b'registry = "unit-registry"', 'branch': b'branch = "unit"',
        }
        for path in ('Cargo.toml', 'b/Cargo.toml'):
            for case in ('path', 'git', 'registry', 'branch'):
                addition = additions[case]
                with self.subTest(path=path, case=case):
                    self.setUp()
                    self.manifests[path] = self.manifests[path].replace(
                        b'version = "=9.8.7",', b'version = "=9.8.7", ' + addition + b',')
                    self.reject('forbidden|registry')

    def test_inherited_source_and_package_override(self):
        for addition in (b'path = "/unit"', b'package = "katana-ui-core"', b'workspace = false'):
            self.setUp()
            self.manifests['a/Cargo.toml'] = self.manifests['a/Cargo.toml'].replace(
                b'workspace = true', b'workspace = true, ' + addition)
            self.reject('override|malformed TOML')

    def test_patch_and_replace_all_manifests_renamed_package(self):
        overrides = {
            'patch-path': b'\n[patch.crates-io]\nkatana-ui-core = { path = "/unit" }\n',
            'patch-git-alias': b'\n[patch."https://unit.invalid"]\nother = { package = "katana-ui-core", git = "https://unit.invalid" }\n',
            'replace-package': b'\n[replace]\n"katana-ui-core:9.8.7" = { path = "/unit" }\n',
            'replace-alias': b'\n[replace]\n"other:9.8.7" = { package = "katana-ui-core", path = "/unit" }\n',
        }
        for path in ('Cargo.toml', 'a/Cargo.toml', 'b/Cargo.toml'):
            for case in ('patch-path', 'patch-git-alias', 'replace-package', 'replace-alias'):
                override = overrides[case]
                with self.subTest(path=path, case=case):
                    self.setUp()
                    self.manifests[path] += override
                    self.reject('override forbidden')

    def test_duplicate_toml_and_non_utf8(self):
        for addition in (b'\n[workspace]\n', b'\xff'):
            self.setUp()
            self.manifests['Cargo.toml'] += addition
            self.reject('malformed TOML')

    def test_lock_exact_one_source_checksum_version(self):
        for before, after in [(b'9.8.7', b'9.8.6'), (b'a' * 64, b'b' * 64),
                              (SOURCE.encode(), b'git+unit'), (b'katana-ui-core', b'other')]:
            self.setUp()
            self.lock = self.lock.replace(before, after)
            self.reject('lock')
        self.setUp()
        self.lock += self.lock[self.lock.index(b'[[package]]'):]
        self.reject('exactly one')

    def test_metadata_package_identity_and_duplicates(self):
        for key, value in [('version', '9.8.6'), ('source', None), ('source', 'git+unit')]:
            self.setUp()
            self.metadata['packages'][0][key] = value
            self.reject('identity mismatch')
        self.setUp()
        self.metadata['packages'].append(copy.deepcopy(self.metadata['packages'][0]))
        self.reject('duplicate metadata')

    def test_package_existence_alone_is_insufficient_for_every_consumer(self):
        for index in (1, 2):
            self.setUp()
            self.metadata['resolve']['nodes'][index]['deps'] = []
            self.reject('coverage mismatch')

    def test_edge_wrong_id_name_target_kind_and_empty_kinds(self):
        for change in ('id', 'name', 'target', 'kind', 'empty'):
            with self.subTest(change=change):
                self.setUp()
                edge = self.metadata['resolve']['nodes'][2]['deps'][0]
                if change == 'id':
                    edge['pkg'] = 'a'
                elif change == 'name':
                    edge['name'] = 'katana_ui_core'
                elif change == 'empty':
                    edge['dep_kinds'] = []
                else:
                    edge['dep_kinds'][0][change] = None
                self.reject('different package ID|coverage mismatch|empty')

    def test_edge_duplicate_and_unexpected_extra(self):
        self.metadata['resolve']['nodes'][1]['deps'] *= 2
        self.reject('duplicate KUC edge')
        self.setUp()
        self.metadata['resolve']['nodes'][1]['deps'][0]['dep_kinds'].append(dict(kind='dev', target=None))
        self.reject('coverage mismatch')

    def test_metadata_direct_features_and_declarations_all_consumers(self):
        for index in (1, 2):
            for field, value in [('features', []), ('source', None), ('req', '^9.8.7'),
                                 ('path', '/unit'), ('rename', 'wrong'), ('target', 'cfg(windows)')]:
                with self.subTest(index=index, field=field):
                    self.setUp()
                    self.metadata['packages'][index]['dependencies'][0][field] = value
                    self.reject('dependency|declaration|features')
        self.setUp()
        self.metadata['packages'][2]['dependencies'] = []
        self.reject('declarations missing')

    def test_features_missing_extra_and_duplicates(self):
        for features in ([], ['unit-feature'], ['unit-feature', 'unit-transitive', 'extra'],
                         ['unit-feature', 'unit-transitive', 'unit-transitive']):
            self.setUp()
            self.metadata['resolve']['nodes'][0]['features'] = features
            self.reject('feature union mismatch|duplicates')

    def test_manifest_direct_features_missing_extra_and_boolean(self):
        for value in (b'[]', b'["extra"]', b'[true]'):
            self.setUp()
            self.manifests['b/Cargo.toml'] = self.manifests['b/Cargo.toml'].replace(
                b'["egui", "text-raster", "unit-feature"]', value)
            self.reject('features|nonempty string')

    def test_workspace_inventory_resolve_and_node_duplicates(self):
        self.metadata['workspace_members'] = ['a']
        self.reject('coverage mismatch')
        self.setUp()
        self.metadata['resolve'] = None
        self.reject('full metadata resolve')
        self.setUp()
        self.metadata['resolve']['nodes'] *= 2
        self.reject('duplicate or unknown resolve node')
        self.setUp()
        self.metadata['packages'][2]['manifest_path'] = '/outside/Cargo.toml'
        self.reject('outside root')

    def test_no_direct_consumer_rejected(self):
        self.manifests['a/Cargo.toml'] = b'[package]\nname="unit-a"\n'
        self.manifests['b/Cargo.toml'] = b'[package]\nname="unit-b"\n'
        for index in (1, 2):
            self.metadata['packages'][index]['dependencies'] = []
            self.metadata['resolve']['nodes'][index]['deps'] = []
        self.reject('no workspace direct')

    def test_dev_and_multiple_kind_target_edges_positive(self):
        self.manifests['a/Cargo.toml'] += b'\n[dev-dependencies]\nkatana-ui-core = { workspace = true }\n'
        dep = copy.deepcopy(self.metadata['packages'][1]['dependencies'][0])
        dep['kind'] = 'dev'
        self.metadata['packages'][1]['dependencies'].append(dep)
        self.metadata['resolve']['nodes'][1]['deps'][0]['dep_kinds'].append(dict(kind='dev', target=None))
        self.assertEqual(self.invoke().package, PACKAGE)

    def test_underscore_alias_positive(self):
        self.manifests['b/Cargo.toml'] = self.manifests['b/Cargo.toml'].replace(b'renamed-kuc', b'renamed_kuc')
        self.metadata['packages'][2]['dependencies'][0]['rename'] = 'renamed_kuc'
        self.assertEqual(self.invoke().package, PACKAGE)

    def test_metadata_boolean_flags_and_invalid_kinds_targets(self):
        values = {
            'optional-true': ('optional', True), 'optional-int': ('optional', 0),
            'default-false': ('uses_default_features', False),
            'default-int': ('uses_default_features', 1), 'kind-list': ('kind', []),
            'kind-normal': ('kind', 'normal'), 'target-dict': ('target', {}),
            'target-int': ('target', 1),
        }
        for case in ('optional-true', 'optional-int', 'default-false', 'default-int',
                     'kind-list', 'kind-normal', 'target-dict', 'target-int'):
            field, value = values[case]
            with self.subTest(case=case):
                self.setUp()
                self.metadata['packages'][1]['dependencies'][0][field] = value
                self.reject('dependency|target')
        for field, value in [('kind', []), ('target', {}), ('kind', True)]:
            self.setUp()
            self.metadata['resolve']['nodes'][1]['deps'][0]['dep_kinds'][0][field] = value
            self.reject('dependency')

    def test_metadata_duplicate_json_key_and_raw_boundary_type(self):
        self.invoke()
        duplicate = b'{"version":1,"version":1}'
        with self.assertRaisesRegex(PolicyError, 'duplicate JSON key'):
            validate_release_contract(raw(self.c), self.manifests, self.lock, duplicate,
                                      release='1.2.3', metadata_context=self.context)
        with self.assertRaisesRegex(PolicyError, 'boundary must be bytes'):
            validate_release_contract(raw(self.c), self.manifests, 'not-bytes', duplicate,
                                      release='1.2.3', metadata_context=self.context)

    def test_explicit_default_features_and_optional_positive(self):
        self.manifests['b/Cargo.toml'] = self.manifests['b/Cargo.toml'].replace(
            b'features =', b'default-features = false, optional = true, features =')
        self.metadata['packages'][2]['dependencies'][0].update(optional=True, uses_default_features=False)
        self.metadata['packages'][2]['features'] = {'renamed-kuc': ['dep:renamed-kuc']}
        self.assertEqual(self.invoke().package, PACKAGE)

    def test_replace_source_qualified_and_unrelated_fail_closed(self):
        for name in ('https://unit.invalid#katana-ui-core:9.8.7', 'unrelated:1.0.0'):
            self.setUp()
            self.manifests['b/Cargo.toml'] += (
                '\n[replace]\n"' + name + '" = { path = "/unit" }\n').encode()
            self.reject('replace override forbidden')


if __name__ == '__main__':
    unittest.main()
