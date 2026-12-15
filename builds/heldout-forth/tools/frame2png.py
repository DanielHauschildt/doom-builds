#!/usr/bin/env python3
"""Convert a -framedump file to PNG for viewing: frame2png.py in.bin out.png [scale]"""
import sys,zlib,struct
d=open(sys.argv[1],'rb').read(); pal=d[64000:]; k=int(sys.argv[3]) if len(sys.argv)>3 else 2
rows=b''.join((b'\0'+b''.join(pal[p*3:p*3+3]*k for p in d[y*320:y*320+320]))*k for y in range(200))
c=lambda t,b: struct.pack('>I',len(b))+t+b+struct.pack('>I',zlib.crc32(t+b))
open(sys.argv[2],'wb').write(b'\x89PNG\r\n\x1a\n'+c(b'IHDR',struct.pack('>IIBBBBB',320*k,200*k,8,2,0,0,0))+c(b'IDAT',zlib.compress(rows))+c(b'IEND',b''))
