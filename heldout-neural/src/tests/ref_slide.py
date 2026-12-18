"""Reference for the player's wall slide (chapter 05 §6) with the move attempt of §4, built on the other references.
Positions only: side effects of a move (items, crossed lines with specials) make the case unsupported."""
import json, os
from ref_sight import s32, fixmul
from ref_trace import side_11, trace, SLIDE
from ref_cp import first_object, check_lines, FLAGBIT

DATA = os.path.expanduser('~/spec/data')
SINE = json.load(open(os.path.join(DATA, 'sine.json')))['data']
ATAN = json.load(open(os.path.join(DATA, 'arctangent.json')))['data']
FU = 65536


class Unsupported(Exception):
    pass


def u32(x):
    return x & 0xFFFFFFFF


def point_to_angle(dx, dy):
    """chapter 02 §5, from (0, 0) to (dx, dy)"""
    dx, dy = s32(dx), s32(dy)
    if dx == 0 and dy == 0:
        return 0

    def part(short, long_):
        short, long_ = short & 0xFFFFFFFF, long_ & 0xFFFFFFFF
        if long_ < 512:
            return ATAN[2048]
        return ATAN[min(((short * 8) & 0xFFFFFFFF) // (long_ >> 8), 2048)]
    ax, ay = abs(dx), abs(dy)
    if dx >= 0:
        if dy >= 0:
            return part(ay, ax) if ax > ay else u32(0x40000000 - 1 - part(ax, ay))
        return u32(-part(ay, ax)) if ax > ay else u32(0xC0000000 + part(ax, ay))
    if dy >= 0:
        return u32(0x80000000 - 1 - part(ay, ax)) if ax > ay else u32(0x40000000 + part(ax, ay))
    return u32(0x80000000 + part(ay, ax)) if ax > ay else u32(0xC0000000 - 1 - part(ax, ay))


def approx_dist(dx, dy):
    ax, ay = abs(s32(dx)), abs(s32(dy))
    return s32(ax + ay - (min(ax, ay) >> 1))


class Mover:
    """the player's body with its own position; the rest is read from the state S"""
    def __init__(self, md, bm, S, thing, T):
        self.md, self.bm, self.S, self.thing, self.T = md, bm, S, thing, T
        g = lambda k: int(S['mo_' + k][thing])
        self.x, self.y, self.z, self.h, self.r = g('x'), g('y'), g('z'), g('height'), g('radius')
        self.momx, self.momy = g('momx'), g('momy')
        self.flags = g('flags')

    def fl(self, name):
        return (self.flags >> FLAGBIT[name]) & 1

    def trymove(self, x, y):
        """§4.1 and §4.2; True if it moved"""
        S = self.S
        sx, sy = S['mo_x'][self.thing], S['mo_y'][self.thing]
        S['mo_x'][self.thing], S['mo_y'][self.thing] = self.x, self.y
        try:
            ob = first_object(self.bm, S, self.thing, x, y, self.T)
        finally:
            S['mo_x'][self.thing], S['mo_y'][self.thing] = sx, sy
        if ob is not None:
            if ob[1] != 1:
                raise Unsupported('object effect %r' % (ob,))
            return False
        tmf, tmc, tmd, cl, blocked, spec = check_lines(self.md, self.bm, S, self.thing, x, y)
        if blocked:
            return False
        if not self.fl('no clipping'):
            if tmc - tmf < self.h:
                return False
            tele = self.fl('teleporting')
            if not tele and tmc - self.z < self.h:
                return False
            if not tele and tmf - self.z > 24 * FU:
                return False
            if not (self.fl('crosses ledges') or self.fl('floats')) and tmf - tmd > 24 * FU:
                return False
        md = self.md
        for li in spec:
            a, b = md.lines[li][0], md.lines[li][1]
            ax, ay = md.verts[a][0] << 16, md.verts[a][1] << 16
            ldx, ldy = s32((md.verts[b][0] << 16) - ax), s32((md.verts[b][1] << 16) - ay)
            if side_11(x, y, ax, ay, ldx, ldy) != side_11(self.x, self.y, ax, ay, ldx, ldy):
                raise Unsupported('crosses line %d' % li)
        self.x, self.y = x, y
        return True


def slide(md, bm, S, thing, T):
    """returns (x, y, momx, momy) after the slide"""
    m = Mover(md, bm, S, thing, T)

    def stairstep():
        if not m.trymove(m.x, s32(m.y + m.momy)):
            m.trymove(s32(m.x + m.momx), m.y)

    tries = 0
    while True:
        tries += 1
        if tries == 3:
            stairstep()
            break
        lead_x = s32(m.x + m.r) if m.momx > 0 else s32(m.x - m.r)
        trail_x = s32(m.x - m.r) if m.momx > 0 else s32(m.x + m.r)
        lead_y = s32(m.y + m.r) if m.momy > 0 else s32(m.y - m.r)
        trail_y = s32(m.y - m.r) if m.momy > 0 else s32(m.y + m.r)
        best = None
        S['mo_x'][thing], S['mo_y'][thing] = m.x, m.y     # the trace reads the center for one-sided walls
        for sx, sy in ((lead_x, lead_y), (trail_x, lead_y), (lead_x, trail_y)):
            found, kind, li, fr, _ = trace(md, bm, S, sx, sy, s32(sx + m.momx), s32(sy + m.momy), SLIDE, thing)
            if found and (best is None or fr < best[0]):
                best = (fr, li)
        if best is None:
            stairstep()
            break
        frac, li = best
        res = frac - 0x800
        if res > 0:
            if not m.trymove(s32(m.x + fixmul(m.momx, res)), s32(m.y + fixmul(m.momy, res))):
                stairstep()
                break
        rem = FU - frac
        if rem <= 0:
            break
        rx, ry = fixmul(m.momx, rem), fixmul(m.momy, rem)
        a, b = md.lines[li][0], md.lines[li][1]
        ax, ay = md.verts[a][0] << 16, md.verts[a][1] << 16
        ldx, ldy = s32((md.verts[b][0] << 16) - ax), s32((md.verts[b][1] << 16) - ay)
        if ldy == 0:
            ry = 0
        elif ldx == 0:
            rx = 0
        else:
            wall = point_to_angle(ldx, ldy)
            if side_11(m.x, m.y, ax, ay, ldx, ldy) == 1:
                wall = u32(wall + 0x80000000)
            turn = u32(point_to_angle(rx, ry) - wall)
            if turn > 0x80000000:
                turn = u32(turn + 0x80000000)
            ln = fixmul(approx_dist(rx, ry), SINE[(turn >> 19) + 2048])
            rx, ry = fixmul(ln, SINE[(wall >> 19) + 2048]), fixmul(ln, SINE[wall >> 19])
        m.momx, m.momy = rx, ry
        if m.trymove(s32(m.x + rx), s32(m.y + ry)):
            break
    return m.x, m.y, m.momx, m.momy
