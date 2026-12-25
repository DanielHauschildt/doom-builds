# raw2png.py file.raw ...: the pictures of -framedump (palette numbers then 768 bytes of palette) as PNG next to them
import sys, zlib, struct
for f in sys.argv[1:]:
    d = open(f, 'rb').read(); n = len(d) - 768; w = 640 if n == 256000 else 320; h = n // w; pal = d[n:]
    rows = b''.join(b'\0' + b''.join(pal[3 * c:3 * c + 3] for c in d[y * w:(y + 1) * w]) for y in range(h))
    ch = lambda t, x: struct.pack('>I', len(x)) + t + x + struct.pack('>I', zlib.crc32(t + x))
    open(f[:-4] + '.png', 'wb').write(b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + ch(b'IDAT', zlib.compress(rows)) + ch(b'IEND', b''))
