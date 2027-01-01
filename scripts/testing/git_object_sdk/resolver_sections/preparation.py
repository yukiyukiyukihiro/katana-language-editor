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
