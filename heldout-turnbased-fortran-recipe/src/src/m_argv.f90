! Command line (01 sec. 1.2): words, case-insensitive option lookup, response files (@file, -response file),
! and finding the game file (01 sec. 1.3).
module m_argv
  use iso_fortran_env, only: int32
  use m_defs, only: i_error, upper
  implicit none
  private
  public :: myargc, myargv, m_init_args, m_checkparm, m_checkparmwithargs, m_find_iwad, m_progdir, m_arg_after

  type :: word_t
    character(len=:), allocatable :: s
  end type word_t
  type(word_t), allocatable, save :: words(:)     ! words(0) = program name
  integer(int32), save :: myargc = 0

contains

  !> word i (0 = program), '' if out of range
  function myargv(i) result(s)
    integer(int32), intent(in) :: i
    character(len=:), allocatable :: s
    if (i < 0 .or. i >= myargc) then
      s = ''
    else
      s = words(i)%s
    end if
  end function myargv

  subroutine m_init_args()
    integer :: n, i, l
    character(len=:), allocatable :: w
    n = command_argument_count()
    allocate (words(0:n))
    do i = 0, n
      call get_command_argument(i, length=l)
      allocate (character(len=l) :: w)
      call get_command_argument(i, w)
      words(i)%s = w
      deallocate (w)
    end do
    myargc = n + 1
    ! response files: @name, and -response name
    i = 1
    do while (i < myargc)
      if (len(words(i)%s) > 1 .and. words(i)%s(1:1) == '@') then
        call expand(i, words(i)%s(2:), 1)
      else if (upper(words(i)%s) == '-RESPONSE' .and. i + 1 < myargc) then
        call expand(i, words(i + 1)%s, 2)
      else
        i = i + 1
      end if
    end do
    if (myargc > 100) call i_error('Too many command line words (100 or more)')
  end subroutine m_init_args

  subroutine expand(at, fname, nremove)
    integer, intent(in) :: at, nremove
    character(len=*), intent(in) :: fname
    type(word_t), allocatable :: new(:), rw(:)
    character(len=:), allocatable :: text, cur
    integer :: u, ios, sz, k, nr, j
    logical :: inq
    open (newunit=u, file=fname, access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) call i_error('No such response file: ' // fname)
    inquire (unit=u, size=sz)
    allocate (character(len=max(sz, 0)) :: text)
    if (sz > 0) read (u) text
    close (u)
    allocate (rw(0))
    cur = ''
    inq = .false.
    nr = 0
    do k = 1, len(text) + 1
      if (k <= len(text)) then
        if (text(k:k) == '"') then
          if (inq) then
            inq = .false.
            call push()
          else
            inq = .true.
          end if
          cycle
        end if
        if (inq .or. iachar(text(k:k)) > 32) then
          cur = cur // text(k:k)
          cycle
        end if
      end if
      if (inq .and. k > len(text)) call i_error('Unclosed quote in response file ' // fname)
      if (len(cur) > 0) call push()
    end do
    allocate (new(0:myargc - nremove + nr - 1))
    do j = 0, at - 1
      new(j)%s = words(j)%s
    end do
    do j = 1, nr
      new(at + j - 1)%s = rw(j)%s
    end do
    do j = at + nremove, myargc - 1
      new(j - nremove + nr)%s = words(j)%s
    end do
    call move_alloc(new, words)
    myargc = myargc - nremove + nr
contains
    subroutine push()
      type(word_t), allocatable :: t2(:)
      integer :: q
      allocate (t2(nr + 1))
      do q = 1, nr
        t2(q)%s = rw(q)%s
      end do
      t2(nr + 1)%s = cur
      call move_alloc(t2, rw)
      nr = nr + 1
      cur = ''
    end subroutine push
  end subroutine expand


  !> index of an option (case-insensitive, first occurrence), 0 if absent
  integer(int32) function m_checkparm(name) result(idx)
    character(len=*), intent(in) :: name
    do idx = 1, myargc - 1
      if (upper(words(idx)%s) == upper(name)) return
    end do
    idx = 0
  end function m_checkparm

  !> index of an option that has at least n words after it, else 0 (an option without its value is ignored)
  integer(int32) function m_checkparmwithargs(name, n) result(idx)
    character(len=*), intent(in) :: name
    integer(int32), intent(in) :: n
    idx = m_checkparm(name)
    if (idx > 0 .and. idx + n > myargc - 1) idx = 0
  end function m_checkparmwithargs

  !> the word after option name ('' if absent)
  function m_arg_after(name) result(s)
    character(len=*), intent(in) :: name
    character(len=:), allocatable :: s
    integer(int32) :: i
    i = m_checkparmwithargs(name, 1)
    if (i > 0) then
      s = words(i + 1)%s
    else
      s = ''
    end if
  end function m_arg_after

  !> folder of the program ('' if unknown), with a trailing '/'
  function m_progdir() result(s)
    character(len=:), allocatable :: s
    integer :: k
    s = myargv(0)
    k = index(s, '/', back=.true.)
    if (k > 0) then
      s = s(1:k)
    else
      s = ''
    end if
  end function m_progdir

  !> 01 sec. 1.3: find the game file. name = value of -iwad ('' if none). Fatal error if none found.
  function m_find_iwad(name) result(path)
    character(len=*), intent(in) :: name
    character(len=:), allocatable :: path
    character(len=16), parameter :: names(11) = [character(len=16) :: 'doom2.wad', 'plutonia.wad', 'tnt.wad', &
        'doom.wad', 'doom1.wad', 'doom2f.wad', 'chex.wad', 'hacx.wad', 'freedoom2.wad', 'freedoom1.wad', 'freedm.wad']
    type(word_t), allocatable :: dirs(:)
    character(len=4096) :: env
    integer :: l, st, i, j, k
    logical :: ex
    if (len_trim(name) > 0) then
      inquire (file=trim(name), exist=ex)
      if (ex) then
        path = trim(name)
        return
      end if
    end if
    allocate (dirs(0))
    call adddir('.')
    call adddir(m_progdir())
    call get_environment_variable('DOOMWADDIR', env, l, st)
    if (st == 0 .and. l > 0) call adddir(env(1:l))
    call get_environment_variable('DOOMWADPATH', env, l, st)
    if (st == 0 .and. l > 0) then
      j = 1
      do k = 1, l + 1
        if (k > l .or. env(k:k) == ':') then
          if (k > j) call adddir(env(j:k-1))
          j = k + 1
        end if
      end do
    end if
    call adddir('/usr/local/share/games/doom')
    call adddir('/usr/share/games/doom')
    call adddir('/usr/local/share/doom')
    call adddir('/usr/share/doom')
    do i = 1, size(dirs)
      if (len_trim(name) > 0) then
        path = dirs(i)%s // '/' // trim(name)
        inquire (file=path, exist=ex)
        if (ex) return
      else
        do j = 1, size(names)
          path = dirs(i)%s // '/' // trim(names(j))
          inquire (file=path, exist=ex)
          if (ex) return
        end do
      end if
    end do
    call i_error('Game mode indeterminate.  No IWAD file was found.  Try specifying one with the ''-iwad'' option.')
  contains
    subroutine adddir(d)
      character(len=*), intent(in) :: d
      type(word_t), allocatable :: t(:)
      integer :: n, q
      if (len_trim(d) == 0) return
      n = size(dirs)
      allocate (t(n + 1))
      do q = 1, n
        t(q)%s = dirs(q)%s
      end do
      t(n + 1)%s = trim(d)
      call move_alloc(t, dirs)
    end subroutine adddir
  end function m_find_iwad

end module m_argv
