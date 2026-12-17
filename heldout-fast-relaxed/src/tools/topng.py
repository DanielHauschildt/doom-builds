import sys, zlib, struct
def png(path, w, h, rgb):
    raw = b''.join(b'\0' + rgb[y*w*3:(y+1)*w*3] for y in range(h))
    def chunk(t, d): return struct.pack('>I', len(d)) + t + d + struct.pack('>I', zlib.crc32(t + d) & 0xffffffff)
    open(path, 'wb').write(b'\x89PNG\r\n\x1a\n' + chunk(b'IHDR', struct.pack('>IIBBBBB', w, h, 8, 2, 0, 0, 0)) + chunk(b'IDAT', zlib.compress(raw)) + chunk(b'IEND', b''))
src = sys.argv[1]; out = sys.argv[2]
d = open(src, 'rb').read()
if len(d) == 64000 + 768:
    pal = d[64000:]; rgb = bytes(b for i in d[:64000] for b in pal[i*3:i*3+3])
else:
    n = int(sys.argv[3]) if len(sys.argv) > 3 else 0
    rgb = d[n*192000:(n+1)*192000]
# scale 2x
w, h = 320, 200
big = bytearray()
for y in range(h):
    row = bytearray()
    for x in range(w):
        row += rgb[(y*w+x)*3:(y*w+x)*3+3]*2
    big += row*2
png(out, 640, 400, bytes(big))
