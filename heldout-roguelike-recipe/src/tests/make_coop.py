"""Writes a cooperative recording (version 150) with two players for the one-life rule (VARIANT.md §3)."""
import struct, sys
out, seed, skill, ep, mp, tics = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), int(sys.argv[5]), int(sys.argv[6])
dm = int(sys.argv[7]) if len(sys.argv) > 7 else 0
h = bytes([150, skill, ep, mp, dm, 0, 0, 0, 0, 1, 1, 0, 0]) + struct.pack('<I', seed)
body = bytearray()
for t in range(tics):
    for p in range(2):
        b = 0
        if t % 20 == 10: b |= 2       # use
        if t % 20 == 0: b |= 1        # fire
        body += bytes([0, 0, 0, b])
open(out, 'wb').write(h + body + bytes([0x80]))
