"""Toolchain and Cargo artifact observations for the fixed MSRV producer."""

from pathlib import Path

from . import generation as G
from . import msrv_capture_context as C
from . import msrv_capture_io as IO


def observe(session, destination, name, argv, env):
    session.checkpoint("before-" + name)
    output = destination / name
    output.mkdir(mode=0o700)
    return IO._capture_process(argv, env, C.REPO, output, session.checkpoint)


def toolchain(session, destination, env):
    receipts, tools = {}, {}
    rustup_before = IO.sha(C.RUSTUP)
    for program in ("cargo", "rustc"):
        locate = observe(session, destination, program + "-locate",
                         [str(C.RUSTUP), "which", "--toolchain", C.VERSION, program], env)
        binary = C.located_binary(IO.read_observation(locate), program)
        digest = IO.sha(binary)
        verbose = observe(session, destination, program + "-version", [str(binary), "-vV"], env)
        text = IO.read_observation(verbose)
        C.parse_version(text, program)
        if IO.sha(binary) != digest:
            raise ValueError("toolchain binary changed during version observation")
        tools[program] = {"path": str(binary), "sha256": digest, "version_verbose": text}
        receipts[program + "_locate"], receipts[program + "_version"] = locate, verbose
    for name, extra in (("host_cfg", []), ("target_cfg", ["--target", C.HOST])):
        receipt = observe(session, destination, name, [tools["rustc"]["path"], "--print", "cfg", *extra], env)
        tools[name], receipts[name] = IO.read_observation(receipt), receipt
    if tools["host_cfg"] != tools["target_cfg"] or not tools["host_cfg"]:
        raise ValueError("native host/target cfg observations disagree")
    G.cfg_facts(tools["host_cfg"])
    if IO.sha(C.RUSTUP) != rustup_before:
        raise ValueError("toolchain locator changed")
    return tools, receipts, {str(C.RUSTUP): rustup_before}


def artifact_observations(stdout, child):
    files, sources = {}, set()
    with IO.safe_path(stdout).open("rb") as stream:
        count = 0
        while line := stream.readline(IO.JSON_CAP + 1):
            count += 1
            if count > IO.FILE_COUNT_CAP:
                raise ValueError("Cargo message count cap exceeded")
            message = IO.loads(line)
            if not isinstance(message, dict):
                raise ValueError("Cargo message is not an object")
            if message.get("reason") != "compiler-artifact":
                continue
            sources.add(str(IO.safe_path(message["target"]["src_path"])))
            outputs = list(message["filenames"])
            if message.get("executable") is not None:
                outputs.append(message["executable"])
            for value in outputs:
                path = IO.safe_path(value)
                if not path.is_relative_to(child):
                    raise ValueError("artifact output escapes empty child")
                files[str(path)] = IO.sha(path)
    return files, sources
