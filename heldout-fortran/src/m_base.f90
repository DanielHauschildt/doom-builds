! Fixed-point math, angles, RNG, bounding boxes (spec chapter 02)
module m_base
  use m_tables
  use iso_fortran_env, only: int8, int16, int64, error_unit, output_unit
  implicit none
  integer, parameter :: FRACBITS = 16, FRACUNIT = 65536
  integer, parameter :: MAXINT = 2147483647, MININT = -2147483647-1
  integer, parameter :: ANG45 = int(z'20000000'), ANG90 = int(z'40000000')
  integer, parameter :: ANG180 = MININT, ANG270 = int(z'C0000000')
  integer, parameter :: BOXTOP = 0, BOXBOTTOM = 1, BOXLEFT = 2, BOXRIGHT = 3
  integer, save :: prndindex = 0, rndindex = 0
contains
  subroutine I_Error(msg)
    character(len=*), intent(in) :: msg
    flush(output_unit)
    write(error_unit, '(a)') 'Error: '//trim(msg)
    stop 1, quiet=.true.
  end subroutine

  pure integer function FixedMul(a, b)
    integer, intent(in) :: a, b
    FixedMul = int(shifta(int(a, int64)*int(b, int64), 16))
  end function

  integer function FixedDiv(a, b)
    integer, intent(in) :: a, b
    if (shifta(abs(a), 14) >= abs(b)) then
      if (ieor(a, b) < 0) then
        FixedDiv = MININT
      else
        FixedDiv = MAXINT
      end if
      return
    end if
    if (b == 0) call I_Error('FixedDiv: divide by zero')
    FixedDiv = int((int(a, int64)*65536_int64)/int(b, int64))
  end function

  pure integer function SlopeDiv(num, den)
    integer, intent(in) :: num, den
    integer(int64) :: ans
    if (blt(den, 512)) then
      SlopeDiv = 2048
      return
    end if
    ans = iand(int(shiftl(num, 3), int64), int(z'FFFFFFFF', int64)) / int(shiftr(den, 8), int64)
    SlopeDiv = int(min(ans, 2048_int64))
  end function

  ! R_PointToAngle2 as a pure function
  pure integer function PointToAngle2(x1, y1, x2, y2) result(r)
    integer, intent(in) :: x1, y1, x2, y2
    integer :: x, y
    x = x2 - x1; y = y2 - y1
    if (x == 0 .and. y == 0) then
      r = 0
      return
    end if
    if (x >= 0) then
      if (y >= 0) then
        if (x > y) then
          r = tantoangle(SlopeDiv(y, x))
        else
          r = ANG90 - 1 - tantoangle(SlopeDiv(x, y))
        end if
      else
        y = -y
        if (x > y) then
          r = -tantoangle(SlopeDiv(y, x))
        else
          r = ANG270 + tantoangle(SlopeDiv(x, y))
        end if
      end if
    else
      x = -x
      if (y >= 0) then
        if (x > y) then
          r = ANG180 - 1 - tantoangle(SlopeDiv(y, x))
        else
          r = ANG90 + tantoangle(SlopeDiv(x, y))
        end if
      else
        y = -y
        if (x > y) then
          r = ANG180 + tantoangle(SlopeDiv(y, x))
        else
          r = ANG270 - 1 - tantoangle(SlopeDiv(x, y))
        end if
      end if
    end if
  end function

  pure integer function finecos(a)
    integer, intent(in) :: a       ! fine angle 0..8191
    finecos = finesine(a + 2048)
  end function

  pure integer function AproxDistance(dxi, dyi)
    integer, intent(in) :: dxi, dyi
    integer :: dx, dy
    dx = abs(dxi); dy = abs(dyi)
    if (dx < dy) then
      AproxDistance = dx + dy - shifta(dx, 1)
    else
      AproxDistance = dx + dy - shifta(dy, 1)
    end if
  end function

  subroutine M_ClearBox(box)
    integer, intent(out) :: box(0:3)
    box(BOXTOP) = MININT; box(BOXRIGHT) = MININT
    box(BOXBOTTOM) = MAXINT; box(BOXLEFT) = MAXINT
  end subroutine

  subroutine M_AddToBox(box, x, y)
    integer, intent(inout) :: box(0:3)
    integer, intent(in) :: x, y
    if (x < box(BOXLEFT)) then
      box(BOXLEFT) = x
    else if (x > box(BOXRIGHT)) then
      box(BOXRIGHT) = x
    end if
    if (y < box(BOXBOTTOM)) then
      box(BOXBOTTOM) = y
    else if (y > box(BOXTOP)) then
      box(BOXTOP) = y
    end if
  end subroutine

  integer function P_Random()
    prndindex = iand(prndindex + 1, 255)
    P_Random = rndtable(prndindex)
  end function

  integer function P_SubRandom()      ! P_Random()-P_Random(), left operand first
    integer :: r1
    r1 = P_Random()
    P_SubRandom = r1 - P_Random()
  end function

  integer function M_Random()
    rndindex = iand(rndindex + 1, 255)
    M_Random = rndtable(rndindex)
  end function

  subroutine M_ClearRandom()
    rndindex = 0; prndindex = 0
  end subroutine

  pure function upper(s) result(u)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: u
    integer :: i, c
    do i = 1, len(s)
      c = iachar(s(i:i))
      if (c >= 97 .and. c <= 122) c = c - 32
      u(i:i) = achar(c)
    end do
  end function

  function itoa(i) result(s)
    integer, intent(in) :: i
    character(len=:), allocatable :: s
    character(len=12) :: b
    write(b, '(i0)') i
    s = trim(b)
  end function
end module m_base
