#!/usr/bin/env python3
"""Checks the rules of VARIANT.md with real runs of E1M1 (freedoom1) made by
the test autopilot. Usage: variant_test.py <doom-rs binary> <iwad dir> <work dir>"""
import os, re, shutil, struct, subprocess, sys

BIN, IWADS, WORK = sys.argv[1], sys.argv[2], sys.argv[3]
IWAD = os.path.join(IWADS, 'freedoom1.wad')
os.makedirs(WORK, exist_ok=True)
fails = 0


def script(name, text):
    p = os.path.join(WORK, name)
    open(p, 'w').write(text)
    return p


WALK = script('walk.txt', 'seq auto\nseq wait 300\n')
RUN = script('run.txt', 'seq auto run\nseq wait 300\n')
SLOW = script('slow.txt', 'seq wait 100\nseq auto\nseq wait 300\n')


def run(cfgdir, scr, extra=(), maxtics=1500, log='s.log', skill='2', warp=('1', '1')):
    os.makedirs(cfgdir, exist_ok=True)
    logp = os.path.join(WORK, log)
    cmd = [BIN, '-iwad', IWAD, '-config', os.path.join(cfgdir, 'c.cfg'), '-headless',
           '-statelog', logp, '-maxtics', str(maxtics)]
    if warp:
        cmd += ['-warp', *warp]
    if skill is not None:
        cmd += ['-skill', skill]
    if scr:
        cmd += ['-script', scr]
    cmd += list(extra)
    r = subprocess.run(cmd, capture_output=True, text=True, cwd=WORK, timeout=600)
    lines = open(logp).read().splitlines() if os.path.exists(logp) else []
    return r, lines


def ghost_file(cfgdir, key='freedoom1-e1m1-2'):
    p = os.path.join(cfgdir, 'ghosts', key + '.ghost')
    return p if os.path.exists(p) else None


def parse(p):
    d = open(p, 'rb').read()
    magic, ver, sk, ep, mp, t, n, s = struct.unpack('<4sBBBBIII', d[:20])
    return dict(magic=magic, ver=ver, skill=sk, ep=ep, map=mp, time=t, n=n, s=s, size=len(d), data=d)


def completed(lines):
    for l in lines:
        if 'st=Intermission' in l:
            return int(re.search(r'lt=(\d+)', l).group(1)), l
    return None, None


def check(name, cond, info=''):
    global fails
    print(('PASS ' if cond else 'FAIL ') + name + ('' if cond else '  ' + str(info)))
    if not cond:
        fails += 1


def fresh(name):
    d = os.path.join(WORK, name)
    shutil.rmtree(d, ignore_errors=True)
    return d


# 1. A first run that counts writes the best run file (§1.2, §6)
A = fresh('cfgA')
r, L = run(A, WALK)
t1, line = completed(L)
check('walk run completes', t1 is not None, r.stderr[-300:])
f = ghost_file(A)
check('best run file written', f is not None)
if f:
    g = parse(f)
    check('file header', g['magic'] == b'DGHO' and g['ver'] == 1 and g['skill'] == 2 and g['ep'] == 1 and g['map'] == 1, g)
    check('N equals the time', g['n'] == g['time'] == t1, (g['n'], g['time'], t1))
    check('size rule', g['size'] == 20 + 20 * g['n'] + 4 * g['s'], g['size'])
    flags = [g['data'][20 + 20 * i + 19] for i in range(g['n'])]
    check('flags bytes 0/1, body exists', set(flags) == {1}, set(flags))
    first = struct.unpack('<iii', g['data'][20:32])
    check('entry 0 is the start position after tic 1', (first[0] >> 16, first[1] >> 16) == (-416, 256), first)
    splits = struct.unpack('<%di' % g['s'], g['data'][20 + 20 * g['n']:])
    check('splits: -1 or within the run', all(s == -1 or 1 <= s <= t1 for s in splits))
check('intermission says NEW BEST', line is not None and 'wi=Some("NEW BEST")' in line, line)
check('timer text shown during the run', any('lt=35 ' in l and 'hud=[Some("0:01.00")' in l for l in L))
best1 = parse(f)['time'] if f else 0
mt1 = os.path.getmtime(f) if f else 0

