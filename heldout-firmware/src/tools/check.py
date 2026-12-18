#!/usr/bin/env python3
# Development aid: assemble the payload with only the given module files (plus core),
# stubbing every symbol that is not defined.  Safe to run concurrently.
#   python3 tools/check.py src/play*.asm      (no args: all modules)
import subprocess, re, sys, glob, os, tempfile
CORE = ['src/platform.asm', 'src/wad.asm', 'src/core.asm', 'src/video.asm']
mods = sys.argv[1:] or [f for f in sorted(glob.glob('src/*.asm')) if f not in ('src/boot.asm', 'src/main.asm')]
mods = [m for m in CORE if os.path.exists(m) and m not in mods] + mods
tmp = tempfile.mkdtemp(prefix='chk', dir='build')
open(f'{tmp}/modules.inc', 'w').write(''.join(f'%include "{os.path.abspath(m)}"\n' for m in mods))
stubs = set()
for it in range(8):
    with open(f'{tmp}/stubs.inc', 'w') as f:
        f.write('section .data\n' + ''.join(f'{s}: dd 0\n' for s in sorted(stubs)) + 'section .text\n')
    r = subprocess.run(['nasm', '-f', 'bin', '-I', tmp + '/', '-I', 'src/', '-I', 'build/', '-w-other', '-w-label-redef-late',
                        '-o', f'{tmp}/check.bin', 'src/main.asm'], capture_output=True, text=True)
    und = set(re.findall(r"symbol `([^']+)' not defined", r.stderr))
    other = [e for e in r.stderr.splitlines() if 'error' in e and 'not defined' not in e]
    if other or not und:
        break
    stubs |= und
for e in r.stderr.splitlines():
    if 'error' in e and 'not defined' not in e:
        print(e)
print('STUBBED (defined by no checked module):', ' '.join(sorted(stubs)))
print('RESULT:', 'OK' if r.returncode == 0 else 'ERRORS')
subprocess.run(['rm', '-rf', tmp])
sys.exit(r.returncode)
