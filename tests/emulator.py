#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""The driver and the app in the unit's own system (the emulator `ihu`), with the emulator's pad. About a minute and a half.  emulator.py EMU [OUT]

EMU is the folder of the emulator `ihu`, which is not public yet.

A unit of its own, in OUT (default build/emulator), stopped at the end."""
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parents[1]
EMU = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else sys.exit('make emulator EMU=the folder of the emulator')
OUT = Path(sys.argv[2] if len(sys.argv) > 2 else HERE / 'build/emulator').resolve()
OUT.parent.mkdir(parents=True, exist_ok=True)
TRY = OUT.with_name(OUT.name + '-try.txt')
LOG = OUT / 'ser0.txt'
BITS = dict(menu=0x4, view=0x8, a=0x10, b=0x20, x=0x40, y=0x80, up=0x100, down=0x200, left=0x400, right=0x800, lb=0x1000, rb=0x2000, ls=0x4000, rs=0x8000)
failed = 0


def ihu(*a, ok=True):
    p = subprocess.run(['./ihu', *map(str, a), '-o', str(OUT)], cwd=EMU, capture_output=True, text=True)
    if ok and p.returncode: print('  ihu', *a, ':', (p.stdout + p.stderr).strip())
    return p


def log(at=0): return LOG.read_bytes()[at:].decode('latin1') if LOG.exists() else ''


def wait(pattern, at=0, seconds=10):
    end = time.time() + seconds
    while time.time() < end:
        if m := re.search(pattern, log(at)): return m
        time.sleep(0.2)


def say(name, good, more=''):
    global failed
    failed += not good
    print('PASS' if good else 'FAIL', name, more, flush=True)


ihu('stop', ok=False)
PKG = OUT.with_name(OUT.name + '-pkg')                       # a copy: `make` makes build/pkg anew
shutil.rmtree(PKG, ignore_errors=True)
shutil.copytree(HERE / 'build/pkg', PKG)
LOG.unlink(missing_ok=True)
unit = subprocess.Popen(['./ihu', 'try', str(PKG), '300', '-o', str(OUT)], cwd=EMU, stdout=TRY.open('w'), stderr=subprocess.STDOUT)
try:
    up = bool(wait(r'\[pad\] set up: 0, error 0', seconds=100))
    say('set up', up, '' if up else TRY.read_text()[-400:])
    if not up: sys.exit(1)
    wait('first frame', seconds=20)
    ihu('pad', 'in', 'script')
    say('plugged in', bool(wait(r'\[pad\] status 1')) and '045e:02ea is plugged in' in log())
    for name, bit in BITS.items():
        at = len(log())
        ihu('pad', 'press', name, 200)
        good = bool(wait(rf'\[pad\] buttons {bit:x}\s', at, 3)) and bool(wait(r'\[pad\] buttons 0\s', at, 3))
        if not good: say(f'button {name}', False)
    say('buttons', not failed, f'{len(BITS)} of them')
    ihu('pad', 'hold', 'a', 'rb', 'lx=32767', 'ly=-32768', 'rx=-32768', 'ry=32767', 'lt=1023', 'rt=512')
    time.sleep(1)
    ihu('shot', OUT / 'held.ppm')
    at = len(log())
    ihu('pad', 'out')
    say('pulled out while held', bool(wait(r'\[pad\] buttons 0\s', at)) and bool(wait(r'\[pad\] status 0', at)) and bool(wait(r'\[gamepad\] the thread ends', at)))
    for i in range(3):
        at = len(log())
        ihu('pad', 'in', 'script')
        good = bool(wait(r'\[pad\] status 1', at))
        ihu('pad', 'press', 'b')
        good = good and bool(wait(r'\[pad\] buttons 20\s', at))
        ihu('pad', 'out')
        good = good and bool(wait(r'\[pad\] status 0', at))
        if not good: break
    say('in and out again', good, 'three times')
    bad = re.findall(r"Exception '[^\n]*|did not go[^\n]*|no read[^\n]*|cannot be opened[^\n]*", log())
    say('no fault', not bad, ' '.join(bad)[:300])
finally:
    ihu('stop', ok=False)
    unit.wait(30)
sys.exit(bool(failed))
