! Textures, flats, sprites and colors (chapter 03 §4).
module m_res
  use m_wad
  implicit none
  public
  type tpatch_t
    integer :: ox, oy, lmp
  end type tpatch_t
  type tex_t
    character(len=8) :: name = ''
    integer :: w = 0, h = 0, np = 0, mask = 0, csize = 0
    type(tpatch_t), allocatable :: p(:)
    integer, allocatable :: clump(:), cofs(:)              ! where each column is: a lump, or -1 for the composite
    integer(int8), allocatable :: comp(:)                  ! composite, 0-based, with what follows it in memory
    integer(int16), allocatable :: px(:, :)                ! clean picture (row, column), -1 is transparent
    logical :: holes = .false.
  end type tex_t
  type(tex_t), allocatable, target :: tex(:)
  integer :: ntex = 0
  type pic_t                                               ! a picture in the patch format
    integer :: w = 0, h = 0, lo = 0, to = 0
    integer(int8), allocatable :: b(:)                     ! 0-based bytes of the lump, padded with zeros
    integer(int16), allocatable :: px(:, :)                ! clean picture (row, column), -1 is transparent
    integer(int16), allocatable :: rk(:, :)                ! when each pixel gets orange on a monster, 0 to 255
    integer(int16) :: pt(0:255, 2) = 0                     ! its colors as orange and as blue paint
    logical :: ptmade = .false.
  end type pic_t
  type(pic_t), allocatable, target :: pic(:)
  type flat_t
    integer(int8) :: b(0:4095)
  end type flat_t
  type flatp_t
    type(flat_t), pointer :: p => null()
  end type flatp_t
  type(flatp_t), allocatable :: flatc(:)
  type frame_t
    integer :: rot = -1                                    ! -1 none yet, 0 one view, 1 eight views
    integer :: lmp(0:7) = -1
    logical :: flip(0:7) = .false.
  end type frame_t
  type sprite_t
    integer :: n = 0
    type(frame_t) :: f(0:28)
  end type sprite_t
  type(sprite_t), target :: spr(0:NUMSPR-1)
  integer :: firstflat = 0, lastflat = 0, skyflat = 0, skytex = 0
  integer, allocatable :: textrans(:), flattrans(:)
  integer :: cmap(0:255, 0:33), pal(3, 0:255, 0:13)
  logical :: files_added = .false.
