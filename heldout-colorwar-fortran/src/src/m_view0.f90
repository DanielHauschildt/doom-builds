! First person: the picture of chapter 09, pixel by pixel, with the paint of VARIANT §7.
module m_view0
  use m_look
  use m_ctl
  use m_draw
  implicit none
  private
  public :: view0_draw, view0_size, vwidth, vheight, vleft, vtop, eyeoff
  integer :: vwidth = 288, vheight = 144, vleft = 16, vtop = 12
  integer :: eyeoff = 0                                    ! only for the eye: diving lowers it
  integer :: dd = 1, w = 288, c = 144, m = 72, h = 144, proj = 0
  integer :: xofa(0:4095) = 0, aofx(0:320) = 0, edge = 0
  integer :: lasts = -1, lastd = -1
  ! this picture
  integer :: ex, ey, ez, va, extra, fixed
  integer :: ucl(0:319), lcl(0:319)                    ! U and L
  logical :: shut(0:319)
  integer, parameter :: MAXST = 256, MAXSURF = 128, MAXVS = 128
  type surf_t
    integer :: hgt = 0, flat = 0, light = 0, minx = 0, maxx = 0
  end type surf_t
  type(surf_t) :: sf(MAXSURF)
  integer :: stop(0:319, MAXSURF), sbot(0:319, MAXSURF), nsf = 0  ! top > bottom: no rows
  integer, parameter :: NOTOP = 999
  type stretch_t
    integer :: seg, x1, x2, s1, s2, e
    integer :: hide                                        ! 1 below, 2 above
    integer :: hbot, htop                                  ! objects concerned
    logical :: masked, fixup, fixlow
  end type stretch_t
  type(stretch_t) :: st(MAXST)
  integer :: upc(0:319, MAXST), loc(0:319, MAXST), mcol(0:319, MAXST)
  integer :: nst = 0
  type vis_t
    integer :: x1, x2, a, i, startf, t, scale, px, py, pz, pzt, li
    type(look_t) :: k
    logical :: withprev = .false.
  end type vis_t
  type(vis_t) :: vs(2*MAXVS)
  integer :: nvs = 0, ncount = 0
  integer, allocatable :: secseen(:)
  integer :: picno = 0, areas = 2, fuzzpos = 0
  integer, parameter :: fuzz(0:49) = [1,-1,1,-1,1,1,-1,1,1,-1, 1,1,1,-1,1,1,1,-1,-1,-1, -1,1,-1,-1,1,1,1,1,-1,1, &
    -1,1,1,-1,-1,1,1,-1,-1,-1, -1,1,1,1,1,-1,1,1,-1,1]
  logical :: dry = .false.
  type(decal_t) :: hd(40)
  real :: hu(40), hz(40)
  integer :: nhd = 0
