! Chapter 03 sec. 1: game files (WAD), the lump list, lookups, little-endian readers.
! Lump data is accessed without copying through w_lump(), a 0-based int8 pointer into the file image.
module m_wad
  use iso_fortran_env, only: int8, int16, int32, int64
  use m_defs, only: i_error, upper, name8, itoa
  implicit none
  private
  public :: lumpinfo_t, lumpinfo, numlumps, w_addfile, w_checknumforname, w_getnumforname, w_lumplength, w_lump, &
            w_lumpname, w_findfirst, rd_u8, rd_s8, rd_s16, rd_u16, rd_s32, rd_name, w_lump_in_file, numwadfiles, &
            wadfile_names, w_read_file, w_filedata

  type :: wadfile_t
    integer(int8), allocatable :: data(:)       ! whole file image, 1-based
    character(len=:), allocatable :: name
  end type wadfile_t

  type :: lumpinfo_t
    character(len=8) :: name = ' '   ! upper case, blank padded (NUL ends a name)
    character(len=8) :: rawname = ' ' ! as in the directory (case kept), blank padded
    integer(int32) :: filepos = 0    ! byte offset in the file
    integer(int32) :: size = 0       ! length in bytes
    integer(int32) :: file = 0       ! index into wadfiles
  end type lumpinfo_t

  type(wadfile_t), allocatable, target, save :: wadfiles(:)
  integer(int32), save :: numwadfiles = 0
  type(lumpinfo_t), allocatable, save :: lumpinfo(:)     ! (0:numlumps-1)
  integer(int32), save :: numlumps = 0
  integer(int8), target, save :: empty_lump(0:0) = 0_int8

