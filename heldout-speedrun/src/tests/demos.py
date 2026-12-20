#!/usr/bin/env python3
"""Plays every DEMOn lump of both game files with -timedemo -nodraw and checks
that it runs exactly to its end mark: the reported tic count must equal the
number of tics before the 0x80 marker. Usage: demos.py <doom-rs> <iwad dir>"""
import os, re, struct, subprocess, sys, tempfile
BIN, IWADS = sys.argv[1:3]
fails = 0
for wad in ['freedoom1', 'freedoom2']:
    path = os.path.join(IWADS, wad + '.wad')
    d = open(path, 'rb').read()
    n, o = struct.unpack('<II', d[4:12])
    for i in range(n):
        p, s, nm = struct.unpack('<II8s', d[o + 16 * i:o + 16 * i + 16])
        nm = nm.rstrip(b'\0').decode()
        if not re.fullmatch(r'DEMO\d', nm):
            continue
        hdr = d[p:p + 13]
        players = sum(hdr[9:13])
        q, tics = p + 13, 0
        while d[q] != 0x80:
            q += 4 * players
            tics += 1
        with tempfile.TemporaryDirectory() as t:
            r = subprocess.run([BIN, '-iwad', path, '-timedemo', nm.lower(), '-nodraw', '-config', os.path.join(t, 'c.cfg')],
                               capture_output=True, text=True, timeout=600)
        out = (r.stdout + r.stderr).strip()
        m = re.search(r'timed (\d+) gametics', out)
        ok = m is not None and int(m.group(1)) == tics
        fails += 0 if ok else 1
        print('%s %s %s: map %d/%d, %d players, %d tics to the end mark; %s' %
              ('PASS' if ok else 'FAIL', wad, nm, hdr[2], hdr[3], players, tics, out.splitlines()[-1] if out else ''))
print('FAILED %d' % fails if fails else 'ALL PASSED')
sys.exit(1 if fails else 0)
