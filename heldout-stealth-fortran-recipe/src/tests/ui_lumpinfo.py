# print picture headers of lumps in an IWAD: ui_lumpinfo.py wad NAME...
import struct, sys
d = open(sys.argv[1], 'rb').read()
n, o = struct.unpack('<ii', d[4:12])
lumps = {}
for i in range(n):
    p, s = struct.unpack('<ii', d[o+16*i:o+16*i+8])
    lumps[d[o+16*i+8:o+16*i+16].rstrip(b'\0').decode()] = (p, s)
for name in sys.argv[2:]:
    if name not in lumps:
        print(name, 'missing'); continue
    p, s = lumps[name]
    w, h, l, t = struct.unpack('<hhhh', d[p:p+8])
    print(name, 'size', s, 'w', w, 'h', h, 'left', l, 'top', t)
