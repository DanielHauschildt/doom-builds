#!/usr/bin/env python3
"""Drive the game in headless VICE through the remote monitor.

usage: tools/drive.py SCRIPT   (or commands on stdin)

Script lines:
  wait SECONDS            let the emulation run (real time; warp is on)
  key NAME [NAME..]       hold these keys (names: see KEYS), replaces held keys
  joy BITS                hold joystick bits (1 up 2 down 4 left 8 right 16 fire)
  release                 release all keys
  tap NAME [SECONDS]      hold a key until the turn starts, then release
  idle                    run until the world waits again (no action under way)
  shot FILE               screenshot (png)
  peek SYMBOL|ADDR N      print N bytes
  poke SYMBOL|ADDR V..    write bytes
  quit
"""
import os, re, socket, subprocess, sys, time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ROMS = '/opt/c64-open-roms'
KEYS = {  # keymat column, bit (see game.s)
    'w': (1, 0x02), 's': (1, 0x20), 'a': (1, 0x04), 'd': (2, 0x04), 'q': (7, 0x40), 'e': (1, 0x40),
    'f': (2, 0x20), 'space': (7, 0x10), 'z': (1, 0x10), 'lshift': (1, 0x80), 'return': (0, 0x02),
    'ctrl': (7, 0x04), 'rshift': (6, 0x10), 'p': (5, 0x02),
    '1': (7, 0x01), '2': (7, 0x08), '3': (1, 0x01), '4': (1, 0x08), '5': (2, 0x01), '6': (2, 0x08),
    '7': (3, 0x01), '8': (3, 0x08), 'm': (4, 0x10), 'x': (2, 0x80),
}

labels = {}
for line in open(os.path.join(ROOT, 'build/doom.lbl')):
    p = line.split()
    if len(p) >= 3:
        labels[p[2].lstrip('.')] = int(p[1], 16)


def name(a):
    best = None
    for n, v in labels.items():
        if v <= a and not n.startswith('__') and not n.startswith('@') and (best is None or v > best[1]):
            best = (n, v)
    return '%s+%d' % (best[0], a - best[1]) if best else hex(a)


def addr(s):
    if s in labels:
        return labels[s]
    m = re.match(r'([A-Za-z_]\w*)\+(\d+)$', s)
    if m:
        return labels[m.group(1)] + int(m.group(2))
    return int(s, 16) if s.startswith('$') is False and re.match(r'^[0-9a-fA-F]{4}$', s) else int(s.lstrip('$'), 16)


class Mon:
    """native monitor on a pty; the game stops at dbg_hook after every frame"""
    def __init__(self, args):
        import pty
        self.m, sl = pty.openpty()
        import termios
        attr = termios.tcgetattr(sl)
        attr[3] &= ~termios.ECHO
        termios.tcsetattr(sl, termios.TCSANOW, attr)
        self.p = subprocess.Popen(args, cwd=ROOT, stdin=sl, stdout=sl, stderr=open(os.path.join(ROOT, 'build/vice.log'), 'w'))
        self.buf = b''
        while 'BREAK' not in self.read_prompt(120):
            pass

    def read_prompt(self, tmo=30):
        import select
        t0 = time.time()
        while time.time() - t0 < tmo:
            r, _, _ = select.select([self.m], [], [], 0.5)
            if r:
                self.buf += os.read(self.m, 65536)
                m = re.search(rb'\(C:\$[0-9a-f]{4}\) $', self.buf)
                if m:
                    out = self.buf
                    self.buf = b''
                    return out.decode(errors='replace')
        raise TimeoutError(self.buf[-300:])

    def cmd(self, c, tmo=30):
        os.write(self.m, (c + '\n').encode())
        return self.read_prompt(tmo)

    def go(self, tmo=120):
        """continue until the next stop at dbg_hook"""
        return self.cmd('x', tmo)

    def peek(self, a, n):
        o = self.cmd('m %04x %04x' % (a, a + n - 1))
        b = []
        for line in o.splitlines():
            m = re.match(r'>C:([0-9a-f]{4})\s+((?:[0-9a-f]{2}\s+)+)', line.strip())
            if m:
                b += [int(x, 16) for x in m.group(2).split()]
        return b[:n]

    def poke(self, a, vals):
        self.cmd('> %04x ' % a + ' '.join('%02x' % v for v in vals))


