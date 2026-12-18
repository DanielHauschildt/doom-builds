#!/usr/bin/env python3
# development: symbolize addresses in a log using build/doom.map
import re, sys, bisect
syms = []
for l in open('build/doom.map'):
    m = re.match(r'^([0-9A-F]+)\s+([0-9A-F]+)\s+(\S+)$', l.strip())
    if m:
        a = int(m.group(2), 16)
        if a >= 0x100000: syms.append((a, m.group(3)))
syms.sort(); addrs = [a for a, _ in syms]
def sym(a):
    i = bisect.bisect_right(addrs, a) - 1
    return f'{syms[i][1]}+{a-syms[i][0]:x}' if i >= 0 else hex(a)
for l in sys.stdin:
    print(re.sub(r'\b([0-9A-F]{8})\b', lambda m: sym(int(m.group(1), 16)) if int(m.group(1),16) >= 0x100000 else m.group(1), l.rstrip()))
