  ! ------------------------------------------------------------------
  ! Column and span drawers
  ! ------------------------------------------------------------------

  ! wall / sky / object column: pixel = src(pos + row mod 128) through light table cm
  subroutine draw_col(src, pos, x, yl, yh0, texmid, iscale, cm)
    integer(int8), intent(in) :: src(0:*)
    integer, intent(in) :: pos, x, yl, yh0, texmid, iscale, cm
    integer :: y, frac, d, yh
    integer(int8) :: c
    yh = yh0
    if (yh < yl) return
    if (yl < 0 .or. yh >= SCREENHEIGHT) call I_Error('R_DrawColumn: ' // itoa(yl) // ' to ' // itoa(yh) // &
         ' at ' // itoa(x))
    if (yh + viewwindowy >= SCREENHEIGHT) yh = SCREENHEIGHT - 1 - viewwindowy
    frac = texmid + (yl - centery) * iscale
    d = ylookup(yl) + columnofs(x)
    if (dshift == 0) then
      do y = yl, yh
        screen(d) = cmaps(iand(int(src(pos + iand(shifta(frac, 16), 127))), 255), cm)
        d = d + SCREENWIDTH
        frac = frac + iscale
      end do
    else
      do y = yl, yh
        c = cmaps(iand(int(src(pos + iand(shifta(frac, 16), 127))), 255), cm)
        screen(d) = c
        screen(d + 1) = c
        d = d + SCREENWIDTH
        frac = frac + iscale
      end do
    end if
  end subroutine

  ! player colors (§12.2): no remainder by 128
  subroutine draw_col_trans(src, pos, x, yl, yh0, texmid, iscale, cm, tr)
    integer(int8), intent(in) :: src(0:*)
    integer, intent(in) :: pos, x, yl, yh0, texmid, iscale, cm, tr
    integer :: y, frac, d, yh
    integer(int8) :: c
    yh = yh0
    if (yh < yl) return
    if (yl < 0 .or. yh >= SCREENHEIGHT) call I_Error('R_DrawColumn: ' // itoa(yl) // ' to ' // itoa(yh) // &
         ' at ' // itoa(x))
    if (yh + viewwindowy >= SCREENHEIGHT) yh = SCREENHEIGHT - 1 - viewwindowy
    frac = texmid + (yl - centery) * iscale
    d = ylookup(yl) + columnofs(x)
    do y = yl, yh
      c = cmaps(trans(iand(int(src(pos + shifta(frac, 16))), 255), tr), cm)
      screen(d) = c
      if (dshift /= 0) screen(d + 1) = c
      d = d + SCREENWIDTH
      frac = frac + iscale
    end do
  end subroutine

  ! shadow (§12.1)
  subroutine draw_fuzz(x, yl0, yh0)
    integer, intent(in) :: x, yl0, yh0
    integer :: yl, yh, y, d, off
    yl = yl0; yh = yh0
    if (yl == 0) yl = 1
    if (yh == vheight - 1) yh = vheight - 2
    if (yh < yl) return
    if (yl < 0 .or. yh >= SCREENHEIGHT) call I_Error('R_DrawFuzzColumn: ' // itoa(yl) // ' to ' // itoa(yh) // &
         ' at ' // itoa(x))
    if (yh + viewwindowy >= SCREENHEIGHT - 1) yh = SCREENHEIGHT - 2 - viewwindowy
    d = ylookup(yl) + columnofs(x)
    do y = yl, yh
      off = fuzzsign(fuzzpos) * SCREENWIDTH
      screen(d) = cmaps(iand(int(screen(d + off)), 255), 6)
      if (dshift /= 0) screen(d + 1) = cmaps(iand(int(screen(d + 1 + off)), 255), 6)
      fuzzpos = fuzzpos + 1
      if (fuzzpos == 50) fuzzpos = 0
      d = d + SCREENWIDTH
    end do
  end subroutine

  ! a column made of strips (§8.3). pos = position of the first strip's head in src.
  ! Strips whose head lies at or after endpos are not read. mode: 0 normal, 1 shadow, 2 player colors.
  subroutine draw_masked_column(src, pos, endpos, x, ctop, cbot, topscreen0, scale, texmid, iscale, cm, mode, tr)
    integer(int8), intent(in) :: src(0:*)
    integer, intent(in) :: pos, endpos, x, ctop, cbot, topscreen0, scale, texmid, iscale, cm, mode, tr
    integer :: p, td, ln, topscreen, bottomscreen, yl, yh
    p = pos
    do
      if (p >= endpos) exit
      td = iand(int(src(p)), 255)
      if (td == 255) exit
      ln = iand(int(src(p + 1)), 255)
      topscreen = topscreen0 + scale * td
      bottomscreen = topscreen + scale * ln
      yl = shifta(topscreen + FRACUNIT - 1, 16)
      yh = shifta(bottomscreen - 1, 16)
      if (yh >= cbot) yh = cbot - 1
      if (yl <= ctop) yl = ctop + 1
      if (yl <= yh) then
        select case (mode)
        case (0)
          call draw_col(src, p + 3, x, yl, yh, texmid - td * FRACUNIT, iscale, cm)
        case (1)
          call draw_fuzz(x, yl, yh)
        case default
          call draw_col_trans(src, p + 3, x, yl, yh, texmid - td * FRACUNIT, iscale, cm, tr)
        end select
      end if
      p = p + ln + 4
    end do
  end subroutine

  ! a run of a flat (§6.2)
  subroutine draw_span(flatpos, y, x1, x2, xfrac, yfrac, xstep, ystep, cm)
    integer, intent(in) :: flatpos, y, x1, x2, xfrac, yfrac, xstep, ystep, cm
    integer :: position, step, d, x, spot
    integer(int8) :: c
    position = ior(iand(ishft(xfrac, 10), -65536), iand(shifta(yfrac, 6), 65535))
    step = ior(iand(ishft(xstep, 10), -65536), iand(shifta(ystep, 6), 65535))
    d = ylookup(y) + columnofs(x1)
    if (dshift == 0) then
      do x = x1, x2
        spot = ior(ishft(position, -26), iand(ishft(position, -4), 4032))
        screen(d) = cmaps(iand(int(wadbytes(flatpos + spot)), 255), cm)
        d = d + 1
        position = position + step
      end do
    else
      do x = x1, x2
        spot = ior(ishft(position, -26), iand(ishft(position, -4), 4032))
        c = cmaps(iand(int(wadbytes(flatpos + spot)), 255), cm)
        screen(d) = c
        screen(d + 1) = c
        d = d + 2
        position = position + step
      end do
    end if
  end subroutine

  ! draw texture column col of texture t (wall or sky): R_GetColumn + R_DrawColumn
  subroutine draw_tex_column(t, col, x, yl, yh, texmid, iscale, cm)
    integer, intent(in) :: t, col, x, yl, yh, texmid, iscale, cm
    integer :: e
    if (yh < yl) return
    e = tex_colpos(tex_colbase(t) + iand(col, tex_widthmask(t)))
    if (e >= 0) then
      call draw_col(wadbytes, e, x, yl, yh, texmid, iscale, cm)
    else
      call draw_col(texcomp, -e - 1, x, yl, yh, texmid, iscale, cm)
    end if
  end subroutine
