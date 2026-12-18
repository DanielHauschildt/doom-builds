  ! ------------------------------------------------------------------
  ! The way through the level and the closed columns (§5.1, §15)
  ! ------------------------------------------------------------------
  subroutine clear_clipsegs()
    ss_first(0) = -2147483647; ss_last(0) = -1
    ss_first(1) = viewwidth; ss_last(1) = 2147483647
    newend = 2
  end subroutine

  ! §5.6 / ch05 §1.3: side of a point for a split (0 front, 1 back)
  integer function point_on_side(x, y, lx, ly, ldx, ldy)
    integer, intent(in) :: x, y, lx, ly, ldx, ldy
    integer :: dx, dy, left, right
    if (ldx == 0) then
      if (x <= lx) then
        point_on_side = merge(1, 0, ldy > 0)
      else
        point_on_side = merge(1, 0, ldy < 0)
      end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then
        point_on_side = merge(1, 0, ldx < 0)
      else
        point_on_side = merge(1, 0, ldx > 0)
      end if
      return
    end if
    dx = x - lx
    dy = y - ly
    if (ieor(ieor(ldy, ldx), ieor(dx, dy)) < 0) then
      if (ieor(ldy, dx) < 0) then
        point_on_side = 1
      else
        point_on_side = 0
      end if
      return
    end if
    left = fixmul(shifta(ldy, 16), dx)
    right = fixmul(dy, shifta(ldx, 16))
    if (right < left) then
      point_on_side = 0
    else
      point_on_side = 1
    end if
  end function

  recursive subroutine render_bsp_node(bspnum)
    integer, intent(in) :: bspnum
    integer :: side, n
    if (iand(bspnum, 32768) /= 0) then
      call render_subsector(iand(bspnum, 32767))
      return
    end if
    n = bspnum
    side = point_on_side(viewx, viewy, nodes(n)%x, nodes(n)%y, nodes(n)%dx, nodes(n)%dy)
    call render_bsp_node(nodes(n)%children(side))
    if (check_bbox(nodes(n)%bbox(:, 1 - side))) call render_bsp_node(nodes(n)%children(1 - side))
  end subroutine

  logical function check_bbox(bb)
    integer, intent(in) :: bb(0:3)
    integer :: boxx, boxy, boxpos, x1, y1, x2, y2, angle1, angle2, span, tspan, sx1, sx2, start
    integer, parameter :: cc(0:3, 0:10) = reshape([ &
         3,0,2,1, 3,0,2,0, 3,1,2,0, 0,0,0,0, 2,0,2,1, 0,0,0,0, 3,1,3,0, 0,0,0,0, 2,0,3,1, 2,1,3,1, 2,1,3,0 ], [4, 11])
    if (viewx <= bb(BOXLEFT)) then
      boxx = 0
    else if (viewx < bb(BOXRIGHT)) then
      boxx = 1
    else
      boxx = 2
    end if
    if (viewy >= bb(BOXTOP)) then
      boxy = 0
    else if (viewy > bb(BOXBOTTOM)) then
      boxy = 1
    else
      boxy = 2
    end if
    boxpos = boxy * 4 + boxx
    check_bbox = .true.
    if (boxpos == 5) return
    x1 = bb(cc(0, boxpos)); y1 = bb(cc(1, boxpos))
    x2 = bb(cc(2, boxpos)); y2 = bb(cc(3, boxpos))
    angle1 = R_PointToAngle2(viewx, viewy, x1, y1) - viewangle
    angle2 = R_PointToAngle2(viewx, viewy, x2, y2) - viewangle
    span = angle1 - angle2
    if (uge(span, ANG180)) return
    tspan = angle1 + clipangle
    if (ugt(tspan, 2 * clipangle)) then
      tspan = tspan - 2 * clipangle
      if (uge(tspan, span)) then
        check_bbox = .false.; return
      end if
      angle1 = clipangle
    end if
    tspan = clipangle - angle2
    if (ugt(tspan, 2 * clipangle)) then
      tspan = tspan - 2 * clipangle
      if (uge(tspan, span)) then
        check_bbox = .false.; return
      end if
      angle2 = -clipangle
    end if
    sx1 = viewangletox(ishft(angle1 + ANG90, -19))
    sx2 = viewangletox(ishft(angle2 + ANG90, -19))
    if (sx1 == sx2) then
      check_bbox = .false.; return
    end if
    sx2 = sx2 - 1
    start = 0
    do while (ss_last(start) < sx2)
      start = start + 1
    end do
    if (sx1 >= ss_first(start) .and. sx2 <= ss_last(start)) check_bbox = .false.
  end function

  subroutine render_subsector(num)
    integer, intent(in) :: num
    integer :: s, i, sg
    s = subsectors(num)%sector
    frontsector = s
    if (sectors(s)%floorheight < viewz) then
      floorplane = find_plane(sectors(s)%floorheight, sectors(s)%floorpic, sectors(s)%lightlevel)
    else
      floorplane = -1
    end if
    if (sectors(s)%ceilingheight > viewz .or. sectors(s)%ceilingpic == skyflatnum) then
      ceilingplane = find_plane(sectors(s)%ceilingheight, sectors(s)%ceilingpic, sectors(s)%lightlevel)
    else
      ceilingplane = -1
    end if
    call add_sprites(s)
    do i = 0, subsectors(num)%numlines - 1
      sg = subsectors(num)%firstline + i
      call add_line(sg)
    end do
    if (newend > 32) call I_Error('R_Subsector: too many closed areas')
  end subroutine

  subroutine add_line(sg)
    integer, intent(in) :: sg
    integer :: angle1, angle2, span, tspan, x1, x2, fs, bs
    curline = sg
    angle1 = R_PointToAngle2(viewx, viewy, vertexes(segs(sg)%v1)%x, vertexes(segs(sg)%v1)%y)
    angle2 = R_PointToAngle2(viewx, viewy, vertexes(segs(sg)%v2)%x, vertexes(segs(sg)%v2)%y)
    span = angle1 - angle2
    if (uge(span, ANG180)) return
    rw_angle1 = angle1
    angle1 = angle1 - viewangle
    angle2 = angle2 - viewangle
    tspan = angle1 + clipangle
    if (ugt(tspan, 2 * clipangle)) then
      tspan = tspan - 2 * clipangle
      if (uge(tspan, span)) return
      angle1 = clipangle
    end if
    tspan = clipangle - angle2
    if (ugt(tspan, 2 * clipangle)) then
      tspan = tspan - 2 * clipangle
      if (uge(tspan, span)) return
      angle2 = -clipangle
    end if
    x1 = viewangletox(ishft(angle1 + ANG90, -19))
    x2 = viewangletox(ishft(angle2 + ANG90, -19))
    if (x1 == x2) return
    fs = frontsector
    bs = segs(sg)%backsector
    backsector = bs
    if (bs < 0) then
      call clip_solid(x1, x2 - 1)
      return
    end if
    if (sectors(bs)%ceilingheight <= sectors(fs)%floorheight .or. &
         sectors(bs)%floorheight >= sectors(fs)%ceilingheight) then
      call clip_solid(x1, x2 - 1)
      return
    end if
    if (sectors(bs)%ceilingheight /= sectors(fs)%ceilingheight .or. &
         sectors(bs)%floorheight /= sectors(fs)%floorheight) then
      call clip_pass(x1, x2 - 1)
      return
    end if
    if (sectors(bs)%ceilingpic == sectors(fs)%ceilingpic .and. sectors(bs)%floorpic == sectors(fs)%floorpic .and. &
         sectors(bs)%lightlevel == sectors(fs)%lightlevel .and. sides(segs(sg)%sidedef)%midtexture == 0) return
    call clip_pass(x1, x2 - 1)
  end subroutine

  subroutine clip_solid(first, last)
    integer, intent(in) :: first, last
    integer :: start, nxt
    logical :: crunch
    start = 0
    do while (ss_last(start) < first - 1)
      start = start + 1
    end do
    if (first < ss_first(start)) then
      if (last < ss_first(start) - 1) then
        call store_wall_range(first, last)
        if (newend >= NSOLID) call I_Error('R_ClipSolidWallSegment: too many closed areas')
        nxt = newend
        newend = newend + 1
        do while (nxt /= start)
          ss_first(nxt) = ss_first(nxt - 1); ss_last(nxt) = ss_last(nxt - 1)
          nxt = nxt - 1
        end do
        ss_first(nxt) = first; ss_last(nxt) = last
        return
      end if
      call store_wall_range(first, ss_first(start) - 1)
      ss_first(start) = first
    end if
    if (last <= ss_last(start)) return
    nxt = start
    crunch = .false.
    do while (last >= ss_first(nxt + 1) - 1)
      call store_wall_range(ss_last(nxt) + 1, ss_first(nxt + 1) - 1)
      nxt = nxt + 1
      if (last <= ss_last(nxt)) then
        ss_last(start) = ss_last(nxt)
        crunch = .true.
        exit
      end if
    end do
    if (.not. crunch) then
      call store_wall_range(ss_last(nxt) + 1, last)
      ss_last(start) = last
    end if
    if (nxt == start) return
    ! the original copies one entry too many (§15)
    do
      if (nxt == newend) exit
      nxt = nxt + 1
      start = start + 1
      ss_first(start) = ss_first(nxt); ss_last(start) = ss_last(nxt)
    end do
    newend = start + 1
  end subroutine

  subroutine clip_pass(first, last)
    integer, intent(in) :: first, last
    integer :: start
    start = 0
    do while (ss_last(start) < first - 1)
      start = start + 1
    end do
    if (first < ss_first(start)) then
      if (last < ss_first(start) - 1) then
        call store_wall_range(first, last)
        return
      end if
      call store_wall_range(first, ss_first(start) - 1)
    end if
    if (last <= ss_last(start)) return
    do while (last >= ss_first(start + 1) - 1)
      call store_wall_range(ss_last(start) + 1, ss_first(start + 1) - 1)
      start = start + 1
      if (last <= ss_last(start)) return
    end do
    call store_wall_range(ss_last(start) + 1, last)
  end subroutine
