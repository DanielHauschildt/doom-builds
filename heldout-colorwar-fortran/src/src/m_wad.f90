! Game files (chapter 03 §1).
module m_wad
  use m_base
  implicit none
  public
  type lump_t
    character(len=8) :: name = ''
    integer :: fil = 0, pos = 0, size = 0                  ! pos counts from 1 in the file's bytes
  end type lump_t
  type wfile_t
    integer(int8), allocatable :: b(:)
    character(len=512) :: path = ''
  end type wfile_t
  integer, parameter :: MAXFILES = 64
  type(wfile_t), target :: wf(MAXFILES)
  integer :: nwf = 0, nlumps = 0
  type(lump_t), allocatable :: lump(:)                     ! 0-based
  integer, parameter :: HSZ = 16384
  integer, allocatable :: hnext(:)
  integer :: hhead(0:HSZ-1) = -1
contains
  pure integer function hashname(n)
    character(len=8), intent(in) :: n
    integer :: i
    hashname = 5381
    do i = 1, 8
      if (n(i:i) == ' ') exit
      hashname = ieor(hashname*33, iachar(n(i:i)))
    end do
    hashname = iand(hashname, HSZ - 1)
  end function hashname
  subroutine add_file(path, ok)
    character(len=*), intent(in) :: path
    logical, intent(out) :: ok
    integer :: u, ios, sz, n, o, i, p, j
    type(lump_t), allocatable :: t(:)
    character(len=512) :: base
    character(len=4) :: id
    open (newunit=u, file=trim(path), access='stream', form='unformatted', status='old', action='read', iostat=ios)
    ok = ios == 0
    if (.not. ok) return
    inquire (u, size=sz)
    nwf = nwf + 1
    if (nwf > MAXFILES) call fatal('too many files')
    allocate (wf(nwf)%b(sz)); wf(nwf)%path = path
    if (sz > 0) read (u) wf(nwf)%b
    close (u)
    n = len_trim(path)
    if (lower(path(max(1, n-2):n)) /= 'wad') then
      base = path(index(path, '/', back=.true.)+1:)
      i = index(base, '.'); if (i > 0) base(i:) = ''
      call grow(1)
      lump(nlumps)%name = upper(base(1:8)); lump(nlumps)%fil = nwf; lump(nlumps)%pos = 1; lump(nlumps)%size = sz
      nlumps = nlumps + 1; call rehash(); return
    end if
    if (sz < 12) call fatal('Wad file '//trim(path)//' doesn''t have IWAD or PWAD id')
    id = transfer(wf(nwf)%b(1:4), id)
    if (id /= 'IWAD' .and. id /= 'PWAD') call fatal('Wad file '//trim(path)//' doesn''t have IWAD or PWAD id')
    n = i32(wf(nwf)%b, 5); o = i32(wf(nwf)%b, 9)
    if (id == 'PWAD' .and. n > 4046) call fatal('Error: Vanilla limit for lumps in a WAD is 4046')
    if (n < 0 .or. o < 0 .or. int(o, int64) + 16_int64*n > sz) call fatal('Bad directory in '//trim(path))
    call grow(n)
    do i = 0, n-1
      p = o + 16*i + 1
      lump(nlumps)%fil = nwf; lump(nlumps)%pos = i32(wf(nwf)%b, p) + 1; lump(nlumps)%size = i32(wf(nwf)%b, p + 4)
      lump(nlumps)%name = ''
      do j = 1, 8
        if (wf(nwf)%b(p+7+j) == 0) exit
        lump(nlumps)%name(j:j) = achar(iand(int(wf(nwf)%b(p+7+j)), 255))
      end do
      lump(nlumps)%name = upper(lump(nlumps)%name)
      nlumps = nlumps + 1
    end do
    call rehash()
  contains
    subroutine grow(k)
      integer, intent(in) :: k
      allocate (t(0:nlumps+k-1))
      if (nlumps > 0) t(0:nlumps-1) = lump(0:nlumps-1)
      call move_alloc(t, lump)
    end subroutine grow
    subroutine rehash()
      integer :: h, k
      if (allocated(hnext)) deallocate (hnext)
      allocate (hnext(0:max(nlumps-1, 0))); hhead = -1
      do k = 0, nlumps-1                                   ! the last lump with a name comes first
        h = hashname(lump(k)%name); hnext(k) = hhead(h); hhead(h) = k
      end do
    end subroutine rehash
  end subroutine add_file
  pure integer function i32(b, p)
    integer(int8), intent(in) :: b(:)
    integer, intent(in) :: p
    i32 = ior(ior(iand(int(b(p)), 255), shiftl(iand(int(b(p+1)), 255), 8)), ior(shiftl(iand(int(b(p+2)), 255), 16), shiftl(int(b(p+3)), 24)))
  end function i32
  pure integer function i16(b, p)
    integer(int8), intent(in) :: b(:)
    integer, intent(in) :: p
    i16 = ior(iand(int(b(p)), 255), shiftl(int(b(p+1)), 8))
  end function i16
  pure integer function u8(b)
    integer(int8), intent(in) :: b
    u8 = iand(int(b), 255)
  end function u8
  integer function findlump(name)                          ! the last lump with this name, or -1
    character(len=*), intent(in) :: name
    character(len=8) :: n
    n = name; n = upper(n)
    findlump = hhead(hashname(n))
    do while (findlump >= 0)
      if (lump(findlump)%name == n) return
      findlump = hnext(findlump)
    end do
  end function findlump
  integer function getlump(name)
    character(len=*), intent(in) :: name
    getlump = findlump(name)
    if (getlump < 0) call fatal('W_GetNumForName: '//trim(name)//' not found!')
  end function getlump
  function ldata(n) result(p)                              ! the bytes of a lump
    integer, intent(in) :: n
    integer(int8), pointer, contiguous :: p(:)
    if (n < 0 .or. n >= nlumps) call fatal('W_CacheLumpNum: '//itoa(n)//' >= numlumps')
    if (lump(n)%size <= 0) then; p => wf(1)%b(1:0); return; end if
    if (lump(n)%pos < 1 .or. int(lump(n)%pos, int64) + lump(n)%size - 1 > size(wf(lump(n)%fil)%b)) call fatal('W_ReadLump: lump '//trim(lump(n)%name)//' lies beyond the end of the file')
    p => wf(lump(n)%fil)%b(lump(n)%pos:lump(n)%pos+lump(n)%size-1)
  end function ldata
end module m_wad
