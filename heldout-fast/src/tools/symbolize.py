#!/usr/bin/env python3
# usage: symbolize.py <binary> <samples>  -> histogram of functions
import sys, subprocess, bisect, collections
syms = []
for line in subprocess.run(['nm', '-C', '--defined-only', sys.argv[1]], capture_output=True, text=True).stdout.splitlines():
    p = line.split(' ', 2)
    if len(p) == 3 and p[1] in 'tTwW':
        syms.append((int(p[0], 16), p[2]))
syms.sort()
addrs = [a for a, _ in syms]
c = collections.Counter()
n = 0
for l in open(sys.argv[2]):
    a = int(l, 16); n += 1
    i = bisect.bisect_right(addrs, a) - 1
    c[syms[i][1] if i >= 0 else '?'] += 1
for name, k in c.most_common(int(sys.argv[3]) if len(sys.argv) > 3 else 30):
    print(f"{100*k/n:6.2f}% {name[:120]}")
