! Fixed-point math, angles, tables and the two random sequences (spec chapter 02).
module m_fixed
  use iso_fortran_env, only: int8, int16, int32, int64
  use gen_tables
  implicit none
  integer(int32), parameter :: FRACBITS = 16, FRACUNIT = 65536
  integer(int32), parameter :: ANG45 = int(z'20000000', int32), ANG90 = int(z'40000000', int32)
  integer(int32), parameter :: ANG180 = int(z'80000000', int32), ANG270 = int(z'C0000000', int32)
  integer(int32), parameter :: ANGLETOFINESHIFT = 19, FINEMASK = 8191, FINEANGLES = 8192
  integer(int32), parameter :: MAXINT = huge(0_int32), MININT = -huge(0_int32) - 1
  integer(int32), parameter :: SLOPERANGE = 2048
  ! finesine(0:10239), finecosine(i) = finesine(i+2048), finetangent(0:4095), tantoangle(0:2048)
  ! A single array holds tangent then sine, so reads past the end of one table land in the next.
  integer(int32) :: tantab(0:4095+10240)
  integer(int32) :: tantoangle(0:2048)
  integer :: rndindex = 0, prndindex = 0
contains
  subroutine init_tables()
    tantab(0:4095) = TAN_DATA
    tantab(4096:4096+10239) = SINE_DATA
    tantoangle = ATAN_DATA
  end subroutine

  pure integer(int32) function finesine(i)
    integer, intent(in) :: i
    finesine = tantab(4096 + i)
  end function
  pure integer(int32) function finecosine(i)
    integer, intent(in) :: i
    finecosine = tantab(4096 + 2048 + i)
  end function
  pure integer(int32) function finetangent(i)
    integer, intent(in) :: i
    finetangent = tantab(i)
  end function

  pure integer(int32) function wrap32(v)
    integer(int64), intent(in) :: v
    wrap32 = int(v, int32)
  end function

  pure integer(int32) function fmul(a, b)
    integer(int32), intent(in) :: a, b
    fmul = int(shifta(int(a, int64) * int(b, int64), 16), int32)
  end function

  pure integer(int32) function fdiv(a, b)
    integer(int32), intent(in) :: a, b
    integer(int64) :: q
    if (shifta(iabs32(a), 14) >= iabs32(b)) then
      if (ieor(a, b) < 0) then
        fdiv = MININT
      else
        fdiv = MAXINT
      end if
    else
      q = (int(a, int64) * 65536_int64) / int(b, int64)
      fdiv = int(q, int32)
    end if
  end function

  pure integer(int32) function iabs32(a)
    integer(int32), intent(in) :: a
    if (a < 0) then
      iabs32 = -a       ! wraps for MININT
    else
      iabs32 = a
    end if
  end function

  ! unsigned value of a 32-bit pattern
  pure integer(int64) function u32(a)
    integer(int32), intent(in) :: a
    u32 = iand(int(a, int64), 4294967295_int64)
  end function

  ! table index of an angle
  pure integer function fineidx(a)
    integer(int32), intent(in) :: a
    fineidx = int(shiftr(a, ANGLETOFINESHIFT))
  end function

  ! unsigned comparisons
  pure logical function ult(a, b)
    integer(int32), intent(in) :: a, b
    ult = u32(a) < u32(b)
  end function
  pure logical function ugt(a, b)
    integer(int32), intent(in) :: a, b
    ugt = u32(a) > u32(b)
  end function

  pure integer(int32) function slopediv(num, den)
    integer(int32), intent(in) :: num, den
    integer(int64) :: ans
    if (u32(den) < 512_int64) then
      slopediv = SLOPERANGE
    else
      ans = shiftl(u32(num), 3) ! num << 3, kept to 32 bits below
      ans = iand(ans, 4294967295_int64) / shiftr(u32(den), 8)
      if (ans <= SLOPERANGE) then
        slopediv = int(ans, int32)
      else
        slopediv = SLOPERANGE
      end if
    end if
  end function

  ! angle from (x1,y1) to (x2,y2)
  pure integer(int32) function point_to_angle2(x1, y1, x2, y2)
    integer(int32), intent(in) :: x1, y1, x2, y2
    integer(int32) :: x, y
    x = x2 - x1
    y = y2 - y1
    if (x == 0 .and. y == 0) then
      point_to_angle2 = 0
      return
    end if
    if (x >= 0) then
      if (y >= 0) then
        if (x > y) then
          point_to_angle2 = tantoangle(slopediv(y, x))
        else
          point_to_angle2 = ANG90 - 1 - tantoangle(slopediv(x, y))
        end if
      else
        y = -y
        if (x > y) then
          point_to_angle2 = -tantoangle(slopediv(y, x))
        else
          point_to_angle2 = ANG270 + tantoangle(slopediv(x, y))
        end if
      end if
    else
      x = -x
      if (y >= 0) then
        if (x > y) then
          point_to_angle2 = ANG180 - 1 - tantoangle(slopediv(y, x))
        else
          point_to_angle2 = ANG90 + tantoangle(slopediv(x, y))
        end if
      else
        y = -y
        if (x > y) then
          point_to_angle2 = ANG180 + tantoangle(slopediv(y, x))
        else
          point_to_angle2 = ANG270 - 1 - tantoangle(slopediv(x, y))
        end if
      end if
    end if
  end function

  pure integer(int32) function approx_distance(dx0, dy0)
    integer(int32), intent(in) :: dx0, dy0
    integer(int32) :: dx, dy
    dx = iabs32(dx0); dy = iabs32(dy0)
    if (dx < dy) then
      approx_distance = dx + dy - shifta(dx, 1)
    else
      approx_distance = dx + dy - shifta(dy, 1)
    end if
  end function

  integer function p_random()
    prndindex = iand(prndindex + 1, 255)
    p_random = RND_DATA(prndindex + 1)
  end function
  integer function m_random()
    rndindex = iand(rndindex + 1, 255)
    m_random = RND_DATA(rndindex + 1)
  end function
  subroutine clear_random()
    rndindex = 0; prndindex = 0
  end subroutine

  ! spread n: (first - second) * 2^n
  integer(int32) function p_spread(n)
    integer, intent(in) :: n
    integer :: a, b
    a = p_random(); b = p_random()
    p_spread = shiftl(int(a - b, int32), n)
  end function

  ! signed 16-bit from two bytes
  pure integer(int32) function s16(v)
    integer(int32), intent(in) :: v
    s16 = iand(v, 65535)
    if (s16 >= 32768) s16 = s16 - 65536
  end function
end module m_fixed
