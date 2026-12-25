! Fixed-point numbers, angles, random numbers, command line, fatal errors (chapters 00, 01, 02).
module m_base
  use iso_fortran_env, only: int8, int16, int32, int64, real32, real64, error_unit, output_unit
  use m_tab
  implicit none
  public
  integer, parameter :: FU = 65536                         ! one unit
  integer, parameter :: MAXINT = 2147483647, MININT = -2147483647-1
  integer, parameter :: ANG45 = int(z'20000000'), ANG90 = int(z'40000000'), ANG180 = int(z'80000000'), ANG270 = int(z'C0000000')
  integer(int64), parameter :: M32 = int(z'FFFFFFFF', int64)
  integer :: prnd = 0, mrnd = 0                            ! positions of the game and the display sequence
  character(len=512), allocatable :: args(:)
  integer :: nargs = 0
  abstract interface
    subroutine hook(); end subroutine hook
  end interface
  procedure(hook), pointer :: on_fatal => null()           ! writes a recording that is being made
contains
  pure integer function fmul(a, b)
    integer, intent(in) :: a, b
    fmul = int(shifta(int(a, int64)*int(b, int64), 16))
  end function fmul
  pure integer function fdiv(a, b)
    integer, intent(in) :: a, b
    if (shifta(abs(a), 14) >= abs(b)) then
      fdiv = merge(MININT, MAXINT, ieor(a, b) < 0)
    else
      fdiv = int((int(a, int64)*65536_int64)/int(b, int64))
    end if
  end function fdiv
  pure integer function asr(a, n)                          ! shift right, rounding down
    integer, intent(in) :: a, n
    asr = shifta(a, n)
  end function asr
  pure integer function lsr(a, n)                          ! shift right, unsigned
    integer, intent(in) :: a, n
    lsr = shiftr(a, n)
  end function lsr
  pure logical function ult(a, b)                          ! unsigned a < b
    integer, intent(in) :: a, b
    ult = ieor(a, MININT) < ieor(b, MININT)
  end function ult
  pure logical function ugt(a, b)
    integer, intent(in) :: a, b
    ugt = ieor(a, MININT) > ieor(b, MININT)
  end function ugt
  pure integer(int64) function u64(a)
    integer, intent(in) :: a
    u64 = iand(int(a, int64), M32)
  end function u64
  pure integer function fsin(ang)
    integer, intent(in) :: ang
    fsin = sintab(shiftr(ang, 19))
  end function fsin
  pure integer function fcos(ang)
    integer, intent(in) :: ang
    fcos = sintab(shiftr(ang, 19) + 2048)
  end function fcos
  pure integer function slopediv(num, den)
    integer, intent(in) :: num, den
    integer(int64) :: r
    if (ult(den, 512)) then
      slopediv = 2048
    else
      r = u64(num*8)/(u64(den)/256)
      slopediv = int(min(r, 2048_int64))
    end if
  end function slopediv
  ! the angle from point 1 to point 2
  pure integer function pt2ang(x1, y1, x2, y2)
    integer, intent(in) :: x1, y1, x2, y2
    integer :: x, y, ax, ay
    x = x2 - x1; y = y2 - y1
    pt2ang = 0
    if (x == 0 .and. y == 0) return
    if (x >= 0) then
      ax = x
      if (y >= 0) then
        if (ax > y) then; pt2ang = atantab(slopediv(y, ax)); else; pt2ang = ANG90 - 1 - atantab(slopediv(ax, y)); end if
      else
        ay = -y
        if (ax > ay) then; pt2ang = -atantab(slopediv(ay, ax)); else; pt2ang = ANG270 + atantab(slopediv(ax, ay)); end if
      end if
    else
      ax = -x
      if (y >= 0) then
        if (ax > y) then; pt2ang = ANG180 - 1 - atantab(slopediv(y, ax)); else; pt2ang = ANG90 + atantab(slopediv(ax, y)); end if
      else
        ay = -y
        if (ax > ay) then; pt2ang = ANG180 + atantab(slopediv(ay, ax)); else; pt2ang = ANG270 - 1 - atantab(slopediv(ax, ay)); end if
      end if
    end if
  end function pt2ang
  pure integer function adist(dx, dy)                      ! the approximate distance
    integer, intent(in) :: dx, dy
    integer :: a, b
    a = abs(dx); b = abs(dy)
    if (a < b) then; adist = a + b - shifta(a, 1); else; adist = a + b - shifta(b, 1); end if
  end function adist
  integer function p_rnd()
    prnd = iand(prnd + 1, 255); p_rnd = rndtab(prnd)
  end function p_rnd
  integer function m_rnd()
    mrnd = iand(mrnd + 1, 255); m_rnd = rndtab(mrnd)
  end function m_rnd
  integer function spread(n)                               ! (first draw - second draw) * 2^n
    integer, intent(in) :: n
    integer :: a, b
    a = p_rnd(); b = p_rnd(); spread = shiftl(a - b, n)
  end function spread
  subroutine fatal(msg)
    character(len=*), intent(in) :: msg
    logical, save :: busy = .false.
    flush (output_unit)
    write (error_unit, '(a)') 'doom-fortran: '//trim(msg)
    flush (error_unit)
    if (.not. busy) then
      busy = .true.
      if (associated(on_fatal)) call on_fatal()
    end if
    call exit(1)
  end subroutine fatal
  pure function upper(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i, c
    do i = 1, len(s)
      c = iachar(s(i:i)); if (c >= 97 .and. c <= 122) c = c - 32
      r(i:i) = achar(c)
    end do
  end function upper
  pure function lower(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i, c
    do i = 1, len(s)
      c = iachar(s(i:i)); if (c >= 65 .and. c <= 90) c = c + 32
      r(i:i) = achar(c)
    end do
  end function lower
  pure function itoa(n) result(r)
    integer, intent(in) :: n
    character(len=:), allocatable :: r
    character(len=16) :: b
    write (b, '(i0)') n; r = trim(b)
  end function itoa
  ! reads a whole number: white space, an optional sign, digits; stops at the first other character
  pure integer function atoi(s)
    character(len=*), intent(in) :: s
    integer :: i
    logical :: neg
    atoi = 0; neg = .false.; i = 1
    do while (i <= len(s))
      if (s(i:i) /= ' ' .and. s(i:i) /= achar(9)) exit
      i = i + 1
    end do
    if (i <= len(s)) then
      if (s(i:i) == '-' .or. s(i:i) == '+') then; neg = s(i:i) == '-'; i = i + 1; end if
    end if
    do while (i <= len(s))
      if (s(i:i) < '0' .or. s(i:i) > '9') exit
      atoi = atoi*10 + iachar(s(i:i)) - 48; i = i + 1
    end do
    if (neg) atoi = -atoi
  end function atoi
  ! ---------------------------------------------------------------- command line
  subroutine read_args()
    integer :: i, n, l
    character(len=512) :: a
    allocate (args(0:2000)); args = ''
    n = command_argument_count(); nargs = 0
    i = 1
    do while (i <= n)
      call get_command_argument(i, a, l)
      if (a(1:1) == '@' .and. l > 1) then
        call response(a(2:))
      else if (lower(trim(a)) == '-response' .and. i < n) then
        i = i + 1; call get_command_argument(i, a); call response(a)
      else
        nargs = nargs + 1; args(nargs) = a
      end if
      i = i + 1
    end do
  end subroutine read_args
  subroutine response(f)
    character(len=*), intent(in) :: f
    integer :: u, ios, sz, k, l
    character(len=1) :: c
    character(len=512) :: w
    logical :: quote, inword
    open (newunit=u, file=trim(f), access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) call fatal('No such response file: '//trim(f))
    inquire (u, size=sz)
    w = ''; l = 0; quote = .false.; inword = .false.
    do k = 1, sz
      read (u, iostat=ios) c
      if (ios /= 0) exit
      if (quote) then
        if (c == '"') then; quote = .false.; call put(); else; call add(); end if
      else if (iachar(c) <= 32) then
        if (inword) call put()
      else if (c == '"' .and. .not. inword) then
        quote = .true.; inword = .true.
      else
        inword = .true.; call add()
      end if
    end do
    close (u)
    if (quote) call fatal('Quotes unclosed in response file')
    if (inword) call put()
  contains
    subroutine add()
      if (l < 512) then; l = l + 1; w(l:l) = c; end if
    end subroutine add
    subroutine put()
      if (nargs >= 99) call fatal('Too many arguments in the response file')
      nargs = nargs + 1; args(nargs) = w; w = ''; l = 0; inword = .false.
    end subroutine put
  end subroutine response
  integer function parm(name)                              ! place of an option, or 0
    character(len=*), intent(in) :: name
    integer :: i
    parm = 0
    do i = 1, nargs
      if (lower(trim(args(i))) == name) then; parm = i; return; end if
    end do
  end function parm
  integer function parmv(name, n)                          ! the same, but n values must follow
    character(len=*), intent(in) :: name
    integer, intent(in), optional :: n
    integer :: k
    k = 1; if (present(n)) k = n
    parmv = parm(name)
    if (parmv + k > nargs) parmv = 0
  end function parmv
  integer function txt(key)                                ! number of a text
    character(len=*), intent(in) :: key
    do txt = 1, NUMTX
      if (tx_key(txt) == key) return
    end do
    do txt = 1, NUMTX
      if (tx_patch(txt) == key) return
    end do
    call fatal('unknown text '//key)
  end function txt
  function text(key) result(r)
    character(len=*), intent(in) :: key
    character(len=:), allocatable :: r
    integer :: i
    i = txt(key); r = tx_text(i)(1:tx_len(i))
  end function text
end module m_base
