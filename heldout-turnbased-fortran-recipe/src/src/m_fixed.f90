! Chapter 02: fixed-point math, angles, distance, random numbers.
! All game numbers are int32 with wraparound (-fwrapv). Angles are int32 bit patterns of unsigned 32-bit numbers.
module m_fixed
  use iso_fortran_env, only: int8, int16, int32, int64
  use gen_tables, only: finesine, finetangent, tantoangle, rndtable
  implicit none
  public

  integer(int32), parameter :: MAXINT = 2147483647_int32
  integer(int32), parameter :: MININT = -2147483647_int32 - 1_int32
  integer(int32), parameter :: FRACBITS = 16
  integer(int32), parameter :: FRACUNIT = 65536

  ! angles (02 sec. 4), as wrapped int32 bit patterns
  integer(int32), parameter :: ANG45 = int(z'20000000', int32)
  integer(int32), parameter :: ANG90 = int(z'40000000', int32)
  integer(int32), parameter :: ANG180 = MININT                 ! 0x80000000
  integer(int32), parameter :: ANG270 = -1073741824_int32      ! 0xC0000000
  integer(int32), parameter :: ANG1 = ANG45 / 45               ! used by some rules; 0x00B60B60
  integer(int32), parameter :: ANGLETOFINESHIFT = 19
  integer(int32), parameter :: FINEANGLES = 8192
  integer(int32), parameter :: FINEMASK = FINEANGLES - 1
  integer(int32), parameter :: SLOPERANGE = 2048
  integer(int32), parameter :: SLOPEBITS = 11
  integer(int32), parameter :: DBITS = FRACBITS - SLOPEBITS

  ! random sequence positions (02 sec. 9)
  integer(int32) :: prndindex = 0   ! game sequence
  integer(int32) :: rndindex = 0    ! display sequence

