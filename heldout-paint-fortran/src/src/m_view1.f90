! Third person (VARIANT-views §3): walls from near to far, exact distances for every pixel.
module m_view1
  use m_scene
  use m_sim, only: aimpoint
  implicit none
  private
  public :: view1_draw
  real(real64), parameter :: FOC = 320, MIDR = 168, NEARZ = 0.2
  real(real64) :: ca, sa, cx, cy, cz
  integer :: ctop(0:LW-1), cbot(0:LW-1)                    ! rows that are still free
  integer :: extra, fixedl, ex, ey, frame = 0, nopen
  integer, allocatable :: secseen(:)
  type hole_t
    integer :: x, y1, y2, t, col, side
    real(real64) :: d, top
    integer :: lt
  end type hole_t
  type(hole_t), allocatable :: ho(:)
  integer :: nho = 0
contains
  subroutine view1_draw(p)
    integer, intent(in) :: p
    real(real64) :: an
    integer :: mx, my, mz, i, j
    real(real64) :: d, s, f
    logical :: ok
    an = u64(camang)/4294967296.0_real64*8*atan(1.0_real64); ca = cos(an); sa = sin(an); cx = camx; cy = camy; cz = camz
    ex = int(cx*65536); ey = int(cy*65536); extra = pl(p)%extralight; fixedl = pl(p)%fixedcm
    lev = 0; zb = FAR; mk = FAR; ctop = 0; cbot = LH - 1; nopen = LW; nho = 0; frame = frame + 1
    if (.not. allocated(ho)) allocate (ho(400000))
    if (allocated(secseen)) then; if (size(secseen) /= nsc + 2) deallocate (secseen); end if
    if (.not. allocated(secseen)) then; allocate (secseen(0:nsc+1)); secseen = 0; end if
    if (nnd == 0) then; call subsector(0); else; call node(nnd - 1); end if
    do i = 1, nho; call hole(ho(i)); end do
    call objects(p)
    if (pl(p)%life == 0) then
      ok = aimpoint(pl(p)%mo, mx, my, mz)
      if (ok) then
        d = (mx/65536.0_real64 - cx)*ca + (my/65536.0_real64 - cy)*sa; s = (mx/65536.0_real64 - cx)*sa - (my/65536.0_real64 - cy)*ca
        if (d > 1) then
          f = FOC/d; i = nint(320 + s*f) - 2; j = nint(MIDR - (mz/65536.0_real64 - cz)*f) - 2
          if (i >= 0 .and. i <= LW-4 .and. j >= 0 .and. j <= LH-4) lev(i:i+3, j:j+3) = 4
        end if
      end if
    end if
  end subroutine view1_draw
  recursive subroutine node(n)
    integer, intent(in) :: n
    integer :: s
    if (nopen == 0) return
    if (iand(n, 32768) /= 0) then; call subsector(iand(n, 32767)); return; end if
    s = 0; if (nd(n)%dx*real(ey - nd(n)%y, real64) - nd(n)%dy*real(ex - nd(n)%x, real64) > 0) s = 1
    call node(nd(n)%ch(s))
    if (boxvis(nd(n)%bb(:, 1 - s))) call node(nd(n)%ch(1 - s))
  end subroutine node
  logical function boxvis(b)
    integer, intent(in) :: b(0:3)
    real(real64) :: x(4), y(4), d(4), s(4), a1, a2
    integer :: x1, x2
    boxvis = .true.
    if (ex >= b(2) .and. ex <= b(3) .and. ey >= b(1) .and. ey <= b(0)) return
    x = [b(2), b(3), b(2), b(3)]/65536.0_real64 - cx; y = [b(0), b(0), b(1), b(1)]/65536.0_real64 - cy
    d = x*ca + y*sa; s = x*sa - y*ca
    boxvis = .false.
    if (all(d < NEARZ)) return
    if (all(s > d) .or. all(-s > d)) return
    if (any(d < NEARZ)) then; boxvis = .true.; return; end if
    a1 = minval(s/d); a2 = maxval(s/d)
    x1 = max(0, floor(320 + a1*FOC)); x2 = min(LW-1, ceiling(320 + a2*FOC)); if (x1 > x2) return
    boxvis = any(ctop(x1:x2) <= cbot(x1:x2))
  end function boxvis
  subroutine subsector(n)
    integer, intent(in) :: n
    integer :: g
    secseen(ss(n)%sec) = frame
    do g = ss(n)%first, ss(n)%first + ss(n)%n - 1; call wall(g, ss(n)%sec); end do
  end subroutine subsector
  pure integer function tabwall(q, d)                      ! as at 320 columns
    integer, intent(in) :: q
    real(real64), intent(in) :: d
    tabwall = fixedl; if (fixedl == 0) tabwall = max(0, min(31, 60 - 4*q - min(47, int(16*160/max(d, 1.0_real64)))/2))
  end function tabwall
  pure integer function lstep(l, dq)
    integer, intent(in) :: l, dq
    lstep = max(0, min(15, shifta(l, 4) + extra + dq))
  end function lstep
  subroutine wall(g, fs)
    integer, intent(in) :: g, fs
    integer :: bs, x1, x2, x, l, sd1, q, y1, y2, yt, yb, lt, mt, tt, bt, qf, u1, dq, t2
    real(real64) :: ax, ay, bx, by, d1, s1, d2, s2, u0, uu1, t, p1, p2, iz, uz, d, f, fh, ch, fh2, ch2, len, top1, top2, top3, u, tm, zz
    logical :: solid, closed, skyb, sky, endc, endf, masked, hasu
    l = sg(g)%line; sd1 = sg(g)%sd; bs = sg(g)%bsec
    ax = sg(g)%x1/65536.0_real64 - cx; ay = sg(g)%y1/65536.0_real64 - cy; bx = sg(g)%x2/65536.0_real64 - cx; by = sg(g)%y2/65536.0_real64 - cy
    if (ax*by - ay*bx >= 0) return                         ! seen from behind: the front is on the right of the direction
    d1 = ax*ca + ay*sa; s1 = ax*sa - ay*ca; d2 = bx*ca + by*sa; s2 = bx*sa - by*ca
    len = hypot(bx - ax, by - ay); u0 = 0; uu1 = len
    if (d1 < NEARZ .and. d2 < NEARZ) return
    if (d1 < NEARZ) then; t = (NEARZ - d1)/(d2 - d1); s1 = s1 + t*(s2 - s1); d1 = NEARZ; u0 = t*len; end if
    if (d2 < NEARZ) then; t = (NEARZ - d2)/(d1 - d2); s2 = s2 + t*(s1 - s2); d2 = NEARZ; uu1 = len - t*(len - u0); end if
    p1 = 320 + s1/d1*FOC; p2 = 320 + s2/d2*FOC
    if (p2 <= 0 .or. p1 >= LW) return
    x1 = max(0, ceiling(p1 - 0.5)); x2 = min(LW-1, ceiling(p2 - 0.5) - 1); if (x1 > x2) return
    if (all(ctop(x1:x2) > cbot(x1:x2))) return
    solid = bs < 0; closed = solid; masked = .false.
    fh = sc(fs)%fh/65536.0_real64 - cz; ch = sc(fs)%ch/65536.0_real64 - cz; fh2 = fh; ch2 = ch; sky = sc(fs)%cpic == skyflat; skyb = .false.
    mt = 0; tt = 0; bt = 0; top1 = 0; top2 = 0; top3 = 0
    if (solid) then
      mt = sd(sd1)%mid; endc = .true.; endf = .true.
      if (mt /= 0) then; top1 = ch; if (iand(ln(l)%flags, 16) /= 0) top1 = fh + tex(mt)%h; end if
    else
      closed = sc(bs)%ch <= sc(fs)%fh .or. sc(bs)%fh >= sc(fs)%ch
      fh2 = sc(bs)%fh/65536.0_real64 - cz; ch2 = sc(bs)%ch/65536.0_real64 - cz
      skyb = sky .and. sc(bs)%cpic == skyflat
      masked = sd(sd1)%mid /= 0
      if (.not. closed .and. .not. masked .and. fh == fh2 .and. ch == ch2 .and. sc(bs)%fpic == sc(fs)%fpic .and. sc(bs)%cpic == sc(fs)%cpic .and. sc(bs)%light == sc(fs)%light) return
      if (skyb) ch = ch2
      endc = .not. skyb .and. (ch /= ch2 .or. sc(bs)%cpic /= sc(fs)%cpic .or. sc(bs)%light /= sc(fs)%light) .or. closed
      endf = closed .or. fh /= fh2 .or. sc(bs)%fpic /= sc(fs)%fpic .or. sc(bs)%light /= sc(fs)%light
      if (ch2 < ch) then; tt = sd(sd1)%top; if (tt /= 0) then; top2 = ch2 + tex(tt)%h; if (iand(ln(l)%flags, 8) /= 0) top2 = ch; end if; end if
      if (fh2 > fh) then; bt = sd(sd1)%bot; if (bt /= 0) then; top3 = fh2; if (iand(ln(l)%flags, 16) /= 0) top3 = ch; end if; end if
    end if
    zz = sd(sd1)%yoff/65536.0_real64; top1 = top1 + zz; top2 = top2 + zz; top3 = top3 + zz
    dq = 0; if (sg(g)%y1 == sg(g)%y2) then; dq = -1; else if (sg(g)%x1 == sg(g)%x2) then; dq = 1; end if
    q = lstep(sc(fs)%light, dq); qf = lstep(sc(fs)%light, 0)
    hasu = mt + tt + bt /= 0 .or. masked
    do x = x1, x2
      if (ctop(x) > cbot(x)) cycle
      t = (x + 0.5 - p1)/(p2 - p1)
      iz = (1 - t)/d1 + t/d2; d = 1/iz; f = FOC*iz
      y1 = max(ctop(x), ceiling(min(1e6_real64, MIDR - ch*f) - 0.5))      ! first row of the wall
      y2 = min(cbot(x), ceiling(max(-1e6_real64, MIDR - fh*f) - 0.5) - 1) ! last one
      if (endc .and. y1 > ctop(x)) then
        if (sky) then; call skycol(x, ctop(x), min(y1 - 1, cbot(x)), d)
        else if (ch > 0) then; call flatcol(x, ctop(x), min(y1 - 1, cbot(x)), ch, sc(fs)%cpic, qf, .false.); end if
      end if
      if (endf .and. y2 < cbot(x) .and. fh < 0) call flatcol(x, max(y2 + 1, ctop(x)), cbot(x), fh, sc(fs)%fpic, qf, .true.)
      u = 0; lt = 0; u1 = 0
      if (hasu) then
        uz = (1 - t)*u0/d1 + t*uu1/d2; u = uz*d + (sg(g)%off + sd(sd1)%xoff)/65536.0_real64; lt = tabwall(q, d)
      end if
      if (solid) then
        if (mt /= 0) call wallcol(x, y1, y2, mt, u, top1, d, lt, sd1, 0)
        ctop(x) = LH; nopen = nopen - 1; cycle
      end if
      if (ch2 < ch) then
        yt = min(y2, ceiling(min(1e6_real64, MIDR - ch2*f) - 0.5) - 1)
        if (tt /= 0) then; call wallcol(x, y1, yt, tt, u, top2, d, lt, sd1, 1); ctop(x) = max(y1, yt + 1)
        else if (endc) then; ctop(x) = y1; end if
      else if (endc) then
        ctop(x) = y1
      end if
      yb = y2
      if (fh2 > fh) then
        yb = max(ctop(x), ceiling(max(-1e6_real64, MIDR - fh2*f) - 0.5))
        if (bt /= 0) then; call wallcol(x, yb, y2, bt, u, top3, d, lt, sd1, 2); cbot(x) = min(y2, yb - 1)
        else if (endf) then; cbot(x) = y2; end if
      else if (endf) then
        cbot(x) = y2
      end if
      if (masked .and. nho < size(ho)) then
        yt = max(ctop(x), y1); yb = min(cbot(x), y2)
        if (yt <= yb) then
          t2 = textrans(sd(sd1)%mid); call gentex(t2)
          if (iand(ln(l)%flags, 16) /= 0) then; tm = max(fh, fh2) + tex(t2)%h
          else; tm = min(sc(fs)%ch, sc(bs)%ch)/65536.0_real64 - cz; end if
          nho = nho + 1; ho(nho) = hole_t(x, yt, yb, t2, floor(u), sd1, d, tm + zz, lt)
        end if
      end if
      if (closed) ctop(x) = LH
      if (ctop(x) > cbot(x)) nopen = nopen - 1
    end do
  end subroutine wall
  subroutine skycol(x, y1, y2, d)
    integer, intent(in) :: x, y1, y2
    real(real64), intent(in) :: d
    integer :: y, t, c, col, h
    t = textrans(skytex); call gentex(t); h = tex(t)%h
    col = floor((u64(camang)/4294967296.0_real64 - atan((x + 0.5 - 320)/FOC)/(8*atan(1.0_real64)))*1024); col = iand(col, tex(t)%mask)
    do y = y1, y2
      c = tex(t)%px(modulo(100 + shifta(y - 168, 1), h), col); lev(x, y) = int(cmap(max(c, 0), 0), int16); zb(x, y) = real(d); mk(x, y) = FAR
    end do
  end subroutine skycol
  subroutine flatcol(x, y1, y2, h, pic0, q, isfloor)
    integer, intent(in) :: x, y1, y2, pic0, q
    real(real64), intent(in) :: h
    logical, intent(in) :: isfloor
    integer(int8), pointer, contiguous :: f(:)
    integer(int16), pointer :: pt(:, :)
    integer :: y, ix, iy, c, s, lt, shown
    real(real64) :: d, dx, dy, num
    logical :: pa
    if (y1 > y2) return
    shown = ftrans(pic0); f => flatpx(shown)
    pa = isfloor .and. nyours + ntheirs > 0; if (pa) pt => flatpt(shown)
    dx = ca + (x + 0.5 - 320)/FOC*sa; dy = sa - (x + 0.5 - 320)/FOC*ca; num = -h*FOC
    if (pic0 == skyflat) then; call skycol(x, y1, y2, 1e9_real64); return; end if
    do y = y1, y2
      d = num/(y + 0.5 - MIDR); if (d < 0) d = 1e5
      ix = floor(cx + d*dx); iy = floor(cy + d*dy)
      c = u8(f(iand(-iy - 1, 63)*64 + iand(ix, 63)))
      if (pa) then; s = sideat(ix, iy); if (s /= 0) c = paintcol(c, s, ix, iy, pt); end if
      lt = fixedl; if (lt == 0) lt = max(0, min(31, 60 - 4*q - 80/(min(127, int(min(d, 1e6_real64)/16)) + 1)))
      lev(x, y) = int(cmap(c, lt), int16); zb(x, y) = real(d); if (isfloor) mk(x, y) = real(h)
    end do
  end subroutine flatcol
  subroutine wallcol(x, y1, y2, t0, u, top, d, lt, side, part)
    integer, intent(in) :: x, y1, y2, t0, lt, side, part
    real(real64), intent(in) :: u, top, d
    integer :: y, t, c, col, h, v, i, e, n, hd(40)
    real :: hu(40), hz(40), z
    real(real64) :: step, r
    integer(int16), pointer :: pt(:, :)
    if (y1 > y2) return
    t = textrans(t0); call gentex(t); col = iand(floor(u), tex(t)%mask); h = tex(t)%h
    n = 0; e = dechead(side)
    do while (e /= 0)
      if (dec(e)%part == part .and. n < 40) then
        z = real(u - sd(side)%xoff/65536.0_real64) - dec(e)%u/65536.0
        if (abs(z) < dec(e)%r) then; n = n + 1; hd(n) = e; hu(n) = z; hz(n) = real(decalz(dec(e)) - cz); end if
      end if
      e = dec(e)%next
    end do
    if (n > 0) pt => texpt(t)
    step = d/FOC; r = top + (y1 + 0.5 - MIDR)*step
    do y = y1, y2
      v = modulo(floor(r), h); c = max(0, int(tex(t)%px(v, col)))
      do i = n, 1, -1
        z = real(top - r) - hz(i)
        if (incover(dec(hd(i)), hu(i), z)) then; c = decalcol(c, dec(hd(i)), hu(i), z, pt); exit; end if
      end do
      lev(x, y) = int(cmap(c, lt), int16); zb(x, y) = real(d); r = r + step
    end do
  end subroutine wallcol
  subroutine hole(a)
    type(hole_t), intent(in) :: a
    integer :: y, v, c, col
    real(real64) :: step
    col = iand(a%col, tex(a%t)%mask); step = a%d/FOC
    do y = a%y1, a%y2
      v = floor(a%top + (y + 0.5 - MIDR)*step); if (v < 0 .or. v >= tex(a%t)%h) cycle
      if (zb(a%x, y) < a%d) cycle
      c = tex(a%t)%px(v, col); if (c < 0) cycle
      lev(a%x, y) = int(cmap(c, a%lt), int16); zb(a%x, y) = real(a%d); mk(a%x, y) = FAR
    end do
  end subroutine hole
  subroutine objects(p)
    integer, intent(in) :: p
    integer :: i, k
    call list_objects(.false., 0)
    do i = 1, nob
      ob(i)%d = (ob(i)%x - cx)*ca + (ob(i)%y - cy)*sa; if (secseen(ob(i)%sec) /= frame) ob(i)%d = -1
    end do
    call sort_objects()
    do k = 1, nob
      if (ob(obord(k))%d < 4) exit
      call sprite(ob(obord(k)), 0)
    end do
    do k = 1, nob
      if (ob(k)%own .and. ob(k)%d >= 4) call sprite(ob(k), 1)
    end do
    k = p
  end subroutine objects
  subroutine sprite(o, pass)                               ! pass 1: the hidden part of the player, like a chess board
    type(dobj_t), intent(in) :: o
    integer, intent(in) :: pass
    real(real64) :: s, f, xl, yt, st, away
    integer :: x1, x2, y1, y2, x, y, c, r, u, lt
    logical :: half, hid
    f = FOC/o%d; s = (o%x - cx)*sa - (o%y - cy)*ca
    if (abs(s) > 2*o%d + 200) return
    half = .false.
    if (o%own) then
      away = hypot(o%x - cx, o%y - cy); if (away < 24) return
      half = away < 48; if (half .and. pass == 1) return
    end if
    xl = 320 + (s - o%k%p%lo)*f; yt = MIDR - (o%z + o%k%p%to - cz)*f; st = 1/f
    x1 = max(0, ceiling(xl - 0.5)); x2 = min(LW-1, ceiling(xl + o%k%p%w*f - 0.5) - 1)
    y1 = max(0, ceiling(yt - 0.5)); y2 = min(LH-1, ceiling(yt + o%k%p%h*f - 0.5) - 1)
    if (x1 > x2 .or. y1 > y2) return
    lt = fixedl
    if (fixedl == 0) then; if (o%k%bright) then; lt = 0; else; lt = tabwall(lstep(sc(o%sec)%light, 0), o%d); end if; end if
    do x = x1, x2
      u = min(o%k%p%w - 1, int((x + 0.5 - xl)*st))
      do y = y1, y2
        if ((half .or. pass == 1) .and. iand(x + y, 1) == 0) cycle
        hid = zb(x, y) < o%d - 1e-4 .and. mk(x, y) > o%z - cz + 0.01
        if (hid .neqv. pass == 1) cycle
        r = min(o%k%p%h - 1, int((y + 0.5 - yt)*st)); c = objpix(o%k, r, u); if (c < 0) cycle
        if (o%k%shadow) then; lev(x, y) = int(cmap(lev(x, y), 6), int16)
        else; lev(x, y) = int(cmap(c, lt), int16); end if
        if (pass == 0) then; zb(x, y) = real(o%d); mk(x, y) = FAR; end if
      end do
    end do
  end subroutine sprite
end module m_view1
