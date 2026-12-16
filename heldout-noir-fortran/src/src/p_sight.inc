  ! ===================================================== sight (chapter 05 section 13)

  pure integer function sight_side(x, y, lx, ly, ldx, ldy) result(s)
    integer, intent(in) :: x, y, lx, ly, ldx, ldy
    integer :: left, right
    if (ldx == 0) then
      if (x == lx) then
        s = 2
      else if (x <= lx) then
        s = merge(1, 0, ldy > 0)
      else
        s = merge(1, 0, ldy < 0)
      end if
      return
    end if
    if (ldy == 0) then
      if (x == ly) then
        s = 2
      else if (y <= ly) then
        s = merge(1, 0, ldx < 0)
      else
        s = merge(1, 0, ldx > 0)
      end if
      return
    end if
    left = shifta(ldy, 16) * shifta(x - lx, 16)
    right = shifta(y - ly, 16) * shifta(ldx, 16)
    if (right < left) then
      s = 0
    else if (left == right) then
      s = 2
    else
      s = 1
    end if
  end function

  logical function cross_subsector(n) result(ok)
    integer, intent(in) :: n
    integer :: i, l, s1, s2, f, b, ot, ob, frac, slope
    ok = .false.
    do i = subs(n)%first, subs(n)%first + subs(n)%n - 1
      l = segs(i)%line
      associate (li => lines(l))
        if (li%validcount == validcount) cycle
        li%validcount = validcount
        s1 = sight_side(li%x1, li%y1, sx1, sy1, sdx, sdy)
        s2 = sight_side(vx(li%v2), vy(li%v2), sx1, sy1, sdx, sdy)
        if (s1 == s2) cycle
        s1 = sight_side(sx1, sy1, li%x1, li%y1, li%dx, li%dy)
        s2 = sight_side(sx2, sy2, li%x1, li%y1, li%dx, li%dy)
        if (s1 == s2) cycle
        if (li%back < 0) return
        if (iand(li%flags, ml_twosided) == 0) return
        f = li%front; b = li%back
        if (sectors(f)%floorh == sectors(b)%floorh .and. sectors(f)%ceilh == sectors(b)%ceilh) cycle
        ot = min(sectors(f)%ceilh, sectors(b)%ceilh)
        ob = max(sectors(f)%floorh, sectors(b)%floorh)
        if (ob >= ot) return
        frac = intercept_vector(sx1, sy1, sdx, sdy, li%x1, li%y1, li%dx, li%dy)
        if (sectors(f)%floorh /= sectors(b)%floorh) then
          slope = fdiv(ob - sightzstart, frac)
          if (slope > sbottom) sbottom = slope
        end if
        if (sectors(f)%ceilh /= sectors(b)%ceilh) then
          slope = fdiv(ot - sightzstart, frac)
          if (slope < stopslope) stopslope = slope
        end if
        if (stopslope <= sbottom) return
      end associate
    end do
    ok = .true.
  end function

  recursive logical function cross_bsp_node(n) result(ok)
    integer, intent(in) :: n
    integer :: side
    if (iand(n, 32768) /= 0) then
      ok = cross_subsector(iand(n, 32767))
      return
    end if
    associate (nd => nodes(n))
      side = sight_side(sx1, sy1, nd%x, nd%y, nd%dx, nd%dy)
      if (side == 2) side = 0
      ok = cross_bsp_node(nd%child(side))
      if (.not. ok) return
      if (side == sight_side(sx2, sy2, nd%x, nd%y, nd%dx, nd%dy)) return
      ok = cross_bsp_node(nd%child(ieor(side, 1)))
    end associate
  end function

  logical function check_sight(t1, t2) result(ok)
    type(mobj), pointer, intent(in) :: t1, t2
    integer :: pnum
    ok = .false.
    pnum = t1%sec * numsectors + t2%sec
    if (shiftr(pnum, 3) <= ubound(reject, 1)) then
      if (btest(reject(shiftr(pnum, 3)), iand(pnum, 7))) return
    end if
    validcount = validcount + 1
    sightzstart = t1%z + t1%height - shifta(t1%height, 2)
    stopslope = t2%z + t2%height - sightzstart
    sbottom = t2%z - sightzstart
    sx1 = t1%x; sy1 = t1%y
    sx2 = t2%x; sy2 = t2%y
    sdx = sx2 - sx1; sdy = sy2 - sy1
    if (numnodes == 0) then
      ok = cross_subsector(0)
    else
      ok = cross_bsp_node(numnodes - 1)
    end if
  end function
