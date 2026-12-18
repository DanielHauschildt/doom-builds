  ! ------------------------------------------------------------------
  ! Picture data: textures (ch03 §4.2, ch09 §7), light tables, sprites (ch03 §4.5)
  ! ------------------------------------------------------------------
  subroutine R_Init()
    integer :: i, c, p
    integer(int8), allocatable :: tb(:)
    integer(int64) :: need
    ! bytes after the end of the file read as 0 (§7): make sure a pad of zeros follows
    need = wadused + WADPAD
    if (size(wadbytes, kind=int64) < need) then
      allocate(tb(0:need-1)); tb = 0
      tb(0:wadused-1) = wadbytes(0:wadused-1)
      call move_alloc(tb, wadbytes)
    else
      wadbytes(wadused:size(wadbytes, kind=int64)-1) = 0
    end if

    pl_top = 255; pl_bot = 0; ss_first = 0; ss_last = 0
    tanx(0:4095) = finetangent(0:4095)
    tanx(4096:8191) = finesine(0:4095)

    call init_textures()
    call init_sprites()

    p = lumppos(W_GetNumForName('COLORMAP'))
    do i = 0, 33
      do c = 0, 255
        cmaps(c, i) = wadbytes(p + i * 256 + c)
      end do
    end do
    do i = 0, 255
      trans(i, :) = i
      if (i >= 112 .and. i <= 127) then
        trans(i, 1) = 96 + iand(i, 15)
        trans(i, 2) = 64 + iand(i, 15)
        trans(i, 3) = 32 + iand(i, 15)
      end if
    end do
    do i = 0, 15
      do c = 0, 127
        zlight(c, i) = max(0, min(31, 60 - 4 * i - 80 / (c + 1)))
      end do
    end do
    call R_SetViewSize(screenblocks, detaillevel)
    call R_ExecuteSetViewSize()
    setsizeneeded = .true.
  end subroutine

  subroutine init_textures()
    integer :: t, total, w, h, np, i, pp, ox, oy, pn, lump, lp, pw, x, x1, x2, compsize, ctotal, j, nround, cs
    integer, allocatable :: pcount(:), clump(:), cofs(:), csize(:)
    logical :: aborted
    if (allocated(tex_widthmask)) deallocate(tex_widthmask, tex_colbase, tex_compstart, tex_compend, tex_colpos, texcomp)
    allocate(tex_widthmask(0:numtextures), tex_colbase(0:numtextures), tex_compstart(0:numtextures), &
         tex_compend(0:numtextures), csize(0:numtextures))
    total = 0
    do t = 0, numtextures - 1
      tex_colbase(t) = total
      total = total + max(texturewidth(t), 1)
    end do
    allocate(tex_colpos(0:total), clump(0:total), cofs(0:total))
    allocate(pcount(0:max(maxval(texturewidth), 1)))
    tex_colpos = 0
    ctotal = 0
    do t = 0, numtextures - 1
      w = texturewidth(t); h = textureheight(t)
      j = 1
      do while (j * 2 <= w)
        j = j * 2
      end do
      tex_widthmask(t) = j - 1
      ! R_GenerateLookup
      pcount(0:max(w,1)-1) = 0
      clump(tex_colbase(t):tex_colbase(t)+max(w,1)-1) = -2
      cofs(tex_colbase(t):tex_colbase(t)+max(w,1)-1) = 0
      np = rd16(texturedefpos(t) + 20)
      do i = 0, np - 1
        pp = texturedefpos(t) + 22 + 10 * i
        ox = rd16(pp); pn = rd16(pp + 4)
        lump = -1
        if (pn >= 0 .and. pn < numpnames) lump = patchlump(pn)
        if (lump < 0) call I_Error('R_InitTextures: Missing patch in texture ' // trim(texturenames(t)))
        lp = lumppos(lump)
        pw = rd16(lp)
        x1 = ox; x2 = x1 + pw
        x = max(x1, 0)
        x2 = min(x2, w)
        do while (x < x2)
          pcount(x) = pcount(x) + 1
          clump(tex_colbase(t) + x) = lump
          cofs(tex_colbase(t) + x) = iand(rd32(lp + 8 + 4 * (x - x1)) + 3, 65535)
          x = x + 1
        end do
      end do
      compsize = 0
      aborted = .false.
      do x = 0, w - 1
        if (iand(pcount(x), 255) == 0) then
          write(*, '(a)') 'R_GenerateLookup: column without a patch (' // trim(texturenames(t)) // ')'
          aborted = .true.
          exit
        end if
        if (iand(pcount(x), 255) > 1) then
          clump(tex_colbase(t) + x) = -1
          cofs(tex_colbase(t) + x) = iand(compsize, 65535)
          if (compsize > 65536 - h) call I_Error('R_GenerateLookup: texture ' // trim(texturenames(t)) // ' is >64k')
          compsize = compsize + h
        end if
      end do
      csize(t) = compsize
      tex_compend(t) = compsize
      tex_compstart(t) = ctotal
      ctotal = ctotal + ((compsize + 7) / 8) * 8 + 512
    end do
    allocate(texcomp(0:ctotal + 1024))
    texcomp = 0
    do t = 0, numtextures - 1
      w = texturewidth(t); h = textureheight(t)
      cs = tex_compstart(t)
      ! the memory that follows the put-together columns (§7)
      nround = ((csize(t) + 7) / 8) * 8
      call put32(cs + nround, nround + 40)
      call put32(cs + nround + 16, 1)
      call put32(cs + nround + 20, 1919505)
      ! R_GenerateComposite
      if (csize(t) > 0) then
        np = rd16(texturedefpos(t) + 20)
        do i = 0, np - 1
          pp = texturedefpos(t) + 22 + 10 * i
          ox = rd16(pp); oy = rd16(pp + 2); pn = rd16(pp + 4)
          lump = patchlump(pn)
          lp = lumppos(lump)
          pw = rd16(lp)
          x1 = ox; x2 = x1 + pw
          x = max(x1, 0)
          x2 = min(x2, w)
          do while (x < x2)
            if (clump(tex_colbase(t) + x) == -1) then
              call column_in_cache(lp + rd32(lp + 8 + 4 * (x - x1)), cs + cofs(tex_colbase(t) + x), oy, h)
            end if
            x = x + 1
          end do
        end do
      end if
      do x = 0, max(w, 1) - 1
        j = tex_colbase(t) + x
        if (clump(j) >= 0) then
          tex_colpos(j) = lumppos(clump(j)) + cofs(j)
        else if (clump(j) == -1) then
          tex_colpos(j) = -(cs + cofs(j)) - 1
        else
          tex_colpos(j) = -cs - 1          ! undefined column: first put-together column
        end if
      end do
    end do
    ! texture slot numtextures (never used) points at nothing harmful
    tex_widthmask(numtextures) = 0
    tex_colbase(numtextures) = 0
  contains
    subroutine put32(pos, v)
      integer, intent(in) :: pos, v
      texcomp(pos) = int(wrap8(v), int8)
      texcomp(pos + 1) = int(wrap8(ishft(v, -8)), int8)
      texcomp(pos + 2) = int(wrap8(ishft(v, -16)), int8)
      texcomp(pos + 3) = int(wrap8(ishft(v, -24)), int8)
    end subroutine
  end subroutine

  ! R_DrawColumnInCache: a patch column into a put-together column
  subroutine column_in_cache(colpos, dest, originy, cacheheight)
    integer, intent(in) :: colpos, dest, originy, cacheheight
    integer :: p, cnt, position, src
    p = colpos
    do while (rd8(p) /= 255)
      cnt = rd8(p + 1)
      src = p + 3
      position = originy + rd8(p)
      if (position < 0) then
        cnt = cnt + position
        position = 0
      end if
      if (position + cnt > cacheheight) cnt = cacheheight - position
      if (cnt > 0) texcomp(dest + position:dest + position + cnt - 1) = wadbytes(src:src + cnt - 1)
      p = p + rd8(p + 1) + 4
    end do
  end subroutine

  ! ch03 §4.5
  subroutine init_sprites()
    integer :: i, l, frame, rot, maxframe, f, r, patched
    integer :: tlump(0:7, 0:28), trot(0:28)
    logical :: tflip(0:7, 0:28)
    character(len=8) :: nm
    logical :: modified
    modified = numwadfiles > 1
    if (allocated(sprdefs)) deallocate(sprdefs)
    allocate(sprdefs(0:NUMSPRITES-1))
    do i = 0, NUMSPRITES - 1
      tlump = -1; trot = -1; tflip = .false.
      maxframe = -1
      do l = firstspritelump, lastspritelump
        nm = lumpname(l)
        if (nm(1:4) /= upper(sprnames(i))) cycle
        frame = iachar(nm(5:5)) - iachar('A')
        rot = iachar(nm(6:6)) - iachar('0')
        if (modified) then
          patched = W_GetNumForName(nm)
        else
          patched = l
        end if
        call install(patched, frame, rot, .false.)
        if (nm(7:7) /= ' ' .and. iachar(nm(7:7)) /= 0) then
          frame = iachar(nm(7:7)) - iachar('A')
          rot = iachar(nm(8:8)) - iachar('0')
          call install(l, frame, rot, .true.)
        end if
      end do
      if (maxframe == -1) then
        sprdefs(i)%numframes = 0
        allocate(sprdefs(i)%frames(0:0))
        cycle
      end if
      maxframe = maxframe + 1
      do f = 0, maxframe - 1
        select case (trot(f))
        case (-1)
          call I_Error('R_InitSprites: No patches found for ' // sprnames(i) // ' frame ' // achar(f + 65))
        case (1)
          do r = 0, 7
            if (tlump(r, f) == -1) call I_Error('R_InitSprites: Sprite ' // sprnames(i) // ' frame ' // &
                 achar(f + 65) // ' is missing rotations')
          end do
        end select
      end do
      sprdefs(i)%numframes = maxframe
      allocate(sprdefs(i)%frames(0:maxframe-1))
      do f = 0, maxframe - 1
        sprdefs(i)%frames(f)%rotate = trot(f) == 1
        sprdefs(i)%frames(f)%lump = tlump(:, f)
        sprdefs(i)%frames(f)%flip = tflip(:, f)
      end do
    end do
  contains
    subroutine install(lump, fr, ro, flipped)
      integer, intent(in) :: lump, fr, ro
      logical, intent(in) :: flipped
      integer :: k
      if (fr < 0 .or. fr >= 29 .or. ro < 0 .or. ro > 8) &
           call I_Error('R_InstallSpriteLump: Bad frame characters in lump ' // trim(lumpname(lump)))
      if (fr > maxframe) maxframe = fr
      if (ro == 0) then
        if (trot(fr) == 0) call I_Error('R_InitSprites: Sprite ' // sprnames(i) // ' frame ' // achar(fr + 65) // &
             ' has multip rot=0 lump')
        if (trot(fr) == 1) call I_Error('R_InitSprites: Sprite ' // sprnames(i) // ' frame ' // achar(fr + 65) // &
             ' has rotations and a rot=0 lump')
        trot(fr) = 0
        do k = 0, 7
          tlump(k, fr) = lump
          tflip(k, fr) = flipped
        end do
        return
      end if
      if (trot(fr) == 0) call I_Error('R_InitSprites: Sprite ' // sprnames(i) // ' frame ' // achar(fr + 65) // &
           ' has rotations and a rot=0 lump')
      trot(fr) = 1
      if (tlump(ro - 1, fr) /= -1) call I_Error('R_InitSprites: Sprite ' // sprnames(i) // ' : ' // achar(fr + 65) // &
           ' : ' // achar(ro + 48) // ' has two lumps mapped to it')
      tlump(ro - 1, fr) = lump
      tflip(ro - 1, fr) = flipped
    end subroutine
  end subroutine
