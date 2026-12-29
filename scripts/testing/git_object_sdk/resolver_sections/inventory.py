def git_inventory(old_lock):
    require(sha(old_lock) == OLD_LOCK, 'Git scope requires authenticated old lock')
    helper = _git_scope_helper()
    boundary = types.SimpleNamespace(require=require, safe=safe, read=read,
                                     sha=sha, package_map=package_map)
    return helper.inventory(old_lock, HOME / '.cargo/git', boundary)


def _git_scope_helper():
    deadline = time.monotonic() + 1
    path = ENGINE / '_resolver_git_scope.py'
    root = read(path)
    require(sha(root) == '91f3715d8fda961cbb3ab66b929d0ce1bfd73ac64b9dfa3f0df48c13787e9014',
            'unreviewed resolver Git helper bytes')
    require(time.monotonic() < deadline, 'resolver Git helper load budget')
    # 依存の導入部も含めて照合し、結合後は旧版の全バイトと再照合する。
    def part(name, expected, first):
        source = read(ENGINE / name)
        require(sha(source) == expected, 'unreviewed resolver Git helper bytes')
        require(time.monotonic() < deadline, 'resolver Git helper load budget')
        return source[source.index(first):]

    raw = b'\n\n'.join((
        part('_resolver_git_scope_io.py',
             'f3b03d0b3a46e7ba402eec5537706679fb19aba923c7b5f72ebf9cb017b6a788', b'"""'),
        part('_resolver_git_scope_objects.py',
             '36a25f960960ca3c511453cc0e2683097fb280391832e475c27188da85fb286d', b'def pointer('),
        part('_resolver_git_scope_files.py',
             '9632fdfb8237a1928ada267bf80307ef69393628b3210cc8e04a147bde76d738', b'class TrackedAlias('),
        root[root.index(b'def alias_target('):],
    ))
    require(sha(raw) == '678236dfa4a3629f6a0b79603cecc824fac95e596554550b5d2652b383c4f43f',
            'unreviewed resolver Git helper bytes')
    helper = types.ModuleType('_resolver_git_scope_retained')
    helper.__file__ = str(path)
    code = compile(raw, str(path), 'exec', dont_inherit=True)
    require(time.monotonic() < deadline, 'resolver Git helper load budget')
    exec(code, helper.__dict__)
    require(time.monotonic() < deadline, 'resolver Git helper import budget')
    return helper


def require_cached_git(old_lock):
    git_inventory(old_lock)


def validate_plan(plan, review):
    keys(plan, ('schema', 'repo', 'output', 'frame_id', 'review', 'source_inventory', 'config_absence',
                'git_source_inventory', 'tool_binaries', 'manifest_after', 'old_before', 'env_offline',
                'env_registry', 'target', 'mutation', 'limits'))
    require(plan['schema'] == 'kle-dependency-resolver-plan-v1' and plan['repo'] == str(ROOT)
            and plan['output'] == str(OUT) and plan['target'] == TRIPLE
            and isinstance(plan['frame_id'], str) and re.fullmatch('[A-Za-z0-9._-]{1,80}', plan['frame_id']), 'fixed plan identity')
    require(plan['limits'] == LIMITS and all(type(plan['limits'][k]) is type(v) for k, v in LIMITS.items()), 'fixed limits')
    require(plan['manifest_after'] == MANIFESTS == review['manifest_after']
            and plan['old_before'] == review['old_before'] and plan['old_before']['sha256'] == OLD_LOCK,
            'review manifest/before mismatch')
    require(plan['mutation'] == dict(path=str(ROOT / 'Cargo.lock'), window='update-only'), 'lock-only window')
    require(plan['env_offline'] == fixed_env() and plan['env_registry'] == fixed_env(True), 'fixed complete environment')
    require(plan['tool_binaries'] == review['tool_binaries'], 'tool review mismatch')
    keys(plan['tool_binaries'], ('cargo', 'rustc', 'python'))
    for name, path in dict(cargo=TOOLCHAIN / 'cargo', rustc=TOOLCHAIN / 'rustc', python=PYTHON).items():
        require(plan['tool_binaries'][name]['path'] == str(path), 'fixed tool path')
    require(plan['review'] == descriptor(FRAME / 'resolver-review.json'), 'review descriptor differs')
    require(decode(receipt(plan['review'])) == review, 'plan review bytes differ')
    require(plan['config_absence'] == absent_configs(), 'plan config absence differs')
    receipt(plan['source_inventory'])
    receipt(plan['git_source_inventory'])


def validate_freeze(value):
    keys(value, ('schema', 'frame_id', 'plan', 'review', 'source_files', 'source_paths',
                 'source_snapshot', 'source17', 'controller_files', 'config_absence',
                 'git_source_inventory', 'old_before', 'lease', 'git_state'))
    require(value['schema'] == 'kle-dependency-resolver-freeze-v1'
            and value['frame_id'] == 'dependency-owned-resolver-attempt-01', 'freeze identity')
    plan = decode(receipt(value['plan']))
    require(value['plan'] == descriptor(FRAME / 'resolver-plan.json')
            and value['review'] == plan['review'] and value['old_before'] == plan['old_before']
            and value['source_snapshot'] == plan['source_inventory']
            and value['git_source_inventory'] == plan['git_source_inventory']
            and value['config_absence'] == plan['config_absence'], 'freeze/plan binding')
    names = {name for name in load(SOURCE_BEFORE)['files'] if name.endswith('Cargo.toml')}
    require(len(names) == 17 and set(value['source17']) == names, 'source17 set')
    for name, digest in value['source17'].items():
        require(sha(read(ROOT / name)) == digest, 'source17 changed')
    for name in CONTROLLERS:
        require(value['controller_files'].get('controller/' + name) == sha(read(FRAME / 'controller' / name)),
                'freeze controller bytes')
    receipt(value['source_paths'])
    receipt(value['lease'])
