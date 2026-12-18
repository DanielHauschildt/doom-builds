#!/usr/bin/env python3
"""Converts PPM (P6) pictures to PNG: ppm2png.py in.ppm [out.png] [scale-down]"""
import sys, zlib, struct
def conv(src, dst, down=1):
    d = open(src, 'rb').read()
    parts = d.split(b'\n', 3)
    w, h = map(int, parts[1].split()); px = parts[3]
    rows = []
    for y in range(0, h, down):
        row = px[y*w*3:(y+1)*w*3]
        if down > 1:
            row = b''.join(row[x*3:x*3+3] for x in range(0, w, down))
        rows.append(b'\0' + row)
    W, H = (w + down - 1)//down, (h + down - 1)//down
    def chunk(t, b): return struct.pack('>I', len(b)) + t + b + struct.pack('>I', zlib.crc32(t + b) & 0xffffffff)
    png = b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', W, H, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(b''.join(rows), 6)) + chunk(b'IEND', b'')
    open(dst, 'wb').write(png)
if __name__ == '__main__':
    src = sys.argv[1]; dst = sys.argv[2] if len(sys.argv) > 2 else src.rsplit('.', 1)[0] + '.png'
    conv(src, dst, int(sys.argv[3]) if len(sys.argv) > 3 else 1)
