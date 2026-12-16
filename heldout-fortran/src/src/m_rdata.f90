! Textures, flats, sprites: definitions and lookups (spec chapter 03 section 5)
module m_rdata
  use m_wad
  use m_state
  implicit none
  integer, save :: numtextures=0, firstflat=0, numflats=0, firstspritelump=0, numspritelumps=0
  character(len=8), allocatable, save :: texname(:)
  integer, allocatable, save :: texwidth(:), texheight(:), texpatches(:), texfirst(:), texwidthmask(:), textureheight(:)
  integer, allocatable, save :: tp_x(:), tp_y(:), tp_lump(:)     ! flattened patch lists
  integer, allocatable, save :: texturetranslation(:), flattranslation(:)
  integer, allocatable, save :: spritewidth(:), spriteoffset(:), spritetopoffset(:)
  type spriteframe_t
    integer :: rotate=-1, lump(0:7)=-1
    logical :: flip(0:7)=.false.
  end type
  type(spriteframe_t), save :: sprframes(0:28, 0:NUMSPRITES-1)
  integer, save :: sprnumframes(0:NUMSPRITES-1)=0
contains
  subroutine R_InitData()
    integer :: pn, npn, l(2), nt(2), k, i, j, o, m, np, w
    integer, allocatable :: plook(:)
    pn = lumppos(W_GetNumForName('PNAMES'))
    npn = i32(pn)
    allocate(plook(0:npn-1))
    do i = 0, npn-1
      plook(i) = W_CheckNumForName(str8(pn + 4 + 8*i))
    end do
    l(1) = W_GetNumForName('TEXTURE1'); l(2) = W_CheckNumForName('TEXTURE2')
    nt = 0
    nt(1) = i32(lumppos(l(1)))
    if (l(2) >= 0) nt(2) = i32(lumppos(l(2)))
    numtextures = sum(nt)
    allocate(texname(0:numtextures-1), texwidth(0:numtextures-1), texheight(0:numtextures-1), &
      texpatches(0:numtextures-1), texfirst(0:numtextures-1), texwidthmask(0:numtextures-1), &
      textureheight(0:numtextures-1), texturetranslation(0:numtextures))
    np = 0; m = 0
    do k = 1, 2
      do i = 0, nt(k)-1
        o = lumppos(l(k)) + i32(lumppos(l(k)) + 4 + 4*i)
        texname(m) = upper(str8(o))
        texwidth(m) = i16(o+12); texheight(m) = i16(o+14); texpatches(m) = i16(o+20)
        texfirst(m) = np; np = np + texpatches(m)
        textureheight(m) = texheight(m)*65536
        w = 1
        do while (w*2 <= texwidth(m)); w = w*2; end do
        texwidthmask(m) = w - 1
        m = m + 1
      end do
    end do
    allocate(tp_x(0:np), tp_y(0:np), tp_lump(0:np))
    np = 0; m = 0
    do k = 1, 2
      do i = 0, nt(k)-1
        o = lumppos(l(k)) + i32(lumppos(l(k)) + 4 + 4*i)
        do j = 0, texpatches(m)-1
          tp_x(np) = i16(o+22+10*j); tp_y(np) = i16(o+24+10*j)
          tp_lump(np) = plook(i16(o+26+10*j))
          if (tp_lump(np) < 0) call I_Error('R_InitTextures: Missing patch in texture '//texname(m))
          np = np + 1
        end do
        m = m + 1
      end do
    end do
    texturetranslation = [(i, i=0, numtextures)]
    firstflat = W_GetNumForName('F_START') + 1
    numflats = W_GetNumForName('F_END') - firstflat
    allocate(flattranslation(0:numflats))
    flattranslation = [(i, i=0, numflats)]
    firstspritelump = W_GetNumForName('S_START') + 1
    numspritelumps = W_GetNumForName('S_END') - firstspritelump
    allocate(spritewidth(0:numspritelumps), spriteoffset(0:numspritelumps), spritetopoffset(0:numspritelumps))
    do i = 0, numspritelumps-1
      o = lumppos(firstspritelump+i)
      if (lumpsize(firstspritelump+i) < 8) cycle
      spritewidth(i) = i16(o)*65536; spriteoffset(i) = i16(o+4)*65536; spritetopoffset(i) = i16(o+6)*65536
    end do
    call R_InitSprites()
  end subroutine

  subroutine R_InitSprites()
    integer :: s, l, maxframe, f, p
    character(len=8) :: nm
    do s = 0, NUMSPRITES-1
      maxframe = -1
      do l = firstspritelump, firstspritelump+numspritelumps-1
        nm = lumpname(l)
        if (nm(1:4) /= sprnames(s)) cycle
        p = l
        if (modifiedgame) p = W_GetNumForName(nm)
        call inst(p, iachar(nm(5:5))-65, iachar(nm(6:6))-48, .false.)
        if (nm(7:7) /= ' ') call inst(l, iachar(nm(7:7))-65, iachar(nm(8:8))-48, .true.)
      end do
      do f = 0, maxframe
        if (sprframes(f,s)%rotate == -1) call I_Error('R_InitSprites: No patches found for '//sprnames(s)//' frame '//achar(65+f))
        if (sprframes(f,s)%rotate == 1) then
          if (any(sprframes(f,s)%lump == -1)) call I_Error('R_InitSprites: Sprite '//sprnames(s)//' frame '//achar(65+f)// &
            ' is missing rotations')
        end if
      end do
      sprnumframes(s) = maxframe + 1
    end do
  contains
    subroutine inst(lump, frame, rot, flipped)
      integer, intent(in) :: lump, frame, rot
      logical, intent(in) :: flipped
      if (frame < 0 .or. frame >= 29 .or. rot < 0 .or. rot > 8) call I_Error('R_InstallSpriteLump: Bad frame characters in lump')
      maxframe = max(maxframe, frame)
      associate (q => sprframes(frame, s))
        if (rot == 0) then
          if (q%rotate == 0) call I_Error('R_InitSprites: multiple rot=0 lumps')
          if (q%rotate == 1) call I_Error('R_InitSprites: rotations and a rot=0 lump')
          q%rotate = 0
          q%lump = lump - firstspritelump; q%flip = flipped
          return
        end if
        if (q%rotate == 0) call I_Error('R_InitSprites: rotations and a rot=0 lump')
        q%rotate = 1
        if (q%lump(rot-1) /= -1) call I_Error('R_InitSprites: two lumps mapped to the same rotation')
        q%lump(rot-1) = lump - firstspritelump; q%flip(rot-1) = flipped
      end associate
    end subroutine
  end subroutine

  integer function R_CheckTextureNumForName(name) result(r)
    character(len=*), intent(in) :: name
    character(len=8) :: key
    integer :: i
    if (name(1:1) == '-') then
      r = 0
      return
    end if
    key = upper(name)
    do i = 0, numtextures-1
      if (texname(i) == key) then
        r = i
        return
      end if
    end do
    r = -1
  end function
  integer function R_TextureNumForName(name) result(r)
    character(len=*), intent(in) :: name
    r = R_CheckTextureNumForName(name)
    if (r < 0) call I_Error('R_TextureNumForName: '//trim(name)//' not found')
  end function
  integer function R_FlatNumForName(name) result(r)
    character(len=*), intent(in) :: name
    r = W_CheckNumForName(name)
    if (r < 0) call I_Error('R_FlatNumForName: '//trim(name)//' not found')
    r = r - firstflat
  end function
end module m_rdata