# 2. A slower run keeps the file and races the ghost (§3, §4, §5)
r, L = run(A, SLOW, log='slow.log')
t2, line = completed(L)
check('slow run completes and is slower', t2 is not None and t2 > best1, (t2, best1))
check('file kept after slower run', parse(f)['time'] == best1)
bt = 'BEST %d:%02d.%02d' % (best1 // 35 // 60, best1 // 35 % 60, (best1 % 35) * 100 // 35)
check('intermission shows the ghost time', line is not None and ('wi=Some("%s")' % bt) in line, (line, bt))
check('ghost shown while the level runs', any(' ghost=1' in l for l in L))
check('ghost not shown after its last entry',
      all(' ghost=0' in l for l in L if 'st=Level' in l and int(re.search(r'lt=(\d+)', l).group(1)) > best1))
check('BEST line shown', any(bt in l for l in L if 'st=Level' in l))
splits = [re.search(r'Some\("([+-][0-9:.]+)"\)\]', l) for l in L]
splits = [s.group(1) for s in splits if s]
check('splits shown, ghost ahead (+)', len(splits) > 0 and all(s.startswith('+') for s in splits), splits[:3])
# split stays 70 tics: count of consecutive tics with the same first split
check('a split is shown for at most 70 tics', 0 < len(splits) and max(splits.count(s) for s in set(splits)) <= 70 * 10)

# 3. A faster run replaces it; an equal one keeps it
B = fresh('cfgB')
r, L = run(B, WALK)
fb = ghost_file(B)
walk_t = parse(fb)['time'] if fb else None
r, L = run(B, RUN, log='run.log')
t3, line = completed(L)
check('running is faster', t3 is not None and walk_t is not None and t3 < walk_t, (t3, walk_t))
check('faster run replaces the file', fb and parse(fb)['time'] == t3, (parse(fb)['time'] if fb else None, t3))
check('NEW BEST after faster run', line is not None and 'NEW BEST' in line)
m_before = open(fb, 'rb').read()
r, L = run(B, RUN, log='run2.log')
t4, line = completed(L)
check('equal time run keeps old file', t4 == t3 and open(fb, 'rb').read() == m_before and 'NEW BEST' not in (line or ''),
      (t4, t3, line))

# 4. Runs that don't count (§1)
for name, extra, scr, skill in [
        ('nomonsters', ['-nomonsters'], WALK, '2'),
        ('respawn', ['-respawn'], WALK, '2'),
        ('turbo', ['-turbo', '100'], WALK, '2'),
        ('skill0', [], WALK, '0'),
        ('solonet', ['-solo-net'], WALK, '2')]:
    d = fresh('cfg_' + name)
    r, L = run(d, scr, extra, skill=skill, log=name + '.log')
    t, line = completed(L)
    has = os.path.isdir(os.path.join(d, 'ghosts')) and os.listdir(os.path.join(d, 'ghosts'))
    check('%s: completed but no file' % name, t is not None and not has, (t, has))
L_solo = open(os.path.join(WORK, 'solonet.log')).read()
check('solo-net: no timer at all (§7)', 'hud=[None, None, None]' in L_solo and 'Some("0:0' not in L_solo)

# -file and -deh
open(os.path.join(WORK, 'empty.deh'), 'w').write('Patch File for DeHackEd v3.0\nDoom version = 21\nPatch format = 6\n')
open(os.path.join(WORK, 'extra.lmp'), 'wb').write(b'\0' * 16)
for name, extra in [('file', ['-file', os.path.join(WORK, 'extra.lmp')]), ('deh', ['-deh', os.path.join(WORK, 'empty.deh')])]:
    d = fresh('cfg_' + name)
    r, L = run(d, WALK, extra, log=name + '.log')
    t, line = completed(L)
    has = os.path.isdir(os.path.join(d, 'ghosts')) and os.listdir(os.path.join(d, 'ghosts'))
    check('%s: completed but no file' % name, t is not None and not has, (t, has, r.stderr[-200:]))

# cheats: iddqd spoils the run, idmypos and idmus don't, -fast is allowed
for name, keys, counts, extra in [('iddqd', 'iddqd', False, []), ('idbehold', 'idbehold', False, []),
                                  ('idmypos', 'idmypos', True, []), ('idmus', 'idmus11', True, []),
                                  ('iddt', ['tab', 'i', 'd', 'd', 't', 'tab'], True, []),
                                  ('fast', '', True, ['-fast'])]:
    d = fresh('cfg_' + name)
    lines = ''.join('%d press %s\n' % (2 + 2 * i, c) for i, c in enumerate(keys))
    scr = script(name + '.txt', lines + 'seq wait 30\nseq auto\nseq wait 300\n')
    r, L = run(d, scr, extra, log=name + '.log')
    t, line = completed(L)
    has = bool(ghost_file(d))
    check('cheat/option %s: completed, counts=%s' % (name, counts), t is not None and has == counts, (t, has))

# 5. Recording is allowed; its playback shows nothing of the variant
d = fresh('cfg_rec')
r, L = run(d, WALK, ['-record', os.path.join(WORK, 'myrun')], maxtics=3000, log='rec.log')
t, line = completed(L)
check('-record: run counts', t is not None and ghost_file(d) is not None, (t, r.stdout[-200:]))
# end the recording by quitting: the recording is written at exit
check('recording file written', os.path.exists(os.path.join(WORK, 'myrun.lmp')))
d2 = fresh('cfg_play')
r, L = run(d2, None, ['-playdemo', os.path.join(WORK, 'myrun')], warp=None, skill=None, maxtics=3000, log='play.log')
t, line = completed(L)
check('playback reaches the same completion time', t == completed(open(os.path.join(WORK, 'rec.log')).read().splitlines())[0], t)
check('playback: no texts, no ghost, no file', all('hud=[None, None, None]' in l and ' ghost=0' in l for l in L)
      and not os.path.isdir(os.path.join(d2, 'ghosts')))
# playback with -ghost: texts and ghost appear
gf = ghost_file(d)
r, L = run(d2, None, ['-playdemo', os.path.join(WORK, 'myrun'), '-ghost', gf], warp=None, skill=None, maxtics=3000,
           log='play2.log')
check('playback with -ghost shows texts and ghost', any(' ghost=1' in l for l in L) and any('BEST' in l for l in L))
check('playback with -ghost still writes nothing', not os.path.isdir(os.path.join(d2, 'ghosts')))

# 6. -noghost and -ghost
r, L = run(A, SLOW, ['-noghost'], log='noghost.log')
t, line = completed(L)
check('-noghost: no ghost and no BEST line', all(' ghost=0' in l for l in L) and not any('BEST' in l for l in L))
d = fresh('cfg_noghost_write')
r, L = run(d, WALK, ['-noghost'], log='noghost2.log')
check('-noghost: file still written', ghost_file(d) is not None)
other = fresh('cfg_other')
shutil.copy(ghost_file(B), os.path.join(WORK, 'e1m1.ghost'))
r, L = run(other, SLOW, ['-ghost', os.path.join(WORK, 'e1m1.ghost')], log='ghostarg.log')
check('-ghost file is used', any(' ghost=1' in l for l in L))
r, L = run(other, SLOW, ['-ghost', os.path.join(WORK, 'e1m1.ghost')], warp=('1', '2'), maxtics=200, log='ghostarg2.log')
check('-ghost for another map: no ghost', all(' ghost=0' in l for l in L))
r, L = run(other, SLOW, ['-ghost', os.path.join(WORK, 'e1m1.ghost')], skill='3', maxtics=200, log='ghostarg3.log')
check('-ghost for another skill: no ghost', all(' ghost=0' in l for l in L))

# 7. A broken best run file is ignored and replaced
d = fresh('cfg_bad')
os.makedirs(os.path.join(d, 'ghosts'))
bad = bytearray(open(ghost_file(B), 'rb').read())
bad[20 + 19] = 2
open(os.path.join(d, 'ghosts', 'freedoom1-e1m1-2.ghost'), 'wb').write(bad)
r, L = run(d, WALK, log='bad.log')
check('bad file: no ghost', all(' ghost=0' in l for l in L if 'st=Level' in l))
check('bad file: replaced by the run', parse(ghost_file(d))['data'][39] == 1)
open(os.path.join(d, 'ghosts', 'freedoom1-e1m1-2.ghost'), 'wb').write(bytes(bad[:-4]))
r, L = run(d, WALK, log='bad2.log')
check('short file: replaced too', len(open(ghost_file(d), 'rb').read()) == 20 + 20 * parse(ghost_file(d))['n'] + 4 * parse(ghost_file(d))['s'])

# 8. Restart key (§2)
scr = script('restart.txt', '100 press backspace\nseq wait 105\nseq auto\nseq wait 300\n')
d = fresh('cfg_restart')
r, L = run(d, scr, log='restart.log')
lt = [int(re.search(r'lt=(\d+)', l).group(1)) for l in L[95:110]]
check('restart: level clock starts again', lt[0] > 50 and min(lt) <= 2, lt)
t, line = completed(L)
check('restart: the new run counts', t is not None and ghost_file(d) is not None, t)
d = fresh('cfg_restart_rec')
r, L = run(d, scr, ['-record', os.path.join(WORK, 'rrec')], maxtics=300, log='restart_rec.log')
lt = [int(re.search(r'lt=(\d+)', l).group(1)) for l in L[95:110]]
check('restart while recording does nothing', lt == sorted(lt) and min(lt) > 50, lt)
scr = script('restart_pause.txt', '90 press pause\n100 press backspace\n120 press pause\n')
r, L = run(fresh('cfg_rp'), scr, maxtics=200, log='restart_pause.log')
lt = [int(re.search(r'lt=(\d+)', l).group(1)) for l in L]
check('restart ignored while paused', min(lt[100:]) > 50, lt[95:130])

# death: the reload begins a new run (clock from 0, ghost chosen again)
d = fresh('cfg_death')
shutil.copytree(os.path.join(A, 'ghosts'), os.path.join(d, 'ghosts'))
scr = script('death.txt', '100 kill\n150 press space\n')
r, L = run(d, scr, maxtics=400, log='death.log')
lt = [int(re.search(r'lt=(\d+)', l).group(1)) for l in L]
hp = [int(re.search(r'hp=(-?\d+)', l).group(1)) for l in L]
check('death: player died', min(hp[100:150]) <= 0, hp[98:104])
i = next((k for k in range(101, len(lt)) if lt[k] < lt[k - 1]), None)
check('death: reload starts the clock again', i is not None and lt[i] <= 1, lt[145:160])
check('death: ghost shown again after the reload', i is not None and any('ghost=1' in l for l in L[i + 1:i + 30]),
      L[i + 1][:200] if i else None)

# Doom 1 map 8 goes straight to the finale; the file is still written (§1.2)
d = fresh('cfg_m8')
r, L = run(d, script('m8.txt', '60 exit\n'), maxtics=120, log='m8.log', warp=('1', '8'))
check('E1M8 exit goes to the finale', any('st=Finale' in l for l in L), L[-1][:80] if L else None)
check('E1M8: best run file written', ghost_file(d, 'freedoom1-e1m8-2') is not None)

# 9. Saved games: a run begun by loading doesn't count (§1)
d = fresh('cfg_save')
sd = os.path.join(WORK, 'saves')
shutil.rmtree(sd, ignore_errors=True)
os.makedirs(sd)
scr = script('save.txt', '60 press f2\n64 press enter\n66 press a\n68 press enter\nseq wait 80\nseq auto\nseq wait 300\n')
r, L = run(d, scr, ['-savedir', sd], log='save.log')
check('save written', os.path.exists(os.path.join(sd, 'doomsav0.dsg')), os.listdir(sd))
check('run with a save in it still counts', ghost_file(d) is not None)
d = fresh('cfg_load')
r, L = run(d, WALK, ['-savedir', sd, '-loadgame', '0'], warp=None, skill=None, log='load.log')
t, line = completed(L)
check('loaded run completes but does not count', t is not None and ghost_file(d) is None, (t, r.stderr[-200:]))
check('loaded game starts at the saved level clock', L and int(re.search(r'lt=(\d+)', L[0]).group(1)) > 60, L[:1])

print('FAILED %d' % fails if fails else 'ALL PASSED')
sys.exit(1 if fails else 0)
