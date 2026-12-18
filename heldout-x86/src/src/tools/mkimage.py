#!/usr/bin/env python3
"""mkimage.py mbr.bin stage2.bin kernel.bin iwad out.img
Layout: LBA 0 MBR, LBA 1-16 stage2, kernel, IWAD, save area (6 x 0x2C000 + 64 KB)."""
import struct, sys
mbr, s2, kern, wad, out = sys.argv[1:6]
mbr = bytearray(open(mbr, 'rb').read())
s2 = open(s2, 'rb').read()
kern = open(kern, 'rb').read()
wad = open(wad, 'rb').read()
def pad(b):
    return b + b'\0' * (-len(b) % 512)
assert len(mbr) == 512 and len(s2) == 16 * 512
kern = pad(kern)
klba = 17
ksec = len(kern) // 512
wlba = klba + ksec
wadp = pad(wad)
wsec = len(wadp) // 512
slba = wlba + wsec
savebytes = 6 * 0x2C000 + 0x10000
total = slba + savebytes // 512
total += -total % 2048          # round to 1 MB
struct.pack_into('<6I', mbr, 0x1a0, klba, ksec, wlba, wsec, len(wad), slba)
# partition entry: LBA start 0, sectors total (CHS fields left generic)
struct.pack_into('<II', mbr, 0x1be + 8, 0, total)
with open(out, 'wb') as f:
    f.write(mbr); f.write(s2); f.write(kern); f.write(wadp)
    f.write(b'\0' * ((total - slba) * 512))
print('image: kernel %d KB, wad %d KB, %d sectors' % (len(kern) // 1024, len(wad) // 1024, total))
