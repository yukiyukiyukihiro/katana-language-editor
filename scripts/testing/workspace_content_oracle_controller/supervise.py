"""Wait the actual fixed controller before considering any final promotion."""

from workspace_content_oracle_producer.common import ROOT, fixed_frame
from workspace_content_oracle_producer.platforms import require_controller_platform

from .finalize import finalize
from .generate import verify_generation
from .direct import wait_owned_root


def supervise(frame):
    require_controller_platform()
    _, frame = fixed_frame(ROOT, frame)
    verify_generation(frame)
    code, interrupted, recovery = wait_owned_root(["bash", "-x", str(frame / "run.sh")], ROOT, frame)
    if code != 0:
        return code if code > 0 else 128 - code
    if interrupted or not recovery["cleanup_complete"]:
        return 4
    finalize(frame, code)
    return 0
