"""固定スキーマと、候補作成時の観測記録。"""

import ast
import datetime
from pathlib import Path
import subprocess


def schema_keys(source, function, parameter):
    node = next(n for n in ast.parse(source).body if isinstance(n, ast.FunctionDef) and n.name == function)
    return next(ast.literal_eval(n.args[1]) for n in ast.walk(node)
                if isinstance(n, ast.Call) and isinstance(n.func, ast.Name) and n.func.id == 'keys'
                and isinstance(n.args[0], ast.Name) and n.args[0].id == parameter)


def utc():
    return datetime.datetime.now(datetime.timezone.utc).isoformat().replace('+00:00', 'Z')


def old_inventory(g, raw, manifests):
    packages = g.package_map(raw)
    g.require(g.sha(raw) == g.OLD_LOCK and len(packages) == 724, 'old724 lock binding')
    return dict(schema='kle-resolver-old-input-inventory-v1', lock_sha256=g.OLD_LOCK,
                package_count=len(packages), packages=[packages[k] for k in sorted(packages)],
                historical_manifest17=manifests)


def parent_observation(g, head, branch, inventory, status):
    return dict(schema='kle-dependency-before-observation-v1',
                observation_kind='parent_assistant_tool_observation', recorded=True, observed_at=utc(),
                repo=str(g.ROOT), head=head, branch=branch, old_lock_sha256=g.OLD_LOCK,
                old_lock_package_count=724, old_inventory=inventory, git_status=status,
                historical_before_observation=g.descriptor(g.SOURCE_BEFORE))


def review_value(g, observation, old, old_manifests, implementation, binaries, official, runtime, git):
    packages = g.package_map(g.receipt(old))
    return dict(schema='kle-dependency-resolver-review-v1', repo=str(g.ROOT), release='0.1.0',
                parent_observation=observation, old_before=old, old_manifests=old_manifests,
                manifest_after=g.MANIFESTS, implementation_files=implementation, tool_binaries=binaries,
                official_records=official, replacements=[dict(name=name, before_version=previous,
                    after_version=requested, source=g.REGISTRY_SOURCE,
                    before_checksum=packages[(name, previous, g.REGISTRY_SOURCE)]['checksum'],
                    after_checksum=checksum) for name, (previous, requested, checksum) in g.KNOWN.items()],
                fixed_target=g.TRIPLE, runtime_tools=runtime, git_source_inventory=git)


def probe(operation):
    try:
        value = operation()
        return dict(state='passed', value=str(value) if isinstance(value, Path) else value)
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        return dict(state='refused', error=type(error).__name__ + ': ' + str(error))


def remaining():
    return ['Parent separately adopts exact two manifest candidates; this builder never applies them.',
            'All source/controller/ordinary-repair writers finish before parent invokes prepare.',
            'After parent manifest adoption and admission, seal authenticates the current full-source snapshot.',
            'Re-observe HEAD/branch/status, old724 lock, source17, full source universe and mandatory closure.',
            'Rehash actual binaries/runtime resolution, official saved records, config absence and local Git cache.',
            'Fresh 12GiB/6GiB and KRR positive-or-unknown yields own; nice19 and one-job/thread policy.',
            'Parent inspects concrete unconsumed frame; launch/ownership/native/T0 remain separate gates.']
