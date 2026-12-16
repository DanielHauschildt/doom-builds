  ! ===== p_sight: line of sight (chapter 05) =====
  integer function P_DivlineSide(x, y, nx, ny, ndx, ndy) result(r)
    integer, intent(in) :: x, y, nx, ny, ndx, ndy
    integer :: dx, dy, left, right
    if (ndx == 0) then
      if (x == nx) then
        r = 2
      else if (x <= nx) then
        r = merge(1, 0, ndy > 0)
      else
        r = merge(1, 0, ndy < 0)
      end if
      return
    end if
    if (ndy == 0) then
      if (x == ny) then            ! sic: original compares x with node.y
        r = 2
      else if (y <= ny) then
        r = merge(1, 0, ndx < 0)
      else
        r = merge(1, 0, ndx > 0)
      end if
      return
    end if
    dx = x - nx; dy = y - ny
    left = shifta(ndy, 16)*shifta(dx, 16)
    right = shifta(dy, 16)*shifta(ndx, 16)
    if (right < left) then
      r = 0
    else if (left == right) then
      r = 2
    else
      r = 1
    end if
  end function

  logical function P_CrossSubsector(num) result(r)
    integer, intent(in) :: num
    integer :: i, li, s1, s2, f, b, ot, ob, frac, slope
    type(divline_t) :: divl
    r = .false.
    do i = subsectors(num)%firstline, subsectors(num)%firstline + subsectors(num)%numlines - 1
      li = segs(i)%linedef
      if (lines(li)%validcount == validcount) cycle
      lines(li)%validcount = validcount
      s1 = P_DivlineSide(lines(li)%x1, lines(li)%y1, strace%x, strace%y, strace%dx, strace%dy)
      s2 = P_DivlineSide(lines(li)%x2, lines(li)%y2, strace%x, strace%y, strace%dx, strace%dy)
      if (s1 == s2) cycle
      divl = divline_t(lines(li)%x1, lines(li)%y1, lines(li)%x2 - lines(li)%x1, lines(li)%y2 - lines(li)%y1)
      s1 = P_DivlineSide(strace%x, strace%y, divl%x, divl%y, divl%dx, divl%dy)
      s2 = P_DivlineSide(t2x, t2y, divl%x, divl%y, divl%dx, divl%dy)
      if (s1 == s2) cycle
      if (iand(lines(li)%flags, ML_TWOSIDED) == 0) return
      f = segs(i)%front; b = segs(i)%back
      if (sectors(f)%floorheight == sectors(b)%floorheight .and. sectors(f)%ceilingheight == sectors(b)%ceilingheight) cycle
      ot = min(sectors(f)%ceilingheight, sectors(b)%ceilingheight)
      ob = max(sectors(f)%floorheight, sectors(b)%floorheight)
      if (ob >= ot) return
      frac = P_InterceptVector(strace, divl)
      if (sectors(f)%floorheight /= sectors(b)%floorheight) then
        slope = FixedDiv(ob - sightzstart, frac)
        if (slope > bottomslope) bottomslope = slope
      end if
      if (sectors(f)%ceilingheight /= sectors(b)%ceilingheight) then
        slope = FixedDiv(ot - sightzstart, frac)
        if (slope < topslope) topslope = slope
      end if
      if (topslope <= bottomslope) return
    end do
    r = .true.
  end function

  recursive logical function P_CrossBSPNode(bspnum) result(r)
    integer, intent(in) :: bspnum
    integer :: side
    if (iand(bspnum, NF_SUBSECTOR) /= 0) then
      if (bspnum == -1) then
        r = P_CrossSubsector(0)
      else
        r = P_CrossSubsector(iand(bspnum, NF_SUBSECTOR-1))
      end if
      return
    end if
    associate (n => nodes(bspnum))
      side = P_DivlineSide(strace%x, strace%y, n%x, n%y, n%dx, n%dy)
      if (side == 2) side = 0
      r = P_CrossBSPNode(n%children(side))
      if (.not. r) return
      if (side == P_DivlineSide(t2x, t2y, n%x, n%y, n%dx, n%dy)) return
      r = P_CrossBSPNode(n%children(1-side))
    end associate
  end function

  logical function P_CheckSight(t1, t2) result(r)
    type(mobj_t), target :: t1, t2
    integer :: pnum, bn
    r = .false.
    pnum = mo_sector(t1)*numsectors + mo_sector(t2)
    bn = shifta(pnum, 3)
    if (bn < rejectsize) then
      if (iand(u8(rejectpos + bn), ishft(1, iand(pnum, 7))) /= 0) return
    end if
    validcount = validcount + 1
    sightzstart = t1%z + t1%height - shifta(t1%height, 2)
    topslope = t2%z + t2%height - sightzstart
    bottomslope = t2%z - sightzstart
    strace = divline_t(t1%x, t1%y, t2%x - t1%x, t2%y - t1%y)
    t2x = t2%x; t2y = t2%y
    r = P_CrossBSPNode(numnodes - 1)
  end function
