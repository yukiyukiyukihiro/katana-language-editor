

def safe_output(output):
    output = Path(os.path.abspath(output))
    for path in (output, *output.parents):
        if path.is_symlink():
            raise ValueError("symlink ownership output forbidden")
    if not output.is_dir() or output.stat().st_uid != os.getuid():
        raise ValueError("ownership output missing or foreign")
    return output


def load(path):
    value = json.loads(record_bytes(path), object_pairs_hook=unique_object, parse_constant=reject_constant)
    if not isinstance(value, dict):
        raise ValueError("ownership record must be object")
    if path.name == "owned-bootstrap.json":
        if (value.get("schema") != "owned-bootstrap-v2"
                or not isinstance(value.get("nonce"), str) or len(value["nonce"]) != 32
                or not positive(value.get("observed_ns"))
                or not all(valid_identity(value.get(k)) for k in ("watcher", "timeout", "anchor"))):
            raise ValueError("invalid bootstrap types")
    elif path.name == "owned-completion.json":
        if (not isinstance(value.get("nonce"), str) or type(value.get("exit_code")) is not int
                or not positive(value.get("completed_ns")) or not valid_identity(value.get("helper"))):
            raise ValueError("invalid completion types")
    elif path.name == "owned-ack.json":
        if (value.get("state") != "release" or not isinstance(value.get("nonce"), str)
                or not isinstance(value.get("completion_sha256"), str)
                or not positive(value.get("ack_ns"))):
            raise ValueError("invalid ack types")
    return value


def publish(output, name, value):
    output = safe_output(output)
    temporary = output / (".owned-" + uuid.uuid4().hex + ".json")
    with temporary.open("x") as stream:
        json.dump(value, stream, sort_keys=True)
        stream.flush()
        os.fsync(stream.fileno())
    # 完全に書けた記録だけを公開し、既存のnonce/ackを上書きしない。
    os.link(temporary, output / name)


def fingerprint(path):
    return hashlib.sha256(record_bytes(path)).hexdigest()


def snapshot(output, label):
    observed = subprocess.run(PS, capture_output=True, check=True, timeout=0.5,
                              env={"PATH": "/usr/bin:/bin", "LC_ALL": "C", "TZ": "UTC"})
    raw = output / ("owned-ps-" + label + "-" + uuid.uuid4().hex + ".raw")
    raw.write_bytes(observed.stdout)
    rows = {}
    for line in observed.stdout.decode().splitlines():
        fields = line.split(None, 10)
        if len(fields) != 11:
            raise ValueError("incomplete ps row")
        pid, ppid, pgid, uid = map(int, fields[:4])
        if pid in rows:
            raise ValueError("duplicate ps PID")
        rows[pid] = dict(pid=pid, ppid=ppid, pgid=pgid, uid=uid,
                         state=fields[4], start=" ".join(fields[5:10]), name=fields[10].strip())
    return rows, str(raw)


def identity(row):
    info = kernel_identity(row["pid"])
    if (info.ppid, info.pgid, info.uid) != (row["ppid"], row["pgid"], row["uid"]):
        raise ValueError("ps/kernel topology changed")
    if row["state"].startswith("Z"):
        raise ValueError("dead identity")
    return {**{key: row[key] for key in KEYS if key != "kernel_start"},
            "kernel_start": [info.sec, info.usec]}


def authenticate(output, rows, require_group=True):
    claim = load(output / "owned-bootstrap.json")
    if claim["watcher"]["pid"] != os.getppid():
        raise ValueError("only original watcher child helper is authorized")
    for role in ("watcher", "timeout", "anchor") if require_group else ("watcher",):
        expected = claim[role]
        if identity(rows[expected["pid"]]) != expected:
            raise ValueError(role + " identity changed")
    w, t, a = (claim[key] for key in ("watcher", "timeout", "anchor"))
    if (t["ppid"] != w["pid"] or a["ppid"] != t["pid"]
            or t["pid"] != t["pgid"] or a["pgid"] != t["pgid"]
            or w["pgid"] == t["pgid"] or t["name"] != "gtimeout"
            or a["name"] != "bash"):
        raise ValueError("invalid fixed ownership chain")
    return claim
