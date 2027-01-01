def git_inventory():
    path = HOME / '.cargo/git'
    require(path.is_dir(), 'preexisting git cache is required; no network git fetch')
    return {str(p): sha(read(p)) for p in tree(path)}


def require_cached_git(old_lock):
    packages = [key for key in package_map(old_lock) if key[2].startswith('git+')]
    checkout_root = HOME / '.cargo/git/checkouts'
    checkouts = [path.parent for path in tree(checkout_root) if path.name == '.git']
    # .gitがdirectoryの通常checkoutも対象にする。read-only object確認のみ。
    for directory, directories, _names in os.walk(checkout_root, followlinks=False):
        if '.git' in directories:
            checkouts.append(Path(directory))
            directories.remove('.git')
    for _name, _version, source in packages:
        revision = source.rsplit('#', 1)[1]
        found = False
        for checkout in checkouts:
            result = subprocess.run(['/usr/bin/git', '-C', str(checkout), 'cat-file', '-e', revision + '^{commit}'],
                     stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                     timeout=1, check=False, env={'PATH': '/usr/bin:/bin', 'GIT_OPTIONAL_LOCKS': '0'})
            if result.returncode == 0:
                found = True
                break
        require(found, 'git revision absent from preauthenticated local checkout')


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
