def request_capture_stop():
    # collectorはwatcherの子ではないため旧stopを直接呼べない。元watcherへ固定要求だけを残す。
    require(_capture_scope is not None and _capture_scope.current_role in ROLES, 'no active fixed capture')
    return dump(OUT / 'resolver-capture-stop-request.json', dict(
        binding=_capture_scope.binding, role=_capture_scope.current_role,
        state='failed-awaiting-original-watcher-stop-and-reap'))


def authenticate_process(role, value, scope, directory, *, expected_pgid=None):
    keys(value, ('argv', 'env', 'cwd', 'pid', 'pgid', 'exit_code', 'completed', 'started_ns', 'finished_ns', 'stdout', 'stderr'))
    require(value['argv'] == fixed_commands()[role] and value['cwd'] == str(ROOT)
            and value['env'] == fixed_env(role in ('update', 'fetch'))
            and type(value['pid']) is int and value['pid'] > 1
            and type(value['pgid']) is int and value['pgid'] == (os.getpgrp() if expected_pgid is None else expected_pgid)
            and type(value['exit_code']) is int and value['exit_code'] == 0 and value['completed'] is True
            and type(value['started_ns']) is int and type(value['finished_ns']) is int
            and 0 < value['started_ns'] <= value['finished_ns'] <= time.time_ns(), 'real process binding/exit')
    for name in ('stdout', 'stderr'):
        require(value[name]['path'] == str(directory / (name + '.raw')), 'raw path differs')
        receipt(value[name])
    if role.endswith('version'):
        raw = receipt(value['stdout']).decode('utf-8')
        require(re.search(r'^release: 1\.99\.1$', raw, re.M)
                and re.search(r'^host: ' + re.escape(TRIPLE) + '$', raw, re.M), 'toolchain version/host')
    elif role.startswith('metadata-'):
        metadata = decode(receipt(value['stdout']))
        require(isinstance(metadata, dict) and metadata.get('version') == 1
                and isinstance(metadata.get('packages'), list) and isinstance(metadata.get('resolve'), dict), 'metadata graph missing')
    require(scope.binding['run_id'] == load(FRAME / 'resolver-consumed.json')['run_id'], 'run changed')


def update_wait_boundary(exit_code):
    # 実wait直後に先に窓を閉じる。失敗・absence・partialは再取得で候補化できない。
    scope = _capture_scope
    require(scope is not None and scope.current_role == 'update', 'no active update capture')
    dump(FRAME / 'lock-window-closed.json', dict(role='update', **scope.binding, exit_code=exit_code))
    if exit_code != 0:
        dump(FRAME / 'update-wait-failed.json', dict(binding=scope.binding, exit_code=exit_code))
        raise ValueError('update wait nonzero; no candidate')
    raw, info = retained_file(ROOT / 'Cargo.lock')
    after = write(FRAME / 'candidate.lock', raw)
    dump(FRAME / 'update-wait-boundary.json', dict(binding=scope.binding, exit_code=exit_code,
         after=after, actual_root_stat=info))


def capture_candidate(scope, process):
    boundary = load(FRAME / 'update-wait-boundary.json')
    require(boundary['binding'] == scope.binding and boundary['exit_code'] == 0,
            'update wait boundary missing/failed')
    require((FRAME / 'lock-window-closed.json').is_file(), 'update window not closed at wait')
    raw, info = receipt(boundary['after']), boundary['actual_root_stat']
    diff = whole_lock_diff(receipt(scope.plan['old_before']), raw)
    after = boundary['after']
    diff_desc = dump(FRAME / 'lock-diff.json', diff)
    current, current_info = retained_file(ROOT / 'Cargo.lock')
    require(current == raw and current_info == info, 'lock changed after wait capture')
    value = dict(schema='kle-dependency-resolver-lock-candidate-v1', **scope.binding,
                 before=scope.plan['old_before'], after=after, actual_root_stat=info,
                 update_process=process, lock_diff=diff_desc, candidate_only=True,
                 semantic_contract_satisfied=False, release_approved=False)
    dump(FRAME / 'updated-lock.json', value)
    return value


