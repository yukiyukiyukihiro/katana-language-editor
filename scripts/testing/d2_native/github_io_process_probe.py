"""Real subprocess instrumentation for bounded GitHub API tests."""

import subprocess


class RecordingPopen(subprocess.Popen):
    instances = []

    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.__class__.instances.append(self)


class RaisingStream:
    closed = False

    def __init__(self, original):
        self._original = original

    def read(self, _size):
        raise KeyboardInterrupt

    def close(self):
        self._original.close()
        self.closed = True


class RaisingPopen(RecordingPopen):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.stdout = RaisingStream(self.stdout)
