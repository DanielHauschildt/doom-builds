! WAD files and lumps (spec chapter 03 section 1).
module m_wad
  use iso_fortran_env, only: int8, int16, int32, int64
  implicit none
  type :: wadfile_t
    integer(int8), allocatable :: data(:)
  end type
  type(wadfile_t), allocatable :: wfiles(:)
  integer :: nwfiles = 0
  integer :: numlumps = 0
  character(len=8), allocatable :: lumpname(:)     ! upper case
  integer, allocatable :: lumpfile(:), lumppos(:), lumpsize(:)
  integer, allocatable :: lumphash(:)
contains
  pure function upper(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i, c
    r = s
    do i = 1, len(s)
      c = iachar(s(i:i))
      if (c >= 97 .and. c <= 122) r(i:i) = achar(c - 32)
    end do
  end function
  pure function lower(s) result(r)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: r
    integer :: i, c
    r = s
    do i = 1, len(s)
      c = iachar(s(i:i))
      if (c >= 65 .and. c <= 90) r(i:i) = achar(c + 32)
    end do
  end function

  subroutine read_file_bytes(path, buf, ok)
    character(len=*), intent(in) :: path
    integer(int8), allocatable, intent(out) :: buf(:)
    logical, intent(out) :: ok
    integer :: u, ios
    integer(int64) :: sz
    ok = .false.
    open(newunit=u, file=path, access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) return
    inquire(unit=u, size=sz)
    allocate(buf(max(sz, 0_int64)))
    if (sz > 0) read(u, iostat=ios) buf
    close(u)
    ok = (ios == 0)
  end subroutine

  integer function rdu8(b, ofs)
    integer(int8), intent(in) :: b(:)
    integer, intent(in) :: ofs   ! 0-based
    rdu8 = iand(int(b(ofs + 1)), 255)
  end function
  integer function rd16(b, ofs)
    integer(int8), intent(in) :: b(:)
    integer, intent(in) :: ofs
    rd16 = iand(int(b(ofs + 1)), 255) + 256 * iand(int(b(ofs + 2)), 255)
    if (rd16 >= 32768) rd16 = rd16 - 65536
  end function
  integer function rdu16(b, ofs)
    integer(int8), intent(in) :: b(:)
    integer, intent(in) :: ofs
    rdu16 = iand(int(b(ofs + 1)), 255) + 256 * iand(int(b(ofs + 2)), 255)
  end function
  integer(int32) function rd32(b, ofs)
    integer(int8), intent(in) :: b(:)
    integer, intent(in) :: ofs
    integer(int64) :: v
    v = iand(int(b(ofs + 1), int64), 255_int64) + 256_int64 * iand(int(b(ofs + 2), int64), 255_int64) + &
        65536_int64 * iand(int(b(ofs + 3), int64), 255_int64) + 16777216_int64 * iand(int(b(ofs + 4), int64), 255_int64)
    rd32 = int(v, int32)
  end function

  function namefrom(b, ofs) result(nm)
    integer(int8), intent(in) :: b(:)
    integer, intent(in) :: ofs
    character(len=8) :: nm
    integer :: i, c
    nm = ' '
    do i = 1, 8
      c = iand(int(b(ofs + i)), 255)
      if (c == 0) exit
      nm(i:i) = achar(c)
    end do
    nm = upper(nm)
  end function

  subroutine grow_lumps(n)
    integer, intent(in) :: n
    character(len=8), allocatable :: t1(:)
    integer, allocatable :: t2(:), t3(:), t4(:)
    integer :: old
    if (.not. allocated(lumpname)) then
      allocate(lumpname(0:n-1), lumpfile(0:n-1), lumppos(0:n-1), lumpsize(0:n-1))
      return
    end if
    old = size(lumpname)
    if (n <= old) return
    allocate(t1(0:n-1), t2(0:n-1), t3(0:n-1), t4(0:n-1))
    t1(0:old-1) = lumpname; t2(0:old-1) = lumpfile; t3(0:old-1) = lumppos; t4(0:old-1) = lumpsize
    call move_alloc(t1, lumpname); call move_alloc(t2, lumpfile); call move_alloc(t3, lumppos); call move_alloc(t4, lumpsize)
  end subroutine

  ! add a file; returns false if it can't be opened
  logical function add_file(path, fatalmsg)
    character(len=*), intent(in) :: path
    character(len=*), intent(out) :: fatalmsg
    integer(int8), allocatable :: buf(:)
    logical :: ok
    type(wadfile_t), allocatable :: tmp(:)
    integer :: n, dirofs, i, k, p, q
    character(len=4) :: id
    character(len=256) :: base
    fatalmsg = ''
    add_file = .false.
    call read_file_bytes(path, buf, ok)
    if (.not. ok) return
    add_file = .true.
    if (.not. allocated(wfiles)) allocate(wfiles(0))
    allocate(tmp(nwfiles + 1))
    do i = 1, nwfiles
      call move_alloc(wfiles(i)%data, tmp(i)%data)
    end do
    call move_alloc(buf, tmp(nwfiles + 1)%data)
    call move_alloc(tmp, wfiles)
    nwfiles = nwfiles + 1
    k = len_trim(path)
    if (k >= 3) then
      if (upper(path(k-2:k)) == 'WAD') then
        if (size(wfiles(nwfiles)%data) < 12) then
          fatalmsg = 'Bad WAD file: ' // trim(path); return
        end if
        id = ''
        do i = 1, 4
          id(i:i) = achar(iand(int(wfiles(nwfiles)%data(i)), 255))
        end do
        if (id /= 'IWAD' .and. id /= 'PWAD') then
          fatalmsg = 'Wad file ' // trim(path) // " doesn't have IWAD or PWAD id"; return
        end if
        n = rd32(wfiles(nwfiles)%data, 4)
        dirofs = rd32(wfiles(nwfiles)%data, 8)
        if (id == 'PWAD' .and. n > 4046) then
          fatalmsg = 'Too many lumps in ' // trim(path); return
        end if
        call grow_lumps(numlumps + n)
        do i = 0, n - 1
          lumppos(numlumps + i) = rd32(wfiles(nwfiles)%data, dirofs + 16*i)
          lumpsize(numlumps + i) = rd32(wfiles(nwfiles)%data, dirofs + 16*i + 4)
          lumpname(numlumps + i) = namefrom(wfiles(nwfiles)%data, dirofs + 16*i + 8)
          lumpfile(numlumps + i) = nwfiles
        end do
        numlumps = numlumps + n
        return
      end if
    end if
    ! single lump file
    p = index(path, '/', back=.true.)
    base = path(p+1:)
    q = index(base, '.')
    if (q > 0) base = base(1:q-1)
    call grow_lumps(numlumps + 1)
    lumpname(numlumps) = upper(base(1:8))
    lumpfile(numlumps) = nwfiles
    lumppos(numlumps) = 0
    lumpsize(numlumps) = size(wfiles(nwfiles)%data)
    numlumps = numlumps + 1
  end function

  integer function check_num_for_name(name)
    character(len=*), intent(in) :: name
    character(len=8) :: nm
    integer :: i
    nm = upper(name)
    do i = numlumps - 1, 0, -1
      if (lumpname(i) == nm) then
        check_num_for_name = i
        return
      end if
    end do
    check_num_for_name = -1
  end function

  integer function get_num_for_name(name)
    character(len=*), intent(in) :: name
    get_num_for_name = check_num_for_name(name)
    if (get_num_for_name < 0) then
      write(0, '(a)') 'W_GetNumForName: ' // trim(name) // ' not found!'
      call wad_fatal()
    end if
  end function

  subroutine wad_fatal()
    external :: game_on_fatal
    call game_on_fatal()
    error stop 1
  end subroutine

  ! copy of a lump's data
  subroutine lump_data(lump, buf)
    integer, intent(in) :: lump
    integer(int8), allocatable, intent(out) :: buf(:)
    integer :: f, p, n
    f = lumpfile(lump); p = lumppos(lump); n = lumpsize(lump)
    if (n < 0 .or. p < 0 .or. p + n > size(wfiles(f)%data)) then
      write(0, '(a)') 'W_ReadLump: only read part of lump ' // trim(lumpname(lump))
      call wad_fatal()
    end if
    allocate(buf(n))
    if (n > 0) buf = wfiles(f)%data(p + 1:p + n)
  end subroutine

  integer function lump_length(lump)
    integer, intent(in) :: lump
    lump_length = lumpsize(lump)
  end function
end module m_wad
