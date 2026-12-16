"""Converts pictures of -framedump (palette numbers + palette) to PNG: raw2png.py in.raw out.png [scale]"""
import struct, sys, zlib
def png(path, w, h, rgb):
    rows = b''.join(b'\0' + rgb[y*w*3:(y+1)*w*3] for y in range(h))
    ch = lambda t, d: struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d))
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + ch(b'IDAT', zlib.compress(rows, 6)) + ch(b'IEND', b''))
d = open(sys.argv[1], 'rb').read()
px, pal = d[:-768], d[-768:]
w = 320 if len(px) == 64000 else 640
png(sys.argv[2], w, len(px)//w, b''.join(pal[c*3:c*3+3] for c in px))
