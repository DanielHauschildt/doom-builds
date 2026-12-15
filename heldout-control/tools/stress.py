"""Plays the inputs of a built-in demo on every map (random walk) and checks that drawing never
panics and never changes the state hashes. usage: stress.py <doom-rs> <iwad> <outdir>"""
import struct, subprocess, sys
exe, iwad, out = sys.argv[1:4]
w = open(iwad, 'rb').read()
n, d = struct.unpack('<ii', w[4:12])
dirs = [struct.unpack('<ii8s', w[d + i * 16:d + i * 16 + 16]) for i in range(n)]
L = {x[2].rstrip(b'\0').decode(): (x[0], x[1]) for x in dirs}
maps = [(1, m) for m in range(1, 33)] if 'MAP01' in L else [(e, m) for e in range(1, 5) for m in range(1, 10)]
bad = 0
for dn in (1, 4):
    p, s = L['DEMO%d' % dn]
    demo = bytearray(w[p:p + s])
    for e, m in maps:
        demo[1], demo[2], demo[3] = 3, e, m
        f = '%s/s.lmp' % out
        open(f, 'wb').write(demo)
        h = []
        for extra in (['-nodraw'], ['-screenblocks', str(3 + m % 9), '-detail', str(m // 3 % 2)]):
            r = subprocess.run([exe, '-iwad', iwad, '-playdemo', f, '-maxtics', '3000', '-statehash', out + '/s.txt'] + extra,
                               capture_output=True, text=True)
            h.append(open(out + '/s.txt').read())
            if r.returncode or r.stderr:
                bad += 1
                print(dn, e, m, extra, r.returncode, r.stderr[:400])
        if h[0] != h[1]:
            bad += 1
            print(dn, e, m, 'hash differs')
print('problems:', bad)
