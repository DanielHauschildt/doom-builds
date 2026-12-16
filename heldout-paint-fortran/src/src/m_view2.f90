! The isometric view and the view from above (VARIANT-views §4 to §6).
module m_view2
  use m_scene
  use m_know
  use m_game, only: mouseaim, ptrx, ptry
  implicit none
  private
  public :: view2_draw
  real(real64) :: zf, kx, ky, kz, px0, py0, pz0            ! pixels per unit; the center of the picture
  integer :: extra, fixedl, who
  real(real32), parameter :: KNOWN1 = 1e6
  logical :: iso
contains
  subroutine view2_draw(p)
    integer, intent(in) :: p
    integer :: b
    iso = view == 2; who = p; b = pl(p)%mo
    zf = 0.5_real64*(zoom + 1)
    if (iso) then; kx = 0.625_real64*zf; ky = 0.3125_real64*zf; kz = 0.75_real64*zf; else; kx = 0.75_real64*zf; ky = kx; kz = kx; end if
    px0 = mo(b)%x/65536.0_real64; py0 = mo(b)%y/65536.0_real64; pz0 = cenz
    extra = pl(p)%extralight; fixedl = pl(p)%fixedcm
    lev = 0; zb = FAR; mk = FAR; pick = 0
    call make_polys()
    call build_vis(mo(b)%x, mo(b)%y)
    call floors(); call gaps()
    if (iso) then
      call walls(); call footlines(); call aimline()
      call list_objects(.true., ANG45)
    else
      call list_objects(.true., ANG90)
      call spots(); call maplines(); call aimline(); zb = FAR
    end if
    call objects()
    if (mouseaim .and. vplayer == lplayer .and. .not. demoplay .and. pl(p)%life == 0) then
      lev(max(0, ptrx-4):min(LW-1, ptrx+4), ptry) = 4; lev(ptrx, max(0, ptry-4):min(LH-1, ptry+4)) = 4
    end if
  end subroutine view2_draw
  pure integer function tab(light, far1)                   ! without distance
    integer, intent(in) :: light
    logical, intent(in) :: far1                            ! only known
    if (fixedl /= 0) then; tab = merge(31, fixedl, far1); return; end if
    tab = 31 - 2*max(0, min(15, shifta(light, 4) + extra))
    if (far1) tab = min(31, tab + 12)
  end function tab
  ! ------------------------------------------------------------------ floors
  subroutine floors()
    integer :: i, k, a, n, r, r1, r2, c, c1, c2, s
    real(real64) :: h, qx(64), qy(64), y, x1, x2, t
    if (nnd == 0) then; call leaf(0); else; call node(nnd - 1); end if
  contains
    recursive subroutine node(nn)                          ! the near part first
      integer, intent(in) :: nn
      integer :: f
      if (iand(nn, 32768) /= 0) then; call leaf(iand(nn, 32767)); return; end if
      f = 0; if (nd(nn)%dy*1.0_real64 - nd(nn)%dx > 0) f = 1  ! the side that lies towards the south-west
      call node(nd(nn)%ch(f)); call node(nd(nn)%ch(1 - f))
    end subroutine node
    subroutine leaf(i0)
      integer, intent(in) :: i0
      i = i0; n = min(64, poln(i)); if (n < 3) return
      s = ss(i)%sec; h = 0; if (iso) h = (sc(s)%fh/65536.0_real64 - pz0)*kz
      do k = 1, n
        a = polfirst(i) + k - 1
        if (iso) then
          qx(k) = 320 + ((polx(a) - px0) - (poly(a) - py0))*kx; qy(k) = 168 - ((polx(a) - px0) + (poly(a) - py0))*ky - h
        else
          qx(k) = 320 + (polx(a) - px0)*kx; qy(k) = 168 - (poly(a) - py0)*ky
        end if
      end do
      if (maxval(qx(1:n)) < 0 .or. minval(qx(1:n)) > LW .or. maxval(qy(1:n)) < 0 .or. minval(qy(1:n)) > LH) return
      r1 = max(0, ceiling(minval(qy(1:n)) - 0.5)); r2 = min(LH-1, ceiling(maxval(qy(1:n)) - 0.5) - 1)
      do r = r1, r2
        y = r + 0.5; x1 = 1e9; x2 = -1e9
        do k = 1, n
          a = mod(k, n) + 1
          if ((qy(k) <= y) .eqv. (qy(a) <= y)) cycle
          t = qx(k) + (y - qy(k))/(qy(a) - qy(k))*(qx(a) - qx(k)); x1 = min(x1, t); x2 = max(x2, t)
        end do
        c1 = max(0, ceiling(x1 - 0.5)); c2 = min(LW-1, ceiling(x2 - 0.5) - 1)
        if (c1 <= c2) call span(r, c1, c2, s)
      end do
      c = 0
    end subroutine leaf
  end subroutine floors
  subroutine span(r, c1, c2, s)
    integer, intent(in) :: r, c1, c2, s
    integer :: c, shown, ix, iy, v, sd1, l1, l2
    real(real64) :: e, n, sum, dif
    real(real32) :: key
    integer(int8), pointer, contiguous :: f(:)
    integer(int16), pointer :: pt(:, :)
    logical :: vis, pa, black
    black = sc(s)%fpic == skyflat
    shown = ftrans(sc(s)%fpic); f => flatpx(shown); pa = nyours + ntheirs > 0; if (pa) pt => flatpt(shown)
    l1 = tab(sc(s)%light, .false.); l2 = tab(sc(s)%light, .true.)
    if (iso) then; sum = (168 - (r + 0.5) - (sc(s)%fh/65536.0_real64 - pz0)*kz)/ky; else; sum = 0; end if
    do c = c1, c2
      if (iso) then
        key = real(sum); if (zb(c, r) <= key) cycle
        dif = (c + 0.5 - 320)/kx; e = px0 + (sum + dif)/2; n = py0 + (sum - dif)/2
      else
        key = 0; e = px0 + (c + 0.5 - 320)/kx; n = py0 + (168 - (r + 0.5))/ky
      end if
      vis = visible(e, n)
      if (.not. vis) then
        key = key + KNOWN1; if (zb(c, r) <= key) cycle
        if (.not. known(who, e, n, s)) cycle
      end if
      zb(c, r) = key; mk(c, r) = sc(s)%fh/65536.0
      if (black) then; lev(c, r) = 0; cycle; end if
      ix = floor(e); iy = floor(n); v = u8(f(iand(-iy - 1, 63)*64 + iand(ix, 63)))
      if (pa) then; sd1 = sideat(ix, iy); if (sd1 /= 0) v = paintcol(v, sd1, ix, iy, pt); end if
      lev(c, r) = int(cmap(v, merge(l1, l2, vis)), int16)
    end do
  end subroutine span
  subroutine gaps()                                        ! single pixels between two pieces of floor
    integer :: r, c, s, k
    real(real64) :: e, n, sum, dif, h
    do r = 1, LH-2
      do c = 1, LW-2
        if (zb(c, r) < FAR) cycle
        if (zb(c-1, r) < FAR .and. zb(c+1, r) < FAR) then; h = mk(c-1, r); else if (zb(c, r-1) < FAR .and. zb(c, r+1) < FAR) then; h = mk(c, r-1); else; cycle; end if
        do k = 1, 2
          if (iso) then
            sum = (168 - (r + 0.5) - (h - pz0)*kz)/ky; dif = (c + 0.5 - 320)/kx; e = px0 + (sum + dif)/2; n = py0 + (sum - dif)/2
          else
            e = px0 + (c + 0.5 - 320)/kx; n = py0 + (168 - (r + 0.5))/ky
          end if
          s = secat(int(e*65536), int(n*65536))
          if (abs(sc(s)%fh/65536.0_real64 - h) < 0.01 .or. .not. iso) then; call span(r, c, c, s); exit; end if
          h = mk(c+1, r); if (h >= FAR) exit
        end do
      end do
    end do
  end subroutine gaps
  ! ------------------------------------------------------------------ walls of the isometric view
  subroutine walls()
    integer :: l, s, f, b, sd1
    real(real64) :: nx, ny, f1, c1, f2, c2, op, top, len
    do l = 0, nln-1
      len = hypot(real(ln(l)%dx, real64), real(ln(l)%dy, real64)); if (len < 1) cycle
      do s = 0, 1
        sd1 = ln(l)%side(s); if (sd1 < 0) cycle
        f = merge(ln(l)%fsec, ln(l)%bsec, s == 0); b = merge(ln(l)%bsec, ln(l)%fsec, s == 0); if (f < 0) cycle
        nx = ln(l)%dy/len; ny = -ln(l)%dx/len; if (s == 1) then; nx = -nx; ny = -ny; end if
        if (nx + ny >= -1e-9) cycle
        f1 = sc(f)%fh/65536.0_real64; c1 = sc(f)%ch/65536.0_real64
        if (b < 0) then
          top = c1; if (iand(ln(l)%flags, 16) /= 0) top = f1 + tex(sd(sd1)%mid)%h
          call part(sd(sd1)%mid, f1, min(c1, f1 + 96), top, 0, .false.)
          cycle
        end if
        f2 = sc(b)%fh/65536.0_real64; c2 = sc(b)%ch/65536.0_real64; op = min(c1, c2) - max(f1, f2)
        if (op <= 0) then
          top = f2; if (iand(ln(l)%flags, 16) /= 0) top = c1
          if (f2 > f1) call part(sd(sd1)%bot, f1, min(f2, c1, f1 + 96), top, 2, .false.)
          top = c2 + tex(sd(sd1)%top)%h; if (iand(ln(l)%flags, 8) /= 0) top = c1
          call part(sd(sd1)%top, max(f1, f2), min(c1, f1 + 96), top, 1, .false.)
        else
          if (op < 56 .and. c2 < c1 .and. .not. (sc(f)%cpic == skyflat .and. sc(b)%cpic == skyflat)) then
            top = c2 + tex(sd(sd1)%top)%h; if (iand(ln(l)%flags, 8) /= 0) top = c1
            call part(sd(sd1)%top, c2, min(c1, f1 + 96), top, 1, .false.)
          end if
          if (f2 > f1) then
            top = f2; if (iand(ln(l)%flags, 16) /= 0) top = c1
            call part(sd(sd1)%bot, f1, f2, top, 2, .false.)
          end if
        end if
        if (iand(ln(l)%flags, 1) /= 0 .and. sd(sd1)%mid /= 0) then
          top = min(c1, c2); if (iand(ln(l)%flags, 16) /= 0) top = max(f1, f2) + tex(sd(sd1)%mid)%h
          call part(sd(sd1)%mid, max(f1, f2), min(max(f1, f2) + 64, min(c1, c2)), top, 3, .true.)
        end if
      end do
    end do
  contains
    subroutine part(t0, z1, z2, top0, kind, holes)
      integer, intent(in) :: t0, kind
      real(real64), intent(in) :: z1, z2, top0
      logical, intent(in) :: holes
      integer :: t, c, r, ca, cb, r1, r2, lt, col, v, h, cc, nd1, hd(40), d, i
      real(real64) :: x1, y1, x2, y2, p1, p2, w, e, n, sum, u, top, z, base
      real(real32) :: key
      real :: hu(40), hz(40), dz
      logical :: vis, mir
      integer(int16), pointer :: pt(:, :)
      if (t0 == 0 .or. z2 <= z1) return
      x1 = ln(l)%x1/65536.0_real64 - px0; y1 = ln(l)%y1/65536.0_real64 - py0; x2 = ln(l)%x2/65536.0_real64 - px0; y2 = ln(l)%y2/65536.0_real64 - py0
      p1 = 320 + (x1 - y1)*kx; p2 = 320 + (x2 - y2)*kx; mir = p1 > p2
      ca = max(0, ceiling(min(p1, p2) - 0.5)); cb = min(LW-1, ceiling(max(p1, p2) - 0.5) - 1); if (ca > cb) return
      if (168 - (min(x1 + y1, x2 + y2))*ky - (z1 - pz0)*kz < 0 .or. 168 - (max(x1 + y1, x2 + y2))*ky - (z2 - pz0)*kz > LH) return
      t = textrans(t0); call gentex(t); h = tex(t)%h; top = top0 + sd(sd1)%yoff/65536.0_real64
      nd1 = 0; d = dechead(sd1)
      do while (d /= 0)
        if (dec(d)%part == kind .and. nd1 < 40) then; nd1 = nd1 + 1; hd(nd1) = d; end if
        d = dec(d)%next
      end do
      if (nd1 > 0) then; pt => texpt(t); do i = 1, nd1; hz(i) = decalz(dec(hd(i))); end do; end if
      do c = ca, cb
        w = (c + 0.5 - p1)/(p2 - p1); e = x1 + w*(x2 - x1); n = y1 + w*(y2 - y1); sum = e + n
        base = 168 - sum*ky + pz0*kz
        r1 = max(0, ceiling(base - z2*kz - 0.5)); r2 = min(LH-1, ceiling(base - z1*kz - 0.5) - 1); if (r1 > r2) cycle
        vis = visible(e + px0 + nx, n + py0 + ny); key = real(sum - 0.05)
        if (.not. vis) then
          key = key + KNOWN1
          if (.not. known(who, e + px0 + nx, n + py0 + ny, f)) cycle
        end if
        lt = tab(sc(f)%light, .not. vis)
        u = w*len/65536; if (s == 1) u = len/65536 - u
        do i = 1, nd1; hu(i) = real(u - dec(hd(i))%u/65536.0_real64); end do
        col = iand(floor(u + sd(sd1)%xoff/65536.0_real64), tex(t)%mask)
        do r = r1, r2
          if (zb(c, r) <= key) cycle
          z = (base - (r + 0.5))/kz; v = floor(top - z)
          if (holes) then; if (v < 0 .or. v >= h) cycle; else; v = modulo(v, h); end if
          cc = tex(t)%px(v, col); if (cc < 0) then; if (holes) cycle; cc = 0; end if
          do i = nd1, 1, -1
            dz = real(z) - hz(i)
            if (incover(dec(hd(i)), hu(i), dz)) then; cc = decalcol(cc, dec(hd(i)), hu(i), dz, pt); exit; end if
          end do
          lev(c, r) = int(cmap(cc, lt), int16); zb(c, r) = key; mk(c, r) = FAR
        end do
      end do
    end subroutine part
  end subroutine walls
  subroutine footlines()                                   ! feet of the walls that are left out
    integer :: l, s, f, b
    real(real64) :: nx, ny, len, z
    logical :: want
    do l = 0, nln-1
      len = hypot(real(ln(l)%dx, real64), real(ln(l)%dy, real64)); if (len < 1) cycle
      do s = 0, 1
        if (ln(l)%side(s) < 0) cycle
        f = merge(ln(l)%fsec, ln(l)%bsec, s == 0); b = merge(ln(l)%bsec, ln(l)%fsec, s == 0); if (f < 0) cycle
        nx = ln(l)%dy/len; ny = -ln(l)%dx/len; if (s == 1) then; nx = -nx; ny = -ny; end if
        if (nx + ny < -1e-9) cycle
        want = b < 0
        if (.not. want) want = min(sc(f)%ch, sc(b)%ch) <= max(sc(f)%fh, sc(b)%fh) .or. (iand(ln(l)%flags, 1) /= 0 .and. sd(ln(l)%side(s))%mid /= 0)
        if (.not. want) cycle
        z = sc(f)%fh/65536.0_real64
        call stroke(ln(l)%x1/65536.0_real64, ln(l)%y1/65536.0_real64, ln(l)%x2/65536.0_real64, ln(l)%y2/65536.0_real64, z, z, 2, 104, nx, ny, f, -1)
      end do
    end do
  end subroutine footlines
  subroutine project(x, y, z, c, r)
    real(real64), intent(in) :: x, y, z
    real(real64), intent(out) :: c, r
    if (iso) then; c = 320 + ((x - px0) - (y - py0))*kx; r = 168 - ((x - px0) + (y - py0))*ky - (z - pz0)*kz
    else; c = 320 + (x - px0)*kx; r = 168 - (y - py0)*ky; end if
  end subroutine project
  ! a line on the floor. f, b: the sectors on both sides (b -1: only the one at nx, ny counts)
  subroutine stroke(x1, y1, x2, y2, z1, z2, wid, color, nx, ny, f, b)
    real(real64), intent(in) :: x1, y1, x2, y2, z1, z2, nx, ny
    integer, intent(in) :: wid, color, f, b
    real(real64) :: c1, r1, c2, r2, t, x, y, t0, t1
    integer :: i, n, k, w, c, r, q, best, lt
    logical :: steep
    call project(x1, y1, z1, c1, r1); call project(x2, y2, z2, c2, r2)
    if (max(c1, c2) < -4 .or. min(c1, c2) > LW + 4 .or. max(r1, r2) < -4 .or. min(r1, r2) > LH + 4) return
    steep = abs(r2 - r1) > abs(c2 - c1)
    n = max(1, ceiling(max(abs(r2 - r1), abs(c2 - c1))))
    w = max(wid, nint(wid*hypot(r2 - r1, c2 - c1)/n))
    t0 = 0; t1 = 1                                         ! only the part on the screen
    if (steep) then; call cut(r1, r2, real(LH, real64)); else; call cut(c1, c2, real(LW, real64)); end if
    do i = floor(t0*n), ceiling(t1*n)
      t = min(1.0_real64, real(i, real64)/n); x = x1 + t*(x2 - x1); y = y1 + t*(y2 - y1)
      c = floor(c1 + t*(c2 - c1)); r = floor(r1 + t*(r2 - r1))
      if (c < -3 .or. r < -3 .or. c > LW + 3 .or. r > LH + 3) cycle
      best = 0; lt = 0; q = f
      if (f >= 0) then
        if (visible(x + nx, y + ny)) then; best = 2; else if (known(who, x + nx, y + ny, f)) then; best = 1; end if
      end if
      if (b >= 0 .and. best < 2) then
        if (visible(x - nx, y - ny)) then; best = 2; q = b; else if (best == 0) then; if (known(who, x - nx, y - ny, b)) then; best = 1; q = b; end if; end if
      end if
      if (best == 0) cycle
      lt = tab(sc(q)%light, best == 1)
      if (iso) lt = min(lt, 24)
      do k = 0, w - 1
        if (steep) then; call dot(c + k - w/2, r); else; call dot(c, r + k - w/2); end if
      end do
    end do
  contains
    subroutine cut(a, b1, hi)
      real(real64), intent(in) :: a, b1, hi
      real(real64) :: u, v
      if (abs(b1 - a) < 1e-9) return
      u = (-4 - a)/(b1 - a); v = (hi + 4 - a)/(b1 - a)
      t0 = max(t0, min(u, v)); t1 = min(t1, max(u, v))
    end subroutine cut
    subroutine dot(cc, rr)
      integer, intent(in) :: cc, rr
      real(real32) :: key
      if (cc < 0 .or. cc >= LW .or. rr < 0 .or. rr >= LH) return
      if (iso) then
        key = real((x - px0) + (y - py0)) - 4; if (best == 1) key = key + KNOWN1
        if (zb(cc, rr) < key) return
      end if
      lev(cc, rr) = int(cmap(color, lt), int16)
    end subroutine dot
  end subroutine stroke
  ! ------------------------------------------------------------------ from above
  subroutine maplines()
    integer :: l, f, b, wid, col, d
    real(real64) :: len
    logical :: closed
    do l = 0, nln-1
      f = ln(l)%fsec; b = ln(l)%bsec; wid = 0; col = 0
      len = hypot(real(ln(l)%dx, real64), real(ln(l)%dy, real64)); if (len < 1) cycle
      if (b < 0 .or. iand(ln(l)%flags, 32) /= 0) then; wid = 3; col = 86
      else
        closed = min(sc(f)%ch, sc(b)%ch) <= max(sc(f)%fh, sc(b)%fh); d = abs(sc(f)%fh - sc(b)%fh)
        if (closed) then
          wid = 3; col = 70
          select case (ln(l)%special)
          case (26, 32, 99, 133); col = 200
          case (27, 34, 136, 137); col = 231
          case (28, 33, 134, 135); col = 176
          end select
        else if (d > 24*FU) then; wid = 2; col = 96
        else if (d >= FU) then; wid = 1; col = 104; end if
      end if
      if (wid == 0) cycle
      call stroke(ln(l)%x1/65536.0_real64, ln(l)%y1/65536.0_real64, ln(l)%x2/65536.0_real64, ln(l)%y2/65536.0_real64, 0.0_real64, 0.0_real64, wid, col, &
        ln(l)%dy/len, -ln(l)%dx/len, f, b)
    end do
  end subroutine maplines
  subroutine spots()                                       ! under what is in the air
    integer :: i, r, c, r1, r2
    real(real64) :: cc, rr, a, w
    do i = 1, nob
      associate (o => ob(i))
        if (o%kind /= 0) cycle
        if (mo(o%m)%z <= mo(o%m)%floorz) cycle
        if (.not. visible(o%x, o%y)) cycle
        call project(o%x, o%y, 0.0_real64, cc, rr); a = max(2.0_real64, mo(o%m)%radius/65536.0_real64*kx)
        r1 = max(0, ceiling(rr - a/2 - 0.5)); r2 = min(LH-1, floor(rr + a/2 - 0.5))
        do r = r1, r2
          w = a*sqrt(max(0.0_real64, 1 - ((r + 0.5 - rr)/(a/2))**2))
          do c = max(0, ceiling(cc - w - 0.5)), min(LW-1, floor(cc + w - 0.5)); lev(c, r) = int(cmap(lev(c, r), 10), int16); end do
        end do
      end associate
    end do
  end subroutine spots
  ! ------------------------------------------------------------------ in both
  subroutine aimline()
    integer :: b, l, i, n, c, r, s
    real(real64) :: a, dx, dy, best, x1, y1, ex, ey, den, u, v, x, y, cc, rr, t
    if (pl(who)%life /= 0) return
    b = pl(who)%mo; a = u64(mo(b)%angle)/4294967296.0_real64*8*atan(1.0_real64); dx = cos(a); dy = sin(a); best = 1024
    do l = 0, nln-1
      if (ln(l)%bsec >= 0) then
        if (min(sc(ln(l)%fsec)%ch, sc(ln(l)%bsec)%ch) > max(sc(ln(l)%fsec)%fh, sc(ln(l)%bsec)%fh)) cycle
      end if
      x1 = ln(l)%x1/65536.0_real64 - px0; y1 = ln(l)%y1/65536.0_real64 - py0; ex = ln(l)%dx/65536.0_real64; ey = ln(l)%dy/65536.0_real64
      den = dx*ey - dy*ex; if (abs(den) < 1e-9_real64) cycle
      v = (x1*dy - y1*dx)/den; if (v < 0 .or. v > 1) cycle
      u = (x1*ey - y1*ex)/den; if (u > 0) best = min(best, u)
    end do
    if (iso) then; t = max(abs(dx - dy)*kx, abs(dx + dy)*ky); else; t = max(abs(dx)*kx, abs(dy)*ky); end if
    n = int(best*t)
    do i = 8, n, 8
      u = i/t; x = px0 + u*dx; y = py0 + u*dy
      s = secat(int(x*65536), int(y*65536))
      call project(x, y, sc(s)%fh/65536.0_real64, cc, rr); c = floor(cc); r = floor(rr)
      if (c < 0 .or. c >= LW .or. r < 0 .or. r >= LH) cycle
      if (iso) then; if (zb(c, r) < (x - px0) + (y - py0) - 5) cycle; end if
      lev(c, r) = 184
    end do
  end subroutine aimline
  subroutine objects()
    integer :: i, k
    logical :: vis(MAXOBJ)
    do i = 1, nob
      vis(i) = ob(i)%own; if (.not. vis(i)) vis(i) = visible(ob(i)%x, ob(i)%y)
      if (iso) then; ob(i)%d = (ob(i)%x - px0) + (ob(i)%y - py0); else; ob(i)%d = ob(i)%y - py0; end if
    end do
    call sort_objects()
    do k = 1, nob; if (vis(obord(k))) call sprite(ob(obord(k)), 0); end do
    if (iso) then
      do k = 1, nob; i = obord(k); if (vis(i) .and. ob(i)%living .and. .not. ob(i)%own) call sprite(ob(i), 1); end do
    end if
    do k = 1, nob; if (ob(k)%own) call sprite(ob(k), 1); end do
  end subroutine objects
  subroutine sprite(o, pass)
    type(dobj_t), intent(in) :: o
    integer, intent(in) :: pass
    real(real64) :: cc, rr, xl, yt, up
    integer :: x1, x2, y1, y2, x, y, c, r, u, lt
    logical :: hid
    up = 0
    if (iso) then
      call project(o%x, o%y, o%z, cc, rr)
    else
      call project(o%x, o%y, 0.0_real64, cc, rr)
      up = max(0.0_real64, (mo(o%m)%z - mo(o%m)%floorz)/65536.0_real64)/2
      if (o%kind == 1) up = up + o%z - mo(o%m)%z/65536.0_real64
    end if
    xl = cc - o%k%p%lo*kz; yt = rr - (up + o%k%p%to)*kz
    x1 = max(0, ceiling(xl - 0.5)); x2 = min(LW-1, ceiling(xl + o%k%p%w*kz - 0.5) - 1)
    y1 = max(0, ceiling(yt - 0.5)); y2 = min(LH-1, ceiling(yt + o%k%p%h*kz - 0.5) - 1)
    if (x1 > x2 .or. y1 > y2) return
    lt = tab(sc(o%sec)%light, .false.); if (o%k%bright .and. fixedl == 0) lt = 0
    do x = x1, x2
      u = min(o%k%p%w - 1, int((x + 0.5 - xl)/kz))
      do y = y1, y2
        if (pass == 1 .and. iand(x + y, 1) == 0) cycle
        hid = zb(x, y) < o%d - 1e-3 .and. mk(x, y) > o%z + 0.01
        if (hid .neqv. pass == 1) cycle
        r = min(o%k%p%h - 1, int((y + 0.5 - yt)/kz)); c = objpix(o%k, r, u); if (c < 0) cycle
        if (o%k%shadow) then; lev(x, y) = int(cmap(lev(x, y), 6), int16)
        else; lev(x, y) = int(cmap(c, lt), int16); end if
        if (pass == 0) then; zb(x, y) = real(o%d); mk(x, y) = FAR; end if
        if (o%living) then; pick(x, y) = o%m; else if (pass == 0) then; pick(x, y) = 0; end if
      end do
    end do
  end subroutine sprite
end module m_view2
