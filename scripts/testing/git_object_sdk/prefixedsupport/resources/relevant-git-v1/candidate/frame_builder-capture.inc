def capture_candidate(g):
    no_attempt(g)
    store = Store(g, BASE, retained_equal=True)
    history = g.load(HISTORY)
    manifests = {n: digest for n, digest in history['files'].items() if n.endswith('Cargo.toml')}
    g.require(len(manifests) == 17, 'historical source17')
    receipts = {}
    for name, expected in {'Cargo.lock': g.OLD_LOCK, **manifests}.items():
        raw = g.read(ROOT / name)
        g.require(g.sha(raw) == expected, 'historical bytes no longer available: ' + name)
        receipts[name] = store.put('retained/old/' + name, raw)
    controllers = {}
    for name in g.CONTROLLERS:
        controllers[name] = store.put('retained/controller15/' + name, g.read(CONTROLLER / name))
    official = {name: store.put('retained/official/' + name + '.jsonl', g.read(path))
                for name, path in OFFICIAL.items()}
    candidate = {}
    for name, (before, after) in EDITS.items():
        raw = g.receipt(receipts[name])
        g.require(raw.count(before) == 1, 'manifest edit not unique')
        proposed = raw.replace(before, after)
        g.require(g.sha(proposed) == g.MANIFESTS[name], 'candidate differs from reviewed manifest')
        candidate[name] = store.put('retained/manifest-candidates/' + name, proposed)
    binary, runtime = tools(g)
    git = probe(lambda: g.git_inventory(g.receipt(receipts['Cargo.lock'])))
    cached_git = probe(lambda: g.require_cached_git(g.receipt(receipts['Cargo.lock'])))
    registry = probe(g.registry_base)
    inventory = old_inventory(g, g.receipt(receipts['Cargo.lock']), manifests)
    store.dump('candidate-input-observation.json', dict(schema='kle-resolver-builder-candidate-observation-v1',
        observed_at=utc(), candidate_only=True, whole_source_frozen=False, actual_attempt_created=False,
        head=g.git_raw('rev-parse', 'HEAD').decode().strip(),
        branch=g.git_raw('symbolic-ref', '--short', 'HEAD').decode().strip(),
        tool_binaries=binary, runtime_tools=runtime, config_absence=g.absent_configs(),
        git_cache_inventory=git, cached_git_preauthentication=cached_git,
        registry_endpoint=registry, old_inventory=inventory,
        retained_old=receipts, controllers=controllers, official_records=official,
        manifest_candidate_data=candidate, current_source469_map=g.descriptor(SOURCE469),
        correction=g.descriptor(CORRECTION), fixed_attempt_absent=True,
        remaining_live_inputs=remaining()))
    no_attempt(g)


def probe(operation):
    try:
        value = operation()
        return dict(state='passed', value=str(value) if isinstance(value, Path) else value)
    except (ValueError, OSError, subprocess.SubprocessError) as error:
        return dict(state='refused', error=type(error).__name__ + ': ' + str(error))


def remaining():
    return ['Parent separately adopts exact two manifest candidates; this builder never applies them.',
            'All source/controller/ordinary-repair writers finish before parent invokes prepare.',
            'Re-observe HEAD/branch/status, old724 lock, source17, full source universe and mandatory closure.',
            'Rehash actual binaries/runtime resolution, official saved records, config absence and local Git cache.',
            'Fresh 12GiB/6GiB and KRR positive-or-unknown yields own; nice19 and one-job/thread policy.',
            'Parent inspects concrete unconsumed frame; launch/ownership/native/T0 remain separate gates.']


def verify_pins(g):
    pins = g.load(BASE / 'PIN-MANIFEST.json')
    for path, expected in pins['candidate_artifacts'].items():
        g.require(g.sha(g.read(BASE / path)) == expected, 'candidate artifact drift: ' + path)
    for name in g.CONTROLLERS:
        expected = pins['installed_controllers'][name]
        g.require(g.sha(g.read(CONTROLLER / name)) == expected
                  == g.sha(g.read(BASE / 'retained/controller15' / name)), 'installed controller drift: ' + name)
    g.require(g.descriptor(CORRECTION) == pins['parent_correction'], 'parent correction changed')
    g.require(g.descriptor(HISTORY) == pins['historical_before'], 'historical old-input observation changed')
    return g.load(BASE / 'candidate-input-observation.json')


def bounded_command(argv, timeout=0.5):
    result = subprocess.run(argv, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, timeout=timeout, check=True,
                            env={'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'})
    if len(result.stdout) > 16 * 1024 ** 2:
        raise ValueError('process observation byte cap')
    return result.stdout


def foreign_gate(g):
    # 他者へsignalを送らず、自分の準備だけを中断する。
    rows = bounded_command(['/bin/ps', '-axo', 'pid=,ucomm=,args=']).decode().splitlines()
    for row in rows:
        fields = row.split(None, 2)
        g.require(len(fields) >= 2, 'unknown process row; yield own')
        pid, command = fields[:2]
        if Path(command).name not in ('cargo', 'rustc', 'rustdoc'):
            continue
        g.require('katana-render-runtime' not in row and 'katana_render_runtime' not in row,
                  'KRR-positive; yield own')
        cwd = bounded_command([shutil.which('lsof'), '-a', '-p', pid, '-d', 'cwd', '-Fn']).decode()
        names = [line[1:] for line in cwd.splitlines() if line.startswith('n')]
        g.require(len(names) == 1 and names[0].startswith('/')
                  and 'katana-render-runtime' not in names[0], 'KRR-positive or unknown cwd; yield own')
    return dict(observed_at=utc(), policy='KRR-positive-or-unknown-yields-own', no_foreign_signal=True)
