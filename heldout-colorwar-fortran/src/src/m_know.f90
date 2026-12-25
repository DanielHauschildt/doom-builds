! What a player sees on the map and what the player knows of it (VARIANT-views §4).
! Points are kept on a lattice of 8 units: the centers, corners and middles of the edges of all squares lie on it.
module m_know
  use m_world
  implicit none
  public
  integer, parameter :: NB = 4096                          ! directions
  real(real64) :: dirx(0:NB), diry(0:NB)
  logical :: dirs = .false.
  type cand_t
    real(real64) :: x1, y1, x2, y2, ex, ey, c
    integer :: line
  end type cand_t
  type(cand_t), allocatable :: cl(:)
  integer :: ncl = 0
  integer :: bstart(0:NB) = 0
  integer, allocatable :: blist(:)
  real(real64) :: full(0:NB-1) = 0, near(0:NB-1) = 0       ! in each direction: all is hidden beyond, nothing is hidden before
  real(real64) :: vxf = 0, vyf = 0                         ! the place that is looked from
  ! the lattice
  integer :: klw = 0, klh = 0, klx = 0, kly = 0, kserial = -1
  integer, allocatable :: ksec(:, :)                       ! the sector of each point
  integer(int8), allocatable :: kvis(:, :)                 ! a bit for each player who saw it
  integer, parameter :: KB = 16
  integer, allocatable :: kleft(:, :, :)                   ! how many points of a block of 16 x 16 a player hasn't seen yet
  integer, allocatable :: nearkey(:), nearpt(:)
  integer :: nearn = 0