contains

  !> keep the lowest 32 bits of a 64-bit number, as signed int32
  pure elemental function wrap32(v) result(r)
    integer(int64), intent(in) :: v
    integer(int32) :: r
    integer(int64) :: t
    t = iand(v, int(z'FFFFFFFF', int64))
    if (t >= 2147483648_int64) t = t - 4294967296_int64
    r = int(t, int32)
  end function wrap32

  !> unsigned value (0..2^32-1) of an int32 bit pattern
  pure elemental function u32(a) result(r)
    integer(int32), intent(in) :: a
    integer(int64) :: r
    r = iand(int(a, int64), int(z'FFFFFFFF', int64))
  end function u32

  !> unsigned a < b
  pure elemental logical function ult(a, b)
    integer(int32), intent(in) :: a, b
    ult = ieor(a, MININT) < ieor(b, MININT)
  end function ult

  !> unsigned a > b
  pure elemental logical function ugt(a, b)
    integer(int32), intent(in) :: a, b
    ugt = ieor(a, MININT) > ieor(b, MININT)
  end function ugt

  !> unsigned a <= b
  pure elemental logical function ule(a, b)
    integer(int32), intent(in) :: a, b
    ule = ieor(a, MININT) <= ieor(b, MININT)
  end function ule

  !> unsigned a >= b
  pure elemental logical function uge(a, b)
    integer(int32), intent(in) :: a, b
    uge = ieor(a, MININT) >= ieor(b, MININT)
  end function uge

  !> unsigned compare: -1 if a<b, 0 if equal, 1 if a>b
  pure elemental integer(int32) function ucmp(a, b)
    integer(int32), intent(in) :: a, b
    if (a == b) then
      ucmp = 0
    else if (ult(a, b)) then
      ucmp = -1
    else
      ucmp = 1
    end if
  end function ucmp

  !> unsigned division a / b of 32-bit patterns (b /= 0)
  pure elemental integer(int32) function udiv(a, b)
    integer(int32), intent(in) :: a, b
    udiv = wrap32(u32(a) / u32(b))
  end function udiv

  !> "size" of a number (02 sec. 1): abs with abs(MININT) = MININT
  pure elemental integer(int32) function iabs32(a)
    integer(int32), intent(in) :: a
    if (a < 0) then
      iabs32 = wrap32(-int(a, int64))
    else
      iabs32 = a
    end if
  end function iabs32

  !> halving / shift right, rounding down (arithmetic shift)
  pure elemental integer(int32) function sar(a, n)
    integer(int32), intent(in) :: a, n
    sar = shifta(a, n)
  end function sar

  !> logical shift right (for unsigned values such as angles)
  pure elemental integer(int32) function shr(a, n)
    integer(int32), intent(in) :: a, n
    shr = shiftr(a, n)
  end function shr

  !> shift left with wraparound
  pure elemental integer(int32) function shl(a, n)
    integer(int32), intent(in) :: a, n
    shl = shiftl(a, n)
  end function shl

  !> 02 sec. 2: a * b / 65536 rounded down, lowest 32 bits
  pure elemental integer(int32) function fixedmul(a, b)
    integer(int32), intent(in) :: a, b
    fixedmul = wrap32(shifta(int(a, int64) * int(b, int64), 16))
  end function fixedmul

  !> 02 sec. 3: fixed-point division with the overflow rule. a = MININT, b = 0 is a fatal error.
  integer(int32) function fixeddiv(a, b)
    integer(int32), intent(in) :: a, b
    if (shifta(iabs32(a), 14) >= iabs32(b)) then
      if (ieor(a, b) < 0) then
        fixeddiv = MININT
      else
        fixeddiv = MAXINT
      end if
    else
      if (b == 0) then
        write (0, '(a)') 'FixedDiv: divide by zero'
        call exit(1)
      end if
      fixeddiv = wrap32((int(a, int64) * 65536_int64) / int(b, int64))
    end if
  end function fixeddiv

  !> table index of an angle (0..8191)
  pure elemental integer(int32) function fineidx(angle)
    integer(int32), intent(in) :: angle
    fineidx = shiftr(angle, ANGLETOFINESHIFT)
  end function fineidx

  !> sine entry for an angle
  pure elemental integer(int32) function fsin(angle)
    integer(int32), intent(in) :: angle
    fsin = finesine(shiftr(angle, ANGLETOFINESHIFT))
  end function fsin

  !> cosine entry for an angle
  pure elemental integer(int32) function fcos(angle)
    integer(int32), intent(in) :: angle
    fcos = finesine(shiftr(angle, ANGLETOFINESHIFT) + 2048)
  end function fcos

  !> cosine table entry by index 0..8191
  pure elemental integer(int32) function finecosine(i)
    integer(int32), intent(in) :: i
    finecosine = finesine(i + 2048)
  end function finecosine

  !> sine entry with the "read before the start" rule (02 sec. 4): index -k is tangent entry 4096-k
  pure elemental integer(int32) function finesine_x(i)
    integer(int32), intent(in) :: i
    if (i >= 0 .and. i <= 10239) then
      finesine_x = finesine(i)
    else if (i < 0 .and. i >= -4096) then
      finesine_x = finetangent(4096 + i)
    else
      finesine_x = 0
    end if
  end function finesine_x

  !> tangent entry with the "read past the end" rule (02 sec. 4): index 4096+k is sine entry k
  pure elemental integer(int32) function finetangent_x(i)
    integer(int32), intent(in) :: i
    if (i >= 0 .and. i <= 4095) then
      finetangent_x = finetangent(i)
    else if (i >= 4096 .and. i <= 4096 + 10239) then
      finetangent_x = finesine(i - 4096)
    else
      finetangent_x = 0
    end if
  end function finetangent_x

  !> x/y component of length along an angle (00 sec. 2 "along an angle")
  pure elemental integer(int32) function along_x(len, angle)
    integer(int32), intent(in) :: len, angle
    along_x = fixedmul(len, fcos(angle))
  end function along_x

  pure elemental integer(int32) function along_y(len, angle)
    integer(int32), intent(in) :: len, angle
    along_y = fixedmul(len, fsin(angle))
  end function along_y

  !> 02 sec. 5 partial angle index: num, den taken as unsigned
  pure elemental integer(int32) function slopediv(num, den)
    integer(int32), intent(in) :: num, den
    integer(int64) :: un, ud, ans
    un = u32(num)
    ud = u32(den)
    if (ud < 512) then
      slopediv = SLOPERANGE
      return
    end if
    un = iand(un * 8_int64, int(z'FFFFFFFF', int64))   ! shorter side * 8 keeps 32 bits
    ans = un / (ud / 256_int64)
    if (ans <= SLOPERANGE) then
      slopediv = int(ans, int32)
    else
      slopediv = SLOPERANGE
    end if
  end function slopediv

  !> 02 sec. 5: angle from (x1,y1) to (x2,y2)
  pure integer(int32) function point_to_angle(x1, y1, x2, y2) result(ang)
    integer(int32), intent(in) :: x1, y1, x2, y2
    integer(int32) :: x, y
    x = x2 - x1
    y = y2 - y1
    if (x == 0 .and. y == 0) then
      ang = 0
      return
    end if
    if (x >= 0) then
      if (y >= 0) then
        if (x > y) then
          ang = tantoangle(slopediv(y, x))
        else
          ang = ANG90 - 1 - tantoangle(slopediv(x, y))
        end if
      else
        y = -y
        if (x > y) then
          ang = -tantoangle(slopediv(y, x))
        else
          ang = ANG270 + tantoangle(slopediv(x, y))
        end if
      end if
    else
      x = -x
      if (y >= 0) then
        if (x > y) then
          ang = ANG180 - 1 - tantoangle(slopediv(y, x))
        else
          ang = ANG90 + tantoangle(slopediv(x, y))
        end if
      else
        y = -y
        if (x > y) then
          ang = ANG180 + tantoangle(slopediv(y, x))
        else
          ang = ANG270 - 1 - tantoangle(slopediv(x, y))
        end if
      end if
    end if
  end function point_to_angle

  !> 02 sec. 6: approximate distance of a difference dx, dy
  pure elemental integer(int32) function approx_distance(dx, dy)
    integer(int32), intent(in) :: dx, dy
    integer(int32) :: ax, ay
    ax = iabs32(dx)
    ay = iabs32(dy)
    if (ax < ay) then
      approx_distance = ax + ay - shifta(ax, 1)
    else
      approx_distance = ax + ay - shifta(ay, 1)
    end if
  end function approx_distance

  !> 02 sec. 7: distance for drawing walls, from (vx,vy) (the eye) to (x,y)
  integer(int32) function point_to_dist(vx, vy, x, y)
    integer(int32), intent(in) :: vx, vy, x, y
    integer(int32) :: dx, dy, t, idx, ang
    dx = iabs32(x - vx)
    dy = iabs32(y - vy)
    if (dx == 0 .and. dy == 0) then
      point_to_dist = 0
      return
    end if
    if (dy > dx) then
      t = dx; dx = dy; dy = t
    end if
    idx = shifta(fixeddiv(dy, dx), DBITS)
    if (idx < 0 .or. idx > 2048) idx = max(0, min(2048, idx))   ! only reachable with MININT sizes (undefined)
    ang = tantoangle(idx) + ANG90
    point_to_dist = fixeddiv(dx, finesine(shiftr(ang, ANGLETOFINESHIFT)))
  end function point_to_dist

  ! ---------------- random numbers (02 sec. 9)

  !> one draw of the game sequence (0..255)
  integer(int32) function p_random()
    prndindex = iand(prndindex + 1, 255)
    p_random = rndtable(prndindex)
  end function p_random

  !> one draw of the display sequence (0..255)
  integer(int32) function m_random()
    rndindex = iand(rndindex + 1, 255)
    m_random = rndtable(rndindex)
  end function m_random

  !> two draws, first minus second (-255..255). Never write p_random()-p_random() in one expression!
  integer(int32) function p_subrandom()
    integer(int32) :: r1, r2
    r1 = p_random()
    r2 = p_random()
    p_subrandom = r1 - r2
  end function p_subrandom

  !> both sequences back to their start
  subroutine m_clearrandom()
    prndindex = 0
    rndindex = 0
  end subroutine m_clearrandom

end module m_fixed
