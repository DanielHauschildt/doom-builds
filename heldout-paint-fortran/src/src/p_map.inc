! Movement, collision, traces, shots, blasts, crushing, sight (chapter 05).
  ! ------------------------------------------------------------------ linking
  subroutine unlink_mo(m)
    integer, intent(in) :: m
    integer :: bx, by
    associate (t => mo(m))
      if (iand(t%flags, MF_not_in_sector_list) == 0) then
        if (t%snext /= 0) mo(t%snext)%sprev = t%sprev
        if (t%sprev /= 0) then; mo(t%sprev)%snext = t%snext; else; sc(t%sec)%things = t%snext; end if
      end if
      if (iand(t%flags, MF_not_in_blockmap) == 0) then
        if (t%bnext /= 0) mo(t%bnext)%bprev = t%bprev
        if (t%bprev /= 0) then
          mo(t%bprev)%bnext = t%bnext
        else
          bx = shifta(t%x - bmox, 23); by = shifta(t%y - bmoy, 23)
          if (bx >= 0 .and. bx < bmw .and. by >= 0 .and. by < bmh) then
            if (by*bmw + bx <= ubound(blinks, 1)) blinks(by*bmw + bx) = t%bnext
          end if
        end if
      end if
    end associate
  end subroutine unlink_mo
  subroutine link_mo(m)
    integer, intent(in) :: m
    integer :: bx, by, c
    associate (t => mo(m))
      t%sub = subat(t%x, t%y); t%sec = ss(t%sub)%sec
      if (iand(t%flags, MF_not_in_sector_list) == 0) then
        t%sprev = 0; t%snext = sc(t%sec)%things
        if (t%snext /= 0) mo(t%snext)%sprev = m
        sc(t%sec)%things = m
      end if
      if (iand(t%flags, MF_not_in_blockmap) == 0) then
        bx = shifta(t%x - bmox, 23); by = shifta(t%y - bmoy, 23); c = -1
        if (bx >= 0 .and. bx < bmw .and. by >= 0 .and. by < bmh) c = by*bmw + bx
        if (c > ubound(blinks, 1)) c = -1
        t%bprev = 0; t%bnext = 0
        if (c >= 0) then
          t%bnext = blinks(c)
          if (t%bnext /= 0) mo(t%bnext)%bprev = m
          blinks(c) = m
        end if
      end if
    end associate
  end subroutine link_mo
  ! ------------------------------------------------------------------ sides and openings
  pure integer function lineside(x, y, l)                  ! P_PointOnLineSide
    integer, intent(in) :: x, y, l
    integer :: a, b
    associate (n => ln(l))
      if (n%dx == 0) then
        if (x <= n%x1) then; lineside = merge(1, 0, n%dy > 0); else; lineside = merge(1, 0, n%dy < 0); end if
      else if (n%dy == 0) then
        if (y <= n%y1) then; lineside = merge(1, 0, n%dx < 0); else; lineside = merge(1, 0, n%dx > 0); end if
      else
        a = fmul(shifta(n%dy, 16), x - n%x1); b = fmul(y - n%y1, shifta(n%dx, 16))
        lineside = merge(0, 1, b < a)
      end if
    end associate
  end function lineside
  pure integer function traceside(x, y, lx, ly, ldx, ldy)  ! P_PointOnDivlineSide
    integer, intent(in) :: x, y, lx, ly, ldx, ldy
    integer :: dx, dy, a, b
    if (ldx == 0) then
      if (x <= lx) then; traceside = merge(1, 0, ldy > 0); else; traceside = merge(1, 0, ldy < 0); end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then; traceside = merge(1, 0, ldx < 0); else; traceside = merge(1, 0, ldx > 0); end if
      return
    end if
    dx = x - lx; dy = y - ly
    if (ieor(ieor(ldy, ldx), ieor(dx, dy)) < 0) then
      traceside = merge(1, 0, ieor(ldy, dx) < 0); return
    end if
    a = fmul(shifta(ldy, 8), shifta(dx, 8)); b = fmul(shifta(dy, 8), shifta(ldx, 8))
    traceside = merge(0, 1, b < a)
  end function traceside
  pure integer function boxside(t, b, l, r, n)             ! the side of a square, or -1 if it is on both
    integer, intent(in) :: t, b, l, r, n
    integer :: p1, p2
    select case (ln(n)%slope)
    case (0)
      p1 = merge(1, 0, t > ln(n)%y1); p2 = merge(1, 0, b > ln(n)%y1)
      if (ln(n)%dx < 0) then; p1 = ieor(p1, 1); p2 = ieor(p2, 1); end if
    case (1)
      p1 = merge(1, 0, r < ln(n)%x1); p2 = merge(1, 0, l < ln(n)%x1)
      if (ln(n)%dy < 0) then; p1 = ieor(p1, 1); p2 = ieor(p2, 1); end if
    case (2)
      p1 = lineside(l, t, n); p2 = lineside(r, b, n)
    case default
      p1 = lineside(r, t, n); p2 = lineside(l, b, n)
    end select
    boxside = merge(p1, -1, p1 == p2)
  end function boxside
  pure integer function crossfrac(tx, ty, tdx, tdy, lx, ly, ldx, ldy)
    integer, intent(in) :: tx, ty, tdx, tdy, lx, ly, ldx, ldy
    integer :: den, num
    den = fmul(shifta(ldy, 8), tdx) - fmul(shifta(ldx, 8), tdy)
    crossfrac = 0
    if (den == 0) return
    num = fmul(shifta(lx - tx, 8), ldy) + fmul(shifta(ty - ly, 8), ldx)
    crossfrac = fdiv(num, den)
  end function crossfrac
  subroutine opening(l)
    integer, intent(in) :: l
    if (ln(l)%side(1) == -1) then; openrange = 0; return; end if
    associate (f => sc(ln(l)%fsec), b => sc(ln(l)%bsec))
      opentop = min(f%ch, b%ch)
      if (f%fh > b%fh) then; openbottom = f%fh; lowfloor = b%fh; else; openbottom = b%fh; lowfloor = f%fh; end if
    end associate
    openrange = opentop - openbottom
  end subroutine opening
  ! place of the line list of a cell in the blockmap
  pure integer function cellstart(bx, by)
    integer, intent(in) :: bx, by
    integer :: k
    cellstart = -1
    if (bx < 0 .or. bx >= bmw .or. by < 0 .or. by >= bmh) return
    k = 4 + by*bmw + bx
    if (k > ubound(bmap, 1)) return
    cellstart = iand(bmap(k), 65535)
    if (cellstart > ubound(bmap, 1)) cellstart = -1
  end function cellstart
  pure integer function cellthing(bx, by)
    integer, intent(in) :: bx, by
    cellthing = 0
    if (bx < 0 .or. bx >= bmw .or. by < 0 .or. by >= bmh) return
    if (by*bmw + bx <= ubound(blinks, 1)) cellthing = blinks(by*bmw + bx)
  end function cellthing
  ! ------------------------------------------------------------------ position check
  recursive logical function checkpos(m, x, y)
    integer, intent(in) :: m, x, y
    integer :: bx, by, x1, x2, y1, y2, t, s, k
    tmthing = m; tmflags = mo(m)%flags; tmx = x; tmy = y
    tmtop = y + mo(m)%radius; tmbottom = y - mo(m)%radius; tmright = x + mo(m)%radius; tmleft = x - mo(m)%radius
    s = secat(x, y); ceilingline = -1
    tmfloorz = sc(s)%fh; tmdropoffz = tmfloorz; tmceilz = sc(s)%ch
    validcount = validcount + 1; numspec = 0
    checkpos = .true.
    if (iand(tmflags, MF_no_clipping) /= 0) return
    x1 = shifta(tmleft - bmox - 32*FU, 23); x2 = shifta(tmright - bmox + 32*FU, 23)
    y1 = shifta(tmbottom - bmoy - 32*FU, 23); y2 = shifta(tmtop - bmoy + 32*FU, 23)
    checkpos = .false.
    do bx = x1, x2
      do by = y1, y2
        t = cellthing(bx, by)
        do while (t /= 0)
          if (.not. touchthing(t)) return
          t = mo(t)%bnext
        end do
      end do
    end do
    x1 = shifta(tmleft - bmox, 23); x2 = shifta(tmright - bmox, 23)
    y1 = shifta(tmbottom - bmoy, 23); y2 = shifta(tmtop - bmoy, 23)
    do bx = x1, x2
      do by = y1, y2
        k = cellstart(bx, by); if (k < 0) cycle
        do while (bmap(k) /= -1)
          t = iand(bmap(k), 65535)
          if (t < nln) then
            if (ln(t)%valid /= validcount) then
              ln(t)%valid = validcount
              if (.not. touchline(t)) return
            end if
          end if
          k = k + 1; if (k > ubound(bmap, 1)) exit
        end do
      end do
    end do
    checkpos = .true.
  end function checkpos
  logical function touchline(l)                            ! false: it blocks
    integer, intent(in) :: l
    integer :: v
    touchline = .true.
    associate (n => ln(l))
      if (tmright <= n%left .or. tmleft >= n%right .or. tmtop <= n%bottom .or. tmbottom >= n%top) return
      if (boxside(tmtop, tmbottom, tmleft, tmright, l) /= -1) return
      touchline = .false.
      if (n%bsec < 0) return
      if (iand(mo(tmthing)%flags, MF_missile) == 0) then
        if (iand(n%flags, 1) /= 0) return
        if (mo(tmthing)%player == 0 .and. iand(n%flags, 2) /= 0) return
      end if
      touchline = .true.
      call opening(l)
      if (opentop < tmceilz) then; tmceilz = opentop; ceilingline = l; end if
      if (openbottom > tmfloorz) tmfloorz = openbottom
      if (lowfloor < tmdropoffz) tmdropoffz = lowfloor
      if (n%special /= 0) then
        numspec = numspec + 1; spechit(numspec) = l
        if (numspec > 8) then
          v = int(z'01C09C98') + 62*l
          select case (numspec)
          case (9); tmtop = v
          case (10); tmbottom = v
          case (11); tmleft = v
          case (12); tmright = v
          case (13); crushchange = .true.
          case (14); nofit = .false.
          end select
        end if
      end if
    end associate
  end function touchline
  recursive logical function touchthing(t)                 ! false: it blocks
    integer, intent(in) :: t
    integer :: d, m, dmg
    logical :: solid
    touchthing = .true.
    if (iand(mo(t)%flags, MF_solid + MF_pickup + MF_shootable) == 0) return
    m = tmthing
    d = mo(t)%radius + mo(m)%radius
    if (abs(mo(t)%x - tmx) >= d .or. abs(mo(t)%y - tmy) >= d) return
    if (t == m) return
    if (iand(mo(m)%flags, MF_charging) /= 0) then
      dmg = (mod(p_rnd(), 8) + 1)*ti_damage(mo(m)%typ)
      call splat(mo(t)%x, mo(t)%y, 32, 2, -1)
      call damage(t, m, m, dmg)
      m = tmthing
      mo(m)%flags = iand(mo(m)%flags, not(MF_charging)); mo(m)%momx = 0; mo(m)%momy = 0; mo(m)%momz = 0
      call setstate(m, ti_spawn(mo(m)%typ))
      touchthing = .false.; return
    end if
    if (iand(mo(m)%flags, MF_missile) /= 0) then
      if (mo(m)%z > mo(t)%z + mo(t)%height) return
      if (mo(m)%z + mo(m)%height < mo(t)%z) return
      if (mo(m)%target /= 0) then
        associate (o => mo(mo(m)%target))
          if (o%typ == mo(t)%typ .or. (o%typ == MT_baron .and. mo(t)%typ == MT_hell_knight) .or. (o%typ == MT_hell_knight .and. mo(t)%typ == MT_baron)) then
            if (t == mo(m)%target) return
            if (mo(t)%typ /= MT_player) then; touchthing = .false.; return; end if
          end if
        end associate
      end if
      if (iand(mo(t)%flags, MF_shootable) == 0) then
        touchthing = iand(mo(t)%flags, MF_solid) == 0; return
      end if
      dmg = (mod(p_rnd(), 8) + 1)*ti_damage(mo(m)%typ)
      stormdmg = mo(m)%typ == MT_BFG_shot
      call damage(t, m, mo(m)%target, dmg)
      stormdmg = .false.
      touchthing = .false.; return
    end if
    if (iand(mo(t)%flags, MF_pickup) /= 0) then
      solid = iand(mo(t)%flags, MF_solid) /= 0
      if (iand(tmflags, MF_picks_up_items) /= 0) call touchitem(t, m)
      touchthing = .not. solid; return
    end if
    touchthing = iand(mo(t)%flags, MF_solid) == 0
    if (.not. touchthing .and. mo(t)%player /= 0 .and. mo(m)%player /= 0) then
      ! two bodies of players that overlap at the start of a move don't block each other (VARIANT §6)
      if (abs(mo(t)%x - mo(m)%x) < d .and. abs(mo(t)%y - mo(m)%y) < d) touchthing = .true.
    end if
  end function touchthing
  ! ------------------------------------------------------------------ moving
  recursive logical function trymove(m, x, y)
    integer, intent(in) :: m, x, y
    integer :: ox, oy, l, s, os
    trymove = .false.; floatok = .false.
    if (.not. checkpos(m, x, y)) return
    associate (t => mo(m))
      if (iand(t%flags, MF_no_clipping) == 0) then
        if (tmceilz - tmfloorz < t%height) return
        floatok = .true.
        if (iand(t%flags, MF_teleporting) == 0) then
          if (tmceilz - t%z < t%height) return
          if (tmfloorz - t%z > 24*FU) return
        end if
        if (iand(t%flags, MF_crosses_ledges + MF_floats) == 0 .and. tmfloorz - tmdropoffz > 24*FU) return
      end if
      call unlink_mo(m)
      ox = t%x; oy = t%y; t%floorz = tmfloorz; t%ceilz = tmceilz; t%x = x; t%y = y
      call link_mo(m)
      if (iand(t%flags, MF_teleporting + MF_no_clipping) == 0) then
        do
          numspec = numspec - 1
          if (numspec < 0) exit
          l = spechit(numspec + 1)
          s = lineside(t%x, t%y, l); os = lineside(ox, oy, l)
          if (s /= os) then
            if (ln(l)%special /= 0) call crossline(l, os, m)
          end if
        end do
      end if
    end associate
    trymove = .true.
  end function trymove
  recursive logical function teleportmove(m, x, y)
    integer, intent(in) :: m, x, y
    integer :: bx, by, x1, x2, y1, y2, t, s, d, px, py
    tmthing = m; tmflags = mo(m)%flags; tmx = x; tmy = y
    tmtop = y + mo(m)%radius; tmbottom = y - mo(m)%radius; tmright = x + mo(m)%radius; tmleft = x - mo(m)%radius
    s = secat(x, y); ceilingline = -1
    tmfloorz = sc(s)%fh; tmdropoffz = tmfloorz; tmceilz = sc(s)%ch
    validcount = validcount + 1; numspec = 0
    px = x; py = y
    x1 = shifta(tmleft - bmox - 32*FU, 23); x2 = shifta(tmright - bmox + 32*FU, 23)
    y1 = shifta(tmbottom - bmoy - 32*FU, 23); y2 = shifta(tmtop - bmoy + 32*FU, 23)
    teleportmove = .false.
    do bx = x1, x2
      do by = y1, y2
        t = cellthing(bx, by)
        do while (t /= 0)
          if (iand(mo(t)%flags, MF_shootable) /= 0) then
            d = mo(t)%radius + mo(m)%radius
            if (abs(mo(t)%x - px) < d .and. abs(mo(t)%y - py) < d .and. t /= m) then
              if (mo(m)%player == 0 .and. gmap /= 30) return
              call damage(t, m, m, 10000)
            end if
          end if
          t = mo(t)%bnext
        end do
      end do
    end do
    call unlink_mo(m)
    mo(m)%floorz = tmfloorz; mo(m)%ceilz = tmceilz; mo(m)%x = x; mo(m)%y = y
    call link_mo(m)
    teleportmove = .true.
  end function teleportmove
  ! ------------------------------------------------------------------ traces
  subroutine add_icpt(frac, isline, id)
    integer, intent(in) :: frac, id
    logical, intent(in) :: isline
    integer :: n, kind, lo, hi
    if (frac < 0) return
    if (icn >= size(ic_frac)) call fatal('too many crossings')
    icn = icn + 1; ic_frac(icn) = frac; ic_id(icn) = merge(id, -id, isline); ic_line(icn) = isline
    n = icn - icbase
    if (n < 131) return
    kind = merge(1, 0, isline); lo = shifta(shiftl(frac, 16), 16); hi = shifta(frac, 16)
    select case (n)
    case (131); openbottom = kind
    case (143); bulletslope = kind
    case (145); pstart(3, 0) = lo; pstart(4, 0) = hi; pstart(5, 0) = kind; pstart(1, 1) = 0
    case (146); pstart(4, 1) = lo; pstart(5, 1) = hi; pstart(1, 2) = kind; pstart(2, 2) = 0
    case (147); pstart(5, 2) = lo; pstart(1, 3) = hi; pstart(2, 3) = kind; pstart(3, 3) = 0
    case (148); bmw = kind
    case (149); bmox = frac; bmoy = kind
    case (150); bmh = frac
    end select
  end subroutine add_icpt
  ! who: 1 slide, 2 aim, 3 shoot, 4 use
  recursive subroutine pathtraverse(ax1, ay1, ax2, ay2, things, who)
    integer, intent(in) :: ax1, ay1, ax2, ay2, who
    logical, intent(in) :: things
    integer :: x1, y1, x2, y2, xt1, yt1, xt2, yt2, xs, ys, px, py, xstep, ystep, xi, yi, mx, my, c, k, l, t, base0, i, best, bf
    integer :: s1, s2, ex, ey, ex2, ey2
    logical :: far, go
    x1 = ax1; y1 = ay1; x2 = ax2; y2 = ay2
    validcount = validcount + 1
    base0 = icbase; icbase = icn
    if (iand(x1 - bmox, 128*FU - 1) == 0) x1 = x1 + FU
    if (iand(y1 - bmoy, 128*FU - 1) == 0) y1 = y1 + FU
    trx = x1; try = y1; trdx = x2 - x1; trdy = y2 - y1
    far = trdx > 16*FU .or. trdy > 16*FU .or. trdx < -16*FU .or. trdy < -16*FU
    x1 = x1 - bmox; y1 = y1 - bmoy; xt1 = shifta(x1, 23); yt1 = shifta(y1, 23)
    x2 = x2 - bmox; y2 = y2 - bmoy; xt2 = shifta(x2, 23); yt2 = shifta(y2, 23)
    if (xt2 > xt1) then
      xs = 1; px = FU - iand(shifta(x1, 7), FU - 1); ystep = fdiv(y2 - y1, abs(x2 - x1))
    else if (xt2 < xt1) then
      xs = -1; px = iand(shifta(x1, 7), FU - 1); ystep = fdiv(y2 - y1, abs(x2 - x1))
    else
      xs = 0; px = FU; ystep = 256*FU
    end if
    yi = shifta(y1, 7) + fmul(px, ystep)
    if (yt2 > yt1) then
      ys = 1; py = FU - iand(shifta(y1, 7), FU - 1); xstep = fdiv(x2 - x1, abs(y2 - y1))
    else if (yt2 < yt1) then
      ys = -1; py = iand(shifta(y1, 7), FU - 1); xstep = fdiv(x2 - x1, abs(y2 - y1))
    else
      ys = 0; py = FU; xstep = 256*FU
    end if
    xi = shifta(x1, 7) + fmul(py, xstep)
    mx = xt1; my = yt1
    do c = 1, 64
      k = cellstart(mx, my)
      if (k >= 0) then
        do while (bmap(k) /= -1)
          l = iand(bmap(k), 65535)
          if (l < nln) then
            if (ln(l)%valid /= validcount) then
              ln(l)%valid = validcount
              if (far) then
                s1 = traceside(ln(l)%x1, ln(l)%y1, trx, try, trdx, trdy); s2 = traceside(ln(l)%x2, ln(l)%y2, trx, try, trdx, trdy)
              else
                s1 = lineside(trx, try, l); s2 = lineside(trx + trdx, try + trdy, l)
              end if
              if (s1 /= s2) call add_icpt(crossfrac(trx, try, trdx, trdy, ln(l)%x1, ln(l)%y1, ln(l)%dx, ln(l)%dy), .true., l)
            end if
          end if
          k = k + 1; if (k > ubound(bmap, 1)) exit
        end do
      end if
      if (things) then
        t = cellthing(mx, my)
        do while (t /= 0)
          ex = mo(t)%x - mo(t)%radius; ex2 = mo(t)%x + mo(t)%radius
          if (ieor(trdx, trdy) > 0) then
            ey = mo(t)%y + mo(t)%radius; ey2 = mo(t)%y - mo(t)%radius
          else
            ey = mo(t)%y - mo(t)%radius; ey2 = mo(t)%y + mo(t)%radius
          end if
          if (traceside(ex, ey, trx, try, trdx, trdy) /= traceside(ex2, ey2, trx, try, trdx, trdy)) call add_icpt(crossfrac(trx, try, trdx, trdy, ex, ey, ex2 - ex, ey2 - ey), .false., t)
          t = mo(t)%bnext
        end do
      end if
      if (mx == xt2 .and. my == yt2) exit
      if (shifta(yi, 16) == my) then
        yi = yi + ystep; mx = mx + xs
      else if (shifta(xi, 16) == mx) then
        xi = xi + xstep; my = my + ys
      end if
    end do
    do i = icbase + 1, icn
      bf = MAXINT; best = 0
      do k = icbase + 1, icn
        if (ic_frac(k) < bf) then; bf = ic_frac(k); best = k; end if
      end do
      if (best == 0 .or. bf > FU) exit
      t = abs(ic_id(best))
      select case (who)
      case (1); go = tr_slide(t, bf)
      case (2); go = tr_aim(ic_line(best), t, bf)
      case (3); go = tr_shoot(ic_line(best), t, bf)
      case (5); go = tr_mark(ic_line(best), t, bf)
      case default; go = tr_use(t)
      end select
      if (.not. go) exit
      ic_frac(best) = MAXINT
    end do
    icn = icbase; icbase = base0
  end subroutine pathtraverse
  ! ------------------------------------------------------------------ sliding
  logical function tr_slide(l, frac)
    integer, intent(in) :: l, frac
    tr_slide = .true.
    associate (s => mo(slidemo))
      if (iand(ln(l)%flags, 4) == 0) then
        if (lineside(s%x, s%y, l) == 1) return
      else
        call opening(l)
        if (.not. (openrange < s%height .or. opentop - s%z < s%height .or. openbottom - s%z > 24*FU)) return
      end if
    end associate
    if (frac < bestslide) then; bestslide = frac; bestline = l; end if
    tr_slide = .false.
  end function tr_slide
  recursive subroutine slidemove(m)
    integer, intent(in) :: m
    integer :: leadx, leady, trailx, traily, hits, nf, mx, my, la, ma, da, len
    logical :: ok
    hits = 0; slidemo = m
    do
      hits = hits + 1
      if (hits == 3) then; call stairstep(); return; end if
      associate (s => mo(m))
        if (s%momx > 0) then; leadx = s%x + s%radius; trailx = s%x - s%radius; else; leadx = s%x - s%radius; trailx = s%x + s%radius; end if
        if (s%momy > 0) then; leady = s%y + s%radius; traily = s%y - s%radius; else; leady = s%y - s%radius; traily = s%y + s%radius; end if
        bestslide = FU + 1; bestline = -1
        call pathtraverse(leadx, leady, leadx + s%momx, leady + s%momy, .false., 1)
        call pathtraverse(trailx, leady, trailx + s%momx, leady + s%momy, .false., 1)
        call pathtraverse(leadx, traily, leadx + s%momx, traily + s%momy, .false., 1)
        if (bestslide == FU + 1) then; call stairstep(); return; end if
        nf = bestslide - 2048
        if (nf > 0) then
          if (.not. trymove(m, s%x + fmul(s%momx, nf), s%y + fmul(s%momy, nf))) then; call stairstep(); return; end if
        end if
        nf = FU - bestslide
        if (nf > FU) nf = FU
        if (nf <= 0) return
        mx = fmul(s%momx, nf); my = fmul(s%momy, nf)
        select case (ln(bestline)%slope)
        case (0); my = 0
        case (1); mx = 0
        case default
          la = pt2ang(0, 0, ln(bestline)%dx, ln(bestline)%dy)
          if (lineside(s%x, s%y, bestline) == 1) la = la + ANG180
          ma = pt2ang(0, 0, mx, my); da = ma - la
          if (ugt(da, ANG180)) da = da + ANG180
          len = fmul(adist(mx, my), fcos(da))
          mx = fmul(len, fcos(la)); my = fmul(len, fsin(la))
        end select
        s%momx = mx; s%momy = my
        ok = trymove(m, s%x + mx, s%y + my)
        if (ok) return
      end associate
    end do
  contains
    recursive subroutine stairstep()
      if (.not. trymove(m, mo(m)%x, mo(m)%y + mo(m)%momy)) then
        if (trymove(m, mo(m)%x + mo(m)%momx, mo(m)%y)) return
      end if
    end subroutine stairstep
  end subroutine slidemove
  ! ------------------------------------------------------------------ aiming and shooting
  recursive integer function aim(m, ang, range)
    integer, intent(in) :: m, ang, range
    integer :: d
    shooter = m; d = shifta(range, 16)
    shootz = mo(m)%z + shifta(mo(m)%height, 1) + 8*FU
    topslope = 100*FU/160; botslope = -100*FU/160
    attackrange = range; linetarget = 0; aimslope = 0
    call pathtraverse(mo(m)%x, mo(m)%y, mo(m)%x + d*fcos(ang), mo(m)%y + d*fsin(ang), .true., 2)
    aim = merge(aimslope, 0, linetarget /= 0)
  end function aim
  logical function tr_aim(isline, id, frac)
    logical, intent(in) :: isline
    integer, intent(in) :: id, frac
    integer :: dist, s, st, sb
    logical :: nob
    tr_aim = .false.
    if (isline) then
      if (iand(ln(id)%flags, 4) == 0) return
      call opening(id)
      if (openbottom >= opentop) return
      dist = fmul(attackrange, frac); nob = ln(id)%bsec < 0
      if (.not. nob) nob = sc(ln(id)%fsec)%fh /= sc(ln(id)%bsec)%fh
      if (nob) then; s = fdiv(openbottom - shootz, dist); if (s > botslope) botslope = s; end if
      nob = ln(id)%bsec < 0
      if (.not. nob) nob = sc(ln(id)%fsec)%ch /= sc(ln(id)%bsec)%ch
      if (nob) then; s = fdiv(opentop - shootz, dist); if (s < topslope) topslope = s; end if
      tr_aim = topslope > botslope
      return
    end if
    tr_aim = .true.
    if (id == shooter .or. iand(mo(id)%flags, MF_shootable) == 0) return
    dist = fmul(attackrange, frac)
    st = fdiv(mo(id)%z + mo(id)%height - shootz, dist); if (st < botslope) return
    sb = fdiv(mo(id)%z - shootz, dist); if (sb > topslope) return
    st = min(st, topslope); sb = max(sb, botslope)
    aimslope = (st + sb)/2; linetarget = id
    tr_aim = .false.
  end function tr_aim
  ! where a shot along the body's angle would end, for the aiming mark (VARIANT-views §3). Changes nothing that lasts.
  logical function aimpoint(m, x, y, z)
    integer, intent(in) :: m
    integer, intent(out) :: x, y, z
    integer :: s(20), an
    s = [shooter, shootz, topslope, botslope, attackrange, linetarget, aimslope, trx, try, trdx, trdy, opentop, openbottom, openrange, lowfloor, bulletslope, 0, 0, 0, 0]
    an = mo(m)%angle
    aimslope = aim(m, an, 1024*FU); mark_frac = -1
    call pathtraverse(mo(m)%x, mo(m)%y, mo(m)%x + 1024*fcos(an), mo(m)%y + 1024*fsin(an), .true., 5)
    aimpoint = mark_frac >= 0
    x = trx + fmul(trdx, mark_frac); y = try + fmul(trdy, mark_frac); z = shootz + fmul(aimslope, fmul(mark_frac, attackrange))
    shooter = s(1); shootz = s(2); topslope = s(3); botslope = s(4); attackrange = s(5); linetarget = s(6); aimslope = s(7); trx = s(8); try = s(9)
    trdx = s(10); trdy = s(11); opentop = s(12); openbottom = s(13); openrange = s(14); lowfloor = s(15); bulletslope = s(16)
  end function aimpoint
  logical function tr_mark(isline, id, frac)
    logical, intent(in) :: isline
    integer, intent(in) :: id, frac
    integer :: dist, z
    logical :: hit, nob
    tr_mark = .true.; dist = fmul(attackrange, frac)
    if (isline) then
      hit = iand(ln(id)%flags, 4) == 0
      if (.not. hit) then
        call opening(id); nob = ln(id)%bsec < 0
        if (.not. nob) nob = sc(ln(id)%fsec)%fh /= sc(ln(id)%bsec)%fh
        if (nob) hit = fdiv(openbottom - shootz, dist) > aimslope
        nob = ln(id)%bsec < 0
        if (.not. nob) nob = sc(ln(id)%fsec)%ch /= sc(ln(id)%bsec)%ch
        if (nob .and. .not. hit) hit = fdiv(opentop - shootz, dist) < aimslope
      end if
      if (.not. hit) return
      tr_mark = .false.
      z = shootz + fmul(aimslope, dist)
      if (sc(ln(id)%fsec)%cpic == skyflat) then            ! no mark in the sky
        if (z > sc(ln(id)%fsec)%ch) return
        if (ln(id)%bsec >= 0) then
          if (sc(ln(id)%bsec)%cpic == skyflat .and. z > sc(ln(id)%bsec)%ch) return
        end if
      end if
      mark_frac = max(0, frac - fdiv(2*FU, attackrange)); return
    end if
    if (id == shooter .or. iand(mo(id)%flags, MF_shootable) == 0 .or. mo(id)%health <= 0) return
    if (fdiv(mo(id)%z + mo(id)%height - shootz, dist) < aimslope) return
    if (fdiv(mo(id)%z - shootz, dist) > aimslope) return
    tr_mark = .false.; mark_frac = max(0, frac - fdiv(4*FU, attackrange))
  end function tr_mark
  ! paint: 0 none, 1 a player's bullet, 2 a player's pellet, 3 a monster's bullet
  recursive subroutine lineattack(m, ang, range, slope, dmg, paintk)
    integer, intent(in) :: m, ang, range, slope, dmg, paintk
    integer :: d
    shooter = m; attdmg = dmg; d = shifta(range, 16)
    shootz = mo(m)%z + shifta(mo(m)%height, 1) + 8*FU
    attackrange = range; aimslope = slope; attpaint = paintk; attang = ang; atthit = .false.
    call pathtraverse(mo(m)%x, mo(m)%y, mo(m)%x + d*fcos(ang), mo(m)%y + d*fsin(ang), .true., 3)
    if (.not. atthit .and. (paintk == 1 .or. paintk == 2)) call drips(m, ang, 257*FU)
  end subroutine lineattack
  subroutine drips(m, ang, upto)                           ! VARIANT §3.1: bullets drip
    integer, intent(in) :: m, ang, upto
    integer :: i
    do i = 1, 4
      if (64*i*FU > upto) exit
      call splat(mo(m)%x + fmul(64*i*FU, fcos(ang)), mo(m)%y + fmul(64*i*FU, fsin(ang)), 16, 1, mo(m)%player - 1)
    end do
  end subroutine drips
  subroutine shotpaint(x, y, frac)
    integer, intent(in) :: x, y, frac
    atthit = .true.
    select case (attpaint)
    case (1, 2)
      call drips(shooter, attang, fmul(frac, attackrange))
      call splat(x, y, merge(32, 24, attpaint == 1), 1, mo(shooter)%player - 1)
    case (3)
      call splat(x, y, 24, 2, -1)
    end select
  end subroutine shotpaint
  recursive logical function tr_shoot(isline, id, frac0)
    logical, intent(in) :: isline
    integer, intent(in) :: id, frac0
    integer :: dist, frac, x, y, z, st, sb, dm, rng
    logical :: hit, nob
    if (isline) then
      tr_shoot = .true.
      if (ln(id)%special /= 0) call shootline(shooter, id)
      hit = .true.
      if (iand(ln(id)%flags, 4) /= 0) then
        call opening(id)
        dist = fmul(attackrange, frac0); hit = .false.; nob = ln(id)%bsec < 0
        if (.not. nob) nob = sc(ln(id)%fsec)%fh /= sc(ln(id)%bsec)%fh
        if (nob) hit = fdiv(openbottom - shootz, dist) > aimslope
        if (.not. hit) then
          nob = ln(id)%bsec < 0
          if (.not. nob) nob = sc(ln(id)%fsec)%ch /= sc(ln(id)%bsec)%ch
          if (nob) hit = fdiv(opentop - shootz, dist) < aimslope
        end if
      end if
      if (.not. hit) return
      tr_shoot = .false.
      frac = frac0 - fdiv(4*FU, attackrange)
      x = trx + fmul(trdx, frac); y = try + fmul(trdy, frac); z = shootz + fmul(aimslope, fmul(frac, attackrange))
      call shotpaint(x, y, frac)
      if (sc(ln(id)%fsec)%cpic == skyflat) then
        if (z > sc(ln(id)%fsec)%ch) return
        if (ln(id)%bsec >= 0) then
          if (sc(ln(id)%bsec)%cpic == skyflat) return
        end if
      end if
      if (attpaint /= 0 .and. .not. nodraw) call add_decal(id, lineside(trx, try, id), trx + fmul(trdx, frac0), try + fmul(trdy, frac0), &
        shootz + fmul(aimslope, fmul(frac0, attackrange)), merge(32, 24, attpaint == 1), merge(2, 1, attpaint == 3))
      call spawnpuff(x, y, z, merge(1, 2, mo(shooter)%player /= 0))
      return
    end if
    tr_shoot = .true.
    if (id == shooter .or. iand(mo(id)%flags, MF_shootable) == 0) return
    dist = fmul(attackrange, frac0)
    st = fdiv(mo(id)%z + mo(id)%height - shootz, dist); if (st < aimslope) return
    sb = fdiv(mo(id)%z - shootz, dist); if (sb > aimslope) return
    tr_shoot = .false.
    frac = frac0 - fdiv(10*FU, attackrange)
    x = trx + fmul(trdx, frac); y = try + fmul(trdy, frac); z = shootz + fmul(aimslope, fmul(frac, attackrange))
    dm = attdmg; rng = shooter
    call shotpaint(x, y, frac)
    if (iand(mo(id)%flags, MF_no_blood) /= 0) then
      call spawnpuff(x, y, z, merge(1, 2, mo(shooter)%player /= 0))
    else
      call spawnblood(x, y, z, dm, merge(2, 1, mo(id)%player /= 0))
    end if
    if (dm /= 0) call damage(id, rng, rng, dm)
  end function tr_shoot
  ! ------------------------------------------------------------------ using
  recursive subroutine uselines(p)
    integer, intent(in) :: p
    integer :: m
    m = pl(p)%mo; usemo = m
    call pathtraverse(mo(m)%x, mo(m)%y, mo(m)%x + 64*fcos(mo(m)%angle), mo(m)%y + 64*fsin(mo(m)%angle), .false., 4)
  end subroutine uselines
  recursive logical function tr_use(l)
    integer, intent(in) :: l
    logical :: r
    tr_use = .false.
    if (ln(l)%special == 0) then
      call opening(l)
      if (openrange <= 0) then; call snd_mo(usemo, SFX_noway); return; end if
      tr_use = .true.; return
    end if
    r = useline(usemo, l, lineside(mo(usemo)%x, mo(usemo)%y, l))
  end function tr_use
  ! ------------------------------------------------------------------ blast
  recursive subroutine radiusattack(spot, source, dmg)
    integer, intent(in) :: spot, source, dmg
    integer :: bx, by, x1, x2, y1, y2, d, t, dx, dy, r
    r = dmg*FU                                             ! exactly the damage, without a margin
    y1 = shifta(mo(spot)%y - r - bmoy, 23); y2 = shifta(mo(spot)%y + r - bmoy, 23)
    x1 = shifta(mo(spot)%x - r - bmox, 23); x2 = shifta(mo(spot)%x + r - bmox, 23)
    do by = y1, y2
      do bx = x1, x2
        t = cellthing(bx, by)
        do while (t /= 0)
          if (iand(mo(t)%flags, MF_shootable) /= 0 .and. mo(t)%typ /= MT_cyberdemon .and. mo(t)%typ /= MT_spider_mastermind) then
            dx = abs(mo(t)%x - mo(spot)%x); dy = abs(mo(t)%y - mo(spot)%y)
            d = max(0, shifta(max(dx, dy) - mo(t)%radius, 16))
            if (d < dmg) then
              if (checksight(t, spot)) call damage(t, spot, source, dmg - d)
            end if
          end if
          t = mo(t)%bnext
        end do
      end do
    end do
  end subroutine radiusattack
  ! ------------------------------------------------------------------ squeeze check
  recursive logical function changesector(s, crunch)       ! true: something doesn't fit
    integer, intent(in) :: s
    logical, intent(in) :: crunch
    integer :: x, y, t
    nofit = .false.; crushchange = crunch
    do x = sc(s)%bx1, sc(s)%bx2
      do y = sc(s)%by1, sc(s)%by2
        t = cellthing(x, y)
        do while (t /= 0)
          call squeeze(t)
          t = mo(t)%bnext
        end do
      end do
    end do
    changesector = nofit
  end function changesector
  recursive subroutine squeeze(m)
    integer, intent(in) :: m
    logical :: onfloor, r
    integer :: b
    associate (t => mo(m))
      onfloor = t%z == t%floorz
      r = checkpos(m, t%x, t%y)
      t%floorz = tmfloorz; t%ceilz = tmceilz
      if (onfloor) then
        t%z = t%floorz
      else if (t%z + t%height > t%ceilz) then
        t%z = t%ceilz - t%height
      end if
      if (iand(t%flags, MF_surrendered) /= 0) return
      if (t%ceilz - t%floorz >= t%height) return
      if (t%health <= 0) then
        call setstate(m, S_crushed_remains)
        if (version > V_12) t%flags = iand(t%flags, not(MF_solid))
        t%height = 0; t%radius = 0; return
      end if
      if (iand(t%flags, MF_dropped) /= 0) then; call removemobj(m); return; end if
      if (iand(t%flags, MF_shootable) == 0) return
      nofit = .true.
      if (crushchange .and. iand(leveltime, 3) == 0) then
        call damage(m, 0, 0, 10)
        b = spawnmobj(t%x, t%y, t%z + t%height/2, MT_blood)
        mo(b)%pcol = merge(2, 1, t%player /= 0)
        mo(b)%momx = spread(12); mo(b)%momy = spread(12)
      end if
    end associate
  end subroutine squeeze
  ! ------------------------------------------------------------------ sight
  pure integer function sightside(x, y, lx, ly, ldx, ldy)
    integer, intent(in) :: x, y, lx, ly, ldx, ldy
    integer :: a, b
    if (ldx == 0) then
      if (x == lx) then; sightside = 2; return; end if
      if (x <= lx) then; sightside = merge(1, 0, ldy > 0); else; sightside = merge(1, 0, ldy < 0); end if
      return
    end if
    if (ldy == 0) then
      if (x == ly) then; sightside = 2; return; end if
      if (y <= ly) then; sightside = merge(1, 0, ldx < 0); else; sightside = merge(1, 0, ldx > 0); end if
      return
    end if
    a = shifta(ldy, 16)*shifta(x - lx, 16); b = shifta(y - ly, 16)*shifta(ldx, 16)
    if (b < a) then; sightside = 0; else if (a == b) then; sightside = 2; else; sightside = 1; end if
  end function sightside
  logical function rejected(s1, s2)
    integer, intent(in) :: s1, s2
    integer :: n
    n = s1*nsc + s2
    rejected = btest(int(reject(shiftr(n, 3))), iand(n, 7))
  end function rejected
  logical function checksight(a, b)                        ! a sees b
    integer, intent(in) :: a, b
    checksight = .false.
    if (rejected(mo(a)%sec, mo(b)%sec)) return
    validcount = validcount + 1
    sgz = mo(a)%z + mo(a)%height - shifta(mo(a)%height, 2)
    sgtop = mo(b)%z + mo(b)%height - sgz; sgbot = mo(b)%z - sgz
    sgx = mo(a)%x; sgy = mo(a)%y; sgx2 = mo(b)%x; sgy2 = mo(b)%y; sgdx = sgx2 - sgx; sgdy = sgy2 - sgy
    if (nnd == 0) then; checksight = sight_sub(0); else; checksight = sight_node(nnd - 1); end if
  end function checksight
  recursive logical function sight_node(n0) result(r)
    integer, intent(in) :: n0
    integer :: n, s
    n = n0; r = .true.
    do
      if (iand(n, 32768) /= 0) then; r = sight_sub(iand(n, 32767)); return; end if
      s = sightside(sgx, sgy, nd(n)%x, nd(n)%y, nd(n)%dx, nd(n)%dy); if (s == 2) s = 0
      r = sight_node(nd(n)%ch(s)); if (.not. r) return
      if (s == sightside(sgx2, sgy2, nd(n)%x, nd(n)%y, nd(n)%dx, nd(n)%dy)) return
      n = nd(n)%ch(ieor(s, 1))
    end do
  end function sight_node
  logical function sight_sub(n) result(r)
    integer, intent(in) :: n
    integer :: i, l, ot, ob, frac, sl
    r = .false.
    do i = ss(n)%first, ss(n)%first + ss(n)%n - 1
      l = sg(i)%line
      if (ln(l)%valid == validcount) cycle
      ln(l)%valid = validcount
      if (sightside(ln(l)%x1, ln(l)%y1, sgx, sgy, sgdx, sgdy) == sightside(ln(l)%x2, ln(l)%y2, sgx, sgy, sgdx, sgdy)) cycle
      if (sightside(sgx, sgy, ln(l)%x1, ln(l)%y1, ln(l)%dx, ln(l)%dy) == sightside(sgx2, sgy2, ln(l)%x1, ln(l)%y1, ln(l)%dx, ln(l)%dy)) cycle
      if (ln(l)%bsec < 0 .or. iand(ln(l)%flags, 4) == 0) return
      associate (f => sc(ln(l)%fsec), b => sc(ln(l)%bsec))
        if (f%fh == b%fh .and. f%ch == b%ch) cycle
        ot = min(f%ch, b%ch); ob = max(f%fh, b%fh)
        if (ob >= ot) return
        frac = crossfrac(sgx, sgy, sgdx, sgdy, ln(l)%x1, ln(l)%y1, ln(l)%dx, ln(l)%dy)
        if (f%fh /= b%fh) then; sl = fdiv(ob - sgz, frac); if (sl > sgbot) sgbot = sl; end if
        if (f%ch /= b%ch) then; sl = fdiv(ot - sgz, frac); if (sl < sgtop) sgtop = sl; end if
      end associate
      if (sgtop <= sgbot) return
    end do
    r = .true.
  end function sight_sub
  logical function sees(a, b)                              ! the same for monsters: a player who dives is hidden (VARIANT §5)
    integer, intent(in) :: a, b
    integer :: p
    p = mo(b)%player - 1
    if (p >= 0) then
      if (pl(p)%mo == b .and. pl(p)%dive) then
        if (adist(mo(b)%x - mo(a)%x, mo(b)%y - mo(a)%y) >= 128*FU) then; sees = .false.; return; end if
      end if
    end if
    sees = checksight(a, b)
  end function sees