contains
  subroutine view0_size()                                  ! chapter 09 §2 and §3.1
    integer :: i, t, x
    integer(int64) :: f
    if (screenblocks == lasts .and. detail == lastd) return
    lasts = screenblocks; lastd = detail
    if (screenblocks == 11) then; vwidth = 320; vheight = 200
    else if (screenblocks == 10) then; vwidth = 320; vheight = 168
    else; vwidth = screenblocks*32; vheight = iand(screenblocks*168/10, not(7)); end if
    vleft = (320 - vwidth)/2; vtop = 0; if (vwidth < 320) vtop = (168 - vheight)/2
    dd = detail + 1; w = vwidth/dd; c = w/2; h = vheight; m = h/2; proj = c*65536
    f = fdiv(proj, tangent(3072))
    do i = 0, 4095
      t = tangent(i)
      if (t > 131072) then; xofa(i) = 0
      else if (t < -131072) then; xofa(i) = w
      else
        x = shifta(proj - fmul(t, int(f)) + 65535, 16); xofa(i) = max(0, min(w, x))
      end if
    end do
    do x = 0, w
      i = 0
      do while (xofa(i) > x); i = i + 1; end do
      aofx(x) = shiftl(i, 19) - ANG90
    end do
    edge = aofx(0)
  end subroutine view0_size
  pure integer function tangent(i)
    integer, intent(in) :: i
    if (i < 4096) then; tangent = tantab(i); else; tangent = sintab(i - 4096); end if
  end function tangent
  integer function walldist(x, y)
    integer, intent(in) :: x, y
    integer :: dx, dy, t
    dx = abs(x - ex); dy = abs(y - ey)
    if (dy > dx) then; t = dx; dx = dy; dy = t; end if
    walldist = 0; if (dx == 0) return
    walldist = fdiv(dx, sintab(shiftr(atantab(shifta(fdiv(dy, dx), 5)) + ANG90, 19)))
  end function walldist
  subroutine view0_draw(p, onlymarks)
    integer, intent(in) :: p
    logical, intent(in) :: onlymarks                       ! only marks the lines seen
    integer :: i
    call view0_size()
    dry = onlymarks
    associate (q => pl(p))
      ex = mo(q%mo)%x; ey = mo(q%mo)%y; ez = q%viewz + eyeoff; va = mo(q%mo)%angle; extra = q%extralight; fixed = q%fixedcm
    end associate
    if (dry) ez = pl(p)%viewz
    ucl(0:w-1) = -1; lcl(0:w-1) = h; shut = .false.
    nsf = 0; nst = 0; nvs = 0; ncount = 0; picno = picno + 1; areas = 2
    if (allocated(secseen)) then; if (size(secseen) /= nsc + 2) deallocate (secseen); end if
    if (.not. allocated(secseen)) then; allocate (secseen(0:nsc+1)); secseen = 0; end if
    if (nnd == 0) then; call subsector(0); else; call node(nnd - 1); end if
    if (dry) return
    do i = 1, nsf; call surface(i); end do
    call objects()
    do i = nst, 1, -1
      if (st(i)%masked) call holes(i, st(i)%x1, st(i)%x2)
    end do
    if (.not. pl(p)%dive .and. parm('-left') == 0 .and. parm('-right') == 0) call weapon(p)
  end subroutine view0_draw
  ! ------------------------------------------------------------------ the way through the level
  recursive subroutine node(n)
    integer, intent(in) :: n
    integer :: s
    if (iand(n, 32768) /= 0) then; call subsector(iand(n, 32767)); return; end if
    s = nodeside(ex, ey, nd(n)%x, nd(n)%y, nd(n)%dx, nd(n)%dy)
    call node(nd(n)%ch(s))
    if (boxvisible(nd(n)%bb(:, ieor(s, 1)))) call node(nd(n)%ch(ieor(s, 1)))
  end subroutine node
  logical function boxvisible(b)                           ! box: top, bottom, left, right
    integer, intent(in) :: b(0:3)
    integer :: x1, y1, x2, y2, a1, a2, span, t, bx, by, s1, s2
    boxvisible = .true.
    if (ex <= b(2)) then; bx = 0; else if (ex < b(3)) then; bx = 1; else; bx = 2; end if
    if (ey >= b(0)) then; by = 0; else if (ey > b(1)) then; by = 1; else; by = 2; end if
    select case (by*3 + bx)
    case (0); x1 = b(3); y1 = b(0); x2 = b(2); y2 = b(1)
    case (1); x1 = b(3); y1 = b(0); x2 = b(2); y2 = b(0)
    case (2); x1 = b(3); y1 = b(1); x2 = b(2); y2 = b(0)
    case (3); x1 = b(2); y1 = b(0); x2 = b(2); y2 = b(1)
    case (4); return
    case (5); x1 = b(3); y1 = b(1); x2 = b(3); y2 = b(0)
    case (6); x1 = b(2); y1 = b(0); x2 = b(3); y2 = b(1)
    case (7); x1 = b(2); y1 = b(1); x2 = b(3); y2 = b(1)
    case default; x1 = b(2); y1 = b(1); x2 = b(3); y2 = b(0)
    end select
    a1 = pt2ang(ex, ey, x1, y1) - va; a2 = pt2ang(ex, ey, x2, y2) - va
    span = a1 - a2
    if (.not. ult(span, ANG180)) return
    boxvisible = .false.
    t = a1 + edge
    if (ugt(t, 2*edge)) then
      t = t - 2*edge; if (.not. ult(t, span)) return
      a1 = edge
    end if
    t = edge - a2
    if (ugt(t, 2*edge)) then
      t = t - 2*edge; if (.not. ult(t, span)) return
      a2 = -edge
    end if
    s1 = xofa(shiftr(a1 + ANG90, 19)); s2 = xofa(shiftr(a2 + ANG90, 19))
    if (s1 == s2) return
    boxvisible = any(.not. shut(s1:s2-1))
  end function boxvisible
  subroutine subsector(n)
    integer, intent(in) :: n
    integer :: s, fl, ce, i, g
    s = ss(n)%sec; fl = 0; ce = 0
    if (sc(s)%fh < ez) fl = findsurf(sc(s)%fh, sc(s)%fpic, sc(s)%light)
    if (sc(s)%ch > ez .or. sc(s)%cpic == skyflat) ce = findsurf(sc(s)%ch, sc(s)%cpic, sc(s)%light)
    if (secseen(s) /= picno) then
      secseen(s) = picno
      if (.not. dry) then
        i = sc(s)%things
        do while (i /= 0); call project(i, s); i = mo(i)%snext; end do
      end if
    end if
    do g = ss(n)%first, ss(n)%first + ss(n)%n - 1; call wall(g, s, fl, ce); end do
    if (areas > 32) call fatal('R_Subsector: solidsegs overflow')
  end subroutine subsector
  integer function findsurf(hh0, f, l0)
    integer, intent(in) :: hh0, f, l0
    integer :: hh, l
    hh = hh0; l = l0
    if (f == skyflat) then; hh = 0; l = 0; end if
    do findsurf = 1, nsf
      if (sf(findsurf)%hgt == hh .and. sf(findsurf)%flat == f .and. sf(findsurf)%light == l) return
    end do
    findsurf = newsurf(hh, f, l)
  end function findsurf
  integer function newsurf(hh, f, l)
    integer, intent(in) :: hh, f, l
    if (nsf == MAXSURF) call fatal('R_FindPlane: no more visplanes')
    nsf = nsf + 1; newsurf = nsf
    sf(nsf) = surf_t(hh, f, l, 320, -1); stop(:, nsf) = NOTOP; sbot(:, nsf) = -1
  end function newsurf
  subroutine checksurf(n, x1, x2)                          ! a stretch uses it
    integer, intent(inout) :: n
    integer, intent(in) :: x1, x2
    if (any(stop(x1:x2, n) /= NOTOP)) n = newsurf(sf(n)%hgt, sf(n)%flat, sf(n)%light)
  end subroutine checksurf
  ! ------------------------------------------------------------------ walls
  subroutine wall(g, fs, fl, ce)
    integer, intent(in) :: g, fs
    integer, intent(inout) :: fl, ce
    integer :: b1, b2, l, r, span, t, x1, x2, x, bs, a, b, n, i
    logical :: closes
    b1 = pt2ang(ex, ey, sg(g)%x1, sg(g)%y1); b2 = pt2ang(ex, ey, sg(g)%x2, sg(g)%y2)
    span = b1 - b2; if (.not. ult(span, ANG180)) return
    l = b1 - va; r = b2 - va
    t = l + edge
    if (ugt(t, 2*edge)) then
      t = t - 2*edge; if (.not. ult(t, span)) return
      l = edge
    end if
    t = edge - r
    if (ugt(t, 2*edge)) then
      t = t - 2*edge; if (.not. ult(t, span)) return
      r = -edge
    end if
    x1 = xofa(shiftr(l + ANG90, 19)); x2 = xofa(shiftr(r + ANG90, 19)) - 1
    if (x1 > x2) return
    bs = sg(g)%bsec; closes = bs < 0
    if (.not. closes) then
      closes = sc(bs)%ch <= sc(fs)%fh .or. sc(bs)%fh >= sc(fs)%ch
      if (.not. closes .and. sc(bs)%ch == sc(fs)%ch .and. sc(bs)%fh == sc(fs)%fh) then
        if (sc(bs)%cpic == sc(fs)%cpic .and. sc(bs)%fpic == sc(fs)%fpic .and. sc(bs)%light == sc(fs)%light .and. sd(sg(g)%sd)%mid == 0) return
      end if
    end if
    if (closes) then                                       ! the counter of closed areas (§15)
      n = 0
      if (x1 <= 0) then; n = n + 1; else if (shut(x1-1)) then; n = n + 1; end if
      a = x1 - 1
      do x = x1, x2
        if (shut(x)) then
          i = 0; if (x == x1) then; if (x1 == 0) then; i = 1; else if (shut(x1-1)) then; i = 1; end if; end if
          if (x > x1) then; if (shut(x-1)) i = 1; end if
          if (i == 0) n = n + 1
        end if
      end do
      if (x2 == w-1) then; if (.not. shut(x2)) n = n + 1
      else if (shut(x2+1)) then; if (.not. shut(x2)) n = n + 1; end if
      if (n == 0) then; areas = areas + 1; else if (n >= 2) then; areas = areas + 2 - n; end if
    end if
    a = x1
    do while (a <= x2)
      if (shut(a)) then; a = a + 1; cycle; end if
      b = a
      do while (b < x2); if (shut(b+1)) exit; b = b + 1; end do
      call stretch(g, fs, bs, fl, ce, a, b, b1)
      a = b + 1
    end do
    if (closes) shut(x1:x2) = .true.
  end subroutine wall
  pure integer function truescale(x, dist, gn)
    integer, intent(in) :: x, dist, gn
    integer :: num, den
    num = shiftl(fmul(proj, sintab(shiftr(ANG90 + aofx(x) + va - gn, 19))), dd - 1)
    den = fmul(dist, sintab(shiftr(ANG90 + aofx(x), 19)))
    if (den > shifta(num, 16)) then
      truescale = max(256, min(64*FU, fdiv(num, den)))
    else
      truescale = 64*FU
    end if
  end function truescale
  pure integer function lightstep(light, horiz, vert)
    integer, intent(in) :: light
    logical, intent(in) :: horiz, vert
    lightstep = shifta(light, 4) + extra
    if (horiz) then; lightstep = lightstep - 1; else if (vert) then; lightstep = lightstep + 1; end if
    lightstep = max(0, min(15, lightstep))
  end function lightstep
  pure integer function scalelight(q, s)                   ! the light table for a scale
    integer, intent(in) :: q, s
    scalelight = fixed
    if (fixed == 0) scalelight = max(0, min(31, 60 - 4*q - 160*min(47, int(shiftr(s, 12)))/vwidth))
    if (shiftr(s, 12) < 0 .and. fixed == 0) scalelight = max(0, min(31, 60 - 4*q - 160*47/vwidth))
  end function scalelight
  subroutine stretch(g, fs, bs, fl, ce, x1, x2, b1)
    integer, intent(in) :: g, fs, bs, x1, x2, b1
    integer, intent(inout) :: fl, ce
    integer :: gn, s, dist, r, s1, s2, e, x, side, line, o, scale, ch1, fh1, ch2, fh2, rch
    integer :: kt, kb, rt, rb, ktop2, kbot2, rt2, rb2, dt, db, dt2, db2
    integer :: mt, tt, bt, tmid, ttop, tbot, q, lt, yl, yh, y, col, iscale, i
    logical :: marks, markf, solid, sils
    integer :: off
    line = sg(g)%line; side = sg(g)%sd
    if (nst == MAXST) return
    ln(line)%flags = ior(ln(line)%flags, 256)
    if (dry) then; nst = nst + 1; return; end if
    gn = sg(g)%angle + ANG90
    s = gn - b1; if (s == ANG180) then; s = ANG90; else; s = min(abs(s), ANG90); end if
    r = walldist(sg(g)%x1, sg(g)%y1)
    dist = fmul(r, sintab(shiftr(ANG90 - s, 19)))
    s1 = truescale(x1, dist, gn); s2 = s1; e = 0
    if (x2 > x1) then; s2 = truescale(x2, dist, gn); e = (s2 - s1)/(x2 - x1); end if
    nst = nst + 1
    solid = bs < 0
    fh1 = sc(fs)%fh; ch1 = sc(fs)%ch; rch = ch1
    mt = 0; tt = 0; bt = 0; tmid = 0; ttop = 0; tbot = 0; fh2 = fh1; ch2 = ch1
    associate (a => st(nst), sid => sd(side))
      a%seg = g; a%x1 = x1; a%x2 = x2; a%s1 = s1; a%s2 = s2; a%e = e; a%masked = .false.
      a%hide = 0; a%hbot = MAXINT; a%htop = MININT; a%fixup = .false.; a%fixlow = .false.
      if (solid) then
        markf = .true.; marks = .true.; a%hide = 3; a%fixup = .true.; a%fixlow = .true.
        mt = sid%mid
        tmid = merge(fh1 + tex(mt)%h*FU, ch1, iand(ln(line)%flags, 16) /= 0) - ez + sid%yoff
      else
        fh2 = sc(bs)%fh; ch2 = sc(bs)%ch
        if (fh1 > fh2) then; a%hide = 1; a%hbot = fh1; else if (fh2 > ez) then; a%hide = 1; end if
        if (ch1 < ch2) then; a%hide = a%hide + 2; a%htop = ch1; else if (ch2 < ez) then; a%hide = a%hide + 2; end if
        if (ch2 <= fh1) then; a%hide = ior(a%hide, 1); a%hbot = MAXINT; a%fixlow = .true.; end if
        if (fh2 >= ch1) then; a%hide = ior(a%hide, 2); a%htop = MININT; a%fixup = .true.; end if
        if (sc(fs)%cpic == skyflat .and. sc(bs)%cpic == skyflat) ch1 = ch2
        markf = fh2 /= fh1 .or. sc(bs)%fpic /= sc(fs)%fpic .or. sc(bs)%light /= sc(fs)%light
        marks = ch2 /= ch1 .or. sc(bs)%cpic /= sc(fs)%cpic .or. sc(bs)%light /= sc(fs)%light
        if (sc(bs)%ch <= sc(fs)%fh .or. fh2 >= sc(fs)%ch) then; markf = .true.; marks = .true.; end if
        if (ch2 < ch1) then
          tt = sid%top
          ttop = merge(ch1, ch2 + tex(tt)%h*FU, iand(ln(line)%flags, 8) /= 0) - ez + sid%yoff
        end if
        if (fh2 > fh1) then
          bt = sid%bot
          tbot = merge(ch1, fh2, iand(ln(line)%flags, 16) /= 0) - ez + sid%yoff
        end if
        a%masked = sid%mid /= 0
      end if
      if (fh1 >= ez) markf = .false.
      if (rch <= ez .and. sc(fs)%cpic /= skyflat) marks = .false.
      o = fmul(r, sintab(shiftr(s, 19))); if (ult(gn - b1, ANG180)) o = -o
      o = o + sid%xoff + sg(g)%off; off = 0
      q = lightstep(sc(fs)%light, sg(g)%y1 == sg(g)%y2, sg(g)%x1 == sg(g)%x2 .and. sg(g)%y1 /= sg(g)%y2)
      kt = shifta(ch1 - ez, 4); kb = shifta(fh1 - ez, 4)
      rt = 4096*m - fmul(kt, s1); rb = 4096*m - fmul(kb, s1); dt = -fmul(e, kt); db = -fmul(e, kb)
      rt2 = 0; rb2 = 0; dt2 = 0; db2 = 0
      if (tt /= 0 .or. (.not. solid .and. ch2 < ch1)) then; ktop2 = shifta(ch2 - ez, 4); rt2 = 4096*m - fmul(ktop2, s1); dt2 = -fmul(e, ktop2); end if
      if (bt /= 0 .or. (.not. solid .and. fh2 > fh1)) then; kbot2 = shifta(fh2 - ez, 4); rb2 = 4096*m - fmul(kbot2, s1); db2 = -fmul(e, kbot2); end if
      if (marks .and. ce > 0) then; call checksurf(ce, x1, x2); sf(ce)%minx = min(sf(ce)%minx, x1); sf(ce)%maxx = max(sf(ce)%maxx, x2); else; marks = .false.; end if
      if (markf .and. fl > 0) then; call checksurf(fl, x1, x2); sf(fl)%minx = min(sf(fl)%minx, x1); sf(fl)%maxx = max(sf(fl)%maxx, x2); else; markf = .false.; end if
      scale = s1
      do x = x1, x2
        yl = shifta(rt + 4095, 12); yl = max(yl, ucl(x) + 1)
        if (marks) then
          y = min(yl, lcl(x)) - 1
          if (ucl(x) + 1 <= y) then; stop(x, ce) = ucl(x) + 1; sbot(x, ce) = y; end if
        end if
        yh = min(shifta(rb, 12), lcl(x) - 1)
        if (markf) then
          y = max(yh, ucl(x)) + 1
          if (y <= lcl(x) - 1) then; stop(x, fl) = y; sbot(x, fl) = lcl(x) - 1; end if
        end if
        col = 0; iscale = 0; lt = 0
        if (mt + tt + bt /= 0 .or. a%masked) then
          i = shiftr(ANG90 + va + aofx(x) - gn, 19)
          col = shifta(o - fmul(tangent(i), dist), 16)
          lt = scalelight(q, scale)
          iscale = int(M32/u64(scale))
        end if
        if (solid) then
          if (mt /= 0) call wallcol(x, yl, yh, mt, col, tmid, iscale, lt, side, 0)
          upc(x, nst) = h; loc(x, nst) = -1
        else
          if (tt /= 0) then
            y = min(shifta(rt2, 12), lcl(x) - 1)
            if (y >= yl) then; call wallcol(x, yl, y, tt, col, ttop, iscale, lt, side, 1); ucl(x) = y
            else; ucl(x) = yl - 1; end if
          else if (marks) then; ucl(x) = yl - 1; end if
          if (bt /= 0) then
            y = max(shifta(rb2 + 4095, 12), ucl(x) + 1)
            if (y <= yh) then; call wallcol(x, y, yh, bt, col, tbot, iscale, lt, side, 2); lcl(x) = y
            else; lcl(x) = yh + 1; end if
          else if (markf) then; lcl(x) = yh + 1; end if
          if (a%masked) then; mcol(x, nst) = s16(col); end if
          upc(x, nst) = merge(h, ucl(x), a%fixup); loc(x, nst) = merge(-1, lcl(x), a%fixlow)
        end if
        scale = scale + e; rt = rt + dt; rb = rb + db; rt2 = rt2 + dt2; rb2 = rb2 + db2
      end do
      if (a%masked) then
        if (iand(a%hide, 1) == 0) then; a%hide = ior(a%hide, 1); a%hbot = MAXINT; end if
        if (iand(a%hide, 2) == 0) then; a%hide = ior(a%hide, 2); a%htop = MININT; end if
      end if
    end associate
  end subroutine stretch
  pure integer function s16(v)
    integer, intent(in) :: v
    s16 = iand(v, 65535); if (s16 > 32767) s16 = s16 - 65536
  end function s16
  ! the splats that this column of a wall goes through. x: column along the side
  subroutine heredecals(side, part, u)
    integer, intent(in) :: side, part
    real, intent(in) :: u
    integer :: d
    nhd = 0
    d = dechead(side)
    do while (d /= 0)
      if (dec(d)%part == part .and. abs(dec(d)%u/65536.0 - u) < dec(d)%r) then
        if (nhd < size(hd)) then; nhd = nhd + 1; hd(nhd) = dec(d); hu(nhd) = u - dec(d)%u/65536.0; hz(nhd) = decalz(dec(d)); end if
      end if
      d = dec(d)%next
    end do
  end subroutine heredecals
  subroutine wallcol(x, y1, y2, t, col0, tm, v, lt, side, part)
    integer, intent(in) :: x, y1, y2, t, col0, tm, v, lt, side, part
    integer :: y, o, cofs, l, n, f, sx, sy, cc, i, col, t2
    integer(int8), pointer :: b(:)
    integer(int16), pointer :: pt(:, :)
    real :: z
    if (y2 < y1) return
    if (y1 < 0 .or. y2 >= 200) call fatal('R_DrawColumn: '//itoa(y1)//' to '//itoa(y2)//' at '//itoa(x))
    t2 = textrans(t); call gentex(t2)
    col = iand(col0, tex(t2)%mask)
    l = tex(t2)%clump(col); cofs = tex(t2)%cofs(col)
    if (l >= 0) then; b => pic(l)%b; else; b => tex(t2)%comp; end if
    n = ubound(b, 1)
    nhd = 0
    if (part >= 0) then
      if (dechead(side) /= 0) call heredecals(side, part, real(col0) - sd(side)%xoff/65536.0 + 0.5)
    end if
    sx = vleft + x*dd
    f = tm + (y1 - m)*v
    if (nhd > 0) pt => texpt(t2)
    do y = y1, y2
      o = cofs + iand(shiftr(f, 16), 127); cc = 0
      if (o <= n) cc = u8(b(lbound(b, 1) + o))
      if (nhd > 0) then
        z = ez/65536.0 - (y - m + 0.5)*(v/65536.0)
        do i = nhd, 1, -1
          if (incover(hd(i), hu(i), z - hz(i))) then; cc = decalcol(cc, hd(i), hu(i), z - hz(i), pt); exit; end if
        end do
      end if
      sy = vtop + y
      scr(sx, sy) = int(cmap(cc, lt), int16); if (dd == 2) scr(sx+1, sy) = scr(sx, sy)
      f = f + v
    end do
  end subroutine wallcol
  ! ------------------------------------------------------------------ floors, ceilings, sky
  subroutine surface(n)
    integer, intent(in) :: n
    integer :: x, y, t1, b1, t2, b2, spanstart(0:199), yy, v, shown, q
    integer(int8), pointer, contiguous :: f(:)
    integer(int16), pointer :: pt(:, :)
    logical :: painted
    associate (a => sf(n))
      if (a%minx > a%maxx) return
      if (a%flat == skyflat) then
        v = fdiv_sky()
        do x = a%minx, a%maxx
          if (stop(x, n) == NOTOP) cycle
          call wallcol(x, stop(x, n), sbot(x, n), skytex, shiftr(va + aofx(x), 22), 100*FU, v, 0, 0, -1)
        end do
        return
      end if
      shown = ftrans(a%flat); f => flatpx(shown)
      painted = a%hgt < ez .and. (nyours > 0 .or. ntheirs > 0); if (painted) pt => flatpt(shown)
      q = lightstep(a%light, .false., .false.)
      t1 = NOTOP; b1 = -1
      do x = a%minx, a%maxx + 1
        t2 = NOTOP; b2 = -1
        if (x <= a%maxx) then; t2 = stop(x, n); b2 = sbot(x, n); end if
        ! runs that end before column x, then those that begin there
        do yy = t1, min(b1, t2 - 1); call span(yy, spanstart(yy), x - 1); end do
        do yy = max(t1, b2 + 1, min(b1, t2 - 1) + 1), b1; call span(yy, spanstart(yy), x - 1); end do
        do yy = t2, min(b2, t1 - 1); spanstart(yy) = x; end do
        do yy = max(t2, b1 + 1, min(b2, t1 - 1) + 1), b2; spanstart(yy) = x; end do
        t1 = t2; b1 = b2
      end do
    end associate
  contains
    integer function fdiv_sky()
      fdiv_sky = shifta(65536*320/w, dd - 1)
    end function fdiv_sky
    subroutine span(yy, xa, xb)
      integer, intent(in) :: yy, xa, xb
      integer :: hh, t, l, an, px, py, dx, dy, np, st1, x, o, lt, sx, sy, side, cc
      integer :: ix, iy
      integer(int64) :: gx, gy, ddx, ddy
      hh = abs(sf(n)%hgt - ez)
      t = fmul(hh, fdiv(vwidth/2*65536, abs(shiftl(yy - m, 16) + 32768)))
      l = fmul(t, fdiv(65536, abs(sintab(shiftr(aofx(xa), 19) + 2048))))
      an = shiftr(va + aofx(xa), 19)
      px = ex + fmul(sintab(an + 2048), l); py = -ey - fmul(sintab(an), l)
      dx = fmul(t, fdiv(sintab(shiftr(va - ANG90, 19) + 2048), c*65536)); dy = fmul(t, -fdiv(sintab(shiftr(va - ANG90, 19)), c*65536))
      np = ior(iand(shiftl(px, 10), int(z'FFFF0000')), iand(shifta(px*0 + py, 6), 65535))
      st1 = ior(iand(shiftl(dx, 10), int(z'FFFF0000')), iand(shifta(dy, 6), 65535))
      if (fixed /= 0) then; lt = fixed; else; lt = max(0, min(31, 60 - 4*q - 80/(min(127, shiftr(t, 20)) + 1))); end if
      sx = vleft + xa*dd; sy = vtop + yy
      gx = px; gy = -int(py, int64); ddx = dx; ddy = -int(dy, int64)
      do x = xa, xb
        o = iand(shiftr(np, 4), 4032) + shiftr(np, 26); cc = u8(f(o))
        if (painted) then
          ix = int(shifta(gx, 16)); iy = int(shifta(gy, 16)); side = sideat(ix, iy)
          if (side /= 0) cc = paintcol(cc, side, ix, iy, pt)
          gx = gx + ddx; gy = gy + ddy
        end if
        scr(sx, sy) = int(cmap(cc, lt), int16); if (dd == 2) scr(sx+1, sy) = scr(sx, sy)
        sx = sx + dd; np = np + st1
      end do
    end subroutine span
  end subroutine surface
  ! ------------------------------------------------------------------ objects
  subroutine project(i, s)
    integer, intent(in) :: i, s
    integer :: ox, oy, depth, q, a, x1, x2, li, n
    type(look_t) :: k
    ox = mo(i)%x - ex; oy = mo(i)%y - ey
    depth = fmul(ox, fcos(va)) + fmul(oy, fsin(va))
    if (depth < 4*FU) return
    a = fdiv(proj, depth); q = fmul(ox, fsin(va)) - fmul(oy, fcos(va))
    if (abs(q) > shiftl(depth, 2)) return
    if (hidden(i)) return
    li = lightstep(sc(s)%light, .false., .false.)
    if (diving(i)) then
      k%p => bulgepic(0); k%side = 1; block; integer :: j; do j = 0, 255; k%t(j) = int(j, int16); end do; end block
    else
      call objlook(i, pt2ang(ex, ey, mo(i)%x, mo(i)%y), k)
    end if
    call size(k, mo(i)%z, x1, x2)
    if (x1 > w .or. x2 < 0) return
    if (ncount == MAXVS) return
    ncount = ncount + 1
    call add(k, mo(i)%z, x1, x2, .false.)
    if (iand(mo(i)%flags, MF_surrendered) /= 0) then       ! the white flag
      n = k%p%to - 8
      k%p => flagpic(iand(shiftr(leveltime + iand(i, 7)*5, 3), 7)); k%flip = .false.; k%share = 0; k%bright = .false.
      block; integer :: j; do j = 0, 255; k%t(j) = int(j, int16); end do; end block
      call size(k, 0, x1, x2)
      if (x1 <= w .and. x2 >= 0) call add(k, mo(i)%z + n*FU, x1, x2, .true.)
    end if
  contains
    subroutine size(k, z, x1, x2)
      type(look_t), intent(in) :: k
      integer, intent(in) :: z
      integer, intent(out) :: x1, x2
      x1 = shifta(proj + fmul(q - k%p%lo*FU, a), 16); x2 = shifta(proj + fmul(q - k%p%lo*FU + k%p%w*FU, a), 16) - 1
      if (z == MAXINT) x1 = 0
    end subroutine size
    subroutine add(k, z, x1, x2, prev)
      type(look_t), intent(in) :: k
      integer, intent(in) :: z, x1, x2
      logical, intent(in) :: prev
      nvs = nvs + 1
      associate (v => vs(nvs))
        v%k = k; v%a = a; v%scale = shiftl(a, dd - 1); v%px = mo(i)%x; v%py = mo(i)%y; v%pz = z; v%pzt = z + k%p%to*FU
        v%t = v%pzt - ez; v%i = fdiv(65536, a); v%startf = 0; v%withprev = prev
        if (k%flip) then; v%startf = k%p%w*FU - 1; v%i = -v%i; end if
        v%x1 = max(x1, 0); v%x2 = min(x2, w-1)
        if (v%x1 > x1) v%startf = v%startf + (v%x1 - x1)*v%i
        if (k%bright .and. fixed == 0) then; v%li = 0; else; v%li = scalelight(li, v%scale); end if
      end associate
    end subroutine add
  end subroutine project
  subroutine objects()
    integer :: i, j, ord(2*MAXVS), k, n
    n = 0                                                  ! smallest scale first, stable; a flag follows its monster
    do i = 1, nvs
      if (vs(i)%withprev) cycle
      j = n
      do while (j > 0)
        if (vs(ord(j))%scale <= vs(i)%scale) exit
        ord(j+1) = ord(j); j = j - 1
      end do
      ord(j+1) = i; n = n + 1
    end do
    do k = 1, n
      call drawobj(vs(ord(k)))
      if (ord(k) < nvs) then; if (vs(ord(k)+1)%withprev) call drawobj(vs(ord(k)+1)); end if
    end do
  end subroutine objects
  subroutine drawobj(v)
    type(vis_t), intent(in) :: v
    integer :: lo(0:319), up(0:319), i, x, a, b, big, small, hide
    if (v%x1 > v%x2) return
    lo(v%x1:v%x2) = -2; up(v%x1:v%x2) = -2
    do i = nst, 1, -1
      associate (s => st(i))
        if (s%x1 > v%x2 .or. s%x2 < v%x1 .or. (s%hide == 0 .and. .not. s%masked)) cycle
        a = max(s%x1, v%x1); b = min(s%x2, v%x2)
        big = max(s%s1, s%s2); small = min(s%s1, s%s2)
        if (big < v%scale .or. (small < v%scale .and. onseg(v%px, v%py, s%seg) == 0)) then
          if (s%masked) call holes(i, a, b)
          cycle
        end if
        hide = s%hide
        if (v%pz >= s%hbot) hide = iand(hide, not(1))
        if (v%pzt <= s%htop) hide = iand(hide, not(2))
        do x = a, b
          if (iand(hide, 1) /= 0 .and. lo(x) == -2) lo(x) = loc(x, i)
          if (iand(hide, 2) /= 0 .and. up(x) == -2) up(x) = upc(x, i)
        end do
      end associate
    end do
    where (lo(v%x1:v%x2) == -2) lo(v%x1:v%x2) = h
    where (up(v%x1:v%x2) == -2) up(v%x1:v%x2) = -1
    call drawpic(v, lo, up)
  end subroutine drawobj
  pure integer function onseg(x, y, g)
    integer, intent(in) :: x, y, g
    onseg = nodeside(x, y, sg(g)%x1, sg(g)%y1, sg(g)%x2 - sg(g)%x1, sg(g)%y2 - sg(g)%y1)
  end function onseg
  subroutine drawpic(v, lo, up)
    type(vis_t), intent(in) :: v
    integer, intent(in) :: lo(0:319), up(0:319)
    integer :: x, f, col, o, r, n, e, y, y1, y2, fr, row, vv, sx, sy, cc, k, pos
    vv = shifta(abs(v%i), dd - 1); f = v%startf
    associate (p => v%k%p)
      do x = v%x1, v%x2
        col = shifta(f, 16); f = f + v%i
        if (col < 0 .or. col >= p%w) call fatal('R_DrawSpriteRange: bad texturecolumn')
        o = i32(p%b, 9 + 4*col)
        do
          if (o < 0 .or. o + 3 > ubound(p%b, 1)) exit
          r = u8(p%b(o)); if (r == 255) exit
          n = u8(p%b(o+1))
          e = 65536*m - fmul(v%t, v%scale) + v%scale*r
          y1 = max(shifta(e + 65535, 16), up(x) + 1); y2 = min(shifta(e + v%scale*n - 1, 16), lo(x) - 1)
          sx = vleft + x*dd
          if (v%k%shadow) then
            if (y1 == 0) y1 = 1
            if (y2 == h - 1) y2 = h - 2
            do y = y1, y2
              sy = vtop + y
              do k = 0, dd - 1; scr(sx+k, sy) = int(cmap(max(0, int(scr(sx+k, sy + fuzz(fuzzpos)))), 6), int16); end do
              fuzzpos = fuzzpos + 1; if (fuzzpos == 50) fuzzpos = 0
            end do
          else if (y1 <= y2) then
            if (y1 < 0 .or. y2 >= 200) call fatal('R_DrawColumn: '//itoa(y1)//' to '//itoa(y2)//' at '//itoa(x))
            fr = v%t - r*FU + (y1 - m)*vv
            do y = y1, y2
              row = shifta(fr, 16); if (v%k%color == 0) row = iand(row, 127)
              pos = o + 3 + row; cc = 0; if (pos >= 0 .and. pos <= ubound(p%b, 1)) cc = u8(p%b(pos))
              if (v%k%share > 0) then
                k = max(0, min(p%h-1, r + row))
                if (p%rk(k, col) < v%k%share) then; cc = p%pt(cc, 1); else; cc = v%k%t(cc); end if
              else
                cc = v%k%t(cc)
              end if
              sy = vtop + y; scr(sx, sy) = int(cmap(cc, v%li), int16); if (dd == 2) scr(sx+1, sy) = scr(sx, sy)
              fr = fr + vv
            end do
          end if
          o = o + n + 4
        end do
      end do
    end associate
  end subroutine drawpic
  ! ------------------------------------------------------------------ walls with holes
  subroutine holes(i, a, b)
    integer, intent(in) :: i, a, b
    integer :: x, g, t, scale, tm, lt, q, col, o, n, r, e, y1, y2, y, fr, v, l, cc, sx, sy, pos, lim, fs, bs
    integer(int8), pointer :: by(:)
    associate (s => st(i))
      g = s%seg; fs = sg(g)%fsec; bs = sg(g)%bsec
      t = textrans(sd(sg(g)%sd)%mid); call gentex(t)
      if (iand(ln(sg(g)%line)%flags, 16) /= 0) then
        tm = max(sc(fs)%fh, sc(bs)%fh) + tex(t)%h*FU - ez
      else
        tm = min(sc(fs)%ch, sc(bs)%ch) - ez
      end if
      tm = tm + sd(sg(g)%sd)%yoff
      q = lightstep(sc(fs)%light, sg(g)%y1 == sg(g)%y2, sg(g)%x1 == sg(g)%x2 .and. sg(g)%y1 /= sg(g)%y2)
      do x = a, b
        if (mcol(x, i) == 32767) cycle
        scale = s%s1 + (x - s%x1)*s%e; lt = scalelight(q, scale); v = int(M32/u64(scale))
        col = iand(mcol(x, i), tex(t)%mask); mcol(x, i) = 32767
        l = tex(t)%clump(col); o = tex(t)%cofs(col) - 3
        if (l >= 0) then; by => pic(l)%b; else; by => tex(t)%comp; end if
        lim = ubound(by, 1) - lbound(by, 1)
        if (l < 0 .and. tex(t)%cofs(col) == 0) cycle
        if (l < 0) lim = tex(t)%csize - 1
        sx = vleft + x*dd
        do
          if (o < 0 .or. o + 1 > lim) exit
          r = u8(by(lbound(by, 1) + o)); if (r == 255) exit
          n = u8(by(lbound(by, 1) + o + 1))
          e = 65536*m - fmul(tm, scale) + scale*r
          y1 = max(shifta(e + 65535, 16), upc(x, i) + 1); y2 = min(shifta(e + scale*n - 1, 16), loc(x, i) - 1)
          if (y1 <= y2) then
            if (y1 < 0 .or. y2 >= 200) call fatal('R_DrawColumn: '//itoa(y1)//' to '//itoa(y2)//' at '//itoa(x))
            fr = tm - r*FU + (y1 - m)*v
            do y = y1, y2
              pos = o + 3 + iand(shiftr(fr, 16), 127); cc = 0; if (pos <= lim) cc = u8(by(lbound(by, 1) + pos))
              sy = vtop + y; scr(sx, sy) = int(cmap(cc, lt), int16); if (dd == 2) scr(sx+1, sy) = scr(sx, sy)
              fr = fr + v
            end do
          end if
          o = o + n + 4
        end do
      end do
    end associate
  end subroutine holes
  ! ------------------------------------------------------------------ the weapon
  subroutine weapon(p)
    integer, intent(in) :: p
    integer :: i, j, s, f, x1, x2, a, q, lo(0:319), up(0:319), tx
    type(vis_t) :: v
    lo = h; up = -1; a = 65536*w/320
    q = lightstep(sc(mo(pl(p)%mo)%sec)%light, .false., .false.)
    do i = 0, 1
      s = pl(p)%ps(i)%state; if (s == 0) cycle
      f = iand(st_frame(s), 32767)
      if (st_sprite(s) >= NUMSPR) call fatal('R_DrawPSprite: invalid sprite number')
      if (f >= spr(st_sprite(s))%n) call fatal('R_DrawPSprite: invalid sprite frame')
      v%k%p => getpic(spr(st_sprite(s))%f(f)%lmp(0)); v%k%flip = spr(st_sprite(s))%f(f)%flip(0); v%k%share = 0; v%k%color = 0
      do j = 0, 255; v%k%t(j) = int(j, int16); end do
      tx = pl(p)%ps(i)%sx - 160*FU - v%k%p%lo*FU
      x1 = shifta(proj + fmul(tx, a), 16); if (x1 > w) cycle
      x2 = shifta(proj + fmul(tx + v%k%p%w*FU, a), 16) - 1; if (x2 < 0) cycle
      v%i = 65536*320/w; v%startf = 0; v%a = a; v%scale = shiftl(a, dd - 1)
      if (v%k%flip) then; v%startf = v%k%p%w*FU - 1; v%i = -v%i; end if
      v%x1 = max(x1, 0); v%x2 = min(x2, w-1); v%startf = v%startf + (v%x1 - x1)*v%i
      v%t = 100*FU + FU/2 - (pl(p)%ps(i)%sy - v%k%p%to*FU)
      v%k%shadow = pl(p)%power(2) > 128 .or. iand(pl(p)%power(2), 8) /= 0
      if (fixed /= 0) then; v%li = fixed
      else if (iand(st_frame(s), 32768) /= 0) then; v%li = 0
      else; v%li = scalelight(q, 47*4096); end if
      call drawpic(v, lo, up)
    end do
  end subroutine weapon
end module m_view0