def read_objs(mon):
    import struct
    n = struct.unpack('<H', bytes(mon.peek(labels['next_obj'], 2)))[0]
    out = []
    for i in range(1, n):
        mon.poke(labels['dbg_obj'], [i & 255, i >> 8])
        mon.go()
        r = bytes(mon.peek(labels['SSB'], 128))
        if r[0] != 1:
            continue
        x, y, z = struct.unpack('<iii', r[5:17])
        out.append(dict(id=i, type=r[57], x=x / 65536, y=y / 65536, z=z / 65536, hp=struct.unpack('<i', r[53:57])[0],
                        flags=struct.unpack('<I', r[49:53])[0], state=struct.unpack('<H', r[58:60])[0],
                        target=struct.unpack('<H', r[77:79])[0]))
    return out


def wait_idle(mon):
    for _ in range(600):
        mon.go()
        if mon.peek(labels['act_kind'], 1)[0] == 0 and mon.peek(labels['need_draw'], 1)[0] == 0:
            return


def main():
    mc = os.path.join(ROOT, 'build/drive.mon')
    open(mc, 'w').write('break %04x\nbreak %04x\n' % (labels['dbg_hook'], labels['timer_init']))
    args = ['xvfb-run', '-a', 'x64sc', '-default', '-silent', '-nativemonitor', '-kernal', ROMS + '/kernal_generic.rom',
            '-basic', ROMS + '/basic_generic.rom', '-chargen', ROMS + '/chargen_openroms.rom',
            '-reu', '-reusize', '16384', '-reuimage', 'build/doom.reu', '-autostartprgmode', '1',
            '-autostart', 'build/doom.prg', '-warp', '-sounddev', 'dummy', '-moncommands', mc]
    mon = Mon(args)
    mon.poke(labels['title_auto'], [int(os.environ.get('SKILL', '3'))])
    mon.cmd('del 2')
    held = [0] * 8
    joyv = 0
    lines = open(sys.argv[1]).read().splitlines() if len(sys.argv) > 1 else sys.stdin.read().splitlines()
    inject = labels['inject']
    joyinj = labels['joyinj']
    try:
        for line in lines:
            line = line.split('#')[0].strip()
            if not line:
                continue
            w = line.split()
            c = w[0]
            if c == 'wait':             # frames
                for _ in range(int(w[1])):
                    mon.go()
            elif c in ('key', 'release'):
                held = [0] * 8
                for k in w[1:]:
                    col, bit = KEYS[k]
                    held[col] |= bit
                mon.poke(inject, held)
            elif c == 'joy':
                mon.poke(joyinj, [int(w[1])])
            elif c == 'tap':
                held = [0] * 8
                for k in w[1:]:
                    col, bit = KEYS[k]
                    held[col] |= bit
                mon.poke(inject, held)
                for _ in range(200):
                    mon.go()
                    if mon.peek(labels['act_kind'], 1)[0] != 0:
                        break
                held = [0] * 8
                mon.poke(inject, held)
            elif c == 'idle':
                for _ in range(600):
                    mon.go()
                    if mon.peek(labels['act_kind'], 1)[0] == 0 and mon.peek(labels['need_draw'], 1)[0] == 0:
                        break
            elif c == 'shot':
                # let the VIC draw two whole frames first
                mon.cmd('warp off')
                o = mon.cmd('break %04x' % labels['irq_tick'])
                bp = re.search(r'BREAK: (\d+)', o).group(1)
                for _ in range(4):
                    mon.go()
                mon.cmd('del %s' % bp)
                mon.cmd('screenshot "%s" 2' % os.path.abspath(w[1]))
                mon.cmd('warp on')
                print('shot', w[1])
            elif c == 'peek':
                a = addr(w[1])
                print(w[1], ' '.join('%02x' % v for v in mon.peek(a, int(w[2]) if len(w) > 2 else 1)))
            elif c == 'poke':
                mon.poke(addr(w[1]), [int(x, 0) for x in w[2:]])
            elif c == 'mon':
                print(mon.cmd(' '.join(w[1:])))
            elif c == 'prof':
                if w[1] == 'on':
                    mon.cmd('prof on')
                else:
                    mon.cmd('prof off')
                    o = mon.cmd('prof flat %s' % (w[2] if len(w) > 2 else '40'))
                    for l in o.splitlines():
                        m = re.match(r'\s*(\d+)\s+([\d.]+%)\s+(\d+)\s+([\d.]+%)\s+([0-9a-f]{4})', l)
                        if m:
                            print('%10s %7s %10s %7s %s' % (m.group(1), m.group(2), m.group(3), m.group(4), name(int(m.group(5), 16))))
            elif c in ('face', 'aim'):  # face map point X Y / object N (test hooks)
                import math, struct
                if c == 'aim':
                    i = int(w[1])
                    mon.poke(labels['dbg_obj'], [i & 255, i >> 8])
                    mon.go()
                    r = bytes(mon.peek(labels['SSB'], 128))
                    ox, oy = struct.unpack('<ii', r[5:13])
                    w = ['face', str(ox / 65536.0), str(oy / 65536.0)]
                b = mon.peek(labels['rv_x'], 8)
                px, py = struct.unpack('<ii', bytes(b))
                px /= 65536.0
                py /= 65536.0
                a = math.atan2(float(w[2]) - py, float(w[1]) - px)
                bam = int(round(a / (2 * math.pi) * 4294967296.0)) & 0xffffffff
                mon.poke(labels['dbg_face'], list(struct.pack('<I', bam)))
                mon.poke(labels['dbg_face_on'], [1])
                print('face from (%d,%d) angle %.1f' % (px, py, math.degrees(a)))
            elif c == 'objs':          # list the objects (test hook dbg_obj)
                import struct
                n = struct.unpack('<H', bytes(mon.peek(labels['next_obj'], 2)))[0]
                for i in range(1, n):
                    mon.poke(labels['dbg_obj'], [i & 255, i >> 8])
                    mon.go()
                    r = bytes(mon.peek(labels['SSB'], 128))
                    if r[0] != 1:
                        continue
                    x, y, z = struct.unpack('<iii', r[5:17])
                    hp = struct.unpack('<i', r[53:57])[0]
                    fl = struct.unpack('<I', r[49:53])[0]
                    st, tics = struct.unpack('<Hh', r[58:62])
                    tgt = struct.unpack('<H', r[77:79])[0]
                    if len(w) > 1 and r[57] not in [int(v) for v in w[1:]]:
                        continue
                    print('obj %3d type %3d at %6.0f %6.0f %5.0f hp %4d state %4d tics %3d flags %08x target %d' % (
                        i, r[57], x / 65536, y / 65536, z / 65536, hp, st, tics, fl, tgt))
            elif c == 'until':         # run until LABEL is executed
                o = mon.cmd('break %04x' % addr(w[1]))
                bp = re.search(r'BREAK: (\d+)', o).group(1)
                for _ in range(int(w[2]) if len(w) > 2 else 2000):
                    o = mon.go()
                    if re.search(r'\(Stop on\s+exec %04x\)' % addr(w[1]), o, re.I):
                        break
                mon.cmd('del %s' % bp)
                print('until', w[1])
            elif c == 'reu':           # reu ADDR (hex) N<=128: print REU bytes
                a = int(w[1], 16)
                mon.poke(labels['dbg_reu'], [a & 255, (a >> 8) & 255, a >> 16, 1])
                mon.go()
                print('reu', w[1], ' '.join('%02x' % v for v in mon.peek(labels['SSB'], int(w[2]))))
            elif c == 'sightlog':      # compare the logged sight checks with tools/sightpy.py
                import struct, importlib.util
                spec = importlib.util.spec_from_file_location('sightpy', os.path.join(ROOT, 'tools/sightpy.py'))
                sys.argv[1:2] = [w[1] if len(w) > 1 else 'MAP01']
                sp = importlib.util.module_from_spec(spec)
                src = open(os.path.join(ROOT, 'tools/sightpy.py')).read().split("if __name__")[0]
                exec(compile(src, 'sightpy', 'exec'), sp.__dict__)
                cnt = struct.unpack('<H', bytes(mon.peek(labels['sl_cnt'], 2)))[0]
                first = max(0, cnt - 512)
                bad = 0
                i = first
                while i < cnt:
                    a = 0x880000 + 32 * (i % 512)
                    mon.poke(labels['dbg_reu'], [a & 255, (a >> 8) & 255, a >> 16, 1])
                    mon.go()
                    blk = bytes(mon.peek(labels['SSB'], 128))
                    for k in range(4):
                        if i >= cnt:
                            break
                        r = blk[32 * k:32 * k + 32]
                        zst, top, bot, t2x, t2y, sx, sy = struct.unpack('<7i', r[:28])
                        res = r[31] & 1
                        ref, why = sp.check_key(sx, sy, zst, top, bot, t2x, t2y)
                        if bool(ref) != bool(res):
                            bad += 1
                            print('MISMATCH #%d c64 %d ref %d %s from (%.2f,%.2f) to (%.2f,%.2f) z %.1f win %.1f..%.1f' % (
                                i, res, ref, why, sx / 65536, sy / 65536, t2x / 65536, t2y / 65536, zst / 65536, bot / 65536, top / 65536))
                        i += 1
                print('sightlog: %d checks, %d mismatches' % (cnt - first, bad))
            elif c == 'sighttest':     # sighttest MAP N: random keys through sight_key_test
                import struct, random
                src = open(os.path.join(ROOT, 'tools/sightpy.py')).read().split("if __name__")[0]
                sys.argv[1:2] = [w[1]]
                sp = {}
                exec(compile(src, 'sightpy', 'exec'), sp)
                xs = [v[0] for v in sp['vs']]; ys = [v[1] for v in sp['vs']]
                rnd = random.Random(int(w[3]) if len(w) > 3 else 1)
                bad = 0
                for t in range(int(w[2])):
                    k = [rnd.randint(min(xs), max(xs)), rnd.randint(min(ys), max(ys))]
                    k2 = [rnd.randint(min(xs), max(xs)), rnd.randint(min(ys), max(ys))]
                    if t % 3 == 0:     # whole units
                        k = [v & ~0xffff for v in k]; k2 = [v & ~0xffff for v in k2]
                    zst = rnd.randint(-200, 200) << 16
                    bot = rnd.randint(-300, 100) << 16
                    top = bot + (56 << 16)
                    key = struct.pack('<7i', zst, top, bot, k2[0], k2[1], k[0], k[1])
                    mon.poke(labels['sg_zst'], list(key))
                    mon.poke(labels['sl_req'], [1])
                    mon.go()
                    res = mon.peek(labels['sl_res'], 1)[0]
                    ref, why = sp['check_key'](k[0], k[1], zst, top, bot, k2[0], k2[1])
                    if bool(ref) != bool(res):
                        bad += 1
                        if bad < 15:
                            print('MISMATCH c64 %d ref %d %s from (%.2f,%.2f) to (%.2f,%.2f) z %.1f win %.1f..%.1f' % (
                                res, ref, why, k[0] / 65536, k[1] / 65536, k2[0] / 65536, k2[1] / 65536, zst / 65536, bot / 65536, top / 65536))
                print('sighttest: %s mismatches of %s' % (bad, w[2]))
            elif c == 'sightone':      # sightone x1 y1 x2 y2 zst bot top: trace one key, list line tests
                import struct
                v = [int(float(x) * 65536) for x in w[1:8]]
                key = struct.pack('<7i', v[4], v[6], v[5], v[2], v[3], v[0], v[1])
                mon.poke(labels['sg_zst'], list(key))
                mon.poke(labels['sl_req'], [1])
                o = mon.cmd('break %04x' % labels['sg_dbg1'])
                bp = re.search(r'BREAK: (\d+)', o).group(1)
                for _ in range(3000):
                    o = mon.go()
                    if not re.search(r'exec %04x' % labels['sg_dbg1'], o, re.I):
                        break
                    r = mon.cmd('r')
                    sr = bytes(mon.peek(labels['SR'], 16))
                    pm = re.search(r'NV-BDIZC.*\n.*?([01]{8})', r)
                    c = pm.group(1)[-1] if pm else '?'
                    x1, y1, dx, dy, pas, _, fr, bk, ln = struct.unpack('<hhhhBBhhH', sr)
                    print('line %4d (%d,%d)+(%d,%d) pass %d cross %s' % (ln, x1, y1, dx, dy, pas, c))
                mon.cmd('del %s' % bp)
                print('result', mon.peek(labels['sl_res'], 1)[0])
            elif c == 'fight':         # fight N: aim at the nearest awake monster and fire, N turns
                import math, struct
                for t in range(int(w[1])):
                    ob = read_objs(mon)
                    pl = [o for o in ob if o['type'] == 0][0]
                    mons = [o for o in ob if o['flags'] & 0x400000 and o['hp'] > 0 and o['target'] == pl['id']]
                    if not mons:
                        print('fight: no awake monster')
                        break
                    m = min(mons, key=lambda o: (o['x'] - pl['x']) ** 2 + (o['y'] - pl['y']) ** 2)
                    a = math.atan2(m['y'] - pl['y'], m['x'] - pl['x'])
                    bam = int(round(a / (2 * math.pi) * 4294967296.0)) & 0xffffffff
                    mon.poke(labels['dbg_face'], list(struct.pack('<I', bam)))
                    mon.poke(labels['dbg_face_on'], [1])
                    wait_idle(mon)
                    col, bit = KEYS['f']
                    held = [0] * 8; held[col] |= bit
                    mon.poke(inject, held)
                    for _ in range(200):
                        mon.go()
                        if mon.peek(labels['act_kind'], 1)[0] != 0:
                            break
                    mon.poke(inject, [0] * 8)
                    wait_idle(mon)
                    hp = struct.unpack('<i', bytes(mon.peek(labels['pl_health'], 4)))[0]
                    print('fight %d: player hp %d at (%.0f,%.0f), shot at %d (%s hp %d, dist %.0f), kills %d' % (
                        t, hp, pl['x'], pl['y'], m['id'], m['type'], m['hp'], math.hypot(m['x'] - pl['x'], m['y'] - pl['y']),
                        mon.peek(labels['pl_killcount'], 1)[0]))
                    if hp <= 0:
                        break
            elif c == 'tele':          # tele X Y: put the player there (test hook, P_TeleportMove)
                import struct
                mon.poke(labels['dbg_tele'], list(struct.pack('<ii', int(float(w[1]) * 65536), int(float(w[2]) * 65536))))
                mon.poke(labels['dbg_tele_on'], [1])
                print('tele', w[1], w[2])
            elif c == 'warp':          # warp N: load map N (test: gamemap + reload)
                mon.poke(labels['gamemap'], [int(w[1])])
                mon.poke(labels['gameaction'], [2])
                print('warp', w[1])
            elif c == 'clock':
                o = mon.cmd('r')
                m = re.search(r'\n\.;[0-9a-f]{4}.*?(\d+)\s*$', o, re.M)
                cyc = int(o.strip().splitlines()[-2].split()[-1])
                print('clock %d cycles = %.2f s' % (cyc, cyc / 985248.0))
            elif c == 'quit':
                break
            sys.stdout.flush()
    finally:
        try:
            mon.cmd('quit')
        except Exception:
            pass
        time.sleep(0.5)
        mon.p.kill()


main()
