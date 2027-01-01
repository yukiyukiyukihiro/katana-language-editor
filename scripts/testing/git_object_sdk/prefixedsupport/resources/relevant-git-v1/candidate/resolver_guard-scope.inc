class Scope:
    def __init__(self):
        self.output, self.frame, self.repo = OUT, FRAME, ROOT
        self.freeze_value = load(FRAME / 'resolver-freeze.json')
        validate_freeze(self.freeze_value)
        self.plan = decode(receipt(self.freeze_value['plan']))
        self.review = decode(receipt(self.freeze_value['review']))
        self.verify_sources_configs_plan()
        marker = load(FRAME / 'resolver-consumed.json')
        keys(marker, ('schema', 'frame_id', 'run_id', 'repo', 'frame', 'freeze', 'consumed_ns'))
        require(marker['schema'] == 'kle-dependency-resolver-consumed-v1'
                and marker['freeze'] == descriptor(FRAME / 'resolver-freeze.json')
                and marker['repo'] == str(ROOT) and marker['frame'] == str(FRAME)
                and marker['frame_id'] == self.plan['frame_id']
                and re.fullmatch('[0-9a-f]{32}', marker['run_id'])
                and type(marker['consumed_ns']) is int and 0 < marker['consumed_ns'] <= time.monotonic_ns(), 'consumed binding')
        self.identity = dict(frame_id=marker['frame_id'], run_id=marker['run_id'],
                             controller_files=self.freeze_value['controller_files'])
        self.binding = dict(frame_id=marker['frame_id'], run_id=marker['run_id'],
                            controller_sha256=canonical(self.identity['controller_files']))
        self.current_role = None
        self.verify_lock_for_current_role()

    @property
    def resource_policy(self):
        return dict(owned_root=str(TARGET), timeout_seconds=600, free_floor_bytes=12 * 1024 ** 3,
                    growth_cap_bytes=6 * 1024 ** 3, du_df_sample_timeout_seconds=1,
                    foreign_observation_timeout_seconds=0.5, ownership_verified=True,
                    measurement_active=True, postflight_required=True)

    def verify_sources_configs_plan(self):
        freeze = self.freeze_value
        validate_plan(self.plan, self.review)
        require(absent_configs() == freeze['config_absence'], 'config absence changed')
        require(source_universe() == decode(receipt(freeze['source_snapshot'])), 'source set/type/hash changed')
        for path, digest in freeze['source_files'].items():
            require(sha(read(path)) == digest, 'frozen source changed: ' + path)
        require(set(freeze['controller_files']) == {'controller/' + n for n in CONTROLLERS}, 'resolver controller exact15')
        for name in CONTROLLERS:
            digest = freeze['controller_files']['controller/' + name]
            require(sha(read(FRAME / 'controller' / name)) == sha(read(OUT / 'controller' / name)) == digest,
                    'live/copied controller mismatch')
        for desc in self.plan['tool_binaries'].values():
            receipt(desc)
        for desc in self.review['runtime_tools'].values():
            receipt(desc)
        verify_runtime_tools(self.review['runtime_tools'])
        require(load(FRAME / 'resolver-lease.json') == dict(schema='kle-dependency-resolver-lease-v1',
                frame_id=self.plan['frame_id'], state='active', mutable_source='Cargo.lock', mutation_window='update-only'), 'lease changed')
        receipt(freeze['lease'])
        require(git_state() == decode(receipt(freeze['git_state'])), 'HEAD/index/stash/ref state changed')
        require(git_inventory(receipt(freeze['old_before'])) == decode(receipt(freeze['git_source_inventory'])), 'git cache inventory changed')

    def verify_lock_for_current_role(self):
        opened = FRAME / 'lock-window-open.json'
        closed = FRAME / 'updated-lock.json'
        if closed.exists():
            value = load(closed)
            keys(value, ('schema', 'frame_id', 'run_id', 'controller_sha256', 'before', 'after',
                         'actual_root_stat', 'update_process', 'lock_diff', 'candidate_only',
                         'semantic_contract_satisfied', 'release_approved'))
            require(value['schema'] == 'kle-dependency-resolver-lock-candidate-v1'
                    and all(value[k] == self.binding[k] for k in self.binding)
                    and value['candidate_only'] is True and value['semantic_contract_satisfied'] is False
                    and value['release_approved'] is False, 'candidate frame/run/phase mismatch')
            require(decode(receipt(value['lock_diff'])) == whole_lock_diff(receipt(value['before']), receipt(value['after'])),
                    'actual whole lock diff changed')
            require(read(ROOT / 'Cargo.lock') == receipt(value['after'])
                    and lock_stat(ROOT / 'Cargo.lock') == value['actual_root_stat'], 'after lock bytes/identity changed')
            return
        if opened.exists():
            value = load(opened)
            require(value == dict(role='update', frame_id=self.plan['frame_id'], run_id=self.binding['run_id']), 'lock window binding')
            if (FRAME / 'lock-window-closed.json').exists():
                require((FRAME / 'update-wait-boundary.json').is_file(), 'window closed without valid candidate')
                boundary = load(FRAME / 'update-wait-boundary.json')
                require(boundary['exit_code'] == 0 and boundary['binding'] == self.binding,
                        'window closed without valid wait boundary')
                raw, info = retained_file(ROOT / 'Cargo.lock')
                require(raw == receipt(boundary['after']) and info == boundary['actual_root_stat'],
                        'lock changed after wait boundary')
            return
        require(read(ROOT / 'Cargo.lock') == receipt(self.plan['old_before']), 'before lock changed outside update')

    def retain_checkpoint(self, phase, observed):
        return dump(FRAME / 'guard-checkpoints' / (uuid.uuid4().hex + '.json'),
                    dict(phase=phase, binding=self.binding, observed=observed,
                         lock_window='update' if (FRAME / 'lock-window-open.json').exists()
                         and not (FRAME / 'lock-window-closed.json').exists()
                         and not (FRAME / 'updated-lock.json').exists() else 'immutable'))


def git_state():
    return {name: git_raw(*args).hex() for name, args in {
        'head': ('rev-parse', 'HEAD'), 'branch': ('symbolic-ref', 'HEAD'),
        'refs': ('show-ref',), 'stashes': ('stash', 'list'),
        'index': ('ls-files', '--stage', '-z'),
    }.items()}
