! What the views 1 to 3 share: cameras, the list of objects, the shape of the floors (VARIANT-views §2 to §4).
module m_scene
  use m_look
  use m_ctl
  implicit none
  public
  integer, parameter :: LW = 640, LH = 336                 ! the level on the screen
  real(real32), parameter :: FAR = 1e30
  integer(int16) :: lev(0:LW-1, 0:LH-1) = 0
  real(real32) :: zb(0:LW-1, 0:LH-1) = 0                   ! distance of what is drawn there
  real(real32) :: mk(0:LW-1, 0:LH-1) = 0                   ! height of a floor that is drawn there, FAR for anything else
  ! third person
  real(real64) :: camx = 0, camy = 0, camz = 0, followz = 0, camdist = 0
  integer :: camang = 0, lastview = -1, lastvp = -1, divelev(0:3) = 0
  ! an object on the picture
  type dobj_t
    integer :: m = 0, kind = 0, light = 0, sec = 0         ! kind: 0 the object, 1 its flag, 2 a bulge, 3 the wake
    real(real64) :: x = 0, y = 0, z = 0, d = 0
    logical :: living = .false., own = .false., after = .false.
    type(look_t) :: k
  end type dobj_t
  integer, parameter :: MAXOBJ = 6000
  type(dobj_t) :: ob(MAXOBJ)
  integer :: nob = 0, obord(MAXOBJ)
  ! the floors: a convex shape for each subsector
  integer :: polyserial = -1
  integer, allocatable :: polfirst(:), poln(:)
  real(real64), allocatable :: polx(:), poly(:)
  integer :: npol = 0
