! Registry of textures, flats and sprite lumps (chapter 03 §4) shared by game and renderer.
module rdata
  use doomdata
  use wad
  implicit none
  integer :: tex1lump = -1, tex2lump = -1, pnameslump = -1
  integer, allocatable :: texturedefpos(:)     ! absolute position in wadbytes of each texture definition
  integer :: numpnames = 0
  integer, allocatable :: patchlump(:)         ! lump number of each PNAMES entry, -1 if missing
contains

  subroutine R_InitTextureNames()
    integer :: n1, n2, i, p, base, off, lsz, k
    character(len=8) :: nm
    pnameslump = W_GetNumForName('PNAMES')
    p = lumppos(pnameslump)
    numpnames = rd32(p)
    allocate(patchlump(0:max(numpnames,1)-1))
    do i = 0, numpnames - 1
      nm = rdname(p + 4 + 8 * i)
      patchlump(i) = W_CheckNumForName(nm)
    end do
    tex1lump = W_GetNumForName('TEXTURE1')
    n1 = rd32(lumppos(tex1lump))
    tex2lump = W_CheckNumForName('TEXTURE2')
    n2 = 0
    if (tex2lump >= 0) n2 = rd32(lumppos(tex2lump))
    numtextures = n1 + n2
    allocate(texturenames(0:numtextures-1), textureheight(0:numtextures-1), texturewidth(0:numtextures-1))
    allocate(texturedefpos(0:numtextures-1), texturetranslation(0:numtextures))
    do i = 0, numtextures - 1
      if (i < n1) then
        base = lumppos(tex1lump); lsz = lumpsize(tex1lump); k = i
      else
        base = lumppos(tex2lump); lsz = lumpsize(tex2lump); k = i - n1
      end if
      off = rd32(base + 4 + 4 * k)
      if (off > lsz) call I_Error('R_InitTextures: bad texture directory')
      texturedefpos(i) = base + off
      texturenames(i) = upper(rdname(base + off))
      texturewidth(i) = rd16(base + off + 12)
      textureheight(i) = rd16(base + off + 14)
      texturetranslation(i) = i
    end do
    texturetranslation(numtextures) = numtextures
  end subroutine

  subroutine R_InitFlatsAndSprites()
    integer :: i
    firstflat = W_GetNumForName('F_START') + 1
    lastflat = W_GetNumForName('F_END') - 1
    numflats = lastflat - firstflat + 1
    allocate(flattranslation(0:numflats))
    do i = 0, numflats
      flattranslation(i) = i
    end do
    firstspritelump = W_GetNumForName('S_START') + 1
    lastspritelump = W_GetNumForName('S_END') - 1
    numspritelumps = lastspritelump - firstspritelump + 1
    skyflatnum = R_FlatNumForName('F_SKY1')
  end subroutine

  ! -1 if not found; '-' gives 0
  integer function R_CheckTextureNumForName(name)
    character(len=*), intent(in) :: name
    character(len=8) :: nm
    integer :: i
    if (len(name) > 0) then
      if (name(1:1) == '-') then
        R_CheckTextureNumForName = 0
        return
      end if
    end if
    nm = upper(name)
    do i = 0, numtextures - 1
      if (texturenames(i) == nm) then
        R_CheckTextureNumForName = i
        return
      end if
    end do
    R_CheckTextureNumForName = -1
  end function

  integer function R_TextureNumForName(name)
    character(len=*), intent(in) :: name
    R_TextureNumForName = R_CheckTextureNumForName(name)
    if (R_TextureNumForName == -1) call I_Error('R_TextureNumForName: ' // trim(name) // ' not found')
  end function

  integer function R_FlatNumForName(name)
    character(len=*), intent(in) :: name
    integer :: l
    l = W_CheckNumForName(name)
    if (l == -1) call I_Error('R_FlatNumForName: ' // trim(name) // ' not found')
    R_FlatNumForName = l - firstflat
  end function

  ! the flat picture shown for a flat number after animation (lump number)
  integer function R_FlatLump(flatnum)
    integer, intent(in) :: flatnum
    integer :: f
    f = flatnum
    if (f >= 0 .and. f <= numflats) f = flattranslation(f)
    R_FlatLump = firstflat + f
  end function

  ! RGB of a color number through palette pal and the current gamma (chapter 09 §1.3)
  subroutine palette_rgb(pal, c, r, g, b)
    integer, intent(in) :: pal, c
    integer, intent(out) :: r, g, b
    integer :: p
    p = lumppos(W_GetNumForName('PLAYPAL')) + pal * 768 + c * 3
    r = iand(gammatable(rd8(p), usegamma), 252)
    g = iand(gammatable(rd8(p + 1), usegamma), 252)
    b = iand(gammatable(rd8(p + 2), usegamma), 252)
  end subroutine

  ! write the screen as a binary PPM (320x200) with the palette in effect
  subroutine I_WritePPM(fname)
    character(len=*), intent(in) :: fname
    integer :: u, i, r, g, b, c
    integer :: lut(0:255, 3)
    character(len=1), allocatable :: buf(:)
    do c = 0, 255
      call palette_rgb(cur_palette, c, lut(c,1), lut(c,2), lut(c,3))
    end do
    allocate(buf(SCREENWIDTH * SCREENHEIGHT * 3))
    do i = 0, SCREENWIDTH * SCREENHEIGHT - 1
      c = ub(screen(i))
      buf(3*i + 1) = achar(lut(c,1)); buf(3*i + 2) = achar(lut(c,2)); buf(3*i + 3) = achar(lut(c,3))
    end do
    open(newunit=u, file=fname, access='stream', form='unformatted', status='replace', action='write')
    write(u) 'P6' // achar(10) // '320 200' // achar(10) // '255' // achar(10)
    write(u) buf
    close(u)
  end subroutine
end module rdata
