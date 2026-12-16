! Game files: the list of all lumps (chapter 03 section 1)
module wad
  use util
  implicit none
  public
  type lump_t
    character(len=8) :: name = ' '
    integer :: fil = 0, pos = 0, size = 0
  end type
  type file_t
    integer(b1), allocatable :: b(:)
    character(len=:), allocatable :: name
  end type
  type(lump_t), allocatable, save :: lumps(:)
  type(file_t), save, target :: files(64)
  integer, save :: numlumps = 0, numfiles = 0, iwadlumps = 0
  ! hash table over names, latest lump first
  integer, parameter, private :: hsize = 8192
  integer, save, private :: hhead(0:hsize-1) = -1
  integer, allocatable, save, private :: hnext(:)
  logical, save :: filesadded = .false.

contains

  pure integer function namehash(n)
    character(len=8), intent(in) :: n
    integer :: i
    namehash = 5381
    do i = 1, 8
      namehash = ieor(namehash * 33, iachar(n(i:i)))
    end do
    namehash = iand(ieor(namehash, shiftr(namehash, 13)), hsize - 1)
  end function

  pure function basename(p) result(s)
    character(len=*), intent(in) :: p
    character(len=:), allocatable :: s
    s = p(index(p, '/', back=.true.) + 1:)
  end function

  function getname8(b, p) result(s)
    integer(b1), intent(in) :: b(:)
    integer, intent(in) :: p
    character(len=8) :: s
    integer :: i, c
    s = ' '
    do i = 1, 8
      c = iand(int(b(p+i-1)), 255)
      if (c == 0) exit
      s(i:i) = achar(c)
    end do
    s = upper(s)
  end function

  logical function add_file(name) result(ok)
    character(len=*), intent(in) :: name
    type(lump_t), allocatable :: t(:)
    character(len=:), allocatable :: nm, base
    integer :: n, dir, i, k, h, cap
    nm = name
    if (len(nm) > 0) then
      if (nm(1:1) == '~') nm = nm(2:)
    end if
    ok = .false.
    if (numfiles >= size(files)) call fatal('too many files')
    if (.not. load_file(nm, files(numfiles+1)%b)) then
      write (error_unit, '(a)') " couldn't open " // nm
      return
    end if
    ok = .true.
    numfiles = numfiles + 1
    files(numfiles)%name = nm
    associate (b => files(numfiles)%b)
      base = lower(nm(max(1, len(nm)-2):))
      if (base /= 'wad') then
        n = 1
      else
        if (size(b) < 12) call fatal('Wad file ' // nm // ' is too short')
        n = s32(b, 1)
        if (n /= s32([integer(b1) :: 73,87,65,68], 1) .and. n /= s32([integer(b1) :: 80,87,65,68], 1)) &
          call fatal("Wad file " // nm // " doesn't have IWAD or PWAD id")
        n = s32(b, 5); dir = s32(b, 9)
        if (u8(b, 1) == 80 .and. n > 4046) call fatal('PWAD ' // nm // ' has more than 4046 lumps')
        if (n < 0 .or. dir < 0 .or. int(dir, i8) + 16_i8*n > size(b)) call fatal('Wad file ' // nm // ' has a broken directory')
      end if
      if (.not. allocated(lumps)) then
        allocate (lumps(0:n+63), hnext(0:n+63))
      else if (numlumps + n > size(lumps)) then
        cap = 2*(numlumps + n)
        allocate (t(0:cap-1)); t(0:numlumps-1) = lumps(0:numlumps-1)
        call move_alloc(t, lumps)
        deallocate (hnext); allocate (hnext(0:cap-1))
        hhead = -1
        do i = 0, numlumps - 1
          h = namehash(lumps(i)%name)
          hnext(i) = hhead(h); hhead(h) = i
        end do
      end if
      do i = 0, n - 1
        k = numlumps
        if (base /= 'wad') then
          nm = basename(nm)
          if (index(nm, '.') > 0) nm = nm(:index(nm, '.')-1)
          lumps(k)%name = upper(nm)
          lumps(k)%pos = 0; lumps(k)%size = size(b)
        else
          lumps(k)%pos = s32(b, dir+1+16*i)
          lumps(k)%size = s32(b, dir+5+16*i)
          lumps(k)%name = getname8(b, dir+9+16*i)
        end if
        lumps(k)%fil = numfiles
        h = namehash(lumps(k)%name)
        hnext(k) = hhead(h); hhead(h) = k
        numlumps = numlumps + 1
      end do
    end associate
  end function

  integer function find_lump(name) result(l)
    character(len=*), intent(in) :: name
    character(len=8) :: n
    n = name
    n = upper(n)
    l = hhead(namehash(n))
    do while (l >= 0)
      if (lumps(l)%name == n) return
      l = hnext(l)
    end do
  end function

  integer function get_lump(name) result(l)
    character(len=*), intent(in) :: name
    l = find_lump(name)
    if (l < 0) call fatal('lump ' // trim(name) // ' not found')
  end function

  ! The bytes of a lump, index 1 is its first byte
  function lump_data(l) result(p)
    integer, intent(in) :: l
    integer(b1), pointer, contiguous :: p(:)
    if (l < 0 .or. l >= numlumps) call fatal('lump number out of range: ' // itoa(l))
    if (lumps(l)%size > 0) then
      if (lumps(l)%pos < 0 .or. int(lumps(l)%pos, i8) + lumps(l)%size > size(files(lumps(l)%fil)%b)) &
        call fatal('lump ' // trim(lumps(l)%name) // ' lies beyond the end of its file')
    end if
    p => files(lumps(l)%fil)%b(lumps(l)%pos+1 : lumps(l)%pos+max(0, lumps(l)%size))
  end function
end module wad
