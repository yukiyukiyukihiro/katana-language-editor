class NamesOnly:
    def __init__(self, names):
        self.names = names

    def __iter__(self):
        return iter(self.names)

    def __len__(self):
        return len(self.names)

    def __getitem__(self, key):
        raise AssertionError("environment value read: " + key)


def consumer_cases(root):
    package = "local-consumer-exact-id"
    manifest = root / "tools/katana-parity-check/Cargo.toml"
    binding = {"source_seal_sha256": "a" * 64}
    consumer = {
        "package_id": package, "name": "katana-parity-check", "version": "0.1.0",
        "source": None, "metadata_rust_version": "1.95", "manifest_path": str(manifest),
        "target": {"name": "katana-parity-check", "kind": ["bin"], "crate_types": ["bin"],
                   "src_path": str(manifest.parent / "src/main.rs")},
        "features": ["default"], "context": "target", "workspace_root": str(root),
        "workspace_members": [package], "root_manifest_path": str(root / "Cargo.toml"),
        "source_seal_sha256": "a" * 64,
    }
    invalid = [
        {}, {**consumer, "archive": {}}, {**consumer, "workspace_root": "/elsewhere"},
        {**consumer, "source_seal_sha256": "b" * 64}, {**consumer, "workspace_members": []},
        {**consumer, "features": ["split", "split"]},
        {**consumer, "target": {**consumer["target"], "kind": ["test"]}},
    ]
    return consumer, binding, manifest, invalid


def topology_case():
    text = ("100 9 10 501 S Fri Oct 23 12:00:00 2026 bash\n"
            "200 100 200 501 S Fri Oct 23 12:00:01 2026 gtimeout\n"
            "300 200 200 501 S Fri Oct 23 12:00:02 2026 bash\n"
            "400 300 200 501 R Fri Oct 23 12:00:03 2026 python3\n")
    claim = {"watcher_pid": 100, "timeout_pid": 200, "owned_pgid": 200}
    producer = {"pid": 400, "ppid": 300, "pgid": 200, "uid": 501}
    mutations = ((300, "ppid", 100), (300, "ppid", 400), (300, "pgid", 10),
                 (200, "uid", 502), (100, "pgid", 200), (200, "state", "Z"),
                 (200, "name", "unowned"))
    return text, claim, producer, mutations


def version_cases(program):
    text = f"{program} 1.95.0 (abcdef012 2026-01-01)\nrelease: 1.95.0\nhost: aarch64-apple-darwin\n"
    bad = (text.replace("1.95.0", "1.99.1"), text.replace("1.95.0", "1.95.0-nightly"),
           text.replace("aarch64-apple-darwin", "x86_64-unknown-linux-gnu"),
           text + "release: 1.95.0\n", text.replace("release: 1.95.0\n", ""))
    return text, bad


def incomplete_guard(guard_class, path):
    class IncompleteAdapter:
        def checkpoint(self, phase, frame, binding):
            return {}
    return guard_class(IncompleteAdapter(), path, {})