def collect():
    scope = Scope()
    adapter_module, io = import_adapter(scope)
    dump(FRAME / 'collection-started.json', dict(binding=scope.binding, roles=list(ROLES)))
    adapter = adapter_module.ResolverResourceAdapter(scope)
    processes = {}
    previous_end = 0
    for role in ROLES:
        scope.current_role = role
        directory = FRAME / role
        directory.mkdir(mode=0o700)
        adapter.checkpoint('role-enter', FRAME, scope.binding)
        if role == 'update':
            dump(FRAME / 'lock-window-open.json', dict(role='update', frame_id=scope.binding['frame_id'], run_id=scope.binding['run_id']))
        value = io._capture_process(fixed_commands()[role], fixed_env(role in ('update', 'fetch')),
                                   ROOT, directory, lambda phase: adapter.checkpoint(phase, FRAME, scope.binding))
        require(value == load(directory / 'process.json'), 'process raw reread differs')
        authenticate_process(role, value, scope, directory)
        require(value['started_ns'] >= previous_end, 'process sequence reversed')
        previous_end = value['finished_ns']
        processes[role] = descriptor(directory / 'process.json')
        if role == 'update':
            capture_candidate(scope, processes[role])
        scope.verify_lock_for_current_role()
        adapter.checkpoint('role-exit', FRAME, scope.binding)
    packages = [p for p in package_map(read(FRAME / 'candidate.lock')).values() if p.get('source') == REGISTRY_SOURCE]
    cache_dir = FRAME / 'registry-evidence'
    cache_dir.mkdir(mode=0o700)
    cache = dump(FRAME / 'registry-closure.json', dict(packages=registry_closure(packages, cache_dir)))
    changes = changed_registry_records(load(FRAME / 'lock-diff.json'), cache_dir)
    changes_desc = dump(FRAME / 'changed-registry-records.json', dict(schema='kle-resolver-changed-registry-v1', records=changes))
    adapter.checkpoint('registry-closure', FRAME, scope.binding)
    snapshot = dump(FRAME / 'source-snapshot-after.json', source_universe())
    checkpoints = [descriptor(p) for p in sorted((FRAME / 'guard-checkpoints').glob('*.json'))]
    dump(FRAME / 'resolver-receipt.json', dict(schema='kle-dependency-resolver-receipt-v1',
         **scope.binding, freeze=descriptor(FRAME / 'resolver-freeze.json'), plan=descriptor(FRAME / 'resolver-plan.json'),
         before=scope.plan['old_before'], candidate=descriptor(FRAME / 'updated-lock.json'),
         processes=processes, guard_checkpoints=checkpoints, registry_closure=cache, changed_registry=changes_desc,
         metadata_context=dict(target=TRIPLE, locked=True, offline=True, full_all_features=True,
                               target_all_features=False, no_deps=False), source_snapshot_after=snapshot,
         candidate_only=True, semantic_contract_satisfied=False, release_approved=False))


def partial(reason):
    raw_desc = info = snapshot = None
    error = None
    marker = None
    try:
        marker = load(FRAME / 'resolver-consumed.json')
    except (ValueError, OSError):
        pass
    phase = next((role for role in reversed(ROLES) if (FRAME / role).is_dir()), 'postflight')
    process = FRAME / phase / 'process.json'
    process_desc = None
    try:
        process_desc = descriptor(process) if process.is_file() else None
    except (ValueError, OSError) as exc:
        reason += '; process: ' + str(exc)
    try:
        raw = read(ROOT / 'Cargo.lock')
        info = lock_stat(ROOT / 'Cargo.lock')
        raw_desc = write(OUT / ('partial-' + uuid.uuid4().hex + '.lock'), raw)
    except (ValueError, OSError) as exc:
        error = type(exc).__name__ + ': ' + str(exc)
    try:
        snapshot = dump(OUT / ('partial-source-' + uuid.uuid4().hex + '.json'), source_universe())
    except (ValueError, OSError, subprocess.SubprocessError) as exc:
        reason += '; source: ' + str(exc)
    return dump(OUT / ('partial-failure-' + uuid.uuid4().hex + '.json'),
                dict(schema='kle-dependency-resolver-partial-v1',
                     frame_id=marker.get('frame_id') if marker else None,
                     run_id=marker.get('run_id') if marker else None,
                     phase=phase, reason=reason, process=process_desc, lock_raw=raw_desc,
                     lock_stat=info, lock_read_error=error, source_snapshot=snapshot,
                     recorded_at=datetime.datetime.now(datetime.timezone.utc).isoformat().replace('+00:00', 'Z')))
