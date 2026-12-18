"""Reference traces written directly from the spec (chapter 05 §1, §7-§10 and the slide rule of §6), on plain Python
integers, independent of the network's trace service. Gives the first crossing that stops the trace."""
import struct
from ref_sight import s32, fixmul, fixdiv, intercept

SLIDE, AIM, SHOOT, USE = 0, 1, 2, 3


def side_11(x, y, lx, ly, ldx, ldy):
    """§1.1 side of a map line: 0 front, 1 back"""
    if ldx == 0:
        if x <= lx:
            return 1 if ldy > 0 else 0
        return 1 if ldy < 0 else 0
    if ldy == 0:
        if y <= ly:
            return 1 if ldx < 0 else 0
        return 1 if ldx > 0 else 0
    left = fixmul(ldy >> 16, s32(x - lx))
    right = fixmul(s32(y - ly), ldx >> 16)
    return 0 if right < left else 1


def side_12(x, y, lx, ly, ldx, ldy):
    """§1.2 side of a trace"""
    if ldx == 0:
        if x <= lx:
            return 1 if ldy > 0 else 0
        return 1 if ldy < 0 else 0
    if ldy == 0:
        if y <= ly:
            return 1 if ldx < 0 else 0
        return 1 if ldx > 0 else 0
    dx, dy = s32(x - lx), s32(y - ly)
    if (ldy ^ ldx ^ dx ^ dy) & 0x80000000:
        return 1 if (ldy ^ dx) & 0x80000000 else 0
    left = fixmul(ldy >> 8, dx >> 8)
    right = fixmul(dy >> 8, ldx >> 8)
    return 0 if right < left else 1


class Blockmap:
    def __init__(self, wad, name):
        m = wad.num(name)
        b = wad.lump(m + 10)
        n = len(b) // 2
        a = struct.unpack_from('<%dh' % n, b, 0)
        self.ox, self.oy, self.w, self.h = a[0] << 16, a[1] << 16, a[2], a[3]
        self.cells = []
        for i in range(self.w * self.h):
            p = a[4 + i] & 0xFFFF
            lst = []
            while a[p] != -1:
                lst.append(a[p] & 0xFFFF)     # the leading 0 counts as line 0 (chapter 03)
                p += 1
            self.cells.append(lst)


