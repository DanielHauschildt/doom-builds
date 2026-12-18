! ---- chapter 05 §1, §2, §7: sides, openings, blockmap, traces ----

  integer function P_PointOnLineSide(x, y, ld)
    integer, intent(in) :: x, y, ld
    integer :: dx, dy, left, right, lx, ly
    lx = vertexes(lines(ld)%v1)%x; ly = vertexes(lines(ld)%v1)%y
    if (lines(ld)%dx == 0) then
      if (x <= lx) then
        P_PointOnLineSide = merge(1, 0, lines(ld)%dy > 0)
      else
        P_PointOnLineSide = merge(1, 0, lines(ld)%dy < 0)
      end if
      return
    end if
    if (lines(ld)%dy == 0) then
      if (y <= ly) then
        P_PointOnLineSide = merge(1, 0, lines(ld)%dx < 0)
      else
        P_PointOnLineSide = merge(1, 0, lines(ld)%dx > 0)
      end if
      return
    end if
    dx = x - lx
    dy = y - ly
    left = fixmul(shifta(lines(ld)%dy, FRACBITS), dx)
    right = fixmul(dy, shifta(lines(ld)%dx, FRACBITS))
    if (right < left) then
      P_PointOnLineSide = 0
    else
      P_PointOnLineSide = 1
    end if
  end function

  integer function P_PointOnDivlineSide(x, y, lx, ly, ldx, ldy)
    integer, intent(in) :: x, y, lx, ly, ldx, ldy
    integer :: dx, dy, left, right
    if (ldx == 0) then
      if (x <= lx) then
        P_PointOnDivlineSide = merge(1, 0, ldy > 0)
      else
        P_PointOnDivlineSide = merge(1, 0, ldy < 0)
      end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then
        P_PointOnDivlineSide = merge(1, 0, ldx < 0)
      else
        P_PointOnDivlineSide = merge(1, 0, ldx > 0)
      end if
      return
    end if
    dx = x - lx
    dy = y - ly
    if (ieor(ieor(ldy, ldx), ieor(dx, dy)) < 0) then
      if (ieor(ldy, dx) < 0) then
        P_PointOnDivlineSide = 1
      else
        P_PointOnDivlineSide = 0
      end if
      return
    end if
    left = fixmul(shifta(ldy, 8), shifta(dx, 8))
    right = fixmul(shifta(dy, 8), shifta(ldx, 8))
    if (right < left) then
      P_PointOnDivlineSide = 0
    else
      P_PointOnDivlineSide = 1
    end if
  end function

  ! side of a point for a BSP node (chapter 05 §1.3)
  integer function R_PointOnSide(x, y, nd)
    integer, intent(in) :: x, y, nd
    integer :: dx, dy, left, right, nx, ny, ndx, ndy
    nx = nodes(nd)%x; ny = nodes(nd)%y; ndx = nodes(nd)%dx; ndy = nodes(nd)%dy
    if (ndx == 0) then
      if (x <= nx) then
        R_PointOnSide = merge(1, 0, ndy > 0)
      else
        R_PointOnSide = merge(1, 0, ndy < 0)
      end if
      return
    end if
    if (ndy == 0) then
      if (y <= ny) then
        R_PointOnSide = merge(1, 0, ndx < 0)
      else
        R_PointOnSide = merge(1, 0, ndx > 0)
      end if
      return
    end if
    dx = x - nx
    dy = y - ny
    if (ieor(ieor(ndy, ndx), ieor(dx, dy)) < 0) then
      if (ieor(ndy, dx) < 0) then
        R_PointOnSide = 1
      else
        R_PointOnSide = 0
      end if
      return
    end if
    left = fixmul(shifta(ndy, FRACBITS), dx)
    right = fixmul(dy, shifta(ndx, FRACBITS))
    if (right < left) then
      R_PointOnSide = 0
    else
      R_PointOnSide = 1
    end if
  end function

  integer function R_PointInSubsector(x, y)
    integer, intent(in) :: x, y
    integer :: nodenum, side
    if (numnodes == 0) then
      R_PointInSubsector = 0
      return
    end if
    nodenum = numnodes - 1
    do while (iand(nodenum, 32768) == 0)
      side = R_PointOnSide(x, y, nodenum)
      nodenum = nodes(nodenum)%children(side)
    end do
    R_PointInSubsector = iand(nodenum, 32767)
  end function

  integer function sector_at(x, y)
    integer, intent(in) :: x, y
    sector_at = subsectors(R_PointInSubsector(x, y))%sector
  end function

  ! -1 if crossing, else side (chapter 05 §3.3)
  integer function P_BoxOnLineSide(box, ld)
    integer, intent(in) :: box(0:3), ld
    integer :: p, p2, lx, ly
    lx = vertexes(lines(ld)%v1)%x; ly = vertexes(lines(ld)%v1)%y
    select case (lines(ld)%slopetype)
    case (ST_HORIZONTAL)
      p = merge(1, 0, box(BOXTOP) > ly)
      p2 = merge(1, 0, box(BOXBOTTOM) > ly)
      if (lines(ld)%dx < 0) then
        p = ieor(p, 1); p2 = ieor(p2, 1)
      end if
    case (ST_VERTICAL)
      p = merge(1, 0, box(BOXRIGHT) < lx)
      p2 = merge(1, 0, box(BOXLEFT) < lx)
      if (lines(ld)%dy < 0) then
        p = ieor(p, 1); p2 = ieor(p2, 1)
      end if
    case (ST_POSITIVE)
      p = P_PointOnLineSide(box(BOXLEFT), box(BOXTOP), ld)
      p2 = P_PointOnLineSide(box(BOXRIGHT), box(BOXBOTTOM), ld)
    case default
      p = P_PointOnLineSide(box(BOXRIGHT), box(BOXTOP), ld)
      p2 = P_PointOnLineSide(box(BOXLEFT), box(BOXBOTTOM), ld)
    end select
    if (p == p2) then
      P_BoxOnLineSide = p
    else
      P_BoxOnLineSide = -1
    end if
  end function

  integer function P_InterceptVector(tx, ty, tdx, tdy, lx, ly, ldx, ldy)
    integer, intent(in) :: tx, ty, tdx, tdy, lx, ly, ldx, ldy
    integer :: num, den
    den = fixmul(shifta(ldy, 8), tdx) - fixmul(shifta(ldx, 8), tdy)
    if (den == 0) then
      P_InterceptVector = 0
      return
    end if
    num = fixmul(shifta(lx - tx, 8), ldy) + fixmul(shifta(ty - ly, 8), ldx)
    P_InterceptVector = fixdiv(num, den)
  end function

  subroutine P_LineOpening(ld)
    integer, intent(in) :: ld
    integer :: f, b
    if (lines(ld)%sidenum(1) == -1) then
      openrange = 0
      return
    end if
    f = lines(ld)%frontsector; b = lines(ld)%backsector
    if (sectors(f)%ceilingheight < sectors(b)%ceilingheight) then
      opentop = sectors(f)%ceilingheight
    else
      opentop = sectors(b)%ceilingheight
    end if
    if (sectors(f)%floorheight > sectors(b)%floorheight) then
      openbottom = sectors(f)%floorheight
      lowfloor = sectors(b)%floorheight
    else
      openbottom = sectors(b)%floorheight
      lowfloor = sectors(f)%floorheight
    end if
    openrange = opentop - openbottom
  end subroutine

  ! ---- links ----
  subroutine P_UnsetThingPosition(t)
    integer, intent(in) :: t
    integer :: bx, by
    if (iand(mobjs(t)%flags, MF_NOT_IN_SECTOR_LIST) == 0) then
      if (mobjs(t)%snext /= 0) mobjs(mobjs(t)%snext)%sprev = mobjs(t)%sprev
      if (mobjs(t)%sprev /= 0) then
        mobjs(mobjs(t)%sprev)%snext = mobjs(t)%snext
      else
        sectors(mobjs(t)%sector)%thinglist = mobjs(t)%snext
      end if
    end if
    if (iand(mobjs(t)%flags, MF_NOT_IN_BLOCKMAP) == 0) then
      if (mobjs(t)%bnext /= 0) mobjs(mobjs(t)%bnext)%bprev = mobjs(t)%bprev
      if (mobjs(t)%bprev /= 0) then
        mobjs(mobjs(t)%bprev)%bnext = mobjs(t)%bnext
      else
        bx = shifta(mobjs(t)%x - bmaporgx, MAPBLOCKSHIFT)
        by = shifta(mobjs(t)%y - bmaporgy, MAPBLOCKSHIFT)
        if (bx >= 0 .and. by >= 0 .and. bx < bmapwidth .and. by < bmapheight) then
          call set_blocklink(by * bmapwidth + bx, mobjs(t)%bnext)
        end if
      end if
    end if
  end subroutine

  subroutine set_blocklink(cell, v)
    integer, intent(in) :: cell, v
    if (cell >= 0 .and. cell < bmap_cells_alloc) blocklinks(cell) = v
  end subroutine
  integer function get_blocklink(cell)
    integer, intent(in) :: cell
    if (cell >= 0 .and. cell < bmap_cells_alloc) then
      get_blocklink = blocklinks(cell)
    else
      get_blocklink = 0
    end if
  end function

  subroutine P_SetThingPosition(t)
    integer, intent(in) :: t
    integer :: ss, sec, bx, by, link
    ss = R_PointInSubsector(mobjs(t)%x, mobjs(t)%y)
    mobjs(t)%subsector = ss
    sec = subsectors(ss)%sector
    mobjs(t)%sector = sec
    if (iand(mobjs(t)%flags, MF_NOT_IN_SECTOR_LIST) == 0) then
      mobjs(t)%sprev = 0
      mobjs(t)%snext = sectors(sec)%thinglist
      if (sectors(sec)%thinglist /= 0) mobjs(sectors(sec)%thinglist)%sprev = t
      sectors(sec)%thinglist = t
    end if
    if (iand(mobjs(t)%flags, MF_NOT_IN_BLOCKMAP) == 0) then
      bx = shifta(mobjs(t)%x - bmaporgx, MAPBLOCKSHIFT)
      by = shifta(mobjs(t)%y - bmaporgy, MAPBLOCKSHIFT)
      if (bx >= 0 .and. by >= 0 .and. bx < bmapwidth .and. by < bmapheight) then
        link = get_blocklink(by * bmapwidth + bx)
        mobjs(t)%bprev = 0
        mobjs(t)%bnext = link
        if (link /= 0) mobjs(link)%bprev = t
        call set_blocklink(by * bmapwidth + bx, t)
      else
        mobjs(t)%bnext = 0; mobjs(t)%bprev = 0
      end if
    end if
  end subroutine

  ! ---- block iterators. mode selects the callback ----
  recursive logical function P_BlockLinesIterator(x, y, mode)
    integer, intent(in) :: x, y, mode
    integer :: offset, ld
    P_BlockLinesIterator = .true.
    if (x < 0 .or. y < 0 .or. x >= bmapwidth .or. y >= bmapheight) return
    offset = y * bmapwidth + x
    offset = blockmaplump(4 + offset)
    do
      ld = blockmaplump(offset)
      if (ld == -1) exit
      offset = offset + 1
      if (lines(ld)%validcount == validcount) cycle
      lines(ld)%validcount = validcount
      if (.not. line_callback(mode, ld)) then
        P_BlockLinesIterator = .false.
        return
      end if
    end do
  end function

  recursive logical function P_BlockThingsIterator(x, y, mode)
    integer, intent(in) :: x, y, mode
    integer :: m
    P_BlockThingsIterator = .true.
    if (x < 0 .or. y < 0 .or. x >= bmapwidth .or. y >= bmapheight) return
    m = get_blocklink(y * bmapwidth + x)
    do while (m /= 0)
      if (.not. thing_callback(mode, m)) then
        P_BlockThingsIterator = .false.
        return
      end if
      m = mobjs(m)%bnext
    end do
  end function

  ! ---- traces (chapter 05 §7) ----
  subroutine add_intercept(frac, isline, d)
    integer, intent(in) :: frac, d
    logical, intent(in) :: isline
    integer :: kind, lo, hi
    integer, allocatable :: t1(:), t2(:)
    logical, allocatable :: t3(:)
    if (numintercepts >= size(ic_frac)) then
      allocate(t1(size(ic_frac) * 2), t2(size(ic_frac) * 2), t3(size(ic_frac) * 2))
      t1(1:numintercepts) = ic_frac(1:numintercepts)
      t2(1:numintercepts) = ic_d(1:numintercepts)
      t3(1:numintercepts) = ic_isline(1:numintercepts)
      call move_alloc(t1, ic_frac); call move_alloc(t2, ic_d); call move_alloc(t3, ic_isline)
    end if
    numintercepts = numintercepts + 1
    ic_frac(numintercepts) = frac
    ic_isline(numintercepts) = isline
    ic_d(numintercepts) = d
    ! chapter 05 §14.2: overflow effects
    if (numintercepts > 130) then
      kind = merge(1, 0, isline)
      lo = wrap16(iand(frac, 65535)); hi = wrap16(ishft(frac, -16))
      select case (numintercepts)
      case (131)
        openbottom = kind
      case (143)
        bulletslope = kind
      case (145)
        playerstarts(3, 0) = lo; playerstarts(4, 0) = hi; playerstarts(5, 0) = kind
        playerstarts(1, 1) = 0
      case (146)
        playerstarts(4, 1) = lo; playerstarts(5, 1) = hi
        playerstarts(1, 2) = kind; playerstarts(2, 2) = 0
      case (147)
        playerstarts(5, 2) = lo
        playerstarts(1, 3) = hi; playerstarts(2, 3) = kind; playerstarts(3, 3) = 0
      case (148)
        bmapwidth = kind
      case (149)
        bmaporgx = frac; bmaporgy = kind
      case (150)
        bmapheight = frac
      end select
    end if
  end subroutine

  recursive logical function PIT_AddLineIntercepts(ld)
    integer, intent(in) :: ld
    integer :: s1, s2, frac
    PIT_AddLineIntercepts = .true.
    if (trace_dx > 16 * FRACUNIT .or. trace_dy > 16 * FRACUNIT .or. trace_dx < -16 * FRACUNIT .or. &
         trace_dy < -16 * FRACUNIT) then
      s1 = P_PointOnDivlineSide(vertexes(lines(ld)%v1)%x, vertexes(lines(ld)%v1)%y, trace_x, trace_y, trace_dx, trace_dy)
      s2 = P_PointOnDivlineSide(vertexes(lines(ld)%v2)%x, vertexes(lines(ld)%v2)%y, trace_x, trace_y, trace_dx, trace_dy)
    else
      s1 = P_PointOnLineSide(trace_x, trace_y, ld)
      s2 = P_PointOnLineSide(trace_x + trace_dx, trace_y + trace_dy, ld)
    end if
    if (s1 == s2) return
    frac = P_InterceptVector(trace_x, trace_y, trace_dx, trace_dy, vertexes(lines(ld)%v1)%x, &
         vertexes(lines(ld)%v1)%y, lines(ld)%dx, lines(ld)%dy)
    if (frac < 0) return
    call add_intercept(frac, .true., ld)
  end function

  recursive logical function PIT_AddThingIntercepts(t)
    integer, intent(in) :: t
    integer :: x1, y1, x2, y2, s1, s2, frac, r
    logical :: tracepositive
    PIT_AddThingIntercepts = .true.
    tracepositive = ieor(trace_dx, trace_dy) > 0
    r = mobjs(t)%radius
    if (tracepositive) then
      x1 = mobjs(t)%x - r; y1 = mobjs(t)%y + r
      x2 = mobjs(t)%x + r; y2 = mobjs(t)%y - r
    else
      x1 = mobjs(t)%x - r; y1 = mobjs(t)%y - r
      x2 = mobjs(t)%x + r; y2 = mobjs(t)%y + r
    end if
    s1 = P_PointOnDivlineSide(x1, y1, trace_x, trace_y, trace_dx, trace_dy)
    s2 = P_PointOnDivlineSide(x2, y2, trace_x, trace_y, trace_dx, trace_dy)
    if (s1 == s2) return
    frac = P_InterceptVector(trace_x, trace_y, trace_dx, trace_dy, x1, y1, x2 - x1, y2 - y1)
    if (frac < 0) return
    call add_intercept(frac, .false., t)
  end function

  recursive logical function P_PathTraverse(x1in, y1in, x2in, y2in, addlines, addthings, mode)
    integer, intent(in) :: x1in, y1in, x2in, y2in, mode
    logical, intent(in) :: addlines, addthings
    integer :: x1, y1, x2, y2, xt1, yt1, xt2, yt2, mapxstep, mapystep, partial, xstep, ystep
    integer :: xintercept, yintercept, mapx, mapy, count
    x1 = x1in; y1 = y1in; x2 = x2in; y2 = y2in
    validcount = validcount + 1
    numintercepts = 0
    if (iand(x1 - bmaporgx, MAPBLOCKSIZE - 1) == 0) x1 = x1 + FRACUNIT
    if (iand(y1 - bmaporgy, MAPBLOCKSIZE - 1) == 0) y1 = y1 + FRACUNIT
    trace_x = x1; trace_y = y1
    trace_dx = x2 - x1; trace_dy = y2 - y1
    x1 = x1 - bmaporgx; y1 = y1 - bmaporgy
    xt1 = shifta(x1, MAPBLOCKSHIFT); yt1 = shifta(y1, MAPBLOCKSHIFT)
    x2 = x2 - bmaporgx; y2 = y2 - bmaporgy
    xt2 = shifta(x2, MAPBLOCKSHIFT); yt2 = shifta(y2, MAPBLOCKSHIFT)
    if (xt2 > xt1) then
      mapxstep = 1
      partial = FRACUNIT - iand(shifta(x1, 7), FRACUNIT - 1)
      ystep = fixdiv(y2 - y1, abs(x2 - x1))
    else if (xt2 < xt1) then
      mapxstep = -1
      partial = iand(shifta(x1, 7), FRACUNIT - 1)
      ystep = fixdiv(y2 - y1, abs(x2 - x1))
    else
      mapxstep = 0
      partial = FRACUNIT
      ystep = 256 * FRACUNIT
    end if
    yintercept = shifta(y1, 7) + fixmul(partial, ystep)
    if (yt2 > yt1) then
      mapystep = 1
      partial = FRACUNIT - iand(shifta(y1, 7), FRACUNIT - 1)
      xstep = fixdiv(x2 - x1, abs(y2 - y1))
    else if (yt2 < yt1) then
      mapystep = -1
      partial = iand(shifta(y1, 7), FRACUNIT - 1)
      xstep = fixdiv(x2 - x1, abs(y2 - y1))
    else
      mapystep = 0
      partial = FRACUNIT
      xstep = 256 * FRACUNIT
    end if
    xintercept = shifta(x1, 7) + fixmul(partial, xstep)
    mapx = xt1; mapy = yt1
    do count = 0, 63
      if (addlines) then
        if (.not. P_BlockLinesIterator(mapx, mapy, CB_ADDLINES)) then
          P_PathTraverse = .false.
          return
        end if
      end if
      if (addthings) then
        if (.not. P_BlockThingsIterator(mapx, mapy, CB_ADDTHINGS)) then
          P_PathTraverse = .false.
          return
        end if
      end if
      if (mapx == xt2 .and. mapy == yt2) exit
      if (shifta(yintercept, FRACBITS) == mapy) then
        yintercept = yintercept + ystep
        mapx = mapx + mapxstep
      else if (shifta(xintercept, FRACBITS) == mapx) then
        xintercept = xintercept + xstep
        mapy = mapy + mapystep
      end if
    end do
    P_PathTraverse = P_TraverseIntercepts(mode, FRACUNIT)
  end function

  recursive logical function P_TraverseIntercepts(mode, maxfrac)
    integer, intent(in) :: mode, maxfrac
    integer :: count, dist, i, best
    count = numintercepts
    do while (count > 0)
      count = count - 1
      dist = MAXINT
      best = 0
      do i = 1, numintercepts
        if (ic_frac(i) < dist) then
          dist = ic_frac(i)
          best = i
        end if
      end do
      if (dist > maxfrac) then
        P_TraverseIntercepts = .true.
        return
      end if
      if (best == 0) exit
      if (.not. traverse_callback(mode, best)) then
        P_TraverseIntercepts = .false.
        return
      end if
      ic_frac(best) = MAXINT
    end do
    P_TraverseIntercepts = .true.
  end function
