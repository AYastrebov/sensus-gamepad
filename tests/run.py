#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""The app in the kit's simulator (which has no USB: see emulator.py) and its page in the PC's Qt 6.  run.py package/ output/ [part...]"""
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(os.environ['KIT']) / 'sim'))
from ihu_app import App  # noqa: E402

app = App(sys.argv[1], sys.argv[2], sys.argv[3:])
BITS = dict(menu=0x4, view=0x8, a=0x10, b=0x20, x=0x40, y=0x80, dup=0x100, ddown=0x200, dleft=0x400, dright=0x800, lb=0x1000, rb=0x2000, left=0x4000, right=0x8000, xbox=0x10000)


def stopped():
    """three tries that did not end well: the next start leaves the unit alone (the simulator has no registry, so a try would show)"""
    def three(root):
        (app.data('stopped') / 'pad-tries').write_bytes(b'\x03')
        there = app.data('stopped').parent / 'app'              # the simulator runs the package from elsewhere
        there.mkdir(exist_ok=True)
        (there / 'gamepad.dll').write_bytes(b'')
    bad = app.unit('stopped', '--state 0.3,3 --exit-after 2', three)[1]
    log = (app.out / 'stopped/log.txt').read_text()
    return bad + [f'no {t!r}' for t in ('[pad] set up: 3, error 0', '[pad] status 4') if t not in log] + ['the count changed'] * ((app.data('stopped') / 'pad-tries').read_bytes() != b'\x03')


def missing():
    """without the driver the app says so and goes on"""
    return app.scene('missing', '--state 0.3,3 --exit-after 2', ['[pad] set up:', '[pad] status', 'first frame'])


def package():
    """the driver is in it, is a DLL, and the manifest does not name it: the unit starts nothing but the page's program"""
    have = {f.name for f in app.pkg.iterdir()}
    b = (app.pkg / 'gamepad.dll').read_bytes()
    at = int.from_bytes(b[60:64], 'little')
    bad = ['gamepad.dll is no DLL'] * (not b[at + 23] & 0x20)
    bad += ['the manifest names gamepad.dll'] * ('gamepad.dll' in (app.pkg / 'ManifestFile.ini').read_bytes().decode('utf-16').lower())
    return bad + [f'{f} is not in the package' for f in ('gamepad.dll', 'gamepad.exe', 'ManifestFile.ini') if f not in have]


def page():
    p = app.page()
    if p.bad: return p.result()
    p.hear('again')
    p.shot('no-pad')
    p.expect('no pad', (p.find('says').property('text'), p.find('again').property('visible')), ('Plug an Xbox pad into the USB socket.', True))
    p.tap('again')
    p.expect('told to the program', p.told, [('again',)])
    p.set('error', 5); p.set('status', 3)
    p.expect('refused', '(error 5)' in p.find('says').property('text'), True)
    p.set('status', 2); p.shot('missing')
    p.set('status', 4); p.expect('stopped', 'switched off' in p.find('says').property('text'), True)
    p.set('status', 1)
    p.expect('no button to try again', p.find('again').property('visible'), False)
    for name, bit in BITS.items():
        p.set('buttons', bit)
        p.expect(f'only {name} is lit', [n for n in BITS if p.find(n).property('held')], [name])
    p.set('buttons', 0x10810); p.set('lx', 32767); p.set('ly', 32767); p.set('rt', 1023); p.set('lt', 300)
    im = p.shot('tile')
    p.outside(im, (4, 600), (300, 315), (300, 900))
    knob = p.find('left').childItems()[0]
    p.expect('the knob is up and right', (round(knob.x()), round(knob.y())), (58, 2))
    p.place(10, 56, 748, 856, 1)
    p.shot('full')
    return p.result()


results = app.together({'missing': missing, 'stopped': stopped, 'package': package})
results.update(app.usual())
# The kit allows one program in a package. The driver is the one exception, and `package` looks at it; anything else still counts.
if 'loop' in results: results['loop'] = [b for b in results['loop'] if b != 'a second program in the package: gamepad.dll']
if not app.only or 'page' in app.only: results['page'] = page()
app.report(results)
