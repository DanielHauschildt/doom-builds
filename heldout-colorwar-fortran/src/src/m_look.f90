! How paint looks (VARIANT §7): colors, wavy edges, splats on walls, monsters, flags, the bulge of a diving player.
module m_look
  use m_res
  use m_world
  implicit none
  public
  type ptab_t
    logical :: made = .false.
    integer(int16) :: t(0:255, 2) = 0
  end type ptab_t
  type(ptab_t), allocatable, target :: flpt(:), txpt(:)
  integer(int8) :: wvx(0:127, 0:127) = 0, wvy(0:127, 0:127) = 0  ! how far a place is moved before the color is looked up
  integer(int16) :: wet(0:127, 0:127) = 0                  ! how much lighter it is
  type(pic_t), target :: flagpic(0:7), bulgepic(0:3)       ! bulge: seen flat, from 45 degrees, from above; 3: the wake
  type look_t                                              ! how an object is drawn
    type(pic_t), pointer :: p => null()
    logical :: flip = .false., shadow = .false., bright = .false.
    integer :: share = 0                                   ! pixels with a rank below it are orange
    integer :: side = 0                                    ! all of it in a side's color
    integer :: color = 0                                   ! player color
    integer(int16) :: t(0:255) = 0
  end type look_t
  logical :: lookmade = .false.
