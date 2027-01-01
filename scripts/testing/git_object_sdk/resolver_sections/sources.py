def git_raw(*args):
    result = subprocess.run(['/usr/bin/git', '-C', str(ROOT), *args], stdin=subprocess.DEVNULL,
                            stdout=subprocess.PIPE, stderr=subprocess.PIPE, check=True, timeout=1,
                            env={'PATH': '/usr/bin:/bin', 'LC_ALL': 'C', 'GIT_OPTIONAL_LOCKS': '0'})
    require(len(result.stdout) <= JSON_CAP, 'git inventory cap')
    return result.stdout


def nul(raw):
    require(not raw or raw.endswith(b'\0'), 'unterminated path list')
    names = raw[:-1].split(b'\0') if raw else []
    require(all(names) and len(set(names)) == len(names), 'duplicate/empty path')
    return names


def source_universe():
    names = set(nul(git_raw('ls-files', '--cached', '--others', '--exclude-standard', '-z')))
    deleted = set(nul(git_raw('ls-files', '--deleted', '-z')))
    names.discard(b'Cargo.lock')
    deleted.discard(b'Cargo.lock')
    result = {}
    for raw in sorted(names):
        relative = Path(os.fsdecode(raw))
        require(not relative.is_absolute() and '..' not in relative.parts, 'source traversal')
        path = ROOT / relative
        if raw in deleted:
            result[str(path)] = {'kind': 'deleted-tracked'}
        else:
            safe(path)
            result[str(path)] = {'kind': 'file', 'sha256': sha(read(path))}
    require(len(result) <= 100000, 'source count cap')
    return result


def tree(root):
    safe(root, True)
    result = []
    for directory, directories, names in os.walk(root, followlinks=False):
        for name in directories:
            safe(Path(directory) / name, True)
        for name in names:
            if name.endswith(('.pyc', '.pyo')):
                continue
            result.append(safe(Path(directory) / name))
            require(len(result) <= 100000, 'tree count cap')
    return sorted(result)


def mandatory_files(copied=True):
    paths = set(tree(ENGINE))
    paths.update(path for path in (ROOT / 'scripts/__init__.py', ROOT / 'scripts/testing/__init__.py') if path.exists())
    if copied:
        paths.update(FRAME / 'controller' / name for name in CONTROLLERS)
    paths.update(OUT / 'controller' / name for name in CONTROLLERS)
    # 旧証拠・fixtureをsource17の新意味契約へ変換せずfreezeする。
    syntax = ast.parse(read(ENGINE / 'controller/frame_guard.py'))
    legacy = next(ast.literal_eval(node.value) for node in syntax.body
                  if isinstance(node, ast.Assign) and any(isinstance(t, ast.Name)
                  and t.id == 'LEGACY_REQUIRED' for t in node.targets))
    paths.update(ROOT / name for name in legacy if name != 'Cargo.lock')
    paths.add(SOURCE_BEFORE)
    v5 = ROOT / 'tmp/acceptance/release-kuc-contract-adapter-v5-20261024'
    v5_pin = v5 / 'FINAL-PINS.json'
    require(sha(read(v5_pin)) == 'e3ef535e48e0606be2039153a321a178b0bea0838948b488f628599e6208ab4e', 'old v5 pin changed')
    paths.add(v5_pin)
    for relative, digest in load(v5_pin)['artifacts'].items():
        path = v5 / relative
        require(path.is_relative_to(v5) and '..' not in path.parts and sha(read(path)) == digest, 'immutable v5 artifact changed')
        paths.add(path)
    v5_review = ROOT / 'tmp/acceptance/release-kuc-contract-adapter-review-v5-20261024/REVIEW-PINS.json'
    require(sha(read(v5_review)) == '033938eede32b4d520a82e46e54e0e3a98c55bc99ea34e6b121578d8f7f1042b', 'v5 review changed')
    paths.add(v5_review)
    history = load(SOURCE_BEFORE)
    paths.update(ROOT / name for name in history['files'] if name.endswith('Cargo.toml'))
    return paths
