

@bounded
def bootstrap(output, timeout_pid):
    if type(timeout_pid) is not int or timeout_pid <= 1:
        raise ValueError("invalid bootstrap timeout PID")
    until = time.monotonic() + 1
    while True:
        rows, raw = snapshot(output, "bootstrap")
        anchors = [r for r in rows.values() if r["ppid"] == timeout_pid and r["name"] == "bash"]
        if len(anchors) == 1:
            break
        if time.monotonic() >= until:
            raise ValueError("stage anchor not observed; pending original timeout")
        time.sleep(0.01)
    watcher = identity(rows[os.getppid()])
    timer = identity(rows[timeout_pid])
    anchor = identity(anchors[0])
    claim = dict(schema="owned-bootstrap-v2", nonce=uuid.uuid4().hex,
                 watcher=watcher, timeout=timer, anchor=anchor,
                 observed_ns=time.monotonic_ns(), process_snapshot=raw)
    # 公開前にも実親子関係を検査するため、同じ制約を明示する。
    if (timer["ppid"] != watcher["pid"] or timer["pid"] != timer["pgid"]
            or anchor["pgid"] != timer["pgid"] or watcher["pgid"] == timer["pgid"]
            or timer["name"] != "gtimeout"):
        raise ValueError("bootstrap ownership mismatch")
    publish(output, "owned-bootstrap.json", claim)


@bounded
def stop(output, interrupt=False):
    result = dict(state="pending", signal_sent=False, observed_ns=time.monotonic_ns())
    try:
        rows, raw = snapshot(output, "stop")
        claim = authenticate(output, rows)
        # 最後のカーネル照合後、固定した元timeout以外へは通知しない。
        if identity(rows[claim["timeout"]["pid"]]) != claim["timeout"]:
            raise ValueError("timeout changed before signal")
        os.kill(claim["timeout"]["pid"], signal.SIGINT if interrupt else signal.SIGTERM)
        result.update(state="signalled-awaiting-reap", signal_sent=True,
                      timeout_pid=claim["timeout"]["pid"], process_snapshot=raw)
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
        result["error"] = str(error)
    publish(output, "owned-stop-" + uuid.uuid4().hex + ".json", result)
    return 0 if result["signal_sent"] else 1


@bounded
def complete(output, code):
    # EXIT trapの同期子。signal失敗でもanchorを解放せず元timeoutの期限を守る。
    signal.signal(signal.SIGTERM, signal.SIG_IGN)
    signal.signal(signal.SIGINT, signal.SIG_IGN)
    bootstrap_deadline = time.monotonic() + HELPER_SECONDS
    while not (output / "owned-bootstrap.json").exists():
        if time.monotonic() >= bootstrap_deadline:
            raise HelperBudgetExceeded("bootstrap finite budget exhausted; pending, signal=false")
        time.sleep(0.01)
    claim = load(output / "owned-bootstrap.json")
    rows, raw = snapshot(output, "completion")
    own = identity(rows[os.getpid()])
    if (identity(rows[os.getppid()]) != claim["anchor"]
            or own["ppid"] != claim["anchor"]["pid"] or own["pgid"] != claim["timeout"]["pgid"]):
        raise ValueError("completion outside anchor")
    value = dict(nonce=claim["nonce"], exit_code=code, helper=own,
                 completed_ns=time.monotonic_ns(), process_snapshot=raw)
    publish(output, "owned-completion.json", value)
    checksum = fingerprint(output / "owned-completion.json")
    while True:
        if code == 0 and (output / "owned-ack.json").exists():
            ack = load(output / "owned-ack.json")
            if (ack["nonce"] != claim["nonce"] or ack["completion_sha256"] != checksum
                    or ack["ack_ns"] <= value["completed_ns"] or ack["state"] != "release"):
                raise ValueError("ack binding mismatch")
            publish(output, "owned-anchor-release.json", dict(exit_code=code, released_ns=time.monotonic_ns()))
            return 0
        time.sleep(0.01)


@bounded
def acknowledge(output):
    rows, raw = snapshot(output, "ack")
    claim = authenticate(output, rows)
    completion = load(output / "owned-completion.json")
    if completion["nonce"] != claim["nonce"] or completion["exit_code"] != 0:
        return 2
    helper = completion["helper"]
    if (helper["ppid"] != claim["anchor"]["pid"]
            or helper["pgid"] != claim["timeout"]["pgid"]
            or identity(rows[helper["pid"]]) != helper):
        raise ValueError("completion helper changed")
    allowed = {claim["timeout"]["pid"], claim["anchor"]["pid"], helper["pid"]}
    members = {pid for pid, row in rows.items() if row["pgid"] == claim["timeout"]["pgid"]}
    if members != allowed:
        publish(output, "owned-ack-rejected.json", dict(state="pending", members=sorted(members),
                expected=sorted(allowed), process_snapshot=raw))
        return 3
    publish(output, "owned-ack.json", dict(state="release", nonce=claim["nonce"],
            completion_sha256=fingerprint(output / "owned-completion.json"),
            ack_ns=time.monotonic_ns(), process_snapshot=raw))
    return 0


@bounded
def postflight(output):
    rows, raw = snapshot(output, "postflight")
    claim = authenticate(output, rows, require_group=False)
    members = [row for row in rows.values() if row["pgid"] == claim["timeout"]["pgid"]]
    publish(output, "owned-postflight-" + uuid.uuid4().hex + ".json",
            dict(state="pending" if members else "done", members=members, process_snapshot=raw,
                 observed_ns=time.monotonic_ns(), additional_kill_performed=False))
    return 1 if members else 0


def main(argv=None):
    parser = argparse.ArgumentParser()
    parser.add_argument("operation", choices=("bootstrap", "stop", "interrupt", "complete", "ack", "postflight"))
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--timeout-pid", type=int)
    parser.add_argument("--exit-code", type=int)
    args = parser.parse_args(argv)
    output = safe_output(args.output)
    if args.operation == "bootstrap":
        bootstrap(output, args.timeout_pid)
        return 0
    if args.operation in ("stop", "interrupt"):
        return stop(output, args.operation == "interrupt")
    if args.operation == "complete":
        return complete(output, args.exit_code)
    if args.operation == "ack":
        return acknowledge(output)
    return postflight(output)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError, HelperBudgetExceeded) as error:
        print("owned operation pending: " + str(error), file=sys.stderr)
        raise SystemExit(1)
