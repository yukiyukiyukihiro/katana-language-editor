"""Finite parser/policy units. All versions, hashes and graph data are synthetic."""
import copy

from release_kuc_contract import PolicyError
from release_kuc_contract import SOURCE, validate_release_contract
from release_kuc_policy_fixture import fixture, raw, sha


class PolicyChecks:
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

    def invalid_json(self):
        return {
            'duplicate-schema': b'{"schema_version":1,"schema_version":1}',
            'duplicate-nested': b'{"x":{"a":1,"a":2}}',
            'nonfinite': b'{"x":NaN}', 'invalid-utf8': b'\xff',
            'array-root': b'[]', 'incomplete-object': b'{',
        }

    def invalid_contract_fields(self):
        return {
            'schema-bool': ('schema_version', True), 'schema-v1': ('schema_version', 1),
            'release-latest': ('release', 'latest'),
            'version-equals': ('exact_registry_version', '=9.8.7'),
            'features-string': ('direct_features', 'unit-feature'),
            'features-bool': ('direct_features', [True]),
            'union-duplicate': ('resolved_feature_union', ['unit-feature', 'unit-feature']),
            'checksum-uppercase': ('checksum', 'A' * 64), 'package-other': ('package', 'other'),
            'source-git': ('source', 'git+unit'), 'extra-field': ('extra', 'unsupported'),
        }

    def break_binding(self, boundary):
        if boundary == 'manifest':
            self.manifests['a/Cargo.toml'] += b'\n'
        elif boundary == 'lock':
            self.lock += b'\n'
        else:
            del self.manifests['b/Cargo.toml']

    def source_additions(self):
        return {
            'path': b'path = "/unit"', 'git': b'git = "https://unit.invalid"',
            'registry': b'registry = "unit-registry"', 'branch': b'branch = "unit"',
        }

    def package_overrides(self):
        return {
            'patch-path': b'\n[patch.crates-io]\nkatana-ui-core = { path = "/unit" }\n',
            'patch-git-alias': b'\n[patch."https://unit.invalid"]\nother = { package = "katana-ui-core", git = "https://unit.invalid" }\n',
            'replace-package': b'\n[replace]\n"katana-ui-core:9.8.7" = { path = "/unit" }\n',
            'replace-alias': b'\n[replace]\n"other:9.8.7" = { package = "katana-ui-core", path = "/unit" }\n',
        }

    def break_resolved_edge(self, change):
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

    def remove_kuc_edges(self):
        self.manifests['a/Cargo.toml'] = b'[package]\nname="unit-a"\n'
        self.manifests['b/Cargo.toml'] = b'[package]\nname="unit-b"\n'
        for index in (1, 2):
            self.metadata['packages'][index]['dependencies'] = []
            self.metadata['resolve']['nodes'][index]['deps'] = []

    def add_dev_edge(self):
        self.manifests['a/Cargo.toml'] += b'\n[dev-dependencies]\nkatana-ui-core = { workspace = true }\n'
        dep = copy.deepcopy(self.metadata['packages'][1]['dependencies'][0])
        dep['kind'] = 'dev'
        self.metadata['packages'][1]['dependencies'].append(dep)
        self.metadata['resolve']['nodes'][1]['deps'][0]['dep_kinds'].append(dict(kind='dev', target=None))

    def invalid_declarations(self):
        return {
            'optional-true': ('optional', True), 'optional-int': ('optional', 0),
            'default-false': ('uses_default_features', False),
            'default-int': ('uses_default_features', 1), 'kind-list': ('kind', []),
            'kind-normal': ('kind', 'normal'), 'target-dict': ('target', {}),
            'target-int': ('target', 1),
        }

    def make_dependency_optional(self):
        self.manifests['b/Cargo.toml'] = self.manifests['b/Cargo.toml'].replace(
            b'features =', b'default-features = false, optional = true, features =')
        self.metadata['packages'][2]['dependencies'][0].update(optional=True, uses_default_features=False)
        self.metadata['packages'][2]['features'] = {'renamed-kuc': ['dep:renamed-kuc']}

    def check_workspace_boundaries(self):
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

    def check_lock_identities(self):
        for before, after in [(b'9.8.7', b'9.8.6'), (b'a' * 64, b'b' * 64),
                              (SOURCE.encode(), b'git+unit'), (b'katana-ui-core', b'other')]:
            self.setUp()
            self.lock = self.lock.replace(before, after)
            self.reject('lock')
        self.setUp()
        self.lock += self.lock[self.lock.index(b'[[package]]'):]
        self.reject('exactly one')

    def check_package_identities(self):
        for key, value in [('version', '9.8.6'), ('source', None), ('source', 'git+unit')]:
            self.setUp()
            self.metadata['packages'][0][key] = value
            self.reject('identity mismatch')
        self.setUp()
        self.metadata['packages'].append(copy.deepcopy(self.metadata['packages'][0]))
        self.reject('duplicate metadata')

    def check_raw_boundary(self):
        self.invoke()
        duplicate = b'{"version":1,"version":1}'
        with self.assertRaisesRegex(PolicyError, 'duplicate JSON key'):
            validate_release_contract(raw(self.c), self.manifests, self.lock, duplicate,
                                      release='1.2.3', metadata_context=self.context)
        with self.assertRaisesRegex(PolicyError, 'boundary must be bytes'):
            validate_release_contract(raw(self.c), self.manifests, 'not-bytes', duplicate,
                                      release='1.2.3', metadata_context=self.context)

    def check_invalid_feature_unions(self):
        for features in ([], ['unit-feature'], ['unit-feature', 'unit-transitive', 'extra'],
                         ['unit-feature', 'unit-transitive', 'unit-transitive']):
            self.setUp()
            self.metadata['resolve']['nodes'][0]['features'] = features
            self.reject('feature union mismatch|duplicates')

    def check_invalid_manifest_features(self):
        for value in (b'[]', b'["extra"]', b'[true]'):
            self.setUp()
            self.manifests['b/Cargo.toml'] = self.manifests['b/Cargo.toml'].replace(
                b'["egui", "text-raster", "unit-feature"]', value)
            self.reject('features|nonempty string')

    def check_dependency_kinds(self):
        for field, value in [('kind', []), ('target', {}), ('kind', True)]:
            self.setUp()
            self.metadata['resolve']['nodes'][1]['deps'][0]['dep_kinds'][0][field] = value
            self.reject('dependency')
