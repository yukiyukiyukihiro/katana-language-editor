def validate_review(review):
    keys(review, ('schema', 'repo', 'release', 'parent_observation', 'old_before', 'old_manifests',
                  'manifest_after', 'implementation_files', 'tool_binaries', 'official_records',
                  'replacements', 'fixed_target', 'runtime_tools', 'git_source_inventory'))
    require(review['schema'] == 'kle-dependency-resolver-review-v1' and review['repo'] == str(ROOT)
            and review['release'] == '0.1.0' and review['fixed_target'] == TRIPLE, 'review identity')
    require(review['old_before']['sha256'] == OLD_LOCK and sha(receipt(review['old_before'])) == OLD_LOCK,
            'independent old before binding')
    require(review['old_before']['path'] != str(ROOT / 'Cargo.lock'), 'old before must be independently saved')
    historical = load(SOURCE_BEFORE)
    require(historical['files']['Cargo.lock'] == OLD_LOCK, 'historical before binding')
    observation = decode(receipt(review['parent_observation']))
    keys(observation, ('schema', 'observation_kind', 'recorded', 'observed_at', 'repo', 'head', 'branch',
                       'old_lock_sha256', 'old_lock_package_count', 'old_inventory', 'git_status', 'historical_before_observation'))
    require(observation['schema'] == 'kle-dependency-before-observation-v1'
            and observation['observation_kind'] == 'parent_assistant_tool_observation'
            and observation['recorded'] is True and observation['repo'] == str(ROOT)
            and observation['branch'] == 'release/v0.1.0' and observation['old_lock_sha256'] == OLD_LOCK
            and observation['old_lock_package_count'] == 724
            and observation['historical_before_observation'] == descriptor(SOURCE_BEFORE)
            and re.fullmatch('[0-9a-f]{40}', observation['head'])
            and git_raw('rev-parse', 'HEAD').decode().strip() == observation['head'], 'parent observation')
    require(git_raw('symbolic-ref', '--short', 'HEAD').decode().strip() == 'release/v0.1.0', 'release branch changed')
    require(isinstance(observation['observed_at'], str)
            and re.fullmatch(r'\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z', observation['observed_at']), 'observation UTC')
    for name in ('old_inventory', 'git_status', 'historical_before_observation'):
        receipt(observation[name])
    keys(review['old_manifests'], MANIFESTS)
    for name, desc in review['old_manifests'].items():
        require(sha(receipt(desc)) == historical['files'][name], 'old manifest history')
    require(review['manifest_after'] == MANIFESTS, 'reviewed manifest candidate')
    required = {str(p) for p in mandatory_files(copied=False)}
    require(required <= set(review['implementation_files']), 'review import/evidence closure incomplete')
    for path, digest in review['implementation_files'].items():
        require(sha(read(path)) == digest, 'unreviewed implementation bytes')
    keys(review['official_records'], KNOWN)
    old = package_map(receipt(review['old_before']))
    require(len(old) == 724, 'old package count')
    require(isinstance(review['replacements'], list) and len(review['replacements']) == 4, 'known replacements')
    for row in review['replacements']:
        keys(row, ('name', 'before_version', 'after_version', 'source', 'before_checksum', 'after_checksum'))
        name = row['name']
        require(name in KNOWN, 'unknown known replacement')
        previous, requested, checksum = KNOWN[name]
        require(row == dict(name=name, before_version=previous, after_version=requested,
                source=REGISTRY_SOURCE, before_checksum=old[(name, previous, REGISTRY_SOURCE)]['checksum'],
                after_checksum=checksum), 'known replacement differs')
        official_record(receipt(review['official_records'][name]), name, requested, checksum)
        official_record(receipt(review['official_records'][name]), name, previous,
                        old[(name, previous, REGISTRY_SOURCE)]['checksum'])
    require({r['name'] for r in review['replacements']} == set(KNOWN), 'duplicate known replacement')
    require(git_inventory(receipt(review['old_before'])) == decode(receipt(review['git_source_inventory'])), 'git cache not preauthenticated')
    require_cached_git(receipt(review['old_before']))
    require(set(review['runtime_tools']) == RUNTIME_TOOLS, 'runtime tool closure')
    verify_runtime_tools(review['runtime_tools'])
    registry_base()


def verify_runtime_tools(tools):
    import shutil
    require(Path(sys.executable).resolve() == PYTHON, 'unreviewed interpreter')
    require(not any(name in ('BASH_ENV', 'ENV') or name.startswith(('BASH_FUNC_', 'DYLD_', 'LD_'))
                    for name in os.environ), 'shell/loader injection environment unsupported')
    for name, desc in tools.items():
        actual = shutil.which(name)
        require(actual is not None and Path(actual).resolve() == Path(desc['path']), 'runtime tool resolution differs')
        receipt(desc)
    require((HOME / '.pyenv/versions/3.14.3/bin/python3').resolve() == PYTHON, 'legacy phase interpreter alias changed')


