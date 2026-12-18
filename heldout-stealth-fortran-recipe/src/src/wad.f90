! Game files (chapter 03 §1). All files are read into one byte buffer.
module wad
  use iso_fortran_env, only: int8, int16, int32, int64
  use doomdata
  implicit none
  integer(int8), allocatable :: wadbytes(:)       ! 0-based
  integer(int64) :: wadused = 0
  integer :: numlumps = 0
  character(len=8), allocatable :: lumpname(:)    ! upper case, 0-based
  integer, allocatable :: lumppos(:), lumpsize(:), lumpfile(:)
  integer :: numwadfiles = 0
  character(len=512) :: wadfilenames(32)
contains

  subroutine grow_lumps(n)
    integer, intent(in) :: n
    character(len=8), allocatable :: tn(:)
    integer, allocatable :: tp(:), ts(:), tf(:)
    integer :: cap
    if (.not. allocated(lumpname)) then
      allocate(lumpname(0:max(n,4096)-1), lumppos(0:max(n,4096)-1), lumpsize(0:max(n,4096)-1), lumpfile(0:max(n,4096)-1))
      return
    end if
    cap = size(lumpname)
    if (n <= cap) return
    cap = max(n, cap * 2)
    allocate(tn(0:cap-1), tp(0:cap-1), ts(0:cap-1), tf(0:cap-1))
    tn(0:numlumps-1) = lumpname(0:numlumps-1); tp(0:numlumps-1) = lumppos(0:numlumps-1)
    ts(0:numlumps-1) = lumpsize(0:numlumps-1); tf(0:numlumps-1) = lumpfile(0:numlumps-1)
    call move_alloc(tn, lumpname); call move_alloc(tp, lumppos)
    call move_alloc(ts, lumpsize); call move_alloc(tf, lumpfile)
  end subroutine

  subroutine append_bytes(buf, n, start)
    integer(int8), intent(in) :: buf(:)
    integer(int64), intent(in) :: n
    integer(int64), intent(out) :: start
    integer(int8), allocatable :: t(:)
    integer(int64) :: cap
    if (.not. allocated(wadbytes)) then
      allocate(wadbytes(0:max(n, 1_int64) + 16 - 1))
      wadbytes = 0
    else if (wadused + n + 16 > size(wadbytes, kind=int64)) then
      cap = max(wadused + n + 16, 2 * size(wadbytes, kind=int64))
      allocate(t(0:cap-1)); t = 0
      t(0:wadused-1) = wadbytes(0:wadused-1)
      call move_alloc(t, wadbytes)
    end if
    start = wadused
    if (n > 0) wadbytes(wadused:wadused+n-1) = buf(1:n)
    wadused = wadused + n
  end subroutine

  logical function read_file(fname, buf, n)
    character(len=*), intent(in) :: fname
    integer(int8), allocatable, intent(out) :: buf(:)
    integer(int64), intent(out) :: n
    integer :: u, ios
    logical :: ex
    read_file = .false.
    n = 0
    inquire(file=fname, exist=ex)
    if (.not. ex) return
    open(newunit=u, file=fname, access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) return
    inquire(unit=u, size=n)
    allocate(buf(max(n, 1_int64)))
    if (n > 0) read(u, iostat=ios) buf(1:n)
    close(u)
    read_file = (ios == 0)
  end function

  integer function bget32(buf, off)   ! off 0-based
    integer(int8), intent(in) :: buf(:)
    integer(int64), intent(in) :: off
    bget32 = ior(ior(iand(int(buf(off+1)),255), ishft(iand(int(buf(off+2)),255),8)), &
         ior(ishft(iand(int(buf(off+3)),255),16), ishft(iand(int(buf(off+4)),255),24)))
  end function

  subroutine W_AddFile(fname)
    character(len=*), intent(in) :: fname
    integer(int8), allocatable :: buf(:)
    integer(int64) :: n, start, dirofs, i, lofs, lsz
    integer :: nl, k, j, p
    character(len=8) :: nm
    character(len=4) :: ident
    if (.not. read_file(fname, buf, n)) then
      write(0,'(a)') ' couldn''t open ' // trim(fname)
      return
    end if
    numwadfiles = numwadfiles + 1
    wadfilenames(numwadfiles) = fname
    call append_bytes(buf, n, start)
    k = len_trim(fname)
    if (k >= 3) then
      if (upper(fname(k-2:k)) /= 'WAD') then
        ! single lump file
        call grow_lumps(numlumps + 1)
        p = index(fname, '/', back=.true.)
        nm = ' '
        j = 0
        do i = p + 1, k
          if (fname(i:i) == '.') exit
          j = j + 1
          if (j > 8) exit
          nm(j:j) = fname(i:i)
        end do
        lumpname(numlumps) = upper(nm)
        lumppos(numlumps) = int(start); lumpsize(numlumps) = int(n); lumpfile(numlumps) = numwadfiles
        numlumps = numlumps + 1
        return
      end if
    end if
    if (n < 12) call I_Error('Wad file ' // trim(fname) // ' doesn''t have IWAD or PWAD id')
    ident = achar(iand(int(buf(1)),255)) // achar(iand(int(buf(2)),255)) // achar(iand(int(buf(3)),255)) // &
         achar(iand(int(buf(4)),255))
    if (ident /= 'IWAD' .and. ident /= 'PWAD') &
         call I_Error('Wad file ' // trim(fname) // ' doesn''t have IWAD or PWAD id')
    nl = bget32(buf, 4_int64)
    dirofs = bget32(buf, 8_int64)
    if (ident == 'PWAD' .and. nl > 4046) call I_Error('Too many lumps in ' // trim(fname))
    call grow_lumps(numlumps + nl)
    do k = 0, nl - 1
      i = dirofs + 16_int64 * k
      lofs = bget32(buf, i)
      lsz = bget32(buf, i + 4)
      nm = ' '
      do j = 1, 8
        p = iand(int(buf(i + 8 + j)), 255)
        if (p == 0) exit
        nm(j:j) = achar(p)
      end do
      lumpname(numlumps) = upper(nm)
      lumppos(numlumps) = int(start + lofs)
      lumpsize(numlumps) = int(lsz)
      if (lofs + lsz > n) lumpsize(numlumps) = -1    ! truncated: fatal when used
      lumpfile(numlumps) = numwadfiles
      numlumps = numlumps + 1
    end do
  end subroutine

  integer function W_CheckNumForName(name)
    character(len=*), intent(in) :: name
    character(len=8) :: nm
    integer :: i, l
    nm = ' '
    l = min(8, len(name))
    do i = 1, l
      if (iachar(name(i:i)) == 0) exit
      nm(i:i) = name(i:i)
    end do
    nm = upper(nm)
    do i = numlumps - 1, 0, -1
      if (lumpname(i) == nm) then
        W_CheckNumForName = i
        return
      end if
    end do
    W_CheckNumForName = -1
  end function

  integer function W_GetNumForName(name)
    character(len=*), intent(in) :: name
    W_GetNumForName = W_CheckNumForName(name)
    if (W_GetNumForName < 0) call I_Error('W_GetNumForName: ' // trim(name) // ' not found!')
  end function

  integer function W_LumpLength(l)
    integer, intent(in) :: l
    W_LumpLength = lumpsize(l)
    if (W_LumpLength < 0) call I_Error('W_ReadLump: only read part of lump ' // lumpname(l))
  end function

  ! byte readers at absolute buffer positions
  integer function rd8(pos)
    integer, intent(in) :: pos
    rd8 = iand(int(wadbytes(pos)), 255)
  end function
  integer function rd16(pos)    ! signed
    integer, intent(in) :: pos
    rd16 = ior(iand(int(wadbytes(pos)), 255), ishft(int(wadbytes(pos+1)), 8))
  end function
  integer function rdu16(pos)
    integer, intent(in) :: pos
    rdu16 = ior(iand(int(wadbytes(pos)), 255), ishft(iand(int(wadbytes(pos+1)), 255), 8))
  end function
  integer function rd32(pos)
    integer, intent(in) :: pos
    rd32 = ior(ior(iand(int(wadbytes(pos)),255), ishft(iand(int(wadbytes(pos+1)),255),8)), &
         ior(ishft(iand(int(wadbytes(pos+2)),255),16), ishft(int(wadbytes(pos+3)),24)))
  end function
  function rdname(pos) result(nm)
    integer, intent(in) :: pos
    character(len=8) :: nm
    integer :: j, c
    nm = ' '
    do j = 0, 7
      c = iand(int(wadbytes(pos + j)), 255)
      if (c == 0) exit
      nm(j+1:j+1) = achar(c)
    end do
  end function
end module wad
