! Damage, surrender, being covered, items, paint splats (chapter 07 §4-§7, VARIANT §2-§6).
  ! ------------------------------------------------------------------ paint
  ! side: 1 yours, 2 theirs. p: the player (0 to 3) who gets the points, or -1
  subroutine splat(x, y, r, side, p)
    integer, intent(in) :: x, y, r, side, p
    integer :: i, j, i1, i2, j1, j2, c1, c2, d1, d2, a, b, k, l, nc, cand(4000)
    integer(int64) :: rr, dx, dy, ll, rl, bl, tl, cx, cy
    i1 = max(pgx, shifta(x - r*FU, 20)); i2 = min(pgx + pgw - 1, shifta(x + r*FU, 20))
    j1 = max(pgy, shifta(y - r*FU, 20)); j2 = min(pgy + pgh - 1, shifta(y + r*FU, 20))
    if (i1 > i2 .or. j1 > j2) return
    ! lines that can be in the way
    nc = 0; splatcount = splatcount + 1
    ll = int(x, int64) - r*65536_int64; rl = int(x, int64) + r*65536_int64; bl = int(y, int64) - r*65536_int64; tl = int(y, int64) + r*65536_int64
    c1 = max(0, shifta(x - r*FU, 23) - lcx); c2 = min(lcw - 1, shifta(x + r*FU, 23) - lcx)
    d1 = max(0, shifta(y - r*FU, 23) - lcy); d2 = min(lch - 1, shifta(y + r*FU, 23) - lcy)
    do b = d1, d2
      do a = c1, c2
        do k = lcstart(b*lcw + a), lcstart(b*lcw + a + 1) - 1
          l = lclist(k)
          if (splatmark(l) == splatcount) cycle
          splatmark(l) = splatcount
          if (ln(l)%left > rl .or. ln(l)%right < ll .or. ln(l)%bottom > tl .or. ln(l)%top < bl) cycle
          if (.not. waylocked(l)) cycle
          if (nc < size(cand)) then; nc = nc + 1; cand(nc) = l; end if
        end do
      end do
    end do
    rr = (r*65536_int64)**2
    do j = j1, j2
      cy = (j*16_int64 + 8)*65536; dy = cy - y
      do i = i1, i2
        if (.not. inside(i - pgx, j - pgy)) cycle
        if (paint(i - pgx, j - pgy) == side) cycle
        cx = (i*16_int64 + 8)*65536; dx = cx - x
        if (dx*dx + dy*dy > rr) cycle
        do k = 1, nc
          if (waycross(x, y, int(cx), int(cy), cand(k))) exit
        end do
        if (k <= nc) cycle
        if (paint(i - pgx, j - pgy) == 1) nyours = nyours - 1
        if (paint(i - pgx, j - pgy) == 2) ntheirs = ntheirs - 1
        paint(i - pgx, j - pgy) = int(side, int8)
        if (side == 2) then; ntheirs = ntheirs + 1; cycle; end if
        nyours = nyours + 1
        if (p >= 0 .and. edition /= ED_SHAREWARE) then
          if (pl(p)%meter < 100) then
            pl(p)%points = pl(p)%points + 1
            if (pl(p)%points == 40) then
              pl(p)%points = 0; pl(p)%meter = pl(p)%meter + 1
              if (pl(p)%meter == 100) call setmsg(p, 'STORM READY')
            end if
          end if
        end if
      end do
    end do
    paintserial = paintserial + 1
  end subroutine splat
  pure logical function waylocked(l)                       ! paint doesn't get through this line now
    integer, intent(in) :: l
    waylocked = ln(l)%bsec < 0
    if (.not. waylocked) waylocked = min(sc(ln(l)%fsec)%ch, sc(ln(l)%bsec)%ch) <= max(sc(ln(l)%fsec)%fh, sc(ln(l)%bsec)%fh)
  end function waylocked
  pure logical function waycross(x1, y1, x2, y2, l)        ! the way from 1 to 2 crosses the line, exactly
    integer, intent(in) :: x1, y1, x2, y2, l
    integer(int64) :: wx, wy, c1, c2, lx, ly
    wx = int(x2, int64) - x1; wy = int(y2, int64) - y1
    c1 = wx*(int(ln(l)%y1, int64) - y1) - wy*(int(ln(l)%x1, int64) - x1)
    c2 = wx*(int(ln(l)%y2, int64) - y1) - wy*(int(ln(l)%x2, int64) - x1)
    waycross = .false.
    if ((c1 > 0) .eqv. (c2 > 0)) return
    lx = int(ln(l)%x2, int64)/65536 - int(ln(l)%x1, int64)/65536; ly = int(ln(l)%y2, int64)/65536 - int(ln(l)%y1, int64)/65536
    c1 = lx*(int(y1, int64) - ln(l)%y1) - ly*(int(x1, int64) - ln(l)%x1)
    c2 = lx*(int(y2, int64) - ln(l)%y1) - ly*(int(x2, int64) - ln(l)%x1)
    waycross = (c1 > 0) .neqv. (c2 > 0)
  end function waycross
  subroutine blowsplat(p, r)                               ! 40 units in front of the player
    integer, intent(in) :: p, r
    integer :: x, y, l, m
    m = pl(p)%mo
    x = mo(m)%x + fmul(40*FU, fcos(mo(m)%angle)); y = mo(m)%y + fmul(40*FU, fsin(mo(m)%angle))
    do l = 0, nln-1
      if (ln(l)%left > max(x, mo(m)%x) .or. ln(l)%right < min(x, mo(m)%x) .or. ln(l)%bottom > max(y, mo(m)%y) .or. ln(l)%top < min(y, mo(m)%y)) cycle
      if (.not. waylocked(l)) cycle
      if (waycross(mo(m)%x, mo(m)%y, x, y, l)) then; x = mo(m)%x; y = mo(m)%y; exit; end if
    end do
    call splat(x, y, r, 1, p)
  end subroutine blowsplat
  ! ---- splats on walls, only for the eye
  subroutine add_decal(l, s0, x, y, z, r, col)
    integer, intent(in) :: l, s0, x, y, z, r, col
    integer :: s, f, b, part, u, v
    real :: len
    s = s0; f = merge(ln(l)%fsec, ln(l)%bsec, s == 0); b = merge(ln(l)%bsec, ln(l)%fsec, s == 0)
    if (f < 0) return
    part = 0; v = z - sc(f)%fh
    if (b >= 0) then
      if (z >= sc(b)%ch) then
        part = 1; v = z - sc(b)%ch
      else if (z <= sc(b)%fh) then
        part = 2; v = z - sc(b)%fh
      else
        return
      end if
    end if
    len = hypot(real(ln(l)%dx), real(ln(l)%dy)); if (len < 1.) return
    if (s == 0) then
      u = int((real(x - ln(l)%x1)*real(ln(l)%dx) + real(y - ln(l)%y1)*real(ln(l)%dy))/len)
    else
      u = int((real(x - ln(l)%x2)*real(-ln(l)%dx) + real(y - ln(l)%y2)*real(-ln(l)%dy))/len)
    end if
    call put_decal(ln(l)%side(s), part, u, v, r, col, iand(ieor(shifta(x, 12)*73 + shifta(y, 11)*151, shifta(z, 13)*37) + gametic*7, 1023))
    ! near an end it goes on over the next wall, if that one goes on in much the same direction
    if (u < r*FU) call goon(merge(ln(l)%v1, ln(l)%v2, s == 0), .true.)
    if (len - u < r*FU) call goon(merge(ln(l)%v2, ln(l)%v1, s == 0), .false.)
  contains
    subroutine goon(vtx, before)
      integer, intent(in) :: vtx
      logical, intent(in) :: before
      integer :: k, l2, s2, b2
      real :: dx1, dy1, dx2, dy2, len2
      dx1 = real(ln(l)%dx)/len; dy1 = real(ln(l)%dy)/len; if (s == 1) then; dx1 = -dx1; dy1 = -dy1; end if
      do k = sc(f)%first, sc(f)%first + sc(f)%nlines - 1
        l2 = linebuf(k); if (l2 == l) cycle
        do s2 = 0, 1
          if (merge(ln(l2)%fsec, ln(l2)%bsec, s2 == 0) /= f .or. ln(l2)%side(s2) < 0) cycle
          if (before .and. merge(ln(l2)%v2, ln(l2)%v1, s2 == 0) /= vtx) cycle
          if (.not. before .and. merge(ln(l2)%v1, ln(l2)%v2, s2 == 0) /= vtx) cycle
          b2 = merge(ln(l2)%bsec, ln(l2)%fsec, s2 == 0)
          if ((b < 0) .neqv. (b2 < 0)) cycle
          if (b >= 0) then; if (b2 /= b) cycle; end if
          len2 = hypot(real(ln(l2)%dx), real(ln(l2)%dy)); if (len2 < 1.) cycle
          dx2 = real(ln(l2)%dx)/len2; dy2 = real(ln(l2)%dy)/len2; if (s2 == 1) then; dx2 = -dx2; dy2 = -dy2; end if
          if (dx1*dx2 + dy1*dy2 < -0.1) cycle
          call put_decal(ln(l2)%side(s2), part, merge(int(len2) + u, u - int(len), before), v, r, col, dec(decpos)%seed); return
        end do
      end do
    end subroutine goon
  end subroutine add_decal
  subroutine put_decal(side, part, u, v, r, col, seed)
    integer, intent(in) :: side, part, u, v, r, col, seed
    integer :: d, e
    decpos = mod(decpos, MAXDECAL) + 1; d = decpos
    if (dec(d)%side >= 0) then                             ! the oldest one goes
      e = dechead(dec(d)%side)
      if (e == d) then
        dechead(dec(d)%side) = dec(d)%next
      else
        do while (e /= 0)
          if (dec(e)%next == d) then; dec(e)%next = dec(d)%next; exit; end if
          e = dec(e)%next
        end do
      end if
    end if
    dec(d)%side = side; dec(d)%part = part; dec(d)%u = u; dec(d)%v = v; dec(d)%r = r; dec(d)%col = col; dec(d)%seed = seed
    ! the newest ones are drawn last, so they go to the end of the list
    dec(d)%next = 0; e = dechead(side)
    if (e == 0) then
      dechead(side) = d
    else
      do while (dec(e)%next /= 0); e = dec(e)%next; end do
      dec(e)%next = d
    end if
  end subroutine put_decal
  subroutine decal_ahead(m, r, col)                        ! the wall that a shot hits with its next step
    integer, intent(in) :: m, r, col
    real(real64) :: x, y, dx, dy, len, d, t, tb, s, ax, ay, ex, ey
    integer :: l, lb, z, sb
    logical :: solid
    x = mo(m)%x; y = mo(m)%y; dx = mo(m)%momx; dy = mo(m)%momy; len = hypot(dx, dy)
    if (len < 1) return
    dx = dx/len; dy = dy/len; tb = 64*65536.d0; lb = -1; sb = 0
    z = mo(m)%z + mo(m)%height/2
    x = x - dx*16*65536; y = y - dy*16*65536
    do l = 0, nln-1
      ax = ln(l)%x1; ay = ln(l)%y1; ex = ln(l)%dx; ey = ln(l)%dy
      if (ln(l)%right < mo(m)%x - 96*FU .or. ln(l)%left > mo(m)%x + 96*FU .or. ln(l)%top < mo(m)%y - 96*FU .or. ln(l)%bottom > mo(m)%y + 96*FU) cycle
      d = dx*ey - dy*ex; if (abs(d) < 1.d-3) cycle
      t = ((ax - x)*ey - (ay - y)*ex)/d; s = ((ax - x)*dy - (ay - y)*dx)/d
      if (t < 0 .or. t > tb .or. s < 0 .or. s > 1) cycle
      solid = ln(l)%bsec < 0
      if (.not. solid) solid = z >= min(sc(ln(l)%fsec)%ch, sc(ln(l)%bsec)%ch) .or. z <= max(sc(ln(l)%fsec)%fh, sc(ln(l)%bsec)%fh)
      if (.not. solid) cycle
      tb = t; lb = l; sb = lineside(int(x), int(y), l)
    end do
    if (lb >= 0) call add_decal(lb, sb, int(x + dx*tb), int(y + dy*tb), z, r, col)
  end subroutine decal_ahead
  ! ------------------------------------------------------------------ damage
  recursive subroutine damage(m, cause, att, dmg0)
    integer, intent(in) :: m, cause, att, dmg0             ! cause and att 0: none
    integer :: dmg, p, an, th, saved, q
    associate (t => mo(m))
      p = t%player - 1
      if (p >= 0) then
        if (pl(p)%mo /= m) return                          ! extra bodies can't be hurt (VARIANT §6)
      end if
      if (iand(t%flags, MF_shootable) == 0) return
      if (t%health <= 0) return
      if (iand(t%flags, MF_charging) /= 0) then; t%momx = 0; t%momy = 0; t%momz = 0; end if
      dmg = dmg0
      if (p >= 0 .and. gskill == 0) dmg = shifta(dmg, 1)
      if (cause /= 0 .and. iand(t%flags, MF_no_clipping) == 0) then
        q = -1; if (att /= 0) q = mo(att)%player - 1
        if (q >= 0) then; if (pl(q)%ready /= 7) q = -1; end if
        if (q < 0) then
          an = pt2ang(mo(cause)%x, mo(cause)%y, t%x, t%y)
          th = dmg*(FU/8)*100/ti_mass(t%typ)
          if (dmg < 40 .and. dmg > t%health .and. t%z - mo(cause)%z > 64*FU) then
            if (iand(p_rnd(), 1) /= 0) then; an = an + ANG180; th = th*4; end if
          end if
          t%momx = t%momx + fmul(th, fcos(an)); t%momy = t%momy + fmul(th, fsin(an))
        end if
      end if
      if (p >= 0) then
        associate (u => pl(p))
          if (sc(t%sec)%special == 11 .and. dmg >= t%health) dmg = t%health - 1
          if (dmg < 1000 .and. (iand(u%cheats, 2) /= 0 .or. u%power(0) /= 0)) return
          if (u%protect /= 0) return                       ! VARIANT §6
          if (u%armorcl /= 0) then
            if (u%armorcl == 1) then; saved = dmg/3; else; saved = dmg/2; end if
            if (u%armor <= saved) then; saved = u%armor; u%armorcl = 0; end if
            u%armor = u%armor - saved; dmg = dmg - saved
          end if
          u%health = max(0, u%health - dmg)
          u%attacker = att
          u%dmgcount = min(100, u%dmgcount + dmg)
          if (u%health == 0) then; call cover(p, att); return; end if
        end associate
      end if
      t%health = t%health - dmg
      if (t%health <= 0) then
        if (ismonster(t%typ)) then; call surrender(m, att); else; call kill(m, att); end if
        return
      end if
      if (p_rnd() < ti_painch(t%typ) .and. iand(t%flags, MF_charging) == 0) then
        t%flags = ior(t%flags, MF_just_hurt)
        call setstate(m, ti_pain(t%typ))
      end if
      t%reaction = 0
      if ((t%threshold == 0 .or. t%typ == MT_arch_vile) .and. att /= 0 .and. (att /= m .or. version < V_15)) then
        if (mo(att)%typ /= MT_arch_vile) then
          t%target = att; t%threshold = 100
          if (t%state == ti_spawn(t%typ) .and. ti_see(t%typ) /= 0) call setstate(m, ti_see(t%typ))
        end if
      end if
    end associate
  end subroutine damage
  subroutine credit(m, att)                                ! chapter 07 §7 step 2
    integer, intent(in) :: m, att
    integer :: p
    p = -1; if (att /= 0) p = mo(att)%player - 1
    if (p >= 0) then
      if (iand(mo(m)%flags, MF_counts_as_kill) /= 0) pl(p)%kills = pl(p)%kills + 1
      if (mo(m)%player /= 0) pl(p)%frags(mo(m)%player - 1) = pl(p)%frags(mo(m)%player - 1) + 1
    else if (.not. netgame .and. iand(mo(m)%flags, MF_counts_as_kill) /= 0) then
      pl(0)%kills = pl(0)%kills + 1
    end if
  end subroutine credit
  subroutine dropitem(m)
    integer, intent(in) :: m
    integer :: i, n
    select case (mo(m)%typ)
    case (MT_zombieman, MT_SS_soldier); i = MT_clip
    case (MT_shotgun_guy); i = MT_shotgun_pickup
    case (MT_chaingunner); i = MT_chaingun_pickup
    case default; return
    end select
    if (version == V_CHEX) return
    n = spawnmobj(mo(m)%x, mo(m)%y, ONFLOOR, i)
    mo(n)%flags = ior(mo(n)%flags, MF_dropped)
  end subroutine dropitem
  recursive subroutine surrender(m, att)                   ! VARIANT §4.1
    integer, intent(in) :: m, att
    integer :: s, p
    associate (t => mo(m))
      t%health = 0
      t%flags = iand(t%flags, not(MF_solid + MF_shootable + MF_floats + MF_charging + MF_no_gravity + MF_shadowed))
      t%flags = ior(t%flags, MF_crosses_ledges + MF_surrendered)
      t%momx = 0; t%momy = 0; t%target = 0
      call credit(m, att)
      s = ti_pain(t%typ)
      t%state = s; t%tics = -1; t%sprite = st_sprite(s); t%frame = st_frame(s)
      if (ti_painsnd(t%typ) /= 0) call snd_mo(m, ti_painsnd(t%typ))
      p = -1; if (att /= 0) p = mo(att)%player - 1
      if (p >= 0) call splat(t%x, t%y, 64, 1, merge(-1, p, stormdmg))
      call dropitem(m)
      select case (t%typ)
      case (MT_mancubus, MT_baron, MT_spider_mastermind, MT_arachnotron, MT_cyberdemon); call bossdeath(m)
      case (MT_Commander_Keen); call keendie(m)
      end select
    end associate
  end subroutine surrender
  recursive subroutine kill(m, att)                        ! chapter 07 §7, for what isn't a monster and isn't a player
    integer, intent(in) :: m, att
    associate (t => mo(m))
      t%flags = iand(t%flags, not(MF_shootable + MF_floats + MF_charging + MF_no_gravity))
      t%flags = ior(t%flags, MF_corpse + MF_crosses_ledges)
      t%height = shifta(t%height, 2)
      call credit(m, att)
      if (t%typ == MT_barrel) then
        t%pcol = 2; if (t%target /= 0) then; if (mo(t%target)%player /= 0) t%pcol = 1; end if
      end if
      if (t%health < -ti_health(t%typ) .and. ti_gib(t%typ) /= 0) then
        call setstate(m, ti_gib(t%typ))
      else
        call setstate(m, ti_death(t%typ))
      end if
      call shorten(m)
    end associate
  end subroutine kill
  recursive subroutine cover(p, att)                       ! VARIANT §6
    integer, intent(in) :: p, att
    integer :: m, q, i, e(5), s(12), sline
    logical :: ok
    m = pl(p)%mo
    q = -1; if (att /= 0) q = mo(att)%player - 1
    if (q >= 0) pl(q)%frags(p) = pl(q)%frags(p) + 1
    if (att == 0) pl(p)%frags(p) = pl(p)%frags(p) + 1
    pl(p)%protect = 105
    call splat(mo(m)%x, mo(m)%y, 96, 2, -1)
    pl(p)%health = 100; pl(p)%ammo(0) = pl(p)%maxammo(0)
    mo(m)%health = 100; mo(m)%target = 0
    s = [tmthing, tmflags, tmx, tmy, tmtop, tmbottom, tmleft, tmright, tmfloorz, tmceilz, tmdropoffz, numspec]; sline = ceilingline
    e = pstart(:, p)
    if (deathmatch /= 0 .and. ndm > 0) then
      do i = 1, 20
        e = dmstart(:, mod(p_rnd(), ndm) + 1)
        if (checkpos(m, shiftl(e(1), 16), shiftl(e(2), 16))) exit
      end do
    end if
    ok = teleportto(m, shiftl(e(1), 16), shiftl(e(2), 16), entryangle(e(3)))
    tmthing = s(1); tmflags = s(2); tmx = s(3); tmy = s(4); tmtop = s(5); tmbottom = s(6); tmleft = s(7); tmright = s(8)
    tmfloorz = s(9); tmceilz = s(10); tmdropoffz = s(11); numspec = s(12); ceilingline = sline
    call splat(mo(m)%x, mo(m)%y, 64, 1, -1)
    pl(p)%covered = pl(p)%covered + 1
    coverfx(p) = gametic + 1
  end subroutine cover
  ! ------------------------------------------------------------------ items
  logical function givepaint(p, n)
    integer, intent(in) :: p, n
    givepaint = pl(p)%ammo(0) /= pl(p)%maxammo(0)
    if (givepaint) pl(p)%ammo(0) = min(pl(p)%maxammo(0), pl(p)%ammo(0) + n)
  end function givepaint
  logical function giveweapon(p, w, dropped)
    integer, intent(in) :: p, w
    logical, intent(in) :: dropped
    logical :: r
    associate (q => pl(p))
      if (netgame .and. deathmatch /= 2 .and. .not. dropped) then
        giveweapon = .false.
        if (q%own(w)) return
        q%bonus = q%bonus + 6; q%own(w) = .true.
        r = givepaint(p, 40)
        q%pend = w
        if (p == lplayer) call snd_none(SFX_wpnup)
        return
      end if
      r = givepaint(p, merge(20, 40, dropped))
      giveweapon = r .or. .not. q%own(w)
      if (.not. q%own(w)) then; q%own(w) = .true.; q%pend = w; end if
    end associate
  end function giveweapon
  logical function givehealth(p, n)
    integer, intent(in) :: p, n
    givehealth = pl(p)%health < 100
    if (.not. givehealth) return
    pl(p)%health = min(100, pl(p)%health + n); mo(pl(p)%mo)%health = pl(p)%health
  end function givehealth
  logical function givearmor(p, c)
    integer, intent(in) :: p, c
    givearmor = pl(p)%armor < 100*c
    if (givearmor) then; pl(p)%armorcl = c; pl(p)%armor = 100*c; end if
  end function givearmor
  logical function givepower(p, w)
    integer, intent(in) :: p, w
    logical :: r
    givepower = .true.
    select case (w)
    case (0); pl(p)%power(0) = 1050
    case (2); pl(p)%power(2) = 2100; mo(pl(p)%mo)%flags = ior(mo(pl(p)%mo)%flags, MF_shadowed)
    case (5); pl(p)%power(5) = 4200
    case (3); pl(p)%power(3) = 2100
    case (1); r = givehealth(p, 100); pl(p)%power(1) = 1
    case default
      givepower = pl(p)%power(w) == 0; if (givepower) pl(p)%power(w) = 1
    end select
  end function givepower
  recursive subroutine touchitem(t, m)
    integer, intent(in) :: t, m
    integer :: d, p, snd
    logical :: dr, r
    d = mo(t)%z - mo(m)%z
    if (d > mo(m)%height .or. d < -8*FU) return
    if (mo(m)%health <= 0) return
    p = mo(m)%player - 1; if (p < 0) return
    snd = SFX_itemup; dr = iand(mo(t)%flags, MF_dropped) /= 0
    associate (q => pl(p))
      select case (mo(t)%sprite)
      case (SPR_ARM1); if (.not. givearmor(p, 1)) return; call setmsg(p, text('pickup green armor'))
      case (SPR_ARM2); if (.not. givearmor(p, 2)) return; call setmsg(p, text('pickup blue armor'))
      case (SPR_BON1)
        q%health = min(200, q%health + 1); mo(q%mo)%health = q%health; call setmsg(p, text('pickup health bonus'))
      case (SPR_BON2)
        q%armor = min(200, q%armor + 1); if (q%armorcl == 0) q%armorcl = 1
        call setmsg(p, text('pickup armor bonus'))
      case (SPR_SOUL)
        q%health = min(200, q%health + 100); mo(q%mo)%health = q%health; call setmsg(p, text('pickup soulsphere')); snd = SFX_getpow
      case (SPR_MEGA)
        if (edition /= ED_DOOM2) return
        q%health = 200; mo(q%mo)%health = 200; r = givearmor(p, 2); call setmsg(p, text('pickup megasphere')); snd = SFX_getpow
      case (SPR_BKEY); if (key(0, 'pickup blue keycard')) return
      case (SPR_YKEY); if (key(1, 'pickup yellow keycard')) return
      case (SPR_RKEY); if (key(2, 'pickup red keycard')) return
      case (SPR_BSKU); if (key(3, 'pickup blue skull key')) return
      case (SPR_YSKU); if (key(4, 'pickup yellow skull key')) return
      case (SPR_RSKU); if (key(5, 'pickup red skull key')) return
      case (SPR_STIM); if (.not. givehealth(p, 10)) return; call setmsg(p, text('pickup stimpack'))
      case (SPR_MEDI)
        if (.not. givehealth(p, 25)) return
        if (q%health < 25) then; call setmsg(p, text('pickup medikit when badly hurt')); else; call setmsg(p, text('pickup medikit')); end if
      case (SPR_PINV); if (.not. givepower(p, 0)) return; call setmsg(p, text('pickup invulnerability')); snd = SFX_getpow
      case (SPR_PSTR)
        if (.not. givepower(p, 1)) return
        call setmsg(p, text('pickup berserk pack')); if (q%ready /= 0) q%pend = 0
        snd = SFX_getpow
      case (SPR_PINS); if (.not. givepower(p, 2)) return; call setmsg(p, text('pickup partial invisibility')); snd = SFX_getpow
      case (SPR_SUIT); if (.not. givepower(p, 3)) return; call setmsg(p, text('pickup radiation suit')); snd = SFX_getpow
      case (SPR_PMAP); if (.not. givepower(p, 4)) return; call setmsg(p, text('pickup computer map')); snd = SFX_getpow
      case (SPR_PVIS); if (.not. givepower(p, 5)) return; call setmsg(p, text('pickup light visor')); snd = SFX_getpow
      case (SPR_CLIP); if (.not. givepaint(p, merge(10, 20, dr))) return; call setmsg(p, text('pickup clip'))
      case (SPR_AMMO); if (.not. givepaint(p, 80)) return; call setmsg(p, text('pickup box of bullets'))
      case (SPR_ROCK); if (.not. givepaint(p, merge(10, 20, dr))) return; call setmsg(p, text('pickup rocket'))
      case (SPR_BROK); if (.not. givepaint(p, 80)) return; call setmsg(p, text('pickup box of rockets'))
      case (SPR_CELL); if (.not. givepaint(p, merge(10, 20, dr))) return; call setmsg(p, text('pickup energy cell'))
      case (SPR_CELP); if (.not. givepaint(p, 80)) return; call setmsg(p, text('pickup cell pack'))
      case (SPR_SHEL); if (.not. givepaint(p, merge(10, 20, dr))) return; call setmsg(p, text('pickup shells'))
      case (SPR_SBOX); if (.not. givepaint(p, 80)) return; call setmsg(p, text('pickup box of shells'))
      case (SPR_BPAK)
        if (.not. q%backpack) then; q%maxammo = q%maxammo*2; q%backpack = .true.; end if
        q%ammo(0) = q%maxammo(0); call setmsg(p, text('pickup backpack'))
      case (SPR_BFUG)
        if (edition == ED_SHAREWARE .or. q%meter == 100) return
        q%meter = 100; q%own(6) = .true.; call setmsg(p, text('pickup BFG')); snd = SFX_wpnup
      case (SPR_MGUN); if (.not. giveweapon(p, 3, dr)) return; call setmsg(p, text('pickup chaingun')); snd = SFX_wpnup
      case (SPR_CSAW); if (.not. giveweapon(p, 7, .false.)) return; call setmsg(p, text('pickup chainsaw')); snd = SFX_wpnup
      case (SPR_LAUN); if (.not. giveweapon(p, 4, .false.)) return; call setmsg(p, text('pickup rocket launcher')); snd = SFX_wpnup
      case (SPR_PLAS); if (.not. giveweapon(p, 5, .false.)) return; call setmsg(p, text('pickup plasma rifle')); snd = SFX_wpnup
      case (SPR_SHOT); if (.not. giveweapon(p, 2, dr)) return; call setmsg(p, text('pickup shotgun')); snd = SFX_wpnup
      case (SPR_SGN2); if (.not. giveweapon(p, 8, dr)) return; call setmsg(p, text('pickup super shotgun')); snd = SFX_wpnup
      case default; call fatal('P_SpecialThing: Unknown gettable thing')
      end select
      if (iand(mo(t)%flags, MF_counts_as_item) /= 0) q%items = q%items + 1
      call removemobj(t)
      q%bonus = q%bonus + 6
      if (p == lplayer) call snd_none(snd)
    end associate
  contains
    logical function key(k, s)                             ! true: that is all
      integer, intent(in) :: k
      character(len=*), intent(in) :: s
      if (.not. pl(p)%key(k)) then
        call setmsg(p, text(s)); pl(p)%bonus = 6; pl(p)%key(k) = .true.
      end if
      key = netgame
    end function key
  end subroutine touchitem