contains
  function getpic(n) result(p)                             ! the picture of a lump
    integer, intent(in) :: n
    type(pic_t), pointer :: p
    integer(int8), pointer, contiguous :: b(:)
    integer :: sz, x, o, r, c, k
    p => pic(n)
    if (allocated(p%b)) return
    b => ldata(n); sz = size(b)
    allocate (p%b(0:max(sz, 16) + 300)); p%b = 0
    if (sz > 0) p%b(0:sz-1) = b
    if (sz < 8) then; allocate (p%px(0:0, 0:0)); p%px = -1; return; end if
    p%w = i16(p%b, 1); p%h = i16(p%b, 3); p%lo = i16(p%b, 5); p%to = i16(p%b, 7)
    if (p%w < 0 .or. p%w > 4096 .or. p%h < 0 .or. p%h > 4096 .or. 8 + 4*p%w > sz) then
      p%w = 0; p%h = 0; allocate (p%px(0:0, 0:0)); p%px = -1; return
    end if
    allocate (p%px(0:max(p%h-1, 0), 0:max(p%w-1, 0))); p%px = -1
    do x = 0, p%w-1
      o = i32(p%b, 9 + 4*x)
      do while (o >= 0 .and. o < sz)
        r = u8(p%b(o)); if (r == 255) exit
        c = u8(p%b(min(o+1, sz-1)))
        do k = 0, c-1
          if (r + k < p%h .and. o + 3 + k < sz) p%px(r+k, x) = int(u8(p%b(o+3+k)), int16)
        end do
        o = o + c + 4
      end do
    end do
  end function getpic
  function getpicn(name) result(p)
    character(len=*), intent(in) :: name
    type(pic_t), pointer :: p
    p => getpic(getlump(name))
  end function getpicn
  subroutine init_res()
    integer :: i, j, k, n, o, m, np, npn, l
    integer(int8), pointer, contiguous :: t(:), pn(:), b(:)
    integer, allocatable :: plump(:)
    character(len=8) :: nm
    allocate (pic(0:nlumps-1))
    pn => ldata(getlump('PNAMES')); npn = i32(pn, 1)
    allocate (plump(0:max(npn-1, 0)))
    do i = 0, npn-1
      plump(i) = findlump(str8(pn, 5 + 8*i))
    end do
    ntex = 0
    do i = 1, 2
      if (i == 2) then; if (findlump('TEXTURE2') < 0) exit; end if
      t => ldata(getlump(merge('TEXTURE1', 'TEXTURE2', i == 1))); ntex = ntex + i32(t, 1)
    end do
    allocate (tex(0:ntex-1), textrans(0:ntex))
    k = 0
    do i = 1, 2
      if (i == 2) then; if (findlump('TEXTURE2') < 0) exit; end if
      t => ldata(getlump(merge('TEXTURE1', 'TEXTURE2', i == 1))); n = i32(t, 1)
      do j = 0, n-1
        o = i32(t, 5 + 4*j); if (o > size(t) .or. o < 0) call fatal('R_InitTextures: bad texture directory')
        associate (x => tex(k))
          x%name = str8(t, o+1); x%w = i16(t, o+13); x%h = i16(t, o+15); np = i16(t, o+21)
          x%np = np; allocate (x%p(np))
          do m = 1, np
            x%p(m)%ox = i16(t, o+23+10*(m-1)); x%p(m)%oy = i16(t, o+25+10*(m-1)); l = i16(t, o+27+10*(m-1))
            x%p(m)%lmp = -1
            if (l >= 0 .and. l < npn) x%p(m)%lmp = plump(l)
            if (x%p(m)%lmp < 0) call fatal('R_InitTextures: Missing patch in texture '//x%name)
          end do
          x%mask = 1
          do while (x%mask*2 <= x%w); x%mask = x%mask*2; end do
          x%mask = x%mask - 1
        end associate
        textrans(k) = k; k = k + 1
      end do
    end do
    firstflat = getlump('F_START') + 1; lastflat = getlump('F_END') - 1
    allocate (flattrans(0:max(lastflat-firstflat, 0)), flatc(0:nlumps-1))
    do i = 0, ubound(flattrans, 1); flattrans(i) = i; end do
    skyflat = flatnum('F_SKY1')
    b => ldata(getlump('COLORMAP'))
    do i = 0, min(size(b), 34*256)-1; cmap(mod(i, 256), i/256) = u8(b(i+1)); end do
    b => ldata(getlump('PLAYPAL'))
    do i = 0, min(size(b)/3, 14*256)-1
      do j = 1, 3; pal(j, mod(i, 256), i/256) = u8(b(3*i+j)); end do
    end do
    call init_sprites()
    nm = ''
  end subroutine init_res
  pure function str8(b, p) result(r)
    integer(int8), intent(in) :: b(:)
    integer, intent(in) :: p
    character(len=8) :: r
    integer :: i
    r = ''
    do i = 0, 7
      if (b(p+i) == 0) exit
      r(i+1:i+1) = achar(iand(int(b(p+i)), 127))
    end do
    r = upper(r)
  end function str8
  integer function flatnum(name)
    character(len=*), intent(in) :: name
    flatnum = getlump(name) - firstflat
  end function flatnum
  integer function texnum(name)
    character(len=*), intent(in) :: name
    character(len=8) :: n
    if (name(1:1) == '-') then; texnum = 0; return; end if
    texnum = texfind(name)
    if (texnum < 0) then; n = name; call fatal('R_TextureNumForName: '//trim(n)//' not found'); end if
  end function texnum
  integer function texfind(name)
    character(len=*), intent(in) :: name
    character(len=8) :: n
    n = name; n = upper(n)
    do texfind = 0, ntex-1
      if (tex(texfind)%name == n) return
    end do
    texfind = -1
  end function texfind
  function flatpx(num) result(p)                           ! the 4096 pixels of a flat, by its number (animation already applied)
    integer, intent(in) :: num
    integer(int8), pointer, contiguous :: p(:)
    integer(int8), pointer, contiguous :: b(:)
    integer :: l, n
    l = max(0, min(nlumps-1, firstflat + num))
    if (.not. associated(flatc(l)%p)) then
      allocate (flatc(l)%p); flatc(l)%p%b = 0
      b => ldata(l); n = min(4096, size(b)); if (n > 0) flatc(l)%p%b(0:n-1) = b(1:n)
    end if
    p(0:) => flatc(l)%p%b
  end function flatpx
  pure integer function ftrans(num)
    integer, intent(in) :: num
    ftrans = num
    if (num >= 0 .and. num <= ubound(flattrans, 1)) ftrans = flattrans(num)
  end function ftrans
  ! builds the columns of a texture
  subroutine gentex(t)
    integer, intent(in) :: t
    integer, allocatable :: cnt(:)
    integer :: x, i, x1, x2, n, pos, c, o, sz, r, k
    type(pic_t), pointer :: p
    associate (a => tex(t))
      if (allocated(a%clump)) return
      allocate (a%clump(0:max(a%w-1, 0)), a%cofs(0:max(a%w-1, 0)), cnt(0:max(a%w-1, 0))); a%clump = -1; a%cofs = 0; cnt = 0
      do i = 1, a%np
        p => getpic(a%p(i)%lmp)
        do x = max(a%p(i)%ox, 0), min(a%p(i)%ox + p%w, a%w)-1
          cnt(x) = iand(cnt(x) + 1, 255); a%clump(x) = a%p(i)%lmp
          a%cofs(x) = iand(i32(p%b, 9 + 4*(x - a%p(i)%ox)) + 3, 65535)
        end do
      end do
      a%csize = 0
      do x = 0, a%w-1
        if (cnt(x) == 0) then
          a%clump(x) = -1; a%cofs(x) = 0
          exit
        end if
        if (cnt(x) > 1) then
          a%clump(x) = -1; a%cofs(x) = iand(a%csize, 65535)
          if (a%csize > 65536 - a%h) call fatal('R_GenerateLookup: texture '//trim(a%name)//' is >64k')
          a%csize = a%csize + a%h
        end if
      end do
      n = iand(a%csize + 7, not(7))
      allocate (a%comp(0:n + 400)); a%comp = 0
      do i = 1, a%np
        p => getpic(a%p(i)%lmp)
        x1 = a%p(i)%ox; x2 = min(x1 + p%w, a%w)
        do x = max(x1, 0), x2-1
          if (a%clump(x) >= 0) cycle
          o = i32(p%b, 9 + 4*(x-x1)); sz = size(p%b)
          do while (o >= 0 .and. o < sz - 4)
            r = u8(p%b(o)); if (r == 255) exit
            c = u8(p%b(o+1)); pos = a%p(i)%oy + r; k = c
            if (pos < 0) then; k = k + pos; pos = 0; end if
            if (pos + k > a%h) k = a%h - pos
            if (k > 0) a%comp(a%cofs(x)+pos:a%cofs(x)+pos+k-1) = p%b(o+3:o+2+k)
            o = o + c + 4
          end do
        end do
      end do
      call put32(n, n + 40); call put32(n + 16, 1); call put32(n + 20, int(z'1D4A11'))
      ! the clean picture
      allocate (a%px(0:max(a%h-1, 0), 0:max(a%w-1, 0))); a%px = -1
      do i = 1, a%np
        p => getpic(a%p(i)%lmp)
        do x = max(a%p(i)%ox, 0), min(a%p(i)%ox + p%w, a%w)-1
          do r = max(0, a%p(i)%oy), min(a%h, a%p(i)%oy + p%h)-1
            if (p%px(r - a%p(i)%oy, x - a%p(i)%ox) >= 0) a%px(r, x) = p%px(r - a%p(i)%oy, x - a%p(i)%ox)
          end do
        end do
      end do
      a%holes = any(a%px < 0)
    end associate
  contains
    subroutine put32(p4, v)
      integer, intent(in) :: p4, v
      integer :: q
      do q = 0, 3; tex(t)%comp(p4+q) = int(iand(shiftr(v, 8*q), 255), int8); end do
    end subroutine put32
  end subroutine gentex
  subroutine init_sprites()
    integer :: s, l, s0, s1, l2
    character(len=8) :: n
    s0 = getlump('S_START') + 1; s1 = getlump('S_END') - 1
    do s = 0, NUMSPR-1
      do l = s0, s1
        n = lump(l)%name
        if (n(1:4) /= spr_name(s)) cycle
        l2 = l; if (files_added) l2 = getlump(n)
        call inst(s, l2, n(5:5), n(6:6), .false.)
        if (n(7:7) /= ' ') call inst(s, l, n(7:7), n(8:8), .true.)
      end do
      do l = 0, spr(s)%n-1
        if (spr(s)%f(l)%rot < 0) call fatal('R_InitSprites: No patches found for '//spr_name(s)//' frame '//achar(65+l))
        if (spr(s)%f(l)%rot == 1 .and. any(spr(s)%f(l)%lmp < 0)) call fatal('R_InitSprites: Sprite '//spr_name(s)//' frame '//achar(65+l)//' is missing rotations')
      end do
    end do
  contains
    subroutine inst(s, l, fc, rc, flip)
      integer, intent(in) :: s, l
      character(len=1), intent(in) :: fc, rc
      logical, intent(in) :: flip
      integer :: f, r
      f = iachar(fc) - 65; r = iachar(rc) - 48
      if (f < 0 .or. f > 28 .or. r < 0 .or. r > 8) call fatal('R_InstallSpriteLump: Bad frame characters in lump '//lump(l)%name)
      spr(s)%n = max(spr(s)%n, f+1)
      associate (a => spr(s)%f(f))
        if (r == 0) then
          if (a%rot >= 0) call fatal('R_InitSprites: Sprite '//spr_name(s)//' frame '//fc//' has rotations and a rot=0 lump')
          a%rot = 0; a%lmp = l; a%flip = flip
        else
          if (a%rot == 0) call fatal('R_InitSprites: Sprite '//spr_name(s)//' frame '//fc//' has rotations and a rot=0 lump')
          a%rot = 1
          if (a%lmp(r-1) >= 0) call fatal('R_InitSprites: Sprite '//spr_name(s)//' : '//fc//' : '//rc//' has two lumps mapped to it')
          a%lmp(r-1) = l; a%flip(r-1) = flip
        end if
      end associate
    end subroutine inst
  end subroutine init_sprites
end module m_res
