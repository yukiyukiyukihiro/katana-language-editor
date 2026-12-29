class HelperBudgetExceeded(RuntimeError):
    pass


def bounded(function):
    @wraps(function)
    def invoke(*args, **kwargs):
        def expired(*_):
            raise HelperBudgetExceeded("owned helper finite budget exhausted; pending, no additional signal authority")
        previous = signal.signal(signal.SIGALRM, expired)
        started = time.monotonic()
        # completionは元group内でackを待つ。watcherの1秒周期より短い予算で正常ackを失わせない。
        seconds = COMPLETION_SECONDS if function.__name__ == "complete" else HELPER_SECONDS
        old = signal.setitimer(signal.ITIMER_REAL, seconds)
        if old[0]:
            signal.setitimer(signal.ITIMER_REAL, min(old[0], seconds))
        try:
            return function(*args, **kwargs)
        finally:
            signal.setitimer(signal.ITIMER_REAL, 0)
            signal.signal(signal.SIGALRM, previous)
            if old[0]:
                signal.setitimer(signal.ITIMER_REAL, max(0.000001, old[0] - (time.monotonic() - started)), old[1])
    return invoke


def record_bytes(path):
    fd = os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK)
    try:
        info = os.fstat(fd)
        if not stat.S_ISREG(info.st_mode) or info.st_uid != os.getuid() or info.st_size > RECORD_CAP:
            raise ValueError("nonregular/foreign/oversized ownership record")
        chunks, size = [], 0
        while True:
            raw = os.read(fd, min(8192, RECORD_CAP + 1 - size))
            if not raw:
                return b"".join(chunks)
            chunks.append(raw)
            size += len(raw)
            if size > RECORD_CAP:
                raise ValueError("ownership record byte cap exceeded")
    finally:
        os.close(fd)


def unique_object(pairs):
    value = {}
    for key, item in pairs:
        if key in value:
            raise ValueError("duplicate ownership key")
        value[key] = item
    return value


def positive(value):
    return type(value) is int and value > 0


def valid_identity(value):
    return (isinstance(value, dict) and set(value) == set(KEYS)
            and all(positive(value[k]) for k in ("pid", "ppid", "pgid"))
            and type(value["uid"]) is int and value["uid"] == os.getuid()
            and isinstance(value["start"], str) and bool(value["start"])
            and isinstance(value["name"], str) and bool(value["name"])
            and isinstance(value["kernel_start"], list) and len(value["kernel_start"]) == 2
            and all(type(x) is int and x >= 0 for x in value["kernel_start"]))


def reject_constant(value):
    raise ValueError("nonfinite ownership JSON: " + value)


class BSDInfo(ctypes.Structure):
    # ローカルSDK sys/proc_info.h の proc_bsdinfo と同じ配置を使う。
    _fields_ = [(name, ctypes.c_uint32) for name in (
        "flags", "status", "xstatus", "pid", "ppid", "uid", "gid", "ruid",
        "rgid", "svuid", "svgid", "reserved")]
    _fields_ += [("comm", ctypes.c_char * 16), ("name", ctypes.c_char * 32)]
    _fields_ += [(name, ctypes.c_uint32) for name in (
        "nfiles", "pgid", "jobc", "tdev", "tpgid")]
    _fields_ += [("nice", ctypes.c_int32), ("sec", ctypes.c_uint64),
                 ("usec", ctypes.c_uint64)]


def kernel_identity(pid):
    if sys.platform != "darwin":
        raise ValueError("candidate requires macOS high-resolution process identity")
    lib = ctypes.CDLL("/usr/lib/libproc.dylib", use_errno=True)
    fn = lib.proc_pidinfo
    fn.argtypes = [ctypes.c_int, ctypes.c_int, ctypes.c_uint64,
                   ctypes.c_void_p, ctypes.c_int]
    fn.restype = ctypes.c_int
    info = BSDInfo()
    size = ctypes.sizeof(info)
    if size != 136 or fn(pid, 3, 0, ctypes.byref(info), size) != size:
        raise ValueError("kernel start identity unavailable")
    if info.pid != pid or info.uid != os.getuid() or not info.sec:
        raise ValueError("kernel process ownership unknown")
    return info
