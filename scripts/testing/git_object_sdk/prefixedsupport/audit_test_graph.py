"""依存グラフと生成履歴の改変。"""


from .. import audit as A


def fixed_saved_input_control_passes_without_running_sdk(self):
    self.assertTrue(self.work.is_relative_to(A.ROOT / "tmp/acceptance"))
    result = A.run(self.frame, root=self.root)
    self.assertTrue(result["ok"], result["errors"])


def f1_lock_identity_omitted_from_metadata_rejected(self):
    self.metadata["packages"].pop()
    self.metadata["resolve"]["nodes"].pop()
    self.seal()
    self.reject("coverage")


def f1_metadata_identity_not_in_lock_rejected(self):
    self.package("gix-object")["version"] = "0.66.9"
    self.seal()
    self.reject("ID/identity")


def f1_before_sdk_checksum_must_match_historical_published_identity(self):
    next(item for item in self.before if item["name"] == "gix-odb")["checksum"] = "0" * 64
    self.seal()
    self.reject("before SDK checksum")


def f1_fabricated_id_rejected(self):
    self.package("gix-object")["id"] = "invented-id"
    self.seal()
    self.reject("ID/identity")


def f1_normal_sdk_alias_must_match_declaration(self):
    self.node("gix-object")["deps"][0]["name"] = "invented_alias"
    self.seal()
    self.reject("kind disagreement")


def f1_root_sdk_cannot_become_optional_in_metadata(self):
    root = self.package("katana-parity-check")
    next(dep for dep in root["dependencies"] if dep["name"] == "gix-object")["optional"] = True
    self.seal()
    self.reject("exact/minimal")


def f1_dangling_edge_rejected(self):
    self.node("gix-object")["deps"][0]["pkg"] = "missing-package"
    self.seal()
    self.reject("dangling")


def f1_sdk_lock_command_edge_hidden_from_metadata_rejected(self):
    command = next(item for item in self.after if item["name"].startswith("unit-only"))
    old_name = command["name"]
    command["name"] = "gix-command"
    for item in self.before:
        if item["name"] == old_name:
            item["name"] = "gix-command"
    next(item for item in self.after if item["name"] == "gix-object")["dependencies"].append("gix-command 1.0.0")
    self.seal()
    self.reject()


def f1_omitted_required_sdk_normal_edge_rejected(self):
    self.node("gix-object")["deps"].pop()
    self.seal()
    self.reject("omitted mandatory")


def f1_normal_edge_absent_from_lock_rejected(self):
    next(item for item in self.after if item["name"] == "gix-object")["dependencies"].pop()
    self.seal()
    self.reject("absent from lock")


def f1_normal_edge_disguised_as_dev_rejected(self):
    self.node("gix-object")["deps"][0]["dep_kinds"][0]["kind"] = "dev"
    self.seal()
    self.reject("kind disagreement")


def f1_generation_wrong_metadata_hash_rejected(self):
    self.change_json("generation.json", lambda v: v.update(metadata_sha256="0" * 64))
    self.reject("generation receipt")


def f1_generation_unlocked_command_rejected(self):
    self.change_json("generation.json", lambda v: v.update(command=["cargo", "metadata"]))
    self.reject("generation receipt")


def f1_generation_wrong_target_rejected(self):
    self.change_json("generation.json", lambda v: v.update(target="unreviewed-target"))
    self.reject("generation receipt")


def f1_generation_nonzero_exit_rejected(self):
    self.change_json("generation.json", lambda v: v.update(exit_code=1))
    self.reject("generation receipt")


def f1_generation_other_frame_rejected(self):
    self.change_json("generation.json", lambda v: v.update(frame_id="other"))
    self.reject("frame disagreement")
