def package_map(raw):
    value = tomllib.loads(raw.decode('utf-8'))
    keys(value, ('version', 'package'))
    require(type(value['version']) is int and value['version'] in (3, 4), 'lock format')
    packages = value['package']
    require(isinstance(packages, list) and 0 < len(packages) <= 100000, 'package count')
    result = {}
    for package in packages:
        require(isinstance(package, dict) and {'name', 'version'} <= set(package)
                and set(package) <= {'name', 'version', 'source', 'checksum', 'dependencies', 'replace'}, 'package shape')
        require(all(isinstance(package[k], str) and package[k] for k in ('name', 'version')), 'package identity')
        source = package.get('source', '')
        require(isinstance(source, str), 'package source')
        identity = (package['name'], package['version'], source)
        require(identity not in result, 'duplicate lock identity')
        if source.startswith('registry+'):
            require(source == REGISTRY_SOURCE and re.fullmatch('[0-9a-f]{64}', package.get('checksum', '')), 'registry source/checksum')
        elif source:
            require(source.startswith('git+') and re.search(r'#[0-9a-f]{40}$', source), 'unsupported source/revision')
        dependencies = package.get('dependencies', [])
        require(isinstance(dependencies, list) and all(isinstance(d, str) for d in dependencies)
                and len(set(dependencies)) == len(dependencies), 'dependency edges')
        result[identity] = package
    return result


def whole_lock_diff(before, after):
    old, new = package_map(before), package_map(after)
    # git/localのidentityとedgeは更新不可。registryは全差分を未承認候補として保持する。
    old_fixed = {key: value for key, value in old.items() if key[2] != REGISTRY_SOURCE}
    new_fixed = {key: value for key, value in new.items() if key[2] != REGISTRY_SOURCE}
    require(old_fixed == new_fixed, 'git/local identity or edges changed')
    replacements = []
    for name, (previous, requested, checksum) in KNOWN.items():
        old_rows = [p for key, p in old.items() if key[0] == name]
        new_rows = [p for key, p in new.items() if key[0] == name]
        require(len(old_rows) == len(new_rows) == 1, 'known pin missing/duplicated')
        require(old_rows[0]['version'] == previous and old_rows[0].get('source') == REGISTRY_SOURCE,
                'known old pin differs')
        require(new_rows[0]['version'] == requested and new_rows[0].get('source') == REGISTRY_SOURCE
                and new_rows[0].get('checksum') == checksum, 'known new pin differs')
        replacements.append(dict(name=name, before=old_rows[0], after=new_rows[0]))
    changed = [dict(identity=list(key), before=old.get(key), after=new.get(key))
               for key in sorted(set(old) | set(new)) if old.get(key) != new.get(key)]
    return dict(schema='kle-dependency-whole-lock-diff-v2', before_package_count=len(old),
                after_package_count=len(new), known_replacements=replacements, changes=changed,
                changed_registry=[row for row in changed if row['identity'][2] == REGISTRY_SOURCE],
                fixed_git_local_equal=True, candidate_only=True, release_approved=False)


def lock_stat(path):
    return retained_file(path)[1]


def official_record(raw, name, version, checksum, *, require_available=True):
    records = [decode(line) for line in raw.splitlines() if line]
    selected = [row for row in records if row.get('name') == name and row.get('vers') == version]
    require(len(selected) == 1 and type(selected[0].get('yanked')) is bool
            and (not require_available or selected[0]['yanked'] is False)
            and selected[0].get('cksum') == checksum, 'official record missing/yanked/checksum')
    return selected[0]


def sparse_records(raw):
    # Cargo sparse cache: binary header + etag + version/NUL/JSON pairs.
    records = []
    for chunk in raw.split(b'\0'):
        if chunk.startswith(b'{'):
            records.append(decode(chunk))
    require(records, 'sparse cache record missing')
    return records


def registry_base():
    safe(REGISTRY, True)
    index = REGISTRY / 'index/index.crates.io-1949cf8c6b5b557f'
    safe(index, True)
    config = load(index / 'config.json')
    require(config.get('dl') == 'https://static.crates.io/crates'
            and set(config) <= {'dl', 'api', 'auth-required'} and config.get('auth-required', False) is False,
            'nonofficial registry download endpoint')
    return index


def registry_closure(packages, directory):
    index = registry_base()
    result = []
    for package in packages:
        name, version, checksum = (package[k] for k in ('name', 'version', 'checksum'))
        require(re.fullmatch('[A-Za-z0-9_-]+', name) and re.fullmatch('[A-Za-z0-9.+_-]+', version), 'registry path')
        relative = ('1/' + name if len(name) == 1 else '2/' + name if len(name) == 2 else
                    '3/' + name[0] + '/' + name if len(name) == 3 else name[:2] + '/' + name[2:4] + '/' + name)
        index_path = index / '.cache' / relative
        raw = read(index_path)
        record = official_record(b'\n'.join(json.dumps(r).encode() for r in sparse_records(raw)), name, version, checksum)
        archive = REGISTRY / 'cache/index.crates.io-1949cf8c6b5b557f' / (name + '-' + version + '.crate')
        require(sha(read(archive)) == checksum, 'archive checksum differs from actual lock/index')
        source = REGISTRY / 'src/index.crates.io-1949cf8c6b5b557f' / (name + '-' + version)
        from scripts.testing.git_object_sdk import msrv_capture_context as context
        _relative, observed = context.registry_inventory(source, archive, checksum)
        checksum_file = source / '.cargo-checksum.json'
        retained = write(directory / (name + '-' + version + '.index.raw'), raw)
        result.append(dict(name=name, version=version, source=REGISTRY_SOURCE, checksum=checksum,
                           official_record=record, index=retained, archive=descriptor(archive),
                           checksum_file=descriptor(checksum_file) if checksum_file.exists() else None,
                           files=observed))
    return result


def changed_registry_records(diff, directory):
    index = registry_base()
    records = []
    for row in diff['changed_registry']:
        package = row['after'] if row['after'] is not None else row['before']
        name, version = package['name'], package['version']
        require(re.fullmatch('[A-Za-z0-9_-]+', name), 'changed registry package name')
        relative = ('1/' + name if len(name) == 1 else '2/' + name if len(name) == 2 else
                    '3/' + name[0] + '/' + name if len(name) == 3 else name[:2] + '/' + name[2:4] + '/' + name)
        raw = read(index / '.cache' / relative)
        official = official_record(b'\n'.join(json.dumps(r).encode() for r in sparse_records(raw)),
                                   name, version, package['checksum'], require_available=row['after'] is not None)
        retained = write(directory / (uuid.uuid4().hex + '.index.raw'), raw)
        records.append(dict(identity=row['identity'], before=row['before'], after=row['after'],
                            official_record=official, index=retained,
                            candidate_only=True, semantic_contract_satisfied=False))
    return records
