  ! ===== p_maputl: geometry helpers, blockmap links, path traversal (chapter 05) =====
  integer function P_PointOnLineSide(x, y, li) result(r)
    integer, intent(in) :: x, y, li
    integer :: dx, dy, left, right
    associate (l => lines(li))
      if (l%dx == 0) then
        if (x <= l%x1) then
          r = merge(1, 0, l%dy > 0)
        else
          r = merge(1, 0, l%dy < 0)
        end if
        return
      end if
      if (l%dy == 0) then
        if (y <= l%y1) then
          r = merge(1, 0, l%dx < 0)
        else
          r = merge(1, 0, l%dx > 0)
        end if
        return
      end if
      dx = x - l%x1; dy = y - l%y1
      left = FixedMul(shifta(l%dy, 16), dx)
      right = FixedMul(dy, shifta(l%dx, 16))
      r = merge(0, 1, right < left)
    end associate
  end function

  integer function P_BoxOnLineSide(box, li) result(r)
    integer, intent(in) :: box(0:3), li
    integer :: p1, p2
    associate (l => lines(li))
      select case (l%slopetype)
      case (ST_HORIZONTAL)
        p1 = merge(1, 0, box(BOXTOP) > l%y1); p2 = merge(1, 0, box(BOXBOTTOM) > l%y1)
        if (l%dx < 0) then
          p1 = 1 - p1; p2 = 1 - p2
        end if
      case (ST_VERTICAL)
        p1 = merge(1, 0, box(BOXRIGHT) < l%x1); p2 = merge(1, 0, box(BOXLEFT) < l%x1)
        if (l%dy < 0) then
          p1 = 1 - p1; p2 = 1 - p2
        end if
      case (ST_POSITIVE)
        p1 = P_PointOnLineSide(box(BOXLEFT), box(BOXTOP), li)
        p2 = P_PointOnLineSide(box(BOXRIGHT), box(BOXBOTTOM), li)
      case default
        p1 = P_PointOnLineSide(box(BOXRIGHT), box(BOXTOP), li)
        p2 = P_PointOnLineSide(box(BOXLEFT), box(BOXBOTTOM), li)
      end select
    end associate
    r = merge(p1, -1, p1 == p2)
  end function

  integer function P_PointOnDivlineSide(x, y, l) result(r)
    integer, intent(in) :: x, y
    type(divline_t), intent(in) :: l
    integer :: dx, dy, left, right
    if (l%dx == 0) then
      if (x <= l%x) then
        r = merge(1, 0, l%dy > 0)
      else
        r = merge(1, 0, l%dy < 0)
      end if
      return
    end if
    if (l%dy == 0) then
      if (y <= l%y) then
        r = merge(1, 0, l%dx < 0)
      else
        r = merge(1, 0, l%dx > 0)
      end if
      return
    end if
    dx = x - l%x; dy = y - l%y
    if (ieor(ieor(l%dy, l%dx), ieor(dx, dy)) < 0) then
      r = merge(1, 0, ieor(l%dy, dx) < 0)
      return
    end if
    left = FixedMul(shifta(l%dy, 8), shifta(dx, 8))
    right = FixedMul(shifta(dy, 8), shifta(l%dx, 8))
    r = merge(0, 1, right < left)
  end function

  integer function P_InterceptVector(v2, v1) result(r)
    type(divline_t), intent(in) :: v2, v1
    integer :: num, den
    den = FixedMul(shifta(v1%dy, 8), v2%dx) - FixedMul(shifta(v1%dx, 8), v2%dy)
    if (den == 0) then
      r = 0
      return
    end if
    num = FixedMul(shifta(v1%x - v2%x, 8), v1%dy) + FixedMul(shifta(v2%y - v1%y, 8), v1%dx)
    r = FixedDiv(num, den)
  end function

  subroutine P_LineOpening(li)
    integer, intent(in) :: li
    integer :: f, b
    if (lines(li)%sidenum(1) == -1) then
      openrange = 0
      return
    end if
    f = lines(li)%front; b = lines(li)%back
    opentop = min(sectors(f)%ceilingheight, sectors(b)%ceilingheight)
    if (sectors(f)%floorheight > sectors(b)%floorheight) then
      openbottom = sectors(f)%floorheight; lowfloor = sectors(b)%floorheight
    else
      openbottom = sectors(b)%floorheight; lowfloor = sectors(f)%floorheight
    end if
    openrange = opentop - openbottom
  end subroutine

  integer function R_PointOnSide(x, y, nd) result(r)
    integer, intent(in) :: x, y, nd
    integer :: dx, dy, left, right
    associate (n => nodes(nd))
      if (n%dx == 0) then
        if (x <= n%x) then
          r = merge(1, 0, n%dy > 0)
        else
          r = merge(1, 0, n%dy < 0)
        end if
        return
      end if
      if (n%dy == 0) then
        if (y <= n%y) then
          r = merge(1, 0, n%dx < 0)
        else
          r = merge(1, 0, n%dx > 0)
        end if
        return
      end if
      dx = x - n%x; dy = y - n%y
      if (ieor(ieor(n%dy, n%dx), ieor(dx, dy)) < 0) then
        r = merge(1, 0, ieor(n%dy, dx) < 0)
        return
      end if
      left = FixedMul(shifta(n%dy, 16), dx)
      right = FixedMul(dy, shifta(n%dx, 16))
      r = merge(0, 1, right < left)
    end associate
  end function

  integer function R_PointInSubsector(x, y) result(r)
    integer, intent(in) :: x, y
    if (numnodes == 0) then
      r = 0
      return
    end if
    r = numnodes - 1
    do while (iand(r, NF_SUBSECTOR) == 0)
      r = nodes(r)%children(R_PointOnSide(x, y, r))
    end do
    r = iand(r, NF_SUBSECTOR-1)
  end function

  integer function mo_sector(mo)
    type(mobj_t), intent(in) :: mo
    mo_sector = subsectors(mo%subsector)%sector
  end function

  subroutine P_UnsetThingPosition(thing)
    type(mobj_t), target :: thing
    integer :: bx, by
    if (iand(thing%flags, MF_NOSECTOR) == 0) then
      if (associated(thing%snext)) thing%snext%sprev => thing%sprev
      if (associated(thing%sprev)) then
        thing%sprev%snext => thing%snext
      else
        sectors(mo_sector(thing))%thinglist => thing%snext
      end if
    end if
    if (iand(thing%flags, MF_NOBLOCKMAP) == 0) then
      if (associated(thing%bnext)) thing%bnext%bprev => thing%bprev
      if (associated(thing%bprev)) then
        thing%bprev%bnext => thing%bnext
      else
        bx = shifta(thing%x - bmaporgx, 23); by = shifta(thing%y - bmaporgy, 23)
        if (bx >= 0 .and. bx < bmapwidth .and. by >= 0 .and. by < bmapheight) blocklinks(by*bmapwidth+bx)%p => thing%bnext
      end if
    end if
  end subroutine

  subroutine P_SetThingPosition(thing)
    type(mobj_t), target :: thing
    integer :: bx, by, s, k
    thing%subsector = R_PointInSubsector(thing%x, thing%y)
    if (iand(thing%flags, MF_NOSECTOR) == 0) then
      s = mo_sector(thing)
      thing%sprev => null(); thing%snext => sectors(s)%thinglist
      if (associated(sectors(s)%thinglist)) sectors(s)%thinglist%sprev => thing
      sectors(s)%thinglist => thing
    end if
    if (iand(thing%flags, MF_NOBLOCKMAP) == 0) then
      bx = shifta(thing%x - bmaporgx, 23); by = shifta(thing%y - bmaporgy, 23)
      if (bx >= 0 .and. bx < bmapwidth .and. by >= 0 .and. by < bmapheight) then
        k = by*bmapwidth + bx
        thing%bprev => null(); thing%bnext => blocklinks(k)%p
        if (associated(blocklinks(k)%p)) blocklinks(k)%p%bprev => thing
        blocklinks(k)%p => thing
      else
        thing%bnext => null(); thing%bprev => null()
      end if
    end if
  end subroutine

  logical function P_BlockLinesIterator(x, y, func) result(r)
    integer, intent(in) :: x, y
    procedure(line_fn) :: func
    integer :: k, li
    r = .true.
    if (x < 0 .or. y < 0 .or. x >= bmapwidth .or. y >= bmapheight) return
    k = blockmaplump(4 + y*bmapwidth + x)
    do
      li = blockmaplump(k)
      if (li == -1) exit
      k = k + 1
      if (lines(li)%validcount == validcount) cycle
      lines(li)%validcount = validcount
      if (.not. func(li)) then
        r = .false.
        return
      end if
    end do
  end function

  logical function P_BlockThingsIterator(x, y, func) result(r)
    integer, intent(in) :: x, y
    procedure(thing_fn) :: func
    type(mobj_t), pointer :: mo
    r = .true.
    if (x < 0 .or. y < 0 .or. x >= bmapwidth .or. y >= bmapheight) return
    mo => blocklinks(y*bmapwidth+x)%p
    do while (associated(mo))
      if (.not. func(mo)) then
        r = .false.
        return
      end if
      mo => mo%bnext
    end do
  end function

  ! emulate the DOS memory layout after intercepts[128] (chapter 05 quirk 7)
  subroutine InterceptsOverrun(n)
    integer, intent(in) :: n
    integer :: loc
    if (n <= 128) return
    loc = (n - 129)*12
    call ovr_write(loc, intercepts(n)%frac)
    call ovr_write(loc+4, merge(1, 0, intercepts(n)%isaline))
    call ovr_write(loc+8, 0)
  end subroutine

  subroutine ovr_write(loc, v)
    integer, intent(in) :: loc, v
    integer, parameter :: lens(22) = [4,4,4,4,4,4,4,4,120,8,4,4,4,4,40,4,4,4,4,4,4,4]
    integer :: i, off
    off = 0
    do i = 1, 22
      if (off + lens(i) > loc) exit
      off = off + lens(i)
    end do
    select case (i)
    case (4); lowfloor = v
    case (5); openbottom = v
    case (6); opentop = v
    case (7); openrange = v
    case (11); bulletslope = v
    case (15)
      call ps_write((loc-off)/2, sx16(v)); call ps_write((loc-off)/2+1, shifta(v, 16))
    case (17); bmapwidth = v
    case (19); bmaporgx = v
    case (20); bmaporgy = v
    case (22); bmapheight = v
    end select
  end subroutine
  pure integer function sx16(v)
    integer, intent(in) :: v
    sx16 = shifta(shiftl(v, 16), 16)
  end function
  subroutine ps_write(i, v)
    integer, intent(in) :: i, v
    if (i > 19) return
    select case (mod(i, 5))
    case (0); playerstarts(i/5)%x = v
    case (1); playerstarts(i/5)%y = v
    case (2); playerstarts(i/5)%angle = v
    case (3); playerstarts(i/5)%type = v
    case (4); playerstarts(i/5)%options = v
    end select
  end subroutine

  logical function PIT_AddLineIntercepts(li) result(r)
    integer, value :: li
    type(divline_t) :: dl
    integer :: s1, s2, frac
    r = .true.
    if (trace%dx > 16*FRACUNIT .or. trace%dy > 16*FRACUNIT .or. trace%dx < -16*FRACUNIT .or. trace%dy < -16*FRACUNIT) then
      s1 = P_PointOnDivlineSide(lines(li)%x1, lines(li)%y1, trace)
      s2 = P_PointOnDivlineSide(lines(li)%x2, lines(li)%y2, trace)
    else
      s1 = P_PointOnLineSide(trace%x, trace%y, li)
      s2 = P_PointOnLineSide(trace%x + trace%dx, trace%y + trace%dy, li)
    end if
    if (s1 == s2) return
    dl = divline_t(lines(li)%x1, lines(li)%y1, lines(li)%dx, lines(li)%dy)
    frac = P_InterceptVector(trace, dl)
    if (frac < 0) return
    if (earlyout .and. frac < FRACUNIT .and. lines(li)%back == -1) then
      r = .false.
      return
    end if
    if (intercept_n >= INTERCEPTSMAX) call I_Error('too many intercepts')
    intercepts(intercept_n)%frac = frac
    intercepts(intercept_n)%isaline = .true.
    intercepts(intercept_n)%line = li
    call InterceptsOverrun(intercept_n)
    intercept_n = intercept_n + 1
  end function

  logical function PIT_AddThingIntercepts(thing) result(r)
    type(mobj_t), target :: thing
    type(divline_t) :: dl
    integer :: x1, y1, x2, y2, s1, s2, frac
    r = .true.
    x1 = thing%x - thing%radius; x2 = thing%x + thing%radius
    if (ieor(trace%dx, trace%dy) > 0) then
      y1 = thing%y + thing%radius; y2 = thing%y - thing%radius
    else
      y1 = thing%y - thing%radius; y2 = thing%y + thing%radius
    end if
    s1 = P_PointOnDivlineSide(x1, y1, trace)
    s2 = P_PointOnDivlineSide(x2, y2, trace)
    if (s1 == s2) return
    dl = divline_t(x1, y1, x2-x1, y2-y1)
    frac = P_InterceptVector(trace, dl)
    if (frac < 0) return
    if (intercept_n >= INTERCEPTSMAX) call I_Error('too many intercepts')
    intercepts(intercept_n)%frac = frac
    intercepts(intercept_n)%isaline = .false.
    intercepts(intercept_n)%thing => thing
    call InterceptsOverrun(intercept_n)
    intercept_n = intercept_n + 1
  end function

  logical function P_TraverseIntercepts(func, maxfrac) result(r)
    procedure(trav_fn) :: func
    integer, intent(in) :: maxfrac
    type(intercept_t) :: in
    integer :: count, dist, i, k
    count = intercept_n
    k = 0
    r = .true.
    do while (count > 0)
      count = count - 1
      dist = MAXINT
      do i = 0, intercept_n-1
        if (intercepts(i)%frac < dist) then
          dist = intercepts(i)%frac; k = i
        end if
      end do
      if (dist > maxfrac) return
      in = intercepts(k)
      if (.not. func(in)) then
        r = .false.
        return
      end if
      intercepts(k)%frac = MAXINT
    end do
  end function

  logical function P_PathTraverse(ax1, ay1, ax2, ay2, addlines, addthings, trav) result(r)
    integer, intent(in) :: ax1, ay1, ax2, ay2
    logical, intent(in) :: addlines, addthings
    procedure(trav_fn) :: trav
    integer :: x1, y1, x2, y2, xt1, yt1, xt2, yt2, xstep, ystep, partial, xi, yi, mapx, mapy, mapxstep, mapystep, count
    earlyout = .false.
    validcount = validcount + 1
    intercept_n = 0
    x1 = ax1; y1 = ay1; x2 = ax2; y2 = ay2
    if (iand(x1 - bmaporgx, 128*FRACUNIT-1) == 0) x1 = x1 + FRACUNIT
    if (iand(y1 - bmaporgy, 128*FRACUNIT-1) == 0) y1 = y1 + FRACUNIT
    trace = divline_t(x1, y1, x2-x1, y2-y1)
    x1 = x1 - bmaporgx; y1 = y1 - bmaporgy; xt1 = shifta(x1, 23); yt1 = shifta(y1, 23)
    x2 = x2 - bmaporgx; y2 = y2 - bmaporgy; xt2 = shifta(x2, 23); yt2 = shifta(y2, 23)
    if (xt2 > xt1) then
      mapxstep = 1; partial = FRACUNIT - iand(shifta(x1, 7), 65535)
      ystep = FixedDiv(y2-y1, abs(x2-x1))
    else if (xt2 < xt1) then
      mapxstep = -1; partial = iand(shifta(x1, 7), 65535)
      ystep = FixedDiv(y2-y1, abs(x2-x1))
    else
      mapxstep = 0; partial = FRACUNIT; ystep = 256*FRACUNIT
    end if
    yi = shifta(y1, 7) + FixedMul(partial, ystep)
    if (yt2 > yt1) then
      mapystep = 1; partial = FRACUNIT - iand(shifta(y1, 7), 65535)
      xstep = FixedDiv(x2-x1, abs(y2-y1))
    else if (yt2 < yt1) then
      mapystep = -1; partial = iand(shifta(y1, 7), 65535)
      xstep = FixedDiv(x2-x1, abs(y2-y1))
    else
      mapystep = 0; partial = FRACUNIT; xstep = 256*FRACUNIT
    end if
    xi = shifta(x1, 7) + FixedMul(partial, xstep)
    mapx = xt1; mapy = yt1
    r = .false.
    do count = 0, 63
      if (addlines) then
        if (.not. P_BlockLinesIterator(mapx, mapy, PIT_AddLineIntercepts)) return
      end if
      if (addthings) then
        if (.not. P_BlockThingsIterator(mapx, mapy, PIT_AddThingIntercepts)) return
      end if
      if (mapx == xt2 .and. mapy == yt2) exit
      if (shifta(yi, 16) == mapy) then
        yi = yi + ystep; mapx = mapx + mapxstep
      else if (shifta(xi, 16) == mapx) then
        xi = xi + xstep; mapy = mapy + mapystep
      end if
    end do
    r = P_TraverseIntercepts(trav, FRACUNIT)
  end function