contains

  !> read a whole file into a byte array; ok = .false. if it can't be opened
  subroutine w_read_file(fname, buf, ok)
    character(len=*), intent(in) :: fname
    integer(int8), allocatable, intent(out) :: buf(:)
    logical, intent(out) :: ok
    integer :: u, ios
    integer(int64) :: sz
    ok = .false.
    open (newunit=u, file=fname, access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) return
    inquire (unit=u, size=sz)
    if (sz < 0) sz = 0
    allocate (buf(max(1_int64, sz)))
    if (sz > 0) then
      read (u, iostat=ios) buf(1:sz)
      if (ios /= 0) then
        close (u)
        return
      end if
    end if
    if (sz == 0) deallocate (buf)
    if (sz == 0) allocate (buf(0))
    close (u)
    ok = .true.
  end subroutine w_read_file

  !> 03 sec. 1.1/1.2: add a file to the lump list. Returns .false. (with a message) if it can't be opened.
  logical function w_addfile(fname) result(ok)
    character(len=*), intent(in) :: fname
    integer(int8), allocatable :: buf(:)
    type(wadfile_t), allocatable :: tmpf(:)
    type(lumpinfo_t), allocatable :: tmpl(:)
    character(len=4) :: ident
    integer(int32) :: nl, diro, i, f, base, slash, dot, ln
    character(len=:), allocatable :: fn, ext
    call w_read_file(fname, buf, ok)
    if (.not. ok) then
      write (*, '(a)') ' couldn''t open ' // trim(fname)
      return
    end if
    if (.not. allocated(wadfiles)) allocate (wadfiles(0))
    allocate (tmpf(numwadfiles + 1))
    do i = 1, numwadfiles
      call move_alloc(wadfiles(i)%data, tmpf(i)%data)
      tmpf(i)%name = wadfiles(i)%name
    end do
    call move_alloc(tmpf, wadfiles)
    numwadfiles = numwadfiles + 1
    f = numwadfiles
    wadfiles(f)%name = fname
    call move_alloc(buf, wadfiles(f)%data)
    if (.not. allocated(lumpinfo)) allocate (lumpinfo(0:-1))

    fn = trim(fname)
    ln = len(fn)
    ext = ''
    if (ln >= 3) ext = upper(fn(ln-2:ln))
    if (ext /= 'WAD') then
      ! single lump: name = file name without folders, up to the first dot, capitals, at most 8
      slash = index(fn, '/', back=.true.)
      fn = fn(slash+1:)
      dot = index(fn, '.')
      if (dot > 0) fn = fn(1:dot-1)
      call grow_lumps(1)
      lumpinfo(numlumps)%name = name8(fn)
      lumpinfo(numlumps)%rawname = lumpinfo(numlumps)%name
      lumpinfo(numlumps)%filepos = 0
      lumpinfo(numlumps)%size = size(wadfiles(f)%data)
      lumpinfo(numlumps)%file = f
      numlumps = numlumps + 1
      return
    end if

    if (size(wadfiles(f)%data) < 12) call i_error('Wad file ' // trim(fname) // ' doesn''t have IWAD or PWAD id')
    ident = rd_name(wadfiles(f)%data, 0, 4)
    if (ident /= 'IWAD' .and. ident /= 'PWAD') &
      call i_error('Wad file ' // trim(fname) // ' doesn''t have IWAD or PWAD id')
    nl = rd_s32(wadfiles(f)%data, 4)
    diro = rd_s32(wadfiles(f)%data, 8)
    if (ident == 'PWAD' .and. nl > 4046) call i_error('Too many lumps in ' // trim(fname))
    if (nl < 0 .or. int(diro, int64) + 16_int64 * nl > size(wadfiles(f)%data)) &
      call i_error('Bad directory in ' // trim(fname))
    base = numlumps
    call grow_lumps(nl)
    do i = 0, nl - 1
      lumpinfo(base + i)%filepos = rd_s32(wadfiles(f)%data, diro + 16 * i)
      lumpinfo(base + i)%size = rd_s32(wadfiles(f)%data, diro + 16 * i + 4)
      lumpinfo(base + i)%rawname = raw8(rd_name(wadfiles(f)%data, diro + 16 * i + 8, 8))
      lumpinfo(base + i)%name = upper(lumpinfo(base + i)%rawname)
      lumpinfo(base + i)%file = f
    end do
    numlumps = numlumps + nl
  contains
    pure function raw8(s) result(r)
      character(len=*), intent(in) :: s
      character(len=8) :: r
      integer :: k
      r = ' '
      do k = 1, min(8, len(s))
        if (iachar(s(k:k)) == 0) exit
        r(k:k) = s(k:k)
      end do
    end function raw8
    subroutine grow_lumps(n)
      integer(int32), intent(in) :: n
      if (numlumps + n > size(lumpinfo)) then
        allocate (tmpl(0:max(2 * size(lumpinfo), numlumps + n) - 1))
        if (numlumps > 0) tmpl(0:numlumps-1) = lumpinfo(0:numlumps-1)
        call move_alloc(tmpl, lumpinfo)
      end if
    end subroutine grow_lumps
  end function w_addfile

  !> 03 sec. 1.3: number of the last lump with this name (case-insensitive, 8 letters, NUL ends), -1 if none
  integer(int32) function w_checknumforname(name) result(n)
    character(len=*), intent(in) :: name
    character(len=8) :: nm
    nm = name8(name)
    do n = numlumps - 1, 0, -1
      if (lumpinfo(n)%name == nm) return
    end do
    n = -1
  end function w_checknumforname

  !> as w_checknumforname, but a missing lump is a fatal error
  integer(int32) function w_getnumforname(name) result(n)
    character(len=*), intent(in) :: name
    n = w_checknumforname(name)
    if (n < 0) call i_error('W_GetNumForName: ' // trim(name8(name)) // ' not found!')
  end function w_getnumforname

  !> first lump with this name in list order (used by 16.2), -1 if none
  integer(int32) function w_findfirst(name) result(n)
    character(len=*), intent(in) :: name
    character(len=8) :: nm
    nm = name8(name)
    do n = 0, numlumps - 1
      if (lumpinfo(n)%name == nm) return
    end do
    n = -1
  end function w_findfirst

  integer(int32) function w_lumplength(lump)
    integer(int32), intent(in) :: lump
    if (lump < 0 .or. lump >= numlumps) call i_error('W_LumpLength: ' // itoa(lump) // ' >= numlumps')
    w_lumplength = lumpinfo(lump)%size
  end function w_lumplength

  function w_lumpname(lump) result(s)
    integer(int32), intent(in) :: lump
    character(len=8) :: s
    s = lumpinfo(lump)%name
  end function w_lumpname

  !> true if the whole data of the lump is inside its file
  logical function w_lump_in_file(lump)
    integer(int32), intent(in) :: lump
    w_lump_in_file = int(lumpinfo(lump)%filepos, int64) + lumpinfo(lump)%size <= size(wadfiles(lumpinfo(lump)%file)%data) &
                     .and. lumpinfo(lump)%filepos >= 0 .and. lumpinfo(lump)%size >= 0
  end function w_lump_in_file

  !> the lump's bytes as a 0-based pointer p(0:size-1) (no copy). A lump that runs past its file's end is a fatal error.
  function w_lump(lump) result(p)
    integer(int32), intent(in) :: lump
    integer(int8), pointer :: p(:)
    integer(int32) :: f, pos, sz
    if (lump < 0 .or. lump >= numlumps) call i_error('W_CacheLumpNum: ' // itoa(lump) // ' >= numlumps')
    f = lumpinfo(lump)%file
    pos = lumpinfo(lump)%filepos
    sz = lumpinfo(lump)%size
    if (.not. w_lump_in_file(lump)) call i_error('W_ReadLump: only read part of ' // trim(lumpinfo(lump)%name))
    if (sz == 0) then
      p(0:-1) => empty_lump(0:-1)
    else
      p(0:sz-1) => wadfiles(f)%data(pos+1:pos+sz)
    end if
  end function w_lump

  !> the whole file image that holds a lump, as a 0-based pointer; the lump starts at lumpinfo(lump)%filepos.
  !> (Texture columns of one patch read on past their lump into the file, 09 sec. 7.)
  function w_filedata(lump) result(p)
    integer(int32), intent(in) :: lump
    integer(int8), pointer :: p(:)
    integer(int32) :: f
    f = lumpinfo(lump)%file
    p(0:size(wadfiles(f)%data)-1) => wadfiles(f)%data
  end function w_filedata

  function wadfile_names(i) result(s)
    integer, intent(in) :: i
    character(len=:), allocatable :: s
    s = wadfiles(i)%name
  end function wadfile_names

  ! ---------------- little-endian readers on 0-based byte arrays (02 sec. 8)
  pure integer(int32) function rd_u8(p, ofs)
    integer(int8), intent(in) :: p(0:)
    integer(int32), intent(in) :: ofs
    rd_u8 = iand(int(p(ofs), int32), 255)
  end function rd_u8

  pure integer(int32) function rd_s8(p, ofs)
    integer(int8), intent(in) :: p(0:)
    integer(int32), intent(in) :: ofs
    rd_s8 = int(p(ofs), int32)
  end function rd_s8

  pure integer(int32) function rd_u16(p, ofs)
    integer(int8), intent(in) :: p(0:)
    integer(int32), intent(in) :: ofs
    rd_u16 = ior(iand(int(p(ofs), int32), 255), shiftl(iand(int(p(ofs+1), int32), 255), 8))
  end function rd_u16

  pure integer(int32) function rd_s16(p, ofs)
    integer(int8), intent(in) :: p(0:)
    integer(int32), intent(in) :: ofs
    rd_s16 = ior(iand(int(p(ofs), int32), 255), shiftl(int(p(ofs+1), int32), 8))
  end function rd_s16

  pure integer(int32) function rd_s32(p, ofs)
    integer(int8), intent(in) :: p(0:)
    integer(int32), intent(in) :: ofs
    rd_s32 = ior(ior(iand(int(p(ofs), int32), 255), shiftl(iand(int(p(ofs+1), int32), 255), 8)), &
                 ior(shiftl(iand(int(p(ofs+2), int32), 255), 16), shiftl(int(p(ofs+3), int32), 24)))
  end function rd_s32

  !> n bytes as text (NUL bytes kept as NUL)
  pure function rd_name(p, ofs, n) result(s)
    integer(int8), intent(in) :: p(0:)
    integer(int32), intent(in) :: ofs, n
    character(len=n) :: s
    integer :: i
    do i = 1, n
      s(i:i) = achar(iand(int(p(ofs + i - 1)), 255))
    end do
  end function rd_name

end module m_wad
