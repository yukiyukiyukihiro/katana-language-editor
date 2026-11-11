"""Synthetic 9.8.7 structure only, never a real Cargo resolution."""
import hashlib
import json
import unittest

from release_kuc_contract import PolicyError
from release_kuc_contract import parse_contract, validate_release_contract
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


class RepairTests(unittest.TestCase):
    def setUp(self):
        self.c, self.manifests, self.lock, self.metadata, self.context = three_consumers()

    def invoke(self):
        return validate_release_contract(raw(self.c), self.manifests, self.lock,
            raw(self.metadata), release='1.2.3', metadata_context=self.context)

    def reject(self, pattern):
        with self.assertRaisesRegex(PolicyError, pattern):
            self.invoke()

    def test_actual_three_consumer_shape_synthetic_only(self):
        receipt = self.invoke()
        self.assertEqual(receipt.exact_registry_version, '9.8.7')
        self.assertEqual(receipt.metadata_sha256, sha(raw(self.metadata)))
        self.assertEqual(set(receipt.contract.direct_features), set(BASE))
        self.assertEqual(set(receipt.contract.resolved_feature_union), set(BASE + [EXTRA]))
        self.assertEqual(self.metadata['packages'][1]['dependencies'][0]['features'], BASE)
        self.assertEqual(self.metadata['packages'][2]['dependencies'][0]['features'], BASE + [EXTRA])
        self.assertEqual(self.metadata['packages'][3]['dependencies'][0]['features'], BASE)

    def test_storybook_extra_missing_or_added_in_metadata_rejected(self):
        for features in (BASE, BASE + [EXTRA, 'arbitrary']):
            self.setUp()
            self.metadata['packages'][2]['dependencies'][0]['features'] = features
            self.reject('metadata direct features mismatch')

    def test_manifest_extra_without_new_sha_rejected_even_if_union_approves(self):
        self.c['resolved_feature_union'].append('arbitrary')
        self.manifests[STORY] = self.manifests[STORY].replace(
            b'features = ["storybook-artifacts"] }', b'features = ["storybook-artifacts", "arbitrary"] }')
        self.metadata['packages'][2]['dependencies'][0]['features'].append('arbitrary')
        self.metadata['resolve']['nodes'][0]['features'].append('arbitrary')
        self.reject('manifest SHA mismatch')

    def test_authenticated_extra_still_requires_approved_union(self):
        self.manifests[STORY] = self.manifests[STORY].replace(
            b'katana-ui-core = { workspace = true, features = ["storybook-artifacts"] }',
            b'katana-ui-core = { workspace = true, features = ["storybook-artifacts", "arbitrary"] }')
        self.c['manifests'][STORY] = sha(self.manifests[STORY])
        self.metadata['packages'][2]['dependencies'][0]['features'].append('arbitrary')
        self.reject('outside approved union')

    def test_extra_cannot_be_authorized_by_union_alone(self):
        self.c['resolved_feature_union'].append('arbitrary')
        self.metadata['resolve']['nodes'][0]['features'].append('arbitrary')
        self.metadata['packages'][3]['dependencies'][0]['features'].append('arbitrary')
        self.reject('metadata direct features mismatch')

    def test_extra_requires_manifest_pin_exact_declaration_and_union_together(self):
        self.manifests[DOWNSTREAM] = self.manifests[DOWNSTREAM].replace(
            b'workspace = true', b'workspace = true, features = ["unit-approved-extra"]')
        self.c['manifests'][DOWNSTREAM] = sha(self.manifests[DOWNSTREAM])
        self.c['resolved_feature_union'].append('unit-approved-extra')
        self.metadata['resolve']['nodes'][0]['features'].append('unit-approved-extra')
        self.metadata['packages'][3]['dependencies'][0]['features'].append('unit-approved-extra')
        self.assertEqual(self.invoke().metadata_sha256, sha(raw(self.metadata)))

    def test_required_features_cannot_be_deleted_from_entire_contract_and_graph(self):
        for feature in BASE:
            self.setUp()
            self.c['direct_features'].remove(feature)
            self.c['resolved_feature_union'].remove(feature)
            self.manifests['Cargo.toml'] = self.manifests['Cargo.toml'].replace(
                ('"' + feature + '"').encode(), b'')
            self.c['manifests']['Cargo.toml'] = sha(self.manifests['Cargo.toml'])
            for package in self.metadata['packages'][1:]:
                package['dependencies'][0]['features'].remove(feature)
            self.metadata['resolve']['nodes'][0]['features'].remove(feature)
            self.reject('egui/text-raster required')

    def test_required_features_cannot_be_omitted_by_direct_consumer(self):
        self.manifests[DOWNSTREAM] = self.manifests[DOWNSTREAM].replace(
            b'workspace = true', b'version = "=9.8.7", features = ["egui"]')
        self.c['manifests'][DOWNSTREAM] = sha(self.manifests[DOWNSTREAM])
        self.reject('required features missing')

    def test_root_features_remain_exact_even_when_union_allows_extra(self):
        self.manifests['Cargo.toml'] = self.manifests['Cargo.toml'].replace(
            b'"text-raster"]', b'"text-raster", "storybook-artifacts"]')
        self.c['manifests']['Cargo.toml'] = sha(self.manifests['Cargo.toml'])
        self.reject('workspace direct features differ')

    def test_missing_root_declaration_rejected(self):
        self.manifests['Cargo.toml'] = b'[workspace]\n'
        self.c['manifests']['Cargo.toml'] = sha(self.manifests['Cargo.toml'])
        self.reject('root KUC declaration missing')

    def test_forward_map_metadata_tamper_rejected(self):
        for mapping in ({}, {'default': [], EXTRA: []},
                        {'default': [], EXTRA: ['katana-ui-core/arbitrary']},
                        {'default': [], EXTRA: ['katana-ui-core?/storybook-artifacts']}):
            self.setUp()
            self.metadata['packages'][1]['features'] = mapping
            self.reject('feature map differs')

    def test_forward_map_manifest_tamper_without_new_sha_rejected(self):
        self.manifests[ADAPTER] = self.manifests[ADAPTER].replace(
            b'katana-ui-core/storybook-artifacts', b'katana-ui-core/arbitrary')
        self.reject('manifest SHA mismatch')

    def test_forward_map_authenticated_but_unapproved_feature_rejected(self):
        self.manifests[ADAPTER] = self.manifests[ADAPTER].replace(
            b'katana-ui-core/storybook-artifacts', b'katana-ui-core/arbitrary')
        self.c['manifests'][ADAPTER] = sha(self.manifests[ADAPTER])
        self.metadata['packages'][1]['features'][EXTRA] = ['katana-ui-core/arbitrary']
        self.reject('forwarded KUC feature outside approved union')

    def test_storybook_adapter_metadata_features_tamper_rejected(self):
        self.metadata['packages'][2]['dependencies'][1]['features'] = []
        self.reject('forwarder dependency features mismatch')

    def test_forwarder_metadata_identity_flags_and_declaration_tamper_rejected(self):
        for field, value in (('source', 'git+fake'), ('path', '/outside'), ('req', '^1'),
                             ('optional', True), ('uses_default_features', False),
                             ('rename', 'wrong'), ('kind', 'dev'), ('target', 'cfg(unix)')):
            self.setUp()
            self.metadata['packages'][2]['dependencies'][1][field] = value
            self.reject('forwarder dependency')

    def test_missing_or_duplicate_forwarder_declaration_rejected(self):
        declarations = self.metadata['packages'][2]['dependencies']
        declarations.append(dict(declarations[1]))
        self.reject('forwarder dependency declaration missing/duplicate')
        self.setUp()
        self.metadata['packages'][2]['dependencies'].pop()
        self.reject('forwarder dependency declaration missing/duplicate')

    def test_storybook_adapter_edge_tamper_rejected(self):
        for field, value in (('pkg', 'downstream'), ('name', 'wrong'), ('dep_kinds', [])):
            self.setUp()
            self.metadata['resolve']['nodes'][2]['deps'][1][field] = value
            self.reject('forwarder resolved edge mismatch')

    def test_forwarder_duplicate_and_extra_edge_kinds_rejected(self):
        for kind in (None, 'dev'):
            self.setUp()
            self.metadata['resolve']['nodes'][2]['deps'][1]['dep_kinds'].append(
                dict(kind=kind, target=None))
            self.reject('forwarder resolved edge mismatch')

    def test_feature_map_duplicate_and_boolean_values_rejected(self):
        for values in (['katana-ui-core/storybook-artifacts'] * 2, [True]):
            self.setUp()
            self.metadata['packages'][1]['features'][EXTRA] = values
            self.reject('duplicates|nonempty string')

    def test_forwarder_feature_not_resolved_rejected(self):
        self.metadata['resolve']['nodes'][1]['features'] = ['default']
        self.reject('forwarder requested features not resolved')

    def test_each_three_consumer_kuc_edge_required(self):
        for index in (1, 2, 3):
            self.setUp()
            self.metadata['resolve']['nodes'][index]['deps'] = []
            self.reject('coverage mismatch')

    def test_unknown_resolved_consumer_feature_rejected(self):
        self.metadata['resolve']['nodes'][1]['features'].append('arbitrary')
        self.reject('outside manifest feature map')

    def test_relocation_preserves_contract_and_changes_raw_sha_receipt(self):
        original = self.invoke()
        contract_before = raw(self.c)
        self.metadata['workspace_root'] = '/other-checkout'
        self.metadata['target_directory'] = '/other-checkout/target'
        for package in self.metadata['packages'][1:]:
            package['manifest_path'] = package['manifest_path'].replace('/unit-only', '/other-checkout')
            for dep in package['dependencies']:
                if 'path' in dep:
                    dep['path'] = dep['path'].replace('/unit-only', '/other-checkout')
        relocated = self.invoke()
        self.assertEqual(raw(self.c), contract_before)
        self.assertEqual(relocated.contract, original.contract)
        self.assertEqual(relocated.metadata_context, original.metadata_context)
        self.assertNotEqual(relocated.metadata_sha256, original.metadata_sha256)
        self.assertEqual(relocated.metadata_sha256, sha(raw(self.metadata)))

    def test_old_global_metadata_sha_field_rejected(self):
        self.c['metadata_sha256'] = sha(raw(self.metadata))
        with self.assertRaisesRegex(PolicyError, 'unknown fields'):
            parse_contract(raw(self.c))

    def test_partial_relocation_cannot_rebind_workspace_member(self):
        self.metadata['workspace_root'] = '/different-root'
        self.reject('outside root')
        self.setUp()
        self.metadata['packages'][1]['manifest_path'] = self.metadata['packages'][3]['manifest_path']
        self.reject('duplicate member manifest')

    def test_raw_serialization_is_not_a_contract_authority(self):
        original = self.invoke()
        changed_raw = json.dumps(self.metadata, indent=2).encode()
        receipt = validate_release_contract(raw(self.c), self.manifests, self.lock,
            changed_raw, release='1.2.3', metadata_context=self.context)
        self.assertEqual(receipt.contract, original.contract)
        self.assertNotEqual(receipt.metadata_sha256, original.metadata_sha256)
        self.assertEqual(receipt.metadata_sha256, sha(changed_raw))

    def test_checkout_dependent_opaque_workspace_ids_can_relocate_consistently(self):
        original = self.invoke()
        replacements = {pid: 'path+file:///relocated/' + pid
                        for pid in self.metadata['workspace_members']}
        self.metadata['workspace_members'] = [replacements[pid]
                                               for pid in self.metadata['workspace_members']]
        for package in self.metadata['packages'][1:]:
            package['id'] = replacements[package['id']]
        for node in self.metadata['resolve']['nodes']:
            node['id'] = replacements.get(node['id'], node['id'])
            for edge in node['deps']:
                edge['pkg'] = replacements.get(edge['pkg'], edge['pkg'])
        relocated = self.invoke()
        self.assertEqual(relocated.contract, original.contract)
        self.assertNotEqual(relocated.metadata_sha256, original.metadata_sha256)

    def test_raw_nonsemantic_field_changes_receipt_not_authority(self):
        old = self.invoke()
        self.metadata['target_directory'] = '/elsewhere/target'
        new = self.invoke()
        self.assertEqual(old.contract, new.contract)
        self.assertNotEqual(old.metadata_sha256, new.metadata_sha256)

    def test_relocation_does_not_authorize_package_edge_or_context_tamper(self):
        for change in ('package', 'edge', 'context'):
            self.setUp()
            self.metadata['target_directory'] = '/other/target'
            if change == 'package':
                self.metadata['packages'][0]['version'] = '9.8.6'
            elif change == 'edge':
                self.metadata['resolve']['nodes'][3]['deps'][0]['pkg'] = 'adapter'
            else:
                self.context['host'] = 'unapproved-host'
            self.reject('identity mismatch|different package ID|context mismatch')

    def test_all_metadata_context_dimensions_exact(self):
        changes = dict(cargo_version='different', host='different', platform='different',
            profile='different', features=['storybook-artifacts'], all_features=True,
            no_default_features=True, locked=False, no_deps=True, format_version=2)
        for field in ('cargo_version', 'host', 'platform', 'profile', 'features',
                      'all_features', 'no_default_features', 'locked', 'no_deps', 'format_version'):
            value = changes[field]
            with self.subTest(field=field):
                self.setUp()
                self.context[field] = value
                self.reject('context mismatch|full locked|format')


if __name__ == '__main__':
    unittest.main()
