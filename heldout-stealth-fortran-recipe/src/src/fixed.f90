! Fixed-point and 32-bit integer helpers (chapter 02).
! The whole program is compiled with -fwrapv, so default integer (32-bit)
! arithmetic wraps like the original. 64-bit is used only where a rule asks.
module fixed
  use iso_fortran_env, only: int8, int16, int32, int64
  implicit none
  integer, parameter :: FRACBITS = 16
  integer, parameter :: FRACUNIT = 65536
  integer, parameter :: MAXINT = 2147483647
  integer, parameter :: MININT = -2147483647 - 1
  integer, parameter :: ANG45 = 536870912
  integer, parameter :: ANG90 = 1073741824
  integer, parameter :: ANG180 = -2147483647 - 1
  integer, parameter :: ANG270 = -1073741824
  integer, parameter :: ANGLETOFINESHIFT = 19
  integer, parameter :: FINEANGLES = 8192
  integer, parameter :: FINEMASK = 8191
  integer, parameter :: SLOPERANGE = 2048
contains

  pure elemental integer function wrap32(x)
    integer(int64), intent(in) :: x
    integer(int64) :: y
    y = iand(x, 4294967295_int64)
    if (y >= 2147483648_int64) y = y - 4294967296_int64
    wrap32 = int(y, int32)
  end function

  ! unsigned 32-bit value as int64
  pure elemental integer(int64) function u32(x)
    integer, intent(in) :: x
    u32 = iand(int(x, int64), 4294967295_int64)
  end function

  ! unsigned comparisons
  pure elemental logical function ult(a, b)
    integer, intent(in) :: a, b
    ult = ieor(a, ANG180) < ieor(b, ANG180)
  end function
  pure elemental logical function ugt(a, b)
    integer, intent(in) :: a, b
    ugt = ieor(a, ANG180) > ieor(b, ANG180)
  end function
  pure elemental logical function ule(a, b)
    integer, intent(in) :: a, b
    ule = ieor(a, ANG180) <= ieor(b, ANG180)
  end function
  pure elemental logical function uge(a, b)
    integer, intent(in) :: a, b
    uge = ieor(a, ANG180) >= ieor(b, ANG180)
  end function

  pure elemental integer function fixmul(a, b)
    integer, intent(in) :: a, b
    fixmul = wrap32(shifta(int(a, int64) * int(b, int64), 16))
  end function

  pure elemental integer function fixdiv(a, b)
    integer, intent(in) :: a, b
    integer :: aa, ab
    aa = abs(a); ab = abs(b)       ! abs(MININT) stays MININT under wrap
    if (shifta(aa, 14) >= ab) then
      if (ieor(a, b) < 0) then
        fixdiv = MININT
      else
        fixdiv = MAXINT
      end if
    else
      ! b /= 0 here except when a is MININT (fatal error case in the spec)
      if (b == 0) then
        fixdiv = MAXINT
      else
        fixdiv = wrap32((int(a, int64) * 65536_int64) / int(b, int64))
      end if
    end if
  end function

  ! floor division by a power of two (arithmetic shift) for raw values
  pure elemental integer function fdiv(a, n)
    integer, intent(in) :: a, n
    integer :: q
    q = a / n
    if (mod(a, n) /= 0 .and. (a < 0 .neqv. n < 0)) q = q - 1
    fdiv = q
  end function

  pure elemental integer function finesine_idx(angle)
    integer, intent(in) :: angle
    finesine_idx = ishft(angle, -ANGLETOFINESHIFT)
  end function

  ! signed 16-bit wrap
  pure elemental integer function wrap16(x)
    integer, intent(in) :: x
    integer :: y
    y = iand(x, 65535)
    if (y >= 32768) y = y - 65536
    wrap16 = y
  end function

  pure elemental integer function wrap8(x)
    integer, intent(in) :: x
    integer :: y
    y = iand(x, 255)
    if (y >= 128) y = y - 256
    wrap8 = y
  end function
end module fixed
