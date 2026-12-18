  ! ------------------------------------------------------------------
  ! Floors, ceilings and sky (§6)
  ! ------------------------------------------------------------------
  subroutine clear_planes()
    integer :: angle
    floorclip(0:viewwidth-1) = vheight
    ceilingclip(0:viewwidth-1) = -1
    nplanes = 0
    lastopening = OP_START
    cachedheight = 0
    angle = ishft(viewangle - ANG90, -19)
    basexscale = fixdiv(finesine(angle + 2048), centerxfrac)
    baseyscale = -fixdiv(finesine(angle), centerxfrac)
  end subroutine

  integer function new_plane(height, pic, light)
    integer, intent(in) :: height, pic, light
    if (nplanes == MAXVISPLANES) call I_Error('R_FindPlane: no more visplanes')
    new_plane = nplanes
    nplanes = nplanes + 1
    pl_height(new_plane) = height
    pl_pic(new_plane) = pic
    pl_light(new_plane) = light
    pl_minx(new_plane) = SCREENWIDTH
    pl_maxx(new_plane) = -1
    pl_top(:, new_plane) = 255
  end function

  integer function find_plane(height0, pic, light0)
    integer, intent(in) :: height0, pic, light0
    integer :: height, light, i
    height = height0; light = light0
    if (pic == skyflatnum) then
      height = 0
      light = 0
    end if
    do i = 0, nplanes - 1
      if (height == pl_height(i) .and. pic == pl_pic(i) .and. light == pl_light(i)) then
        find_plane = i
        return
      end if
    end do
    find_plane = new_plane(height, pic, light)
  end function

  integer function check_plane(pl, start, stop)
    integer, intent(in) :: pl, start, stop
    integer :: intrl, intrh, unionl, unionh, x
    if (start < pl_minx(pl)) then
      intrl = pl_minx(pl); unionl = start
    else
      unionl = pl_minx(pl); intrl = start
    end if
    if (stop > pl_maxx(pl)) then
      intrh = pl_maxx(pl); unionh = stop
    else
      unionh = pl_maxx(pl); intrh = stop
    end if
    x = intrl
    do while (x <= intrh)
      if (pl_top(x, pl) /= 255) exit
      x = x + 1
    end do
    if (x > intrh) then
      pl_minx(pl) = unionl
      pl_maxx(pl) = unionh
      check_plane = pl
      return
    end if
    check_plane = new_plane(pl_height(pl), pl_pic(pl), pl_light(pl))
    pl_minx(check_plane) = start
    pl_maxx(check_plane) = stop
  end function

  subroutine map_plane(y, x1, x2, planeheight, flatpos, lrow)
    integer, intent(in) :: y, x1, x2, planeheight, flatpos, lrow
    integer :: distance, xstep, ystep, length, angle, xfrac, yfrac, idx, cm
    if (planeheight /= cachedheight(y)) then
      cachedheight(y) = planeheight
      distance = fixmul(planeheight, yslope(y))
      cacheddist(y) = distance
      xstep = fixmul(distance, basexscale)
      ystep = fixmul(distance, baseyscale)
      cachedxstep(y) = xstep
      cachedystep(y) = ystep
    else
      distance = cacheddist(y)
      xstep = cachedxstep(y)
      ystep = cachedystep(y)
    end if
    length = fixmul(distance, distscale(x1))
    angle = ishft(viewangle + xtoviewangle(x1), -19)
    xfrac = viewx + fixmul(finesine(angle + 2048), length)
    yfrac = -viewy - fixmul(finesine(angle), length)
    if (fixedcm >= 0) then
      cm = fixedcm
    else
      idx = ishft(distance, -20)
      if (idx >= 128) idx = 127
      cm = zlight(idx, lrow)
    end if
    call draw_span(flatpos, y, x1, x2, xfrac, yfrac, xstep, ystep, cm)
  end subroutine

  subroutine draw_planes()
    integer :: pl, x, angle, planeheight, flatpos, lrow, t1, b1, t2, b2, stop, iscale
    if (lastopening - OP_START > MAXOPENINGS) call I_Error('R_DrawPlanes: opening overflow (' // &
         itoa(lastopening - OP_START) // ')')
    do pl = 0, nplanes - 1
      if (pl_minx(pl) > pl_maxx(pl)) cycle
      if (pl_pic(pl) == skyflatnum) then
        iscale = shifta(pspriteiscale, dshift)
        do x = pl_minx(pl), pl_maxx(pl)
          if (pl_top(x, pl) <= pl_bot(x, pl)) then
            angle = ishft(viewangle + xtoviewangle(x), -22)
            call draw_tex_column(skytexture, angle, x, pl_top(x, pl), pl_bot(x, pl), 100 * FRACUNIT, iscale, 0)
          end if
        end do
        cycle
      end if
      flatpos = lumppos(R_FlatLump(pl_pic(pl)))
      planeheight = abs(pl_height(pl) - viewz)
      lrow = max(0, min(15, shifta(pl_light(pl), 4) + extralight))
      pl_top(pl_maxx(pl) + 1, pl) = 255
      pl_top(pl_minx(pl) - 1, pl) = 255
      stop = pl_maxx(pl) + 1
      do x = pl_minx(pl), stop
        t1 = pl_top(x - 1, pl); b1 = pl_bot(x - 1, pl)
        t2 = pl_top(x, pl); b2 = pl_bot(x, pl)
        ! R_MakeSpans
        do while (t1 < t2 .and. t1 <= b1)
          call map_plane(t1, spanstart(t1), x - 1, planeheight, flatpos, lrow)
          t1 = t1 + 1
        end do
        do while (b1 > b2 .and. b1 >= t1)
          call map_plane(b1, spanstart(b1), x - 1, planeheight, flatpos, lrow)
          b1 = b1 - 1
        end do
        do while (t2 < t1 .and. t2 <= b2)
          spanstart(t2) = x
          t2 = t2 + 1
        end do
        do while (b2 > b1 .and. b2 >= t2)
          spanstart(b2) = x
          b2 = b2 - 1
        end do
      end do
    end do
  end subroutine
