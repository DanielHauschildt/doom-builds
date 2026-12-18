#!/usr/bin/env python3
"""Record per-frame hashes (all pixels + palette) of the 8 demos and compare to a reference.
Usage: compare.py record <dir> [args]   |   compare.py check <refdir> [args]"""
import subprocess, sys, os, tempfile, filecmp
W = os.path.expanduser('~/spec/iwads')
binp = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'target', 'release', 'doom-rs')
mode, d = sys.argv[1], sys.argv[2]
extra = sys.argv[3:]
out = d if mode == 'record' else tempfile.mkdtemp()
os.makedirs(out, exist_ok=True)
bad = 0
for w in (1, 2):
    for n in (1, 2, 3, 4):
        f = os.path.join(out, f'f{w}d{n}.txt')
        env = dict(os.environ, DOOM_FRAMEHASH=f)
        r = subprocess.run([binp, '-iwad', f'{W}/freedoom{w}.wad', '-timedemo', f'DEMO{n}'] + extra, env=env, capture_output=True, text=True)
        status = r.stdout.strip().splitlines()[-1] if r.stdout.strip() else r.stderr.strip()
        if mode == 'check':
            ref = os.path.join(d, f'f{w}d{n}.txt')
            a = open(ref).read().splitlines(); b = open(f).read().splitlines()
            diff = next((i for i in range(min(len(a), len(b))) if a[i] != b[i]), None)
            if diff is None and len(a) == len(b):
                print(f'f{w}d{n}: identical ({len(a)} frames) {status}')
            else:
                bad += 1
                print(f'f{w}d{n}: DIFFERENT at frame line {diff} (ref {len(a)} / new {len(b)} frames)')
        else:
            print(f'f{w}d{n}: recorded {status}')
sys.exit(1 if bad else 0)
