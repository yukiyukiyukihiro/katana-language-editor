"""Keep emitted shell source bounded without changing its shell or ownership."""

import shlex

RUN_PARTS = ("run-setup.sh", "run-prestart.sh", "run-execute.sh", "run-postflight.sh")
ANCHORS = ("\nstage_pid=''\n", "\ngate_result=0\n",
           '\ndate -u \'+%Y-%m-%dT%H:%M:%SZ\' > "$out/finished-at.txt"\n')


def split_run(text, frame):
    rest, pieces = text, []
    for anchor in ANCHORS:
        if rest.count(anchor) != 1:
            raise ValueError("controller segment boundary count differs")
        index = rest.index(anchor)
        pieces.append(rest[:index])
        rest = rest[index:]
    pieces.append(rest)
    if "".join(pieces) != text or any(len(part.splitlines()) > 200 for part in pieces):
        raise ValueError("controller segment is oversized or not lossless")
    files = dict(zip(RUN_PARTS, pieces, strict=True))
    files["run.sh"] = '#!/usr/bin/env bash\nset -uo pipefail\nout=' + shlex.quote(str(frame)) + '\n' + "".join(
        'source "$out/' + name + '"\n' for name in RUN_PARTS)
    return files
