def import_adapter(scope):
    # packageをimportする前に全import元のreview/freezeを照合する。
    scope.verify_sources_configs_plan()
    install_retained_imports(scope)
    from scripts.testing.git_object_sdk import msrv_adapter, msrv_capture_io
    require(Path(msrv_adapter.__file__) == ENGINE / 'msrv_adapter.py'
            and Path(msrv_capture_io.__file__) == ENGINE / 'msrv_capture_io.py', 'import escaped reviewed engine')
    # 内部の固定roleだけを共有captureへ接続し、commandや停止callbackは渡さない。
    def capture(argv, env, cwd, destination, checkpoint):
        role = scope.current_role
        require(role in ROLES and argv == fixed_commands()[role]
                and env == fixed_env(role in ('update', 'fetch')) and cwd == ROOT
                and destination == FRAME / role, 'private fixed capture arguments')
        sys.modules['_kle_dependency_resolver_guard'] = sys.modules[__name__]
        global _capture_scope
        _capture_scope = scope
        return msrv_capture_io._capture_resolver_process(role, checkpoint)
    return msrv_adapter, types.SimpleNamespace(_capture_process=capture)


_retained_imports = None
_capture_scope = None


class RetainedImports(importlib.abc.MetaPathFinder, importlib.abc.Loader):
    def __init__(self, sources, loader):
        self.sources, self.loader = sources, loader

    def find_spec(self, fullname, path=None, target=None):
        if fullname == 'scripts' or fullname.startswith('scripts.'):
            require(fullname in self.sources, 'import outside retained SDK closure: ' + fullname)
            source, raw, package = self.sources[fullname]
            spec = importlib.machinery.ModuleSpec(fullname, self, origin=str(source), is_package=package)
            if package:
                spec.submodule_search_locations = [str(source.parent)]
            return spec
        return None

    def create_module(self, spec):
        return None

    def exec_module(self, module):
        path, raw, package = self.sources[module.__name__]
        if raw is None:
            module.__path__ = [str(path.parent)]
            return
        self.loader(path, sha(raw), name=module.__name__,
                    package=module.__name__ if package else module.__name__.rpartition('.')[0], module=module)


def install_retained_imports(scope):
    global _retained_imports
    paths = {p for p in tree(ENGINE) if p.suffix == '.py'}
    paths.update(p for p in (ROOT / 'scripts/__init__.py', ROOT / 'scripts/testing/__init__.py') if p.exists())
    retained = {}
    for path in sorted(paths):
        raw = read(path)
        require(scope.review['implementation_files'].get(str(path))
                == scope.freeze_value['source_files'].get(str(path)) == sha(raw), 'unretained/unreviewed import: ' + str(path))
        retained[path] = raw
    # C1の同一raw実行helperを再利用し、package初期化を伴う通常importをしない。
    fixture = ENGINE / 'prefixedsupport/normal_entry_fixtures.py'
    syntax = ast.parse(retained[fixture])
    helper = next(n for n in syntax.body if isinstance(n, ast.FunctionDef) and n.name == 'authenticated_guard')
    context = dict(types=types, authenticated_bytes=lambda path, expected:
                   retained[path] if sha(retained[path]) == expected else invalid('source hash'))
    exec(compile(ast.Module(body=[helper], type_ignores=[]), str(fixture), 'exec', dont_inherit=True), context)
    sources = {}
    for path, raw in retained.items():
        parts = path.relative_to(ROOT).with_suffix('').parts
        package = parts[-1] == '__init__'
        name = '.'.join(parts[:-1] if package else parts)
        sources[name] = (path, raw, package)
    for name in ('scripts', 'scripts.testing', 'scripts.testing.git_object_sdk.controller'):
        sources.setdefault(name, (ROOT / name.replace('.', '/') / '__init__.py', None, True))
    if _retained_imports is not None:
        require(_retained_imports.sources == sources, 'retained import closure changed')
        return
    require(not any(n == 'scripts' or n.startswith('scripts.') for n in sys.modules), 'preloaded SDK/package is not authenticated')
    _retained_imports = RetainedImports(sources, context['authenticated_guard'])
    sys.meta_path.insert(0, _retained_imports)


def owned_module():
    # source/config/resource失敗でも、停止権限の旧固定helperだけを独立に認証する。
    path = FRAME / 'controller/owned_control.py'
    raw = read(path)
    require(sha(raw) == '7a7e3a70575b7705ce1cf871d1b758b0b5cd76b4ff6d3c652b30f3786065d671', 'owned helper changed')
    helper = types.ModuleType('resolver_owned_retained')
    helper.__file__, helper.__package__ = str(path), ''
    # C1 authenticated_guardと同じ認証済raw buffer実行。pyc/import loaderは使用しない。
    exec(compile(raw, str(path), 'exec', dont_inherit=True), helper.__dict__)
    return helper
