

def output_values(frame, repo):
    frame = regular(frame / "before.toml").parent
    repo = regular(repo / "Cargo.toml").parent
    shared = generation_contract(repo)
    generation = shared.load(regular(frame / "generation.json"))
    attempt_sha = verify_consumed_attempt(frame, repo, generation)
    for name in (*shared.OUTPUTS.values(), shared.CFG_OUTPUT, shared.CONTEXT_OUTPUT, "freeze.json", "sdk-pin-selection.json"):
        regular(frame / name)
    package = require_actual_engine(repo)
    data = json.loads(regular(package / "contracts" / CONTRACT_FILE).read_text(encoding="utf-8"))
    shared.validate(generation, frame, repo, data, digest(package / "contracts" / CONTRACT_FILE),
                    shared.load(frame / "freeze.json"), shared.load(frame / "sdk-pin-selection.json"))
    if digest(regular(repo / "Cargo.lock")) != digest(regular(frame / "after.toml")):
        raise ValueError("actual Cargo.lock differs from sealed after lock")
    return {"attempt_sha256": attempt_sha, "metadata_sha256": digest(frame / "metadata.json"),
            "cfg_sha256": digest(frame / shared.CFG_OUTPUT), "context_sha256": digest(frame / shared.CONTEXT_OUTPUT),
            "metadata_full_sha256": digest(frame / "metadata-full.json"),
            "generation_sha256": digest(frame / "generation.json"),
            "freeze_sha256": digest(frame / "freeze.json"),
            "selection_sha256": digest(frame / "sdk-pin-selection.json"),
            "before_sha256": digest(frame / "before.toml"), "after_sha256": digest(frame / "after.toml")}


def seal_output(frame, repo, output):
    value = output_values(frame, repo)
    with Path(output).open("x", encoding="utf-8") as stream:
        stream.write(json.dumps(value, sort_keys=True, indent=2) + "\n")


def verify_output(frame, repo, output):
    expected = generation_contract(repo).load(regular(output))
    require_same_snapshot(expected, output_values(frame, repo))


def fixed_acceptance(frame, repo):
    verify(frame, repo)
    package = require_actual_engine(repo)
    # 任意 module/path は入口へ渡さず、元 freeze の SDK package だけを import する。
    sys.path.insert(0, str(repo))
    from scripts.testing.git_object_sdk import acceptance
    if Path(acceptance.__file__).parent != package:
        raise ValueError("acceptance resolved outside adopted fixed SDK")
    acceptance.fixed(frame)
    return acceptance


def publish_resource(frame, repo):
    fixed_acceptance(frame, repo)
    from scripts.testing.git_object_sdk import msrv_adapter
    msrv_adapter.publish_resource(frame)


def watcher_budget():
    # 新しい gtimeout group を作らず、watcher 補助処理自体の有限予算を守る。
    def expired(number, frame):
        raise TimeoutError("watcher receipt helper exceeded one-second budget")
    signal.signal(signal.SIGALRM, expired)
    signal.setitimer(signal.ITIMER_REAL, 1)
