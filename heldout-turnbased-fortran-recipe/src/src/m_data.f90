! Chapter 03 sec. 2-4: map loading, textures, flats, sprites, palette, colormaps, player colors;
! chapter 08 sec. 10/11.1 tables that are built at startup (switch list, animation cycles);
! chapter 05 sec. 1.3 subsector of a point.
module m_data
  use iso_fortran_env, only: int8, int16, int32, int64
  use m_fixed
  use m_defs
  use m_wad
  implicit none
  private
  public :: texture_t, texpatch_t, textures, spriteframe_t, spritedef_t, sprites, playpal, colormaps, translationtables
  public :: d_init_data, d_loadmap, r_texturenumforname, r_checktexturenumforname, r_flatnumforname, &
            r_texcolumn, r_texcolumn_fill, r_pointonside, r_pointinsubsector, flat_lump, d_init_switchlist, &
            d_init_picanims, numcolormaps, map_lumpname, d_init_flats_sprites_only

  type :: texpatch_t
    integer(int32) :: originx = 0, originy = 0
    integer(int32) :: patch = -1            ! lump number
  end type texpatch_t

  type :: texture_t
    character(len=8) :: name = ' '          ! upper case
    integer(int32) :: width = 0, height = 0
    integer(int32) :: widthmask = 0         ! largest power of two <= width, minus 1 (03 sec. 4.2)
    integer(int32) :: patchcount = 0
    type(texpatch_t), allocatable :: patches(:)    ! (1:patchcount)
    integer(int32), allocatable :: columnlump(:)   ! (0:width-1) patch lump of a one-patch column, -1 put together
    integer(int32), allocatable :: columnofs(:)    ! (0:width-1) 16-bit offset: in the patch lump (+3), or in composite
    integer(int32) :: compositesize = 0            ! bytes of put-together columns
    integer(int8), allocatable :: composite(:)     ! (0:...) put-together columns + the tail of 09 sec. 7
  end type texture_t

  type :: spriteframe_t
    integer(int32) :: rotate = -1           ! -1 none yet, 0 one view, 1 eight views
    integer(int32) :: lump(0:7) = -1        ! absolute lump numbers per view (view 1 = index 0)
    logical :: flip(0:7) = .false.
  end type spriteframe_t

  type :: spritedef_t
    integer(int32) :: numframes = 0
    type(spriteframe_t), allocatable :: frames(:)  ! (0:numframes-1)
  end type spritedef_t

  type(texture_t), allocatable, target, save :: textures(:)        ! (0:numtextures-1)
  type(spritedef_t), allocatable, save :: sprites(:)               ! (0:NUMSPRITES-1)
  integer(int32), save :: playpal(0:2, 0:255, 0:13) = 0            ! (rgb, color, palette)
  integer(int32), save :: numcolormaps = 34
  integer(int8), allocatable, save :: colormaps(:, :)              ! (0:255, 0:33)
  integer(int8), save :: translationtables(0:255, 1:3)             ! players 1..3 (03 sec. 4.7)

