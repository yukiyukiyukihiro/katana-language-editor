def descriptor(path):
    return dict(path=str(safe(path)), sha256=sha(read(path)))


def pairs(items):
    value = {}
    for key, item in items:
        require(key not in value, 'duplicate JSON key')
        value[key] = item
    return value


def invalid(_value):
    raise ValueError('nonfinite JSON number')


def decode(raw):
    require(len(raw) <= JSON_CAP, 'JSON byte cap')
    value = json.loads(raw, object_pairs_hook=pairs, parse_constant=invalid,
                       parse_float=lambda token: finite_float(token))
    def visit(item, depth=0):
        require(depth <= 32, 'JSON depth cap')
        if isinstance(item, dict):
            for nested in item.values():
                visit(nested, depth + 1)
        elif isinstance(item, list):
            require(len(item) <= 100000, 'JSON item cap')
            for nested in item:
                visit(nested, depth + 1)
        elif type(item) is int:
            require(abs(item) <= sys.maxsize, 'JSON integer overflow')
    visit(value)
    return value


def finite_float(token):
    import math
    value = float(token)
    require(math.isfinite(value), 'JSON float overflow')
    return value


def load(path):
    return decode(read(path, JSON_CAP))


def receipt(value):
    keys(value, ('path', 'sha256'))
    require(isinstance(value['path'], str) and str(Path(value['path'])) == value['path'], 'descriptor path')
    require(isinstance(value['sha256'], str) and re.fullmatch('[0-9a-f]{64}', value['sha256']), 'descriptor SHA')
    raw = read(value['path'])
    require(sha(raw) == value['sha256'], 'descriptor changed')
    return raw


def write(path, raw):
    path = Path(path)
    safe(path.parent, True)
    require(len(raw) <= CAP, 'output byte cap')
    with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL | os.O_NOFOLLOW, 0o600), 'wb') as stream:
        stream.write(raw)
        stream.flush()
        os.fsync(stream.fileno())
    return descriptor(path)


def dump(path, value):
    return write(path, json.dumps(value, sort_keys=True, indent=2, allow_nan=False).encode() + b'\n')


def canonical(value):
    return sha(json.dumps(value, sort_keys=True, separators=(',', ':'), allow_nan=False).encode())


def fixed_commands():
    cargo, rustc = str(TOOLCHAIN / 'cargo'), str(TOOLCHAIN / 'rustc')
    manifest = ['--manifest-path', str(ROOT / 'Cargo.toml')]
    metadata = [cargo, 'metadata', *manifest, '--locked', '--offline', '--format-version', '1']
    return {
        'cargo-version': [cargo, '-vV'], 'rustc-version': [rustc, '-vV'],
        'update': [cargo, 'update', *manifest],
        'fetch': [cargo, 'fetch', *manifest, '--locked'],
        'metadata-full': [*metadata, '--all-features'],
        'metadata-target': [*metadata, '--filter-platform', TRIPLE],
    }


def fixed_env(online=False):
    return dict(HOME=str(HOME), PATH=str(TOOLCHAIN) + ':/usr/local/bin:/opt/homebrew/bin:/usr/bin:/bin',
                TMPDIR=str(FRAME / 'scratch'), LANG='C', LC_ALL='C', TZ='UTC',
                RUSTC=str(TOOLCHAIN / 'rustc'), RUSTUP_TOOLCHAIN='1.99.1',
                CARGO_BUILD_JOBS='1', RUST_TEST_THREADS='1', RAYON_NUM_THREADS='1',
                CARGO_INCREMENTAL='0', CARGO_TARGET_DIR=str(TARGET),
                CARGO_REGISTRIES_CRATES_IO_PROTOCOL='sparse', CARGO_NET_GIT_FETCH_WITH_CLI='false',
                CARGO_NET_RETRY='0', CARGO_HTTP_TIMEOUT='20', CARGO_NET_OFFLINE='false' if online else 'true')


def config_paths():
    paths = {HOME / '.cargo/config', HOME / '.cargo/config.toml'}
    for parent in (ROOT, *ROOT.parents):
        paths.update(parent / name for name in ('.cargo/config', '.cargo/config.toml',
                                               'rust-toolchain', 'rust-toolchain.toml'))
    return sorted(paths)


def absent_configs():
    for path in config_paths():
        require(not os.path.lexists(path), 'unsupported cargo/toolchain config: ' + str(path))
        require(not any(p.is_symlink() for p in path.parents), 'config parent symlink')
    return [dict(path=str(path), state='absent') for path in config_paths()]
