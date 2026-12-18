#!/usr/bin/env python3
"""Writes a recording (chapter 12 format, version 109) from a simple script.
usage: make_demo.py out.lmp episode map script
script: comma-separated steps 'count:forward:side:turn:buttons'"""
import struct, sys
out, episode, mapn, script = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), sys.argv[4]
hdr = bytes([109, 2, episode, mapn, 0, 0, 0, 0, 0, 1, 0, 0, 0])
body = b''
for step in script.split(','):
    n, f, s, t, b = (int(x) for x in step.split(':'))
    body += struct.pack('<bbbB', f, s, t, b) * n
open(out, 'wb').write(hdr + body + b'\x80')
