! Chapter 05 sec. 13: sight (reject table 13.1, line of sight through the node tree 13.2, side test 13.3);
! chapter 16 sec. 16.5.9 for version 1.2 (p_checksight12 in p_map.f90).
! Every procedure here is declared in m_play.f90 (see the comment there for the spec section).
submodule (m_play) p_sight
  implicit none

  integer(int32) :: sightzstart = 0, topslope = 0, bottomslope = 0
  type(divline_t) :: strace
  integer(int32) :: t2x = 0, t2y = 0

contains

  !> 05 sec. 13.3: 0 front, 1 back, 2 on the line
  integer(int32) function divline_side(x, y, dl) result(side)
    integer(int32), intent(in) :: x, y
    type(divline_t), intent(in) :: dl
    integer(int32) :: left, right
    if (dl%dx == 0) then
      if (x == dl%x) then
        side = 2
      else if (x <= dl%x) then
        side = merge(1, 0, dl%dy > 0)
      else
        side = merge(1, 0, dl%dy < 0)
      end if
      return
    end if
    if (dl%dy == 0) then
      if (x == dl%y) then          ! original mistake: compares x with the line's y
        side = 2
      else if (y <= dl%y) then
        side = merge(1, 0, dl%dx < 0)
      else
        side = merge(1, 0, dl%dx > 0)
      end if
      return
    end if
    left = wrap32(int(shifta(dl%dy, FRACBITS), int64) * int(shifta(x - dl%x, FRACBITS), int64))
    right = wrap32(int(shifta(y - dl%y, FRACBITS), int64) * int(shifta(dl%dx, FRACBITS), int64))
    if (right < left) then
      side = 0
    else if (left == right) then
      side = 2
    else
      side = 1
    end if
  end function divline_side

  logical function cross_subsector(num) result(ok)
    integer(int32), intent(in) :: num
    integer(int32) :: i, ld, s1, s2, f, b, otop, obottom, frac, slope
    type(divline_t) :: divl
    ok = .true.
    do i = subsectors(num)%firstline, subsectors(num)%firstline + subsectors(num)%numlines - 1
      ld = segs(i)%linedef
      if (lines(ld)%validcount == validcount) cycle
      lines(ld)%validcount = validcount
      divl%x = vertexes(lines(ld)%v1)%x
      divl%y = vertexes(lines(ld)%v1)%y
      divl%dx = vertexes(lines(ld)%v2)%x - divl%x
      divl%dy = vertexes(lines(ld)%v2)%y - divl%y
      s1 = divline_side(divl%x, divl%y, strace)
      s2 = divline_side(vertexes(lines(ld)%v2)%x, vertexes(lines(ld)%v2)%y, strace)
      if (s1 == s2) cycle
      s1 = divline_side(strace%x, strace%y, divl)
      s2 = divline_side(t2x, t2y, divl)
      if (s1 == s2) cycle
      if (iand(lines(ld)%flags, ML_TWOSIDED) == 0 .or. lines(ld)%backsector < 0) then
        ok = .false.
        return
      end if
      f = lines(ld)%frontsector
      b = lines(ld)%backsector
      if (sectors(f)%floorheight == sectors(b)%floorheight .and. &
          sectors(f)%ceilingheight == sectors(b)%ceilingheight) cycle
      otop = min(sectors(f)%ceilingheight, sectors(b)%ceilingheight)
      obottom = max(sectors(f)%floorheight, sectors(b)%floorheight)
      if (obottom >= otop) then
        ok = .false.
        return
      end if
      frac = p_interceptvector(strace, divl)
      if (sectors(f)%floorheight /= sectors(b)%floorheight) then
        slope = fixeddiv(obottom - sightzstart, frac)
        if (slope > bottomslope) bottomslope = slope
      end if
      if (sectors(f)%ceilingheight /= sectors(b)%ceilingheight) then
        slope = fixeddiv(otop - sightzstart, frac)
        if (slope < topslope) topslope = slope
      end if
      if (topslope <= bottomslope) then
        ok = .false.
        return
      end if
    end do
  end function cross_subsector

  recursive logical function cross_bspnode(bspnum) result(ok)
    integer(int32), intent(in) :: bspnum
    integer(int32) :: side
    type(divline_t) :: dl
    if (bspnum < 0) then                 ! no nodes: subsector 0
      ok = cross_subsector(0)
      return
    end if
    if (iand(bspnum, NF_SUBSECTOR) /= 0) then
      ok = cross_subsector(iand(bspnum, not(NF_SUBSECTOR)))
      return
    end if
    dl%x = nodes(bspnum)%x; dl%y = nodes(bspnum)%y; dl%dx = nodes(bspnum)%dx; dl%dy = nodes(bspnum)%dy
    side = divline_side(strace%x, strace%y, dl)
    if (side == 2) side = 0
    ok = cross_bspnode(nodes(bspnum)%children(side))
    if (.not. ok) return
    if (side == divline_side(t2x, t2y, dl)) return
    ok = cross_bspnode(nodes(bspnum)%children(ieor(side, 1)))
  end function cross_bspnode

  module procedure p_checksight
    integer(int32) :: s1, s2, pnum, bytenum, bitnum
    s1 = subsectors(mobjs(t1)%subsector)%sector
    s2 = subsectors(mobjs(t2)%subsector)%sector
    pnum = s1 * numsectors + s2
    bytenum = shifta(pnum, 3)
    bitnum = iand(pnum, 7)
    if (bytenum >= lbound(rejectmatrix, 1) .and. bytenum <= ubound(rejectmatrix, 1)) then
      if (btest(int(rejectmatrix(bytenum), int32), bitnum)) then
        seen = .false.
        return
      end if
    end if
    sightzstart = mobjs(t1)%z + mobjs(t1)%height - shifta(mobjs(t1)%height, 2)
    topslope = (mobjs(t2)%z + mobjs(t2)%height) - sightzstart
    bottomslope = mobjs(t2)%z - sightzstart
    if (gameversion == GV_1_2) then
      seen = p_checksight12(t1, t2, sightzstart, topslope, bottomslope)
      return
    end if
    validcount = validcount + 1
    strace%x = mobjs(t1)%x
    strace%y = mobjs(t1)%y
    t2x = mobjs(t2)%x
    t2y = mobjs(t2)%y
    strace%dx = t2x - strace%x
    strace%dy = t2y - strace%y
    seen = cross_bspnode(numnodes - 1)
  end procedure p_checksight

end submodule p_sight
