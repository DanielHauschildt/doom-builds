#!/usr/bin/env python3
# sym.py addr... : map addresses to symbol+offset using build/syms.txt (nm -n)
import bisect, subprocess, sys, os
d = os.path.dirname(os.path.abspath(__file__)) + '/../build/'
out = subprocess.run(['aarch64-linux-gnu-nm', '-n', d + 'doom.elf'], capture_output=True, text=True).stdout
L = sorted((int(p[0], 16), p[2]) for p in (l.split() for l in out.splitlines()) if len(p) == 3 and p[1] in 'tT')
ks = [a for a, _ in L]
for a in sys.argv[1:]:
    x = int(a, 16); i = bisect.bisect_right(ks, x) - 1
    print(a, L[i][1], hex(x - L[i][0]))
