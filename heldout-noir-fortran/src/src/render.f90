! The 3D picture (chapter 09, with the deeper shadows of the variant)
module render
  use playsim
  use video, only: scr
  implicit none
  private
  public :: set_view, render_view

  integer, parameter :: maxw = 320
  ! the view
  integer, save :: w = 288, h = 144, d = 0, cx = 144, cy = 72, cxfrac = 0, cyfrac = 0     ! d: 1 in low detail
  integer, save :: angtox(0:4095) = 0, xtoang(0:maxw) = 0, clipangle = 0
  integer, save :: yslope(0:199) = 0, distscale(0:maxw-1) = 0
  integer, save :: pscale = 0, piscale = 0
  integer, save :: scalelight(0:47, 0:15) = 0, zlight(0:127, 0:15) = 0
  integer, save :: tangent(0:8191) = 0          ! the table and what follows it
  integer, save :: rowstart(0:199) = 0

  ! the eye
  integer, save :: vx0 = 0, vy0 = 0, vz0 = 0, vang = 0, vcos = 0, vsin = 0, extral = 0, fixedmap = 0
  integer, save :: picture = 0                  ! number of the picture, for "first subsector of a sector"
  type(mobj), pointer, save :: vmo => null()
  integer, save :: vplayer = 0
  integer, save :: sideview = -2

  ! closed columns
  logical, save :: closed(-1:maxw) = .false.
  integer, save :: areas = 2

  ! surfaces
  integer, parameter :: maxplanes = 128, notop = 65535
  type plane_t
    integer :: height = 0, pic = 0, light = 0, minx = 0, maxx = 0
    integer :: top(-1:maxw) = 0, bottom(-1:maxw) = 0
  end type
  type(plane_t), save, target :: planes(0:maxplanes-1)
  integer, save :: numplanes = 0, floorplane = -1, ceilplane = -1
  integer, save :: ceilclip(0:maxw-1) = 0, floorclip(0:maxw-1) = 0

  ! stretches
  integer, parameter :: maxsegs = 256
  type stretch_t
    integer :: seg = 0, x1 = 0, x2 = 0, scale1 = 0, scale2 = 0, step = 0
    integer :: sil = 0, bsil = 0, tsil = 0        ! sil: 1 hides below, 2 above
    integer :: topclip = 0, botclip = 0, mcol = -1  ! places in openings, minus x1. mcol -1: no texture with holes
    logical :: hasmid = .false.
  end type
  type(stretch_t), save, target :: ds(0:maxsegs-1)
  integer, save :: numds = 0
  integer, parameter :: opensize = 20480
  integer, save :: openings(-maxw:maxsegs*maxw*3 + 2*maxw) = 0, lastopening = 0
  integer, save :: negone = 0, full = 0           ! places of constant limits: -1 everywhere, h everywhere

  ! the current wall piece
  integer, save :: cseg = 0, fsec = 0, bsec = -1, b1ang = 0

  ! objects
  integer, parameter :: maxvis = 128
  type vis_t
    integer :: x1 = 0, x2 = 0, gx = 0, gy = 0, gz = 0, gzt = 0, startfrac = 0, scale = 0, xiscale = 0, texmid = 0
    integer :: lump = 0, light = 0, color = 0     ! light -1: a shadow
  end type
  type(vis_t), save :: vis(0:maxvis-1)
  integer, save :: numvis = 0

  integer, parameter :: fuzz(0:49) = 320*[1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, &
    -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1]
  integer, save :: fuzzpos = 0

