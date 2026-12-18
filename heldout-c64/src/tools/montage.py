#!/usr/bin/env python3
"""tools/montage.py OUT.png IN1.png IN2.png ... : 2-column montage of VICE screenshots (RGBA png)"""
import sys, zlib, struct
def readpng(p):
    d = open(p, 'rb').read(); i = 8; idat = b''
    while i < len(d):
        l, t = struct.unpack('>I4s', d[i:i + 8]); c = d[i + 8:i + 8 + l]
        if t == b'IHDR': w, h, bd, ct = struct.unpack('>IIBB', c[:10])
        if t == b'IDAT': idat += c
        i += 12 + l
    raw = zlib.decompress(idat); bpp = {2: 3, 6: 4}[ct]
    stride = w * bpp; rows = []; prev = bytearray(stride); p = 0
    for y in range(h):
        f = raw[p]; line = bytearray(raw[p + 1:p + 1 + stride]); p += 1 + stride
        for x in range(stride):
            a = line[x - bpp] if x >= bpp else 0; b = prev[x]; c = prev[x - bpp] if x >= bpp else 0
            if f == 1: line[x] = (line[x] + a) & 255
            elif f == 2: line[x] = (line[x] + b) & 255
            elif f == 3: line[x] = (line[x] + (a + b) // 2) & 255
            elif f == 4:
                pp = a + b - c; pa = abs(pp - a); pb = abs(pp - b); pc = abs(pp - c)
                line[x] = (line[x] + (a if pa <= pb and pa <= pc else b if pb <= pc else c)) & 255
        rows.append(bytes(line[k] for k in range(stride) if k % bpp < 3)); prev = line
    return w, h, rows
def writepng(p, w, h, rows):
    raw = b''.join(b'\0' + r for r in rows)
    def ch(t, c): return struct.pack('>I', len(c)) + t + c + struct.pack('>I', zlib.crc32(t + c) & 0xffffffff)
    open(p, 'wb').write(b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + ch(b'IDAT', zlib.compress(raw)) + ch(b'IEND', b''))
ims = [readpng(f) for f in sys.argv[2:]]
w, h = ims[0][0], ims[0][1]
cols = 2; nrows = (len(ims) + 1) // 2
out = []
for r in range(nrows):
    for y in range(h):
        line = b''
        for c in range(cols):
            k = r * cols + c
            line += ims[k][2][y] if k < len(ims) else b'\0' * (w * 3)
        out.append(line)
writepng(sys.argv[1], w * cols, h * nrows, out)
