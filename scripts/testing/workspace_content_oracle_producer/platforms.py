"""Import-portable parsers, but only the reviewed macOS POSIX controller runs."""

import os
import sys

if os.name == "posix":
    import fcntl
else:
    fcntl = None


class UnsupportedPlatformError(RuntimeError):
    """No reviewed controller ownership contract exists for this platform."""


def require_controller_platform():
    if sys.platform != "darwin" or os.name != "posix" or fcntl is None:
        raise UnsupportedPlatformError(
            "private POSIX controller currently supports only the reviewed macOS backend; "
            "Linux and Windows process ownership are unsupported")
