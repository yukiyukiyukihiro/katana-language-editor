"""Dedicated finite child: fixed bytes only; never Rust or network."""
import os
from pathlib import Path
import sys

out = Path(sys.argv[1])
base = Path(__file__).resolve().parent
if not out.resolve().is_relative_to(base):
    raise ValueError('outside candidate')
with (out / 'identity.txt').open('x') as stream:
    stream.write(f'{os.getpid()} {os.getppid()} {os.getpgrp()} {os.getuid()}\n')
sys.stdout.buffer.write(b'tiny\x00stdout\xff\n')
sys.stderr.buffer.write(b'tiny stderr\n')
