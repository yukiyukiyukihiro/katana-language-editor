def prepare_parent(g, writers_finished):
    g.require(writers_finished, 'parent must establish all source writers finished')
    g.require(os.getpriority(os.PRIO_PROCESS, 0) >= 19, 'nice19 required')
    no_attempt(g)
    observed = verify_pins(g)
    for name, expected in g.MANIFESTS.items():
        g.require(g.sha(g.read(ROOT / name)) == expected, 'parent manifest adoption missing: ' + name)
    old = observed['retained_old']['Cargo.lock']
    raw = g.receipt(old)
    g.require(g.read(ROOT / 'Cargo.lock') == raw and len(g.package_map(raw)) == 724, 'old724 current lock')
    history = g.load(HISTORY)['files']
    old17 = {n: observed['retained_old'][n] for n in history if n.endswith('Cargo.toml')}
    g.require(len(old17) == 17, 'old17 closure')
    for name, desc in old17.items():
        g.require(g.sha(g.receipt(desc)) == history[name], 'old17 retained history differs')
    binaries, runtime = tools(g)
    absence = g.absent_configs()
    git = g.git_inventory(raw)
    g.require_cached_git(raw)
    g.registry_base()
    for name, desc in observed['official_records'].items():
        previous, requested, checksum = g.KNOWN[name]
        packages = g.package_map(raw)
        g.official_record(g.receipt(desc), name, requested, checksum)
        g.official_record(g.receipt(desc), name, previous,
                          packages[(name, previous, g.REGISTRY_SOURCE)]['checksum'])
    source = g.source_universe()
    state = g.git_state()
    g.require(bytes.fromhex(state['branch']).decode().strip() == 'refs/heads/release/v0.1.0', 'release branch')
    g.require(bytes.fromhex(state['stashes']) == b'', 'stash must remain empty')
    foreign = foreign_gate(g)
    capacity(g)
    no_attempt(g)
    # mkdirは既存pathを上書きしない。失敗後もrootやmarkerを削除・再利用しない。
    g.OUT.mkdir(mode=0o700)
    g.FRAME.mkdir(mode=0o700)
    (g.OUT / 'controller').mkdir(mode=0o700)
    store = Store(g, g.FRAME)
    for name in g.CONTROLLERS:
        g.write(g.OUT / 'controller' / name, g.read(CONTROLLER / name))
        g.require(g.sha(g.read(g.OUT / 'controller' / name))
                  == g.sha(g.read(BASE / 'retained/controller15' / name)), 'copied controller differs from candidate')
    inventory = store.dump('inputs/old-inventory.json', old_inventory(g, raw,
        {n: history[n] for n in old17}))
    status = store.put('inputs/git-status.nul', g.git_raw('status', '--porcelain=v1', '-z'))
    head = g.git_raw('rev-parse', 'HEAD').decode().strip()
    branch = g.git_raw('symbolic-ref', '--short', 'HEAD').decode().strip()
    observation = store.dump('inputs/parent-observation.json', parent_observation(g, head, branch, inventory, status))
    git_desc = store.dump('inputs/git-cache-inventory.json', git)
    store.dump('inputs/preparation-observation.json', dict(observed_at=utc(), config_absence=absence,
        foreign=foreign, limits=g.LIMITS, parent_writers_finished_asserted=True,
        source17_current={n: g.sha(g.read(ROOT / n)) for n in old17}, candidate_only=True,
        source469_map=g.descriptor(SOURCE469), semantic_contract_satisfied=False, release_approved=False))
    implementation = {str(p): g.sha(g.read(p)) for p in g.mandatory_files(copied=False)}
    pins = g.load(BASE / 'PIN-MANIFEST.json')
    implementation.update({str(BASE / p): digest for p, digest in pins['candidate_artifacts'].items()})
    for path in (BASE / 'PIN-MANIFEST.json', SOURCE469, CORRECTION):
        implementation[str(path)] = g.sha(g.read(path))
    review = review_value(g, observation, old, {n: old17[n] for n in g.MANIFESTS}, implementation,
                          binaries, observed['official_records'], runtime, git_desc)
    g.validate_review(review)
    store.dump('resolver-review.json', review)
    g.require(g.source_universe() == source and g.git_state() == state, 'source/git changed during preparation')
    g.require(g.git_inventory(raw) == git and g.absent_configs() == absence, 'cache/config changed during preparation')
    foreign_gate(g)
    verify_pins(g)
    g.prepare()
    g.verify_prepared()
    verify_pins(g)
    g.require(g.source_universe() == source and g.git_state() == state, 'source/git changed during freeze')
    capacity(g)
    g.require(not os.path.lexists(g.FRAME / 'resolver-consumed.json'), 'unexpected consumed marker')
    print('Prepared unconsumed frame only; parent review required. Cargo/native not run.')


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('operation', choices=('capture-candidate', 'prepare-after-parent-adoption'))
    parser.add_argument('--all-writers-finished', action='store_true')
    args = parser.parse_args()
    g = guard()
    g.require(Path(sys.executable).resolve() == g.PYTHON, 'fixed Python required')
    def expired(_signal, _frame):
        raise TimeoutError('600-second HOST preparation budget; no retry or cleanup')
    signal.signal(signal.SIGALRM, expired)
    signal.setitimer(signal.ITIMER_REAL, 600)
    if args.operation == 'capture-candidate':
        g.require(not args.all_writers_finished, 'capture is not a full-source freeze')
        capture_candidate(g)
    else:
        prepare_parent(g, args.all_writers_finished)


if __name__ == '__main__':
    try:
        main()
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        print('HOST preparation refused: ' + str(error), file=sys.stderr)
        raise SystemExit(1)
