"""出力上限、実行環境とプロセス観測。"""

import json
import os
from pathlib import Path
import shutil
import subprocess

from .resolver_frame_builder_candidate import utc
from .resolver_frame_builder_parent import ROOT


def no_attempt(g):
    g.require(not os.path.lexists(g.OUT), 'fixed attempt already exists; do not reuse, clear, rename or retry')
    g.safe(g.OUT.parent, True)


class Store:
    def __init__(self, g, root, retained_equal=False):
        self.g, self.root, self.written = g, root, 0
        self.retained_equal = retained_equal
        g.safe(root, True)

    def put(self, relative, raw):
        path = self.root / relative
        self.g.require(not Path(relative).is_absolute() and '..' not in Path(relative).parts,
                       'output traversal')
        if self.retained_equal and relative.startswith('retained/') and os.path.lexists(path):
            self.g.require(self.g.read(path) == raw, 'retained candidate bytes changed')
            return self.g.descriptor(path)
        self.written += len(raw)
        self.g.require(self.written <= 6 * 1024 ** 3, 'own output growth exceeds 6GiB')
        capacity(self.g)
        path.parent.mkdir(parents=True, exist_ok=True, mode=0o700)
        return self.g.write(path, raw)

    def dump(self, relative, value):
        return self.put(relative, json.dumps(value, sort_keys=True, indent=2, allow_nan=False).encode() + b'\n')


def capacity(g):
    info = os.statvfs(ROOT)
    g.require(info.f_bavail * info.f_frsize >= 12 * 1024 ** 3, 'free space below 12GiB')


def tools(g):
    result = {name: g.descriptor(path) for name, path in
              dict(cargo=g.TOOLCHAIN / 'cargo', rustc=g.TOOLCHAIN / 'rustc', python=g.PYTHON).items()}
    runtime = {}
    for name in sorted(g.RUNTIME_TOOLS):
        path = shutil.which(name)
        g.require(path is not None, 'missing runtime tool: ' + name)
        runtime[name] = g.descriptor(Path(path).resolve())
    g.verify_runtime_tools(runtime)
    return result, runtime


def bounded_command(argv, timeout=0.5):
    result = subprocess.run(argv, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                            stderr=subprocess.PIPE, timeout=timeout, check=True,
                            env={'PATH': '/usr/bin:/bin', 'LC_ALL': 'C'})
    if len(result.stdout) > 16 * 1024 ** 2:
        raise ValueError('process observation byte cap')
    return result.stdout


def foreign_gate(g, bounded_command):
    # 他者へsignalを送らず、自分の準備だけを中断する。
    rows = bounded_command(['/bin/ps', '-axo', 'pid=,ucomm=,args=']).decode().splitlines()
    for row in rows:
        fields = row.split(None, 2)
        g.require(len(fields) >= 2, 'unknown process row; yield own')
        pid, command = fields[:2]
        if Path(command).name not in ('cargo', 'rustc', 'rustdoc'):
            continue
        g.require('katana-render-runtime' not in row and 'katana_render_runtime' not in row,
                  'KRR-positive; yield own')
        cwd = bounded_command([shutil.which('lsof'), '-a', '-p', pid, '-d', 'cwd', '-Fn']).decode()
        names = [line[1:] for line in cwd.splitlines() if line.startswith('n')]
        g.require(len(names) == 1 and names[0].startswith('/')
                  and 'katana-render-runtime' not in names[0], 'KRR-positive or unknown cwd; yield own')
    return dict(observed_at=utc(), policy='KRR-positive-or-unknown-yields-own', no_foreign_signal=True)
