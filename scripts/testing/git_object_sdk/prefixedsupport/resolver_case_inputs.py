"""各リゾルバー検査のクラスで原本を展開し、クラス終了時に閉じる。"""

import json
from pathlib import Path
import tempfile

from . import resolver_normal_fixtures as fixtures


def prepare(cls, path):
    cls.fixture = fixture = fixtures.ResolverFixture(path)
    cls.addClassCleanup(fixture.close)
    return (fixture.guard, fixture.measure, fixture.files, fixture.adapter, fixture.io,
            fixture.post, fixture.sdk, fixture.run)


def scratch(self, base):
    directory = base / "tests/scratch"
    directory.mkdir(parents=True, exist_ok=True)
    return Path(tempfile.mkdtemp(prefix=self._testMethodName + "-", dir=directory))


def create_file(self, name, raw=b'unit fixture'):
    path = self.path / name
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(raw)
    return path


def module(name, path):
    raise AssertionError('module loading belongs to class setup')



def prohibited(*_args, **_kwargs):
    raise AssertionError('HOST unit suite forbids real subprocess/native/network')


def lock(packages):
    lines = ['version = 4']
    for package in packages:
        lines.append('[[package]]')
        for key, value in package.items():
            lines.append(key + ' = ' + json.dumps(value))
    return ('\n'.join(lines) + '\n').encode()


class ClockAlarm:
    SIGALRM = 14
    ITIMER_REAL = 0

    def __init__(self):
        self.now = 0.0
        self.deadline = None
        self.events = []
        self.handler = None

    def signal(self, number, handler):
        self.events.append(('handler', number))
        self.handler = handler

    def setitimer(self, number, seconds):
        self.events.append(('timer', number, seconds))
        if self.deadline is not None:
            raise AssertionError('budget reset/reopened/extended')
        self.deadline = self.now + seconds

    def advance(self, phase, seconds):
        if self.deadline is None:
            raise AssertionError('unbudgeted authentication/import/body')
        self.events.append((phase, self.now))
        self.now += seconds
        if self.now >= self.deadline:
            self.handler(self.SIGALRM, None)
