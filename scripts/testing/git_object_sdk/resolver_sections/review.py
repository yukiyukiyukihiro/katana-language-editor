def validate_review(review):
    keys(review, ('schema', 'repo', 'release', 'parent_observation', 'old_before', 'old_manifests',
                  'manifest_after', 'implementation_files', 'tool_binaries', 'official_records',
                  'replacements', 'fixed_target', 'runtime_tools', 'git_source_inventory'))
    require(review['schema'] == 'kle-dependency-resolver-review-v1' and review['repo'] == str(ROOT)
            and review['release'] == '0.1.0' and review['fixed_target'] == TRIPLE, 'review identity')
    require(review['old_before']['sha256'] == OLD_LOCK and sha(receipt(review['old_before'])) == OLD_LOCK,
            'independent old before binding')
    require(review['old_before']['path'] != str(ROOT / 'Cargo.lock'), 'old before must be independently saved')
    historical = load(SOURCE_BEFORE)
    require(historical['files']['Cargo.lock'] == OLD_LOCK, 'historical before binding')
    observation = decode(receipt(review['parent_observation']))
    keys(observation, ('schema', 'observation_kind', 'recorded', 'observed_at', 'repo', 'head', 'branch',
                       'old_lock_sha256', 'old_lock_package_count', 'old_inventory', 'git_status', 'historical_before_observation'))
    require(observation['schema'] == 'kle-dependency-before-observation-v1'
            and observation['observation_kind'] == 'parent_assistant_tool_observation'
            and observation['recorded'] is True and observation['repo'] == str(ROOT)
            and observation['branch'] == 'release/v0.1.0' and observation['old_lock_sha256'] == OLD_LOCK
            and observation['old_lock_package_count'] == 724
            and observation['historical_before_observation'] == descriptor(SOURCE_BEFORE)
            and re.fullmatch('[0-9a-f]{40}', observation['head'])
            and git_raw('rev-parse', 'HEAD').decode().strip() == observation['head'], 'parent observation')
    require(git_raw('symbolic-ref', '--short', 'HEAD').decode().strip() == 'release/v0.1.0', 'release branch changed')
    require(isinstance(observation['observed_at'], str)
            and re.fullmatch(r'\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d(?:\.\d+)?Z', observation['observed_at']), 'observation UTC')
    for name in ('old_inventory', 'git_status', 'historical_before_observation'):
        receipt(observation[name])
    keys(review['old_manifests'], MANIFESTS)
    for name, desc in review['old_manifests'].items():
        require(sha(receipt(desc)) == historical['files'][name], 'old manifest history')
    require(review['manifest_after'] == MANIFESTS, 'reviewed manifest candidate')
    required = {str(p) for p in mandatory_files(copied=False)}
    require(required <= set(review['implementation_files']), 'review import/evidence closure incomplete')
    for path, digest in review['implementation_files'].items():
        require(sha(read(path)) == digest, 'unreviewed implementation bytes')
    keys(review['official_records'], KNOWN)
    old = package_map(receipt(review['old_before']))
    require(len(old) == 724, 'old package count')
    require(isinstance(review['replacements'], list) and len(review['replacements']) == 4, 'known replacements')
    for row in review['replacements']:
        keys(row, ('name', 'before_version', 'after_version', 'source', 'before_checksum', 'after_checksum'))
        name = row['name']
        require(name in KNOWN, 'unknown known replacement')
        previous, requested, checksum = KNOWN[name]
        require(row == dict(name=name, before_version=previous, after_version=requested,
                source=REGISTRY_SOURCE, before_checksum=old[(name, previous, REGISTRY_SOURCE)]['checksum'],
                after_checksum=checksum), 'known replacement differs')
        official_record(receipt(review['official_records'][name]), name, requested, checksum)
        official_record(receipt(review['official_records'][name]), name, previous,
                        old[(name, previous, REGISTRY_SOURCE)]['checksum'])
    require({r['name'] for r in review['replacements']} == set(KNOWN), 'duplicate known replacement')
    require(git_inventory(receipt(review['old_before'])) == decode(receipt(review['git_source_inventory'])), 'git cache not preauthenticated')
    require_cached_git(receipt(review['old_before']))
    require(set(review['runtime_tools']) == RUNTIME_TOOLS, 'runtime tool closure')
    verify_runtime_tools(review['runtime_tools'])
    registry_base()


def verify_runtime_tools(tools):
    import shutil
    require(Path(sys.executable).resolve() == PYTHON, 'unreviewed interpreter')
    require(not any(name in ('BASH_ENV', 'ENV') or name.startswith(('BASH_FUNC_', 'DYLD_', 'LD_'))
                    for name in os.environ), 'shell/loader injection environment unsupported')
    for name, desc in tools.items():
        actual = shutil.which(name)
        require(actual is not None and Path(actual).resolve() == Path(desc['path']), 'runtime tool resolution differs')
        receipt(desc)
    require((HOME / '.pyenv/versions/3.14.3/bin/python3').resolve() == PYTHON, 'legacy phase interpreter alias changed')
