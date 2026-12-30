#!/usr/bin/env python3
"""armdll.py OUT.dll EXPORT[,EXPORT...] LIBRARY.a: a kernel DLL for the unit in ARM code, from a Rust static library (ELF).
Every module of the unit is ARM throughout, and a Thumb one crashes its kernel; compilers' Windows targets can only make Thumb. So: link the
ELF at a base and write the PE by hand. Imports are whatever the library leaves open (the SDK's names, ihu_x_NAME), all from coredll.dll.
Refuses: a way to a panic, Thumb, floating point, a divide instruction. No 64-bit arguments in imports: the two ABIs differ there."""
import re, struct, subprocess, sys
from pathlib import Path
BASE = 0x10000000
out, exports, src = sys.argv[1:]
exports = sorted(exports.split(','))
w = Path(out).with_suffix('.d'); w.mkdir(parents=True, exist_ok=True)
run = lambda *a: subprocess.run([str(x) for x in a], check=True, capture_output=True, text=True).stdout
keep = [x for e in exports for x in ('-u', e)]
run('ld.lld', '-r', '--gc-sections', *keep, src, '-o', w/'a.o')
need = [l.split()[-1] for l in run('llvm-nm', '-u', w/'a.o').splitlines()]
bad = [n for n in need if not n.startswith('ihu_x_')]
if 'no_panic' in bad: sys.exit('a panic can be reached: in the kernel it would stop the USB for good. Look for an index, a slice, an unwrap or a sum that may overflow')
if bad: sys.exit(f'not from coredll: {bad}')
rva = lambda s: f'.word {s} - {BASE:#x}'
s = ['.syntax unified', '.arm', '.text', '.globl dll_entry', 'dll_entry: mov r0, #1', ' bx lr']
for n in need: s += [f'.globl {n}', f'{n}: ldr r12, 1f', ' ldr pc, [r12]', f'1: .word iat_{n}']
s += ['.section .rva,"aw"', '.p2align 2', '.globl imports, exports', 'imports:', rva('names'), '.word 0,0', rva('dll'), rva('iat'), '.word 0,0,0,0,0', 'names:']
s += [rva('h_' + n) for n in need] + ['.word 0', 'iat:'] + [f'iat_{n}: {rva("h_" + n)}' for n in need] + ['.word 0']
s += ['exports: .word 0,0,0', rva('self'), f'.word 1,{len(exports)},{len(exports)}', rva('ef'), rva('en'), rva('eo'), 'ef:'] + [rva(e) for e in exports]
s += ['en:'] + [rva('x_' + e) for e in exports] + ['eo: .short ' + ','.join(str(i) for i in range(len(exports)))]
s += [f'.p2align 1\nh_{n}: .short 0\n.asciz "{n[6:]}"' for n in need] + [f'x_{e}: .asciz "{e}"' for e in exports] + [f'self: .asciz "{Path(out).name}"', 'dll: .asciz "COREDLL.dll"', 'rva_end:', '.globl rva_end']
(w/'b.s').write_text('\n'.join(s) + '\n')
run('clang', '--target=armv7-none-eabi', '-c', w/'b.s', '-o', w/'b.o')
(w/'l.ld').write_text(f'''SECTIONS {{ . = {BASE + 0x1000:#x}; .text : {{ *(.text*) }} . = ALIGN(0x1000);
 .data : {{ *(.rva) *(.rodata*) *(.data*) *(.bss*) *(COMMON) . = ALIGN(4); BYTE(0) . = ALIGN(4); }} /DISCARD/ : {{ *(.ARM.*) *(.comment) }} }}''')
