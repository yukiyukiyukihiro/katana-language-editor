"""Resolver-only, local read-only selection; never independent SDK source proof."""

import hashlib
import os
from pathlib import Path
import re
import selectors
import stat
import subprocess
import time
from urllib.parse import parse_qsl, urlsplit
from typing import NamedTuple

COUNT = 100000
GROUPS = 4096
STORES = 16
OUTPUT = 16 * 1024 ** 2
ENV = dict(PATH='/usr/bin:/bin', LC_ALL='C', HOME='/nonexistent',
           GIT_OPTIONAL_LOCKS='0', GIT_CONFIG_NOSYSTEM='1',
           GIT_CONFIG_GLOBAL='/dev/null', GIT_CONFIG_SYSTEM='/dev/null',
           GIT_NO_REPLACE_OBJECTS='1', GIT_NO_LAZY_FETCH='1',
           GIT_TERMINAL_PROMPT='0', GIT_ALLOW_PROTOCOL='')


def git(args, cwd, guard, admin=None, input_data=None):
    command = ['/usr/bin/git', '--no-replace-objects', '-c', 'protocol.allow=never']
    if admin is not None:
        command += ['--git-dir=' + str(admin)]
    guard.require(input_data is None or len(input_data) <= OUTPUT, 'selected Git input cap')
    process = subprocess.Popen([*command, *args], cwd=cwd, env=ENV,
                               stdin=subprocess.DEVNULL if input_data is None else subprocess.PIPE,
                               stdout=subprocess.PIPE, stderr=subprocess.PIPE, close_fds=True,
                               start_new_session=False, bufsize=0)
    deadline = time.monotonic() + 1
    output, errors, sent = bytearray(), bytearray(), 0
    try:
        with selectors.DefaultSelector() as selector:
            for stream in (process.stdout, process.stderr):
                os.set_blocking(stream.fileno(), False)
                selector.register(stream, selectors.EVENT_READ)
            if process.stdin is not None:
                os.set_blocking(process.stdin.fileno(), False)
                if input_data:
                    selector.register(process.stdin, selectors.EVENT_WRITE)
                else:
                    process.stdin.close()
            while selector.get_map():
                remaining = deadline - time.monotonic()
                guard.require(remaining > 0, 'selected Git read deadline')
                for key, _events in selector.select(remaining):
                    stream = key.fileobj
                    if stream is process.stdin:
                        sent += os.write(stream.fileno(), input_data[sent:sent + 65536])
                        if sent == len(input_data):
                            selector.unregister(stream)
                            stream.close()
                        continue
                    block = os.read(stream.fileno(), min(65536, OUTPUT - len(output) - len(errors) + 1))
                    if not block:
                        selector.unregister(stream)
                        stream.close()
                        continue
                    guard.require(len(output) + len(errors) + len(block) <= OUTPUT,
                                  'selected Git streamed output cap')
                    (output if stream is process.stdout else errors).extend(block)
            remaining = deadline - time.monotonic()
            guard.require(remaining > 0, 'selected Git read deadline')
            guard.require(process.wait(timeout=remaining) == 0, 'selected Git read failed')
        return bytes(output)
    finally:
        # この関数が生成した子だけを回収し、外側watcherの停止権限を変更しない。
        if process.poll() is None:
            process.kill()
            process.wait(timeout=1)
        for stream in (process.stdin, process.stdout, process.stderr):
            if stream is not None:
                stream.close()


def children(path, guard):
    guard.safe(path, True)
    result = []
    with os.scandir(path) as entries:
        for entry in entries:
            result.append((entry.name, entry.is_dir(follow_symlinks=False), entry.is_symlink()))
            guard.require(len(result) <= GROUPS, 'Git shallow discovery count cap')
    return sorted(result)


def locked_sources(raw, guard):
    sources = sorted({key[2] for key in guard.package_map(raw) if key[2].startswith('git+')})
    guard.require(0 < len(sources) <= STORES, 'locked Git source count')
    result = []
    for source in sources:
        url = urlsplit(source[4:])
        query = parse_qsl(url.query, keep_blank_values=True, strict_parsing=True)
        guard.require(url.scheme == 'https' and url.hostname and not url.username
                      and not url.password and url.port is None and '%' not in source
                      and not re.search(r'\s', source)
                      and re.fullmatch('[0-9a-f]{40}', url.fragment)
                      and len(query) == 1 and query[0][0] == 'rev'
                      and re.fullmatch('[0-9a-f]{7,40}', query[0][1])
                      and url.fragment.startswith(query[0][1]), 'unsupported locked Git identity')
        name = url.path.rsplit('/', 1)[-1]
        if name.endswith('.git'):
            name = name[:-4]
        guard.require(re.fullmatch('[A-Za-z0-9_-]+', name) is not None, 'Git repository basename')
        result.append((source, url.fragment, name))
    return result
