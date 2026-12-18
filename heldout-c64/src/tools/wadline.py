#!/usr/bin/env python3
"""print linedefs (with sides and sector heights) of a map: wadline.py MAP01 N.."""
import struct, sys
w = open('/home/doombuild59/spec/iwads/freedoom2.wad', 'rb').read()
n, o = struct.unpack('<ii', w[4:12])
d = [struct.unpack('<ii8s', w[o + 16 * i:o + 16 * i + 16]) for i in range(n)]
names = [x[2].rstrip(b'\0').decode() for x in d]
m = names.index(sys.argv[1])
def L(nm):
    for i in range(m + 1, m + 12):
        if names[i] == nm:
            return w[d[i][0]:d[i][0] + d[i][1]]
V = L('VERTEXES'); vs = [struct.unpack('<hh', V[i:i + 4]) for i in range(0, len(V), 4)]
LD = L('LINEDEFS'); SD = L('SIDEDEFS'); SE = L('SECTORS')
def sec(sd):
    if sd == -1: return None
    s = struct.unpack('<hh8s8s8sh', SD[sd * 30:sd * 30 + 30])[5]
    f, c = struct.unpack('<hh', SE[s * 26:s * 26 + 4])
    return (s, f, c)
for a in sys.argv[2:]:
    i = int(a, 0)
    v1, v2, fl, sp, tag, r, l = struct.unpack('<hhhhhhh', LD[i * 14:i * 14 + 14])
    print(i, vs[v1], vs[v2], 'flags', fl, 'special', sp, 'front', sec(r), 'back', sec(l))
