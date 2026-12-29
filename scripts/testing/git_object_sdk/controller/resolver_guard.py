#!/usr/bin/env python3
"""Fixed, provisional dependency collection; never SDK acceptance."""

import argparse
import ast
import datetime
import hashlib
import importlib.util
import importlib.abc
import importlib.machinery
import json
import os
from pathlib import Path
import re
import signal as alarm
import stat
import subprocess
import sys
import time
import tomllib
import uuid
import types

ROOT = Path('/Users/hiroyuki_furuno/works/private/katana-language-editor')
OUT = ROOT / 'tmp/acceptance/dependency-owned-resolver-attempt-01'
FRAME = OUT / 'frame'
ENGINE = ROOT / 'scripts/testing/git_object_sdk'
HOME = Path('/Users/hiroyuki_furuno')
REGISTRY = HOME / '.cargo/registry'
TARGET = ROOT / 'tmp/acceptance/kle-owned-runtime-build-20261022'
TRIPLE = 'aarch64-apple-darwin'
PYTHON = HOME / '.pyenv/versions/3.14.3/bin/python3.14'
TOOLCHAIN = HOME / '.rustup/toolchains/1.99.1-aarch64-apple-darwin/bin'
OLD_LOCK = '236f4859f96c8c8bb3aa5464af5df3dfd2cf96e9b01b0fe6405e349a76069133'
SOURCE_BEFORE = ROOT / 'tmp/acceptance/gix-087-migration-evaluation-20261024/source-before.json'
MANIFESTS = {
    'Cargo.toml': '164565d0684a04035cda0b58416883688ae72d76dac606eb25a410c621755e76',
    'tools/katana-parity-check/Cargo.toml': '1aea539a15bd15a4bcac542597963896fd1ec6b121dffa8ef1ab6176d22af418',
}
ROLES = ('cargo-version', 'rustc-version', 'update', 'fetch', 'metadata-full', 'metadata-target')
OLD_CONTROLLERS = ('prepare.sh', 'launch.sh', 'run.sh', 'stages.sh', 'phase.sh',
                   'measure.py', 'source_freeze.py', 'frame_guard.py', 'owned_control.py', 'anchor.sh')
NEW_CONTROLLERS = ('resolver_prepare.sh', 'resolver_launch.sh', 'resolver_run.sh',
                   'resolver_stages.sh', 'resolver_guard.py')
CONTROLLERS = OLD_CONTROLLERS + NEW_CONTROLLERS
REGISTRY_SOURCE = 'registry+https://github.com/rust-lang/crates.io-index'
KNOWN = {
    'katana-ui-core': ('0.4.3', '0.4.4', '00ebcd8a23074da123faa874027fd14c8c42ea21a844351ea7fd5fa44e2d3e6f'),
    'gix-odb': ('0.86.0', '0.87.0', '941b5b99fed282a5b05b54ea486c36c76b558afe151e6804c3acdd5c8f3c3459'),
    'gix-pack': ('0.76.0', '0.77.0', 'e2ef461798b1e6cb652192c69dfc9658dfc1bab457ef812dd1ab85d75104cbef'),
    'gix-zlib': ('0.3.0', '0.4.0', '7c5b29808570149d86f417184605111ede9dda5aa06015e9ea6da07f0c3ca41e'),
}
LIMITS = dict(free_floor_kib=12582912, growth_cap_kib=6291456, timeout_seconds=600,
              kill_grace_seconds=10, sample_seconds=1, foreign_seconds=0.5, nice_min=19,
              jobs=1, rust_test_threads=1, rayon_threads=1)
RUNTIME_TOOLS = {'bash', 'gtimeout', 'git', 'ps', 'lsof', 'du', 'df', 'shasum', 'sort',
                 'readlink', 'awk', 'tee', 'sleep', 'mkdir', 'cmp', 'date'}
CAP = 128 * 1024 ** 2
JSON_CAP = 16 * 1024 ** 2


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def keys(value, expected):
    require(isinstance(value, dict) and set(value) == set(expected), 'unknown/missing object fields')