contains
  subroutine init_dirs()
    integer :: i
    real(real64) :: t, f
    if (dirs) return
    do i = 0, NB
      t = 4*real(i, real64)/NB; f = t - int(t)
      select case (mod(int(t), 4))
      case (0); dirx(i) = 1 - f; diry(i) = f
      case (1); dirx(i) = -f; diry(i) = 1 - f
      case (2); dirx(i) = -(1 - f); diry(i) = -f
      case (3); dirx(i) = f; diry(i) = -(1 - f)
      end select
    end do
    dirs = .true.
  end subroutine init_dirs
  pure real(real64) function diamond(x, y)                 ! 0 to 4, rises with the angle
    real(real64), intent(in) :: x, y
    real(real64) :: s
    s = abs(x) + abs(y)
    if (s == 0) then; diamond = 0; return; end if
    if (y >= 0) then
      if (x >= 0) then; diamond = y/s; else; diamond = 1 - x/s; end if
    else
      if (x < 0) then; diamond = 2 - y/s; else; diamond = 3 + x/s; end if
    end if
    if (diamond >= 4) diamond = diamond - 4
  end function diamond
  ! the lines that can be in the way when looking from a point
  subroutine build_vis(vx0, vy0)
    integer, intent(in) :: vx0, vy0
    integer :: l, n, b, b1, b2, i, total, pass, k
    logical :: blk
    real(real64) :: x1, y1, x2, y2, c, t1, t2, tmin
    integer, allocatable, save :: r1(:), r2(:)
    integer, save :: cnt(0:NB-1)
    call init_dirs()
    if (.not. allocated(cl)) then; allocate (cl(1024), blist(0:65535), r1(1024), r2(1024)); end if
    if (size(cl) < nln) then; deallocate (cl, r1, r2); allocate (cl(nln), r1(nln), r2(nln)); end if
    vxf = vx0/65536.0_real64; vyf = vy0/65536.0_real64
    n = 0; full = huge(1.0_real64); near = huge(1.0_real64)
    do l = 0, nln-1
      blk = ln(l)%bsec < 0
      if (.not. blk) blk = min(sc(ln(l)%fsec)%ch, sc(ln(l)%bsec)%ch) <= max(sc(ln(l)%fsec)%fh, sc(ln(l)%bsec)%fh)
      if (.not. blk) cycle
      x1 = ln(l)%x1/65536.0_real64 - vxf; y1 = ln(l)%y1/65536.0_real64 - vyf
      x2 = ln(l)%x2/65536.0_real64 - vxf; y2 = ln(l)%y2/65536.0_real64 - vyf
      c = x1*y2 - x2*y1
      if (abs(c) < 1e-9_real64) cycle
      if (c < 0) then; t1 = x1; x1 = x2; x2 = t1; t1 = y1; y1 = y2; y2 = t1; c = -c; end if
      n = n + 1
      cl(n) = cand_t(x1, y1, x2, y2, x2 - x1, y2 - y1, c, l)
      b1 = min(NB-1, int(diamond(x1, y1)*(NB/4))); b2 = min(NB-1, int(diamond(x2, y2)*(NB/4)))
      if (b2 < b1) b2 = b2 + NB
      r1(n) = b1; r2(n) = b2
      if (b2 - b1 >= 2) then
        t1 = ray(n, b1 + 1)
        do b = b1 + 1, b2 - 1
          t2 = ray(n, b + 1); k = iand(b, NB-1)
          full(k) = min(full(k), max(t1, t2)); t1 = t2
        end do
      end if
    end do
    ncl = n
    do pass = 1, 2
      if (pass == 1) cnt = 0
      do i = 1, n
        do b = r1(i), r2(i)
          k = iand(b, NB-1)
          tmin = huge(1.0_real64)
          if (b > r1(i)) then; tmin = ray(i, b); else; tmin = min(tmin, abs(cl(i)%x1) + abs(cl(i)%y1)); end if
          if (b < r2(i)) then; tmin = min(tmin, ray(i, b + 1)); else; tmin = min(tmin, abs(cl(i)%x2) + abs(cl(i)%y2)); end if
          if (tmin > full(k) + 1e-6_real64) cycle
          near(k) = min(near(k), tmin)
          if (pass == 1) then
            cnt(k) = cnt(k) + 1
          else
            blist(cnt(k)) = i; cnt(k) = cnt(k) + 1
          end if
        end do
      end do
      if (pass == 1) then
        total = 0
        do b = 0, NB-1; bstart(b) = total; total = total + cnt(b); cnt(b) = bstart(b); end do
        bstart(NB) = total
        if (size(blist) < total + 1) then; deallocate (blist); allocate (blist(0:2*total)); end if
      end if
    end do
  contains
    pure real(real64) function ray(q, e)                   ! how far along the direction e the line is
      integer, intent(in) :: q, e
      real(real64) :: d
      integer :: m
      m = iand(e, NB-1)
      d = dirx(m)*cl(q)%ey - diry(m)*cl(q)%ex
      if (d <= 0) then; ray = huge(1.0_real64)/4; else; ray = cl(q)%c/d; end if
    end function ray
  end subroutine build_vis
  pure logical function visible(x, y)                      ! a point of the map, in units
    real(real64), intent(in) :: x, y
    real(real64) :: qx, qy, d
    integer :: b, i
    qx = x - vxf; qy = y - vyf
    b = min(NB-1, int(diamond(qx, qy)*(NB/4)))
    visible = .true.; d = abs(qx) + abs(qy)
    if (d < near(b) - 1e-6_real64) return
    if (d > full(b) + 1e-6_real64) then; visible = .false.; return; end if
    do i = bstart(b), bstart(b+1)-1
      associate (c => cl(blist(i)))
        if (c%ex*(qy - c%y1) - c%ey*(qx - c%x1) >= -1e-7_real64) cycle   ! on the near side
        if (c%x1*qy - c%y1*qx < 0) cycle
        if (qx*c%y2 - qy*c%x2 < 0) cycle
        visible = .false.; return
      end associate
    end do
  end function visible
  ! ------------------------------------------------------------------ known points
  subroutine know_reset()
    integer :: i, j, k, x1, y1
    integer, parameter :: d = 8*FU
    kserial = mapserial
    if (allocated(ksec)) deallocate (ksec, kvis, kleft)
    klw = 2*pgw + 1; klh = 2*pgh + 1; klx = 2*pgx; kly = 2*pgy
    allocate (ksec(0:klw-1, 0:klh-1), kvis(0:klw-1, 0:klh-1), kleft(0:klw/KB, 0:klh/KB, 0:3)); kvis = 0; kleft = 0
    do j = 0, klh-1
      y1 = (kly + j)*d
      do i = 0, klw-1
        x1 = (klx + i)*d
        ksec(i, j) = secat(x1, y1)
        kleft(i/KB, j/KB, 0) = kleft(i/KB, j/KB, 0) + 1
      end do
    end do
    do k = 1, 3; kleft(:, :, k) = kleft(:, :, 0); end do
    if (.not. allocated(nearkey)) allocate (nearkey(0:65535), nearpt(0:65535))
    nearkey = -1; nearn = 0
  end subroutine know_reset
  subroutine know_update(p)
    integer, intent(in) :: p
    integer :: bi, bj, i, j
    integer(int8) :: bit
    real(real64) :: x, y
    integer(int64) :: h
    integer, save :: lastx(0:3) = MININT, lasty(0:3) = MININT
    integer(int64), save :: lasth(0:3) = 0
    if (kserial /= mapserial) call know_reset()
    if (pl(p)%mo == 0) return
    ! nothing can have changed if the player stands at the same place and the same lines are open
    h = int(mapserial, int64)
    do i = 0, nln-1
      if (ln(i)%bsec < 0) cycle
      if (min(sc(ln(i)%fsec)%ch, sc(ln(i)%bsec)%ch) <= max(sc(ln(i)%fsec)%fh, sc(ln(i)%bsec)%fh)) h = h*1099511628211_int64 + i
    end do
    if (lastx(p) == mo(pl(p)%mo)%x .and. lasty(p) == mo(pl(p)%mo)%y .and. lasth(p) == h) return
    lastx(p) = mo(pl(p)%mo)%x; lasty(p) = mo(pl(p)%mo)%y; lasth(p) = h
    call build_vis(mo(pl(p)%mo)%x, mo(pl(p)%mo)%y)
    bit = int(shiftl(1, p), int8)
    do bj = 0, klh/KB
      do bi = 0, klw/KB
        if (kleft(bi, bj, p) == 0) cycle
        if (blockhidden((klx + bi*KB)*8.0_real64 - vxf, (kly + bj*KB)*8.0_real64 - vyf)) cycle
        do j = bj*KB, min(bj*KB + KB-1, klh-1)
          y = (kly + j)*8.0_real64
          do i = bi*KB, min(bi*KB + KB-1, klw-1)
            if (iand(kvis(i, j), bit) /= 0) cycle
            x = (klx + i)*8.0_real64
            if (visible(x, y)) then; kvis(i, j) = ior(kvis(i, j), bit); kleft(bi, bj, p) = kleft(bi, bj, p) - 1; end if
          end do
        end do
      end do
    end do
  contains
    logical function blockhidden(x1, y1)                   ! no point of the block can be visible
      real(real64), intent(in) :: x1, y1
      real(real64) :: x2, y2, d(4), dist, a, b
      integer :: k, k1, k2
      blockhidden = .false.; x2 = x1 + (KB-1)*8; y2 = y1 + (KB-1)*8
      dist = max(0.0_real64, x1, -x2) + max(0.0_real64, y1, -y2); if (dist <= 0) return
      d = [diamond(x1, y1), diamond(x2, y1), diamond(x1, y2), diamond(x2, y2)]
      a = minval(d); b = maxval(d)
      if (b - a > 2) then                                  ! it lies across the direction 0
        where (d > 2) d = d - 4
        a = minval(d); b = maxval(d)
      end if
      k1 = floor(a*(NB/4)) - 1; k2 = floor(b*(NB/4)) + 1
      do k = k1, k2; if (dist <= full(iand(k, NB-1)) + 1e-6_real64) return; end do
      blockhidden = .true.
    end function blockhidden
  end subroutine know_update
  logical function known(p, x, y, s)                       ! the square at a point, for a sector
    integer, intent(in) :: p, s
    real(real64), intent(in) :: x, y
    integer :: i, j, a, b, r, best, bi, bj, h, key, d
    integer(int8) :: bit
    logical :: here
    known = .true.; if (pl(p)%power(4) /= 0) return
    i = 2*(floor(x/16) - pgx); j = 2*(floor(y/16) - pgy)
    known = .false.
    if (i < 0 .or. j < 0 .or. i + 2 >= klw .or. j + 2 >= klh) return
    bit = int(shiftl(1, p), int8); here = .false.
    do b = j, j + 2
      do a = i, i + 2
        if (ksec(a, b) /= s) cycle
        here = .true.
        if (iand(kvis(a, b), bit) /= 0) then; known = .true.; return; end if
      end do
    end do
    if (here) return
    ! a narrow piece: the nearest point of the same sector
    key = (j/2)*pgw + i/2; key = key*8 + s*1021
    h = iand(ieor(key, shiftr(key, 11)), 65535)
    if (nearkey(h) /= key) then
      best = MAXINT; bi = -1; bj = -1
      do r = 1, 40
        do b = max(0, j + 1 - r), min(klh-1, j + 1 + r)
          do a = max(0, i + 1 - r), min(klw-1, i + 1 + r), merge(1, 2*r, abs(b - j - 1) == r)
            if (ksec(a, b) /= s) cycle
            d = (a - i - 1)**2 + (b - j - 1)**2
            if (d < best) then; best = d; bi = a; bj = b; end if
          end do
        end do
        if (bi >= 0 .and. r*r >= best) exit
      end do
      nearkey(h) = key; nearpt(h) = -1; if (bi >= 0) nearpt(h) = bj*klw + bi
    end if
    if (nearpt(h) >= 0) known = iand(kvis(mod(nearpt(h), klw), nearpt(h)/klw), bit) /= 0
  end function known
  logical function knownsquare(p, i, j)                    ! for any sector; for the automap
    integer, intent(in) :: p, i, j
    knownsquare = pl(p)%power(4) /= 0
    if (knownsquare .or. kserial /= mapserial) return
    knownsquare = any(iand(kvis(2*i:2*i+2, 2*j:2*j+2), int(shiftl(1, p), int8)) /= 0)
  end function knownsquare
end module m_know
