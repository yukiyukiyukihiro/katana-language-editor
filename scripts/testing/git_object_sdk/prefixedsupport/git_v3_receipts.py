"""受領書とコマンドの対応。"""

from .. import msrv_files as F


def receipt_missing_rejected(self):
    self.fixture().collect()
    self.receipt().rename(self.path / "missing")
    with self.assertRaises(OSError):
        self.verify()


def receipt_unknown_field_rejected(self):
    self.fixture().collect()
    self.rewrite(self.receipt(), lambda r: r.update(accepted=True))
    with self.assertRaises(ValueError):
        self.verify()


def receipt_duplicate_key_rejected(self):
    self.fixture().collect()
    raw = self.receipt().read_text()
    self.receipt().write_text('{"status":"collected",' + raw[1:])
    with self.assertRaises(ValueError):
        self.verify()


def receipt_forged_status_rejected(self):
    self.fixture().collect()
    self.rewrite(self.receipt(), lambda r: r.update(status="pending"))
    with self.assertRaises(ValueError):
        self.verify()


def receipt_forged_success_cannot_authenticate_source(self):
    f = self.fixture()
    f.collect()
    f.manifest.write_bytes(b"forged source")
    self.rewrite(self.receipt(), lambda r: r.update(status="collected", pending=None))
    with self.assertRaises(ValueError):
        self.verify()


def receipt_bool_counts_rejected(self):
    self.fixture().collect()
    self.rewrite(self.receipt(), lambda r: r.update(objects=True))
    with self.assertRaises(ValueError):
        self.verify()


def receipt_artifact_seal_rejected(self):
    self.fixture().collect()
    self.rewrite(self.receipt(), lambda r: r.update(artifact_seal="0" * 64))
    with self.assertRaises(ValueError):
        self.verify()


def receipt_artifact_subset_rehashed_rejected(self):
    self.fixture().collect()
    def change(r):
        r["artifact_sha256"].pop(str(self.command()))
        r["artifact_seal"] = F.canonical(r["artifact_sha256"])
    self.rewrite(self.receipt(), change)
    with self.assertRaises(ValueError):
        self.verify()


def receipt_self_cycle_rejected(self):
    self.fixture().collect()
    def change(r):
        r["artifact_sha256"][str(self.receipt())] = F.sha(self.receipt())
        r["artifact_seal"] = F.canonical(r["artifact_sha256"])
    self.rewrite(self.receipt(), change)
    with self.assertRaises(ValueError):
        self.verify()


def command_missing_rejected(self):
    self.fixture().collect()
    self.command().rename(self.path / "missing")
    with self.assertRaises(OSError):
        self.verify()


def command_unknown_field_resealed_rejected(self):
    self.fixture().collect()
    self.rewrite(self.command(), lambda r: r.update(skip=True))
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()


def command_false_success_resealed_rejected(self):
    self.fixture().collect()
    self.rewrite(self.command(), lambda r: r.update(exit_code=128, completed=True))
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()


def command_bool_success_resealed_rejected(self):
    self.fixture().collect()
    self.rewrite(self.command(), lambda r: r.update(completed=1))
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()


def command_other_frame_descriptor_resealed_rejected(self):
    self.fixture().collect()
    path = self.path / "other-frame-stdout"
    path.write_bytes(F.receipt(F.load(self.command())["stdout"]))
    self.rewrite(self.command(), lambda r: r.update(stdout=F.descriptor(path)))
    self.reseal()
    with self.assertRaises(ValueError):
        self.verify()
