"""Synthetic 9.8.7 structure only, never a real Cargo resolution."""
import json
import unittest

from release_kuc_contract import PolicyError
from release_kuc_contract import parse_contract, validate_release_contract
from release_kuc_consumers_fixture import BASE, EXTRA, ADAPTER, STORY, DOWNSTREAM, three_consumers, raw, sha
from release_kuc_consumers_checks import ConsumerChecks


class RepairTests(ConsumerChecks, unittest.TestCase):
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
        self.extend_unpinned_features()
        self.reject('manifest SHA mismatch')

    def test_authenticated_extra_still_requires_approved_union(self):
        self.extend_story_outside_union()
        self.reject('outside approved union')

    def test_extra_cannot_be_authorized_by_union_alone(self):
        self.c['resolved_feature_union'].append('arbitrary')
        self.metadata['resolve']['nodes'][0]['features'].append('arbitrary')
        self.metadata['packages'][3]['dependencies'][0]['features'].append('arbitrary')
        self.reject('metadata direct features mismatch')

    def test_extra_requires_manifest_pin_exact_declaration_and_union_together(self):
        self.extend_downstream()
        self.assertEqual(self.invoke().metadata_sha256, sha(raw(self.metadata)))

    def test_required_features_cannot_be_deleted_from_entire_contract_and_graph(self):
        for feature in BASE:
            self.setUp()
            self.remove_feature(feature)
            self.reject('egui/text-raster required')

    def test_required_features_cannot_be_omitted_by_direct_consumer(self):
        self.omit_downstream_feature()
        self.reject('required features missing')

    def test_root_features_remain_exact_even_when_union_allows_extra(self):
        self.extend_root_features()
        self.reject('workspace direct features differ')

    def test_missing_root_declaration_rejected(self):
        self.manifests['Cargo.toml'] = b'[workspace]\n'
        self.c['manifests']['Cargo.toml'] = sha(self.manifests['Cargo.toml'])
        self.reject('root KUC declaration missing')

    def test_forward_map_metadata_tamper_rejected(self):
        self.check_forward_maps()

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
        self.check_forwarder_identity()

    def test_missing_or_duplicate_forwarder_declaration_rejected(self):
        self.check_forwarder_count()

    def test_storybook_adapter_edge_tamper_rejected(self):
        self.check_resolved_edge()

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
        self.relocate_workspace()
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
        self.relocate_member_ids()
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
            self.change_identity(change)
            self.reject('identity mismatch|different package ID|context mismatch')

    def test_all_metadata_context_dimensions_exact(self):
        changes = self.context_changes()
        for field in ('cargo_version', 'host', 'platform', 'profile', 'features',
                      'all_features', 'no_default_features', 'locked', 'no_deps', 'format_version'):
            value = changes[field]
            with self.subTest(field=field):
                self.setUp()
                self.context[field] = value
                self.reject('context mismatch|full locked|format')


if __name__ == '__main__':
    unittest.main()
