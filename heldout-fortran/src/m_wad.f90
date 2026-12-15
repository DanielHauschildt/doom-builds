! WAD container (spec chapter 03 section 1)
module m_wad
  use m_base
  implicit none
  integer(int8), allocatable, save, target :: wad(:)      ! 0-based, all files concatenated
  integer, save :: numlumps = 0
  integer, allocatable, save :: lumppos(:), lumpsize(:)   ! 0-based
  character(len=8), allocatable, save :: lumpname(:)      ! NUL -> blank padded
contains
  subroutine read_file(name, buf, ok)
    character(len=*), intent(in) :: name
    integer(int8), allocatable, intent(out) :: buf(:)
    logical, intent(out) :: ok
    integer :: u, ios
    integer(int64) :: sz
    ok = .false.
    open(newunit=u, file=name, access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) return
    inquire(unit=u, size=sz)
    allocate(buf(0:sz-1))
    read(u, iostat=ios) buf
    close(u)
    ok = ios == 0
  end subroutine

  subroutine W_AddFile(name)
    character(len=*), intent(in) :: name
    integer(int8), allocatable :: buf(:), nw(:)
    integer, allocatable :: np(:), ns(:)
    character(len=8), allocatable :: nn(:)
    logical :: ok
    integer :: base, n, dir, i, k, c, l, s0
    call read_file(name, buf, ok)
    if (.not. ok) call I_Error("couldn't open "//trim(name))
    base = 0
    if (allocated(wad)) base = size(wad)
    allocate(nw(0:base + size(buf) - 1))
    if (base > 0) nw(0:base-1) = wad
    nw(base:) = buf
    call move_alloc(nw, wad)
    l = len_trim(name)
    if (upper(name(max(1, l-2):l)) == 'WAD') then
      if (wad(base+1) /= iachar('W') .or. wad(base+2) /= iachar('A') .or. wad(base+3) /= iachar('D')) &
        call I_Error("Wad file "//trim(name)//" doesn't have IWAD or PWAD id")
      n = i32(base + 4); dir = base + i32(base + 8)
    else
      n = 1; dir = -1
    end if
    allocate(np(0:numlumps+n-1), ns(0:numlumps+n-1), nn(0:numlumps+n-1))
    if (numlumps > 0) then
      np(0:numlumps-1) = lumppos; ns(0:numlumps-1) = lumpsize; nn(0:numlumps-1) = lumpname
    end if
    if (dir < 0) then
      np(numlumps) = base; ns(numlumps) = size(buf)
      s0 = index(name, '/', back=.true.)
      i = index(name(s0+1:l), '.')
      if (i == 0) i = l - s0 + 1
      nn(numlumps) = upper(name(s0+1:s0+i-1))
    else
      do i = 0, n-1
        np(numlumps+i) = base + i32(dir + 16*i)
        ns(numlumps+i) = i32(dir + 16*i + 4)
        nn(numlumps+i) = str8(dir + 16*i + 8)
      end do
    end if
    numlumps = numlumps + n
    call move_alloc(np, lumppos); call move_alloc(ns, lumpsize); call move_alloc(nn, lumpname)
    k = 0; c = 0
  end subroutine

  function str8(p) result(s)
    integer, intent(in) :: p
    character(len=8) :: s
    integer :: i, c
    s = ' '
    do i = 0, 7
      c = iand(int(wad(p+i)), 255)
      if (c == 0) exit
      s(i+1:i+1) = achar(c)
    end do
  end function

  pure integer function u8(p)
    integer, intent(in) :: p
    u8 = iand(int(wad(p)), 255)
  end function
  pure integer function u16(p)
    integer, intent(in) :: p
    u16 = ior(iand(int(wad(p)), 255), ishft(iand(int(wad(p+1)), 255), 8))
  end function
  pure integer function i16(p)
    integer, intent(in) :: p
    i16 = ior(iand(int(wad(p)), 255), shiftl(int(wad(p+1)), 8))
  end function
  pure integer function i32(p)
    integer, intent(in) :: p
    i32 = ior(u16(p), shiftl(u16(p+2), 16))
  end function

  integer function W_CheckNumForName(name) result(r)
    character(len=*), intent(in) :: name
    character(len=8) :: key
    integer :: i
    key = upper(name)
    do i = numlumps-1, 0, -1
      if (lumpname(i) == key) then
        r = i
        return
      end if
    end do
    r = -1
  end function

  integer function W_GetNumForName(name) result(r)
    character(len=*), intent(in) :: name
    r = W_CheckNumForName(name)
    if (r < 0) call I_Error('W_GetNumForName: '//trim(name)//' not found!')
  end function
end module m_wad
