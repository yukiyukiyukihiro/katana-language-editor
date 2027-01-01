"""実行前の入力とレシートの封印および拒否の検査。"""

import json

from .. import audit as A
from .. import contract as C
from .. import evidence as E
from .. import generation as G


def lock_text(packages):
    text = "version = 4\n"
    for package in packages:
        text += "\n[[package]]\n"
        text += "".join(f"{key} = {json.dumps(value)}\n" for key, value in package.items())
    return text


def seal(self):
    (self.frame / "before.toml").write_text(lock_text(self.before))
    (self.frame / "after.toml").write_text(lock_text(self.after))
    (self.frame / "metadata.json").write_text(json.dumps(self.metadata))
    (self.frame / "metadata-full.json").write_text(json.dumps(self.metadata))
    baseline = {"schema": "kle-sdk-baseline-v1", "frame_id": "unit-frame", "baseline_id": self.data["baseline_id"],
                "observation_kind": "parent_assistant_tool_observation", "package_count": len(self.before),
                "root_manifest_sha256": self.data["manifest17_after"]["Cargo.toml"], "lock_sha256": E.sha(self.frame / "before.toml")}
    generation = {"schema": G.SCHEMA, "frame_id": "unit-frame", "cwd": str(self.root.resolve()),
                  "target": self.data["targets"][0], "command": ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", self.data["targets"][0]],
                  "toolchain": "1.99.1", "exit_code": 0, "locked": True, "before_sha256": E.sha(self.frame / "before.toml"),
                  "after_sha256": E.sha(self.frame / "after.toml"), "metadata_sha256": E.sha(self.frame / "metadata.json"),
                  "contract_sha256": C.EXPECTED_SHA256, "source17_sha256": A.canonical_sha(self.data["manifest17_after"])}
    freeze = {"schema": "kle-sdk-freeze-v1", "frame_id": "unit-frame", "source17": self.data["manifest17_after"],
              "source_files": A.required_sources(self.root, self.data),
              "controller_files": {"controller/" + name: E.sha(self.frame / "controller" / name) for name in A.CONTROLLERS}}
    selection = {"frame_id": "unit-frame", "target": self.data["targets"][0], "selection": "adopted",
                 "observation_kind": "parent_assistant_tool_observation"}
    for name, value in [("freeze.json", freeze), ("sdk-pin-selection.json", selection)]:
        (self.frame / name).write_text(json.dumps(value))
    generation.update(run_id="a" * 32, freeze_sha256=E.sha(self.frame / "freeze.json"),
                      selection_sha256=E.sha(self.frame / "sdk-pin-selection.json"))
    common = {key: value for key, value in generation.items()
              if key not in ("schema", "command", "exit_code", "metadata_sha256")}
    facts = 'target_arch="aarch64"\ntarget_os="macos"\ntarget_env=""\ntarget_vendor="apple"\ntarget_endian="little"\ntarget_pointer_width="64"\ntarget_family="unix"\nunix\n'
    (self.frame / G.CFG_OUTPUT).write_text(facts)
    context = {"environment": {}, "cargo_config_files": {}, "operational": G.operational_environment(self.root, self.frame)}
    (self.frame / G.CONTEXT_OUTPUT).write_text(json.dumps(G.bind_context(context, G.context_binding(common, self.frame))))
    common.update(cfg_sha256=E.sha(self.frame / G.CFG_OUTPUT), context_sha256=E.sha(self.frame / G.CONTEXT_OUTPUT))
    generation.update(cfg_sha256=common["cfg_sha256"], context_sha256=common["context_sha256"])
    generation["cfg"] = {**common, "command": G.cfg_command(generation["target"]), "output": G.CFG_OUTPUT, "exit_code": 0}
    generation["graphs"] = {role: {**common, "role": role, "output": filename,
                                  "command": G.commands(generation["target"])[role], "exit_code": 0,
                                  "metadata_sha256": E.sha(self.frame / filename)}
                           for role, filename in G.OUTPUTS.items()}
    for name, value in [("baseline.json", baseline), ("generation.json", generation)]:
        (self.frame / name).write_text(json.dumps(value))


def change_json(self, name, update):
    path = self.frame / name
    value = E.read_json(path)
    update(value)
    path.write_text(json.dumps(value))


def reseal_cfg_target(self, receipt):
    fixtures = {
        "aarch64-apple-darwin": ('aarch64', 'macos', '', 'apple', 'unix'),
        "x86_64-pc-windows-msvc": ('x86_64', 'windows', 'msvc', 'pc', 'windows'),
        "x86_64-unknown-linux-gnu": ('x86_64', 'linux', 'gnu', 'unknown', 'unix'),
    }
    arch, system, env, vendor, family = fixtures[receipt["target"]]
    facts = {"target_arch": arch, "target_os": system, "target_env": env, "target_vendor": vendor,
             "target_endian": "little", "target_pointer_width": "64", "target_family": family}
    (self.frame / G.CFG_OUTPUT).write_text("".join(f'{key}={json.dumps(value)}\n' for key, value in facts.items()) + family + "\n")
    receipt["cfg_sha256"] = E.sha(self.frame / G.CFG_OUTPUT)
    for record in [receipt["cfg"], *receipt["graphs"].values()]:
        record["cfg_sha256"] = receipt["cfg_sha256"]
    receipt["cfg"].update(target=receipt["target"], command=G.cfg_command(receipt["target"]),
                          selection_sha256=receipt["selection_sha256"])
    context = E.read_json(self.frame / G.CONTEXT_OUTPUT)
    context["binding"] = G.context_binding(receipt, self.frame)
    (self.frame / G.CONTEXT_OUTPUT).write_text(json.dumps(context))
    for record in [receipt, receipt["cfg"], *receipt["graphs"].values()]:
        record["context_sha256"] = E.sha(self.frame / G.CONTEXT_OUTPUT)


def reject(self, text=None):
    result = A.run(self.frame, root=self.root)
    self.assertFalse(result["ok"], result)
    if text:
        self.assertTrue(any(text in error for error in result["errors"]), result["errors"])
