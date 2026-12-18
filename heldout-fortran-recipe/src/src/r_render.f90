! The 3D view (chapter 09).
module r_render
  use iso_fortran_env, only: int8, int16, int32, int64
  use gen_tables
  use m_fixed
  use m_defs
  use m_wad
  use m_info
  use p_sim
  use v_video
  implicit none

  ! view geometry
  integer :: setblocks = 9, setdetail = 0
  logical :: setsizeneeded = .true.
  integer :: viewwidth = 288, scaledviewwidth = 288, vheight = 144, viewwindowx = 16, viewwindowy = 12
  integer :: detailshift = 0
  integer :: centerx = 144, centery = 72
  integer(int32) :: centerxfrac = 0, centeryfrac = 0, projection = 0
  integer :: viewangletox(0:4095)
  integer(int32) :: xtoviewangle(0:320)
  integer(int32) :: clipangle = 0
  integer(int32) :: yslope(0:199), distscale(0:319)
  integer :: scalelight(0:15, 0:47), zlight(0:15, 0:127)
  integer(int32) :: pspritescale = 0, pspriteiscale = 0
  ! frame
  integer(int32) :: viewx = 0, viewy = 0, viewz = 0, viewangle = 0, viewsin = 0, viewcos = 0
  integer :: extralight = 0, fixedcolormap = -1      ! colormap index *256 offset or -1
  integer :: viewplayer = 0
  integer(int32) :: viewangleoffset = 0     ! -left: 90 degrees, -right: 270 degrees
  integer :: rvalidcount = 1
  integer, allocatable :: sec_rvalid(:)
  ! textures
  integer, allocatable :: tex_widthmask(:), tex_compsize(:), tex_height(:)
  integer, allocatable :: tex_collump(:), tex_colofs(:)    ! per texture column, flattened by tex_colbase
  integer, allocatable :: tex_colbase(:)
  type(bytes_t), allocatable :: tex_comp(:)
  logical, allocatable :: tex_comp_done(:)
  ! sprites
  integer :: firstspritelump = 0, lastspritelump = 0
  integer, parameter :: MAXFRAMES = 29
  logical, allocatable :: spr_rotate(:, :)
  integer, allocatable :: spr_lump(:, :, :)       ! (rot 0..7, frame, sprite)
  logical, allocatable :: spr_flip(:, :, :)
  integer, allocatable :: spr_numframes(:)
  logical :: modifiedgame = .false.
  integer :: translation(0:255, 0:2)
  ! clipping
  integer :: ceilingclip(0:319), floorclip(0:319)
  integer, parameter :: MAXSOLID = 512
  integer :: solid_first(MAXSOLID), solid_last(MAXSOLID), newend = 0
  ! drawsegs
  integer, parameter :: MAXDRAWSEGS = 256
  integer, parameter :: SIL_NONE = 0, SIL_BOTTOM = 1, SIL_TOP = 2, SIL_BOTH = 3
  integer, parameter :: NOCLIP = -99999999
  type :: drawseg_t
    integer :: curline = 0, x1 = 0, x2 = 0
    integer(int32) :: scale1 = 0, scale2 = 0, scalestep = 0
    integer :: silhouette = 0
    integer(int32) :: bsilheight = 0, tsilheight = 0
    integer :: sprtopclip = NOCLIP, sprbottomclip = NOCLIP, maskedtexturecol = NOCLIP
  end type
  type(drawseg_t) :: drawsegs(0:MAXDRAWSEGS-1)
  integer :: ds_p = 0
  ! openings: 0..319 screenheightarray, 320..639 negonearray, then dynamic
  integer, parameter :: OP_SCREENHEIGHT = 0, OP_NEGONE = 320, OP_START = 640
  integer, allocatable :: openings(:)
  integer :: lastopening = OP_START
  ! visplanes
  integer, parameter :: MAXVISPLANES = 128
  type :: visplane_t
    integer(int32) :: height = 0
    integer :: picnum = 0, lightlevel = 0, minx = 0, maxx = 0
    integer :: top(-1:320) = 255, bottom(-1:320) = 0
  end type
  type(visplane_t) :: visplanes(0:MAXVISPLANES-1)
  integer :: lastvisplane = 0
  integer :: floorplane = -1, ceilingplane = -1
  integer :: spanstart(0:199)
  integer(int32) :: basexscale = 0, baseyscale = 0, planeheight = 0
  integer :: planezlight = 0
  integer :: ds_source = 0
  ! sprites to draw
  integer, parameter :: MAXVISSPRITES = 128
  type :: vissprite_t
    integer :: x1 = 0, x2 = 0
    integer(int32) :: gx = 0, gy = 0, gz = 0, gzt = 0, startfrac = 0, scale = 0, xiscale = 0, texturemid = 0
    integer :: patch = 0, colormap = 0, mobjflags = 0
  end type
  type(vissprite_t) :: vissprites(0:MAXVISSPRITES-1)
  integer :: nvissprites = 0
  integer :: clipbot(0:319), cliptop(0:319)
  ! column drawing state
  integer :: dc_x = 0, dc_yl = 0, dc_yh = 0
  integer(int32) :: dc_iscale = 0, dc_texturemid = 0
  integer :: dc_colormap = 0          ! offset into colormaps, or -1 for shadow
  integer :: dc_translation = -1
  integer :: dc_col(0:127)
  integer :: fuzzpos = 0
  integer, parameter :: FUZZ(0:49) = [1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, &
       -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1]
  ! segs
  integer :: curline = 0, frontsector = 0, backsector = -1
  integer(int32) :: rw_angle1 = 0, rw_normalangle = 0, rw_distance = 0, rw_scale = 0, rw_scalestep = 0
  integer(int32) :: rw_offset = 0, rw_centerangle = 0
  integer(int32) :: rw_midtexturemid = 0, rw_toptexturemid = 0, rw_bottomtexturemid = 0
  integer :: rw_x = 0, rw_stopx = 0
  integer :: walllights = 0
  logical :: segtextured = .false., markfloor = .false., markceiling = .false., maskedtexture = .false.
  integer :: midtexture = 0, toptexture = 0, bottomtexture = 0
  integer(int32) :: topfrac = 0, topstep = 0, bottomfrac = 0, bottomstep = 0
  integer(int32) :: pixhigh = 0, pixhighstep = 0, pixlow = 0, pixlowstep = 0
  integer :: maskedtexturecol = 0
  integer :: spritelights = 0
  integer :: mfloorclip = 0, mceilingclip = 0      ! offsets: mode 0 = openings base, mode 1 = clipbot/cliptop
  logical :: mclip_local = .false.
  integer(int32) :: spryscale = 0, sprtopscreen = 0
  integer :: skytexture_r = 0
  integer :: skyflat_r = -1
  ! patch posts of sprite drawing
  integer :: spritepatchlump = 0