def trace(md, bm, S, x1, y1, x2, y2, mode, who, shootz=0, rng=0, slope=0):
    """Returns (found, kind, id, frac, aimslope); kind 0 line, 1 object."""
    floor, ceil = S['sec_floor'], S['sec_ceil']
    if ((x1 - bm.ox) & ((128 << 16) - 1)) == 0:
        x1 = s32(x1 + 65536)
    if ((y1 - bm.oy) & ((128 << 16) - 1)) == 0:
        y1 = s32(y1 + 65536)
    tx, ty, tdx, tdy = x1, y1, s32(x2 - x1), s32(y2 - y1)
    X1, Y1, X2, Y2 = s32(x1 - bm.ox), s32(y1 - bm.oy), s32(x2 - bm.ox), s32(y2 - bm.oy)
    xt1, yt1, xt2, yt2 = X1 >> 23, Y1 >> 23, X2 >> 23, Y2 >> 23
    if xt2 > xt1:
        mxs, partial, ystep = 1, 65536 - ((X1 >> 7) & 0xFFFF), fixdiv(s32(Y2 - Y1), abs(s32(X2 - X1)))
    elif xt2 < xt1:
        mxs, partial, ystep = -1, (X1 >> 7) & 0xFFFF, fixdiv(s32(Y2 - Y1), abs(s32(X2 - X1)))
    else:
        mxs, partial, ystep = 0, 65536, 256 * 65536
    yint = s32((Y1 >> 7) + fixmul(partial, ystep))
    if yt2 > yt1:
        mys, partial, xstep = 1, 65536 - ((Y1 >> 7) & 0xFFFF), fixdiv(s32(X2 - X1), abs(s32(Y2 - Y1)))
    elif yt2 < yt1:
        mys, partial, xstep = -1, (Y1 >> 7) & 0xFFFF, fixdiv(s32(X2 - X1), abs(s32(Y2 - Y1)))
    else:
        mys, partial, xstep = 0, 65536, 256 * 65536
    xint = s32((X1 >> 7) + fixmul(partial, xstep))
    mx, my = xt1, yt1
    found = []          # (frac, kind, id)
    seen = set()
    used = S['mo_used']
    cellof = S['mo_cell']
    links = S['mo_link']
    big = tdx > 16 * 65536 or tdy > 16 * 65536 or tdx < -16 * 65536 or tdy < -16 * 65536
    for count in range(64):
        if 0 <= mx < bm.w and 0 <= my < bm.h:
            cell = my * bm.w + mx
            for li in bm.cells[cell]:
                if li in seen:
                    continue
                seen.add(li)
                a, b, flags, sp, tag, sd1, sd2 = md.lines[li]
                ax, ay = md.verts[a][0] << 16, md.verts[a][1] << 16
                bx, by = md.verts[b][0] << 16, md.verts[b][1] << 16
                ldx, ldy = s32(bx - ax), s32(by - ay)
                if big:
                    s1, s2 = side_12(ax, ay, tx, ty, tdx, tdy), side_12(bx, by, tx, ty, tdx, tdy)
                else:
                    s1, s2 = side_11(tx, ty, ax, ay, ldx, ldy), side_11(s32(tx + tdx), s32(ty + tdy), ax, ay, ldx, ldy)
                if s1 == s2:
                    continue
                fr = intercept(tx, ty, tdx, tdy, ax, ay, ldx, ldy)
                if fr < 0:
                    continue
                found.append((fr, 0, li))
            if mode in (AIM, SHOOT):
                objs = [i for i in range(len(used)) if used[i] and cellof[i] == cell]
                objs.sort(key=lambda i: -int(links[i]))       # most recently linked first
                pos = ((tdx ^ tdy) & 0x80000000) == 0 and tdx != tdy
                for i in objs:
                    x, y, r = int(S['mo_x'][i]), int(S['mo_y'][i]), int(S['mo_radius'][i])
                    if pos:
                        c1x, c1y, c2x, c2y = s32(x - r), s32(y + r), s32(x + r), s32(y - r)
                    else:
                        c1x, c1y, c2x, c2y = s32(x - r), s32(y - r), s32(x + r), s32(y + r)
                    if side_12(c1x, c1y, tx, ty, tdx, tdy) == side_12(c2x, c2y, tx, ty, tdx, tdy):
                        continue
                    fr = intercept(tx, ty, tdx, tdy, c1x, c1y, s32(c2x - c1x), s32(c2y - c1y))
                    if fr < 0:
                        continue
                    found.append((fr, 1, i))
        if mx == xt2 and my == yt2:
            break
        if (yint >> 16) == my:
            yint = s32(yint + ystep)
            mx += mxs
        elif (xint >> 16) == mx:
            xint = s32(xint + xstep)
            my += mys
    # hand over by rising fraction, ties in order of finding
    order = sorted(range(len(found)), key=lambda k: (found[k][0], k))
    bot, top = -40960, 40960
    wz, wh = (int(S['mo_z'][who]), int(S['mo_height'][who])) if who >= 0 else (0, 0)
    wx, wy = (int(S['mo_x'][who]), int(S['mo_y'][who])) if who >= 0 else (0, 0)
    for k in order:
        fr, kind, i = found[k]
        if fr > 65536:
            break
        if kind == 0:
            a, b, flags, sp, tag, sd1, sd2 = md.lines[i]
            twos = bool(flags & 4)
            hasb = sd2 != -1
            if hasb:
                fs, bs = md.sides[sd1], md.sides[sd2]
                ff, fc, bf, bc = int(floor[fs]), int(ceil[fs]), int(floor[bs]), int(ceil[bs])
                otop, obot = min(fc, bc), max(ff, bf)
            if mode == USE:
                if sp == 0:
                    if not hasb or otop - obot <= 0:
                        return (1, 0, i, fr, 0)
                    continue
                return (1, 0, i, fr, 0)
            if mode == SLIDE:
                ax, ay = md.verts[a][0] << 16, md.verts[a][1] << 16
                bx, by = md.verts[b][0] << 16, md.verts[b][1] << 16
                if not twos:
                    if side_11(wx, wy, ax, ay, s32(bx - ax), s32(by - ay)):
                        continue
                    return (1, 0, i, fr, 0)
                orng = (otop - obot) if hasb else 0
                if orng < wh or otop - wz < wh or obot - wz > 24 * 65536:
                    return (1, 0, i, fr, 0)
                continue
            dist = fixmul(rng, fr)
            if mode == SHOOT:
                if not twos:
                    return (1, 0, i, fr, 0)
                if ff != bf and fixdiv(s32(obot - shootz), dist) > slope:
                    return (1, 0, i, fr, 0)
                if fc != bc and fixdiv(s32(otop - shootz), dist) < slope:
                    return (1, 0, i, fr, 0)
                continue
            # AIM
            if not twos or obot >= otop:
                return (1, 0, i, fr, 0)
            if ff != bf:
                sl = fixdiv(s32(obot - shootz), dist)
                if sl > bot:
                    bot = sl
            if fc != bc:
                sl = fixdiv(s32(otop - shootz), dist)
                if sl < top:
                    top = sl
            if top <= bot:
                return (1, 0, i, fr, 0)
            continue
        # an object
        if i == who or not (int(S['mo_flags'][i]) & 4):
            continue
        dist = fixmul(rng, fr)
        tz, th = int(S['mo_z'][i]), int(S['mo_height'][i])
        tts = fixdiv(s32(tz + th - shootz), dist)
        tbs = fixdiv(s32(tz - shootz), dist)
        if mode == SHOOT:
            if tts < slope or tbs > slope:
                continue
            return (1, 1, i, fr, 0)
        if tts < bot or tbs > top:
            continue
        tts, tbs = min(tts, top), max(tbs, bot)
        s = tts + tbs
        return (1, 1, i, fr, int(s / 2))
    return (0, 0, 0, 0, 0)