def prepare():
    review_path = FRAME / 'resolver-review.json'
    review = load(review_path)
    validate_review(review)
    for name in CONTROLLERS:
        source = OUT / 'controller' / name
        require(review['implementation_files'].get(str(source)) == sha(read(source)), 'unreviewed controller')
    (FRAME / 'controller').mkdir(mode=0o700)
    for name in CONTROLLERS:
        write(FRAME / 'controller' / name, read(OUT / 'controller' / name))
    write(FRAME / 'before.lock', receipt(review['old_before']))
    for name, digest in MANIFESTS.items():
        require(sha(read(ROOT / name)) == digest, 'manifest candidate not applied/reviewed')
    require(read(ROOT / 'Cargo.lock') == receipt(review['old_before']), 'before lock differs')
    source = source_universe()
    source_desc = dump(FRAME / 'source-snapshot.json', source)
    paths_desc = write(FRAME / 'source-paths.nul', b''.join(os.fsencode(p) + b'\0' for p in sorted(source)))
    git_desc = dump(FRAME / 'git-state.json', git_state())
    absence = absent_configs()
    lease = dump(FRAME / 'resolver-lease.json', dict(schema='kle-dependency-resolver-lease-v1',
                 frame_id='dependency-owned-resolver-attempt-01', state='active',
                 mutable_source='Cargo.lock', mutation_window='update-only'))
    plan = dict(schema='kle-dependency-resolver-plan-v1', repo=str(ROOT), output=str(OUT),
                frame_id='dependency-owned-resolver-attempt-01', review=descriptor(review_path),
                source_inventory=source_desc, config_absence=absence,
                git_source_inventory=review['git_source_inventory'], tool_binaries=review['tool_binaries'],
                manifest_after=MANIFESTS, old_before=review['old_before'], env_offline=fixed_env(),
                env_registry=fixed_env(True), target=TRIPLE,
                mutation=dict(path=str(ROOT / 'Cargo.lock'), window='update-only'), limits=LIMITS)
    validate_plan(plan, review)
    plan_desc = dump(FRAME / 'resolver-plan.json', plan)
    files = {str(p): sha(read(p)) for p in mandatory_files()}
    files.update({str(ROOT / name): digest for name, digest in MANIFESTS.items()})
    files.update(review['implementation_files'])
    for desc in [review['parent_observation'], review['old_before'], *review['old_manifests'].values(),
                 *review['official_records'].values(), *review['tool_binaries'].values(), *review['runtime_tools'].values()]:
        files[desc['path']] = sha(receipt(desc))
    require(str(ROOT / 'Cargo.lock') not in files, 'root lock must not be source-frozen')
    files[str(FRAME / 'before.lock')] = OLD_LOCK
    source17 = {name: sha(read(ROOT / name)) for name in load(SOURCE_BEFORE)['files'] if name.endswith('Cargo.toml')}
    require(len(source17) == 17, 'fixed source17 count')
    frozen_regular = {path: row['sha256'] for path, row in source.items() if row['kind'] == 'file'}
    frozen_regular.update(files)
    require(all(not any(c in path for c in '\n\r\\') for path in frozen_regular), 'unsupported hash escaping')
    write(OUT / 'source.sha256', ''.join(digest + '  ' + path + '\n'
          for path, digest in sorted(frozen_regular.items())).encode())
    dump(FRAME / 'resolver-freeze.json', dict(schema='kle-dependency-resolver-freeze-v1',
         frame_id=plan['frame_id'], plan=plan_desc, review=descriptor(review_path),
         source_files=files, source_paths=paths_desc, source_snapshot=source_desc,
         source17=source17,
         controller_files={'controller/' + name: sha(read(FRAME / 'controller' / name)) for name in CONTROLLERS},
         config_absence=absence, git_source_inventory=review['git_source_inventory'],
         old_before=review['old_before'], lease=lease, git_state=git_desc))
    (FRAME / 'scratch').mkdir(mode=0o700)
    (FRAME / 'guard-checkpoints').mkdir(mode=0o700)
    write(OUT / 'prepare.complete', b'prepared-unexecuted\n')


def verify_prepared():
    value = load(FRAME / 'resolver-freeze.json')
    validate_freeze(value)
    review = decode(receipt(value['review']))
    validate_review(review)
    plan = decode(receipt(value['plan']))
    validate_plan(plan, review)
    require(source_universe() == decode(receipt(value['source_snapshot'])), 'source universe changed')
    require(absent_configs() == value['config_absence'], 'config added')
    require(read(ROOT / 'Cargo.lock') == receipt(plan['old_before']), 'before mismatch')
    for path, digest in value['source_files'].items():
        require(sha(read(path)) == digest, 'frozen input drift')
    return value


def consume():
    value = verify_prepared()
    require(os.getpriority(os.PRIO_PROCESS, 0) >= 19, 'nice19 required')
    dump(FRAME / 'resolver-consumed.json', dict(schema='kle-dependency-resolver-consumed-v1',
         frame_id=value['frame_id'], run_id=uuid.uuid4().hex, repo=str(ROOT), frame=str(FRAME),
         freeze=descriptor(FRAME / 'resolver-freeze.json'), consumed_ns=time.monotonic_ns()))
