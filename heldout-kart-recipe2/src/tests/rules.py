#!/usr/bin/env python3
"""Rule checks for Kartoom. Runs the engine headless with -trace and scripted input
and checks the traced events against the rules of VARIANT.md.
Usage: python3 tests/rules.py [path/to/doom-rs] [iwad]"""
import os, re, subprocess, sys, struct, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
BIN = sys.argv[1] if len(sys.argv) > 1 else os.path.join(HERE, '..', 'target', 'release', 'doom-rs')
IWAD = sys.argv[2] if len(sys.argv) > 2 else os.path.expanduser('~/spec/iwads/freedoom1.wad')
fails = 0
def check(name, ok, detail=''):
    global fails
    print(('PASS ' if ok else 'FAIL ') + name + ('' if ok else '  ' + detail))
    if not ok: fails += 1

def run(*args, script=None, ok_codes=(0,)):
    a = [BIN, '-iwad', IWAD, '-headless'] + list(args)
    if script: a += ['-script', os.path.join(HERE, script)]
    p = subprocess.run(a, capture_output=True, text=True)
    return p.stdout + p.stderr, p.returncode

def lines(out, pat):
    return [l for l in out.splitlines() if re.search(pat, l)]

# 3.3 step 1: start burst / stall
o, _ = run('-warp', '1', '1', '-trace', '-maxtics', '140', script='startburst.script')
l = lines(o, r'start racer 0 ')
check('start: throttle 10 tics before GO gives burst 35', l and 'burst 35 stall 0' in l[0], str(l))
o, _ = run('-warp', '1', '1', '-trace', '-maxtics', '140', script='stall.script')
l = lines(o, r'start racer 0 ')
check('start: throttle 75 tics before GO gives stall 18', l and 'burst 0 stall 18' in l[0], str(l))

# 4.1 step 3: use held with f < 1 for 35 tics rescues (use pressed at tic 200)
o, _ = run('-warp', '1', '1', '-rivals', '0', '-trace', '-maxtics', '260', script='usehold.script')
l = lines(o, r'rescue racer 0 ')
check('rescue: use held 35 tics', len(l) == 1 and l[0].startswith('T234') and 'usehold 35' in l[0], str(l))

# 3.3 step 4: drift, charge 70 -> burst 18; drift ends below 6 units without burst
o, _ = run('-warp', '1', '1', '-rivals', '0', '-trace', '-maxtics', '300', script='drift.script')
check('drift: start needs f >= 10', all(int(x.split()[-1]) >= 10 * 65536 for x in lines(o, 'driftstart racer 0')), o)
l = lines(o, r'driftend racer 0 charge')
check('drift: release with charge 35..79 gives burst 18', l and re.search(r'charge (\d+) burst 18', l[0]) and 35 <= int(re.search(r'charge (\d+)', l[0]).group(1)) < 80, str(l))
check('drift: ends below 6 units', bool(lines(o, 'driftend racer 0 slow')), o)

# 4.1 step 4: wrong way 175 tics
o, _ = run('-warp', '2', '1', '-rivals', '0', '-trace', '-maxtics', '500', script='wrongway.script')
l = lines(o, r'rescue racer 0 ')
check('wrong way: rescue after 175 tics', len(l) == 1 and 'wrong 175' in l[0], str(l))

# 5: rival counts
for opt, n in ((['-rivals', '3'], 4), (['-rivals', '9'], 8), (['-rivals', 'x'], 1), ([], 8), (['-nomonsters'], 1)):
    o, _ = run('-warp', '1', '1', '-maxtics', '2', '-debugrace', '1', *opt)
    cnt = len(lines(o, r'^  pos ')) // 2
    check('rivals %s -> %d racers' % (' '.join(opt) or 'default', n), cnt == n, 'got %d' % cnt)

# 6.2: every pickup follows the table; 2.3/4.2: laps, finish, race over, exit
TABLE = [[0, 96, 128, 32, 0, 0], [64, 64, 64, 48, 16, 0], [80, 48, 32, 64, 16, 16], [64, 32, 0, 80, 32, 48]]
bad = 0; total = 0
for m in (('1', '3'), ('2', '1'), ('1', '2')):
    o, _ = run('-warp', *m, '-autodrive', '-trace', '-maxtics', '6000')
    for x in lines(o, r' pickup racer'):
        g = re.search(r'pos (\d+) G (\d+) r (\d+) power (\d+)', x)
        pos, G, r, pw = map(int, g.groups())
        total += 1
        s = 0; want = None
        for i, v in enumerate(TABLE[(pos - 1) * 4 // 8]):
            s += v
            if s > r: want = i + 1; break
        if G != (pos - 1) * 4 // 8 or pw != want: bad += 1; print('   bad', x)
    if m == ('1', '3'):
        check('E1M3 autodrive: race over and exit 140 tics later',
              bool(lines(o, 'raceover')) and bool(lines(o, ' exit')), '')
        ro = int(lines(o, 'raceover')[0].split()[0][1:]); ex = int(lines(o, ' exit')[0].split()[0][1:])
        check('exit 140 tics after race over', ex - ro == 140, '%d %d' % (ro, ex))
        fin = lines(o, ' finish racer')
        places = [int(re.search(r'place (\d+)', f).group(1)) for f in fin]
        check('finishing places count up', places == list(range(1, len(places) + 1)), str(places))
check('pickups follow the table (%d pickups)' % total, total > 20 and bad == 0, '%d bad' % bad)

# 9: recordings
with tempfile.TemporaryDirectory() as d:
    rec = os.path.join(d, 'r1')
    o, _ = run('-warp', '1', '1', '-rivals', '5', '-autodrive', '-record', rec, '-maxtics', '1500', '-statehash')
    h1 = lines(o, 'statehash')
    data = open(rec + '.lmp', 'rb').read()
    check('recording: version byte 120', data[0] == 120, str(data[:14]))
    check('recording: byte 13 is the number of rivals', data[13] == 5, str(data[:14]))
    check('recording: commands start at byte 14', (len(data) - 15) % 4 == 0 and data[-1] == 0x80, str(len(data)))
    o, _ = run('-playdemo', rec, '-maxtics', '1500', '-statehash')
    h2 = lines(o, 'statehash')
    check('playback gives the same state', h1 and h1 == h2, '%s %s' % (h1, h2))
    o, code = run('-timedemo', rec)
    check('timedemo prints timing', bool(lines(o, r'timed \d+ gametics in \d+ realtics')), o[-200:])
    old = os.path.join(d, 'old.lmp')
    open(old, 'wb').write(bytes([109]) + data[1:])
    o, code = run('-playdemo', old)
    check('version 109 recording is fatal', code != 0 and 'read 109, expected 120' in o, o[-200:])
    o, code = run('-maxtics', '400', '-statehash')
    check('title loop runs with the IWAD demos skipped', code == 0, o[-200:])
print('%d failed' % fails)
sys.exit(1 if fails else 0)
