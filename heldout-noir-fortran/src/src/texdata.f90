! Textures, flats, sprites and light tables (chapter 03 section 4, chapter 09 section 7)
module texdata
  use state
  use wad
  implicit none
  public

  type texpatch_t
    integer :: x = 0, y = 0, lump = -1
  end type
  type texture_t
    character(len=8) :: name = ' '
    integer :: width = 0, height = 0, mask = 0, npatch = 0
    type(texpatch_t), allocatable :: p(:)
    logical :: ready = .false.
    integer, allocatable :: collump(:), colofs(:)        ! lump -1: put together
    integer(b1), allocatable :: comp(:)                  ! the put-together columns, from 0
    integer :: compsize = 0
    integer(b1), allocatable :: pix(:,:)                 ! the 128 rows that walls read, per column
  end type
  type(texture_t), allocatable, save, target :: textures(:)
  integer, save :: numtextures = 0
  integer, allocatable, save :: textrans(:), flattrans(:)
  integer, save :: firstflat = 0, numflats = 0
  type flat_t
    integer(b1), allocatable :: p(:)
  end type
  type(flat_t), allocatable, save, target :: flatcache(:)

  type spriteframe_t
    integer :: rotate = -1                               ! -1 none, 0 one view, 1 eight views
    integer :: lump(0:7) = -1
    logical :: flip(0:7) = .false.
  end type
  type sprite_t
    integer :: nframes = 0
    type(spriteframe_t), allocatable :: f(:)
  end type
  type(sprite_t), save, target :: spritedefs(0:numsprites-1)
  integer, save :: colormaps(0:255, 0:33)