def safe(path, directory=False):
    path = Path(path)
    require(path.is_absolute() and str(path) == str(path.resolve()) and '..' not in path.parts,
            'noncanonical/symlink path')
    require(not any(p.is_symlink() for p in (path, *path.parents)), 'symlink ancestor')
    info = path.stat()
    require(stat.S_ISDIR(info.st_mode) if directory else stat.S_ISREG(info.st_mode), 'nonregular input')
    return path


def read(path, cap=CAP):
    return retained_file(path, cap)[0]


def retained_file(path, cap=CAP):
    path = safe(path)
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), 'rb') as stream:
        before = os.fstat(stream.fileno())
        require(stat.S_ISREG(before.st_mode) and before.st_size <= cap, 'input type/byte cap')
        require(file_identity(before) == file_identity(path.lstat()), 'path/FD differs before read')
        raw = stream.read(cap + 1)
        after = os.fstat(stream.fileno())
        require(len(raw) <= cap and len(raw) == before.st_size
                and file_identity(before) == file_identity(after)
                == file_identity(path.lstat()), 'growing/replaced FD/path input')
    return raw, dict(dev=after.st_dev, ino=after.st_ino, mode=after.st_mode,
                     uid=after.st_uid, size=after.st_size,
                     mtime_ns=after.st_mtime_ns, ctime_ns=after.st_ctime_ns)


def file_identity(info):
    # 読取り自体で変わるatimeは、内容・所有identityの変化と区別する。
    return (info.st_dev, info.st_ino, info.st_mode, info.st_uid, info.st_size, info.st_mtime_ns, info.st_ctime_ns)


def sha(raw):
    return hashlib.sha256(raw).hexdigest()


# 単体配置された controller も同じ原本を使用する。外部 import や pyc に依存しない。
SECTIONS = (
    ('records.py', '44cda81da60d07158ff222a56f72d923be8791da6bfc825290205b6458ab1d2c'),
    ('sources.py', 'b2c33c412031a5b72bc97a2a6eef6d712c91c44dae384858abcf9e875d486fd2'),
    ('registry.py', '78baf4690f3e4ce67309596d180c70a61dabd27c4127883962388b31cdf65b58'),
    ('scope.py', '9f0b4fa9f4d862558027f419a1d3cd2625a41f8945ffe7873d0f2d2dee16b992'),
    ('inventory.py', 'ca3d4d6efe42f2fc68c312f17350860a9552eb723373063db58c69fc54799ed3'),
    ('review.py', '83ad3256162721f81be6dd3a8c49a2d92eafb75abfae22c03d42049d19addf52'),
    ('preparation.py', '56a3058cd9d948a7c1f7d784ae1aeb742db815a39eb24b32dec027a81d3b4f83'),
    ('imports.py', '1d689437187c740871f11c5e44791933053828ae7a662c0de59d7be65f879797'),
    ('capture.py', '467c847703d8561dc640603587e50e9dae084e91bf1f9028cd53ede29dbf243c'),
    ('postflight.py', 'f7d97d1b97aff76f49dfa24aa89309684e1beb048af76e1b1b53e75bfb1e5a92'),
    ('commands.py', 'cc6c995122a0fd57326dc2ecd1bc49b65c3d09522e4a88a201ae2e0d463166b7'),
)


def _load_sections():
    directory = Path(__file__).absolute().parents[1]
    if directory.name != 'git_object_sdk':
        directory = ENGINE
    root = safe(directory / 'resolver_sections', True)
    require({item.name for item in root.iterdir()} == {name for name, _ in SECTIONS},
            'resolver section inventory changed')
    retained = []
    for name, digest in SECTIONS:
        path = root / name
        raw = read(path, 128 * 1024)
        require(sha(raw) == digest, 'resolver section changed: ' + name)
        retained.append((path, raw))
    # すべての原本を認証してから同一バッファで定義。定義間で単一の実行状態を共有する。
    for path, raw in retained:
        exec(compile(raw, str(path), 'exec', dont_inherit=True), globals())


_load_sections()


if __name__ == '__main__':
    try:
        try:
            main()
        except TimeoutError:
            raise
        except (ValueError, OSError, KeyError, TypeError, subprocess.SubprocessError) as error:
            print('resolver failed: ' + str(error), file=sys.stderr)
            raise SystemExit(1)
    except TimeoutError:
        # 単発alarm消費後は、失敗出力や終了時flushでもwatcherを待たせない。
        os._exit(1)
