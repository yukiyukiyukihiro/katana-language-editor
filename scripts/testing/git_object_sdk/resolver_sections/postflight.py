def sample_values(sample_id):
    require(isinstance(sample_id, str) and re.fullmatch(r'initial|prestart|final|loop-[1-9][0-9]*', sample_id),
            'fixed watcher sample id')
    values = load(OUT / 'samples' / (sample_id + '.stdout'))
    keys(values, ('sample_id', 'target_kib', 'free_kib', 'target_identity', 'registry_kib', 'registry_identity'))
    require(values['sample_id'] == sample_id, 'sample id differs')
    for key in ('target_kib', 'registry_kib', 'free_kib'):
        require(type(values[key]) is int and 0 <= values[key] <= sys.maxsize, 'sample numeric field')
    for key in ('target_identity', 'registry_identity'):
        token = values[key]
        require(isinstance(token, str) and (sample_id == 'initial' and token == 'absent'
                or re.fullmatch(r'(0|[1-9][0-9]{0,18}):(0|[1-9][0-9]{0,18})', token)), 'sample root identity')
    require(read(OUT / 'samples' / (sample_id + '.exit.txt')) == b'0\n', 'sample exit')
    if sample_id != 'initial':
        initial = load(OUT / 'samples/initial.stdout')
        growth = sum(max(0, values[k] - initial[k]) for k in ('target_kib', 'registry_kib'))
        require(growth <= 6291456, 'combined cache growth exceeds 6GiB')
    require(values['free_kib'] >= 12582912, 'free space below 12GiB')
    print(values['target_kib'], values['free_kib'], values['target_identity'],
          values['registry_kib'], values['registry_identity'])


def shell_postflight():
    require(not os.path.lexists(OUT / 'shell-cleanup-failed.txt'), 'shell cleanup failed')
    for name in ('shell-postflight-finalized.txt', 'postflight-exit.txt', 'exit.txt', 'stage-exit.txt'):
        require(read(OUT / name) == b'0\n', 'shell postflight not finalized successfully: ' + name)
    rows = read(OUT / 'postflight-summary.txt').decode('utf-8').splitlines()
    summary = pairs(row.split('=', 1) for row in rows)
    required = ('gate_exit', 'snapshot_exit', 'snapshot_compare_exit', 'frame_compare_exit',
                'output_compare_exit', 'lock_after_hash_exit', 'final_sample_exit', 'rust_scan_exit',
                'group_scan_exit', 'acceptance_compare_exit', 'summary_exit')
    keys(summary, (*required, 'scope_note', 'unrelated_rust_policy'))
    require(all(summary[key] == '0' for key in required), 'shell summary has failed component')
    require(summary['scope_note'] == 'Only narrow cargo/rustc/rustdoc process-name and recorded stage-group observations; no global descendant absence claim'
            and summary['unrelated_rust_policy'] == 'Observed separately; only owned stage-group absence is a postflight requirement', 'shell summary scope changed')
    require(read(OUT / 'remaining-stage-group.txt') == b'', 'shell owned group not absent')
    return {name: descriptor(OUT / name) for name in
            ('shell-postflight-finalized.txt', 'postflight-exit.txt', 'postflight-summary.txt',
             'exit.txt', 'stage-exit.txt', 'remaining-stage-group.txt', 'remaining-rust-processes.txt')}


