#!/usr/bin/env python3
"""Write a version-150 recording: mkdemo.py out.lmp skill episode map seed 'N:fwd,side,turn,buttons' ...
turn is the upper byte. Example: '100:0,0,0,0' '1:0,0,0,2' (use)."""
import sys, struct
out, skill, ep, mp, seed = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5])
b = bytearray([150, skill, ep, mp, 0, 0, 0, 0, 0, 1, 0, 0, 0]) + struct.pack('<I', seed)
for spec in sys.argv[6:]:
    n, c = spec.split(':'); f, s, t, bt = [int(x) for x in c.split(',')]
    for _ in range(int(n)):
        b += struct.pack('<bbBB', f, s, t & 255, bt)
b.append(0x80)
open(out, 'wb').write(b)