contains
  pure integer function lum(c)
    integer, intent(in) :: c
    lum = (pal(1, c, 0)*30 + pal(2, c, 0)*59 + pal(3, c, 0)*11)/100
  end function lum
  pure integer function hash2(x, y, s)                     ! 0 to 65535
    integer, intent(in) :: x, y, s
    integer(int64) :: h
    h = iand(x*374761393_int64 + y*668265263_int64 + s*1442695041_int64, M32)
    h = iand(ieor(h, shiftr(h, 13))*1274126177_int64, M32)
    hash2 = int(iand(ieor(h, shiftr(h, 16)), 65535_int64))
  end function hash2
  pure real function noise(x, y, cell, per, s)             ! smooth, -1 to 1, repeats after per cells
    real, intent(in) :: x, y
    integer, intent(in) :: cell, per, s
    integer :: i, j
    real :: fx, fy, a, b, c, d
    i = floor(x/cell); j = floor(y/cell); fx = x/cell - i; fy = y/cell - j
    fx = fx*fx*(3 - 2*fx); fy = fy*fy*(3 - 2*fy)
    a = hash2(modulo(i, per), modulo(j, per), s); b = hash2(modulo(i+1, per), modulo(j, per), s)
    c = hash2(modulo(i, per), modulo(j+1, per), s); d = hash2(modulo(i+1, per), modulo(j+1, per), s)
    noise = ((a*(1-fx) + b*fx)*(1-fy) + (c*(1-fx) + d*fx)*fy)/32767.5 - 1
  end function noise
  subroutine init_look()
    integer :: x, y, k
    real :: a, b, l, n
    if (lookmade) return
    lookmade = .true.
    allocate (flpt(0:nlumps-1), txpt(0:ntex-1))
    do y = 0, 127
      do x = 0, 127
        a = 7*noise(real(x), real(y), 16, 8, 1) + 4*noise(real(x), real(y), 8, 16, 2)
        b = 7*noise(real(x), real(y), 16, 8, 3) + 4*noise(real(x), real(y), 8, 16, 4)
        l = hypot(a, b); if (l > 5.9) then; a = a*5.9/l; b = b*5.9/l; end if
        wvx(x, y) = int(nint(a), int8); wvy(x, y) = int(nint(b), int8)
        n = noise(real(x), real(y) , 8, 16, 5) + 0.5*noise(real(x), real(y), 4, 32, 6)
        if (n > 0.95) then; wet(x, y) = 4; else if (n > 0.82) then; wet(x, y) = 2; end if
      end do
    end do
    do k = 0, 7; call make_flag(flagpic(k), k); end do
    call make_bulge(bulgepic(0), 32, 11, .true.); call make_bulge(bulgepic(1), 40, 20, .true.)
    call make_bulge(bulgepic(2), 32, 30, .true.); call make_bulge(bulgepic(3), 20, 7, .false.)
  end subroutine init_look
  subroutine encode(p)                                     ! makes the bytes of a patch from the clean picture
    type(pic_t), intent(inout) :: p
    integer(int8) :: t(0:65535)
    integer :: x, y, n, o, k
    t = 0; o = 8 + 4*p%w
    t(0) = int(p%w, int8); t(2) = int(p%h, int8)
    do x = 0, p%w-1
      t(8+4*x) = int(iand(o, 255), int8); t(9+4*x) = int(shiftr(o, 8), int8)
      y = 0
      do while (y < p%h)
        if (p%px(y, x) < 0) then; y = y + 1; cycle; end if
        n = 0
        do while (y + n < p%h); if (p%px(y+n, x) < 0) exit; n = n + 1; end do
        t(o) = int(y, int8); t(o+1) = int(n, int8); t(o+2) = int(p%px(y, x), int8)
        do k = 0, n-1; t(o+3+k) = int(p%px(y+k, x), int8); end do
        t(o+3+n) = t(o+2+n); o = o + n + 4; y = y + n
      end do
      t(o) = -1_int8; o = o + 1
    end do
    allocate (p%b(0:o+300)); p%b = 0; p%b(0:o-1) = t(0:o-1)
  end subroutine encode
  subroutine make_flag(p, k)                               ! a white flag on a stick, 14 pixels wide
    type(pic_t), intent(inout) :: p
    integer, intent(in) :: k
    integer :: x, y, d, c
    real :: f
    p%w = 16; p%h = 26; p%lo = 1; p%to = 26
    allocate (p%px(0:25, 0:15)); p%px = -1
    p%px(1:25, 0) = 66; p%px(0:25, 1) = 72
    do x = 2, 15
      f = 6.2832*((x - 2)/13.0 - k/8.0)
      d = nint(1.6*sin(f)*min(1.0, (x-1)/4.0)); c = nint(84 - 4*cos(f)); if (c <= 81) c = 4
      do y = 2 + d, 10 + d
        if (y >= 0) p%px(y, x) = int(c, int16)
      end do
      p%px(min(25, 10 + d), x) = 88
    end do
    call encode(p)
  end subroutine make_flag
  subroutine make_bulge(p, w, h, full)                     ! a flat round swelling in orange
    type(pic_t), intent(inout) :: p
    integer, intent(in) :: w, h
    logical, intent(in) :: full
    integer :: x, y, c
    real :: u, v, r, s
    p%w = w; p%h = h; p%lo = w/2; p%to = h/2 + 2
    allocate (p%px(0:h-1, 0:w-1)); p%px = -1
    do y = 0, h-1
      do x = 0, w-1
        u = (x + 0.5)/(w/2.0) - 1; v = (y + 0.5)/(h/2.0) - 1; r = u*u + v*v
        if (r > 1) cycle
        s = sqrt(1 - r)                                    ! a low dome, lit from the upper left
        c = 214 - nint(5*(-0.5*u - 0.75*v)*(0.4 + r) + 2*s)
        if (r > 0.82) c = 219
        if (full .and. (u+0.35)**2*3 + (v+0.45)**2*6 < 0.16) c = 208
        if (.not. full) then; if (r < 0.45) cycle; c = merge(210, 217, v < 0); end if
        p%px(y, x) = int(max(208, min(223, c)), int16)
      end do
    end do
    call encode(p)
  end subroutine make_bulge
  pure subroutine mkpt(cnt, t)                             ! color numbers -> paint, from how often each occurs
    integer, intent(in) :: cnt(0:255)
    integer(int16), intent(out) :: t(0:255, 2)
    integer :: hl(0:255), i, n, s, lo, hi
    real :: mid, half, x
    hl = 0; n = sum(cnt)
    do i = 0, 255; hl(lum(i)) = hl(lum(i)) + cnt(i); end do
    lo = 0; hi = 255; s = 0
    do i = 0, 255; s = s + hl(i); if (s*33 >= n) exit; end do
    lo = min(i, 255); s = 0
    do i = 255, 0, -1; s = s + hl(i); if (s*33 >= n) exit; end do
    hi = max(i, 0)
    mid = (lo + hi)/2.0; half = max(16.0, (hi - lo)/2.0)
    do i = 0, 255
      x = (lum(i) - mid)/half                              ! -1 to 1 for most pixels
      t(i, 1) = int(214 - merge(min(3, nint(3.4*x)), max(-8, nint(5*x)), x > 0), int16)
      ! pale blue turns grey in dark light tables, so the light side stays close to the middle
      t(i, 2) = int(198 - merge(min(1, nint(1.1*x)), max(-7, nint(5*x)), x > 0), int16)
    end do
  end subroutine mkpt
  function flatpt(num) result(t)                           ! for a flat by its shown number
    integer, intent(in) :: num
    integer(int16), pointer :: t(:, :)
    integer(int8), pointer, contiguous :: f(:)
    integer :: l, i, cnt(0:255)
    l = max(0, min(nlumps-1, firstflat + num))
    if (.not. flpt(l)%made) then
      f => flatpx(num); cnt = 0
      do i = 0, 4095; cnt(u8(f(i))) = cnt(u8(f(i))) + 1; end do
      call mkpt(cnt, flpt(l)%t); flpt(l)%made = .true.
    end if
    t(0:, 1:) => flpt(l)%t
  end function flatpt
  function texpt(num) result(t)
    integer, intent(in) :: num
    integer(int16), pointer :: t(:, :)
    integer :: i, j, cnt(0:255)
    if (.not. txpt(num)%made) then
      call gentex(num); cnt = 0
      do j = 0, ubound(tex(num)%px, 2); do i = 0, ubound(tex(num)%px, 1)
        if (tex(num)%px(i, j) >= 0) cnt(tex(num)%px(i, j)) = cnt(tex(num)%px(i, j)) + 1
      end do; end do
      call mkpt(cnt, txpt(num)%t); txpt(num)%made = .true.
    end if
    t(0:, 1:) => txpt(num)%t
  end function texpt
  subroutine pictab(p)                                     ! colors and ranks of a picture
    type(pic_t), intent(inout) :: p
    integer :: i, j, k, n, cnt(0:255), h(0:1023), s
    integer, allocatable :: v(:, :)
    if (p%ptmade) return
    p%ptmade = .true.; cnt = 0; h = 0; n = 0
    allocate (v(0:max(0, p%h-1), 0:max(0, p%w-1)), p%rk(0:max(0, p%h-1), 0:max(0, p%w-1))); p%rk = 0
    do j = 0, p%w-1; do i = 0, p%h-1
      if (p%px(i, j) < 0) cycle
      cnt(p%px(i, j)) = cnt(p%px(i, j)) + 1; n = n + 1
      ! blotches stay in place: the pattern hangs on the point that stands at the object's place
      k = int(512 + 330*noise(real(j - p%lo + 512), real(i - p%to + 512), 9, 4096, 11) + 170*noise(real(j - p%lo + 512), real(i - p%to + 512), 4, 4096, 12))
      k = max(0, min(1023, k)); v(i, j) = k; h(k) = h(k) + 1
    end do; end do
    s = 0
    do k = 0, 1023; i = h(k); h(k) = int(s*255_int64/max(1, n)); s = s + i; end do
    do j = 0, p%w-1; do i = 0, p%h-1
      if (p%px(i, j) >= 0) p%rk(i, j) = int(h(v(i, j)), int16)
    end do; end do
    call mkpt(cnt, p%pt)
  end subroutine pictab
  ! the side of the paint at a place of the map, in whole units, with wavy edges
  pure integer function sideat(x, y)
    integer, intent(in) :: x, y
    integer :: i, j
    i = shifta(x + wvx(iand(x, 127), iand(y, 127)), 4) - pgx; j = shifta(y + wvy(iand(x, 127), iand(y, 127)), 4) - pgy
    sideat = 0
    if (i >= 0 .and. i < pgw .and. j >= 0 .and. j < pgh) sideat = paint(i, j)
  end function sideat
  pure integer function paintcol(c, side, x, y, t)         ! the paint on a pixel of the floor
    integer, intent(in) :: c, side, x, y
    integer(int16), intent(in) :: t(0:255, 2)
    paintcol = t(c, side) - wet(iand(x, 127), iand(y, 127))
    paintcol = max(paintcol, merge(209, 196, side == 1))
  end function paintcol
  ! ------------------------------------------------------------------ splats on walls
  ! whether a splat covers a point: du to the right and dv up from its middle
  pure logical function incover(d, du, dv)
    type(decal_t), intent(in) :: d
    real, intent(in) :: du, dv
    real :: r, a, q
    integer :: k, n
    incover = .false.
    if (abs(du) > d%r .or. dv > d%r .or. dv < -2.2*d%r) return
    r = hypot(du, dv)
    if (r < d%r*0.62) then; incover = .true.; return; end if
    if (r <= d%r) then
      a = atan2(dv, du)/6.2832 + 0.5
      q = 0.5*noise(a*12, 0.5, 1, 12, d%seed) + 0.5*noise(a*25, 0.5, 1, 25, d%seed + 7)
      if (r < d%r*(0.82 + 0.17*q*1.4)) then; incover = .true.; return; end if
    end if
    if (dv > 0) return
    n = 2 + iand(d%seed, 1)                                ! drops that run down
    do k = 1, n
      q = (real(hash2(k, 1, d%seed))/65536*0.5 + k - 1)/n*1.5 - 0.6 ! place across
      a = d%r*(1.15 + real(hash2(k, 2, d%seed))/65536)             ! length
      r = 1.3 + d%r*0.035
      if (-dv > a - 3) r = r + 0.7
      if (abs(du - q*d%r) < r .and. -dv < a) then; incover = .true.; return; end if
    end do
  end function incover
  pure integer function decalcol(c, d, du, dv, t)          ! color of a pixel that is covered
    integer, intent(in) :: c
    type(decal_t), intent(in) :: d
    real, intent(in) :: du, dv
    integer(int16), intent(in) :: t(0:255, 2)
    decalcol = t(c, d%col)
    if (((du + 0.3*d%r)*3/d%r)**2 + ((dv - 0.35*d%r)*5/d%r)**2 < 0.35) decalcol = decalcol - 4
    decalcol = max(decalcol, merge(209, 195, d%col == 1))
  end function decalcol
  real function decalz(d)                                  ! the height of its middle now
    type(decal_t), intent(in) :: d
    integer :: l, f, b
    f = sd(d%side)%sec; b = f
    decalz = sc(f)%fh/65536.0 + d%v/65536.0
    if (d%part == 0) return
    l = sideline(d%side)
    b = merge(ln(l)%bsec, ln(l)%fsec, ln(l)%side(0) == d%side); if (b < 0) return
    decalz = merge(sc(b)%ch, sc(b)%fh, d%part == 1)/65536.0 + d%v/65536.0
  end function decalz
  integer function sideline(s)
    integer, intent(in) :: s
    integer, allocatable, save :: sl(:)
    integer, save :: serial = -1
    integer :: l
    if (serial /= mapserial) then
      serial = mapserial; if (allocated(sl)) deallocate (sl)
      allocate (sl(0:nsd-1)); sl = 0
      do l = nln-1, 0, -1
        if (ln(l)%side(1) >= 0) sl(ln(l)%side(1)) = l
        if (ln(l)%side(0) >= 0) sl(ln(l)%side(0)) = l
      end do
    end if
    sideline = sl(s)
  end function sideline
  ! ------------------------------------------------------------------ objects
  logical function hidden(m)                               ! not drawn: shows flesh, or a player who dives
    integer, intent(in) :: m
    select case (mo(m)%sprite)
    case (SPR_GOR1, SPR_GOR2, SPR_GOR3, SPR_GOR4, SPR_GOR5, SPR_HDB1, SPR_HDB2, SPR_HDB3, SPR_HDB4, SPR_HDB5, SPR_HDB6, &
      SPR_POL1, SPR_POL2, SPR_POL4, SPR_POL5, SPR_POL6, SPR_POB1, SPR_POB2, SPR_BRS1)
      hidden = .true.
    case default
      hidden = .false.
      ! dead bodies that stand on the map as decoration
      if (mo(m)%player == 0 .and. .not. ismonster(mo(m)%typ)) hidden = corpse(mo(m)%typ)
    end select
  end function hidden
  pure logical function corpse(t)
    integer, intent(in) :: t
    corpse = any(ti_num(t) == [10, 12, 15, 18, 19, 20, 21, 22, 23, 24, 79, 80, 81])
  end function corpse
  logical function diving(m)
    integer, intent(in) :: m
    diving = .false.
    if (mo(m)%player > 0) then; if (pl(mo(m)%player-1)%mo == m) diving = pl(mo(m)%player-1)%dive; end if
  end function diving
  ! an object seen at the angle from the camera to it
  subroutine objlook(m, ang, k)
    integer, intent(in) :: m, ang
    type(look_t), intent(out) :: k
    integer :: f, r, i, s, h
    s = mo(m)%sprite; f = iand(mo(m)%frame, 32767)
    if (s < 0 .or. s >= NUMSPR) call fatal('R_ProjectSprite: invalid sprite number '//itoa(s))
    if (f >= spr(s)%n) call fatal('R_ProjectSprite: invalid sprite frame '//itoa(s)//' : '//itoa(mo(m)%frame))
    r = 0
    associate (a => spr(s)%f(f))
      if (a%rot == 1) r = shiftr(ang - mo(m)%angle + (ANG45/2)*9, 29)
      k%p => getpic(a%lmp(r)); k%flip = a%flip(r)
    end associate
    k%shadow = iand(mo(m)%flags, MF_shadowed) /= 0
    k%bright = iand(mo(m)%frame, 32768) /= 0
    k%color = iand(shiftr(mo(m)%flags, 26), 3)
    do i = 0, 255; k%t(i) = int(i, int16); end do
    if (k%color /= 0) then
      h = 96; if (k%color == 2) h = 64; if (k%color == 3) h = 32
      do i = 0, 15; k%t(112+i) = int(h + i, int16); end do
    end if
    if (mo(m)%pcol /= 0) then
      if (painted_type(m)) then; call pictab(k%p); k%t = k%p%pt(:, mo(m)%pcol); k%side = mo(m)%pcol; end if
    end if
    if (ismonster(mo(m)%typ)) then
      if (iand(mo(m)%flags, MF_surrendered) /= 0) then
        call pictab(k%p); k%t = k%p%pt(:, 1); k%side = 1
      else
        h = ti_health(mo(m)%typ)
        if (mo(m)%health < h .and. h > 0) then
          call pictab(k%p); k%share = max(0, min(255, (h - mo(m)%health)*255/h))
        end if
      end if
    end if
  end subroutine objlook
  logical function painted_type(m)                         ! shots, puffs, blood, explosions, also of barrels
    integer, intent(in) :: m
    painted_type = .true.
    if (mo(m)%typ == MT_barrel) painted_type = mo(m)%health <= 0
  end function painted_type
end module m_look