contains

  ! ====================================================================== startup
  !> all picture data and startup tables: palette, colormaps, translations, textures, flats, sprites,
  !> switch list (08 sec. 10), animation cycles (08 sec. 11.1), sky flat.
  subroutine d_init_data()
    call init_palette()
    call init_textures()
    call d_init_flats_sprites_only()
    call d_init_switchlist()
    call d_init_picanims()
    skyflatnum = r_flatnumforname('F_SKY1')
  end subroutine d_init_data

  subroutine d_init_flats_sprites_only()
    integer(int32) :: i
    firstflat = w_getnumforname('F_START') + 1
    lastflat = w_getnumforname('F_END') - 1
    numflats = lastflat - firstflat + 1
    if (allocated(flattranslation)) deallocate (flattranslation)
    allocate (flattranslation(0:max(numflats, 1)))
    do i = 0, ubound(flattranslation, 1)
      flattranslation(i) = i
    end do
    firstspritelump = w_getnumforname('S_START') + 1
    lastspritelump = w_getnumforname('S_END') - 1
    numspritelumps = lastspritelump - firstspritelump + 1
    call init_sprites()
  end subroutine d_init_flats_sprites_only

  subroutine init_palette()
    integer(int8), pointer :: p(:)
    integer(int32) :: i, c, k, l
    l = w_getnumforname('PLAYPAL')
    p => w_lump(l)
    do k = 0, 13
      do c = 0, 255
        do i = 0, 2
          if (k * 768 + c * 3 + i < size(p)) playpal(i, c, k) = rd_u8(p, k * 768 + c * 3 + i)
        end do
      end do
    end do
    l = w_getnumforname('COLORMAP')
    p => w_lump(l)
    if (allocated(colormaps)) deallocate (colormaps)
    allocate (colormaps(0:255, 0:33))
    colormaps = 0
    do k = 0, 33
      do c = 0, 255
        if (k * 256 + c < size(p)) colormaps(c, k) = p(k * 256 + c)
      end do
    end do
    ! 03 sec. 4.7: greens 112..127 -> gray 96.., brown 64.., red 32..
    do i = 0, 255
      if (i >= 112 .and. i <= 127) then
        translationtables(i, 1) = int(96 + iand(i, 15), int8)
        translationtables(i, 2) = int(64 + iand(i, 15), int8)
        translationtables(i, 3) = int(32 + iand(i, 15), int8)
      else
        translationtables(i, 1:3) = int(i, int8)
      end if
    end do
  end subroutine init_palette

  ! ---------------------------------------------------------------------- textures (03 sec. 4.2, 4.3)
  subroutine init_textures()
    integer(int8), pointer :: pn(:), t1(:), t2(:), tx(:)
    integer(int32), allocatable :: patchlookup(:)
    integer(int32) :: nummappatches, i, j, n1, n2, l1, l2, maxoff, offset, dirbase, k, mp
    character(len=8) :: nm

    pn => w_lump(w_getnumforname('PNAMES'))
    nummappatches = rd_s32(pn, 0)
    allocate (patchlookup(0:max(nummappatches - 1, 0)))
    do i = 0, nummappatches - 1
      nm = name8(rd_name(pn, 4 + 8 * i, 8))
      patchlookup(i) = w_checknumforname(nm)
    end do

    l1 = w_getnumforname('TEXTURE1')
    t1 => w_lump(l1)
    n1 = rd_s32(t1, 0)
    l2 = w_checknumforname('TEXTURE2')
    n2 = 0
    if (l2 >= 0) then
      t2 => w_lump(l2)
      n2 = rd_s32(t2, 0)
    end if
    numtextures = n1 + n2
    if (allocated(textures)) deallocate (textures)
    allocate (textures(0:max(numtextures - 1, 0)))

    do i = 0, numtextures - 1
      if (i < n1) then
        tx => t1; maxoff = w_lumplength(l1); dirbase = 4 + 4 * i
      else
        tx => t2; maxoff = w_lumplength(l2); dirbase = 4 + 4 * (i - n1)
      end if
      offset = rd_s32(tx, dirbase)
      if (offset > maxoff) call i_error('R_InitTextures: bad texture directory')
      associate (t => textures(i))
        t%name = name8(rd_name(tx, offset, 8))
        t%width = rd_s16(tx, offset + 12)
        t%height = rd_s16(tx, offset + 14)
        t%patchcount = rd_s16(tx, offset + 20)
        allocate (t%patches(max(t%patchcount, 0)))
        do j = 1, t%patchcount
          k = offset + 22 + 10 * (j - 1)
          t%patches(j)%originx = rd_s16(tx, k)
          t%patches(j)%originy = rd_s16(tx, k + 2)
          mp = rd_s16(tx, k + 4)
          if (mp < 0 .or. mp >= nummappatches) then
            t%patches(j)%patch = -1
          else
            t%patches(j)%patch = patchlookup(mp)
          end if
          if (t%patches(j)%patch == -1) call i_error('R_InitTextures: Missing patch in texture ' // trim(t%name))
        end do
        j = 1
        do while (j * 2 <= t%width)
          j = j * 2
        end do
        t%widthmask = j - 1
      end associate
      call generate_lookup(i)
    end do

    if (allocated(texturetranslation)) deallocate (texturetranslation)
    allocate (texturetranslation(0:numtextures))
    do i = 0, numtextures
      texturetranslation(i) = i
    end do
  end subroutine init_textures

  !> 03 sec. 4.2 "How columns are made" (R_GenerateLookup + R_GenerateComposite)
  subroutine generate_lookup(texnum)
    integer(int32), intent(in) :: texnum
    integer(int32), allocatable :: patchcount(:)
    integer(int8), pointer :: rp(:)
    integer(int32) :: j, x, x1, x2, w, n, csize
    type(texture_t), pointer :: t

    t => textures(texnum)
    w = max(t%width, 0)
    allocate (t%columnlump(0:max(w - 1, 0)), t%columnofs(0:max(w - 1, 0)), patchcount(0:max(w - 1, 0)))
    t%columnlump = -1          ! a column that no patch covers: use the first put-together column (09 sec. 7)
    t%columnofs = 0
    patchcount = 0
    do j = 1, t%patchcount
      rp => w_lump(t%patches(j)%patch)
      x1 = t%patches(j)%originx
      x2 = x1 + rd_s16(rp, 0)
      x = max(x1, 0)
      if (x2 > w) x2 = w
      do while (x < x2)
        patchcount(x) = iand(patchcount(x) + 1, 255)       ! kept as 8 bits
        t%columnlump(x) = t%patches(j)%patch
        t%columnofs(x) = iand(rd_s32(rp, 8 + 4 * (x - x1)) + 3, 65535)
        x = x + 1
      end do
    end do

    csize = 0
    do x = 0, w - 1
      if (patchcount(x) == 0) then
        ! the steps after this one stop. A column that no patch touched keeps columnlump -1 / offset 0:
        ! "undefined, use the first put-together column" (09 sec. 7)
        write (*, '(a)') 'R_GenerateLookup: column without a patch (' // trim(t%name) // ')'
        exit
      end if
      if (patchcount(x) > 1) then
        t%columnlump(x) = -1
        t%columnofs(x) = csize
        if (csize > 65536 - t%height) call i_error('R_GenerateLookup: texture ' // itoa(texnum) // ' is >64k')
        csize = csize + t%height
      end if
    end do
    t%compositesize = csize

    ! composite buffer: columns, then the tail of 09 sec. 7 (n rounded up to 8: n+40 at n, 1 at n+16, 0x1D4A11 at n+20)
    n = iand(csize + 7, not(7))
    allocate (t%composite(0:n + 23))
    t%composite = 0
    call put32(t%composite, n, n + 40)
    call put32(t%composite, n + 16, 1)
    call put32(t%composite, n + 20, int(z'1D4A11', int32))
    if (csize == 0) return
    do j = 1, t%patchcount
      rp => w_lump(t%patches(j)%patch)
      x1 = t%patches(j)%originx
      x2 = x1 + rd_s16(rp, 0)
      x = max(x1, 0)
      if (x2 > w) x2 = w
      do while (x < x2)
        if (t%columnlump(x) < 0 .and. patchcount(x) > 1) then
          call draw_column_in_cache(rp, rd_s32(rp, 8 + 4 * (x - x1)), t%composite, t%columnofs(x), &
                                    t%patches(j)%originy, t%height)
        end if
        x = x + 1
      end do
    end do
  contains
    subroutine put32(b, ofs, v)
      integer(int8), intent(inout) :: b(0:)
      integer(int32), intent(in) :: ofs, v
      b(ofs) = int(iand(v, 255) - merge(256, 0, iand(v, 255) > 127), int8)
      b(ofs + 1) = int(iand(shiftr(v, 8), 255) - merge(256, 0, iand(shiftr(v, 8), 255) > 127), int8)
      b(ofs + 2) = int(iand(shiftr(v, 16), 255) - merge(256, 0, iand(shiftr(v, 16), 255) > 127), int8)
      b(ofs + 3) = int(iand(shiftr(v, 24), 255) - merge(256, 0, iand(shiftr(v, 24), 255) > 127), int8)
    end subroutine put32
  end subroutine generate_lookup

  !> R_DrawColumnInCache: copy the strips of a patch column into a put-together column
  subroutine draw_column_in_cache(rp, colofs, cache, base, originy, cachesize)
    integer(int8), intent(in) :: rp(0:)
    integer(int32), intent(in) :: colofs, base, originy, cachesize
    integer(int8), intent(inout) :: cache(0:)
    integer(int32) :: p, topdelta, count, position, src, k
    p = colofs
    do
      if (p < 0 .or. p >= size(rp)) exit
      topdelta = rd_u8(rp, p)
      if (topdelta == 255) exit
      if (p + 1 >= size(rp)) exit
      count = rd_u8(rp, p + 1)
      src = p + 3
      position = originy + topdelta
      if (position < 0) then
        count = count + position
        position = 0
      end if
      if (position + count > cachesize) count = cachesize - position
      do k = 0, count - 1
        if (src + k < size(rp)) then
          cache(base + position + k) = rp(src + k)
        else
          cache(base + position + k) = 0
        end if
      end do
      p = p + rd_u8(rp, p + 1) + 4
    end do
  end subroutine draw_column_in_cache

  !> 09 sec. 7: where column col of texture tex starts. src is a 0-based byte array (the patch's whole file,
  !> or the texture's composite buffer); the column's pixel i is src(ofs+i). Reading past ubound(src) gives 0.
  !> col is used as given (the caller applies widthmask for walls). For masked walls the strips start at ofs-3.
  subroutine r_texcolumn(tex, col, src, ofs)
    integer(int32), intent(in) :: tex, col
    integer(int8), pointer, intent(out) :: src(:)
    integer(int32), intent(out) :: ofs
    integer(int32) :: c, l
    type(texture_t), pointer :: t
    t => textures(tex)
    c = col
    if (c < 0 .or. c >= t%width) c = iand(c, t%widthmask)
    if (c < 0 .or. c >= t%width) c = 0
    l = t%columnlump(c)
    if (l >= 0) then
      src => w_filedata(l)
      ofs = lumpinfo(l)%filepos + t%columnofs(c)
    else
      src => t%composite
      ofs = t%columnofs(c)
    end if
  end subroutine r_texcolumn

  !> fill buf(0:n-1) with the bytes of a texture column (09 sec. 7 semantics; 0 past the data)
  subroutine r_texcolumn_fill(tex, col, buf)
    integer(int32), intent(in) :: tex, col
    integer(int8), intent(out) :: buf(0:)
    integer(int8), pointer :: src(:)
    integer(int32) :: ofs, i, hi
    call r_texcolumn(tex, col, src, ofs)
    hi = ubound(src, 1)
    do i = 0, size(buf) - 1
      if (ofs + i >= 0 .and. ofs + i <= hi) then
        buf(i) = src(ofs + i)
      else
        buf(i) = 0
      end if
    end do
  end subroutine r_texcolumn_fill

  !> 03 sec. 4.3: first texture with this name; '-' = 0; -1 if unknown
  integer(int32) function r_checktexturenumforname(name) result(n)
    character(len=*), intent(in) :: name
    character(len=8) :: nm
    if (len(name) > 0) then
      if (name(1:1) == '-') then
        n = 0
        return
      end if
    end if
    nm = name8(name)
    do n = 0, numtextures - 1
      if (textures(n)%name == nm) return
    end do
    n = -1
  end function r_checktexturenumforname

  !> as above; an unknown name is a fatal error
  integer(int32) function r_texturenumforname(name) result(n)
    character(len=*), intent(in) :: name
    n = r_checktexturenumforname(name)
    if (n == -1) call i_error('R_TextureNumForName: ' // trim(name8(name)) // ' not found')
  end function r_texturenumforname

  !> 03 sec. 4.4: flat number of a name: last lump with the name, minus firstflat. Unknown is fatal.
  integer(int32) function r_flatnumforname(name) result(n)
    character(len=*), intent(in) :: name
    integer(int32) :: l
    l = w_checknumforname(name)
    if (l == -1) call i_error('R_FlatNumForName: ' // trim(name8(name)) // ' not found')
    n = l - firstflat
  end function r_flatnumforname

  !> lump of the flat shown for flat number n (after animation)
  integer(int32) function flat_lump(n)
    integer(int32), intent(in) :: n
    if (n >= 0 .and. n <= ubound(flattranslation, 1)) then
      flat_lump = firstflat + flattranslation(n)
    else
      flat_lump = firstflat + n
    end if
  end function flat_lump

  ! ---------------------------------------------------------------------- sprites (03 sec. 4.5)
  subroutine init_sprites()
    type(spriteframe_t) :: sprtemp(0:28)
    integer(int32) :: i, l, maxframe, frame, rot, patched, r, c5, c6, c7, c8
    character(len=8) :: raw
    if (allocated(sprites)) deallocate (sprites)
    allocate (sprites(0:NUMSPRITES - 1))
    do i = 0, NUMSPRITES - 1
      sprtemp = spriteframe_t()
      maxframe = -1
      do l = firstspritelump, lastspritelump
        if (lumpinfo(l)%name(1:4) /= sprnames(i)) cycle
        raw = lumpinfo(l)%rawname
        c5 = iachar(raw(5:5)); c6 = iachar(raw(6:6)); c7 = iachar(raw(7:7)); c8 = iachar(raw(8:8))
        if (raw(5:5) == ' ') c5 = 0
        if (raw(6:6) == ' ') c6 = 0
        if (raw(7:7) == ' ') c7 = 0
        if (raw(8:8) == ' ') c8 = 0
        frame = c5 - iachar('A')
        rot = c6 - iachar('0')
        if (modifiedgame .and. gameversion /= GV_1_2) then   ! 16.6: version 1.2 uses every lump as found
          patched = w_getnumforname(lumpinfo(l)%name)
        else
          patched = l
        end if
        call install(patched, frame, rot, .false.)
        if (c7 /= 0) then
          frame = c7 - iachar('A')
          rot = c8 - iachar('0')
          call install(l, frame, rot, .true.)
        end if
      end do
      if (maxframe == -1) then
        sprites(i)%numframes = 0
        allocate (sprites(i)%frames(0:-1))
        cycle
      end if
      maxframe = maxframe + 1
      do frame = 0, maxframe - 1
        select case (sprtemp(frame)%rotate)
        case (-1)
          call i_error('R_InitSprites: No patches found for ' // sprnames(i) // ' frame ' // achar(frame + 65))
        case (0)
        case (1)
          do r = 0, 7
            if (sprtemp(frame)%lump(r) == -1) &
              call i_error('R_InitSprites: Sprite ' // sprnames(i) // ' frame ' // achar(frame + 65) // &
                           ' is missing rotations')
          end do
        end select
      end do
      sprites(i)%numframes = maxframe
      allocate (sprites(i)%frames(0:maxframe - 1))
      sprites(i)%frames(0:maxframe - 1) = sprtemp(0:maxframe - 1)
    end do
  contains
    subroutine install(lump, fr, rotation, flipped)
      integer(int32), intent(in) :: lump, fr, rotation
      logical, intent(in) :: flipped
      integer(int32) :: rr
      if (fr < 0 .or. fr >= 29 .or. rotation < 0 .or. rotation > 8) &
        call i_error('R_InstallSpriteLump: Bad frame characters in lump ' // trim(lumpinfo(lump)%rawname))
      if (fr > maxframe) maxframe = fr
      if (rotation == 0) then
        if (sprtemp(fr)%rotate == 0) call i_error('R_InitSprites: Sprite ' // sprnames(i) // ' frame ' // &
                                                  achar(fr + 65) // ' has multip rot=0 lump')
        if (sprtemp(fr)%rotate == 1) call i_error('R_InitSprites: Sprite ' // sprnames(i) // ' frame ' // &
                                                  achar(fr + 65) // ' has rotations and a rot=0 lump')
        sprtemp(fr)%rotate = 0
        do rr = 0, 7
          sprtemp(fr)%lump(rr) = lump
          sprtemp(fr)%flip(rr) = flipped
        end do
        return
      end if
      if (sprtemp(fr)%rotate == 0) call i_error('R_InitSprites: Sprite ' // sprnames(i) // ' frame ' // &
                                                achar(fr + 65) // ' has rotations and a rot=0 lump')
      sprtemp(fr)%rotate = 1
      rr = rotation - 1
      if (sprtemp(fr)%lump(rr) /= -1) call i_error('R_InitSprites: Sprite ' // sprnames(i) // ' : ' // &
                                                   achar(fr + 65) // ' : ' // achar(rotation + 48) // &
                                                   ' has two lumps mapped to it')
      sprtemp(fr)%lump(rr) = lump
      sprtemp(fr)%flip(rr) = flipped
    end subroutine install
  end subroutine init_sprites

  ! ---------------------------------------------------------------------- 08 sec. 10 / 11.1 startup tables
  !> switch textures: shareware game 1, registered/retail 1-2, Doom II all (decision 10)
  subroutine d_init_switchlist()
    integer(int32) :: episode, i
    episode = 1
    if (gamemode == GM_REGISTERED .or. gamemode == GM_RETAIL) episode = 2
    if (gamemode == GM_COMMERCIAL) episode = 3
    if (allocated(switchlist)) deallocate (switchlist)
    allocate (switchlist(2 * NUMSWITCHDEFS))
    numswitches = 0
    do i = 1, NUMSWITCHDEFS
      if (switch_game(i) <= episode) then
        switchlist(2 * numswitches + 1) = r_texturenumforname(switch_off(i))
        switchlist(2 * numswitches + 2) = r_texturenumforname(switch_on(i))
        numswitches = numswitches + 1
      end if
    end do
  end subroutine d_init_switchlist

  !> animation cycles
  subroutine d_init_picanims()
    integer(int32) :: i
    numanims = 0
    do i = 1, NUMANIMDEFS
      if (animdef_istexture(i)) then
        if (r_checktexturenumforname(animdef_first(i)) == -1) cycle
        numanims = numanims + 1
        anims(numanims)%istexture = .true.
        anims(numanims)%picnum = r_texturenumforname(animdef_last(i))
        anims(numanims)%basepic = r_texturenumforname(animdef_first(i))
      else
        if (w_checknumforname(animdef_first(i)) == -1) cycle
        numanims = numanims + 1
        anims(numanims)%istexture = .false.
        anims(numanims)%picnum = r_flatnumforname(animdef_last(i))
        anims(numanims)%basepic = r_flatnumforname(animdef_first(i))
      end if
      anims(numanims)%numpics = anims(numanims)%picnum - anims(numanims)%basepic + 1
      if (anims(numanims)%numpics < 2) call i_error('P_InitPicAnims: bad cycle from ' // trim(animdef_first(i)) // &
                                                    ' to ' // trim(animdef_last(i)))
      anims(numanims)%speed = animdef_speed(i)
    end do
  end subroutine d_init_picanims

  ! ====================================================================== maps (03 sec. 2)
  !> lump name of a map: MAPxx in Doom II, ExMy otherwise
  function map_lumpname(episode, map) result(s)
    integer(int32), intent(in) :: episode, map
    character(len=:), allocatable :: s
    character(len=8) :: buf
    if (gamemode == GM_COMMERCIAL) then
      write (buf, '(a,i2.2)') 'MAP', map
    else
      write (buf, '(a,i0,a,i0)') 'E', episode, 'M', map
    end if
    s = trim(buf)
  end function map_lumpname

  !> load the map whose name lump is lumpnum: all of 03 sec. 2 (the "map is loaded" step of 03 sec. 3).
  !> Fills the map arrays of m_defs, the sector line lists, centers, block ranges, blockmap, reject.
  !> Clears blocklinks; does not spawn anything.
  subroutine d_loadmap(lumpnum)
    integer(int32), intent(in) :: lumpnum
    call load_vertexes(lumpnum + 4)
    call load_sectors(lumpnum + 8)
    call load_sidedefs(lumpnum + 3)
    call load_linedefs(lumpnum + 2)
    call load_subsectors(lumpnum + 6)
    call load_nodes(lumpnum + 7)
    call load_segs(lumpnum + 5)
    call load_blockmap(lumpnum + 10)
    call group_lines()
    call load_reject(lumpnum + 9)
    call load_things(lumpnum + 1)
  end subroutine d_loadmap

  subroutine load_vertexes(l)
    integer(int32), intent(in) :: l
    integer(int8), pointer :: p(:)
    integer(int32) :: i
    p => w_lump(l)
    numvertexes = size(p) / 4
    if (allocated(vertexes)) deallocate (vertexes)
    allocate (vertexes(0:max(numvertexes - 1, 0)))
    do i = 0, numvertexes - 1
      vertexes(i)%x = shiftl(rd_s16(p, 4 * i), FRACBITS)
      vertexes(i)%y = shiftl(rd_s16(p, 4 * i + 2), FRACBITS)
    end do
  end subroutine load_vertexes

  subroutine load_sectors(l)
    integer(int32), intent(in) :: l
    integer(int8), pointer :: p(:)
    integer(int32) :: i, o
    p => w_lump(l)
    numsectors = size(p) / 26
    if (allocated(sectors)) deallocate (sectors)
    allocate (sectors(0:numsectors))
    do i = 0, numsectors - 1
      o = 26 * i
      sectors(i)%floorheight = shiftl(rd_s16(p, o), FRACBITS)
      sectors(i)%ceilingheight = shiftl(rd_s16(p, o + 2), FRACBITS)
      sectors(i)%floorpic = r_flatnumforname(rd_name(p, o + 4, 8))
      sectors(i)%ceilingpic = r_flatnumforname(rd_name(p, o + 12, 8))
      sectors(i)%lightlevel = rd_s16(p, o + 20)
      sectors(i)%special = rd_s16(p, o + 22)
      sectors(i)%tag = rd_s16(p, o + 24)
      sectors(i)%thinglist = 0
    end do
    ! the made-up sector of 03 sec. 2.5 (back sector of a two-sided seg without a back side)
    sectors(numsectors) = sector_t()
    sectors(numsectors)%floorheight = 1675863
    sectors(numsectors)%ceilingheight = 7341812
  end subroutine load_sectors

  subroutine load_sidedefs(l)
    integer(int32), intent(in) :: l
    integer(int8), pointer :: p(:)
    integer(int32) :: i, o
    p => w_lump(l)
    numsides = size(p) / 30
    if (allocated(sides)) deallocate (sides)
    allocate (sides(0:max(numsides - 1, 0)))
    do i = 0, numsides - 1
      o = 30 * i
      sides(i)%textureoffset = shiftl(rd_s16(p, o), FRACBITS)
      sides(i)%rowoffset = shiftl(rd_s16(p, o + 2), FRACBITS)
      sides(i)%toptexture = r_texturenumforname(rd_name(p, o + 4, 8))
      sides(i)%bottomtexture = r_texturenumforname(rd_name(p, o + 12, 8))
      sides(i)%midtexture = r_texturenumforname(rd_name(p, o + 20, 8))
      sides(i)%sector = rd_s16(p, o + 28)
    end do
  end subroutine load_sidedefs

  subroutine load_linedefs(l)
    integer(int32), intent(in) :: l
    integer(int8), pointer :: p(:)
    integer(int32) :: i, o
    p => w_lump(l)
    numlines = size(p) / 14
    if (allocated(lines)) deallocate (lines)
    allocate (lines(0:max(numlines - 1, 0)))
    do i = 0, numlines - 1
      o = 14 * i
      associate (ld => lines(i))
        ld = line_t()
        ld%flags = rd_s16(p, o + 4)
        ld%special = rd_s16(p, o + 6)
        ld%tag = rd_s16(p, o + 8)
        ld%v1 = rd_s16(p, o)
        ld%v2 = rd_s16(p, o + 2)
        ld%dx = vertexes(ld%v2)%x - vertexes(ld%v1)%x
        ld%dy = vertexes(ld%v2)%y - vertexes(ld%v1)%y
        if (ld%dx == 0) then
          ld%slopetype = ST_VERTICAL
        else if (ld%dy == 0) then
          ld%slopetype = ST_HORIZONTAL
        else if (fixeddiv(ld%dy, ld%dx) > 0) then
          ld%slopetype = ST_POSITIVE
        else
          ld%slopetype = ST_NEGATIVE
        end if
        if (vertexes(ld%v1)%x < vertexes(ld%v2)%x) then
          ld%bbox(BOXLEFT) = vertexes(ld%v1)%x
          ld%bbox(BOXRIGHT) = vertexes(ld%v2)%x
        else
          ld%bbox(BOXLEFT) = vertexes(ld%v2)%x
          ld%bbox(BOXRIGHT) = vertexes(ld%v1)%x
        end if
        if (vertexes(ld%v1)%y < vertexes(ld%v2)%y) then
          ld%bbox(BOXBOTTOM) = vertexes(ld%v1)%y
          ld%bbox(BOXTOP) = vertexes(ld%v2)%y
        else
          ld%bbox(BOXBOTTOM) = vertexes(ld%v2)%y
          ld%bbox(BOXTOP) = vertexes(ld%v1)%y
        end if
        ld%sidenum(0) = rd_s16(p, o + 10)
        ld%sidenum(1) = rd_s16(p, o + 12)
        if (ld%sidenum(0) /= -1) then
          ld%frontsector = sides(ld%sidenum(0))%sector
        else
          call i_error('P_LoadLineDefs: line ' // itoa(i) // ' has no front sector')
        end if
        if (ld%sidenum(1) /= -1) then
          ld%backsector = sides(ld%sidenum(1))%sector
        else
          ld%backsector = -1
        end if
      end associate
    end do
  end subroutine load_linedefs

  subroutine load_subsectors(l)
    integer(int32), intent(in) :: l
    integer(int8), pointer :: p(:)
    integer(int32) :: i
    p => w_lump(l)
    numsubsectors = size(p) / 4
    if (allocated(subsectors)) deallocate (subsectors)
    allocate (subsectors(0:max(numsubsectors - 1, 0)))
    do i = 0, numsubsectors - 1
      subsectors(i)%numlines = rd_s16(p, 4 * i)
      subsectors(i)%firstline = rd_s16(p, 4 * i + 2)
    end do
  end subroutine load_subsectors

  subroutine load_nodes(l)
    integer(int32), intent(in) :: l
    integer(int8), pointer :: p(:)
    integer(int32) :: i, o, j, k
    p => w_lump(l)
    numnodes = size(p) / 28
    if (allocated(nodes)) deallocate (nodes)
    allocate (nodes(0:max(numnodes - 1, 0)))
    do i = 0, numnodes - 1
      o = 28 * i
      nodes(i)%x = shiftl(rd_s16(p, o), FRACBITS)
      nodes(i)%y = shiftl(rd_s16(p, o + 2), FRACBITS)
      nodes(i)%dx = shiftl(rd_s16(p, o + 4), FRACBITS)
      nodes(i)%dy = shiftl(rd_s16(p, o + 6), FRACBITS)
      do j = 0, 1
        nodes(i)%children(j) = rd_u16(p, o + 24 + 2 * j)
        do k = 0, 3
          nodes(i)%bbox(k, j) = shiftl(rd_s16(p, o + 8 + 8 * j + 2 * k), FRACBITS)
        end do
      end do
    end do
  end subroutine load_nodes

  subroutine load_segs(l)
    integer(int32), intent(in) :: l
    integer(int8), pointer :: p(:)
    integer(int32) :: i, o, side, sn
    p => w_lump(l)
    numsegs = size(p) / 12
    if (allocated(segs)) deallocate (segs)
    allocate (segs(0:max(numsegs - 1, 0)))
    do i = 0, numsegs - 1
      o = 12 * i
      associate (s => segs(i))
        s%v1 = rd_s16(p, o)
        s%v2 = rd_s16(p, o + 2)
        s%angle = shiftl(rd_s16(p, o + 4), 16)
        s%linedef = rd_s16(p, o + 6)
        side = rd_s16(p, o + 8)
        s%side = side
        s%offset = shiftl(rd_s16(p, o + 10), 16)
        sn = lines(s%linedef)%sidenum(side)
        if (sn == -1) call i_error('P_LoadSegs: seg ' // itoa(i) // ' has no side')
        s%sidedef = sn
        s%frontsector = sides(sn)%sector
        if (iand(lines(s%linedef)%flags, ML_TWOSIDED) /= 0) then
          sn = lines(s%linedef)%sidenum(ieor(side, 1))
          if (sn == -1) then
            s%backsector = numsectors     ! made-up sector
          else
            s%backsector = sides(sn)%sector
          end if
        else
          s%backsector = -1
        end if
      end associate
    end do
  end subroutine load_segs

  subroutine load_blockmap(l)
    integer(int32), intent(in) :: l
    integer(int8), pointer :: p(:)
    integer(int32) :: i, cnt
    p => w_lump(l)
    cnt = size(p) / 2
    if (allocated(blockmaplump)) deallocate (blockmaplump)
    allocate (blockmaplump(0:max(cnt - 1, 3)))
    blockmaplump = 0
    do i = 0, cnt - 1
      blockmaplump(i) = rd_s16(p, 2 * i)
    end do
    bmaporgx = shiftl(blockmaplump(0), FRACBITS)
    bmaporgy = shiftl(blockmaplump(1), FRACBITS)
    bmapwidth = blockmaplump(2)
    bmapheight = blockmaplump(3)
    if (allocated(blocklinks)) deallocate (blocklinks)
    allocate (blocklinks(0:max(bmapwidth * bmapheight - 1, 0)))
    blocklinks = 0
  end subroutine load_blockmap

  !> 03 sec. 2.8: sector line lists, centers, block ranges; subsector sectors
  subroutine group_lines()
    integer(int32) :: i, j, total, pos, block
    integer(int32) :: bbox(0:3)
    ! subsector -> sector of its first seg's side
    do i = 0, numsubsectors - 1
      subsectors(i)%sector = sides(segs(subsectors(i)%firstline)%sidedef)%sector
    end do
    ! count
    total = 0
    do i = 0, numsectors - 1
      sectors(i)%linecount = 0
    end do
    do i = 0, numlines - 1
      total = total + 1
      sectors(lines(i)%frontsector)%linecount = sectors(lines(i)%frontsector)%linecount + 1
      if (lines(i)%backsector /= -1 .and. lines(i)%backsector /= lines(i)%frontsector) then
        sectors(lines(i)%backsector)%linecount = sectors(lines(i)%backsector)%linecount + 1
        total = total + 1
      end if
    end do
    totallinebuffer = total
    if (allocated(linebuffer)) deallocate (linebuffer)
    allocate (linebuffer(0:max(total - 1, 0)))
    pos = 0
    do i = 0, numsectors - 1
      bbox(BOXTOP) = MININT; bbox(BOXRIGHT) = MININT
      bbox(BOXBOTTOM) = MAXINT; bbox(BOXLEFT) = MAXINT
      sectors(i)%firstline = pos
      do j = 0, numlines - 1
        if (lines(j)%frontsector == i .or. lines(j)%backsector == i) then
          linebuffer(pos) = j
          pos = pos + 1
          call addtobox(vertexes(lines(j)%v1)%x, vertexes(lines(j)%v1)%y)
          call addtobox(vertexes(lines(j)%v2)%x, vertexes(lines(j)%v2)%y)
        end if
      end do
      if (pos - sectors(i)%firstline /= sectors(i)%linecount) call i_error('P_GroupLines: miscounted')
      sectors(i)%bbox = bbox
      sectors(i)%soundorg_x = (bbox(BOXRIGHT) + bbox(BOXLEFT)) / 2
      sectors(i)%soundorg_y = (bbox(BOXTOP) + bbox(BOXBOTTOM)) / 2
      block = shifta(bbox(BOXTOP) - bmaporgy + MAXRADIUS, MAPBLOCKSHIFT)
      if (block >= bmapheight) block = bmapheight - 1
      sectors(i)%blockbox(BOXTOP) = block
      block = shifta(bbox(BOXBOTTOM) - bmaporgy - MAXRADIUS, MAPBLOCKSHIFT)
      if (block < 0) block = 0
      sectors(i)%blockbox(BOXBOTTOM) = block
      block = shifta(bbox(BOXRIGHT) - bmaporgx + MAXRADIUS, MAPBLOCKSHIFT)
      if (block >= bmapwidth) block = bmapwidth - 1
      sectors(i)%blockbox(BOXRIGHT) = block
      block = shifta(bbox(BOXLEFT) - bmaporgx - MAXRADIUS, MAPBLOCKSHIFT)
      if (block < 0) block = 0
      sectors(i)%blockbox(BOXLEFT) = block
    end do
  contains
    subroutine addtobox(x, y)
      integer(int32), intent(in) :: x, y
      if (x < bbox(BOXLEFT)) then
        bbox(BOXLEFT) = x
      else if (x > bbox(BOXRIGHT)) then
        bbox(BOXRIGHT) = x
      end if
      if (y < bbox(BOXBOTTOM)) then
        bbox(BOXBOTTOM) = y
      else if (y > bbox(BOXTOP)) then
        bbox(BOXTOP) = y
      end if
    end subroutine addtobox
  end subroutine group_lines

  !> 03 sec. 2.9 and decision 22
  subroutine load_reject(l)
    integer(int32), intent(in) :: l
    integer(int8), pointer :: p(:)
    integer(int32) :: need, n, v
    integer(int64) :: bits
    p => w_lump(l)
    rejectlumplen = size(p)
    bits = int(numsectors, int64) * int(numsectors, int64)
    need = int((bits + 7) / 8, int32)
    n = max(rejectlumplen, need) + 16
    if (allocated(rejectmatrix)) deallocate (rejectmatrix)
    allocate (rejectmatrix(0:n - 1))
    rejectmatrix = 0
    if (rejectlumplen > 0) rejectmatrix(0:rejectlumplen - 1) = p(0:rejectlumplen - 1)
    if (rejectlumplen < need) then
      v = 4 * totallinebuffer + 24
      call put(rejectlumplen, v)
      call put(rejectlumplen + 4, 0)
      call put(rejectlumplen + 8, 50)
      call put(rejectlumplen + 12, int(z'1D4A11', int32))
    end if
  contains
    subroutine put(ofs, val)
      integer(int32), intent(in) :: ofs, val
      integer :: k, b
      do k = 0, 3
        b = iand(shiftr(val, 8 * k), 255)
        if (b > 127) b = b - 256
        rejectmatrix(ofs + k) = int(b, int8)
      end do
    end subroutine put
  end subroutine load_reject

  subroutine load_things(l)
    integer(int32), intent(in) :: l
    integer(int8), pointer :: p(:)
    integer(int32) :: i, o
    p => w_lump(l)
    nummapthings = size(p) / 10
    if (allocated(mapthings)) deallocate (mapthings)
    allocate (mapthings(0:max(nummapthings - 1, 0)))
    do i = 0, nummapthings - 1
      o = 10 * i
      mapthings(i)%x = rd_s16(p, o)
      mapthings(i)%y = rd_s16(p, o + 2)
      mapthings(i)%angle = rd_s16(p, o + 4)
      mapthings(i)%type = rd_s16(p, o + 6)
      mapthings(i)%options = rd_s16(p, o + 8)
    end do
  end subroutine load_things

  ! ====================================================================== 05 sec. 1.3
  !> side of a point for a split (node): 0 front (right), 1 back (left)
  pure integer(int32) function r_pointonside(x, y, node) result(side)
    integer(int32), intent(in) :: x, y
    type(node_t), intent(in) :: node
    integer(int32) :: dx, dy, left, right
    if (node%dx == 0) then
      if (x <= node%x) then
        side = merge(1, 0, node%dy > 0)
      else
        side = merge(1, 0, node%dy < 0)
      end if
      return
    end if
    if (node%dy == 0) then
      if (y <= node%y) then
        side = merge(1, 0, node%dx < 0)
      else
        side = merge(1, 0, node%dx > 0)
      end if
      return
    end if
    dx = x - node%x
    dy = y - node%y
    if (iand(ieor(ieor(node%dy, node%dx), ieor(dx, dy)), MININT) /= 0) then
      if (iand(ieor(node%dy, dx), MININT) /= 0) then
        side = 1
      else
        side = 0
      end if
      return
    end if
    left = fixedmul(shifta(node%dy, FRACBITS), dx)
    right = fixedmul(dy, shifta(node%dx, FRACBITS))
    if (right < left) then
      side = 0
    else
      side = 1
    end if
  end function r_pointonside

  !> subsector that contains a point
  integer(int32) function r_pointinsubsector(x, y) result(ss)
    integer(int32), intent(in) :: x, y
    integer(int32) :: nodenum
    if (numnodes == 0) then
      ss = 0
      return
    end if
    nodenum = numnodes - 1
    do while (iand(nodenum, NF_SUBSECTOR) == 0)
      nodenum = nodes(nodenum)%children(r_pointonside(x, y, nodes(nodenum)))
    end do
    ss = iand(nodenum, not(NF_SUBSECTOR))
  end function r_pointinsubsector

end module m_data
