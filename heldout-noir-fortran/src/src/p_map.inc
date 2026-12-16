  ! ===================================================== movement and collision (chapter 05)

  subroutine unset_thing_position(th)
    type(mobj), pointer, intent(in) :: th
    integer :: bx, by
    if (iand(th%flags, mf_not_in_sector_list) == 0) then
      if (associated(th%snext)) th%snext%sprev => th%sprev
      if (associated(th%sprev)) then
        th%sprev%snext => th%snext
      else
        sectors(th%sec)%things => th%snext
      end if
    end if
    if (iand(th%flags, mf_not_in_blockmap) == 0) then
      if (associated(th%bnext)) th%bnext%bprev => th%bprev
      if (associated(th%bprev)) then
        th%bprev%bnext => th%bnext
      else
        bx = shifta(th%x - bmaporgx, 23)
        by = shifta(th%y - bmaporgy, 23)
        if (bx >= 0 .and. bx < bmapwidth .and. by >= 0 .and. by < bmapheight) then
          if (by*bmapwidth + bx < bmapcells) blocklinks(by*bmapwidth + bx)%p => th%bnext
        end if
      end if
    end if
  end subroutine

  subroutine set_thing_position(th)
    type(mobj), pointer, intent(in) :: th
    integer :: bx, by, c
    logical :: in
    th%subsec = point_in_subsector(th%x, th%y)
    th%sec = subs(th%subsec)%sector
    if (iand(th%flags, mf_not_in_sector_list) == 0) then
      nullify (th%sprev)
      th%snext => sectors(th%sec)%things
      if (associated(th%snext)) th%snext%sprev => th
      sectors(th%sec)%things => th
    end if
    if (iand(th%flags, mf_not_in_blockmap) == 0) then
      bx = shifta(th%x - bmaporgx, 23)
      by = shifta(th%y - bmaporgy, 23)
      in = bx >= 0 .and. bx < bmapwidth .and. by >= 0 .and. by < bmapheight
      if (in) in = by*bmapwidth + bx < bmapcells
      if (in) then
        c = by*bmapwidth + bx
        nullify (th%bprev)
        th%bnext => blocklinks(c)%p
        if (associated(th%bnext)) th%bnext%bprev => th
        blocklinks(c)%p => th
      else
        nullify (th%bnext, th%bprev)
      end if
    end if
  end subroutine

  ! First entry of the line list of a cell, or -1 outside the grid
  integer function cell_lines(bx, by) result(o)
    integer, intent(in) :: bx, by
    integer :: c
    o = -1
    if (bx < 0 .or. by < 0 .or. bx >= bmapwidth .or. by >= bmapheight) return
    c = by*bmapwidth + bx
    if (c >= bmapcells) return
    o = iand(blockmap(4 + c), 65535)
  end function

  function cell_things(bx, by) result(m)
    integer, intent(in) :: bx, by
    type(mobj), pointer :: m
    integer :: c
    nullify (m)
    if (bx < 0 .or. by < 0 .or. bx >= bmapwidth .or. by >= bmapheight) return
    c = by*bmapwidth + bx
    if (c >= bmapcells) return
    m => blocklinks(c)%p
  end function

  pure integer function point_on_line_side(x, y, l) result(s)
    integer, intent(in) :: x, y, l
    integer :: dx, dy, left, right
    associate (li => lines(l))
      if (li%dx == 0) then
        if (x <= li%x1) then
          s = merge(1, 0, li%dy > 0)
        else
          s = merge(1, 0, li%dy < 0)
        end if
        return
      end if
      if (li%dy == 0) then
        if (y <= li%y1) then
          s = merge(1, 0, li%dx < 0)
        else
          s = merge(1, 0, li%dx > 0)
        end if
        return
      end if
      dx = x - li%x1
      dy = y - li%y1
      left = fmul(shifta(li%dy, 16), dx)
      right = fmul(dy, shifta(li%dx, 16))
      s = merge(0, 1, right < left)
    end associate
  end function

  ! Side of a trace (section 1.2)
  pure integer function point_on_divline_side(x, y, lx, ly, ldx, ldy) result(s)
    integer, intent(in) :: x, y, lx, ly, ldx, ldy
    integer :: dx, dy, left, right
    if (ldx == 0) then
      if (x <= lx) then
        s = merge(1, 0, ldy > 0)
      else
        s = merge(1, 0, ldy < 0)
      end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then
        s = merge(1, 0, ldx < 0)
      else
        s = merge(1, 0, ldx > 0)
      end if
      return
    end if
    dx = x - lx
    dy = y - ly
    if (ieor(ieor(ldy, ldx), ieor(dx, dy)) < 0) then
      s = merge(1, 0, ieor(ldy, dx) < 0)
      return
    end if
    left = fmul(shifta(ldy, 8), shifta(dx, 8))
    right = fmul(shifta(dy, 8), shifta(ldx, 8))
    s = merge(0, 1, right < left)
  end function

  ! Crossing fraction: trace (x,y,p,q), other line (u,v,r,s)
  integer function intercept_vector(x, y, p, q, u, v, r, s) result(f)
    integer, intent(in) :: x, y, p, q, u, v, r, s
    integer :: den, num
    den = fmul(shifta(s, 8), p) - fmul(shifta(r, 8), q)
    if (den == 0) then
      f = 0
      return
    end if
    num = fmul(shifta(u - x, 8), s) + fmul(shifta(y - v, 8), r)
    f = fdiv(num, den)
  end function

  subroutine line_opening(l)
    integer, intent(in) :: l
    integer :: f, b
    if (lines(l)%side(1) == -1) then
      openrange = 0
      return
    end if
    f = lines(l)%front; b = lines(l)%back
    opentop = min(sectors(f)%ceilh, sectors(b)%ceilh)
    if (sectors(f)%floorh > sectors(b)%floorh) then
      openbottom = sectors(f)%floorh
      lowfloor = sectors(b)%floorh
    else
      openbottom = sectors(b)%floorh
      lowfloor = sectors(f)%floorh
    end if
    openrange = opentop - openbottom
  end subroutine

  ! ----------------------------------------------------- position check

  subroutine begin_check(th, x, y)
    type(mobj), pointer, intent(in) :: th
    integer, intent(in) :: x, y
    integer :: s
    tmthing => th
    tmflags = th%flags
    tmx = x; tmy = y
    tmtop = y + th%radius
    tmbottom = y - th%radius
    tmright = x + th%radius
    tmleft = x - th%radius
    s = subs(point_in_subsector(x, y))%sector
    ceilingline = -1
    tmfloorz = sectors(s)%floorh
    tmdropoffz = tmfloorz
    tmceilingz = sectors(s)%ceilh
    validcount = validcount + 1
    numspechit = 0
  end subroutine

  recursive logical function check_position(th, x, y) result(ok)
    type(mobj), pointer, intent(in) :: th
    integer, intent(in) :: x, y
    integer :: xl, xh, yl, yh, bx, by, o, l
    type(mobj), pointer :: m
    call begin_check(th, x, y)
    ok = .true.
    if (iand(tmflags, mf_no_clipping) /= 0) return
    xl = shifta(tmleft - bmaporgx - maxradius, 23)
    xh = shifta(tmright - bmaporgx + maxradius, 23)
    yl = shifta(tmbottom - bmaporgy - maxradius, 23)
    yh = shifta(tmtop - bmaporgy + maxradius, 23)
    ok = .false.
    do bx = xl, xh
      do by = yl, yh
        m => cell_things(bx, by)
        do while (associated(m))
          if (.not. pit_check_thing(m)) return
          m => m%bnext
        end do
      end do
    end do
    xl = shifta(tmleft - bmaporgx, 23)
    xh = shifta(tmright - bmaporgx, 23)
    yl = shifta(tmbottom - bmaporgy, 23)
    yh = shifta(tmtop - bmaporgy, 23)
    do bx = xl, xh
      do by = yl, yh
        o = cell_lines(bx, by)
        if (o < 0) cycle
        do
          l = blockmap(o)
          if (l == -1) exit
          o = o + 1
          if (lines(l)%validcount == validcount) cycle
          lines(l)%validcount = validcount
          if (.not. pit_check_line(l)) return
        end do
      end do
    end do
    ok = .true.
  end function

  logical function pit_check_line(l) result(ok)
    integer, intent(in) :: l
    integer :: p1, p2, v
    ok = .true.
    associate (li => lines(l))
      if (tmright <= li%bleft .or. tmleft >= li%bright .or. tmtop <= li%bbottom .or. tmbottom >= li%btop) return
      if (li%slope == 2) then
        p1 = point_on_line_side(tmleft, tmtop, l)
        p2 = point_on_line_side(tmright, tmbottom, l)
        if (p1 == p2) return
      else if (li%slope == 3) then
        p1 = point_on_line_side(tmright, tmtop, l)
        p2 = point_on_line_side(tmleft, tmbottom, l)
        if (p1 == p2) return
      end if
      ok = .false.
      if (li%back < 0) return
      if (iand(tmthing%flags, mf_missile) == 0) then
        if (iand(li%flags, ml_blocking) /= 0) return
        if (tmthing%player < 0 .and. iand(li%flags, ml_blockmonsters) /= 0) return
      end if
      ok = .true.
      call line_opening(l)
      if (opentop < tmceilingz) then
        tmceilingz = opentop
        ceilingline = l
      end if
      if (openbottom > tmfloorz) tmfloorz = openbottom
      if (lowfloor < tmdropoffz) tmdropoffz = lowfloor
      if (li%special /= 0) then
        spechit(numspechit) = l
        numspechit = numspechit + 1
        if (numspechit > 8) then
          v = int(z'01C09C98') + l*62
          select case (numspechit)
          case (9); tmtop = v
          case (10); tmbottom = v
          case (11); tmleft = v
          case (12); tmright = v
          case (13); if (insqueeze) crushing = .true.
          case (14); if (insqueeze) nofit = .false.
          end select
        end if
      end if
    end associate
  end function

  recursive logical function pit_check_thing(th) result(ok)
    type(mobj), pointer, intent(in) :: th
    integer :: blockdist, damage
    logical :: solid
    type(mobj), pointer :: t
    ok = .true.
    if (iand(th%flags, ior(ior(mf_solid, mf_pickup), mf_shootable)) == 0) return
    t => tmthing
    blockdist = th%radius + t%radius
    if (iabs(th%x - tmx) >= blockdist .or. iabs(th%y - tmy) >= blockdist) return
    if (associated(th, t)) return
    if (iand(t%flags, mf_charging) /= 0) then
      damage = (mod(p_random(), 8) + 1) * mi_damage(t%typ)
      call damage_mobj(th, t, t, damage)
      t => tmthing                 ! may be another object now
      t%flags = iand(t%flags, not(mf_charging))
      t%momx = 0; t%momy = 0; t%momz = 0
      call set_state(t, mi_spawnstate(t%typ))
      ok = .false.
      return
    end if
    if (iand(t%flags, mf_missile) /= 0) then
      if (t%z > th%z + th%height) return
      if (t%z + t%height < th%z) return
      if (associated(t%target)) then
        if (t%target%typ == th%typ .or. (t%target%typ == mt_hell_knight .and. th%typ == mt_baron) .or. &
            (t%target%typ == mt_baron .and. th%typ == mt_hell_knight)) then
          if (associated(th, t%target)) return
          if (th%typ /= mt_player) then
            ok = .false.
            return
          end if
        end if
      end if
      if (iand(th%flags, mf_shootable) == 0) then
        ok = iand(th%flags, mf_solid) == 0
        return
      end if
      damage = (mod(p_random(), 8) + 1) * mi_damage(t%typ)
      call damage_mobj(th, t, t%target, damage)
      ok = .false.
      return
    end if
    if (iand(th%flags, mf_pickup) /= 0) then
      solid = iand(th%flags, mf_solid) /= 0
      if (iand(tmflags, mf_picks_up_items) /= 0) call touch_special_thing(th, t)
      ok = .not. solid
      return
    end if
    ok = iand(th%flags, mf_solid) == 0
  end function

  ! ----------------------------------------------------- moving

  recursive logical function try_move(th, x, y) result(ok)
    type(mobj), pointer, intent(in) :: th
    integer, intent(in) :: x, y
    integer :: oldx, oldy, l, oldside
    ok = .false.
    floatok = .false.
    if (.not. check_position(th, x, y)) return
    if (iand(th%flags, mf_no_clipping) == 0) then
      if (tmceilingz - tmfloorz < th%height) return
      floatok = .true.
      if (iand(th%flags, mf_teleporting) == 0) then
        if (tmceilingz - th%z < th%height) return
        if (tmfloorz - th%z > 24*fracunit) return
      end if
      if (iand(th%flags, ior(mf_crosses_ledges, mf_floats)) == 0) then
        if (tmfloorz - tmdropoffz > 24*fracunit) return
      end if
    end if
    call unset_thing_position(th)
    oldx = th%x; oldy = th%y
    th%floorz = tmfloorz
    th%ceilingz = tmceilingz
    th%x = x; th%y = y
    call set_thing_position(th)
    if (iand(th%flags, ior(mf_teleporting, mf_no_clipping)) == 0) then
      do while (numspechit > 0)
        numspechit = numspechit - 1
        l = spechit(numspechit)
        oldside = point_on_line_side(oldx, oldy, l)
        if (point_on_line_side(th%x, th%y, l) /= oldside) then
          if (lines(l)%special /= 0) call cross_special_line(l, oldside, th)
        end if
      end do
      numspechit = -1
    end if
    ok = .true.
  end function

  recursive logical function teleport_move(th, x, y) result(ok)
    type(mobj), pointer, intent(in) :: th
    integer, intent(in) :: x, y
    integer :: xl, xh, yl, yh, bx, by, blockdist
    type(mobj), pointer :: m
    call begin_check(th, x, y)
    ok = .false.
    xl = shifta(tmleft - bmaporgx - maxradius, 23)
    xh = shifta(tmright - bmaporgx + maxradius, 23)
    yl = shifta(tmbottom - bmaporgy - maxradius, 23)
    yh = shifta(tmtop - bmaporgy + maxradius, 23)
    do bx = xl, xh
      do by = yl, yh
        m => cell_things(bx, by)
        do while (associated(m))
          if (iand(m%flags, mf_shootable) /= 0) then
            blockdist = m%radius + tmthing%radius
            if (iabs(m%x - tmx) < blockdist .and. iabs(m%y - tmy) < blockdist .and. .not. associated(m, tmthing)) then
              if (tmthing%player < 0 .and. gamemap /= 30) return
              call damage_mobj(m, tmthing, tmthing, 10000)
            end if
          end if
          m => m%bnext
        end do
      end do
    end do
    call unset_thing_position(th)
    th%floorz = tmfloorz
    th%ceilingz = tmceilingz
    th%x = x; th%y = y
    call set_thing_position(th)
    ok = .true.
  end function

  ! ----------------------------------------------------- sliding (section 6)

  logical function ptr_slide(ic) result(more)
    integer, intent(in) :: ic
    integer :: l
    l = intercepts(ic)%line
    more = .true.
    if (iand(lines(l)%flags, ml_twosided) == 0) then
      if (point_on_line_side(slidemo%x, slidemo%y, l) == 1) return
    else
      call line_opening(l)
      if (openrange >= slidemo%height .and. opentop - slidemo%z >= slidemo%height .and. &
          openbottom - slidemo%z <= 24*fracunit) return
    end if
    if (intercepts(ic)%frac < bestslidefrac) then
      bestslidefrac = intercepts(ic)%frac
      bestslideline = l
    end if
    more = .false.
  end function

  subroutine hit_slide_line(l)
    integer, intent(in) :: l
    integer :: lineangle, moveangle, deltaangle, movelen, newlen
    if (lines(l)%slope == 0) then
      tmymove = 0
      return
    end if
    if (lines(l)%slope == 1) then
      tmxmove = 0
      return
    end if
    lineangle = point_to_angle2(0, 0, lines(l)%dx, lines(l)%dy)
    if (point_on_line_side(slidemo%x, slidemo%y, l) == 1) lineangle = lineangle + ang180
    moveangle = point_to_angle2(0, 0, tmxmove, tmymove)
    deltaangle = moveangle - lineangle
    if (bgt(deltaangle, ang180)) deltaangle = deltaangle + ang180
    movelen = approx_distance(tmxmove, tmymove)
    newlen = fmul(movelen, acos32(deltaangle))
    tmxmove = fmul(newlen, acos32(lineangle))
    tmymove = fmul(newlen, asin32(lineangle))
  end subroutine

  recursive subroutine slide_move(mo)
    type(mobj), pointer, intent(in) :: mo
    integer :: leadx, leady, trailx, traily, hit, newx, newy
    slidemo => mo
    hit = 0
    do
      hit = hit + 1
      if (hit == 3) exit
      if (mo%momx > 0) then
        leadx = mo%x + mo%radius; trailx = mo%x - mo%radius
      else
        leadx = mo%x - mo%radius; trailx = mo%x + mo%radius
      end if
      if (mo%momy > 0) then
        leady = mo%y + mo%radius; traily = mo%y - mo%radius
      else
        leady = mo%y - mo%radius; traily = mo%y + mo%radius
      end if
      bestslidefrac = fracunit + 1
      call path_traverse(leadx, leady, leadx + mo%momx, leady + mo%momy, .false., ptr_slide)
      call path_traverse(trailx, leady, trailx + mo%momx, leady + mo%momy, .false., ptr_slide)
      call path_traverse(leadx, traily, leadx + mo%momx, traily + mo%momy, .false., ptr_slide)
      if (bestslidefrac == fracunit + 1) exit
      bestslidefrac = bestslidefrac - int(z'800')
      if (bestslidefrac > 0) then
        newx = fmul(mo%momx, bestslidefrac)
        newy = fmul(mo%momy, bestslidefrac)
        if (.not. try_move(mo, mo%x + newx, mo%y + newy)) exit
      end if
      bestslidefrac = fracunit - (bestslidefrac + int(z'800'))
      if (bestslidefrac > fracunit) bestslidefrac = fracunit
      if (bestslidefrac <= 0) return
      tmxmove = fmul(mo%momx, bestslidefrac)
      tmymove = fmul(mo%momy, bestslidefrac)
      call hit_slide_line(bestslideline)
      mo%momx = tmxmove
      mo%momy = tmymove
      if (try_move(mo, mo%x + tmxmove, mo%y + tmymove)) return
    end do
    if (.not. try_move(mo, mo%x, mo%y + mo%momy)) then
      if (try_move(mo, mo%x + mo%momx, mo%y)) continue
    end if
  end subroutine

  ! ----------------------------------------------------- traces (section 7)

  subroutine add_intercept(frac, l, th)
    integer, intent(in) :: frac, l
    type(mobj), pointer, intent(in) :: th
    integer :: kind, lo, hi
    if (numintercepts >= maxintercepts) return
    intercepts(numintercepts)%frac = frac
    intercepts(numintercepts)%line = l
    intercepts(numintercepts)%thing => th
    numintercepts = numintercepts + 1
    if (numintercepts < 131) return
    kind = merge(1, 0, l >= 0)
    lo = sext16(frac)
    hi = shifta(frac, 16)
    select case (numintercepts)
    case (131); openbottom = kind
    case (143); bulletslope = kind
    case (145)
      playerstarts(0)%ang = lo; playerstarts(0)%typ = hi; playerstarts(0)%opt = kind
      playerstarts(1)%x = 0
    case (146)
      playerstarts(1)%typ = lo; playerstarts(1)%opt = hi
      playerstarts(2)%x = kind; playerstarts(2)%y = 0
    case (147)
      playerstarts(2)%opt = lo
      playerstarts(3)%x = hi; playerstarts(3)%y = kind; playerstarts(3)%ang = 0
    case (148); bmapwidth = kind
    case (149); bmaporgx = frac; bmaporgy = kind
    case (150); bmapheight = frac
    end select
  end subroutine

  subroutine add_line_intercepts(bx, by)
    integer, intent(in) :: bx, by
    integer :: o, l, s1, s2, frac
    type(mobj), pointer :: none
    nullify (none)
    o = cell_lines(bx, by)
    if (o < 0) return
    do
      l = blockmap(o)
      if (l == -1) exit
      o = o + 1
      associate (li => lines(l))
        if (li%validcount == validcount) cycle
        li%validcount = validcount
        if (tracedx > fracunit*16 .or. tracedy > fracunit*16 .or. tracedx < -fracunit*16 .or. tracedy < -fracunit*16) then
          s1 = point_on_divline_side(li%x1, li%y1, tracex, tracey, tracedx, tracedy)
          s2 = point_on_divline_side(vx(li%v2), vy(li%v2), tracex, tracey, tracedx, tracedy)
        else
          s1 = point_on_line_side(tracex, tracey, l)
          s2 = point_on_line_side(tracex + tracedx, tracey + tracedy, l)
        end if
        if (s1 == s2) cycle
        frac = intercept_vector(tracex, tracey, tracedx, tracedy, li%x1, li%y1, li%dx, li%dy)
      end associate
      if (frac < 0) cycle
      call add_intercept(frac, l, none)
    end do
  end subroutine

  subroutine add_thing_intercepts(bx, by)
    integer, intent(in) :: bx, by
    type(mobj), pointer :: m
    integer :: x1, y1, x2, y2, s1, s2, frac
    m => cell_things(bx, by)
    do while (associated(m))
      x1 = m%x - m%radius
      x2 = m%x + m%radius
      if (ieor(tracedx, tracedy) > 0) then
        y1 = m%y + m%radius
        y2 = m%y - m%radius
      else
        y1 = m%y - m%radius
        y2 = m%y + m%radius
      end if
      s1 = point_on_divline_side(x1, y1, tracex, tracey, tracedx, tracedy)
      s2 = point_on_divline_side(x2, y2, tracex, tracey, tracedx, tracedy)
      if (s1 /= s2) then
        frac = intercept_vector(tracex, tracey, tracedx, tracedy, x1, y1, x2 - x1, y2 - y1)
        if (frac >= 0) call add_intercept(frac, -1, m)
      end if
      m => m%bnext
    end do
  end subroutine

  recursive subroutine path_traverse(x1a, y1a, x2a, y2a, things, trav)
    integer, intent(in) :: x1a, y1a, x2a, y2a
    logical, intent(in) :: things
    interface
      recursive logical function trav(ic)
        integer, intent(in) :: ic
      end function
    end interface
    integer :: x1, y1, x2, y2, xt1, yt1, xt2, yt2, xstep, ystep, partial, xint, yint
    integer :: mapx, mapy, mapxstep, mapystep, count, i, n, best, dist
    x1 = x1a; y1 = y1a; x2 = x2a; y2 = y2a
    validcount = validcount + 1
    numintercepts = 0
    if (iand(x1 - bmaporgx, 128*fracunit - 1) == 0) x1 = x1 + fracunit
    if (iand(y1 - bmaporgy, 128*fracunit - 1) == 0) y1 = y1 + fracunit
    tracex = x1; tracey = y1
    tracedx = x2 - x1; tracedy = y2 - y1
    x1 = x1 - bmaporgx; y1 = y1 - bmaporgy
    xt1 = shifta(x1, 23); yt1 = shifta(y1, 23)
    x2 = x2 - bmaporgx; y2 = y2 - bmaporgy
    xt2 = shifta(x2, 23); yt2 = shifta(y2, 23)
    if (xt2 > xt1) then
      mapxstep = 1
      partial = fracunit - iand(shifta(x1, 7), fracunit - 1)
      ystep = fdiv(y2 - y1, iabs(x2 - x1))
    else if (xt2 < xt1) then
      mapxstep = -1
      partial = iand(shifta(x1, 7), fracunit - 1)
      ystep = fdiv(y2 - y1, iabs(x2 - x1))
    else
      mapxstep = 0
      partial = fracunit
      ystep = 256*fracunit
    end if
    yint = shifta(y1, 7) + fmul(partial, ystep)
    if (yt2 > yt1) then
      mapystep = 1
      partial = fracunit - iand(shifta(y1, 7), fracunit - 1)
      xstep = fdiv(x2 - x1, iabs(y2 - y1))
    else if (yt2 < yt1) then
      mapystep = -1
      partial = iand(shifta(y1, 7), fracunit - 1)
      xstep = fdiv(x2 - x1, iabs(y2 - y1))
    else
      mapystep = 0
      partial = fracunit
      xstep = 256*fracunit
    end if
    xint = shifta(x1, 7) + fmul(partial, xstep)
    mapx = xt1; mapy = yt1
    do count = 1, 64
      call add_line_intercepts(mapx, mapy)
      if (things) call add_thing_intercepts(mapx, mapy)
      if (mapx == xt2 .and. mapy == yt2) exit
      if (shifta(yint, 16) == mapy) then
        yint = yint + ystep
        mapx = mapx + mapxstep
      else if (shifta(xint, 16) == mapx) then
        xint = xint + xstep
        mapy = mapy + mapystep
      end if
    end do
    n = numintercepts
    do count = 1, n
      dist = maxint
      best = -1
      do i = 0, n - 1
        if (intercepts(i)%frac < dist) then
          dist = intercepts(i)%frac
          best = i
        end if
      end do
      if (best < 0 .or. dist > fracunit) return
      if (.not. trav(best)) return
      intercepts(best)%frac = maxint
    end do
  end subroutine

  ! ----------------------------------------------------- aiming and shooting (sections 8 and 9)

  logical function ptr_aim(ic) result(more)
    integer, intent(in) :: ic
    integer :: l, dist, slope, ts, bs
    type(mobj), pointer :: th
    more = .false.
    l = intercepts(ic)%line
    if (l >= 0) then
      if (iand(lines(l)%flags, ml_twosided) == 0) return
      call line_opening(l)
      if (openbottom >= opentop) return
      dist = fmul(attackrange, intercepts(ic)%frac)
      if (differs(l, .true.)) then
        slope = fdiv(openbottom - shootz, dist)
        if (slope > bottomslope) bottomslope = slope
      end if
      if (differs(l, .false.)) then
        slope = fdiv(opentop - shootz, dist)
        if (slope < topslope) topslope = slope
      end if
      more = topslope > bottomslope
      return
    end if
    more = .true.
    th => intercepts(ic)%thing
    if (associated(th, shootthing)) return
    if (iand(th%flags, mf_shootable) == 0) return
    dist = fmul(attackrange, intercepts(ic)%frac)
    ts = fdiv(th%z + th%height - shootz, dist)
    if (ts < bottomslope) return
    bs = fdiv(th%z - shootz, dist)
    if (bs > topslope) return
    if (ts > topslope) ts = topslope
    if (bs < bottomslope) bs = bottomslope
    aimslope = (ts + bs) / 2
    linetarget => th
    more = .false.
  end function

  ! Do floors (or ceilings) differ? Yes if there is no back side.
  logical function differs(l, floors)
    integer, intent(in) :: l
    logical, intent(in) :: floors
    differs = .true.
    if (lines(l)%back < 0) return
    if (floors) then
      differs = sectors(lines(l)%front)%floorh /= sectors(lines(l)%back)%floorh
    else
      differs = sectors(lines(l)%front)%ceilh /= sectors(lines(l)%back)%ceilh
    end if
  end function

  integer function aim_line_attack(t0, angle, distance) result(slope)
    type(mobj), pointer, intent(in) :: t0
    integer, intent(in) :: angle, distance
    type(mobj), pointer :: t1
    integer :: x2, y2
    t1 => t0
    if (.not. associated(t1)) t1 => nobody
    shootthing => t1
    x2 = t1%x + shifta(distance, 16) * acos32(angle)
    y2 = t1%y + shifta(distance, 16) * asin32(angle)
    shootz = t1%z + shifta(t1%height, 1) + 8*fracunit
    topslope = 100*fracunit/160
    bottomslope = -100*fracunit/160
    attackrange = distance
    nullify (linetarget)
    call path_traverse(t1%x, t1%y, x2, y2, .true., ptr_aim)
    slope = 0
    if (associated(linetarget)) slope = aimslope
  end function

  recursive logical function ptr_shoot(ic) result(more)
    integer, intent(in) :: ic
    integer :: l, dist, frac, x, y, z
    logical :: hit
    type(mobj), pointer :: th
    more = .true.
    l = intercepts(ic)%line
    if (l >= 0) then
      frac = intercepts(ic)%frac
      if (lines(l)%special /= 0) call shoot_special_line(shootthing, l)
      hit = iand(lines(l)%flags, ml_twosided) == 0
      if (.not. hit) then
        call line_opening(l)
        dist = fmul(attackrange, frac)
        if (differs(l, .true.)) hit = fdiv(openbottom - shootz, dist) > aimslope
        if (.not. hit .and. differs(l, .false.)) hit = fdiv(opentop - shootz, dist) < aimslope
      end if
      if (.not. hit) return
      more = .false.
      frac = frac - fdiv(4*fracunit, attackrange)
      x = tracex + fmul(tracedx, frac)
      y = tracey + fmul(tracedy, frac)
      z = shootz + fmul(aimslope, fmul(frac, attackrange))
      if (sectors(lines(l)%front)%ceilpic == skyflatnum) then
        if (z > sectors(lines(l)%front)%ceilh) return
        if (lines(l)%back >= 0) then
          if (sectors(lines(l)%back)%ceilpic == skyflatnum) return
        end if
      end if
      call spawn_puff(x, y, z)
      return
    end if
    th => intercepts(ic)%thing
    if (associated(th, shootthing)) return
    if (iand(th%flags, mf_shootable) == 0) return
    dist = fmul(attackrange, intercepts(ic)%frac)
    if (fdiv(th%z + th%height - shootz, dist) < aimslope) return
    if (fdiv(th%z - shootz, dist) > aimslope) return
    frac = intercepts(ic)%frac - fdiv(10*fracunit, attackrange)
    x = tracex + fmul(tracedx, frac)
    y = tracey + fmul(tracedy, frac)
    z = shootz + fmul(aimslope, fmul(frac, attackrange))
    if (iand(th%flags, mf_no_blood) /= 0) then
      call spawn_puff(x, y, z)
    else
      call spawn_blood(x, y, z, la_damage)
    end if
    if (la_damage /= 0) call damage_mobj(th, shootthing, shootthing, la_damage)
    more = .false.
  end function

  recursive subroutine line_attack(t1, angle, distance, slope, damage)
    type(mobj), pointer, intent(in) :: t1
    integer, intent(in) :: angle, distance, slope, damage
    integer :: x2, y2
    shootthing => t1
    la_damage = damage
    x2 = t1%x + shifta(distance, 16) * acos32(angle)
    y2 = t1%y + shifta(distance, 16) * asin32(angle)
    shootz = t1%z + shifta(t1%height, 1) + 8*fracunit
    attackrange = distance
    aimslope = slope
    call path_traverse(t1%x, t1%y, x2, y2, .true., ptr_shoot)
  end subroutine

  ! ----------------------------------------------------- using (section 10)

  recursive logical function ptr_use(ic) result(more)
    integer, intent(in) :: ic
    integer :: l, side
    logical :: dummy
    l = intercepts(ic)%line
    if (lines(l)%special == 0) then
      call line_opening(l)
      more = openrange > 0
      if (.not. more) call s_start_mobj(usething, sfx_noway)
      return
    end if
    side = point_on_line_side(usething%x, usething%y, l)
    dummy = use_special_line(usething, l, side)
    more = .false.
  end function

  subroutine use_lines(p)
    integer, intent(in) :: p
    integer :: x1, y1, x2, y2
    usething => players(p)%mo
    x1 = usething%x; y1 = usething%y
    x2 = x1 + 64 * acos32(usething%angle)
    y2 = y1 + 64 * asin32(usething%angle)
    call path_traverse(x1, y1, x2, y2, .false., ptr_use)
  end subroutine

  ! ----------------------------------------------------- blasts (section 11)

  recursive subroutine radius_attack(spot, source, damage)
    type(mobj), pointer, intent(in) :: spot, source
    integer, intent(in) :: damage
    type(mobj), pointer :: m
    integer :: xl, xh, yl, yh, bx, by, dist, d
    dist = shiftl(damage, 16)
    yh = shifta(spot%y + dist - bmaporgy, 23)
    yl = shifta(spot%y - dist - bmaporgy, 23)
    xh = shifta(spot%x + dist - bmaporgx, 23)
    xl = shifta(spot%x - dist - bmaporgx, 23)
    do by = yl, yh
      do bx = xl, xh
        m => cell_things(bx, by)
        do while (associated(m))
          if (iand(m%flags, mf_shootable) /= 0 .and. m%typ /= mt_cyberdemon .and. m%typ /= mt_spider_mastermind) then
            d = max(iabs(m%x - spot%x), iabs(m%y - spot%y))
            d = shifta(d - m%radius, 16)
            if (d < 0) d = 0
            if (d < damage) then
              if (check_sight(m, spot)) call damage_mobj(m, spot, source, damage - d)
            end if
          end if
          m => m%bnext
        end do
      end do
    end do
  end subroutine

  ! ----------------------------------------------------- floors and ceilings that move (section 12)

  recursive logical function thing_height_clip(th) result(fits)
    type(mobj), pointer, intent(in) :: th
    logical :: onfloor, dummy
    onfloor = th%z == th%floorz
    dummy = check_position(th, th%x, th%y)
    th%floorz = tmfloorz
    th%ceilingz = tmceilingz
    if (onfloor) then
      th%z = th%floorz
    else
      if (th%z + th%height > th%ceilingz) th%z = th%ceilingz - th%height
    end if
    fits = th%ceilingz - th%floorz >= th%height
  end function

  recursive subroutine squeeze_thing(th)
    type(mobj), pointer, intent(in) :: th
    type(mobj), pointer :: m, none
    if (thing_height_clip(th)) return
    if (th%health <= 0) then
      call set_state(th, s_gibs)
      th%flags = iand(th%flags, not(mf_solid))
      th%height = 0
      th%radius = 0
      return
    end if
    if (iand(th%flags, mf_dropped) /= 0) then
      call remove_mobj(th)
      return
    end if
    if (iand(th%flags, mf_shootable) == 0) return
    nofit = .true.
    if (crushing .and. iand(leveltime, 3) == 0) then
      nullify (none)
      call damage_mobj(th, none, none, 10)
      m => spawn_mobj(th%x, th%y, th%z + th%height/2, mt_blood)
      m%momx = shiftl(p_subrandom(), 12)
      m%momy = shiftl(p_subrandom(), 12)
    end if
  end subroutine

  recursive logical function change_sector(s, crunch) result(r)
    integer, intent(in) :: s, crunch
    type(mobj), pointer :: m
    integer :: x, y
    nofit = .false.
    crushing = crunch /= 0
    insqueeze = .true.
    do x = sectors(s)%bbl, sectors(s)%bbr
      do y = sectors(s)%bbb, sectors(s)%bbt
        m => cell_things(x, y)
        do while (associated(m))
          call squeeze_thing(m)
          m => m%bnext
        end do
      end do
    end do
    insqueeze = .false.
    r = nofit
  end function