contains

  ! ---------------------------------------------------------------- data (chapter 03 sections 4.2, 4.5)
  subroutine r_init_data(pwad_given)
    logical, intent(in) :: pwad_given
    integer :: t, i, c, x, x1, x2, p, pl, w, cnt, base, ofs, total, k
    integer, allocatable :: patchcount(:)
    modifiedgame = pwad_given
    allocate(tex_widthmask(0:numtextures-1), tex_compsize(0:numtextures-1), tex_height(0:numtextures-1))
    allocate(tex_colbase(0:numtextures), tex_comp(0:numtextures-1), tex_comp_done(0:numtextures-1))
    tex_comp_done = .false.
    total = 0
    do t = 0, numtextures - 1
      tex_colbase(t) = total
      total = total + max(texwidth(t), 1)
    end do
    tex_colbase(numtextures) = total
    allocate(tex_collump(0:total-1), tex_colofs(0:total-1))
    tex_collump = 0; tex_colofs = 0
    do t = 0, numtextures - 1
      w = 1
      do while (w * 2 <= texwidth(t))
        w = w * 2
      end do
      tex_widthmask(t) = w - 1
      tex_height(t) = texheight(t)
      base = tex_colbase(t)
      allocate(patchcount(0:max(texwidth(t), 1) - 1))
      patchcount = 0
      do p = 0, tex_npatch(t) - 1
        pl = tp_lump(tex_pfirst(t) + p)
        x1 = tp_x(tex_pfirst(t) + p)
        x2 = x1 + pic_width(pl)
        do x = max(x1, 0), min(x2, texwidth(t)) - 1
          patchcount(x) = iand(patchcount(x) + 1, 255)
          tex_collump(base + x) = pl
          tex_colofs(base + x) = iand(llong(pl, 8 + 4 * (x - x1)) + 3, 65535)
        end do
      end do
      tex_compsize(t) = 0
      do x = 0, texwidth(t) - 1
        if (patchcount(x) == 0) then
          write(0, '(a,a)') 'R_GenerateLookup: column without a patch in ', trim(texname(t))
          exit
        end if
        if (patchcount(x) > 1) then
          tex_collump(base + x) = -1
          tex_colofs(base + x) = iand(tex_compsize(t), 65535)
          if (tex_compsize(t) > 65536 - texheight(t)) call fatal('R_GenerateLookup: texture ' // trim(texname(t)) // &
            ' is >64k')
          tex_compsize(t) = tex_compsize(t) + texheight(t)
        end if
      end do
      deallocate(patchcount)
    end do
    ! sprites
    firstspritelump = get_num_for_name('S_START') + 1
    lastspritelump = get_num_for_name('S_END') - 1
    call init_sprite_defs()
    ! player colors
    do i = 0, 255
      if (i >= 112 .and. i <= 127) then
        translation(i, 0) = 96 + iand(i, 15)
        translation(i, 1) = 64 + iand(i, 15)
        translation(i, 2) = 32 + iand(i, 15)
      else
        translation(i, :) = i
      end if
    end do
    allocate(openings(0:OP_START + MAXDRAWSEGS * 3 * SCREENWIDTH + 2 * SCREENWIDTH))
    c = 0; k = 0; cnt = 0; ofs = 0
  end subroutine

  subroutine init_sprite_defs()
    integer :: s, l, frame, rot, maxframe, r, patched
    character(len=8) :: nm
    integer :: tlump(0:7, 0:MAXFRAMES-1), trot(0:MAXFRAMES-1)
    logical :: tflip(0:7, 0:MAXFRAMES-1)
    allocate(spr_rotate(0:MAXFRAMES-1, 0:NUMSPRITES-1), spr_lump(0:7, 0:MAXFRAMES-1, 0:NUMSPRITES-1))
    allocate(spr_flip(0:7, 0:MAXFRAMES-1, 0:NUMSPRITES-1), spr_numframes(0:NUMSPRITES-1))
    spr_numframes = 0
    spr_lump = -1
    spr_flip = .false.
    spr_rotate = .false.
    do s = 0, NUMSPRITES - 1
      trot = -1
      tlump = -1
      tflip = .false.
      maxframe = -1
      do l = firstspritelump, lastspritelump
        nm = lumpname_raw(l)
        if (upper(nm(1:4)) /= upper(SPRNAMES(s)(1:4))) cycle
        frame = iachar(nm(5:5)) - iachar('A')
        rot = iachar(nm(6:6)) - iachar('0')
        if (modifiedgame) then
          patched = get_num_for_name(nm)
        else
          patched = l
        end if
        call install(patched, frame, rot, .false.)
        if (len_trim(nm) >= 7 .and. nm(7:7) /= ' ') then
          frame = iachar(nm(7:7)) - iachar('A')
          rot = iachar(nm(8:8)) - iachar('0')
          call install(l, frame, rot, .true.)
        end if
      end do
      if (maxframe == -1) then
        spr_numframes(s) = 0
        cycle
      end if
      maxframe = maxframe + 1
      do frame = 0, maxframe - 1
        select case (trot(frame))
        case (-1)
          call fatal('R_InitSprites: No patches found for ' // SPRNAMES(s) // ' frame ' // achar(frame + 65))
        case (0)
        case (1)
          do r = 0, 7
            if (tlump(r, frame) == -1) call fatal('R_InitSprites: Sprite ' // SPRNAMES(s) // ' frame ' // &
              achar(frame + 65) // ' is missing rotations')
          end do
        end select
      end do
      spr_numframes(s) = maxframe
      do frame = 0, maxframe - 1
        spr_rotate(frame, s) = trot(frame) == 1
        spr_lump(:, frame, s) = tlump(:, frame)
        spr_flip(:, frame, s) = tflip(:, frame)
      end do
    end do
  contains
    subroutine install(lump, fr, rt, flipped)
      integer, intent(in) :: lump, fr, rt
      logical, intent(in) :: flipped
      integer :: q
      if (fr < 0 .or. fr >= 29 .or. rt < 0 .or. rt > 8) call fatal('R_InstallSpriteLump: Bad frame characters in lump ' &
        // trim(lumpname(lump)))
      if (fr > maxframe) maxframe = fr
      if (rt == 0) then
        if (trot(fr) == 0) call fatal('R_InitSprites: Sprite ' // SPRNAMES(s) // ' frame ' // achar(fr + 65) // &
          ' has multip rot=0 lump')
        if (trot(fr) == 1) call fatal('R_InitSprites: Sprite ' // SPRNAMES(s) // ' frame ' // achar(fr + 65) // &
          ' has rotations and a rot=0 lump')
        trot(fr) = 0
        do q = 0, 7
          tlump(q, fr) = lump
          tflip(q, fr) = flipped
        end do
        return
      end if
      if (trot(fr) == 0) call fatal('R_InitSprites: Sprite ' // SPRNAMES(s) // ' frame ' // achar(fr + 65) // &
        ' has rotations and a rot=0 lump')
      trot(fr) = 1
      q = rt - 1
      if (tlump(q, fr) /= -1) call fatal('R_InitSprites: Sprite ' // SPRNAMES(s) // ' : ' // achar(fr + 65) // &
        ' : ' // achar(rt + 48) // ' has two lumps mapped to it')
      tlump(q, fr) = lump
      tflip(q, fr) = flipped
    end subroutine
  end subroutine

  ! lump name as stored (case kept is not available: names are stored in capitals)
  function lumpname_raw(l) result(nm)
    integer, intent(in) :: l
    character(len=8) :: nm
    nm = lumpname(l)
  end function

  ! ---------------------------------------------------------------- texture columns (section 7)
  subroutine gen_composite(t)
    integer, intent(in) :: t
    integer :: n8, p, pl, x1, x2, x, base, ofs, top, cnt, pos, i, cofs
    n8 = iand(tex_compsize(t) + 7, not(7))
    allocate(tex_comp(t)%d(0:n8 + 24 - 1))
    tex_comp(t)%d = 0
    base = tex_colbase(t)
    do p = 0, tex_npatch(t) - 1
      pl = tp_lump(tex_pfirst(t) + p)
      x1 = tp_x(tex_pfirst(t) + p)
      x2 = x1 + pic_width(pl)
      do x = max(x1, 0), min(x2, texwidth(t)) - 1
        if (tex_collump(base + x) >= 0) cycle
        cofs = tex_colofs(base + x)
        ofs = llong(pl, 8 + 4 * (x - x1))
        do
          top = lbyte(pl, ofs)
          if (top == 255) exit
          cnt = lbyte(pl, ofs + 1)
          pos = tp_y(tex_pfirst(t) + p) + top
          i = cnt
          if (pos < 0) then
            i = i + pos
            pos = 0
          end if
          if (pos + i > texheight(t)) i = texheight(t) - pos
          if (i > 0) then
            do top = 0, i - 1
              if (cofs + pos + top < n8) tex_comp(t)%d(cofs + pos + top) = int(lbyte(pl, ofs + 3 + top), int8)
            end do
          end if
          ofs = ofs + cnt + 4
          if (ofs >= size(lcache(pl)%d)) exit
        end do
      end do
    end do
    call put32(n8, n8 + 40)
    call put32(n8 + 16, 1)
    call put32(n8 + 20, int(z'1D4A11'))
    tex_comp_done(t) = .true.
  contains
    subroutine put32(o, v)
      integer, intent(in) :: o, v
      tex_comp(t)%d(o) = int(iand(v, 255), int8)
      tex_comp(t)%d(o + 1) = int(iand(shifta(v, 8), 255), int8)
      tex_comp(t)%d(o + 2) = int(iand(shifta(v, 16), 255), int8)
      tex_comp(t)%d(o + 3) = int(iand(shifta(v, 24), 255), int8)
    end subroutine
  end subroutine

  ! byte number i of the column source (lump >= 0: picture lump; -1: composite of texture t)
  integer function colbyte(t, lump, ofs)
    integer, intent(in) :: t, lump, ofs
    if (lump > 0) then
      colbyte = lbyte(lump, ofs)
    else
      if (.not. tex_comp_done(t)) call gen_composite(t)
      if (ofs < 0 .or. ofs > ubound(tex_comp(t)%d, 1)) then
        colbyte = 0
      else
        colbyte = iand(int(tex_comp(t)%d(ofs)), 255)
      end if
    end if
  end function

  subroutine get_column(t, col0, lump, ofs)
    integer, intent(in) :: t, col0
    integer, intent(out) :: lump, ofs
    integer :: col
    col = iand(col0, tex_widthmask(t))
    if (col >= texwidth(t)) col = 0
    lump = tex_collump(tex_colbase(t) + col)
    ofs = tex_colofs(tex_colbase(t) + col)
  end subroutine

  subroutine fetch_column(t, col)
    integer, intent(in) :: t, col
    integer :: lump, ofs, i
    call get_column(t, col, lump, ofs)
    do i = 0, 127
      dc_col(i) = colbyte(t, lump, ofs + i)
    end do
  end subroutine

  ! ---------------------------------------------------------------- view size (section 2, 3.1, 4)
  subroutine r_execute_set_view_size()
    integer :: i, j, startmap, level, t, x
    integer(int32) :: cosadj, dy, focallength, scale
    setsizeneeded = .false.
    if (setblocks == 11) then
      scaledviewwidth = SCREENWIDTH
      vheight = SCREENHEIGHT
    else
      scaledviewwidth = setblocks * 32
      vheight = iand((setblocks * 168) / 10, not(7))
    end if
    detailshift = setdetail
    viewwidth = shifta(scaledviewwidth, detailshift)
    centery = vheight / 2
    centerx = viewwidth / 2
    centerxfrac = shiftl(centerx, 16)
    centeryfrac = shiftl(centery, 16)
    projection = centerxfrac
    viewwindowx = shifta(SCREENWIDTH - scaledviewwidth, 1)
    if (scaledviewwidth == SCREENWIDTH) then
      viewwindowy = 0
    else
      viewwindowy = shifta(168 - vheight, 1)
    end if
    ! texture mapping
    focallength = fdiv(centerxfrac, finetangent(2048 + 1024))
    do i = 0, 4095
      if (finetangent(i) > FRACUNIT * 2) then
        t = -1
      else if (finetangent(i) < -FRACUNIT * 2) then
        t = viewwidth + 1
      else
        t = fmul(finetangent(i), focallength)
        t = shifta(centerxfrac - t + FRACUNIT - 1, 16)
        if (t < -1) then
          t = -1
        else if (t > viewwidth + 1) then
          t = viewwidth + 1
        end if
      end if
      viewangletox(i) = t
    end do
    do x = 0, viewwidth
      i = 0
      do while (viewangletox(i) > x)
        i = i + 1
      end do
      xtoviewangle(x) = shiftl(i, 19) - ANG90
    end do
    do i = 0, 4095
      if (viewangletox(i) == -1) then
        viewangletox(i) = 0
      else if (viewangletox(i) == viewwidth + 1) then
        viewangletox(i) = viewwidth
      end if
    end do
    clipangle = xtoviewangle(0)
    pspritescale = (FRACUNIT * viewwidth) / SCREENWIDTH
    pspriteiscale = (FRACUNIT * SCREENWIDTH) / viewwidth
    do i = 0, SCREENWIDTH - 1
      openings(OP_SCREENHEIGHT + i) = vheight
      openings(OP_NEGONE + i) = -1
    end do
    do i = 0, vheight - 1
      dy = shiftl(i - vheight / 2, 16) + FRACUNIT / 2
      dy = iabs32(dy)
      yslope(i) = fdiv(shiftl(viewwidth, detailshift) / 2 * FRACUNIT, dy)
    end do
    do i = 0, viewwidth - 1
      cosadj = iabs32(finecosine(fineidx(xtoviewangle(i))))
      distscale(i) = fdiv(FRACUNIT, cosadj)
    end do
    do i = 0, 15
      startmap = ((15 - i) * 2) * 32 / 16
      do j = 0, 47
        level = startmap - j * SCREENWIDTH / shiftl(viewwidth, detailshift) / 2
        if (level < 0) level = 0
        if (level >= 32) level = 31
        scalelight(i, j) = level * 256
      end do
      do j = 0, 127
        scale = fdiv(160 * FRACUNIT, shiftl(j + 1, 20))
        scale = shifta(scale, 12)
        level = startmap - scale / 2
        if (level < 0) level = 0
        if (level >= 32) level = 31
        zlight(i, j) = level * 256
      end do
    end do
  end subroutine

  ! ---------------------------------------------------------------- column and span drawing
  subroutine draw_column()
    integer :: count, y, dest
    integer(int32) :: frac
    count = dc_yh - dc_yl
    if (count < 0) return
    if (dc_x < 0 .or. dc_x >= SCREENWIDTH .or. dc_yl < 0 .or. dc_yh >= SCREENHEIGHT) &
      call fatal('R_DrawColumn: ' // itoa(dc_yl) // ' to ' // itoa(dc_yh) // ' at ' // itoa(dc_x))
    frac = dc_texturemid + (dc_yl - centery) * dc_iscale
    do y = dc_yl, dc_yh
      dest = (viewwindowy + y) * SCREENWIDTH + viewwindowx + shiftl(dc_x, detailshift)
      screen(dest) = colormaps(dc_colormap + dc_col(iand(shifta(frac, 16), 127)))
      if (detailshift == 1) screen(dest + 1) = screen(dest)
      frac = frac + dc_iscale
    end do
  end subroutine

  subroutine draw_span(y, x1, x2, xfrac, yfrac, xstep, ystep, cmap)
    integer, intent(in) :: y, x1, x2, cmap
    integer(int32), intent(in) :: xfrac, yfrac, xstep, ystep
    integer(int64) :: position, step
    integer :: x, spot, dest
    position = ior(iand(shiftl(int(xfrac, int64), 10), int(z'FFFF0000', int64)), &
                   iand(shifta(int(yfrac, int64), 6), int(z'0000FFFF', int64)))
    step = ior(iand(shiftl(int(xstep, int64), 10), int(z'FFFF0000', int64)), &
               iand(shifta(int(ystep, int64), 6), int(z'0000FFFF', int64)))
    if (x2 < x1) return
    if (x1 < 0 .or. x2 >= SCREENWIDTH .or. y < 0 .or. y > SCREENHEIGHT) call fatal('R_DrawSpan: bad span')
    do x = x1, x2
      spot = int(ior(iand(shifta(position, 4), 4032_int64), shifta(position, 26)))
      dest = (viewwindowy + y) * SCREENWIDTH + viewwindowx + shiftl(x, detailshift)
      screen(dest) = colormaps(cmap + lbyte(ds_source, spot))
      if (detailshift == 1) screen(dest + 1) = screen(dest)
      position = iand(position + step, int(z'FFFFFFFF', int64))
    end do
  end subroutine

  ! ---------------------------------------------------------------- frame setup
  subroutine r_setup_frame(p)
    integer, intent(in) :: p
    integer :: m
    viewplayer = p
    m = players(p)%mo
    viewx = mo(m)%x
    viewy = mo(m)%y
    viewangle = mo(m)%angle + viewangleoffset
    extralight = players(p)%extralight
    viewz = players(p)%viewz
    viewsin = finesine(fineidx(viewangle))
    viewcos = finecosine(fineidx(viewangle))
    if (players(p)%fixedcolormap /= 0) then
      fixedcolormap = players(p)%fixedcolormap * 256
    else
      fixedcolormap = -1
    end if
    rvalidcount = rvalidcount + 1
    if (.not. allocated(sec_rvalid)) then
      allocate(sec_rvalid(0:numsectors))
      sec_rvalid = 0
    else if (size(sec_rvalid) < numsectors + 1) then
      deallocate(sec_rvalid)
      allocate(sec_rvalid(0:numsectors))
      sec_rvalid = 0
    end if
  end subroutine

  integer(int32) function r_point_to_angle(x, y)
    integer(int32), intent(in) :: x, y
    r_point_to_angle = point_to_angle2(viewx, viewy, x, y)
  end function

  integer(int32) function r_point_to_dist(x, y)
    integer(int32), intent(in) :: x, y
    integer(int32) :: dx, dy, t
    integer :: angle
    dx = iabs32(x - viewx)
    dy = iabs32(y - viewy)
    if (dx == 0 .and. dy == 0) then
      r_point_to_dist = 0
      return
    end if
    if (dy > dx) then
      t = dx; dx = dy; dy = t
    end if
    angle = fineidx(tantoangle(shifta(fdiv(dy, dx), 5)) + ANG90)
    r_point_to_dist = fdiv(dx, finesine(angle))
  end function

  ! ---------------------------------------------------------------- planes (section 6)
  subroutine r_clear_planes()
    integer :: i, angle
    do i = 0, viewwidth - 1
      floorclip(i) = vheight
      ceilingclip(i) = -1
    end do
    lastvisplane = 0
    lastopening = OP_START
    angle = fineidx(viewangle - ANG90)
    basexscale = fdiv(finecosine(angle), centerxfrac)
    baseyscale = -fdiv(finesine(angle), centerxfrac)
  end subroutine

  integer function r_find_plane(height0, picnum, lightlevel0)
    integer(int32), intent(in) :: height0
    integer, intent(in) :: picnum, lightlevel0
    integer(int32) :: height
    integer :: lightlevel, i
    height = height0; lightlevel = lightlevel0
    if (picnum == skyflatnum) then
      height = 0
      lightlevel = 0
    end if
    do i = 0, lastvisplane - 1
      if (height == visplanes(i)%height .and. picnum == visplanes(i)%picnum .and. &
          lightlevel == visplanes(i)%lightlevel) then
        r_find_plane = i
        return
      end if
    end do
    if (lastvisplane == MAXVISPLANES) call fatal('R_FindPlane: no more visplanes')
    i = lastvisplane
    lastvisplane = lastvisplane + 1
    visplanes(i)%height = height
    visplanes(i)%picnum = picnum
    visplanes(i)%lightlevel = lightlevel
    visplanes(i)%minx = SCREENWIDTH
    visplanes(i)%maxx = -1
    visplanes(i)%top = 255
    r_find_plane = i
  end function

  integer function r_check_plane(pl, start, stop)
    integer, intent(in) :: pl, start, stop
    integer :: intrl, intrh, unionl, unionh, x, n
    if (start < visplanes(pl)%minx) then
      intrl = visplanes(pl)%minx
      unionl = start
    else
      unionl = visplanes(pl)%minx
      intrl = start
    end if
    if (stop > visplanes(pl)%maxx) then
      intrh = visplanes(pl)%maxx
      unionh = stop
    else
      unionh = visplanes(pl)%maxx
      intrh = stop
    end if
    do x = intrl, intrh
      if (visplanes(pl)%top(x) /= 255) exit
    end do
    if (x > intrh) then
      visplanes(pl)%minx = unionl
      visplanes(pl)%maxx = unionh
      r_check_plane = pl
      return
    end if
    if (lastvisplane == MAXVISPLANES) call fatal('R_CheckPlane: no more visplanes')
    n = lastvisplane
    lastvisplane = lastvisplane + 1
    visplanes(n)%height = visplanes(pl)%height
    visplanes(n)%picnum = visplanes(pl)%picnum
    visplanes(n)%lightlevel = visplanes(pl)%lightlevel
    visplanes(n)%minx = start
    visplanes(n)%maxx = stop
    visplanes(n)%top = 255
    r_check_plane = n
  end function

  subroutine r_map_plane(y, x1, x2)
    integer, intent(in) :: y, x1, x2
    integer(int32) :: distance, length, xstep, ystep, xfrac, yfrac
    integer :: angle, index, cmap
    distance = fmul(planeheight, yslope(y))
    xstep = fmul(distance, basexscale)
    ystep = fmul(distance, baseyscale)
    length = fmul(distance, distscale(x1))
    angle = fineidx(viewangle + xtoviewangle(x1))
    xfrac = viewx + fmul(finecosine(angle), length)
    yfrac = -viewy - fmul(finesine(angle), length)
    if (fixedcolormap >= 0) then
      cmap = fixedcolormap
    else
      index = int(shifta(u32(distance), 20))
      if (index >= 128) index = 127
      cmap = zlight(planezlight, index)
    end if
    call draw_span(y, x1, x2, xfrac, yfrac, xstep, ystep, cmap)
  end subroutine

  subroutine r_make_spans(x, t1_0, b1_0, t2_0, b2_0)
    integer, intent(in) :: x, t1_0, b1_0, t2_0, b2_0
    integer :: t1, b1, t2, b2
    t1 = t1_0; b1 = b1_0; t2 = t2_0; b2 = b2_0
    do while (t1 < t2 .and. t1 <= b1)
      call r_map_plane(t1, spanstart(t1), x - 1)
      t1 = t1 + 1
    end do
    do while (b1 > b2 .and. b1 >= t1)
      call r_map_plane(b1, spanstart(b1), x - 1)
      b1 = b1 - 1
    end do
    do while (t2 < t1 .and. t2 <= b2)
      spanstart(t2) = x
      t2 = t2 + 1
    end do
    do while (b2 > b1 .and. b2 >= t2)
      spanstart(b2) = x
      b2 = b2 - 1
    end do
  end subroutine

  subroutine r_draw_planes()
    integer :: i, x, light, angle, stop, lump, ofs, flat
    if (ds_p > MAXDRAWSEGS) call fatal('R_DrawPlanes: drawsegs overflow')
    if (lastopening - OP_START > 20480) call fatal('R_DrawPlanes: opening overflow')
    do i = 0, lastvisplane - 1
      associate (pl => visplanes(i))
        if (pl%minx > pl%maxx) cycle
        if (pl%picnum == skyflatnum) then
          dc_iscale = shifta(pspriteiscale, detailshift)
          dc_colormap = 0
          dc_texturemid = 100 * FRACUNIT
          do x = pl%minx, pl%maxx
            dc_yl = pl%top(x)
            dc_yh = pl%bottom(x)
            if (dc_yl <= dc_yh) then
              angle = int(shifta(u32(viewangle + xtoviewangle(x)), 22))
              dc_x = x
              call fetch_column(skytexture, angle)
              call draw_column()
            end if
          end do
          cycle
        end if
        flat = pl%picnum
        if (flat >= 0 .and. flat <= ubound(flattranslation, 1)) flat = flattranslation(flat)
        ds_source = firstflat + flat
        if (ds_source < 0 .or. ds_source >= numlumps) ds_source = firstflat
        planeheight = iabs32(pl%height - viewz)
        light = shifta(pl%lightlevel, 4) + extralight
        if (light >= 16) light = 15
        if (light < 0) light = 0
        planezlight = light
        pl%top(pl%maxx + 1) = 255
        pl%top(pl%minx - 1) = 255
        stop = pl%maxx + 1
        do x = pl%minx, stop
          call r_make_spans(x, pl%top(x - 1), pl%bottom(x - 1), pl%top(x), pl%bottom(x))
        end do
      end associate
    end do
    lump = 0; ofs = 0
  end subroutine

  ! ---------------------------------------------------------------- BSP walk (section 5.1)
  subroutine r_clear_clip_segs()
    solid_first(1) = -2147483647; solid_last(1) = -1
    solid_first(2) = viewwidth; solid_last(2) = 2147483647
    newend = 3
  end subroutine

  subroutine r_clip_solid_wall_segment(first, last)
    integer, intent(in) :: first, last
    integer :: start, nxt
    start = 1
    do while (solid_last(start) < first - 1)
      start = start + 1
    end do
    if (first < solid_first(start)) then
      if (last < solid_first(start) - 1) then
        call r_store_wall_range(first, last)
        nxt = newend
        newend = newend + 1
        if (newend > MAXSOLID) call fatal('R_ClipSolidWallSegment: overflow')
        do while (nxt /= start)
          solid_first(nxt) = solid_first(nxt - 1)
          solid_last(nxt) = solid_last(nxt - 1)
          nxt = nxt - 1
        end do
        solid_first(nxt) = first
        solid_last(nxt) = last
        return
      end if
      call r_store_wall_range(first, solid_first(start) - 1)
      solid_first(start) = first
    end if
    if (last <= solid_last(start)) return
    nxt = start
    do while (last >= solid_first(nxt + 1) - 1)
      call r_store_wall_range(solid_last(nxt) + 1, solid_first(nxt + 1) - 1)
      nxt = nxt + 1
      if (last <= solid_last(nxt)) then
        solid_last(start) = solid_last(nxt)
        goto 100
      end if
    end do
    call r_store_wall_range(solid_last(nxt) + 1, last)
    solid_last(start) = last
100 continue
    if (nxt == start) return
    ! the original copies one entry too many (from the free slot), so the count keeps one extra
    do while (nxt /= newend)
      nxt = nxt + 1
      start = start + 1
      solid_first(start) = solid_first(nxt)
      solid_last(start) = solid_last(nxt)
    end do
    newend = start + 1
    if (newend >= MAXSOLID) call fatal('R_ClipSolidWallSegment: overflow')
  end subroutine

  subroutine r_clip_pass_wall_segment(first, last)
    integer, intent(in) :: first, last
    integer :: start
    start = 1
    do while (solid_last(start) < first - 1)
      start = start + 1
    end do
    if (first < solid_first(start)) then
      if (last < solid_first(start) - 1) then
        call r_store_wall_range(first, last)
        return
      end if
      call r_store_wall_range(first, solid_first(start) - 1)
    end if
    if (last <= solid_last(start)) return
    do while (last >= solid_first(start + 1) - 1)
      call r_store_wall_range(solid_last(start) + 1, solid_first(start + 1) - 1)
      start = start + 1
      if (last <= solid_last(start)) return
    end do
    call r_store_wall_range(solid_last(start) + 1, last)
  end subroutine

  subroutine r_add_line(sg)
    integer, intent(in) :: sg
    integer(int32) :: angle1, angle2, span, tspan
    integer :: x1, x2, bs, fs
    curline = sg
    angle1 = r_point_to_angle(vertexes(segs(sg)%v1)%x, vertexes(segs(sg)%v1)%y)
    angle2 = r_point_to_angle(vertexes(segs(sg)%v2)%x, vertexes(segs(sg)%v2)%y)
    span = angle1 - angle2
    if (.not. ult(span, ANG180)) return
    rw_angle1 = angle1
    angle1 = angle1 - viewangle
    angle2 = angle2 - viewangle
    tspan = angle1 + clipangle
    if (ugt(tspan, 2 * clipangle)) then
      tspan = tspan - 2 * clipangle
      if (.not. ult(tspan, span)) return
      angle1 = clipangle
    end if
    tspan = clipangle - angle2
    if (ugt(tspan, 2 * clipangle)) then
      tspan = tspan - 2 * clipangle
      if (.not. ult(tspan, span)) return
      angle2 = -clipangle
    end if
    x1 = viewangletox(fineidx(angle1 + ANG90))
    x2 = viewangletox(fineidx(angle2 + ANG90))
    if (x1 == x2) return
    backsector = segs(sg)%backsector
    fs = frontsector
    bs = backsector
    if (bs < 0) goto 200
    if (sectors(bs)%ceilingheight <= sectors(fs)%floorheight .or. &
        sectors(bs)%floorheight >= sectors(fs)%ceilingheight) goto 200
    if (sectors(bs)%ceilingheight /= sectors(fs)%ceilingheight .or. &
        sectors(bs)%floorheight /= sectors(fs)%floorheight) goto 100
    if (sectors(bs)%ceilingpic == sectors(fs)%ceilingpic .and. sectors(bs)%floorpic == sectors(fs)%floorpic .and. &
        sectors(bs)%lightlevel == sectors(fs)%lightlevel .and. sides(segs(sg)%sidedef)%midtexture == 0) return
100 continue
    call r_clip_pass_wall_segment(x1, x2 - 1)
    return
200 continue
    call r_clip_solid_wall_segment(x1, x2 - 1)
  end subroutine

  logical function r_check_bbox(bb)
    integer(int32), intent(in) :: bb(4)
    integer :: boxx, boxy, boxpos, sx1, sx2, start
    integer(int32) :: x1, y1, x2, y2, angle1, angle2, span, tspan
    integer, parameter :: CC(4, 0:10) = reshape([4, 1, 3, 2,  4, 1, 3, 1,  4, 2, 3, 1,  1, 1, 1, 1, &
         3, 1, 3, 2,  1, 1, 1, 1,  4, 2, 4, 1,  1, 1, 1, 1,  3, 1, 4, 2,  3, 2, 4, 2,  3, 2, 4, 1], [4, 11])
    if (viewx <= bb(BOXLEFT)) then
      boxx = 0
    else if (viewx < bb(BOXRIGHT)) then
      boxx = 1
    else
      boxx = 2
    end if
    if (viewy >= bb(BOXTOP)) then
      boxy = 0
    else if (viewy > bb(BOXBOTTOM)) then
      boxy = 1
    else
      boxy = 2
    end if
    boxpos = shiftl(boxy, 2) + boxx
    if (boxpos == 5) then
      r_check_bbox = .true.
      return
    end if
    x1 = bb(CC(1, boxpos)); y1 = bb(CC(2, boxpos))
    x2 = bb(CC(3, boxpos)); y2 = bb(CC(4, boxpos))
    angle1 = r_point_to_angle(x1, y1) - viewangle
    angle2 = r_point_to_angle(x2, y2) - viewangle
    span = angle1 - angle2
    r_check_bbox = .true.
    if (.not. ult(span, ANG180)) return
    tspan = angle1 + clipangle
    if (ugt(tspan, 2 * clipangle)) then
      tspan = tspan - 2 * clipangle
      if (.not. ult(tspan, span)) then
        r_check_bbox = .false.; return
      end if
      angle1 = clipangle
    end if
    tspan = clipangle - angle2
    if (ugt(tspan, 2 * clipangle)) then
      tspan = tspan - 2 * clipangle
      if (.not. ult(tspan, span)) then
        r_check_bbox = .false.; return
      end if
      angle2 = -clipangle
    end if
    sx1 = viewangletox(fineidx(angle1 + ANG90))
    sx2 = viewangletox(fineidx(angle2 + ANG90))
    if (sx1 == sx2) then
      r_check_bbox = .false.; return
    end if
    sx2 = sx2 - 1
    start = 1
    do while (solid_last(start) < sx2)
      start = start + 1
    end do
    if (sx1 >= solid_first(start) .and. sx2 <= solid_last(start)) r_check_bbox = .false.
  end function

  subroutine r_subsector(num)
    integer, intent(in) :: num
    integer :: sg, cnt, sec
    if (num < 0 .or. num >= numsubsectors) call fatal('R_Subsector: ss out of range')
    sec = subsectors(num)%sector
    frontsector = sec
    if (sectors(sec)%floorheight < viewz) then
      floorplane = r_find_plane(sectors(sec)%floorheight, sectors(sec)%floorpic, sectors(sec)%lightlevel)
    else
      floorplane = -1
    end if
    if (sectors(sec)%ceilingheight > viewz .or. sectors(sec)%ceilingpic == skyflatnum) then
      ceilingplane = r_find_plane(sectors(sec)%ceilingheight, sectors(sec)%ceilingpic, sectors(sec)%lightlevel)
    else
      ceilingplane = -1
    end if
    call r_add_sprites(sec)
    sg = subsectors(num)%firstline
    do cnt = 1, subsectors(num)%numlines
      call r_add_line(sg)
      sg = sg + 1
    end do
    if (count_closed_areas() > 32) call fatal('R_Subsector: solidsegs overflow')
  end subroutine

  integer function count_closed_areas()
    count_closed_areas = newend - 1
  end function

  recursive subroutine r_render_bsp_node(bspnum)
    integer, intent(in) :: bspnum
    integer :: side
    if (bspnum == -1) then
      call r_subsector(0)
      return
    end if
    if (iand(bspnum, 32768) /= 0) then
      call r_subsector(iand(bspnum, 32767))
      return
    end if
    side = point_on_node_side(viewx, viewy, bspnum)
    call r_render_bsp_node(nodes(bspnum)%children(side + 1))
    if (r_check_bbox(nodes(bspnum)%bbox(:, ieor(side, 1) + 1))) &
      call r_render_bsp_node(nodes(bspnum)%children(ieor(side, 1) + 1))
  end subroutine

  ! ---------------------------------------------------------------- walls (sections 5.2 to 5.5)
  integer(int32) function r_scale_from_global_angle(visangle)
    integer(int32), intent(in) :: visangle
    integer(int32) :: anglea, angleb, sinea, sineb, num, den
    anglea = ANG90 + (visangle - viewangle)
    angleb = ANG90 + (visangle - rw_normalangle)
    sinea = finesine(fineidx(anglea))
    sineb = finesine(fineidx(angleb))
    num = shiftl(fmul(projection, sineb), detailshift)
    den = fmul(rw_distance, sinea)
    if (den > shifta(num, 16)) then
      r_scale_from_global_angle = fdiv(num, den)
      if (r_scale_from_global_angle > 64 * FRACUNIT) then
        r_scale_from_global_angle = 64 * FRACUNIT
      else if (r_scale_from_global_angle < 256) then
        r_scale_from_global_angle = 256
      end if
    else
      r_scale_from_global_angle = 64 * FRACUNIT
    end if
  end function

  integer function s16w(v)
    integer, intent(in) :: v
    s16w = iand(v, 65535)
    if (s16w >= 32768) s16w = s16w - 65536
  end function

  subroutine r_store_wall_range(start, stop)
    integer, intent(in) :: start, stop
    integer :: sd, ld, fs, bs, lightnum, i
    integer(int32) :: offsetangle, distangle, hyp, sineval, worldtop, worldbottom, worldhigh, worldlow, vtop
    integer(int32) :: v1x, v1y
    if (ds_p == MAXDRAWSEGS) return
    if (start >= viewwidth .or. start > stop) call fatal('Bad R_RenderWallRange: ' // itoa(start) // ' to ' // itoa(stop))
    sd = segs(curline)%sidedef
    ld = segs(curline)%linedef
    fs = frontsector
    bs = backsector
    lines(ld)%flags = ior(lines(ld)%flags, 256)
    rw_normalangle = segs(curline)%angle + ANG90
    offsetangle = iabs32(rw_normalangle - rw_angle1)
    if (ugt(offsetangle, ANG90)) offsetangle = ANG90
    distangle = ANG90 - offsetangle
    v1x = vertexes(segs(curline)%v1)%x
    v1y = vertexes(segs(curline)%v1)%y
    hyp = r_point_to_dist(v1x, v1y)
    sineval = finesine(fineidx(distangle))
    rw_distance = fmul(hyp, sineval)
    rw_x = start
    rw_stopx = stop + 1
    associate (ds => drawsegs(ds_p))
      ds%x1 = start
      ds%x2 = stop
      ds%curline = curline
      rw_scale = r_scale_from_global_angle(viewangle + xtoviewangle(start))
      ds%scale1 = rw_scale
      if (stop > start) then
        ds%scale2 = r_scale_from_global_angle(viewangle + xtoviewangle(stop))
        rw_scalestep = (ds%scale2 - rw_scale) / (stop - start)
        ds%scalestep = rw_scalestep
      else
        ds%scale2 = ds%scale1
        rw_scalestep = 0
        ds%scalestep = 0
      end if
      worldtop = sectors(fs)%ceilingheight - viewz
      worldbottom = sectors(fs)%floorheight - viewz
      midtexture = 0; toptexture = 0; bottomtexture = 0
      maskedtexture = .false.
      ds%maskedtexturecol = NOCLIP
      worldhigh = 0; worldlow = 0
      if (bs < 0) then
        midtexture = texturetranslation(sides(sd)%midtexture)
        markfloor = .true.; markceiling = .true.
        if (iand(lines(ld)%flags, 16) /= 0) then
          vtop = sectors(fs)%floorheight + shiftl(texheight(sides(sd)%midtexture), 16)
          rw_midtexturemid = vtop - viewz
        else
          rw_midtexturemid = worldtop
        end if
        rw_midtexturemid = rw_midtexturemid + sides(sd)%rowoffset
        ds%silhouette = SIL_BOTH
        ds%sprtopclip = OP_SCREENHEIGHT
        ds%sprbottomclip = OP_NEGONE
        ds%bsilheight = MAXINT
        ds%tsilheight = MININT
      else
        ds%sprtopclip = NOCLIP
        ds%sprbottomclip = NOCLIP
        ds%silhouette = 0
        if (sectors(fs)%floorheight > sectors(bs)%floorheight) then
          ds%silhouette = SIL_BOTTOM
          ds%bsilheight = sectors(fs)%floorheight
        else if (sectors(bs)%floorheight > viewz) then
          ds%silhouette = SIL_BOTTOM
          ds%bsilheight = MAXINT
        end if
        if (sectors(fs)%ceilingheight < sectors(bs)%ceilingheight) then
          ds%silhouette = ior(ds%silhouette, SIL_TOP)
          ds%tsilheight = sectors(fs)%ceilingheight
        else if (sectors(bs)%ceilingheight < viewz) then
          ds%silhouette = ior(ds%silhouette, SIL_TOP)
          ds%tsilheight = MININT
        end if
        if (sectors(bs)%ceilingheight <= sectors(fs)%floorheight) then
          ds%sprbottomclip = OP_NEGONE
          ds%bsilheight = MAXINT
          ds%silhouette = ior(ds%silhouette, SIL_BOTTOM)
        end if
        if (sectors(bs)%floorheight >= sectors(fs)%ceilingheight) then
          ds%sprtopclip = OP_SCREENHEIGHT
          ds%tsilheight = MININT
          ds%silhouette = ior(ds%silhouette, SIL_TOP)
        end if
        worldhigh = sectors(bs)%ceilingheight - viewz
        worldlow = sectors(bs)%floorheight - viewz
        if (sectors(fs)%ceilingpic == skyflatnum .and. sectors(bs)%ceilingpic == skyflatnum) worldtop = worldhigh
        markfloor = worldlow /= worldbottom .or. sectors(bs)%floorpic /= sectors(fs)%floorpic .or. &
          sectors(bs)%lightlevel /= sectors(fs)%lightlevel
        markceiling = worldhigh /= worldtop .or. sectors(bs)%ceilingpic /= sectors(fs)%ceilingpic .or. &
          sectors(bs)%lightlevel /= sectors(fs)%lightlevel
        if (sectors(bs)%ceilingheight <= sectors(fs)%floorheight .or. &
            sectors(bs)%floorheight >= sectors(fs)%ceilingheight) then
          markceiling = .true.; markfloor = .true.
        end if
        if (worldhigh < worldtop) then
          toptexture = texturetranslation(sides(sd)%toptexture)
          if (iand(lines(ld)%flags, 8) /= 0) then
            rw_toptexturemid = worldtop
          else
            vtop = sectors(bs)%ceilingheight + shiftl(texheight(sides(sd)%toptexture), 16)
            rw_toptexturemid = vtop - viewz
          end if
        end if
        if (worldlow > worldbottom) then
          bottomtexture = texturetranslation(sides(sd)%bottomtexture)
          if (iand(lines(ld)%flags, 16) /= 0) then
            rw_bottomtexturemid = worldtop
          else
            rw_bottomtexturemid = worldlow
          end if
        end if
        rw_toptexturemid = rw_toptexturemid + sides(sd)%rowoffset
        rw_bottomtexturemid = rw_bottomtexturemid + sides(sd)%rowoffset
        if (sides(sd)%midtexture /= 0) then
          maskedtexture = .true.
          maskedtexturecol = lastopening - rw_x
          ds%maskedtexturecol = maskedtexturecol
          lastopening = lastopening + rw_stopx - rw_x
        end if
      end if
      segtextured = midtexture /= 0 .or. toptexture /= 0 .or. bottomtexture /= 0 .or. maskedtexture
      if (segtextured) then
        offsetangle = rw_normalangle - rw_angle1
        if (ugt(offsetangle, ANG180)) offsetangle = -offsetangle
        if (ugt(offsetangle, ANG90)) offsetangle = ANG90
        sineval = finesine(fineidx(offsetangle))
        rw_offset = fmul(hyp, sineval)
        if (ult(rw_normalangle - rw_angle1, ANG180)) rw_offset = -rw_offset
        rw_offset = rw_offset + sides(sd)%textureoffset + segs(curline)%offset
        rw_centerangle = ANG90 + viewangle - rw_normalangle
        if (fixedcolormap < 0) then
          lightnum = shifta(sectors(fs)%lightlevel, 4) + extralight
          if (vertexes(segs(curline)%v1)%y == vertexes(segs(curline)%v2)%y) then
            lightnum = lightnum - 1
          else if (vertexes(segs(curline)%v1)%x == vertexes(segs(curline)%v2)%x) then
            lightnum = lightnum + 1
          end if
          if (lightnum < 0) lightnum = 0
          if (lightnum >= 16) lightnum = 15
          walllights = lightnum
        end if
      end if
      if (sectors(fs)%floorheight >= viewz) markfloor = .false.
      if (sectors(fs)%ceilingheight <= viewz .and. sectors(fs)%ceilingpic /= skyflatnum) markceiling = .false.
      worldtop = shifta(worldtop, 4)
      worldbottom = shifta(worldbottom, 4)
      topstep = -fmul(rw_scalestep, worldtop)
      topfrac = shifta(centeryfrac, 4) - fmul(worldtop, rw_scale)
      bottomstep = -fmul(rw_scalestep, worldbottom)
      bottomfrac = shifta(centeryfrac, 4) - fmul(worldbottom, rw_scale)
      if (bs >= 0) then
        worldhigh = shifta(worldhigh, 4)
        worldlow = shifta(worldlow, 4)
        if (worldhigh < worldtop) then
          pixhigh = shifta(centeryfrac, 4) - fmul(worldhigh, rw_scale)
          pixhighstep = -fmul(rw_scalestep, worldhigh)
        end if
        if (worldlow > worldbottom) then
          pixlow = shifta(centeryfrac, 4) - fmul(worldlow, rw_scale)
          pixlowstep = -fmul(rw_scalestep, worldlow)
        end if
      end if
      if (markceiling .and. ceilingplane >= 0) ceilingplane = r_check_plane(ceilingplane, rw_x, rw_stopx - 1)
      if (markfloor .and. floorplane >= 0) floorplane = r_check_plane(floorplane, rw_x, rw_stopx - 1)
      call r_render_seg_loop()
      if ((iand(ds%silhouette, SIL_TOP) /= 0 .or. maskedtexture) .and. ds%sprtopclip == NOCLIP) then
        do i = start, rw_stopx - 1
          openings(lastopening + i - start) = ceilingclip(i)
        end do
        ds%sprtopclip = lastopening - start
        lastopening = lastopening + rw_stopx - start
      end if
      if ((iand(ds%silhouette, SIL_BOTTOM) /= 0 .or. maskedtexture) .and. ds%sprbottomclip == NOCLIP) then
        do i = start, rw_stopx - 1
          openings(lastopening + i - start) = floorclip(i)
        end do
        ds%sprbottomclip = lastopening - start
        lastopening = lastopening + rw_stopx - start
      end if
      if (maskedtexture .and. iand(ds%silhouette, SIL_TOP) == 0) then
        ds%silhouette = ior(ds%silhouette, SIL_TOP)
        ds%tsilheight = MININT
      end if
      if (maskedtexture .and. iand(ds%silhouette, SIL_BOTTOM) == 0) then
        ds%silhouette = ior(ds%silhouette, SIL_BOTTOM)
        ds%bsilheight = MAXINT
      end if
    end associate
    ds_p = ds_p + 1
  end subroutine

  subroutine r_render_seg_loop()
    integer :: yl, yh, top, bottom, mid, index, angle
    integer(int32) :: texturecolumn
    texturecolumn = 0
    do while (rw_x < rw_stopx)
      yl = shifta(topfrac + 4095, 12)
      if (yl < ceilingclip(rw_x) + 1) yl = ceilingclip(rw_x) + 1
      if (markceiling .and. ceilingplane >= 0) then
        top = ceilingclip(rw_x) + 1
        bottom = yl - 1
        if (bottom >= floorclip(rw_x)) bottom = floorclip(rw_x) - 1
        if (top <= bottom) then
          visplanes(ceilingplane)%top(rw_x) = iand(top, 255)
          visplanes(ceilingplane)%bottom(rw_x) = iand(bottom, 255)
        end if
      end if
      yh = shifta(bottomfrac, 12)
      if (yh >= floorclip(rw_x)) yh = floorclip(rw_x) - 1
      if (markfloor .and. floorplane >= 0) then
        top = yh + 1
        bottom = floorclip(rw_x) - 1
        if (top <= ceilingclip(rw_x)) top = ceilingclip(rw_x) + 1
        if (top <= bottom) then
          visplanes(floorplane)%top(rw_x) = iand(top, 255)
          visplanes(floorplane)%bottom(rw_x) = iand(bottom, 255)
        end if
      end if
      if (segtextured) then
        angle = fineidx(rw_centerangle + xtoviewangle(rw_x))
        texturecolumn = rw_offset - fmul(finetangent_ext(angle), rw_distance)
        texturecolumn = shifta(texturecolumn, 16)
        index = int(shifta(u32(rw_scale), 12))
        if (index >= 48) index = 47
        if (fixedcolormap >= 0) then
          dc_colormap = fixedcolormap
        else
          dc_colormap = scalelight(walllights, index)
        end if
        dc_x = rw_x
        if (rw_scale == 0) then
          dc_iscale = -1
        else
          dc_iscale = int(iand(4294967295_int64 / u32(rw_scale), 4294967295_int64) - &
            merge(4294967296_int64, 0_int64, 4294967295_int64 / u32(rw_scale) >= 2147483648_int64), int32)
        end if
      end if
      if (midtexture /= 0) then
        dc_yl = yl; dc_yh = yh
        dc_texturemid = rw_midtexturemid
        if (dc_yl <= dc_yh) then
          call fetch_column(midtexture, texturecolumn)
          call draw_column()
        end if
        ceilingclip(rw_x) = vheight
        floorclip(rw_x) = -1
      else
        if (toptexture /= 0) then
          mid = shifta(pixhigh, 12)
          pixhigh = pixhigh + pixhighstep
          if (mid >= floorclip(rw_x)) mid = floorclip(rw_x) - 1
          if (mid >= yl) then
            dc_yl = yl; dc_yh = mid
            dc_texturemid = rw_toptexturemid
            call fetch_column(toptexture, texturecolumn)
            call draw_column()
            ceilingclip(rw_x) = s16w(mid)
          else
            ceilingclip(rw_x) = s16w(yl - 1)
          end if
        else if (markceiling) then
          ceilingclip(rw_x) = s16w(yl - 1)
        end if
        if (bottomtexture /= 0) then
          mid = shifta(pixlow + 4095, 12)
          pixlow = pixlow + pixlowstep
          if (mid <= ceilingclip(rw_x)) mid = ceilingclip(rw_x) + 1
          if (mid <= yh) then
            dc_yl = mid; dc_yh = yh
            dc_texturemid = rw_bottomtexturemid
            call fetch_column(bottomtexture, texturecolumn)
            call draw_column()
            floorclip(rw_x) = s16w(mid)
          else
            floorclip(rw_x) = s16w(yh + 1)
          end if
        else if (markfloor) then
          floorclip(rw_x) = s16w(yh + 1)
        end if
        if (maskedtexture) openings(maskedtexturecol + rw_x) = s16w(texturecolumn)
      end if
      rw_scale = rw_scale + rw_scalestep
      topfrac = topfrac + topstep
      bottomfrac = bottomfrac + bottomstep
      rw_x = rw_x + 1
    end do
  end subroutine

  ! tangent table read past its end goes on into the sine table (chapter 02)
  integer(int32) function finetangent_ext(i)
    integer, intent(in) :: i
    finetangent_ext = finetangent(i)
  end function

  ! ---------------------------------------------------------------- sprites (section 8)
  subroutine r_add_sprites(sec)
    integer, intent(in) :: sec
    integer :: t, lightnum
    if (sec_rvalid(sec) == rvalidcount) return
    sec_rvalid(sec) = rvalidcount
    lightnum = shifta(sectors(sec)%lightlevel, 4) + extralight
    if (lightnum < 0) lightnum = 0
    if (lightnum >= 16) lightnum = 15
    spritelights = lightnum
    t = sectors(sec)%thinglist
    do while (t /= 0)
      call r_project_sprite(t)
      t = mo(t)%snext
    end do
  end subroutine

  subroutine r_project_sprite(t)
    integer, intent(in) :: t
    integer(int32) :: tr_x2, tr_y2, gxt, gyt, tz, tx, xscale, iscale, ang
    integer :: x1, x2, lump, rot, frame, sprite, index
    logical :: flip
    tr_x2 = mo(t)%x - viewx
    tr_y2 = mo(t)%y - viewy
    gxt = fmul(tr_x2, viewcos)
    gyt = -fmul(tr_y2, viewsin)
    tz = gxt - gyt
    if (tz < 4 * FRACUNIT) return
    xscale = fdiv(projection, tz)
    gxt = -fmul(tr_x2, viewsin)
    gyt = fmul(tr_y2, viewcos)
    tx = -(gyt + gxt)
    if (iabs32(tx) > shiftl(tz, 2)) return
    sprite = mo(t)%sprite
    frame = iand(mo(t)%frame, 32767)
    if (sprite < 0 .or. sprite >= NUMSPRITES) call fatal('R_ProjectSprite: invalid sprite number ' // itoa(sprite))
    if (frame >= spr_numframes(sprite)) call fatal('R_ProjectSprite: invalid sprite frame ' // itoa(sprite) // ' : ' &
      // itoa(frame))
    if (spr_rotate(frame, sprite)) then
      ang = r_point_to_angle(mo(t)%x, mo(t)%y)
      rot = int(shifta(u32(ang - mo(t)%angle + int(z'90000000', int32)), 29))
      lump = spr_lump(rot, frame, sprite)
      flip = spr_flip(rot, frame, sprite)
    else
      lump = spr_lump(0, frame, sprite)
      flip = spr_flip(0, frame, sprite)
    end if
    tx = tx - shiftl(pic_left(lump), 16)
    x1 = shifta(centerxfrac + fmul(tx, xscale), 16)
    if (x1 > viewwidth) return
    tx = tx + shiftl(pic_width(lump), 16)
    x2 = shifta(centerxfrac + fmul(tx, xscale), 16) - 1
    if (x2 < 0) return
    if (nvissprites == MAXVISSPRITES) return
    associate (vis => vissprites(nvissprites))
      nvissprites = nvissprites + 1
      vis%mobjflags = mo(t)%flags
      vis%scale = shiftl(xscale, detailshift)
      vis%gx = mo(t)%x
      vis%gy = mo(t)%y
      vis%gz = mo(t)%z
      vis%gzt = mo(t)%z + shiftl(pic_top(lump), 16)
      vis%texturemid = vis%gzt - viewz
      vis%x1 = max(x1, 0)
      vis%x2 = min(x2, viewwidth - 1)
      iscale = fdiv(FRACUNIT, xscale)
      if (flip) then
        vis%startfrac = shiftl(pic_width(lump), 16) - 1
        vis%xiscale = -iscale
      else
        vis%startfrac = 0
        vis%xiscale = iscale
      end if
      if (vis%x1 > x1) vis%startfrac = vis%startfrac + vis%xiscale * (vis%x1 - x1)
      vis%patch = lump
      if (iand(mo(t)%flags, MF_SHADOWED) /= 0) then
        vis%colormap = -1
      else if (fixedcolormap >= 0) then
        vis%colormap = fixedcolormap
      else if (iand(mo(t)%frame, 32768) /= 0) then
        vis%colormap = 0
      else
        index = int(shifta(u32(xscale), 12 - detailshift))
        if (index >= 48) index = 47
        vis%colormap = scalelight(spritelights, index)
      end if
    end associate
  end subroutine

  ! clip value of the current masked column
  integer function clip_floor(x)
    integer, intent(in) :: x
    if (mclip_local) then
      clip_floor = clipbot(x)
    else
      clip_floor = openings(mfloorclip + x)
    end if
  end function

  integer function clip_ceiling(x)
    integer, intent(in) :: x
    if (mclip_local) then
      clip_ceiling = cliptop(x)
    else
      clip_ceiling = openings(mceilingclip + x)
    end if
  end function

  ! draw the posts of a column. src: kind 0 = picture lump (lump, ofs at the post), kind 1 = composite of texture t
  subroutine r_draw_masked_column(lump, t, ofs0, colored)
    integer, intent(in) :: lump, t, ofs0
    logical, intent(in) :: colored
    integer(int32) :: basetexturemid, topscreen, bottomscreen, frac
    integer :: ofs, topdelta, length, y, dest, idx, b, guard, srclen
    basetexturemid = dc_texturemid
    ofs = ofs0
    if (lump >= 0) then
      srclen = size(lcache(lump)%d)
    else
      if (.not. tex_comp_done(t)) call gen_composite(t)
      srclen = tex_compsize(t)
      if (ofs < 0) return
    end if
    guard = 0
    do
      if (ofs >= srclen) exit
      topdelta = rbyte(ofs)
      if (topdelta == 255) exit
      length = rbyte(ofs + 1)
      topscreen = sprtopscreen + spryscale * topdelta
      bottomscreen = topscreen + spryscale * length
      dc_yl = shifta(topscreen + FRACUNIT - 1, 16)
      dc_yh = shifta(bottomscreen - 1, 16)
      if (dc_yh >= clip_floor(dc_x)) dc_yh = clip_floor(dc_x) - 1
      if (dc_yl <= clip_ceiling(dc_x)) dc_yl = clip_ceiling(dc_x) + 1
      if (dc_yl <= dc_yh) then
        dc_texturemid = basetexturemid - shiftl(topdelta, 16)
        if (dc_colormap < 0) then
          call draw_fuzz_column()
        else
          if (dc_x < 0 .or. dc_x >= SCREENWIDTH .or. dc_yl < 0 .or. dc_yh >= SCREENHEIGHT) &
            call fatal('R_DrawColumn: ' // itoa(dc_yl) // ' to ' // itoa(dc_yh) // ' at ' // itoa(dc_x))
          frac = dc_texturemid + (dc_yl - centery) * dc_iscale
          do y = dc_yl, dc_yh
            if (colored) then
              idx = shifta(frac, 16)
              b = translation(rbyte(ofs + 3 + idx), dc_translation)
            else
              idx = iand(shifta(frac, 16), 127)
              b = rbyte(ofs + 3 + idx)
            end if
            dest = (viewwindowy + y) * SCREENWIDTH + viewwindowx + shiftl(dc_x, detailshift)
            screen(dest) = colormaps(dc_colormap + b)
            if (detailshift == 1) screen(dest + 1) = screen(dest)
            frac = frac + dc_iscale
          end do
        end if
      end if
      ofs = ofs + length + 4
      guard = guard + 1
      if (guard > 1000) exit
    end do
    dc_texturemid = basetexturemid
  contains
    integer function rbyte(o)
      integer, intent(in) :: o
      if (lump >= 0) then
        rbyte = lbyte(lump, o)
      else
        if (o < 0 .or. o > ubound(tex_comp(t)%d, 1)) then
          rbyte = 0
        else
          rbyte = iand(int(tex_comp(t)%d(o)), 255)
        end if
      end if
    end function
  end subroutine

  subroutine draw_fuzz_column()
    integer :: yl, yh, y, dest, sx
    yl = dc_yl; yh = dc_yh
    if (yl == 0) yl = 1
    if (yh == vheight - 1) yh = vheight - 2
    if (yh < yl) return
    if (dc_x < 0 .or. dc_x >= SCREENWIDTH .or. yl < 0 .or. yh >= SCREENHEIGHT) call fatal('R_DrawFuzzColumn: bad column')
    do y = yl, yh
      sx = viewwindowx + shiftl(dc_x, detailshift)
      dest = (viewwindowy + y) * SCREENWIDTH + sx
      screen(dest) = colormaps(6 * 256 + iand(int(screen(dest + FUZZ(fuzzpos) * SCREENWIDTH)), 255))
      if (detailshift == 1) screen(dest + 1) = colormaps(6 * 256 + &
        iand(int(screen(dest + 1 + FUZZ(fuzzpos) * SCREENWIDTH)), 255))
      fuzzpos = fuzzpos + 1
      if (fuzzpos == 50) fuzzpos = 0
    end do
  end subroutine

  subroutine r_draw_vis_sprite(vi)
    integer, intent(in) :: vi
    integer(int32) :: frac
    integer :: texturecolumn, lump, ofs
    logical :: colored
    associate (vis => vissprites(vi))
      lump = vis%patch
      call cache_lump(lump)
      dc_colormap = vis%colormap
      colored = .false.
      if (dc_colormap >= 0 .and. iand(vis%mobjflags, int(z'0C000000')) /= 0) then
        colored = .true.
        dc_translation = shifta(iand(vis%mobjflags, int(z'0C000000')), 26) - 1
      end if
      dc_iscale = shifta(iabs32(vis%xiscale), detailshift)
      dc_texturemid = vis%texturemid
      frac = vis%startfrac
      spryscale = vis%scale
      sprtopscreen = centeryfrac - fmul(dc_texturemid, spryscale)
      do dc_x = vis%x1, vis%x2
        texturecolumn = shifta(frac, 16)
        if (texturecolumn < 0 .or. texturecolumn >= pic_width(lump)) call fatal('R_DrawSpriteRange: bad texturecolumn')
        ofs = llong(lump, 8 + 4 * texturecolumn)
        call r_draw_masked_column(lump, 0, ofs, colored)
        frac = frac + vis%xiscale
      end do
    end associate
  end subroutine

  subroutine r_render_masked_seg_range(di, x1, x2)
    integer, intent(in) :: di, x1, x2
    integer :: sg, fs, bs, texnum, lightnum, index, lump, ofs, x, col
    integer(int32) :: scalestep
    associate (ds => drawsegs(di))
      sg = ds%curline
      fs = segs(sg)%frontsector
      bs = segs(sg)%backsector
      texnum = texturetranslation(sides(segs(sg)%sidedef)%midtexture)
      lightnum = shifta(sectors(fs)%lightlevel, 4) + extralight
      if (vertexes(segs(sg)%v1)%y == vertexes(segs(sg)%v2)%y) then
        lightnum = lightnum - 1
      else if (vertexes(segs(sg)%v1)%x == vertexes(segs(sg)%v2)%x) then
        lightnum = lightnum + 1
      end if
      if (lightnum < 0) lightnum = 0
      if (lightnum >= 16) lightnum = 15
      scalestep = ds%scalestep
      spryscale = ds%scale1 + (x1 - ds%x1) * scalestep
      mclip_local = .false.
      mfloorclip = ds%sprbottomclip
      mceilingclip = ds%sprtopclip
      if (iand(lines(segs(sg)%linedef)%flags, 16) /= 0) then
        dc_texturemid = max(sectors(fs)%floorheight, sectors(bs)%floorheight)
        dc_texturemid = dc_texturemid + shiftl(texheight(texnum), 16) - viewz
      else
        dc_texturemid = min(sectors(fs)%ceilingheight, sectors(bs)%ceilingheight)
        dc_texturemid = dc_texturemid - viewz
      end if
      dc_texturemid = dc_texturemid + sides(segs(sg)%sidedef)%rowoffset
      if (fixedcolormap >= 0) dc_colormap = fixedcolormap
      do x = x1, x2
        dc_x = x
        col = openings(ds%maskedtexturecol + x)
        if (col /= 32767) then
          if (fixedcolormap < 0) then
            index = int(shifta(u32(spryscale), 12))
            if (index >= 48) index = 47
            dc_colormap = scalelight(lightnum, index)
          end if
          sprtopscreen = centeryfrac - fmul(dc_texturemid, spryscale)
          if (spryscale == 0) then
            dc_iscale = -1
          else
            dc_iscale = int(iand(4294967295_int64 / u32(spryscale), 4294967295_int64) - &
              merge(4294967296_int64, 0_int64, 4294967295_int64 / u32(spryscale) >= 2147483648_int64), int32)
          end if
          call get_column(texnum, col, lump, ofs)
          if (lump > 0) then
            call r_draw_masked_column(lump, texnum, ofs - 3, .false.)
          else
            call r_draw_masked_column(-1, texnum, ofs - 3, .false.)
          end if
          openings(ds%maskedtexturecol + x) = 32767
        end if
        spryscale = spryscale + scalestep
      end do
    end associate
  end subroutine

  logical function point_on_seg_side(x, y, sg)
    integer(int32), intent(in) :: x, y
    integer, intent(in) :: sg
    integer(int32) :: lx, ly, ldx, ldy, dx, dy, left, right
    lx = vertexes(segs(sg)%v1)%x
    ly = vertexes(segs(sg)%v1)%y
    ldx = vertexes(segs(sg)%v2)%x - lx
    ldy = vertexes(segs(sg)%v2)%y - ly
    if (ldx == 0) then
      if (x <= lx) then
        point_on_seg_side = ldy > 0
      else
        point_on_seg_side = ldy < 0
      end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then
        point_on_seg_side = ldx < 0
      else
        point_on_seg_side = ldx > 0
      end if
      return
    end if
    dx = x - lx
    dy = y - ly
    if (iand(ieor(ieor(ldy, ldx), ieor(dx, dy)), int(z'80000000', int32)) /= 0) then
      point_on_seg_side = iand(ieor(ldy, dx), int(z'80000000', int32)) /= 0
      return
    end if
    left = fmul(shifta(ldy, 16), dx)
    right = fmul(dy, shifta(ldx, 16))
    point_on_seg_side = .not. (right < left)
  end function

  subroutine r_draw_sprite(vi)
    integer, intent(in) :: vi
    integer :: x, di, r1, r2, silhouette
    integer(int32) :: lowscale, scale
    associate (spr => vissprites(vi))
      do x = spr%x1, spr%x2
        clipbot(x) = -2
        cliptop(x) = -2
      end do
      do di = ds_p - 1, 0, -1
        associate (ds => drawsegs(di))
          if (ds%x1 > spr%x2 .or. ds%x2 < spr%x1 .or. (ds%silhouette == 0 .and. ds%maskedtexturecol == NOCLIP)) cycle
          r1 = max(ds%x1, spr%x1)
          r2 = min(ds%x2, spr%x2)
          if (ds%scale1 > ds%scale2) then
            lowscale = ds%scale2; scale = ds%scale1
          else
            lowscale = ds%scale1; scale = ds%scale2
          end if
          if (scale < spr%scale .or. (lowscale < spr%scale .and. .not. point_on_seg_side(spr%gx, spr%gy, ds%curline))) then
            if (ds%maskedtexturecol /= NOCLIP) call r_render_masked_seg_range(di, r1, r2)
            cycle
          end if
          silhouette = ds%silhouette
          if (spr%gz >= ds%bsilheight) silhouette = iand(silhouette, not(SIL_BOTTOM))
          if (spr%gzt <= ds%tsilheight) silhouette = iand(silhouette, not(SIL_TOP))
          if (silhouette == 1) then
            do x = r1, r2
              if (clipbot(x) == -2) clipbot(x) = openings(ds%sprbottomclip + x)
            end do
          else if (silhouette == 2) then
            do x = r1, r2
              if (cliptop(x) == -2) cliptop(x) = openings(ds%sprtopclip + x)
            end do
          else if (silhouette == 3) then
            do x = r1, r2
              if (clipbot(x) == -2) clipbot(x) = openings(ds%sprbottomclip + x)
              if (cliptop(x) == -2) cliptop(x) = openings(ds%sprtopclip + x)
            end do
          end if
        end associate
      end do
      do x = spr%x1, spr%x2
        if (clipbot(x) == -2) clipbot(x) = vheight
        if (cliptop(x) == -2) cliptop(x) = -1
      end do
    end associate
    mclip_local = .true.
    call r_draw_vis_sprite(vi)
  end subroutine

  subroutine r_draw_masked()
    integer :: order(0:MAXVISSPRITES-1), i, j, best, n
    integer(int32) :: bestscale
    logical :: used(0:MAXVISSPRITES-1)
    n = nvissprites
    used = .false.
    do i = 0, n - 1
      bestscale = MAXINT
      best = -1
      do j = 0, n - 1
        if (used(j)) cycle
        if (vissprites(j)%scale < bestscale .or. best == -1) then
          if (best == -1 .or. vissprites(j)%scale < bestscale) then
            bestscale = vissprites(j)%scale
            best = j
          end if
        end if
      end do
      used(best) = .true.
      order(i) = best
    end do
    do i = 0, n - 1
      call r_draw_sprite(order(i))
    end do
    do i = ds_p - 1, 0, -1
      if (drawsegs(i)%maskedtexturecol /= NOCLIP) call r_render_masked_seg_range(i, drawsegs(i)%x1, drawsegs(i)%x2)
    end do
    if (viewangleoffset == 0) call r_draw_player_sprites()
  end subroutine

  subroutine r_draw_player_sprites()
    integer :: lightnum, i, m, sec
    m = players(viewplayer)%mo
    sec = subsectors(mo(m)%subsector)%sector
    lightnum = shifta(sectors(sec)%lightlevel, 4) + extralight
    if (lightnum < 0) lightnum = 0
    if (lightnum >= 16) lightnum = 15
    spritelights = lightnum
    mclip_local = .true.
    do i = 0, viewwidth - 1
      clipbot(i) = vheight
      cliptop(i) = -1
    end do
    do i = 1, 2
      if (players(viewplayer)%psprites(i)%state /= 0) call r_draw_psprite(i)
    end do
  end subroutine

  subroutine r_draw_psprite(i)
    integer, intent(in) :: i
    integer :: st, sprite, frame, lump, x1, x2
    integer(int32) :: tx
    logical :: flip
    st = players(viewplayer)%psprites(i)%state
    sprite = st_sprite(st)
    frame = iand(st_frame(st), 32767)
    if (sprite < 0 .or. sprite >= NUMSPRITES) call fatal('R_ProjectSprite: invalid sprite number ' // itoa(sprite))
    if (frame >= spr_numframes(sprite)) call fatal('R_ProjectSprite: invalid sprite frame ' // itoa(sprite) // ' : ' &
      // itoa(frame))
    lump = spr_lump(0, frame, sprite)
    flip = spr_flip(0, frame, sprite)
    tx = players(viewplayer)%psprites(i)%sx - 160 * FRACUNIT
    tx = tx - shiftl(pic_left(lump), 16)
    x1 = shifta(centerxfrac + fmul(tx, pspritescale), 16)
    if (x1 > viewwidth) return
    tx = tx + shiftl(pic_width(lump), 16)
    x2 = shifta(centerxfrac + fmul(tx, pspritescale), 16) - 1
    if (x2 < 0) return
    associate (vis => vissprites(MAXVISSPRITES - 1))
      vis%mobjflags = 0
      vis%texturemid = shiftl(100, 16) + FRACUNIT / 2 - (players(viewplayer)%psprites(i)%sy - shiftl(pic_top(lump), 16))
      vis%x1 = max(x1, 0)
      vis%x2 = min(x2, viewwidth - 1)
      vis%scale = shiftl(pspritescale, detailshift)
      if (flip) then
        vis%xiscale = -pspriteiscale
        vis%startfrac = shiftl(pic_width(lump), 16) - 1
      else
        vis%xiscale = pspriteiscale
        vis%startfrac = 0
      end if
      if (vis%x1 > x1) vis%startfrac = vis%startfrac + vis%xiscale * (vis%x1 - x1)
      vis%patch = lump
      if (players(viewplayer)%powers(PW_INVIS) > 4 * 32 .or. iand(players(viewplayer)%powers(PW_INVIS), 8) /= 0) then
        vis%colormap = -1
      else if (fixedcolormap >= 0) then
        vis%colormap = fixedcolormap
      else if (iand(st_frame(st), 32768) /= 0) then
        vis%colormap = 0
      else
        vis%colormap = scalelight(spritelights, 47)
      end if
    end associate
    call r_draw_vis_sprite(MAXVISSPRITES - 1)
  end subroutine

  ! ---------------------------------------------------------------- the whole view (section 13)
  subroutine r_render_player_view(p)
    integer, intent(in) :: p
    if (setsizeneeded) call r_execute_set_view_size()
    call r_setup_frame(p)
    call r_clear_clip_segs()
    ds_p = 0
    call r_clear_planes()
    nvissprites = 0
    call r_render_bsp_node(numnodes - 1)
    call r_draw_planes()
    call r_draw_masked()
  end subroutine
end module r_render