contains

  subroutine init_texdata()
    call init_textures()
    call init_flats()
    call init_colormaps()
    call init_sprites()
  end subroutine

  subroutine init_textures()
    integer(b1), pointer, contiguous :: pn(:), t(:)
    integer, allocatable :: patchlump(:)
    integer :: np, n1, n2, i, k, j, o, l2, nt, pass, e
    pn => lump_data(get_lump('PNAMES'))
    np = s32(pn, 1)
    allocate (patchlump(0:max(0, np-1)))
    do i = 0, np - 1
      patchlump(i) = find_lump(getname8(pn, 5 + 8*i))
    end do
    t => lump_data(get_lump('TEXTURE1'))
    n1 = s32(t, 1); n2 = 0
    l2 = find_lump('TEXTURE2')
    if (l2 >= 0) then
      t => lump_data(l2)
      n2 = s32(t, 1)
    end if
    numtextures = n1 + n2
    allocate (textures(0:numtextures-1), textrans(0:numtextures-1))
    textrans = [(i, i = 0, numtextures-1)]
    nt = 0
    do pass = 1, 2
      if (pass == 1) t => lump_data(get_lump('TEXTURE1'))
      if (pass == 2) then
        if (l2 < 0) exit
        t => lump_data(l2)
      end if
      do i = 0, merge(n1, n2, pass == 1) - 1
        o = s32(t, 5 + 4*i)
        if (o > size(t)) call fatal('bad texture directory')
        associate (x => textures(nt))
          x%name = getname8(t, o+1)
          x%width = s16(t, o+13)
          x%height = s16(t, o+15)
          x%npatch = s16(t, o+21)
          allocate (x%p(x%npatch))
          do k = 1, x%npatch
            e = o + 23 + 10*(k-1)
            x%p(k)%x = s16(t, e)
            x%p(k)%y = s16(t, e+2)
            j = s16(t, e+4)
            if (j < 0 .or. j >= np) call fatal('Missing patch in texture ' // trim(x%name))
            x%p(k)%lump = patchlump(j)
            if (patchlump(j) < 0) call fatal('Missing patch in texture ' // trim(x%name))
          end do
          j = 1
          do while (j*2 <= x%width)
            j = j*2
          end do
          x%mask = j - 1
        end associate
        nt = nt + 1
      end do
    end do
  end subroutine

  ! Work out the columns of a texture
  subroutine prepare_texture(n)
    integer, intent(in) :: n
    integer(b1), pointer, contiguous :: p(:)
    integer, allocatable :: cnt(:)
    integer :: k, x, x1, x2, c, s, pos, num, src, r, total
    associate (t => textures(n))
      if (t%ready) return
      t%ready = .true.
      allocate (t%collump(0:t%width-1), t%colofs(0:t%width-1), cnt(0:t%width-1))
      cnt = 0; t%collump = -1; t%colofs = 0
      do k = 1, t%npatch
        p => lump_data(t%p(k)%lump)
        x1 = t%p(k)%x
        x2 = min(x1 + s16(p, 1), t%width)
        do x = max(x1, 0), x2 - 1
          cnt(x) = iand(cnt(x) + 1, 255)
          t%collump(x) = t%p(k)%lump
          t%colofs(x) = iand(s32(p, 9 + 4*(x - x1)) + 3, 65535)
        end do
      end do
      total = 0
      do x = 0, t%width - 1
        if (cnt(x) == 0) then
          write (error_unit, '(a)') 'R_GenerateLookup: column without a patch (' // trim(t%name) // ')'
          t%collump(x) = -1; t%colofs(x) = 0
          exit
        end if
        if (cnt(x) > 1) then
          t%collump(x) = -1
          t%colofs(x) = iand(total, 65535)
          if (total > 65536 - t%height) call fatal('texture ' // trim(t%name) // ' is >64k')
          total = total + t%height
        end if
      end do
      t%compsize = total
      r = iand(total + 7, not(7))
      allocate (t%comp(0:r+255))
      t%comp = 0_b1
      call put32(t%comp, r, r + 40)
      call put32(t%comp, r+16, 1)
      call put32(t%comp, r+20, int(z'1D4A11'))
      do k = 1, t%npatch
        p => lump_data(t%p(k)%lump)
        x1 = t%p(k)%x
        x2 = min(x1 + s16(p, 1), t%width)
        do x = max(x1, 0), x2 - 1
          if (t%collump(x) >= 0 .or. cnt(x) < 2) cycle
          c = s32(p, 9 + 4*(x - x1)) + 1
          do
            s = u8(p, c)
            if (s == 255) exit
            num = u8(p, c+1); src = c + 3
            pos = t%p(k)%y + s
            c = c + num + 4
            if (pos < 0) then
              num = num + pos
              pos = 0
            end if
            if (pos + num > t%height) num = t%height - pos
            if (num > 0) t%comp(t%colofs(x)+pos : t%colofs(x)+pos+num-1) = p(src:src+num-1)
          end do
        end do
      end do
      allocate (t%pix(0:127, 0:t%mask))
      do x = 0, t%mask
        if (t%collump(x) >= 0) then
          p => lump_data(t%collump(x))
          do k = 0, 127
            c = t%colofs(x) + k
            if (c < size(p)) then
              t%pix(k, x) = p(c + 1)
            else
              t%pix(k, x) = 0_b1
            end if
          end do
        else
          do k = 0, 127
            c = t%colofs(x) + k
            if (c <= ubound(t%comp, 1)) then
              t%pix(k, x) = t%comp(c)
            else
              t%pix(k, x) = 0_b1
            end if
          end do
        end if
      end do
    end associate
  end subroutine

  subroutine put32(b, o, v)
    integer(b1), intent(inout) :: b(0:)
    integer, intent(in) :: o, v
    integer :: i
    do i = 0, 3
      b(o+i) = int(sext8(iand(shiftr(v, 8*i), 255)), b1)
    end do
  end subroutine

  integer function check_texture(name) result(n)
    character(len=*), intent(in) :: name
    character(len=8) :: u
    u = name
    if (u(1:1) == '-') then
      n = 0
      return
    end if
    u = upper(u)
    do n = 0, numtextures - 1
      if (textures(n)%name == u) return
    end do
    n = -1
  end function

  integer function texture_num(name) result(n)
    character(len=*), intent(in) :: name
    n = check_texture(name)
    if (n < 0) call fatal('texture ' // trim(name) // ' not found')
  end function

  integer function flat_num(name) result(n)
    character(len=*), intent(in) :: name
    n = find_lump(name)
    if (n < 0) call fatal('flat ' // trim(name) // ' not found')
    n = n - firstflat
  end function

  subroutine init_flats()
    integer :: i
    firstflat = get_lump('F_START') + 1
    numflats = get_lump('F_END') - firstflat
    allocate (flattrans(0:max(0, numflats)), flatcache(-firstflat:numlumps-firstflat))
    flattrans = [(i, i = 0, max(0, numflats))]
    skyflatnum = flat_num('F_SKY1')
  end subroutine

  ! flats can lie outside the range; those are never animated
  integer function flat_shown(n)
    integer, intent(in) :: n
    flat_shown = n
    if (n >= 0 .and. n < numflats) flat_shown = flattrans(n)
  end function

  function flat_data(n) result(p)
    integer, intent(in) :: n
    integer(b1), pointer, contiguous :: p(:), d(:)
    integer :: k
    if (.not. allocated(flatcache(n)%p)) then
      allocate (flatcache(n)%p(0:4095))
      d => lump_data(n + firstflat)
      k = min(4096, size(d))
      flatcache(n)%p = 0_b1
      flatcache(n)%p(0:k-1) = d(1:k)
    end if
    p => flatcache(n)%p
  end function

  subroutine init_colormaps()
    integer(b1), pointer, contiguous :: p(:)
    integer :: i
    p => lump_data(get_lump('COLORMAP'))
    if (size(p) < 8704) call fatal('COLORMAP is too short')
    do i = 0, 34*256 - 1
      colormaps(iand(i, 255), i/256) = u8(p, i+1)
    end do
  end subroutine

  subroutine init_sprites()
    type(spriteframe_t) :: f(0:28)
    integer :: s, first, last, l, use, maxf, i
    character(len=8) :: n
    character(len=4), allocatable :: pre(:)
    first = get_lump('S_START') + 1
    last = get_lump('S_END') - 1
    allocate (pre(first:max(first, last)))
    do l = first, last
      pre(l) = lumps(l)%name(1:4)
    end do
    do s = 0, numsprites - 1
      f = spriteframe_t()
      maxf = -1
      do l = first, last
        if (pre(l) /= sprnames(s)) cycle
        n = lumps(l)%name
        use = l
        if (filesadded) use = get_lump(n)
        call install(use, iachar(n(5:5)) - 65, iachar(n(6:6)) - 48, .false.)
        if (n(7:7) /= ' ') call install(l, iachar(n(7:7)) - 65, iachar(n(8:8)) - 48, .true.)
      end do
      spritedefs(s)%nframes = maxf + 1
      do i = 0, maxf
        if (f(i)%rotate == -1) call fatal('No patches found for ' // sprnames(s) // ' frame ' // achar(i+65))
        if (f(i)%rotate == 1) then
          if (any(f(i)%lump < 0)) call fatal('Sprite ' // sprnames(s) // ' frame ' // achar(i+65) // ' is missing rotations')
        end if
      end do
      allocate (spritedefs(s)%f(0:max(0, maxf)))
      if (maxf >= 0) spritedefs(s)%f(0:maxf) = f(0:maxf)
    end do
  contains
    subroutine install(lump, frame, rot, flipped)
      integer, intent(in) :: lump, frame, rot
      logical, intent(in) :: flipped
      if (frame < 0 .or. frame >= 29 .or. rot < 0 .or. rot > 8) call fatal('Bad frame characters in lump ' // lumps(lump)%name)
      maxf = max(maxf, frame)
      if (rot == 0) then
        if (f(frame)%rotate == 0) call fatal('Sprite ' // sprnames(s) // ' has multiple rot=0 lumps')
        if (f(frame)%rotate == 1) call fatal('Sprite ' // sprnames(s) // ' has rotations and a rot=0 lump')
        f(frame)%rotate = 0
        f(frame)%lump = lump
        f(frame)%flip = flipped
        return
      end if
      if (f(frame)%rotate == 0) call fatal('Sprite ' // sprnames(s) // ' has rotations and a rot=0 lump')
      f(frame)%rotate = 1
      if (f(frame)%lump(rot-1) /= -1) call fatal('Sprite ' // sprnames(s) // ' has two lumps mapped to one view')
      f(frame)%lump(rot-1) = lump
      f(frame)%flip(rot-1) = flipped
    end subroutine
  end subroutine
end module texdata
