! Numbers, fixed-point arithmetic, angles, random sequences, command line, files.
module util
  use, intrinsic :: iso_fortran_env, only: int8, int64, error_unit
  use tables
  implicit none
  public
  integer, parameter :: i8 = int64, b1 = int8
  integer, parameter :: fracunit = 65536, maxint = 2147483647, minint = -2147483647-1
  integer, parameter :: ang45 = int(z'20000000'), ang90 = int(z'40000000')
  integer, parameter :: ang180 = minint, ang270 = -ang90
  integer :: playindex = 0, showindex = 0

  type argstr
    character(len=:), allocatable :: s
  end type
  type(argstr), allocatable, save :: argv(:)
  integer, save :: argc = 0

  abstract interface
    subroutine plain_proc()
    end subroutine
  end interface
  procedure(plain_proc), pointer, save :: on_fatal => null()
  logical, private, save :: dying = .false.

contains

  pure integer function fmul(a, b)
    integer, intent(in) :: a, b
    fmul = int(shifta(int(a, i8) * int(b, i8), 16))
  end function

  integer function fdiv(a, b)
    integer, intent(in) :: a, b
    if (shifta(iabs(a), 14) >= iabs(b)) then
      fdiv = merge(minint, maxint, ieor(a, b) < 0)
    else
      if (b == 0) call fatal('division by zero')
      fdiv = int(shiftl(int(a, i8), 16) / int(b, i8))
    end if
  end function

  ! Division of unsigned 32-bit numbers
  pure integer function udiv(a, b)
    integer, intent(in) :: a, b
    udiv = int(u64(a) / u64(b))
  end function

  pure integer(i8) function u64(a)
    integer, intent(in) :: a
    u64 = iand(int(a, i8), int(z'FFFFFFFF', i8))
  end function

  pure integer function finecos(i)
    integer, intent(in) :: i
    finecos = finesine(i + 2048)
  end function
  ! sine and cosine of an angle
  pure integer function asin32(a)
    integer, intent(in) :: a
    asin32 = finesine(shiftr(a, 19))
  end function
  pure integer function acos32(a)
    integer, intent(in) :: a
    acos32 = finesine(shiftr(a, 19) + 2048)
  end function

  integer function p_random()
    playindex = iand(playindex + 1, 255)
    p_random = rndtable(playindex)
  end function

  integer function m_random()
    showindex = iand(showindex + 1, 255)
    m_random = rndtable(showindex)
  end function

  integer function p_subrandom()
    integer :: r
    r = p_random()
    p_subrandom = r - p_random()
  end function

  ! Angle from one point to another (chapter 02 section 5)
  pure integer function slopediv(num, den)
    integer, intent(in) :: num, den
    integer(i8) :: a
    if (blt(den, 512)) then
      slopediv = 2048
    else
      a = u64(shiftl(num, 3)) / int(shiftr(den, 8), i8)
      slopediv = int(min(a, 2048_i8))
    end if
  end function

  pure integer function point_to_angle2(x1, y1, x2, y2) result(r)
    integer, intent(in) :: x1, y1, x2, y2
    integer :: x, y
    x = x2 - x1
    y = y2 - y1
    r = 0
    if (x == 0 .and. y == 0) return
    if (x >= 0) then
      if (y >= 0) then
        if (x > y) then
          r = tantoangle(slopediv(y, x))
        else
          r = ang90 - 1 - tantoangle(slopediv(x, y))
        end if
      else
        y = -y
        if (x > y) then
          r = -tantoangle(slopediv(y, x))
        else
          r = ang270 + tantoangle(slopediv(x, y))
        end if
      end if
    else
      x = -x
      if (y >= 0) then
        if (x > y) then
          r = ang180 - 1 - tantoangle(slopediv(y, x))
        else
          r = ang90 + tantoangle(slopediv(x, y))
        end if
      else
        y = -y
        if (x > y) then
          r = ang180 + tantoangle(slopediv(y, x))
        else
          r = ang270 - 1 - tantoangle(slopediv(x, y))
        end if
      end if
    end if
  end function

  pure integer function approx_distance(dx0, dy0) result(r)
    integer, intent(in) :: dx0, dy0
    integer :: dx, dy
    dx = iabs(dx0); dy = iabs(dy0)
    if (dx < dy) then
      r = dx + dy - shifta(dx, 1)
    else
      r = dx + dy - shifta(dy, 1)
    end if
  end function

  ! ------------------------------------------------------------ errors

  subroutine fatal(msg)
    character(len=*), intent(in) :: msg
    write (error_unit, '(a)') 'Error: ' // msg
    if (.not. dying) then
      dying = .true.
      if (associated(on_fatal)) call on_fatal()
    end if
    call exit(1)
  end subroutine

  function itoa(i) result(s)
    integer, intent(in) :: i
    character(len=:), allocatable :: s
    character(len=16) :: b
    write (b, '(i0)') i
    s = trim(b)
  end function

  function hex(i) result(s)
    integer, intent(in) :: i
    character(len=:), allocatable :: s
    character(len=16) :: b
    write (b, '(z0)') i
    s = lower(trim(b))
  end function

  pure function upper(a) result(s)
    character(len=*), intent(in) :: a
    character(len=len(a)) :: s
    integer :: i, c
    do i = 1, len(a)
      c = iachar(a(i:i))
      if (c >= 97 .and. c <= 122) c = c - 32
      s(i:i) = achar(c)
    end do
  end function

  pure function lower(a) result(s)
    character(len=*), intent(in) :: a
    character(len=len(a)) :: s
    integer :: i, c
    do i = 1, len(a)
      c = iachar(a(i:i))
      if (c >= 65 .and. c <= 90) c = c + 32
      s(i:i) = achar(c)
    end do
  end function

  ! Whole number at the start of a text, like C's atoi: 0 without digits
  pure integer function atoi(s) result(r)
    character(len=*), intent(in) :: s
    integer :: i
    logical :: neg
    r = 0; i = 1; neg = .false.
    do while (i <= len(s))
      if (s(i:i) /= ' ' .and. s(i:i) /= achar(9)) exit
      i = i + 1
    end do
    if (i > len(s)) return
    if (s(i:i) == '-' .or. s(i:i) == '+') then
      neg = s(i:i) == '-'
      i = i + 1
    end if
    do while (i <= len(s))
      if (s(i:i) < '0' .or. s(i:i) > '9') exit
      r = r * 10 + iachar(s(i:i)) - 48
      i = i + 1
    end do
    if (neg) r = -r
  end function

  ! ------------------------------------------------------------ command line

  subroutine add_arg(s)
    character(len=*), intent(in) :: s
    type(argstr), allocatable :: t(:)
    integer :: i
    if (.not. allocated(argv)) allocate (argv(0:127))
    if (argc > ubound(argv, 1)) then
      allocate (t(0:2*argc))
      do i = 0, argc - 1
        t(i)%s = argv(i)%s
      end do
      call move_alloc(t, argv)
    end if
    argv(argc)%s = s
    argc = argc + 1
  end subroutine

  subroutine read_args()
    integer :: i, n, l
    character(len=:), allocatable :: s
    logical :: response, used
    n = command_argument_count()
    response = .false.; used = .false.
    do i = 0, n
      call get_command_argument(i, length=l)
      allocate (character(len=l) :: s)
      call get_command_argument(i, s)
      if (response) then
        call response_file(s); response = .false.; used = .true.
      else if (i > 0 .and. l > 1 .and. s(1:min(1,l)) == '@') then
        call response_file(s(2:)); used = .true.
      else if (i > 0 .and. i < n .and. lower(s) == '-response') then
        response = .true.
      else
        call add_arg(s)
      end if
      deallocate (s)
    end do
    if (used .and. argc >= 100) call fatal('Too many words on the command line (100 or more)')
  end subroutine

  subroutine response_file(name)
    character(len=*), intent(in) :: name
    integer(b1), allocatable :: b(:)
    character(len=:), allocatable :: w
    integer :: i
    logical :: inq, inw
    character :: c
    if (.not. load_file(name, b)) call fatal('No such response file: ' // name)
    inq = .false.; inw = .false.; w = ''
    do i = 1, size(b)
      c = achar(iand(int(b(i)), 255))
      if (inq) then
        if (c == '"') then
          inq = .false.
        else
          w = w // c
        end if
      else if (c == '"') then
        inq = .true.; inw = .true.
      else if (iachar(c) <= 32) then
        if (inw) call add_arg(w)
        inw = .false.; w = ''
      else
        inw = .true.; w = w // c
      end if
    end do
    if (inq) call fatal('Quotes unclosed in response file ' // name)
    if (inw) call add_arg(w)
  end subroutine

  integer function check_parm(name) result(p)
    character(len=*), intent(in) :: name
    integer :: i
    p = 0
    do i = 1, argc - 1
      if (lower(argv(i)%s) == name) then
        p = i
        return
      end if
    end do
  end function

  ! Position of an option that has at least one word after it, else 0
  integer function check_parm1(name) result(p)
    character(len=*), intent(in) :: name
    p = check_parm(name)
    if (p >= argc - 1) p = 0
  end function

  logical function has_parm(name)
    character(len=*), intent(in) :: name
    has_parm = check_parm(name) > 0
  end function

  ! ------------------------------------------------------------ files

  logical function load_file(name, b) result(ok)
    character(len=*), intent(in) :: name
    integer(b1), allocatable, intent(out) :: b(:)
    integer :: u, ios, n
    ok = .false.
    open (newunit=u, file=name, access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) return
    inquire (unit=u, size=n)
    if (n < 0) then
      close (u)
      return
    end if
    allocate (b(n))
    if (n > 0) read (u, iostat=ios) b
    close (u)
    ok = ios == 0
  end function

  logical function save_file(name, b, n) result(ok)
    character(len=*), intent(in) :: name
    integer, intent(in) :: n
    integer(b1), intent(in) :: b(n)
    integer :: u, ios
    ok = .false.
    open (newunit=u, file=name, access='stream', form='unformatted', status='replace', action='write', iostat=ios)
    if (ios /= 0) return
    write (u, iostat=ios) b
    close (u)
    ok = ios == 0
  end function

  logical function file_exists(name)
    character(len=*), intent(in) :: name
    inquire (file=name, exist=file_exists)
  end function

  ! little-endian numbers in a byte array, at index i (1-based)
  pure integer function u8(b, i)
    integer(b1), intent(in) :: b(:)
    integer, intent(in) :: i
    u8 = iand(int(b(i)), 255)
  end function
  pure integer function s8(b, i)
    integer(b1), intent(in) :: b(:)
    integer, intent(in) :: i
    s8 = int(b(i))
  end function
  pure integer function u16(b, i)
    integer(b1), intent(in) :: b(:)
    integer, intent(in) :: i
    u16 = ior(iand(int(b(i)), 255), shiftl(iand(int(b(i+1)), 255), 8))
  end function
  pure integer function s16(b, i)
    integer(b1), intent(in) :: b(:)
    integer, intent(in) :: i
    s16 = ior(iand(int(b(i)), 255), shiftl(int(b(i+1)), 8))
  end function
  pure integer function s32(b, i)
    integer(b1), intent(in) :: b(:)
    integer, intent(in) :: i
    s32 = ior(u16(b, i), shiftl(u16(b, i+2), 16))
  end function
  ! keep the lowest 16 bits as a signed number
  pure integer function sext16(a)
    integer, intent(in) :: a
    sext16 = shifta(shiftl(a, 16), 16)
  end function
  pure integer function sext8(a)
    integer, intent(in) :: a
    sext8 = shifta(shiftl(a, 24), 24)
  end function

  ! index of a text in texts.json, and the text itself
  integer function txi(key) result(r)
    character(len=*), intent(in) :: key
    do r = 0, numtexts - 1
      if (tx_key(r) == key) return
    end do
    call fatal('unknown text ' // key)
  end function
  function txt(key) result(s)
    character(len=*), intent(in) :: key
    character(len=:), allocatable :: s
    integer :: i
    i = txi(key)
    s = tx_text(i)(1:tx_len(i))
  end function
end module util
