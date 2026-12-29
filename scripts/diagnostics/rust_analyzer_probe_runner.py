import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

from rust_analyzer_probe_client import *

def run(root, output, rust_source_archive=None):
    verify_reference(root)
    cargo_lock = git(root, "cat-file", "blob", f"{REVISION}:Cargo.lock")
    if not output.is_relative_to(REPO / "target" / "acceptance") or output.exists():
        raise ValueError("output must be new and inside KLE target/acceptance")
    output.parent.mkdir(parents=True, exist_ok=True)
    config = {"cargo": {"buildScripts": {"enable": False}, "extraArgs": ["--locked", "--offline"],
                        "targetDir": str(output.parent / "cargo-target"), "allTargets": False},
              "procMacro": {"enable": False}, "checkOnSave": False, "numThreads": 2}
    report = dict(diagnostic_only=True, semantic_complete=False, execution_performed=False,
                  revision=REVISION, config=config, queries=[], errors=[],
                  limits=["build scripts disabled", "proc macros disabled", "host configuration only",
                          "definition lookup is not transitive closure or native input evidence"])
    report["engine"] = subprocess.run(["rust-analyzer", "--version"], cwd=root, check=True,
                                      capture_output=True, text=True).stdout.strip()
    with (output.parent / "stderr.log").open("xb") as stderr:
        client = Client(root, stderr, output.parent / "cargo-target")
        try:
            report["initialize"] = client.request("initialize", {
                "processId": os.getpid(), "rootUri": root.as_uri(),
                "capabilities": {"experimental": {"serverStatusNotification": True},
                                 "textDocument": {"documentSymbol": {"hierarchicalDocumentSymbolSupport": True}},
                                 "general": {"positionEncodings": ["utf-16"]}},
                "initializationOptions": config,
                "workspaceFolders": [{"uri": root.as_uri(), "name": "fixed-katana"}]})
            client.send(dict(method="initialized", params={}))
            report["server_status"] = client.ready()
            opened = set()
            for name, relative, needle, prefix in QUERIES:
                path = root / relative
                data = path.read_bytes()
                if data != git(root, "cat-file", "blob", f"{REVISION}:{relative}"):
                    raise ValueError(f"source identity mismatch: {relative}")
                text = data.decode("utf-8")
                if text.count(needle) != 1:
                    raise ValueError(f"ambiguous query anchor: {name}")
                before = text[:text.index(needle) + len(prefix)]
                position = dict(line=before.count("\n"), character=len(before.rsplit("\n", 1)[-1].encode("utf-16-le")) // 2)
                if relative not in opened:
                    client.send(dict(method="textDocument/didOpen", params={"textDocument": {
                        "uri": path.as_uri(), "languageId": "rust", "version": 1, "text": text}}))
                    opened.add(relative)
                result = client.request("textDocument/definition", dict(textDocument={"uri": path.as_uri()}, position=position))
                report["queries"].append(dict(name=name, path=relative, source_sha256=hashlib.sha256(data).hexdigest(),
                                              position=position, result=result))
                if not result:
                    report["errors"].append(f"unresolved definition: {name}")
                if name == "show":
                    report["external_edges"] = follow_edges(client, result)
                    report["text_buffer_edges"] = follow_text_buffer(client, result)
                    report["cursor_range_edges"] = follow_cursor_range(client, result)
                    report["cursor_call_hierarchy"] = follow_cursor_call_hierarchy(
                        client, report["cursor_range_edges"])
                    report["cursor_transitive_hierarchy"] = follow_cursor_transitive_hierarchy(
                        client, report["cursor_call_hierarchy"], cargo_lock)
                    if rust_source_archive is not None:
                        sysroot = subprocess.run(
                            ["rustc", "--print", "sysroot"], cwd=root, check=True,
                            capture_output=True, text=True).stdout.strip()
                        boundaries = report["cursor_transitive_hierarchy"]["boundaries"]
                        authenticate_stdlib_boundaries(boundaries, Path(sysroot), rust_source_archive)
                        authenticate_macro_expansions(boundaries, client)
                        authenticate_macro_call_sites(report["cursor_transitive_hierarchy"])
        except (OSError, ValueError, RuntimeError, TimeoutError, EOFError) as error:
            report["errors"].append(str(error))
        finally:
            client.close()
            report["notifications"] = client.notifications
            report["engine_exit_code"] = client.process.returncode
    verify_reference(root)
    with output.open("x") as destination:
        json.dump(report, destination, ensure_ascii=False, indent=2)
    return 1 if report["errors"] else 0
