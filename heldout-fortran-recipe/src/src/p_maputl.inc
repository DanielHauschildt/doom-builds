  ! ---------------------------------------------------------------- map utilities (chapter 05 sections 1, 2, 7, 13)
  integer function point_on_line_side(x, y, ld)
    integer(int32), intent(in) :: x, y
    integer, intent(in) :: ld
    integer(int32) :: dx, dy, left, right, lx, ly
    lx = vertexes(lines(ld)%v1)%x; ly = vertexes(lines(ld)%v1)%y
    if (lines(ld)%dx == 0) then
      if (x <= lx) then
        point_on_line_side = merge(1, 0, lines(ld)%dy > 0)
      else
        point_on_line_side = merge(1, 0, lines(ld)%dy < 0)
      end if
      return
    end if
    if (lines(ld)%dy == 0) then
      if (y <= ly) then
        point_on_line_side = merge(1, 0, lines(ld)%dx < 0)
      else
        point_on_line_side = merge(1, 0, lines(ld)%dx > 0)
      end if
      return
    end if
    dx = x - lx; dy = y - ly
    left = fmul(shifta(lines(ld)%dy, 16), dx)
    right = fmul(dy, shifta(lines(ld)%dx, 16))
    if (right < left) then
      point_on_line_side = 0
    else
      point_on_line_side = 1
    end if
  end function

  integer function box_on_line_side(box, ld)
    integer(int32), intent(in) :: box(4)
    integer, intent(in) :: ld
    integer :: p1, p2
    integer(int32) :: lx, ly
    lx = vertexes(lines(ld)%v1)%x; ly = vertexes(lines(ld)%v1)%y
    select case (lines(ld)%slopetype)
    case (ST_HORIZONTAL)
      p1 = merge(1, 0, box(BOXTOP) > ly); p2 = merge(1, 0, box(BOXBOTTOM) > ly)
      if (lines(ld)%dx < 0) then
        p1 = ieor(p1, 1); p2 = ieor(p2, 1)
      end if
    case (ST_VERTICAL)
      p1 = merge(1, 0, box(BOXRIGHT) < lx); p2 = merge(1, 0, box(BOXLEFT) < lx)
      if (lines(ld)%dy < 0) then
        p1 = ieor(p1, 1); p2 = ieor(p2, 1)
      end if
    case (ST_POSITIVE)
      p1 = point_on_line_side(box(BOXLEFT), box(BOXTOP), ld)
      p2 = point_on_line_side(box(BOXRIGHT), box(BOXBOTTOM), ld)
    case default
      p1 = point_on_line_side(box(BOXRIGHT), box(BOXTOP), ld)
      p2 = point_on_line_side(box(BOXLEFT), box(BOXBOTTOM), ld)
    end select
    if (p1 == p2) then
      box_on_line_side = p1
    else
      box_on_line_side = -1
    end if
  end function

  integer function point_on_divline_side(x, y, lx, ly, ldx, ldy)
    integer(int32), intent(in) :: x, y, lx, ly, ldx, ldy
    integer(int32) :: dx, dy, left, right
    if (ldx == 0) then
      if (x <= lx) then
        point_on_divline_side = merge(1, 0, ldy > 0)
      else
        point_on_divline_side = merge(1, 0, ldy < 0)
      end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then
        point_on_divline_side = merge(1, 0, ldx < 0)
      else
        point_on_divline_side = merge(1, 0, ldx > 0)
      end if
      return
    end if
    dx = x - lx; dy = y - ly
    if (ieor(ieor(ldy, ldx), ieor(dx, dy)) < 0) then
      if (ieor(ldy, dx) < 0) then
        point_on_divline_side = 1
      else
        point_on_divline_side = 0
      end if
      return
    end if
    left = fmul(shifta(ldy, 8), shifta(dx, 8))
    right = fmul(shifta(dy, 8), shifta(ldx, 8))
    if (right < left) then
      point_on_divline_side = 0
    else
      point_on_divline_side = 1
    end if
  end function

  integer function point_on_node_side(x, y, nd)
    integer(int32), intent(in) :: x, y
    integer, intent(in) :: nd
    integer(int32) :: dx, dy, left, right, lx, ly, ldx, ldy
    lx = nodes(nd)%x; ly = nodes(nd)%y; ldx = nodes(nd)%dx; ldy = nodes(nd)%dy
    if (ldx == 0) then
      if (x <= lx) then
        point_on_node_side = merge(1, 0, ldy > 0)
      else
        point_on_node_side = merge(1, 0, ldy < 0)
      end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then
        point_on_node_side = merge(1, 0, ldx < 0)
      else
        point_on_node_side = merge(1, 0, ldx > 0)
      end if
      return
    end if
    dx = x - lx; dy = y - ly
    if (ieor(ieor(ldy, ldx), ieor(dx, dy)) < 0) then
      if (ieor(ldy, dx) < 0) then
        point_on_node_side = 1
      else
        point_on_node_side = 0
      end if
      return
    end if
    left = fmul(shifta(ldy, 16), dx)
    right = fmul(dy, shifta(ldx, 16))
    if (right < left) then
      point_on_node_side = 0
    else
      point_on_node_side = 1
    end if
  end function

  integer function point_in_subsector(x, y)
    integer(int32), intent(in) :: x, y
    integer :: nodenum, side
    if (numnodes == 0) then
      point_in_subsector = 0
      return
    end if
    nodenum = numnodes - 1
    do while (iand(nodenum, 32768) == 0)
      side = point_on_node_side(x, y, nodenum)
      nodenum = nodes(nodenum)%children(side + 1)
    end do
    point_in_subsector = iand(nodenum, 32767)
  end function

  integer function sector_at(x, y)
    integer(int32), intent(in) :: x, y
    sector_at = subsectors(point_in_subsector(x, y))%sector
  end function

  integer(int32) function intercept_vector(tx, ty, tdx, tdy, lx, ly, ldx, ldy)
    integer(int32), intent(in) :: tx, ty, tdx, tdy, lx, ly, ldx, ldy
    integer(int32) :: den, num
    den = fmul(shifta(ldy, 8), tdx) - fmul(shifta(ldx, 8), tdy)
    if (den == 0) then
      intercept_vector = 0
      return
    end if
    num = fmul(shifta(lx - tx, 8), ldy) + fmul(shifta(ty - ly, 8), ldx)
    intercept_vector = fdiv(num, den)
  end function

  subroutine line_opening(ld)
    integer, intent(in) :: ld
    integer :: f, b
    if (lines(ld)%sidenum(2) == -1) then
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

  ! ---------------------------------------------------------------- linking
  subroutine unset_thing_position(t)
    integer, intent(in) :: t
    integer :: bx, by, idx
    if (iand(mo(t)%flags, MF_NOT_IN_SECTOR_LIST) == 0) then
      if (mo(t)%snext /= 0) mo(mo(t)%snext)%sprev = mo(t)%sprev
      if (mo(t)%sprev /= 0) then
        mo(mo(t)%sprev)%snext = mo(t)%snext
      else
        sectors(subsectors(mo(t)%subsector)%sector)%thinglist = mo(t)%snext
      end if
    end if
    if (iand(mo(t)%flags, MF_NOT_IN_BLOCKMAP) == 0) then
      if (mo(t)%bnext /= 0) mo(mo(t)%bnext)%bprev = mo(t)%bprev
      if (mo(t)%bprev /= 0) then
        mo(mo(t)%bprev)%bnext = mo(t)%bnext
      else
        bx = shifta(mo(t)%x - bmaporgx, MAPBLOCKSHIFT)
        by = shifta(mo(t)%y - bmaporgy, MAPBLOCKSHIFT)
        if (bx >= 0 .and. by >= 0 .and. bx < bmapwidth .and. by < bmapheight) then
          idx = by * bmapwidth + bx
          if (idx >= 0 .and. idx < nblocklinks) blocklinks(idx) = mo(t)%bnext
        end if
      end if
    end if
  end subroutine

  subroutine set_thing_position(t)
    integer, intent(in) :: t
    integer :: ss, sec, bx, by, idx
    ss = point_in_subsector(mo(t)%x, mo(t)%y)
    mo(t)%subsector = ss
    if (iand(mo(t)%flags, MF_NOT_IN_SECTOR_LIST) == 0) then
      sec = subsectors(ss)%sector
      mo(t)%sprev = 0
      mo(t)%snext = sectors(sec)%thinglist
      if (sectors(sec)%thinglist /= 0) mo(sectors(sec)%thinglist)%sprev = t
      sectors(sec)%thinglist = t
    end if
    if (iand(mo(t)%flags, MF_NOT_IN_BLOCKMAP) == 0) then
      bx = shifta(mo(t)%x - bmaporgx, MAPBLOCKSHIFT)
      by = shifta(mo(t)%y - bmaporgy, MAPBLOCKSHIFT)
      idx = -1
      if (bx >= 0 .and. by >= 0 .and. bx < bmapwidth .and. by < bmapheight) idx = by * bmapwidth + bx
      if (idx >= 0 .and. idx < nblocklinks) then
        mo(t)%bprev = 0
        mo(t)%bnext = blocklinks(idx)
        if (blocklinks(idx) /= 0) mo(blocklinks(idx))%bprev = t
        blocklinks(idx) = t
      else
        mo(t)%bnext = 0; mo(t)%bprev = 0
      end if
    end if
  end subroutine

  integer function mobj_sector(t)
    integer, intent(in) :: t
    mobj_sector = subsectors(mo(t)%subsector)%sector
  end function

  ! ---------------------------------------------------------------- block iterators
  ! What a line or thing callback does is chosen by an integer code.
  logical function block_lines_iterator(x, y, code)
    integer, intent(in) :: x, y, code
    integer :: offset, list, ld
    block_lines_iterator = .true.
    if (x < 0 .or. y < 0 .or. x >= bmapwidth .or. y >= bmapheight) return
    offset = y * bmapwidth + x
    if (blockmapofs + offset >= size(blockmaplump) .or. blockmapofs + offset < 0) return
    list = blockmaplump(blockmapofs + offset)
    do
      if (list < 0 .or. list >= size(blockmaplump)) exit
      ld = blockmaplump(list)
      if (ld == -1) exit
      list = list + 1
      if (ld < 0 .or. ld >= numlines) cycle
      if (lines(ld)%validcount == validcount) cycle
      lines(ld)%validcount = validcount
      if (.not. line_callback(code, ld)) then
        block_lines_iterator = .false.
        return
      end if
    end do
  end function

  logical function block_things_iterator(x, y, code)
    integer, intent(in) :: x, y, code
    integer :: t, idx
    block_things_iterator = .true.
    if (x < 0 .or. y < 0 .or. x >= bmapwidth .or. y >= bmapheight) return
    idx = y * bmapwidth + x
    if (idx < 0 .or. idx >= nblocklinks) return
    t = blocklinks(idx)
    do while (t /= 0)
      if (.not. thing_callback(code, t)) then
        block_things_iterator = .false.
        return
      end if
      t = mo(t)%bnext
    end do
  end function

  ! ---------------------------------------------------------------- traces
  subroutine add_intercept(frac, isaline, ref)
    integer(int32), intent(in) :: frac
    logical, intent(in) :: isaline
    integer, intent(in) :: ref
    integer, allocatable :: t(:)
    integer(int32), allocatable :: tf(:)
    logical, allocatable :: tl(:)
    integer :: n, kind
    if (nintercepts + 1 > size(ic_frac)) then
      n = size(ic_frac) * 2
      allocate(tf(n)); tf(1:nintercepts) = ic_frac(1:nintercepts); call move_alloc(tf, ic_frac)
      allocate(tl(n)); tl(1:nintercepts) = ic_isaline(1:nintercepts); call move_alloc(tl, ic_isaline)
      allocate(t(n)); t(1:nintercepts) = ic_ref(1:nintercepts); call move_alloc(t, ic_ref)
    end if
    nintercepts = nintercepts + 1
    ic_frac(nintercepts) = frac; ic_isaline(nintercepts) = isaline; ic_ref(nintercepts) = ref
    ! overflow effects (chapter 05 section 14.2)
    if (nintercepts >= 131) then
      kind = merge(1, 0, isaline)
      select case (nintercepts)
      case (131)
        openbottom = kind
      case (143)
        bulletslope = kind
      case (145)
        playerstarts(0)%angle = s16(frac); playerstarts(0)%type = s16(shifta(frac, 16)); playerstarts(0)%options = kind
        playerstarts(1)%x = 0
      case (146)
        playerstarts(1)%type = s16(frac); playerstarts(1)%options = s16(shifta(frac, 16))
        playerstarts(2)%x = kind; playerstarts(2)%y = 0
      case (147)
        playerstarts(2)%options = s16(frac)
        playerstarts(3)%x = s16(shifta(frac, 16)); playerstarts(3)%y = kind; playerstarts(3)%angle = 0
      case (148)
        bmapwidth = kind
      case (149)
        bmaporgx = frac; bmaporgy = kind
      case (150)
        bmapheight = frac
      end select
    end if
  end subroutine

  logical function pit_add_line_intercepts(ld)
    integer, intent(in) :: ld
    integer :: s1, s2
    integer(int32) :: frac
    pit_add_line_intercepts = .true.
    if (tr_dx > 16*FRACUNIT .or. tr_dy > 16*FRACUNIT .or. tr_dx < -16*FRACUNIT .or. tr_dy < -16*FRACUNIT) then
      s1 = point_on_divline_side(vertexes(lines(ld)%v1)%x, vertexes(lines(ld)%v1)%y, tr_x, tr_y, tr_dx, tr_dy)
      s2 = point_on_divline_side(vertexes(lines(ld)%v2)%x, vertexes(lines(ld)%v2)%y, tr_x, tr_y, tr_dx, tr_dy)
    else
      s1 = point_on_line_side(tr_x, tr_y, ld)
      s2 = point_on_line_side(tr_x + tr_dx, tr_y + tr_dy, ld)
    end if
    if (s1 == s2) return
    frac = intercept_vector(tr_x, tr_y, tr_dx, tr_dy, vertexes(lines(ld)%v1)%x, vertexes(lines(ld)%v1)%y, &
         lines(ld)%dx, lines(ld)%dy)
    if (frac < 0) return
    call add_intercept(frac, .true., ld)
  end function

  logical function pit_add_thing_intercepts(t)
    integer, intent(in) :: t
    integer(int32) :: x1, y1, x2, y2, frac
    integer :: s1, s2
    pit_add_thing_intercepts = .true.
    if (ieor(tr_dx, tr_dy) > 0) then
      x1 = mo(t)%x - mo(t)%radius; y1 = mo(t)%y + mo(t)%radius
      x2 = mo(t)%x + mo(t)%radius; y2 = mo(t)%y - mo(t)%radius
    else
      x1 = mo(t)%x - mo(t)%radius; y1 = mo(t)%y - mo(t)%radius
      x2 = mo(t)%x + mo(t)%radius; y2 = mo(t)%y + mo(t)%radius
    end if
    s1 = point_on_divline_side(x1, y1, tr_x, tr_y, tr_dx, tr_dy)
    s2 = point_on_divline_side(x2, y2, tr_x, tr_y, tr_dx, tr_dy)
    if (s1 == s2) return
    frac = intercept_vector(tr_x, tr_y, tr_dx, tr_dy, x1, y1, x2 - x1, y2 - y1)
    if (frac < 0) return
    call add_intercept(frac, .false., t)
  end function

  ! traverse function codes: TRAV_SLIDE, TRAV_AIM, TRAV_SHOOT, TRAV_USE
  logical function path_traverse(x1i, y1i, x2i, y2i, addlines, addthings, trav)
    integer(int32), intent(in) :: x1i, y1i, x2i, y2i
    logical, intent(in) :: addlines, addthings
    integer, intent(in) :: trav
    integer(int32) :: x1, y1, x2, y2, xt1, yt1, xt2, yt2, partial, xintercept, yintercept, xstep, ystep
    integer :: mapx, mapy, mapxstep, mapystep, count, i, best
    integer(int32) :: dist
    x1 = x1i; y1 = y1i; x2 = x2i; y2 = y2i
    validcount = validcount + 1
    nintercepts = 0
    if (iand(x1 - bmaporgx, MAPBLOCKSIZE - 1) == 0) x1 = x1 + FRACUNIT
    if (iand(y1 - bmaporgy, MAPBLOCKSIZE - 1) == 0) y1 = y1 + FRACUNIT
    tr_x = x1; tr_y = y1; tr_dx = x2 - x1; tr_dy = y2 - y1
    x1 = x1 - bmaporgx; y1 = y1 - bmaporgy
    xt1 = shifta(x1, MAPBLOCKSHIFT); yt1 = shifta(y1, MAPBLOCKSHIFT)
    x2 = x2 - bmaporgx; y2 = y2 - bmaporgy
    xt2 = shifta(x2, MAPBLOCKSHIFT); yt2 = shifta(y2, MAPBLOCKSHIFT)
    if (xt2 > xt1) then
      mapxstep = 1
      partial = FRACUNIT - iand(shifta(x1, MAPBTOFRAC), FRACUNIT - 1)
      ystep = fdiv(y2 - y1, iabs32(x2 - x1))
    else if (xt2 < xt1) then
      mapxstep = -1
      partial = iand(shifta(x1, MAPBTOFRAC), FRACUNIT - 1)
      ystep = fdiv(y2 - y1, iabs32(x2 - x1))
    else
      mapxstep = 0
      partial = FRACUNIT
      ystep = 256 * FRACUNIT
    end if
    yintercept = shifta(y1, MAPBTOFRAC) + fmul(partial, ystep)
    if (yt2 > yt1) then
      mapystep = 1
      partial = FRACUNIT - iand(shifta(y1, MAPBTOFRAC), FRACUNIT - 1)
      xstep = fdiv(x2 - x1, iabs32(y2 - y1))
    else if (yt2 < yt1) then
      mapystep = -1
      partial = iand(shifta(y1, MAPBTOFRAC), FRACUNIT - 1)
      xstep = fdiv(x2 - x1, iabs32(y2 - y1))
    else
      mapystep = 0
      partial = FRACUNIT
      xstep = 256 * FRACUNIT
    end if
    xintercept = shifta(x1, MAPBTOFRAC) + fmul(partial, xstep)
    mapx = xt1; mapy = yt1
    do count = 0, 63
      if (addlines) then
        if (.not. block_lines_iterator(mapx, mapy, CB_ADDLINES)) then
          path_traverse = .false.; return
        end if
      end if
      if (addthings) then
        if (.not. block_things_iterator(mapx, mapy, CB_ADDTHINGS)) then
          path_traverse = .false.; return
        end if
      end if
      if (mapx == xt2 .and. mapy == yt2) exit
      if (shifta(yintercept, 16) == mapy) then
        yintercept = yintercept + ystep
        mapx = mapx + mapxstep
      else if (shifta(xintercept, 16) == mapx) then
        xintercept = xintercept + xstep
        mapy = mapy + mapystep
      end if
    end do
    ! traverse intercepts
    path_traverse = .true.
    do count = 1, nintercepts
      dist = MAXINT
      best = 0
      do i = 1, nintercepts
        if (ic_frac(i) < dist) then
          dist = ic_frac(i); best = i
        end if
      end do
      if (dist > FRACUNIT) return
      if (best == 0) return
      if (.not. traverse_callback(trav, best)) then
        path_traverse = .false.
        return
      end if
      ic_frac(best) = MAXINT
    end do
  end function

  ! ---------------------------------------------------------------- sight (chapter 05 section 13)
  integer function divline_side(x, y, lx, ly, ldx, ldy)
    integer(int32), intent(in) :: x, y, lx, ly, ldx, ldy
    integer(int32) :: dx, dy, left, right
    if (ldx == 0) then
      if (x == lx) then
        divline_side = 2; return
      end if
      if (x <= lx) then
        divline_side = merge(1, 0, ldy > 0)
      else
        divline_side = merge(1, 0, ldy < 0)
      end if
      return
    end if
    if (ldy == 0) then
      if (x == ly) then
        divline_side = 2; return
      end if
      if (y <= ly) then
        divline_side = merge(1, 0, ldx < 0)
      else
        divline_side = merge(1, 0, ldx > 0)
      end if
      return
    end if
    dx = x - lx; dy = y - ly
    left = shifta(ldy, 16) * shifta(dx, 16)
    right = shifta(dy, 16) * shifta(ldx, 16)
    if (right < left) then
      divline_side = 0
    else if (left == right) then
      divline_side = 2
    else
      divline_side = 1
    end if
  end function

  logical function cross_subsector(num)
    integer, intent(in) :: num
    integer :: sg, cnt, ld, s1, s2, f, b
    integer(int32) :: v1x, v1y, v2x, v2y, otop, obot, frac, slope
    cross_subsector = .true.
    sg = subsectors(num)%firstline
    do cnt = 1, subsectors(num)%numlines
      ld = segs(sg)%linedef
      sg = sg + 1
      if (lines(ld)%validcount == validcount) cycle
      lines(ld)%validcount = validcount
      v1x = vertexes(lines(ld)%v1)%x; v1y = vertexes(lines(ld)%v1)%y
      v2x = vertexes(lines(ld)%v2)%x; v2y = vertexes(lines(ld)%v2)%y
      s1 = divline_side(v1x, v1y, st_x, st_y, st_dx, st_dy)
      s2 = divline_side(v2x, v2y, st_x, st_y, st_dx, st_dy)
      if (s1 == s2) cycle
      s1 = divline_side(st_x, st_y, v1x, v1y, v2x - v1x, v2y - v1y)
      s2 = divline_side(t2x, t2y, v1x, v1y, v2x - v1x, v2y - v1y)
      if (s1 == s2) cycle
      if (lines(ld)%backsector == -1) then
        cross_subsector = .false.; return
      end if
      if (iand(lines(ld)%flags, 4) == 0) then
        cross_subsector = .false.; return
      end if
      f = segs(sg - 1)%frontsector; b = segs(sg - 1)%backsector
      if (sectors(f)%floorheight == sectors(b)%floorheight .and. &
          sectors(f)%ceilingheight == sectors(b)%ceilingheight) cycle
      otop = min(sectors(f)%ceilingheight, sectors(b)%ceilingheight)
      obot = max(sectors(f)%floorheight, sectors(b)%floorheight)
      if (obot >= otop) then
        cross_subsector = .false.; return
      end if
      frac = intercept_vector(st_x, st_y, st_dx, st_dy, v1x, v1y, v2x - v1x, v2y - v1y)
      if (sectors(f)%floorheight /= sectors(b)%floorheight) then
        slope = fdiv(obot - sightzstart, frac)
        if (slope > bottomslope) bottomslope = slope
      end if
      if (sectors(f)%ceilingheight /= sectors(b)%ceilingheight) then
        slope = fdiv(otop - sightzstart, frac)
        if (slope < topslope) topslope = slope
      end if
      if (topslope <= bottomslope) then
        cross_subsector = .false.; return
      end if
    end do
  end function

  recursive function cross_bsp_node(bspnum) result(r)
    logical :: r
    integer, intent(in) :: bspnum
    integer :: side
    if (iand(bspnum, 32768) /= 0) then
      r = cross_subsector(iand(bspnum, 32767))
      return
    end if
    side = divline_side(st_x, st_y, nodes(bspnum)%x, nodes(bspnum)%y, nodes(bspnum)%dx, nodes(bspnum)%dy)
    if (side == 2) side = 0
    if (.not. cross_bsp_node(nodes(bspnum)%children(side + 1))) then
      r = .false.
      return
    end if
    if (side == divline_side(t2x, t2y, nodes(bspnum)%x, nodes(bspnum)%y, nodes(bspnum)%dx, nodes(bspnum)%dy)) then
      r = .true.
      return
    end if
    r = cross_bsp_node(nodes(bspnum)%children(ieor(side, 1) + 1))
  end function

  logical function check_sight(t1, t2)
    integer, intent(in) :: t1, t2
    integer :: s1, s2, pnum, bytenum, bitnum, b
    s1 = mobj_sector(t1); s2 = mobj_sector(t2)
    pnum = s1 * numsectors + s2
    bytenum = shifta(pnum, 3)
    bitnum = iand(pnum, 7)
    b = reject_byte(bytenum)
    if (btest(b, bitnum)) then
      check_sight = .false.
      return
    end if
    validcount = validcount + 1
    sightzstart = mo(t1)%z + mo(t1)%height - shifta(mo(t1)%height, 2)
    topslope = (mo(t2)%z + mo(t2)%height) - sightzstart
    bottomslope = mo(t2)%z - sightzstart
    st_x = mo(t1)%x; st_y = mo(t1)%y
    t2x = mo(t2)%x; t2y = mo(t2)%y
    st_dx = mo(t2)%x - mo(t1)%x; st_dy = mo(t2)%y - mo(t1)%y
    if (numnodes == 0) then
      check_sight = cross_subsector(0)
    else
      check_sight = cross_bsp_node(numnodes - 1)
    end if
  end function

  integer function reject_byte(n)
    integer, intent(in) :: n
    integer :: k, v
    if (n < 0) then
      reject_byte = 0
    else if (n < rejectlen) then
      reject_byte = iand(int(rejectmatrix(n + 1)), 255)
    else
      k = n - rejectlen
      if (k < 4) then
        v = 4 * totallinebuffer + 24
        reject_byte = iand(shifta(v, 8 * k), 255)
      else if (k < 8) then
        reject_byte = 0
      else if (k < 12) then
        reject_byte = merge(50, 0, k == 8)
      else if (k < 16) then
        v = int(z'1D4A11')
        reject_byte = iand(shifta(v, 8 * (k - 12)), 255)
      else
        reject_byte = 0
      end if
    end if
  end function
