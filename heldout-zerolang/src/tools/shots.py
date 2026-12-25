#!/usr/bin/env python3
"""Split the PPM pictures that `-shotdir -` writes to stdout out of a `zero run-elf` JSON report (stdin) and save
them as PNG files in DIR (default ./shots).  Usage: zero run-elf ... | python3 tools/shots.py [DIR]"""
import json, sys, os, zlib, struct
out = sys.argv[1] if len(sys.argv) > 1 else 'shots'
os.makedirs(out, exist_ok=True)
d = json.load(sys.stdin)
o = bytes.fromhex(d.get('stdout', ''))
W, H = 320, 200
hdr = b'P6\n320 200\n255\n'
n = 0; i = o.find(hdr)
while i >= 0:
    px = o[i + len(hdr):i + len(hdr) + W * H * 3]
    raw = b''.join(b'\0' + px[y * W * 3:(y + 1) * W * 3] for y in range(H))
    ch = lambda t, b: struct.pack('>I', len(b)) + t + b + struct.pack('>I', zlib.crc32(t + b))
    png = b'\x89PNG\r\n\x1a\n' + ch(b'IHDR', struct.pack('>IIBBBBB', W, H, 8, 2, 0, 0, 0)) + ch(b'IDAT', zlib.compress(raw)) + ch(b'IEND', b'')
    open(os.path.join(out, f'shot{n:03d}.png'), 'wb').write(png)
    n += 1; i = o.find(hdr, i + len(hdr) + W * H * 3)
rest = o.replace(hdr, b'')
print(f'{n} pictures -> {out}; outcome {d.get("outcome")} exit {d.get("exit")}')
tail = o[o.rfind(b'\n', 0, len(o) - 1) + 1:] if o else b''
print('last stdout line:', tail.decode('latin1').strip()[-80:])
print('stderr:', bytes.fromhex(d.get('stderr', '')).decode('latin1')[-300:])