def postflight():
    failure = None
    state = 'failed'
    closure = {}
    frame_id = run_id = stop_reason = None
    stage_exit = wait_exit = None
    source_compare = lock_integrity = last_sample = owned_postflight = stage_receipt = None
    shell_evidence = None
    try:
        shell_evidence = shell_postflight()
        scope = Scope()
        frame_id, run_id = scope.binding['frame_id'], scope.binding['run_id']
        scope.verify_lock_for_current_role()
        require((FRAME / 'updated-lock.json').exists(), 'no candidate')
        lock_integrity = dump(FRAME / 'lock-integrity.json', dict(
            candidate=descriptor(FRAME / 'updated-lock.json'), actual_root=descriptor(ROOT / 'Cargo.lock'),
            actual_root_stat=lock_stat(ROOT / 'Cargo.lock'), same_bytes_and_stat=True))
        require(read(OUT / 'stage-exit.txt') == read(OUT / 'exit.txt') == b'0\n', 'stage/wait failure')
        stage_exit = wait_exit = int(read(OUT / 'stage-exit.txt'))
        require(read(OUT / 'owned-reap.state') == b'done\n' and not (OUT / 'resource-stop.txt').exists(), 'owned stop/reap pending')
        post_paths = list(OUT.glob('owned-postflight-*.json'))
        posts = [load(p) for p in post_paths]
        require(len(posts) == 1 and posts[0]['state'] == 'done' and posts[0]['members'] == [], 'owned group absence missing')
        require(posts[0]['additional_kill_performed'] is False, 'additional signal authority forbidden')
        owned_postflight = descriptor(post_paths[0])
        for path in ('owned-completion.json', 'owned-ack.json', 'owned-anchor-release.json'):
            safe(OUT / path)
        claim = load(OUT / 'owned-bootstrap.json')
        completion = load(OUT / 'owned-completion.json')
        ack = load(OUT / 'owned-ack.json')
        release = load(OUT / 'owned-anchor-release.json')
        require(completion['nonce'] == ack['nonce'] == claim['nonce']
                and completion['exit_code'] == release['exit_code'] == 0 and ack['state'] == 'release'
                and ack['completion_sha256'] == sha(read(OUT / 'owned-completion.json'))
                and release['released_ns'] >= ack['ack_ns'] > completion['completed_ns'], 'owned completion/ack/release closure')
        receipt_value = load(FRAME / 'resolver-receipt.json')
        stage_receipt = descriptor(FRAME / 'resolver-receipt.json')
        keys(receipt_value, ('schema', 'frame_id', 'run_id', 'controller_sha256', 'freeze', 'plan',
                            'before', 'candidate', 'processes', 'guard_checkpoints', 'registry_closure',
                            'changed_registry', 'metadata_context', 'source_snapshot_after',
                            'candidate_only', 'semantic_contract_satisfied', 'release_approved'))
        require(receipt_value['schema'] == 'kle-dependency-resolver-receipt-v1'
                and receipt_value['candidate_only'] is True
                and receipt_value['semantic_contract_satisfied'] is False
                and receipt_value['release_approved'] is False
                and all(receipt_value[k] == scope.binding[k] for k in scope.binding)
                and receipt_value['freeze'] == descriptor(FRAME / 'resolver-freeze.json')
                and receipt_value['plan'] == descriptor(FRAME / 'resolver-plan.json')
                and receipt_value['before'] == scope.plan['old_before']
                and receipt_value['candidate'] == descriptor(FRAME / 'updated-lock.json')
                and receipt_value['metadata_context'] == dict(target=TRIPLE, locked=True, offline=True,
                    full_all_features=True, target_all_features=False, no_deps=False), 'stage receipt schema/phase binding')
        require(receipt_value['run_id'] == scope.binding['run_id'] and set(receipt_value['processes']) == set(ROLES), 'receipt binding')
        module, _io = import_adapter(scope)
        initial = load(OUT / 'samples/initial.stdout')
        final = load(OUT / 'samples/final.stdout')
        module.resolver_sample_values(initial, final)
        last_sample, _last = module.sample_bundle(OUT, 'final', FRAME / 'final-sample.json', resolver=True)
        require(read(OUT / 'samples/final.exit.txt') == b'0\n', 'final sample failed')
        for path in OUT.glob('samples/final-*.json'):
            record = load(path)
            require(record['ended_monotonic'] * 10 ** 9 <= module.seconds_ns(read(OUT / 'deadline.stdout').decode().strip()), 'final sample beyond original deadline')
        previous_end = 0
        for role in ROLES:
            value = decode(receipt(receipt_value['processes'][role]))
            authenticate_process(role, value, scope, FRAME / role, expected_pgid=claim['timeout']['pgid'])
            require(value['started_ns'] >= previous_end, 'postflight process sequence reversed')
            previous_end = value['finished_ns']
        cache = decode(receipt(receipt_value['registry_closure']))
        from scripts.testing.git_object_sdk import msrv_capture_context as context
        for package in cache['packages']:
            receipt(package['index'])
            receipt(package['archive'])
            source = REGISTRY / 'src/index.crates.io-1949cf8c6b5b557f' / (package['name'] + '-' + package['version'])
            _relative, observed = context.registry_inventory(source, Path(package['archive']['path']), package['checksum'])
            require(observed == package['files'], 'registry source changed after collection')
        dump(FRAME / 'lease-closed.json', dict(binding=scope.binding, state='closed'))
        actual_source = dump(FRAME / 'postflight-source-snapshot.json', source_universe())
        require(receipt(actual_source) == receipt(scope.freeze_value['source_snapshot']), 'source compare differs')
        source_compare = dump(FRAME / 'source-compare.json', dict(
            before=scope.freeze_value['source_snapshot'], after=actual_source, equal=True))
        closure = {str(p): sha(read(p)) for p in tree(OUT)
                   if p.name not in ('index.json', 'watcher-context.json') and not p.name.startswith('.owned-')}
        from scripts.testing.git_object_sdk import msrv_files
        closure.update(msrv_files.closure(receipt_value))
        state = 'resolved_candidate'
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as exc:
        stop_reason = str(exc)
        failure = partial(stop_reason)
        if (OUT / 'resource-stop.txt').is_file():
            stop_reason = read(OUT / 'resource-stop.txt').decode('utf-8').strip() + ': ' + stop_reason
            if 'KRR' in stop_reason or 'foreign' in stop_reason:
                state = 'yielded'
        if (OUT / 'owned-reap.state').is_file() and read(OUT / 'owned-reap.state') != b'done\n':
            state = 'pending_reap'
    dump(OUT / 'resolver-postflight.json', dict(schema='kle-dependency-resolver-postflight-v1',
         frame_id=frame_id, run_id=run_id, state=state, stop_reason=stop_reason,
         stage_exit=stage_exit, wait_exit=wait_exit, source_compare=source_compare,
         lock_integrity=lock_integrity, last_sample=last_sample, owned_postflight=owned_postflight,
         stage_receipt=stage_receipt, closure=closure, partial_failure=failure,
         shell_postflight=shell_evidence,
         semantic_contract_satisfied=False, release_approved=False))
    require(state == 'resolved_candidate', 'resolver postflight failed')
