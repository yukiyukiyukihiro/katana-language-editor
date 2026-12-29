"""収集受領書の連鎖と発行順。"""


from .. import msrv_capture as P
from .. import msrv_capture_io as IO


def resource(self):
    raw = self.root / "raw"
    raw.write_bytes(b"raw du/df/foreign output")
    sample = self.root / "sample.json"
    IO.exclusive_json(sample, {"stdout": IO.descriptor(raw)})
    observed = {"frame_id": "frame", "run_id": "run", "deadline_ns": 1000, "sample_ns": 1,
                "watcher_pid": 100, "timeout_pid": 200, "owned_pgid": 200}
    receipt = {**observed, **{key: IO.descriptor(sample) for key in
                             ("initial_sample", "latest_sample", "foreign_observation")}}
    path = self.root / "resource.json"
    IO.exclusive_json(path, receipt)
    return {**observed, "resource_receipt": IO.descriptor(path)}, receipt


def session(self, adapter=None):
    return P._GuardSession(adapter, self.root / "frame", {"frame_id": "frame", "run_id": "run"})


def resource_all_receipts_and_raw_retained(self):
    observed, _ = self.resource()
    session = self.session()
    session.retain_resource(observed)
    self.assertEqual(set(session.guard_files), {str(self.root / name) for name in
                                              ("raw", "sample.json", "resource.json")})


def resource_missing_receipt_rejected(self):
    with self.assertRaises(KeyError):
        self.session().retain_resource({})


def resource_missing_raw_rejected(self):
    observed, receipt = self.resource()
    sample = self.root / "empty.json"
    IO.exclusive_json(sample, {})
    path = self.root / "bad-resource.json"
    IO.exclusive_json(path, {**receipt, "initial_sample": IO.descriptor(sample)})
    with self.assertRaises(ValueError):
        self.session().retain_resource({**observed, "resource_receipt": IO.descriptor(path)})


def resource_changed_raw_or_identity_rejected(self):
    observed, _ = self.resource()
    with self.assertRaises(ValueError):
        self.session().retain_resource({**observed, "sample_ns": 2})
    (self.root / "raw").write_bytes(b"changed")
    with self.assertRaises(ValueError):
        self.session().retain_resource(observed)


def resource_immutable_reuse_rejected(self):
    session = self.session()
    session.retain_files({"file": "a" * 64})
    with self.assertRaises(ValueError):
        session.retain_files({"file": "b" * 64})


def issued_nonce(self):
    nonce = "a" * 32
    path = self.root / "nonce.json"
    IO.exclusive_json(path, {"nonce": nonce, "frame_id": "frame", "run_id": "run"})
    class Adapter:
        def child_nonce(self, frame, binding):
            return self.value
    adapter = Adapter()
    adapter.value = {"nonce": nonce, "receipt": IO.descriptor(path)}
    session = self.session(adapter)
    self.assertEqual(session.child_nonce(), nonce)
    self.assertIn(str(path), session.guard_files)
    return nonce, path, adapter


def guard_policy_real_timeout_names(self):
    self.assertEqual(P.GUARD_POLICY["foreign_observation_timeout_seconds"], 0.5)
    self.assertEqual(P.GUARD_POLICY["du_df_sample_timeout_seconds"], 1)
    self.assertNotIn("foreign_interval_seconds", P.GUARD_POLICY)
    self.assertNotIn("du_df_interval_seconds", P.GUARD_POLICY)


def resource_nested_process_receipt_reaches_raw_and_missing_rejects(self):
    raw = self.root / "stdout.raw"
    raw.write_bytes(b"raw resource")
    process = self.root / "process.json"
    IO.exclusive_json(process, {"stdout": IO.descriptor(raw)})
    sample = self.root / "sample.json"
    IO.exclusive_json(sample, {"process": IO.descriptor(process)})
    closure = IO.receipt_closure(IO.descriptor(sample), self.root)
    self.assertEqual(set(closure), {str(p) for p in (raw, process, sample)})
    raw.rename(self.root / "missing-raw")
    with self.assertRaises(FileNotFoundError):
        IO.receipt_closure(IO.descriptor(sample), self.root)


def receipt_descriptor_escape_and_missing_sha_rejected(self):
    outside = self.root / "outside"
    outside.write_bytes(b"outside")
    child = self.root / "child"
    child.mkdir()
    with self.assertRaises(ValueError):
        IO.receipt_closure(IO.descriptor(outside), child)
    with self.assertRaises(ValueError):
        IO.receipt_closure({"path": str(outside)}, self.root)


def prepare_manifest(self):
    observed, _ = self.resource()
    session = self.session()
    session.retain_resource(observed)
    nonce_path = self.root / "nonce.json"
    IO.exclusive_json(nonce_path, {"nonce": "a" * 32, "frame_id": "frame", "run_id": "run"})
    session.nonce_receipt = {"nonce": "a" * 32, "receipt": IO.descriptor(nonce_path)}
    session.retain_files(IO.receipt_closure(session.nonce_receipt["receipt"], self.root))
    session.guard_observations = [{"phase": "synthetic-unit", "observed": observed}]
    session.process_observations = [{"synthetic_unit_not_actual_ps": True}]
    evidence = session.seal_evidence()
    self.assertEqual(evidence["guard_receipt_files"], session.guard_files)
    self.assertEqual(evidence["guard_observations"][0]["observed"], observed)
    return session, nonce_path
