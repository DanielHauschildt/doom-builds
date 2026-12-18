#!/usr/bin/env python3
"""Sum of wall-clock times over the 8 demos, each a separate process. Usage: bench.py [reps] [extra args...]"""
import subprocess, sys, time, os
W = os.path.expanduser('~/spec/iwads')
reps = int(sys.argv[1]) if len(sys.argv) > 1 else 3
extra = sys.argv[2:]
binp = os.path.join(os.path.dirname(__file__), '..', 'target', 'release', 'doom-rs')
for nodraw in (True, False):
    sums = []
    for r in range(reps):
        tot = 0.0
        for w in (1, 2):
            for d in (1, 2, 3, 4):
                args = [binp, '-iwad', f'{W}/freedoom{w}.wad', '-timedemo', f'DEMO{d}'] + (['-nodraw'] if nodraw else []) + extra
                t = time.perf_counter()
                subprocess.run(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, check=True)
                tot += time.perf_counter() - t
        sums.append(tot)
    sums.sort()
    print(f"{'nodraw' if nodraw else 'draw  '} {' '.join(extra) or '(default)'}: median {sums[len(sums)//2]:.3f}s  min {sums[0]:.3f}s")