contains

  ! The size of the view takes effect (section 2)
  subroutine set_view(blocks, detail)
    integer, intent(in) :: blocks, detail
    integer :: i, j, x, t, f, v
    if (blocks >= 11) then
      scaledviewwidth = 320; viewheight = 200
    else
      scaledviewwidth = blocks*32
      viewheight = iand(blocks*168/10, not(7))
    end if
    detailshift = detail
    viewwidth = shifta(scaledviewwidth, detail)
    viewwindowx = (320 - scaledviewwidth)/2
    viewwindowy = 0
    if (scaledviewwidth /= 320) viewwindowy = (168 - viewheight)/2
    w = viewwidth; h = viewheight; d = detail
    v = scaledviewwidth
    cx = w/2; cy = h/2
    cxfrac = shiftl(cx, 16); cyfrac = shiftl(cy, 16)
    tangent(0:4095) = finetan
    tangent(4096:8191) = finesine(0:4095)
    f = fdiv(cxfrac, finetan(3072))
    do i = 0, 4095
      t = finetan(i)
      if (t > 131072) then
        angtox(i) = 0
      else if (t < -131072) then
        angtox(i) = w
      else
        angtox(i) = max(0, min(w, shifta(cxfrac - fmul(t, f) + 65535, 16)))
      end if
    end do
    do x = 0, w
      i = 0
      do while (angtox(i) > x)
        i = i + 1
      end do
      xtoang(x) = shiftl(i, 19) - ang90
    end do
    clipangle = xtoang(0)
    do i = 0, h - 1
      yslope(i) = fdiv(shiftl(v/2, 16), abs(shiftl(i - cy, 16) + 32768))
      rowstart(i) = (viewwindowy + i)*320 + viewwindowx
    end do
    do x = 0, w - 1
      distscale(x) = fdiv(fracunit, abs(acos32(xtoang(x))))
    end do
    pscale = fracunit*w/320
    piscale = fracunit*320/w
    do i = 0, 15
      do j = 0, 47
        scalelight(j, i) = max(0, min(31, 60 - 4*i - 160*j/v))
      end do
      do j = 0, 127
        zlight(j, i) = max(0, min(31, 60 - 4*i - 80/(j + 1)))
      end do
    end do
    negone = -maxw
    full = maxsegs*maxw*3 + maxw
    openings(negone:negone+maxw-1) = -1
    openings(full:full+maxw-1) = h
  end subroutine

  pure integer function eye_angle(x, y)
    integer, intent(in) :: x, y
    eye_angle = point_to_angle2(vx0, vy0, x, y)
  end function

  ! Distance for drawing walls (chapter 02 section 7)
  integer function eye_dist(x, y) result(r)
    integer, intent(in) :: x, y
    integer :: dx, dy, t
    dx = abs(x - vx0); dy = abs(y - vy0)
    if (dy > dx) then
      t = dx; dx = dy; dy = t
    end if
    r = 0
    if (dx == 0) return
    t = tantoangle(shifta(fdiv(dy, dx), 5)) + ang90
    r = fdiv(dx, asin32(t))
  end function

  pure integer function light_step(light, axis) result(q)
    integer, intent(in) :: light, axis
    q = max(0, min(15, shifta(light, 4) + extral - 2 + axis))
  end function

  subroutine render_view(player)
    integer, intent(in) :: player
    integer :: i
    vplayer = player
    vmo => players(player)%mo
    vx0 = vmo%x; vy0 = vmo%y; vz0 = players(player)%viewz
    vang = vmo%angle
    if (sideview < -1) then
      sideview = 0
      if (has_parm('-left')) sideview = 1
      if (has_parm('-right')) sideview = -1
    end if
    if (sideview /= 0) vang = vang + sideview*ang90
    vcos = acos32(vang); vsin = asin32(vang)
    extral = players(player)%extralight
    fixedmap = players(player)%fixedcolormap
    picture = picture + 1
    closed(-1) = .true.; closed(0:w-1) = .false.; closed(w) = .true.
    areas = 2
    numds = 0; numplanes = 0; numvis = 0
    lastopening = 0
    ceilclip(0:w-1) = -1
    floorclip(0:w-1) = h
    if (numnodes == 0) then
      call visit_subsector(0)
    else
      call visit_node(numnodes - 1)
    end if
    if (lastopening > opensize) call fatal('R_DrawPlanes: opening overflow (' // itoa(lastopening) // ')')
    call draw_planes()
    call draw_objects()
    do i = numds - 1, 0, -1
      if (ds(i)%hasmid) call draw_masked_wall(i, ds(i)%x1, ds(i)%x2)
    end do
    if (sideview == 0) call draw_weapon()
  end subroutine

  ! ------------------------------------------------------------ the tree

  recursive subroutine visit_node(n0)
    integer, intent(in) :: n0
    integer :: n, side
    n = n0
    do while (iand(n, 32768) == 0)
      side = point_on_node_side(vx0, vy0, n)
      call visit_node(nodes(n)%child(side))
      side = 1 - side
      if (.not. box_visible(nodes(n)%bbox(:, side))) return
      n = nodes(n)%child(side)
    end do
    call visit_subsector(iand(n, 32767))
  end subroutine

  logical function box_visible(b) result(r)
    integer, intent(in) :: b(0:3)                ! top, bottom, left, right
    integer, parameter :: t = 0, o = 1, l = 2, e = 3
    ! corners by position of the eye: x1, y1, x2, y2
    integer, parameter :: corner(4, 0:10) = reshape([ &
      e, t, l, o,   e, t, l, t,   e, o, l, t,   0, 0, 0, 0, &
      l, t, l, o,   0, 0, 0, 0,   e, o, e, t,   0, 0, 0, 0, &
      l, t, e, o,   l, o, e, o,   l, o, e, t], [4, 11])
    integer :: px, py, p, a1, a2, sx1, sx2
    px = 2; py = 2
    if (vx0 <= b(l)) then
      px = 0
    else if (vx0 < b(e)) then
      px = 1
    end if
    if (vy0 >= b(t)) then
      py = 0
    else if (vy0 > b(o)) then
      py = 1
    end if
    p = 4*py + px
    r = .true.
    if (p == 5) return
    a1 = eye_angle(b(corner(1, p)), b(corner(2, p))) - vang
    a2 = eye_angle(b(corner(3, p)), b(corner(4, p))) - vang
    if (bge(a1 - a2, ang180)) return
    r = .false.
    if (.not. to_columns(a1, a2, sx1, sx2)) return
    r = .not. all(closed(sx1:sx2-1))
  end function

  ! Columns between two angles relative to the view. False: nothing is visible
  logical function to_columns(a1, a2, sx1, sx2) result(ok)
    integer, intent(in) :: a1, a2
    integer, intent(out) :: sx1, sx2
    integer :: l, r, span, t
    l = a1; r = a2
    span = l - r
    ok = .false.
    sx1 = 0; sx2 = 0
    t = l + clipangle
    if (bgt(t, 2*clipangle)) then
      if (bge(t - 2*clipangle, span)) return
      l = clipangle
    end if
    t = clipangle - r
    if (bgt(t, 2*clipangle)) then
      if (bge(t - 2*clipangle, span)) return
      r = -clipangle
    end if
    sx1 = angtox(iand(shiftr(l + ang90, 19), 4095))
    sx2 = angtox(iand(shiftr(r + ang90, 19), 4095))
    ok = sx1 < sx2
  end function

  subroutine visit_subsector(n)
    integer, intent(in) :: n
    integer :: i
    fsec = subs(n)%sector
    associate (s => sectors(fsec))
      floorplane = -1
      if (s%floorh < vz0) floorplane = find_plane(s%floorh, s%floorpic, s%light)
      ceilplane = -1
      if (s%ceilh > vz0 .or. s%ceilpic == skyflatnum) ceilplane = find_plane(s%ceilh, s%ceilpic, s%light)
      if (s%drawn /= picture) then
        s%drawn = picture
        call add_objects(fsec)
      end if
    end associate
    do i = subs(n)%first, subs(n)%first + subs(n)%n - 1
      call visit_seg(i)
    end do
    if (areas > 32) call fatal('R_Subsector: solidsegs overflow')
  end subroutine

  subroutine visit_seg(i)
    integer, intent(in) :: i
    integer :: a1, a2, x1, x2
    cseg = i
    associate (sg => segs(i))
      a1 = eye_angle(vx(sg%v1), vy(sg%v1))
      a2 = eye_angle(vx(sg%v2), vy(sg%v2))
      if (bge(a1 - a2, ang180)) return
      b1ang = a1
      if (.not. to_columns(a1 - vang, a2 - vang, x1, x2)) return
      bsec = sg%back
      if (bsec < 0) then
        call clip(x1, x2 - 1, .true.)
        return
      end if
      associate (f => sectors(fsec), b => sectors(bsec))
        if (b%ceilh <= f%floorh .or. b%floorh >= f%ceilh) then
          call clip(x1, x2 - 1, .true.)
        else if (b%ceilh /= f%ceilh .or. b%floorh /= f%floorh) then
          call clip(x1, x2 - 1, .false.)
        else if (b%ceilpic /= f%ceilpic .or. b%floorpic /= f%floorpic .or. b%light /= f%light .or. &
                 sides(sg%sidedef)%mid /= 0) then
          call clip(x1, x2 - 1, .false.)
        end if
      end associate
    end associate
  end subroutine

  ! Draws the columns that aren't closed, in unbroken runs
  subroutine clip(x1, x2, solid)
    integer, intent(in) :: x1, x2
    logical, intent(in) :: solid
    integer :: x, s, n
    if (solid) then
      n = 0
      do x = x1 - 1, x2 + 1
        if (closed(x)) then
          if (x == x1 - 1) then
            n = n + 1
          else if (.not. closed(x-1)) then
            n = n + 1
          end if
        end if
      end do
      if (n == 0) then
        areas = areas + 1
      else if (n >= 2) then
        areas = areas + 2 - n
      end if
    end if
    x = x1
    do while (x <= x2)
      if (closed(x)) then
        x = x + 1
        cycle
      end if
      s = x
      do while (x <= x2)
        if (closed(x)) exit
        x = x + 1
      end do
      call store_wall(s, x - 1)
    end do
    if (solid) closed(x1:x2) = .true.
  end subroutine

  ! ------------------------------------------------------------ surfaces

  integer function find_plane(height0, pic, light0) result(i)
    integer, intent(in) :: height0, pic, light0
    integer :: height, light
    height = height0; light = light0
    if (pic == skyflatnum) then
      height = 0; light = 0
    end if
    do i = 0, numplanes - 1
      if (planes(i)%height == height .and. planes(i)%pic == pic .and. planes(i)%light == light) return
    end do
    i = new_plane(height, pic, light)
    planes(i)%minx = 320
    planes(i)%maxx = -1
  end function

  integer function new_plane(height, pic, light) result(i)
    integer, intent(in) :: height, pic, light
    if (numplanes == maxplanes) call fatal('R_FindPlane: no more visplanes')
    i = numplanes
    numplanes = numplanes + 1
    planes(i)%height = height; planes(i)%pic = pic; planes(i)%light = light
    planes(i)%top(-1:w) = notop
  end function

  integer function check_plane(i, x1, x2) result(r)
    integer, intent(in) :: i, x1, x2
    associate (p => planes(i))
      if (all(p%top(max(x1, p%minx):min(x2, p%maxx)) == notop)) then
        p%minx = min(p%minx, x1)
        p%maxx = max(p%maxx, x2)
        r = i
        return
      end if
    end associate
    r = new_plane(planes(i)%height, planes(i)%pic, planes(i)%light)
    planes(r)%minx = x1
    planes(r)%maxx = x2
  end function

  subroutine draw_planes()
    integer :: i, x, ang
    do i = 0, numplanes - 1
      associate (p => planes(i))
        if (p%minx > p%maxx) cycle
        if (p%pic == skyflatnum) then
          call prepare_texture(skytexture)
          do x = p%minx, p%maxx
            if (p%top(x) == notop) cycle
            if (p%top(x) > p%bottom(x)) cycle
            ang = shiftr(vang + xtoang(x), 22)
            call wall_column(x, p%top(x), p%bottom(x), skytexture, ang, 100*fracunit, shifta(piscale, d), 0)
          end do
        else
          call draw_flat(i)
        end if
      end associate
    end do
  end subroutine

  subroutine draw_flat(n)
    integer, intent(in) :: n
    integer(b1), pointer, contiguous :: f(:)
    integer :: start(0:199), x, pt, pb, nt, nb, pheight, q, bx, by
    associate (p => planes(n))
      f(0:) => flat_data(flat_shown(p%pic))
      pheight = abs(p%height - vz0)
      q = light_step(p%light, 0)
      bx = fdiv(acos32(vang - ang90), cxfrac)
      by = -fdiv(asin32(vang - ang90), cxfrac)
      p%top(p%minx-1) = notop
      p%top(p%maxx+1) = notop
      pt = notop; pb = 0
      do x = p%minx, p%maxx + 1
        nt = p%top(x); nb = p%bottom(x)
        if (nt == notop) nb = -1
        ! rows that end before x
        do while (pt < nt .and. pt <= pb)
          call run(pt, start(pt), x - 1)
          pt = pt + 1
        end do
        do while (pb > nb .and. pb >= pt)
          call run(pb, start(pb), x - 1)
          pb = pb - 1
        end do
        ! rows that begin at x
        do while (nt < pt .and. nt <= nb)
          start(nt) = x
          nt = nt + 1
        end do
        do while (nb > pb .and. nb >= nt)
          start(nb) = x
          nb = nb - 1
        end do
        pt = p%top(x); pb = p%bottom(x)
        if (pt == notop) pb = -1
      end do
    end associate
  contains
    subroutine run(y, x1, x2)
      integer, intent(in) :: y, x1, x2
      integer :: t, l, a, px, py, pos, step, k, c, lev, o
      t = fmul(pheight, yslope(y))
      l = fmul(t, distscale(x1))
      a = vang + xtoang(x1)
      px = vx0 + fmul(acos32(a), l)
      py = -vy0 - fmul(asin32(a), l)
      if (fixedmap /= 0) then
        lev = fixedmap
      else
        lev = zlight(min(127, shiftr(t, 20)), q)
      end if
      pos = pack2(px, py)
      step = pack2(fmul(t, bx), fmul(t, by))
      if (d == 0) then
        o = rowstart(y)
        do k = o + x1, o + x2
          c = iand(int(f(ior(shiftr(pos, 26), iand(shiftr(pos, 4), 4032)) )), 255)
          scr(k) = colormaps(c, lev)
          pos = pos + step
        end do
      else
        o = rowstart(y)
        do k = x1, x2
          c = colormaps(iand(int(f(ior(shiftr(pos, 26), iand(shiftr(pos, 4), 4032)) )), 255), lev)
          scr(o + 2*k) = c
          scr(o + 2*k + 1) = c
          pos = pos + step
        end do
      end if
    end subroutine
    pure integer function pack2(a, b)
      integer, intent(in) :: a, b
      pack2 = ior(iand(shiftl(a, 10), int(z'FFFF0000')), iand(shifta(b, 6), 65535))
    end function
  end subroutine

  ! ------------------------------------------------------------ walls

  ! A column of a texture that fills rows y1 to y2
  subroutine wall_column(x, y1, y2, tex, col, texmid, iscale, lev)
    integer, intent(in) :: x, y1, y2, tex, col, texmid, iscale, lev
    integer :: y, frac, o, c, tc
    if (y2 < y1) return
    if (y1 < 0 .or. y2 + viewwindowy >= 200 .or. y2 >= h) &
      call fatal('R_DrawColumn: ' // itoa(y1) // ' to ' // itoa(y2) // ' at ' // itoa(x))
    frac = texmid + (y1 - cy)*iscale
    tc = iand(col, textures(tex)%mask)
    o = rowstart(y1) + shiftl(x, d)
    associate (p => textures(tex)%pix)
      if (d == 0) then
        do y = y1, y2
          scr(o) = colormaps(iand(int(p(iand(shiftr(frac, 16), 127), tc)), 255), lev)
          o = o + 320
          frac = frac + iscale
        end do
      else
        do y = y1, y2
          c = colormaps(iand(int(p(iand(shiftr(frac, 16), 127), tc)), 255), lev)
          scr(o) = c; scr(o+1) = c
          o = o + 320
          frac = frac + iscale
        end do
      end if
    end associate
  end subroutine

  integer function true_scale(x, n, dist) result(s)
    integer, intent(in) :: x, n, dist
    integer :: p, q
    p = shiftl(fmul(cxfrac, asin32(ang90 + vang + xtoang(x) - n)), d)
    q = fmul(dist, asin32(ang90 + xtoang(x)))
    if (q > shifta(p, 16)) then
      s = fdiv(p, q)
      if (s > 64*fracunit) then
        s = 64*fracunit
      else if (s < 256) then
        s = 256
      end if
    else
      s = 64*fracunit
    end if
  end function

  integer function axis_light(i) result(a)
    integer, intent(in) :: i
    a = 0
    if (vy(segs(i)%v1) == vy(segs(i)%v2)) then
      a = -1
    else if (vx(segs(i)%v1) == vx(segs(i)%v2)) then
      a = 1
    end if
  end function

  subroutine store_wall(x1, x2)
    integer, intent(in) :: x1, x2
    integer :: n, s, hyp, dist, scale, step, wtop, wbot, whigh, wlow, midtex, toptex, bottex, off, cang, x
    integer :: midmid, topmid, botmid, topfrac, topstep, botfrac, botstep, highfrac, highstep, lowfrac, lowstep
    integer :: yl, yh, t, b, m, tcol, idx, iscale, q, lev
    logical :: markfloor, markceil, masked, textured, shut
    if (numds == maxsegs) return
    associate (z => ds(numds), sg => segs(cseg), sd => sides(segs(cseg)%sidedef), f => sectors(fsec), l => lines(segs(cseg)%line))
      l%flags = ior(l%flags, ml_mapped)
      n = sg%angle + ang90
      s = abs(n - b1ang)
      if (bgt(s, ang90)) s = ang90
      hyp = eye_dist(vx(sg%v1), vy(sg%v1))
      dist = fmul(hyp, asin32(ang90 - s))
      z%seg = cseg; z%x1 = x1; z%x2 = x2
      scale = true_scale(x1, n, dist)
      z%scale1 = scale
      step = 0
      z%scale2 = scale
      if (x2 > x1) then
        z%scale2 = true_scale(x2, n, dist)
        step = (z%scale2 - scale)/(x2 - x1)
      end if
      z%step = step
      wtop = f%ceilh - vz0
      wbot = f%floorh - vz0
      whigh = 0; wlow = 0
      midtex = 0; toptex = 0; bottex = 0
      midmid = 0; topmid = 0; botmid = 0
      masked = .false.
      z%hasmid = .false.
      z%topclip = -1000000; z%botclip = -1000000
      z%sil = 0; z%bsil = 0; z%tsil = 0
      if (bsec < 0) then
        midtex = sd%mid
        markfloor = .true.; markceil = .true.
        if (iand(l%flags, ml_dontpegbottom) /= 0) then
          midmid = f%floorh + shiftl(textures(sd%mid)%height, 16) - vz0
        else
          midmid = wtop
        end if
        midmid = midmid + sd%yoff
        z%sil = 3
        z%topclip = full - x1
        z%botclip = negone - x1
        z%bsil = maxint
        z%tsil = minint
      else
        associate (k => sectors(bsec))
          if (f%floorh > k%floorh) then
            z%sil = 1
            z%bsil = f%floorh
          else if (k%floorh > vz0) then
            z%sil = 1
            z%bsil = maxint
          end if
          if (f%ceilh < k%ceilh) then
            z%sil = ior(z%sil, 2)
            z%tsil = f%ceilh
          else if (k%ceilh < vz0) then
            z%sil = ior(z%sil, 2)
            z%tsil = minint
          end if
          if (k%ceilh <= f%floorh) then
            z%botclip = negone - x1
            z%bsil = maxint
            z%sil = ior(z%sil, 1)
          end if
          if (k%floorh >= f%ceilh) then
            z%topclip = full - x1
            z%tsil = minint
            z%sil = ior(z%sil, 2)
          end if
          whigh = k%ceilh - vz0
          wlow = k%floorh - vz0
          if (f%ceilpic == skyflatnum .and. k%ceilpic == skyflatnum) wtop = whigh
          shut = k%ceilh <= f%floorh .or. k%floorh >= f%ceilh
          markfloor = shut .or. wlow /= wbot .or. k%floorpic /= f%floorpic .or. k%light /= f%light
          markceil = shut .or. whigh /= wtop .or. k%ceilpic /= f%ceilpic .or. k%light /= f%light
          if (whigh < wtop) then
            toptex = sd%top
            if (iand(l%flags, ml_dontpegtop) /= 0) then
              topmid = wtop
            else
              topmid = k%ceilh + shiftl(textures(sd%top)%height, 16) - vz0
            end if
          end if
          if (wlow > wbot) then
            bottex = sd%bottom
            if (iand(l%flags, ml_dontpegbottom) /= 0) then
              botmid = wtop
            else
              botmid = wlow
            end if
          end if
          topmid = topmid + sd%yoff
          botmid = botmid + sd%yoff
          if (sd%mid /= 0) then
            masked = .true.
            z%hasmid = .true.
            z%mcol = lastopening - x1
            lastopening = lastopening + x2 - x1 + 1
          end if
        end associate
      end if
      if (midtex /= 0) midtex = textrans(midtex)
      if (toptex /= 0) toptex = textrans(toptex)
      if (bottex /= 0) bottex = textrans(bottex)
      if (midtex /= 0) call prepare_texture(midtex)
      if (toptex /= 0) call prepare_texture(toptex)
      if (bottex /= 0) call prepare_texture(bottex)
      textured = midtex /= 0 .or. toptex /= 0 .or. bottex /= 0 .or. masked
      off = 0; cang = 0; q = 0
      if (textured) then
        off = fmul(hyp, asin32(s))
        if (blt(n - b1ang, ang180)) off = -off
        off = off + sd%xoff + sg%offset
        cang = ang90 + vang - n
        q = light_step(f%light, axis_light(cseg))
      end if
      if (f%floorh >= vz0) markfloor = .false.
      if (f%ceilh <= vz0 .and. f%ceilpic /= skyflatnum) markceil = .false.
      wtop = shifta(wtop, 4); wbot = shifta(wbot, 4)
      topstep = -fmul(step, wtop)
      topfrac = shifta(cyfrac, 4) - fmul(wtop, scale)
      botstep = -fmul(step, wbot)
      botfrac = shifta(cyfrac, 4) - fmul(wbot, scale)
      highfrac = 0; highstep = 0; lowfrac = 0; lowstep = 0
      if (bsec >= 0) then
        whigh = shifta(whigh, 4); wlow = shifta(wlow, 4)
        highfrac = shifta(cyfrac, 4) - fmul(whigh, scale)
        highstep = -fmul(step, whigh)
        lowfrac = shifta(cyfrac, 4) - fmul(wlow, scale)
        lowstep = -fmul(step, wlow)
      end if
      if (markceil) ceilplane = check_plane(ceilplane, x1, x2)
      if (markfloor) floorplane = check_plane(floorplane, x1, x2)

      do x = x1, x2
        yl = max(shifta(topfrac + 4095, 12), ceilclip(x) + 1)
        if (markceil) then
          t = ceilclip(x) + 1
          b = min(yl - 1, floorclip(x) - 1)
          if (t <= b .and. t >= 0 .and. b < h) then
            planes(ceilplane)%top(x) = t
            planes(ceilplane)%bottom(x) = b
          end if
        end if
        yh = min(shifta(botfrac, 12), floorclip(x) - 1)
        if (markfloor) then
          t = max(yh + 1, ceilclip(x) + 1)
          b = floorclip(x) - 1
          if (t <= b .and. t >= 0 .and. b < h) then
            planes(floorplane)%top(x) = t
            planes(floorplane)%bottom(x) = b
          end if
        end if
        tcol = 0; lev = 0; iscale = 0
        if (textured) then
          tcol = shifta(off - fmul(tangent(shiftr(cang + xtoang(x), 19)), dist), 16)
          if (fixedmap /= 0) then
            lev = fixedmap
          else
            idx = shiftr(scale, 12)
            lev = scalelight(min(47, idx), q)
          end if
          iscale = int(shiftr(-1_i8, 32) / max(1_i8, u64(scale)))
        end if
        if (midtex /= 0) then
          call wall_column(x, yl, yh, midtex, tcol, midmid, iscale, lev)
        end if
        if (bsec < 0) then
          ceilclip(x) = h
          floorclip(x) = -1
        else
          if (toptex /= 0) then
            m = min(shifta(highfrac, 12), floorclip(x) - 1)
            if (m >= yl) then
              call wall_column(x, yl, m, toptex, tcol, topmid, iscale, lev)
              ceilclip(x) = sext16(m)
            else
              ceilclip(x) = sext16(yl - 1)
            end if
          else if (markceil) then
            ceilclip(x) = sext16(yl - 1)
          end if
          if (bottex /= 0) then
            m = max(shifta(lowfrac + 4095, 12), ceilclip(x) + 1)
            if (m <= yh) then
              call wall_column(x, m, yh, bottex, tcol, botmid, iscale, lev)
              floorclip(x) = sext16(m)
            else
              floorclip(x) = sext16(yh + 1)
            end if
          else if (markfloor) then
            floorclip(x) = sext16(yh + 1)
          end if
          if (masked) openings(z%mcol + x) = sext16(tcol)
        end if
        scale = scale + step
        topfrac = topfrac + topstep
        botfrac = botfrac + botstep
        highfrac = highfrac + highstep
        lowfrac = lowfrac + lowstep
      end do

      if ((iand(z%sil, 2) /= 0 .or. masked) .and. z%topclip == -1000000) then
        openings(lastopening:lastopening + x2 - x1) = ceilclip(x1:x2)
        z%topclip = lastopening - x1
        lastopening = lastopening + x2 - x1 + 1
      end if
      if ((iand(z%sil, 1) /= 0 .or. masked) .and. z%botclip == -1000000) then
        openings(lastopening:lastopening + x2 - x1) = floorclip(x1:x2)
        z%botclip = lastopening - x1
        lastopening = lastopening + x2 - x1 + 1
      end if
      if (masked .and. iand(z%sil, 2) == 0) then
        z%sil = ior(z%sil, 2)
        z%tsil = minint
      end if
      if (masked .and. iand(z%sil, 1) == 0) then
        z%sil = ior(z%sil, 1)
        z%bsil = maxint
      end if
    end associate
    numds = numds + 1
  end subroutine

  ! ------------------------------------------------------------ columns made of strips

  ! data: bytes of a picture or of put-together columns; o: where the strips start (from 1); last: the last byte that counts
  subroutine strips(data, o0, last, x, texmid, scale, iscale, lev, color, up, low)
    integer(b1), intent(in), contiguous :: data(:)
    integer, intent(in) :: o0, last, x, texmid, scale, iscale, lev, color, up, low
    integer :: o, t, n, e, e2, y1, y2, y, frac, p, c, k, base, tr, i
    o = o0
    e = cyfrac - fmul(texmid, scale)
    do
      if (o > last) return
      t = u8(data, o)
      if (t == 255) return
      if (o + 1 > last) return
      n = u8(data, o + 1)
      e2 = e + scale*t
      y1 = max(shifta(e2 + 65535, 16), up + 1)
      y2 = min(shifta(e2 + scale*n - 1, 16), low - 1)
      base = o + 3
      o = o + n + 4
      if (y1 > y2) cycle
      if (lev < 0) then
        if (y1 == 0) y1 = 1
        if (y2 == h - 1) y2 = h - 2
        if (y1 > y2) cycle
      end if
      if (y1 < 0 .or. y2 >= h) call fatal('R_DrawColumn: ' // itoa(y1) // ' to ' // itoa(y2) // ' at ' // itoa(x))
      p = rowstart(y1) + shiftl(x, d)
      if (lev < 0) then
        do y = y1, y2
          k = fuzz(fuzzpos)
          fuzzpos = fuzzpos + 1
          if (fuzzpos == 50) fuzzpos = 0
          scr(p) = colormaps(scr(p + k), 6)
          if (d /= 0) scr(p + 1) = colormaps(scr(p + 1 + k), 6)
          p = p + 320
        end do
        cycle
      end if
      frac = texmid - shiftl(t, 16) + (y1 - cy)*iscale
      tr = 0
      if (color == 1) tr = 96 - 112
      if (color == 2) tr = 64 - 112
      if (color == 3) tr = 32 - 112
      do y = y1, y2
        if (color == 0) then
          i = base + iand(shiftr(frac, 16), 127)
        else
          i = base + shifta(frac, 16)
        end if
        c = 0
        if (i >= 1 .and. i <= size(data)) c = u8(data, i)
        if (color /= 0) then
          if (c >= 112 .and. c <= 127) c = c + tr
        end if
        c = colormaps(c, lev)
        scr(p) = c
        if (d /= 0) scr(p + 1) = c
        p = p + 320
        frac = frac + iscale
      end do
    end do
  end subroutine

  subroutine draw_masked_wall(n, x1, x2)
    integer, intent(in) :: n, x1, x2
    integer :: tex, q, texmid, scale, x, lev, c, col, iscale
    integer(b1), pointer, contiguous :: p(:)
    associate (z => ds(n), sg => segs(ds(n)%seg))
      associate (sd => sides(sg%sidedef), f => sectors(sg%front), b => sectors(sg%back))
        tex = textrans(sd%mid)
        call prepare_texture(tex)
        q = light_step(f%light, axis_light(z%seg))
        scale = z%scale1 + (x1 - z%x1)*z%step
        if (iand(lines(sg%line)%flags, ml_dontpegbottom) /= 0) then
          texmid = max(f%floorh, b%floorh) + shiftl(textures(tex)%height, 16) - vz0
        else
          texmid = min(f%ceilh, b%ceilh) - vz0
        end if
        texmid = texmid + sd%yoff
        do x = x1, x2
          c = openings(z%mcol + x)
          if (c /= 32767) then
            lev = fixedmap
            if (lev == 0) lev = scalelight(min(47, shiftr(scale, 12)), q)
            iscale = int(shiftr(-1_i8, 32) / max(1_i8, u64(scale)))
            col = iand(c, textures(tex)%mask)
            associate (t => textures(tex))
              if (t%collump(col) >= 0) then
                p => lump_data(t%collump(col))
                call strips(p, t%colofs(col) - 3 + 1, size(p), x, texmid, scale, iscale, lev, 0, &
                  openings(z%topclip + x), openings(z%botclip + x))
              else if (t%colofs(col) > 0) then
                call strips(t%comp, t%colofs(col) - 3 + 1, t%compsize, x, texmid, scale, iscale, lev, 0, &
                  openings(z%topclip + x), openings(z%botclip + x))
              end if
            end associate
            openings(z%mcol + x) = 32767
          end if
          scale = scale + z%step
        end do
      end associate
    end associate
  end subroutine

  ! ------------------------------------------------------------ objects

  subroutine add_objects(s)
    integer, intent(in) :: s
    type(mobj), pointer :: t
    integer :: q
    q = light_step(sectors(s)%light, 0)
    t => sectors(s)%things
    do while (associated(t))
      call add_object(t, q)
      t => t%snext
    end do
  end subroutine

  subroutine find_sprite(sprite, frame, view, lump, flip)
    integer, intent(in) :: sprite, frame, view
    integer, intent(out) :: lump
    logical, intent(out) :: flip
    integer :: f, v
    if (sprite < 0 .or. sprite >= numsprites) call fatal('R_ProjectSprite: invalid sprite number ' // itoa(sprite))
    f = iand(frame, 32767)
    if (f >= spritedefs(sprite)%nframes) call fatal('R_ProjectSprite: invalid sprite frame ' // itoa(sprite) // ' : ' // itoa(frame))
    associate (r => spritedefs(sprite)%f(f))
      v = 0
      if (r%rotate == 1) v = view
      lump = r%lump(v)
      flip = r%flip(v)
    end associate
  end subroutine

  subroutine add_object(t, q)
    type(mobj), pointer, intent(in) :: t
    integer, intent(in) :: q
    integer :: ox, oy, depth, side, a, lump, x1, x2, wid, left, top, is, view
    integer(b1), pointer, contiguous :: p(:)
    logical :: flip
    integer, parameter :: nine = int(z'90000000')     ! nine times half of 45 degrees
    ox = t%x - vx0; oy = t%y - vy0
    depth = fmul(ox, vcos) + fmul(oy, vsin)
    if (depth < 4*fracunit) return
    side = fmul(ox, vsin) - fmul(oy, vcos)
    if (abs(side) > shiftl(depth, 2)) return
    a = fdiv(cxfrac, depth)
    view = shiftr(eye_angle(t%x, t%y) - t%angle + nine, 29)
    call find_sprite(t%sprite, t%frame, view, lump, flip)
    p => lump_data(lump)
    wid = shiftl(s16(p, 1), 16); left = shiftl(s16(p, 5), 16); top = shiftl(s16(p, 7), 16)
    side = side - left
    x1 = shifta(cxfrac + fmul(side, a), 16)
    if (x1 > w) return
    side = side + wid
    x2 = shifta(cxfrac + fmul(side, a), 16) - 1
    if (x2 < 0) return
    if (numvis == maxvis) return
    associate (v => vis(numvis))
      v%scale = shiftl(a, d)
      v%gx = t%x; v%gy = t%y; v%gz = t%z
      v%gzt = t%z + top
      v%texmid = v%gzt - vz0
      v%x1 = max(0, x1); v%x2 = min(w - 1, x2)
      is = fdiv(fracunit, a)
      if (flip) then
        v%startfrac = wid - 1
        v%xiscale = -is
      else
        v%startfrac = 0
        v%xiscale = is
      end if
      if (v%x1 > x1) v%startfrac = v%startfrac + v%xiscale*(v%x1 - x1)
      v%lump = lump
      v%color = iand(shiftr(t%flags, 26), 3)
      if (iand(t%flags, mf_shadowed) /= 0) then
        v%light = -1
      else if (fixedmap /= 0) then
        v%light = fixedmap
      else if (iand(t%frame, 32768) /= 0) then
        v%light = 0
      else
        v%light = scalelight(max(0, min(47, shifta(v%scale, 12))), q)
      end if
    end associate
    numvis = numvis + 1
  end subroutine

  subroutine draw_vis(v, up, low)
    type(vis_t), intent(in) :: v
    integer, intent(in) :: up(0:), low(0:)
    integer(b1), pointer, contiguous :: p(:)
    integer :: x, frac, c, wid
    p => lump_data(v%lump)
    wid = s16(p, 1)
    frac = v%startfrac
    do x = v%x1, v%x2
      c = shifta(frac, 16)
      if (c < 0 .or. c >= wid) call fatal('R_DrawSpriteRange: bad texturecolumn')
      call strips(p, s32(p, 9 + 4*c) + 1, size(p), x, v%texmid, v%scale, shifta(abs(v%xiscale), d), v%light, &
        merge(0, v%color, v%light < 0), up(x), low(x))
      frac = frac + v%xiscale
    end do
  end subroutine

  subroutine draw_objects()
    integer :: order(0:maxvis-1), i, j, k, n, x, r1, r2, lo, hi, sil
    integer :: up(0:maxw-1), low(0:maxw-1)
    do i = 0, numvis - 1
      j = i
      do while (j > 0)
        if (vis(order(j-1))%scale <= vis(i)%scale) exit
        order(j) = order(j-1)
        j = j - 1
      end do
      order(j) = i
    end do
    do k = 0, numvis - 1
      associate (v => vis(order(k)))
        do x = v%x1, v%x2
          up(x) = -2; low(x) = -2
        end do
        do n = numds - 1, 0, -1
          associate (z => ds(n))
            if (z%x1 > v%x2 .or. z%x2 < v%x1) cycle
            if (z%sil == 0 .and. .not. z%hasmid) cycle
            r1 = max(z%x1, v%x1); r2 = min(z%x2, v%x2)
            hi = max(z%scale1, z%scale2); lo = min(z%scale1, z%scale2)
            if (hi < v%scale) then
              if (z%hasmid) call draw_masked_wall(n, r1, r2)
              cycle
            end if
            if (lo < v%scale) then
              if (front_of(z%seg, v%gx, v%gy)) then
                if (z%hasmid) call draw_masked_wall(n, r1, r2)
                cycle
              end if
            end if
            sil = z%sil
            if (v%gz >= z%bsil) sil = iand(sil, 2)
            if (v%gzt <= z%tsil) sil = iand(sil, 1)
            if (iand(sil, 1) /= 0) then
              do x = r1, r2
                if (low(x) == -2) low(x) = openings(z%botclip + x)
              end do
            end if
            if (iand(sil, 2) /= 0) then
              do x = r1, r2
                if (up(x) == -2) up(x) = openings(z%topclip + x)
              end do
            end if
          end associate
        end do
        do x = v%x1, v%x2
          if (low(x) == -2) low(x) = h
          if (up(x) == -2) up(x) = -1
        end do
        call draw_vis(v, up, low)
      end associate
    end do
  end subroutine

  logical function front_of(i, x, y)
    integer, intent(in) :: i, x, y
    associate (sg => segs(i))
      front_of = point_on_raw_side(x, y, vx(sg%v1), vy(sg%v1), vx(sg%v2) - vx(sg%v1), vy(sg%v2) - vy(sg%v1)) == 0
    end associate
  end function

  subroutine draw_weapon()
    integer :: i, st, lump, x1, x2, tx, wid, q
    integer(b1), pointer, contiguous :: p(:)
    logical :: flip
    type(vis_t) :: v
    integer :: up(0:maxw-1), low(0:maxw-1)
    up = -1
    low = h
    q = light_step(sectors(vmo%sec)%light, 0)
    do i = 0, 1
      st = players(vplayer)%psp_state(i)
      if (st == 0) cycle
      call find_sprite(st_sprite(st), st_frame(st), 0, lump, flip)
      p => lump_data(lump)
      wid = shiftl(s16(p, 1), 16)
      tx = players(vplayer)%psp_x(i) - 160*fracunit - shiftl(s16(p, 5), 16)
      x1 = shifta(cxfrac + fmul(tx, pscale), 16)
      if (x1 > w) cycle
      tx = tx + wid
      x2 = shifta(cxfrac + fmul(tx, pscale), 16) - 1
      if (x2 < 0) cycle
      v%texmid = 100*fracunit + 32768 - (players(vplayer)%psp_y(i) - shiftl(s16(p, 7), 16))
      v%x1 = max(0, x1); v%x2 = min(w - 1, x2)
      v%scale = shiftl(pscale, d)
      if (flip) then
        v%startfrac = wid - 1
        v%xiscale = -piscale
      else
        v%startfrac = 0
        v%xiscale = piscale
      end if
      if (v%x1 > x1) v%startfrac = v%startfrac + v%xiscale*(v%x1 - x1)
      v%lump = lump
      v%color = 0
      associate (pw => players(vplayer)%powers(pw_invis))
        if (pw > 128 .or. iand(pw, 8) /= 0) then
          v%light = -1
        else if (fixedmap /= 0) then
          v%light = fixedmap
        else if (iand(st_frame(st), 32768) /= 0) then
          v%light = 0
        else
          v%light = scalelight(47, q)
        end if
      end associate
      call draw_vis(v, up, low)
    end do
  end subroutine
end module render