contains
  subroutine cam_tick()                                    ! after every tic of a level
    logical :: snap
    integer :: p
    do p = 0, 3
      if (.not. ingame(p)) then; divelev(p) = 0; cycle; end if
      divelev(p) = max(0, min(8, divelev(p) + merge(1, -1, pl(p)%dive)))
      if (levelstarted) divelev(p) = 0
    end do
    snap = levelstarted .or. view /= lastview .or. vplayer /= lastvp
    levelstarted = .false.
    call camera(snap)
  end subroutine cam_tick
  subroutine camera(snap0)
    logical, intent(in) :: snap0
    logical :: snap
    integer :: b, l, s
    real(real64) :: bz, d, h, wx, wy, len, t, u, best, x1, y1, ex, ey, den, hi, lo, bx, by
    b = pl(vplayer)%mo; if (b == 0) return
    snap = snap0 .or. abs(mo(b)%x - mo(b)%ox) > 33*FU .or. abs(mo(b)%y - mo(b)%oy) > 33*FU
    lastview = view; lastvp = vplayer
    bx = mo(b)%x/65536.0_real64; by = mo(b)%y/65536.0_real64; bz = mo(b)%z/65536.0_real64
    ! the center of views 2 and 3 follows the floor
    d = mo(b)%floorz/65536.0_real64 - cenz
    if (snap) then; cenz = cenz + d; else; cenz = cenz + sign(min(abs(d), max(4.0_real64, abs(d)/4)), d); end if
    cenz = max(bz - 64, min(bz + 64, cenz)); cenx = bx; ceny = by
    ! third person
    d = bz - followz
    if (snap) then; followz = bz; else; followz = followz + sign(min(abs(d), max(1.0_real64, abs(d)/4)), d); end if
    followz = max(bz - 24, min(bz + 24, followz))
    h = followz + 53; camang = mo(b)%angle
    t = u64(camang)/4294967296.0_real64*8*atan(1.0_real64)
    wx = -112*cos(t) + 20*sin(t); wy = -112*sin(t) - 20*cos(t); len = hypot(wx, wy); best = len
    do l = 0, nln-1
      x1 = ln(l)%x1/65536.0_real64 - bx; y1 = ln(l)%y1/65536.0_real64 - by
      if (ln(l)%bsec >= 0) then
        if (h > max(sc(ln(l)%fsec)%fh, sc(ln(l)%bsec)%fh)/65536.0_real64 .and. h < min(sc(ln(l)%fsec)%ch, sc(ln(l)%bsec)%ch)/65536.0_real64) cycle
      end if
      ex = ln(l)%dx/65536.0_real64; ey = ln(l)%dy/65536.0_real64
      den = wx*ey - wy*ex; if (abs(den) < 1e-9_real64) cycle
      u = (x1*wy - y1*wx)/den; if (u < 0 .or. u > 1) cycle
      u = (x1*ey - y1*ex)/den; if (u < 0 .or. u > 1) cycle
      best = min(best, max(0.0_real64, u*len - 8))
    end do
    if (snap) then; camdist = best; else; camdist = min(best, camdist + 8); end if
    camx = bx + wx/len*camdist; camy = by + wy/len*camdist
    s = secat(int(camx*65536), int(camy*65536))
    lo = sc(s)%fh/65536.0_real64 + 8; hi = sc(s)%ch/65536.0_real64 - 8
    if (lo > hi) then; camz = (lo + hi)/2; else; camz = max(lo, min(hi, h)); end if
  end subroutine camera
  ! the objects that can be seen; the angle is from the camera at cx, cy, or fixed
  subroutine list_objects(fixedang, ang)
    logical, intent(in) :: fixedang
    integer, intent(in) :: ang
    integer :: s, i, a, k, n
    real(real64) :: sp
    nob = 0
    do s = 0, nsc-1
      i = sc(s)%things
      do while (i /= 0)
        if (nob >= MAXOBJ - 8) return
        if (hidden(i) .or. mo(i)%sprite < 0) then; i = mo(i)%snext; cycle; end if
        nob = nob + 1
        associate (o => ob(nob))
          o%m = i; o%kind = 0; o%sec = s; o%x = mo(i)%x/65536.0_real64; o%y = mo(i)%y/65536.0_real64; o%z = mo(i)%z/65536.0_real64
          o%living = iand(mo(i)%flags, MF_shootable) /= 0 .and. mo(i)%health > 0; o%own = i == pl(vplayer)%mo; o%after = .false.
          if (diving(i)) then
            o%kind = 2; o%k%p => bulgepic(merge(view - 1, 0, view >= 2)); call plain(o%k)
            k = nob
            sp = hypot(real(mo(i)%momx, real64), real(mo(i)%momy, real64))/65536
            if (sp > 1.5) then                             ! the wake
              do a = 1, 3
                nob = nob + 1; ob(nob) = ob(k); ob(nob)%kind = 3; ob(nob)%own = .false.; ob(nob)%living = .false.; ob(nob)%k%p => bulgepic(3)
                ob(nob)%x = ob(k)%x - mo(i)%momx/65536.0_real64*(1.2*a + 8/sp); ob(nob)%y = ob(k)%y - mo(i)%momy/65536.0_real64*(1.2*a + 8/sp)
              end do
            end if
          else
            a = ang; if (.not. fixedang) a = pt2ang(int(camx*65536), int(camy*65536), mo(i)%x, mo(i)%y)
            call objlook(i, a, o%k)
            if (iand(mo(i)%flags, MF_surrendered) /= 0) then
              n = o%k%p%to - 8; k = nob; nob = nob + 1; ob(nob) = ob(k)
              ob(nob)%kind = 1; ob(nob)%after = .true.; ob(nob)%z = ob(k)%z + n
              ob(nob)%k%p => flagpic(iand(shiftr(leveltime + iand(i, 7)*5, 3), 7)); call plain(ob(nob)%k)
            end if
          end if
        end associate
        i = mo(i)%snext
      end do
    end do
  contains
    subroutine plain(k)
      type(look_t), intent(inout) :: k
      integer :: j
      k%flip = .false.; k%share = 0; k%bright = .false.; k%shadow = .false.; k%side = 0; k%color = 0
      do j = 0, 255; k%t(j) = int(j, int16); end do
    end subroutine plain
  end subroutine list_objects
  subroutine sort_objects()                                ! farthest first by d; what comes "after" follows its object
    integer :: i, j, g, t
    do i = 1, nob; obord(i) = i; end do
    g = nob/2
    do while (g > 0)
      do i = g + 1, nob
        t = obord(i); j = i
        do while (j > g)
          if (.not. less(t, obord(j-g))) exit
          obord(j) = obord(j-g); j = j - g
        end do
        obord(j) = t
      end do
      g = g/2
    end do
  contains
    pure logical function less(a, b)                       ! a is drawn before b
      integer, intent(in) :: a, b
      if (ob(a)%d /= ob(b)%d) then; less = ob(a)%d > ob(b)%d; else; less = a < b; end if
    end function less
  end subroutine sort_objects
  ! the color of a pixel of an object, or -1
  pure integer function objpix(k, row, col0)
    type(look_t), intent(in) :: k
    integer, intent(in) :: row, col0
    integer :: c, col
    col = col0; if (k%flip) col = k%p%w - 1 - col0
    c = k%p%px(row, col)
    if (c < 0) then; objpix = -1; return; end if
    if (k%share > 0) then
      if (k%p%rk(row, col) < k%share) then; objpix = k%p%pt(c, 1); return; end if
    end if
    objpix = k%t(c)
  end function objpix
  ! ------------------------------------------------------------------ shapes of the floors
  subroutine make_polys()
    integer, parameter :: MV1 = 200
    real(real64) :: x(MV1), y(MV1), x1, x2, y1, y2
    if (polyserial == mapserial) return
    polyserial = mapserial
    if (allocated(polfirst)) deallocate (polfirst, poln, polx, poly)
    allocate (polfirst(0:nss-1), poln(0:nss-1), polx(nss*12 + 4*nsg + 1000), poly(nss*12 + 4*nsg + 1000)); npol = 0; polfirst = 1; poln = 0
    x1 = minval(ln(0:nln-1)%left)/65536.0_real64 - 64; x2 = maxval(ln(0:nln-1)%right)/65536.0_real64 + 64
    y1 = minval(ln(0:nln-1)%bottom)/65536.0_real64 - 64; y2 = maxval(ln(0:nln-1)%top)/65536.0_real64 + 64
    x(1:4) = [x1, x1, x2, x2]; y(1:4) = [y1, y2, y2, y1]
    if (nnd == 0) then; call leaf(0, 4, x, y); else; call cut(nnd - 1, 4, x, y); end if
  contains
    recursive subroutine cut(nn, n, xx, yy)
      integer, intent(in) :: nn, n
      real(real64), intent(in) :: xx(MV1), yy(MV1)
      real(real64) :: a(MV1), b(MV1)
      integer :: s, k
      if (iand(nn, 32768) /= 0) then; call leaf(iand(nn, 32767), n, xx, yy); return; end if
      do s = 0, 1
        call clip(n, xx, yy, nd(nn)%x/65536.0_real64, nd(nn)%y/65536.0_real64, nd(nn)%dx/65536.0_real64, nd(nn)%dy/65536.0_real64, s == 0, k, a, b)
        if (k >= 3) call cut(nd(nn)%ch(s), k, a, b)
      end do
    end subroutine cut
    subroutine leaf(i, n0, xx, yy)
      integer, intent(in) :: i, n0
      real(real64), intent(in) :: xx(MV1), yy(MV1)
      real(real64) :: a(MV1), b(MV1), c(MV1), d(MV1)
      integer :: g, n, k, l
      a = xx; b = yy; n = n0
      do g = ss(i)%first, ss(i)%first + ss(i)%n - 1
        l = sg(g)%line
        if (sg(g)%side == 0) then
          call clip(n, a, b, ln(l)%x1/65536.0_real64, ln(l)%y1/65536.0_real64, ln(l)%dx/65536.0_real64, ln(l)%dy/65536.0_real64, .true., k, c, d)
        else
          call clip(n, a, b, ln(l)%x1/65536.0_real64, ln(l)%y1/65536.0_real64, ln(l)%dx/65536.0_real64, ln(l)%dy/65536.0_real64, .false., k, c, d)
        end if
        n = k; a = c; b = d; if (n < 3) return
      end do
      if (npol + n > size(polx)) return
      polfirst(i) = npol + 1; poln(i) = n; polx(npol+1:npol+n) = a(1:n); poly(npol+1:npol+n) = b(1:n); npol = npol + n
    end subroutine leaf
    subroutine clip(n, xx, yy, lx, ly, dx, dy, right, k, a, b)
      integer, intent(in) :: n
      real(real64), intent(in) :: xx(MV1), yy(MV1), lx, ly, dx, dy
      logical, intent(in) :: right
      integer, intent(out) :: k
      real(real64), intent(out) :: a(MV1), b(MV1)
      real(real64) :: c1, c2, t
      integer :: i, j
      k = 0; a = 0; b = 0
      do i = 1, n
        j = mod(i, n) + 1
        c1 = dx*(yy(i) - ly) - dy*(xx(i) - lx); c2 = dx*(yy(j) - ly) - dy*(xx(j) - lx)
        if (.not. right) then; c1 = -c1; c2 = -c2; end if
        if (c1 <= 0 .and. k < MV1) then; k = k + 1; a(k) = xx(i); b(k) = yy(i); end if
        if ((c1 < 0 .and. c2 > 0) .or. (c1 > 0 .and. c2 < 0)) then
          t = c1/(c1 - c2); if (k < MV1) then; k = k + 1; a(k) = xx(i) + t*(xx(j) - xx(i)); b(k) = yy(i) + t*(yy(j) - yy(i)); end if
        end if
      end do
    end subroutine clip
  end subroutine make_polys
end module m_scene
