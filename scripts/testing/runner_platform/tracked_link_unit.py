"""Independent sealed exactN real-Git domain using existing runner contracts."""

from pathlib import Path
import sys

from . import normal_unit as normal
from . import relevant_git_unit as relevant
from .collection_admission import admission
from .collection_contract import host_os
from .common import InventoryError, digest, read_json
import json
from .inventory import build_inventory

FILE = normal.SDK + 'test_tracked_links.py'
DOMAIN = 'scripts/testing/runner_platform/resources/tracked-link-domain.json'
DOMAIN_SHA256 = '10877dd9a404975fb1e00dd456405361327472cce7acb760e467eea074187cfe'


def domain(root):
    raw = (root / DOMAIN).read_bytes()
    if digest(raw) != DOMAIN_SHA256:
        raise InventoryError('tracked-link sealed domain bytes differ')
    value = json.loads(raw)
    if value['file'] != FILE:
        raise InventoryError('tracked-link sealed source differs')
    # 旧ソースの固定値は維持し、現在の各部品を個別に認証した上で照合だけに使う。
    from git_object_sdk.prefixedsupport.fixture_partitions import historical_source
    try:
        historical_source(root, FILE, value['source_sha256'])
    except (OSError, ValueError) as error:
        raise InventoryError('tracked-link sealed source differs') from error
    names = value['definitions']
    members = value['original23'] + value['added_definitions']
    if (len(value['original23']) != 23 or len(set(names)) != len(names)
            or len(set(members)) != len(members) or set(names) != set(members)):
        raise InventoryError('tracked-link original23/added definition set differs')
    return set(names)


def split(inventory, policy, suite, root, system):
    definitions = domain(root)
    expected = {FILE + '::' + name for name in definitions}
    actual = {row['source_id'] for row in inventory['rows'] if row['source_id'].split('::')[0] == FILE}
    if actual != expected:
        raise InventoryError('tracked-link exact sealed definition set differs')
    for source, entry in policy['sources'].items():
        if source.split('::')[0] == FILE:
            if entry['classification'] != 'X' or entry['required_os'] != ['linux', 'macos']:
                raise InventoryError('tracked-link domain must remain X/LM')
    classes = {name.split('.')[0]: sum(item.split('.')[0] == name.split('.')[0] for item in definitions)
               for name in definitions}
    return relevant._partition(inventory, policy, suite, root, system, FILE, classes)


def child(root, output, system):
    if system not in {'linux', 'macos'}:
        raise InventoryError('tracked-link real Git child requires POSIX')
    inventory = build_inventory(root)
    policy = read_json(root / normal.POLICY)
    inv = dict(inventory, rows=[row for row in inventory['rows'] if row['source_id'].split('::')[0] == FILE])
    pol = dict(policy, sources={source: entry for source, entry in policy['sources'].items()
                               if source.split('::')[0] == FILE})
    plan, *_rest = split(inv, pol, normal.discover(root, 'test_tracked_links.py'), root, system)
    record = normal.run_selected(plan, plan['new_suite'], output, kind='tracked-link-unit-only')
    relevant.verify_record(plan, record)
    return record


def launch(root, directory, system):
    if system not in {'linux', 'macos'}:
        raise InventoryError('tracked-link real Git child requires POSIX')
    return normal.launch_bounded(root, directory, system, 'runner_platform.tracked_link_unit',
                                 '--tracked-link-child', 'tracked-link-result.json')


def run_domain(root, directory, system, plan):
    if plan['host_os'] != system or (system == 'windows' and plan['selected']):
        raise InventoryError('tracked-link plan/host or Windows not-required differs')
    if system == 'windows':
        # 対象外23件を成功実行へ数えず、POSIX fixtureとcaptureを起動しない。
        record = normal.run_selected(plan, plan['new_suite'], directory / 'tracked-link-result.json',
                                     kind='tracked-link-not-required')
    else:
        record = launch(root, directory, system)
    relevant.verify_record(plan, record)
    return record


def main():
    root = Path(__file__).resolve().parents[3]
    if len(sys.argv) != 3 or sys.argv[1] != '--tracked-link-child':
        raise InventoryError('unknown tracked-link unit arguments')
    directory = Path(sys.argv[2]).resolve(strict=True)
    if not directory.is_relative_to(root / 'tmp/acceptance'):
        raise InventoryError('tracked-link output outside ignored acceptance root')
    before = admission(root)
    child(root, directory / 'tracked-link-result.json', host_os())
    if admission(root) != before:
        raise InventoryError('tracked-link source drift')
    return 0


if __name__ == '__main__':
    raise SystemExit(main())