run('ld.lld', '--emit-relocs', '-T', w/'l.ld', '-e', 'dll_entry', w/'b.o', w/'a.o', '-o', w/'a.elf')
if ' $t' in run('llvm-nm', '-a', w/'a.elf').replace('\t', ' '): sys.exit('Thumb code: the unit\'s kernel crashes with it')
for line in run('llvm-objdump', '-d', '--no-show-raw-insn', '--mcpu=cortex-a15', w/'a.elf').splitlines():
    op = (line.split(':', 1)[-1].split() or [''])[0]
    if re.match(r'(v[a-z]+\.|vldr|vstr|vldm|vstm|vpush|vpop|vmov|vmrs|[su]div)', op): sys.exit(f'not for a driver on a Cortex-A9: {line.strip()}')
e = (w/'a.elf').read_bytes()
shoff, = struct.unpack_from('<I', e, 32); shn, shstr = struct.unpack_from('<HH', e, 48)
sh = [struct.unpack_from('<10I', e, shoff + 40 * i) for i in range(shn)]
name = lambda x: e[sh[shstr][4] + x[0]:].split(b'\0', 1)[0].decode()
sec = {name(x): x for x in sh}
sym = {l.split()[-1]: int(l.split()[0], 16) for l in run('llvm-nm', w/'a.elf').splitlines() if len(l.split()) == 3}
part = {n: (sec[n][3] - BASE, e[sec[n][4]:sec[n][4] + sec[n][5]]) for n in ('.text', '.data')}
fix = []
for x in sh:
    if x[1] != 9: continue                      # SHT_REL
    for k in range(x[5] // 8):
        at, info = struct.unpack_from('<II', e, x[4] + 8 * k)
        if info & 255 != 2: continue            # R_ARM_ABS32; calls and the like are relative
        if sym['imports'] <= at < sym['rva_end']: continue
        fix.append(at - BASE)
if len(run('llvm-readelf', '-r', w/'a.elf').split('R_ARM_MOV')) > 1: sys.exit('a MOVW/MOVT came in')
rel = b''
for page in sorted({a & ~0xFFF for a in fix}):
    r = [0x3000 | a & 0xFFF for a in sorted(fix) if a & ~0xFFF == page]
    if len(r) & 1: r.append(0)
    rel += struct.pack('<II', page, 8 + 2 * len(r)) + struct.pack(f'<{len(r)}H', *r)
up = lambda n: (n + 0xFFF) & ~0xFFF
rel_at = part['.data'][0] + up(len(part['.data'][1]))
secs = [(b'.text', *part['.text'], 0x60000020), (b'.data', *part['.data'], 0xC0000040), (b'.reloc', rel_at, rel, 0x42000040)]
h = bytearray(0x1000); h[0:2] = b'MZ'; struct.pack_into('<I', h, 0x3c, 0x80)
struct.pack_into('<4sHHIIIHH', h, 0x80, b'PE\0\0', 0x1c2, 3, 0, 0, 0, 224, 0x2102)
o = 0x98
struct.pack_into('<HBBIIIIII', h, o, 0x10b, 9, 0, up(len(part['.text'][1])), up(len(part['.data'][1])), 0, sym['dll_entry'] - BASE, 0x1000, part['.data'][0])
struct.pack_into('<IIIHHHHHHIIIIHHIIIIII', h, o + 28, BASE, 0x1000, 0x1000, 7, 0, 0, 0, 7, 0, 0, rel_at + up(len(rel)), 0x1000, 0, 9, 0, 0x10000, 0x1000, 0x100000, 0x1000, 0, 16)
struct.pack_into('<IIII', h, o + 96, sym['exports'] - BASE, 40, sym['imports'] - BASE, 40)
struct.pack_into('<II', h, o + 96 + 40, rel_at, len(rel))
raw, body = 0x1000, b''
for i, (n, at, d, fl) in enumerate(secs):
    struct.pack_into('<8sIIIIIIHHI', h, o + 224 + 40 * i, n, len(d), at, up(len(d)), raw, 0, 0, 0, 0, fl)
    body += d.ljust(up(len(d)), b'\0'); raw += up(len(d))
Path(out).write_bytes(bytes(h) + body)
print(f'{out}: {len(part[".text"][1])} bytes of ARM code, {len(need)} imports, {len(fix)} relocations')
