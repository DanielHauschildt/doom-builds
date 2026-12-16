! Software renderer (spec chapter 09)
module m_render
  use m_play
  implicit none
  private
  public :: R_InitRender, R_SetViewSize, R_ExecuteSetViewSize, R_RenderPlayerView, R_FillBackScreen, R_DrawViewBorder, R_SelfTest
  public :: R_PointToAngle, setsizeneeded, setblocks, setdetail

  integer, parameter :: MAXVISPLANES=128, PLANEPOOL=2048, MAXOPENINGS=320*64, MAXDRAWSEGS=256, MAXVISSPRITES=128
  integer, parameter :: MAXSHORT=32767, NOREF=-huge(0)
  integer, parameter :: NEGONE=4*MAXOPENINGS, SCRHEIGHT=NEGONE+320     ! constant clip arrays inside the openings pool
  integer, parameter :: SIL_BOTTOM=1, SIL_TOP=2
  integer, parameter :: HEIGHTUNIT=4096

  ! ---- view set-up ----
  logical, save :: setsizeneeded=.true.
  integer, save :: setblocks=9, setdetail=0, detailshift=0
  integer, save :: viewwidth=0, viewheight_=0, centerx=0, centery=0, centerxfrac=0, centeryfrac=0, projection=0
  integer, save :: pspritescale=0, pspriteiscale=0, clipangle=0
  integer, save :: viewangletox(0:4095)=0, xtoviewangle(0:320)=0, yslope(0:199)=0, distscale(0:319)=0
  integer, save :: scalelight(0:47,0:15)=0, zlight(0:127,0:15)=0
  integer, save :: ft(0:14335)=0                     ! finetangent followed by finesine, as laid out in the original
  integer, save :: colormaps(0:255,0:33)=0
  integer, save :: translation(0:255,0:2)=0
  ! ---- textures ----
  integer, allocatable, save :: coltab(:), collump(:), colofs(:)        ! per texture column; coltab = first column index
  integer, allocatable, save :: compsize(:), comppos(:)                 ! composite blocks (comppos -1 = not built)
  integer(int8), allocatable, save :: comp(:)
  integer, save :: compused=0
  ! ---- frame ----
  type(player_t), pointer, save :: viewplayer => null()
  integer, save :: viewx=0, viewy=0, viewz=0, viewangle=0, viewsin=0, viewcos=0, extralight=0, fixedcolormap=0
  integer, save :: ss_first(0:1023)=0, ss_last(0:1023)=0, newend=0
  type drawseg_t
    integer :: seg=0, x1=0, x2=0, scale1=0, scale2=0, scalestep=0, silhouette=0, bsilheight=0, tsilheight=0
    integer :: sprtopclip=NOREF, sprbottomclip=NOREF, maskedtexturecol=NOREF
  end type
  type(drawseg_t), target, save :: drawsegs(0:MAXDRAWSEGS-1)
  integer, save :: nds=0
  integer, save :: curline=0, frontsector=0, backsector=-1, rw_angle1=0
  integer, save :: rw_x=0, rw_stopx=0, rw_scale=0, rw_scalestep=0, rw_distance=0, rw_normalangle=0, rw_centerangle=0, rw_offset=0
  integer, save :: rw_midtexturemid=0, rw_toptexturemid=0, rw_bottomtexturemid=0
  integer, save :: worldtop=0, worldbottom=0, worldhigh=0, worldlow=0
  integer, save :: topfrac=0, topstep=0, bottomfrac=0, bottomstep=0, pixhigh=0, pixhighstep=0, pixlow=0, pixlowstep=0
  logical, save :: segtextured=.false., markfloor=.false., markceiling=.false., maskedtexture=.false.
  integer, save :: toptexture=0, bottomtexture=0, midtexture=0, maskedcol=NOREF
  integer, save :: walllights(0:47)=0, spritelights(0:47)=0
  integer, save :: ceilingclip(0:319)=0, floorclip(0:319)=0
  integer, save :: openings(0:NEGONE+639)=0, lastopening=0
  ! ---- planes ----
  type visplane_t
    integer :: height=0, picnum=0, lightlevel=0, minx=0, maxx=0
    integer :: top(-1:320)=0, bottom(-1:320)=0
  end type
  type(visplane_t), target, save :: planes(0:PLANEPOOL-1)
  integer, save :: nplanes=0, floorplane=-1, ceilingplane=-1
  integer, save :: basexscale=0, baseyscale=0, planeheight=0, planelight=0
  integer, save :: cachedheight(0:199)=0, cacheddistance(0:199)=0, cachedxstep(0:199)=0, cachedystep(0:199)=0, spanstart(0:255)=0
  ! ---- sprites ----
  type vissprite_t
    integer :: x1=0, x2=0, gx=0, gy=0, gz=0, gzt=0, startfrac=0, scale=0, xiscale=0, texturemid=0, patch=0, cmap=0, flags=0
  end type
  type(vissprite_t), target, save :: vissprites(0:MAXVISSPRITES)
  integer, save :: nvis=0
  integer, save :: clipbot(0:319)=0, cliptop(0:319)=0
  ! ---- drawers ----
  integer, parameter :: CF_BASE=0, CF_FUZZ=1, CF_TRANS=2
  integer, save :: colfunc=CF_BASE, dc_x=0, dc_yl=0, dc_yh=0, dc_iscale=0, dc_texturemid=0, dc_colormap=0, dc_buf=0, dc_pos=0, dc_trans=0
  integer, save :: spryscale=0, sprtopscreen=0, fuzzpos=0
  integer, save :: texel(0:127)=0, texel_buf=-1, texel_pos=0
  integer, save :: flat(0:4095)=0, flat_lump=-1
  integer, parameter :: fuzzsign(0:49) = [1,-1,1,-1,1,1,-1, 1,1,-1,1,1,1,-1, 1,1,1,-1,-1,-1,-1, &
    1,-1,-1,1,1,1,1,-1, 1,-1,1,1,-1,-1,1, 1,-1,-1,-1,-1,1,1, 1,1,-1,1,1,-1,1]
contains

  ! ======================================================================= tables
  subroutine R_InitRender()
    integer :: i, j, l, t, np, x, x1, x2, p, w, h, n, sc, nw, dpos
    integer, allocatable :: patchcount(:)
    ft(0:4095) = finetangent; ft(4096:14335) = finesine
    l = lumppos(W_GetNumForName('COLORMAP'))
    do i = 0, 33
      do j = 0, 255
        colormaps(j,i) = u8(l + 256*i + j)
      end do
    end do
    do i = 0, 255
      translation(i,:) = i
    end do
    do i = 0, 15
      translation(112+i,0) = 96 + i; translation(112+i,1) = 64 + i; translation(112+i,2) = 32 + i
      do j = 0, 127
        sc = shifta(FixedDiv(160*65536, shiftl(j+1, 20)), 12)
        zlight(j,i) = max(0, min(31, (15-i)*4 - sc/2))
      end do
    end do
    openings(NEGONE:NEGONE+319) = -1
    ! texture column lookup
    allocate(coltab(0:numtextures), compsize(0:numtextures), comppos(0:numtextures))
    coltab(0) = 0
    do t = 0, numtextures-1
      coltab(t+1) = coltab(t) + texwidth(t)
    end do
    allocate(collump(0:coltab(numtextures)), colofs(0:coltab(numtextures)))
    collump = 0; colofs = 0; compsize = 0; comppos = -1
    do t = 0, numtextures-1
      w = texwidth(t); h = texheight(t)
      allocate(patchcount(0:w))
      patchcount = 0
      do np = texfirst(t), texfirst(t)+texpatches(t)-1
        p = lumppos(tp_lump(np))
        x1 = tp_x(np); x2 = min(x1 + i16(p), w)
        do x = max(x1, 0), x2-1
          patchcount(x) = patchcount(x) + 1
          collump(coltab(t)+x) = tp_lump(np)
          colofs(coltab(t)+x) = i32(p + 8 + 4*(x - x1)) + 3
        end do
      end do
      n = 0
      do x = 0, w-1
        if (patchcount(x) == 0) then
          collump(coltab(t)+x:coltab(t)+w-1) = 0; colofs(coltab(t)+x:coltab(t)+w-1) = 0
          exit
        end if
        if (patchcount(x) > 1) then
          collump(coltab(t)+x) = -1; colofs(coltab(t)+x) = n
          if (n > 65536 - h) call I_Error('R_GenerateLookup: texture is >64k')
          n = n + h
        end if
      end do
      compsize(t) = n
      deallocate(patchcount)
    end do
    allocate(comp(0:1048575))
    nw = 0; dpos = 0
  end subroutine

  subroutine build_composite(t)
    integer, intent(in) :: t
    integer :: np, p, x, x1, x2, q, td, cnt, pos, k, o, h
    integer(int8), allocatable :: tmp(:)
    if (compused + compsize(t) > size(comp)) then
      allocate(tmp(0:2*size(comp)+compsize(t)))
      tmp(0:compused) = comp(0:compused)
      call move_alloc(tmp, comp)
    end if
    comppos(t) = compused
    compused = compused + compsize(t)
    comp(comppos(t):compused-1) = 0_int8
    h = texheight(t)
    do np = texfirst(t), texfirst(t)+texpatches(t)-1
      p = lumppos(tp_lump(np))
      x1 = tp_x(np); x2 = min(x1 + i16(p), texwidth(t))
      do x = max(x1, 0), x2-1
        if (collump(coltab(t)+x) >= 0) cycle
        o = comppos(t) + colofs(coltab(t)+x)
        q = p + i32(p + 8 + 4*(x - x1))
        do
          td = u8(q)
          if (td == 255) exit
          cnt = u8(q+1); pos = tp_y(np) + td
          if (pos < 0) then
            cnt = cnt + pos; pos = 0
          end if
          if (pos + cnt > h) cnt = h - pos
          do k = 0, cnt-1
            comp(o+pos+k) = wad(q+3+k)
          end do
          q = q + u8(q+1) + 4
        end do
      end do
    end do
  end subroutine

  ! a column is (buffer, position): buffer >= 0 is a lump, buffer < 0 the composite of texture -buffer-1
  subroutine R_GetColumn(tex, col, buf, pos)
    integer, intent(in) :: tex, col
    integer, intent(out) :: buf, pos
    integer :: c
    c = coltab(tex) + iand(col, texwidthmask(tex))
    pos = colofs(c)
    if (collump(c) > 0) then
      buf = collump(c)
    else
      if (comppos(tex) < 0) call build_composite(tex)
      buf = -tex - 1
    end if
  end subroutine

  integer function srcbyte(buf, pos) result(r)
    integer, intent(in) :: buf, pos
    integer :: t, o
    r = 0
    if (buf >= 0) then
      if (pos >= 0 .and. pos < lumpsize(buf)) r = u8(lumppos(buf) + pos)
      return
    end if
    t = -buf - 1
    if (pos < 0) then
      if (pos == -3) r = 255
    else if (pos < compsize(t)) then
      r = iand(int(comp(comppos(t) + pos)), 255)
    else
      ! model of the zone block header that follows the composite
      o = pos - iand(compsize(t) + 7, not(7))
      if (o >= 0 .and. o < 4) then
        r = ibits(iand(compsize(t) + 7, not(7)) + 40, 8*o, 8)
      else if (o == 16) then
        r = 1
      else if (o >= 20 .and. o < 24) then
        r = ibits(int(z'1D4A11'), 8*(o-20), 8)
      end if
    end if
  end function

  subroutine fetch_texels()
    integer :: k, o
    if (dc_buf == texel_buf .and. dc_pos == texel_pos) return
    texel_buf = dc_buf; texel_pos = dc_pos
    if (dc_buf >= 0 .and. dc_pos >= 0) then
      if (dc_pos + 127 < lumpsize(dc_buf)) then
        o = lumppos(dc_buf) + dc_pos
        texel = iand(int(wad(o:o+127)), 255)
        return
      end if
    else if (dc_buf < 0 .and. dc_pos >= 0) then
      if (dc_pos + 127 < compsize(-dc_buf-1)) then
        o = comppos(-dc_buf-1) + dc_pos
        texel = iand(int(comp(o:o+127)), 255)
        return
      end if
    end if
    do k = 0, 127
      texel(k) = srcbyte(dc_buf, dc_pos + k)
    end do
  end subroutine

  ! ======================================================================= view size
  subroutine R_SetViewSize(blocks, detail)
    integer, intent(in) :: blocks, detail
    setsizeneeded = .true.; setblocks = blocks; setdetail = detail
  end subroutine

  subroutine R_ExecuteSetViewSize()
    integer :: i, j, t, focal, x, lev
    setsizeneeded = .false.
    if (setblocks == 11) then
      scaledviewwidth = 320; viewheight_ = 200
    else
      scaledviewwidth = setblocks*32; viewheight_ = iand(setblocks*168/10, not(7))
    end if
    detailshift = setdetail
    viewwidth = shifta(scaledviewwidth, detailshift)
    centery = viewheight_/2; centerx = viewwidth/2
    centerxfrac = centerx*65536; centeryfrac = centery*65536
    projection = centerxfrac
    viewhgt = viewheight_
    viewwindowx = shifta(320 - scaledviewwidth, 1)
    viewwindowy = 0
    if (scaledviewwidth /= 320) viewwindowy = shifta(168 - viewheight_, 1)
    ! R_InitTextureMapping
    focal = FixedDiv(centerxfrac, finetangent(3072))
    do i = 0, 4095
      if (finetangent(i) > 2*FRACUNIT) then
        t = -1
      else if (finetangent(i) < -2*FRACUNIT) then
        t = viewwidth + 1
      else
        t = shifta(centerxfrac - FixedMul(finetangent(i), focal) + 65535, 16)
        t = max(-1, min(viewwidth+1, t))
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
      else if (viewangletox(i) == viewwidth+1) then
        viewangletox(i) = viewwidth
      end if
    end do
    clipangle = xtoviewangle(0)
    pspritescale = 65536*viewwidth/320
    pspriteiscale = 65536*320/viewwidth
    openings(SCRHEIGHT:SCRHEIGHT+319) = viewheight_
    do i = 0, viewheight_-1
      yslope(i) = FixedDiv(shiftl(viewwidth, detailshift)/2*65536, abs((i - viewheight_/2)*65536 + 32768))
    end do
    do i = 0, viewwidth-1
      distscale(i) = FixedDiv(65536, abs(finecos(shiftr(xtoviewangle(i), 19))))
    end do
    do i = 0, 15
      do j = 0, 47
        lev = (15-i)*4 - j*320/shiftl(viewwidth, detailshift)/2
        scalelight(j,i) = max(0, min(31, lev))
      end do
    end do
  end subroutine

  ! reference values of spec chapter 09 §4.2 and §17
  subroutine R_SelfTest()
    integer :: k
    integer :: foc_dummy
    integer, parameter :: rnd5(5) = [8, 109, 220, 222, 241]
    integer, parameter :: blk(3) = [10, 9, 10], det(3) = [0, 0, 1], foc(3) = [10477766, 9429989, 5238883]
    call check('finetangent(3072)', finetangent(3072), 65586)
    do k = 1, 3
      call R_SetViewSize(blk(k), det(k)); call R_ExecuteSetViewSize()
      call check('focallength', FixedDiv(centerxfrac, finetangent(3072)), foc(k))
      call check('clipangle', clipangle, int(z'20080000'))
      call check('xtoviewangle(viewwidth)', xtoviewangle(viewwidth), int(z'DFF80000'))
      call check('xtoviewangle(centerx)', xtoviewangle(centerx), 0)
    end do
    call check('pspriteiscale 9', 65536*320/288, 72817)
    call R_SetViewSize(10, 0); call R_ExecuteSetViewSize()
    call check('zlight(15,0)', zlight(0,15), 0); call check('zlight(0,127)', zlight(127,0), 31)
    call check('zlight(8,9)', zlight(9,8), 20)
    call check('zlight(10,0)', zlight(0,10), 0); call check('zlight(10,4)', zlight(4,10), 4)
    call check('zlight(10,9)', zlight(9,10), 12); call check('zlight(10,19)', zlight(19,10), 16)
    call check('zlight(10,39)', zlight(39,10), 18); call check('zlight(10,127)', zlight(127,10), 20)
    call check('scalelight(10,0)', scalelight(0,10), 20); call check('scalelight(10,47)', scalelight(47,10), 0)
    call check('finecosine(0)', finecos(0), finesine(2048)); call check('rndtable(3)', rndtable(3), 220)
    call check('FixedMul a', FixedMul(3*65536, 5*65536), 15*65536); call check('FixedMul b', FixedMul(-1, 1), -1)
    call check('FixedMul c', FixedMul(MAXINT, MAXINT), -65536)
    call check('FixedDiv a', FixedDiv(65536, 0), MAXINT); call check('FixedDiv b', FixedDiv(-1, 0), MININT)
    call check('FixedDiv c', FixedDiv(0, 0), MAXINT); call check('FixedDiv d', FixedDiv(65536, 3*65536), 21845)
    call check('FixedDiv e', FixedDiv(-65536, 3*65536), -21845)
    call check('FixedDiv f', FixedDiv(MAXINT, int(z'20000')), 1073741823)
    call check('FixedDiv g', FixedDiv(MAXINT, int(z'1FFFF')), MAXINT)
    call check('SlopeDiv a', SlopeDiv(0, 100), 2048)
    call check('SlopeDiv b', SlopeDiv(int(z'20000000'), int(z'40000000')), 0)
    call check('PointToAngle a', PointToAngle2(0, 0, 65536, 0), 0)
    call check('PointToAngle b', PointToAngle2(0, 0, 0, 65536), int(z'3FFFFFFF'))
    call check('PointToAngle c', PointToAngle2(0, 0, -65536, 0), int(z'7FFFFFFF'))
    call check('PointToAngle d', PointToAngle2(0, 0, 0, -65536), int(z'C0000000'))
    call check('PointToAngle e', PointToAngle2(0, 0, 100, 0), int(z'20000000'))
    call check('AproxDistance', AproxDistance(3*65536, 4*65536), 360448)
    call check('translation 0', translation(112,0), 96); call check('translation 2', translation(127,2), 47)
    call check('translation 1', translation(111,1), 111)
    call M_ClearRandom()
    do k = 1, 5
      call check('P_Random', P_Random(), rnd5(k))
    end do
    do k = 6, 255
      foc_dummy = P_Random()
    end do
    call check('P_Random 256', P_Random(), 0); call check('P_Random 257', P_Random(), 8)
    call M_ClearRandom()
    if (gamemode == commercial .and. W_CheckNumForName('DEHACKED') >= 0) then
      call check('DEHACKED state 47', st_tics(47), 4); call check('DEHACKED state 48', st_tics(48), 3)
      call check('DEHACKED state 185', st_frame(185), 32773)
    end if
    write(*, '(a)') 'self test passed'
  contains
    subroutine check(name, got, want)
      character(len=*), intent(in) :: name
      integer, intent(in) :: got, want
      if (got /= want) call I_Error('self test: '//name//' = '//itoa(got)//', expected '//itoa(want))
    end subroutine
  end subroutine

  ! ======================================================================= geometry
  pure integer function R_PointToAngle(x, y)
    integer, intent(in) :: x, y
    R_PointToAngle = PointToAngle2(viewx, viewy, x, y)
  end function

  integer function R_PointToDist(x, y) result(r)
    integer, intent(in) :: x, y
    integer :: dx, dy, t, a
    dx = abs(x - viewx); dy = abs(y - viewy)
    if (dy > dx) then
      t = dx; dx = dy; dy = t
    end if
    r = 0
    if (dx == 0) return
    a = shiftr(tantoangle(shifta(FixedDiv(dy, dx), 5)) + ANG90, 19)
    r = FixedDiv(dx, finesine(a))
  end function

  integer function ScaleFromGlobalAngle(visangle) result(scale)
    integer, intent(in) :: visangle
    integer :: num, den
    num = shiftl(FixedMul(projection, finesine(shiftr(ANG90 + (visangle - rw_normalangle), 19))), detailshift)
    den = FixedMul(rw_distance, finesine(shiftr(ANG90 + (visangle - viewangle), 19)))
    scale = 64*FRACUNIT
    if (den > shifta(num, 16)) scale = max(256, min(64*FRACUNIT, FixedDiv(num, den)))
  end function

  integer function PointOnSegSide(x, y, sg) result(r)
    integer, intent(in) :: x, y, sg
    integer :: lx, ly, ldx, ldy, dx, dy
    lx = segs(sg)%x1; ly = segs(sg)%y1
    ldx = segs(sg)%x2 - lx; ldy = segs(sg)%y2 - ly
    if (ldx == 0) then
      if (x <= lx) then
        r = merge(1, 0, ldy > 0)
      else
        r = merge(1, 0, ldy < 0)
      end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then
        r = merge(1, 0, ldx < 0)
      else
        r = merge(1, 0, ldx > 0)
      end if
      return
    end if
    dx = x - lx; dy = y - ly
    if (ieor(ieor(ldy, ldx), ieor(dx, dy)) < 0) then
      r = merge(1, 0, ieor(ldy, dx) < 0)
      return
    end if
    r = merge(0, 1, FixedMul(dy, shifta(ldx, 16)) < FixedMul(shifta(ldy, 16), dx))
  end function

  ! ======================================================================= frame
  subroutine R_RenderPlayerView(pl)
    integer, intent(in) :: pl
    integer :: a
    viewplayer => players(pl)
    viewx = viewplayer%mo%x; viewy = viewplayer%mo%y
    viewangle = viewplayer%mo%angle
    extralight = viewplayer%extralight
    viewz = viewplayer%viewz
    viewsin = finesine(shiftr(viewangle, 19)); viewcos = finecos(shiftr(viewangle, 19))
    fixedcolormap = viewplayer%fixedcolormap
    if (fixedcolormap /= 0) walllights = fixedcolormap
    validcount = validcount + 1
    ss_first(0) = -MAXINT; ss_last(0) = -1
    ss_first(1) = viewwidth; ss_last(1) = MAXINT
    newend = 2
    nds = 0
    floorclip(0:viewwidth-1) = viewheight_; ceilingclip(0:viewwidth-1) = -1
    nplanes = 0; lastopening = 0; cachedheight = 0
    a = shiftr(viewangle - ANG90, 19)
    basexscale = FixedDiv(finecos(a), centerxfrac)
    baseyscale = -FixedDiv(finesine(a), centerxfrac)
    nvis = 0
    texel_buf = -huge(0)
    call RenderBSPNode(numnodes - 1)
    call DrawPlanes()
    call DrawMasked()
    nullify(viewplayer)
  end subroutine

  ! ======================================================================= bsp
  recursive subroutine RenderBSPNode(num)
    integer, intent(in) :: num
    integer :: side
    if (num == -1) then
      call DoSubsector(0)
    else if (iand(num, NF_SUBSECTOR) /= 0) then
      call DoSubsector(iand(num, not(NF_SUBSECTOR)))
    else
      side = R_PointOnSide(viewx, viewy, num)
      call RenderBSPNode(nodes(num)%children(side))
      if (CheckBBox(nodes(num)%bbox(:, 1-side))) call RenderBSPNode(nodes(num)%children(1-side))
    end if
  end subroutine

  ! shared left/right edge clipping; returns false when the range is completely outside of the view
  logical function clip_angles(angle1, angle2, span, x1, x2) result(ok)
    integer, intent(in) :: span
    integer, intent(inout) :: angle1, angle2
    integer, intent(out) :: x1, x2
    integer :: tspan
    ok = .false.
    x1 = 0; x2 = 0
    tspan = angle1 + clipangle
    if (bgt(tspan, 2*clipangle)) then
      tspan = tspan - 2*clipangle
      if (bge(tspan, span)) return
      angle1 = clipangle
    end if
    tspan = clipangle - angle2
    if (bgt(tspan, 2*clipangle)) then
      tspan = tspan - 2*clipangle
      if (bge(tspan, span)) return
      angle2 = -clipangle
    end if
    x1 = viewangletox(shiftr(angle1 + ANG90, 19))
    x2 = viewangletox(shiftr(angle2 + ANG90, 19))
    ok = x1 /= x2
  end function

  logical function CheckBBox(box) result(vis)
    integer, intent(in) :: box(0:3)
    integer :: bx, by, pos, a1, a2, span, x1, x2, i
    integer, parameter :: cc(0:3,0:11) = reshape([3,0,2,1, 3,0,2,0, 3,1,2,0, 0,0,0,0, 2,0,2,1, 0,0,0,0, 3,1,3,0, 0,0,0,0, &
      2,0,3,1, 2,1,3,1, 2,1,3,0, 0,0,0,0], [4,12])
    if (viewx <= box(BOXLEFT)) then
      bx = 0
    else if (viewx < box(BOXRIGHT)) then
      bx = 1
    else
      bx = 2
    end if
    if (viewy >= box(BOXTOP)) then
      by = 0
    else if (viewy > box(BOXBOTTOM)) then
      by = 1
    else
      by = 2
    end if
    pos = by*4 + bx
    vis = .true.
    if (pos == 5) return
    a1 = R_PointToAngle(box(cc(0,pos)), box(cc(1,pos))) - viewangle
    a2 = R_PointToAngle(box(cc(2,pos)), box(cc(3,pos))) - viewangle
    span = a1 - a2
    if (span < 0) return                       ! >= ANG180
    vis = .false.
    if (.not. clip_angles(a1, a2, span, x1, x2)) return
    x2 = x2 - 1
    i = 0
    do while (ss_last(i) < x2)
      i = i + 1
    end do
    vis = .not. (x1 >= ss_first(i) .and. x2 <= ss_last(i))
  end function

  subroutine DoSubsector(num)
    integer, intent(in) :: num
    integer :: i, f
    f = subsectors(num)%sector
    frontsector = f
    floorplane = -1; ceilingplane = -1
    if (sectors(f)%floorheight < viewz) &
      floorplane = FindPlane(sectors(f)%floorheight, sectors(f)%floorpic, sectors(f)%lightlevel)
    if (sectors(f)%ceilingheight > viewz .or. sectors(f)%ceilingpic == skyflatnum) &
      ceilingplane = FindPlane(sectors(f)%ceilingheight, sectors(f)%ceilingpic, sectors(f)%lightlevel)
    call AddSprites(f)
    do i = subsectors(num)%firstline, subsectors(num)%firstline + subsectors(num)%numlines - 1
      call AddLine(i)
    end do
  end subroutine

  subroutine AddLine(sg)
    integer, intent(in) :: sg
    integer :: a1, a2, span, x1, x2
    curline = sg
    a1 = R_PointToAngle(segs(sg)%x1, segs(sg)%y1)
    a2 = R_PointToAngle(segs(sg)%x2, segs(sg)%y2)
    span = a1 - a2
    if (span < 0) return                       ! >= ANG180: back side
    rw_angle1 = a1
    a1 = a1 - viewangle; a2 = a2 - viewangle
    if (.not. clip_angles(a1, a2, span, x1, x2)) return
    backsector = segs(sg)%back
    if (backsector < 0) then
      call ClipSolid(x1, x2-1)
      return
    end if
    associate (f => sectors(frontsector), b => sectors(backsector))
      if (b%ceilingheight <= f%floorheight .or. b%floorheight >= f%ceilingheight) then
        call ClipSolid(x1, x2-1)
      else if (b%ceilingheight /= f%ceilingheight .or. b%floorheight /= f%floorheight) then
        call ClipPass(x1, x2-1)
      else if (b%ceilingpic == f%ceilingpic .and. b%floorpic == f%floorpic .and. b%lightlevel == f%lightlevel &
        .and. sides(segs(sg)%sidedef)%midtexture == 0) then
        return
      else
        call ClipPass(x1, x2-1)
      end if
    end associate
  end subroutine

  subroutine ClipSolid(first, last)
    integer, intent(in) :: first, last
    integer :: start, next, old
    logical :: crunch
    start = 0
    do while (ss_last(start) < first-1)
      start = start + 1
    end do
    if (first < ss_first(start)) then
      if (last < ss_first(start)-1) then
        call StoreWallRange(first, last)
        next = newend; newend = newend + 1
        do while (next /= start)
          ss_first(next) = ss_first(next-1); ss_last(next) = ss_last(next-1)
          next = next - 1
        end do
        ss_first(next) = first; ss_last(next) = last
        return
      end if
      call StoreWallRange(first, ss_first(start)-1)
      ss_first(start) = first
    end if
    if (last <= ss_last(start)) return
    next = start
    crunch = .false.
    do while (last >= ss_first(next+1)-1)
      call StoreWallRange(ss_last(next)+1, ss_first(next+1)-1)
      next = next + 1
      if (last <= ss_last(next)) then
        ss_last(start) = ss_last(next)
        crunch = .true.
        exit
      end if
    end do
    if (.not. crunch) then
      call StoreWallRange(ss_last(next)+1, last)
      ss_last(start) = last
    end if
    if (next == start) return
    do
      old = next; next = next + 1
      if (old == newend) exit
      start = start + 1
      ss_first(start) = ss_first(next); ss_last(start) = ss_last(next)
    end do
    newend = start + 1
  end subroutine

  subroutine ClipPass(first, last)
    integer, intent(in) :: first, last
    integer :: start
    start = 0
    do while (ss_last(start) < first-1)
      start = start + 1
    end do
    if (first < ss_first(start)) then
      if (last < ss_first(start)-1) then
        call StoreWallRange(first, last)
        return
      end if
      call StoreWallRange(first, ss_first(start)-1)
    end if
    if (last <= ss_last(start)) return
    do while (last >= ss_first(start+1)-1)
      call StoreWallRange(ss_last(start)+1, ss_first(start+1)-1)
      start = start + 1
      if (last <= ss_last(start)) return
    end do
    call StoreWallRange(ss_last(start)+1, last)
  end subroutine

  ! ======================================================================= walls
  integer function wall_light(sg, sec) result(l)
    integer, intent(in) :: sg, sec
    l = shifta(sectors(sec)%lightlevel, 4) + extralight
    if (segs(sg)%y1 == segs(sg)%y2) then
      l = l - 1
    else if (segs(sg)%x1 == segs(sg)%x2) then
      l = l + 1
    end if
    l = max(0, min(15, l))
  end function

  subroutine StoreWallRange(start, stop)
    integer, intent(in) :: start, stop
    integer :: off, hyp, sd, ld, n
    type(drawseg_t), pointer :: ds
    type(sector_t), pointer :: f, b
    if (nds == MAXDRAWSEGS) return
    ds => drawsegs(nds)
    sd = segs(curline)%sidedef; ld = segs(curline)%linedef
    lines(ld)%flags = ior(lines(ld)%flags, ML_MAPPED)
    f => sectors(frontsector)
    nullify(b)
    if (backsector >= 0) b => sectors(backsector)

    rw_normalangle = segs(curline)%angle + ANG90
    off = rw_normalangle - rw_angle1
    if (off < 0) off = -off
    if (bgt(off, ANG90)) off = ANG90
    hyp = R_PointToDist(segs(curline)%x1, segs(curline)%y1)
    rw_distance = FixedMul(hyp, finesine(shiftr(ANG90 - off, 19)))
    rw_x = start; rw_stopx = stop + 1
    ds%x1 = start; ds%x2 = stop; ds%seg = curline
    rw_scale = ScaleFromGlobalAngle(viewangle + xtoviewangle(start))
    ds%scale1 = rw_scale
    if (stop > start) then
      ds%scale2 = ScaleFromGlobalAngle(viewangle + xtoviewangle(stop))
      rw_scalestep = (ds%scale2 - rw_scale)/(stop - start)
      ds%scalestep = rw_scalestep
    else
      ds%scale2 = ds%scale1
    end if
    worldtop = f%ceilingheight - viewz
    worldbottom = f%floorheight - viewz
    midtexture = 0; toptexture = 0; bottomtexture = 0; maskedtexture = .false.
    ds%maskedtexturecol = NOREF
    if (.not. associated(b)) then
      midtexture = texturetranslation(sides(sd)%midtexture)
      markfloor = .true.; markceiling = .true.
      if (iand(lines(ld)%flags, ML_DONTPEGBOTTOM) /= 0) then
        rw_midtexturemid = f%floorheight + textureheight(sides(sd)%midtexture) - viewz
      else
        rw_midtexturemid = worldtop
      end if
      rw_midtexturemid = rw_midtexturemid + sides(sd)%rowoffset
      ds%silhouette = 3
      ds%sprtopclip = SCRHEIGHT; ds%sprbottomclip = NEGONE
      ds%bsilheight = MAXINT; ds%tsilheight = MININT
    else
      ds%sprtopclip = NOREF; ds%sprbottomclip = NOREF; ds%silhouette = 0
      if (f%floorheight > b%floorheight) then
        ds%silhouette = SIL_BOTTOM; ds%bsilheight = f%floorheight
      else if (b%floorheight > viewz) then
        ds%silhouette = SIL_BOTTOM; ds%bsilheight = MAXINT
      end if
      if (f%ceilingheight < b%ceilingheight) then
        ds%silhouette = ior(ds%silhouette, SIL_TOP); ds%tsilheight = f%ceilingheight
      else if (b%ceilingheight < viewz) then
        ds%silhouette = ior(ds%silhouette, SIL_TOP); ds%tsilheight = MININT
      end if
      if (b%ceilingheight <= f%floorheight) then
        ds%sprbottomclip = NEGONE; ds%bsilheight = MAXINT; ds%silhouette = ior(ds%silhouette, SIL_BOTTOM)
      end if
      if (b%floorheight >= f%ceilingheight) then
        ds%sprtopclip = SCRHEIGHT; ds%tsilheight = MININT; ds%silhouette = ior(ds%silhouette, SIL_TOP)
      end if
      worldhigh = b%ceilingheight - viewz
      worldlow = b%floorheight - viewz
      if (f%ceilingpic == skyflatnum .and. b%ceilingpic == skyflatnum) worldtop = worldhigh
      markfloor = worldlow /= worldbottom .or. b%floorpic /= f%floorpic .or. b%lightlevel /= f%lightlevel
      markceiling = worldhigh /= worldtop .or. b%ceilingpic /= f%ceilingpic .or. b%lightlevel /= f%lightlevel
      if (b%ceilingheight <= f%floorheight .or. b%floorheight >= f%ceilingheight) then
        markceiling = .true.; markfloor = .true.
      end if
      if (worldhigh < worldtop) then
        toptexture = texturetranslation(sides(sd)%toptexture)
        if (iand(lines(ld)%flags, ML_DONTPEGTOP) /= 0) then
          rw_toptexturemid = worldtop
        else
          rw_toptexturemid = b%ceilingheight + textureheight(sides(sd)%toptexture) - viewz
        end if
      end if
      if (worldlow > worldbottom) then
        bottomtexture = texturetranslation(sides(sd)%bottomtexture)
        if (iand(lines(ld)%flags, ML_DONTPEGBOTTOM) /= 0) then
          rw_bottomtexturemid = worldtop
        else
          rw_bottomtexturemid = worldlow
        end if
      end if
      rw_toptexturemid = rw_toptexturemid + sides(sd)%rowoffset
      rw_bottomtexturemid = rw_bottomtexturemid + sides(sd)%rowoffset
      if (sides(sd)%midtexture /= 0) then
        maskedtexture = .true.
        maskedcol = lastopening - rw_x
        ds%maskedtexturecol = maskedcol
        lastopening = lastopening + rw_stopx - rw_x
      end if
    end if
    segtextured = midtexture /= 0 .or. toptexture /= 0 .or. bottomtexture /= 0 .or. maskedtexture
    if (segtextured) then
      off = rw_normalangle - rw_angle1
      if (bgt(off, ANG180)) off = -off
      if (bgt(off, ANG90)) off = ANG90
      rw_offset = FixedMul(hyp, finesine(shiftr(off, 19)))
      if (rw_normalangle - rw_angle1 >= 0) rw_offset = -rw_offset     ! unsigned < ANG180
      rw_offset = rw_offset + sides(sd)%textureoffset + segs(curline)%offset
      rw_centerangle = ANG90 + viewangle - rw_normalangle
      if (fixedcolormap == 0) walllights = scalelight(:, wall_light(curline, frontsector))
    end if
    if (f%floorheight >= viewz) markfloor = .false.
    if (f%ceilingheight <= viewz .and. f%ceilingpic /= skyflatnum) markceiling = .false.
    worldtop = shifta(worldtop, 4); worldbottom = shifta(worldbottom, 4)
    topstep = -FixedMul(rw_scalestep, worldtop)
    topfrac = shifta(centeryfrac, 4) - FixedMul(worldtop, rw_scale)
    bottomstep = -FixedMul(rw_scalestep, worldbottom)
    bottomfrac = shifta(centeryfrac, 4) - FixedMul(worldbottom, rw_scale)
    if (associated(b)) then
      worldhigh = shifta(worldhigh, 4); worldlow = shifta(worldlow, 4)
      if (worldhigh < worldtop) then
        pixhigh = shifta(centeryfrac, 4) - FixedMul(worldhigh, rw_scale)
        pixhighstep = -FixedMul(rw_scalestep, worldhigh)
      end if
      if (worldlow > worldbottom) then
        pixlow = shifta(centeryfrac, 4) - FixedMul(worldlow, rw_scale)
        pixlowstep = -FixedMul(rw_scalestep, worldlow)
      end if
    end if
    if (markceiling) ceilingplane = CheckPlane(ceilingplane, rw_x, rw_stopx-1)
    if (markfloor) floorplane = CheckPlane(floorplane, rw_x, rw_stopx-1)
    call RenderSegLoop()
    n = rw_stopx - start
    if ((iand(ds%silhouette, SIL_TOP) /= 0 .or. maskedtexture) .and. ds%sprtopclip == NOREF) then
      openings(lastopening:lastopening+n-1) = ceilingclip(start:rw_stopx-1)
      ds%sprtopclip = lastopening - start
      lastopening = lastopening + n
    end if
    if ((iand(ds%silhouette, SIL_BOTTOM) /= 0 .or. maskedtexture) .and. ds%sprbottomclip == NOREF) then
      openings(lastopening:lastopening+n-1) = floorclip(start:rw_stopx-1)
      ds%sprbottomclip = lastopening - start
      lastopening = lastopening + n
    end if
    if (lastopening > 4*MAXOPENINGS - 1024) call I_Error('R_DrawPlanes: opening overflow ('//itoa(lastopening)//')')
    if (maskedtexture .and. iand(ds%silhouette, SIL_TOP) == 0) then
      ds%silhouette = ior(ds%silhouette, SIL_TOP); ds%tsilheight = MININT
    end if
    if (maskedtexture .and. iand(ds%silhouette, SIL_BOTTOM) == 0) then
      ds%silhouette = ior(ds%silhouette, SIL_BOTTOM); ds%bsilheight = MAXINT
    end if
    nds = nds + 1
  end subroutine

  ! dc_iscale = 0xffffffff / scale, unsigned
  pure integer function inv_scale(s)
    integer, intent(in) :: s
    inv_scale = int(int(z'FFFFFFFF', int64)/max(1_int64, iand(int(s, int64), int(z'FFFFFFFF', int64))))
  end function
  pure integer function light_index(s)
    integer, intent(in) :: s
    light_index = min(47, shiftr(s, 12))
  end function

  subroutine RenderSegLoop()
    integer :: yl, yh, top, bottom, mid, tc, cc, fc
    tc = 0
    do while (rw_x < rw_stopx)
      cc = ceilingclip(rw_x); fc = floorclip(rw_x)
      yl = max(shifta(topfrac + HEIGHTUNIT - 1, 12), cc + 1)
      if (markceiling) then
        top = cc + 1; bottom = min(yl - 1, fc - 1)
        if (top <= bottom) then
          planes(ceilingplane)%top(rw_x) = iand(top, 255)
          planes(ceilingplane)%bottom(rw_x) = iand(bottom, 255)
        end if
      end if
      yh = min(shifta(bottomfrac, 12), fc - 1)
      if (markfloor) then
        top = max(yh + 1, cc + 1); bottom = fc - 1
        if (top <= bottom) then
          planes(floorplane)%top(rw_x) = iand(top, 255)
          planes(floorplane)%bottom(rw_x) = iand(bottom, 255)
        end if
      end if
      if (segtextured) then
        tc = shifta(rw_offset - FixedMul(ft(shiftr(rw_centerangle + xtoviewangle(rw_x), 19)), rw_distance), 16)
        dc_colormap = walllights(light_index(rw_scale))
        dc_x = rw_x
        dc_iscale = inv_scale(rw_scale)
      end if
      if (midtexture /= 0) then
        dc_yl = yl; dc_yh = yh; dc_texturemid = rw_midtexturemid
        call wall_column(midtexture)
        ceilingclip(rw_x) = viewheight_; floorclip(rw_x) = -1
      else
        if (toptexture /= 0) then
          mid = min(shifta(pixhigh, 12), fc - 1)
          pixhigh = pixhigh + pixhighstep
          if (mid >= yl) then
            dc_yl = yl; dc_yh = mid; dc_texturemid = rw_toptexturemid
            call wall_column(toptexture)
            ceilingclip(rw_x) = mid
          else
            ceilingclip(rw_x) = yl - 1
          end if
        else if (markceiling) then
          ceilingclip(rw_x) = yl - 1
        end if
        if (bottomtexture /= 0) then
          mid = max(shifta(pixlow + HEIGHTUNIT - 1, 12), ceilingclip(rw_x) + 1)
          pixlow = pixlow + pixlowstep
          if (mid <= yh) then
            dc_yl = mid; dc_yh = yh; dc_texturemid = rw_bottomtexturemid
            call wall_column(bottomtexture)
            floorclip(rw_x) = mid
          else
            floorclip(rw_x) = yh + 1
          end if
        else if (markfloor) then
          floorclip(rw_x) = yh + 1
        end if
        if (maskedtexture) openings(maskedcol + rw_x) = int(int(tc, int16))
      end if
      rw_scale = rw_scale + rw_scalestep
      topfrac = topfrac + topstep
      bottomfrac = bottomfrac + bottomstep
      rw_x = rw_x + 1
    end do
  contains
    subroutine wall_column(tex)
      integer, intent(in) :: tex
      if (dc_yh < dc_yl) return
      call R_GetColumn(tex, tc, dc_buf, dc_pos)
      call DrawColumn()
    end subroutine
  end subroutine

  subroutine RenderMaskedSegRange(ds, x1, x2)
    type(drawseg_t), intent(in) :: ds
    integer, intent(in) :: x1, x2
    integer :: sg, texnum, f, b, x, buf, pos, sd
    sg = ds%seg
    f = segs(sg)%front; b = segs(sg)%back; sd = segs(sg)%sidedef
    texnum = texturetranslation(sides(sd)%midtexture)
    walllights = scalelight(:, wall_light(sg, f))
    spryscale = ds%scale1 + (x1 - ds%x1)*ds%scalestep
    if (iand(lines(segs(sg)%linedef)%flags, ML_DONTPEGBOTTOM) /= 0) then
      dc_texturemid = max(sectors(f)%floorheight, sectors(b)%floorheight) + textureheight(texnum) - viewz
    else
      dc_texturemid = min(sectors(f)%ceilingheight, sectors(b)%ceilingheight) - viewz
    end if
    dc_texturemid = dc_texturemid + sides(sd)%rowoffset
    if (fixedcolormap /= 0) dc_colormap = fixedcolormap
    do x = x1, x2
      dc_x = x
      if (openings(ds%maskedtexturecol + x) /= MAXSHORT) then
        if (fixedcolormap == 0) dc_colormap = walllights(light_index(spryscale))
        sprtopscreen = centeryfrac - FixedMul(dc_texturemid, spryscale)
        dc_iscale = inv_scale(spryscale)
        call R_GetColumn(texnum, openings(ds%maskedtexturecol + x), buf, pos)
        call DrawMaskedColumn(buf, pos - 3, openings(ds%sprbottomclip + x), openings(ds%sprtopclip + x))
        openings(ds%maskedtexturecol + x) = MAXSHORT
      end if
      spryscale = spryscale + ds%scalestep
    end do
  end subroutine

  subroutine DrawMaskedColumn(buf, pos, floorc, ceilc)
    integer, intent(in) :: buf, pos, floorc, ceilc
    integer :: basemid, p, td, n, topscreen, bottomscreen, lim
    basemid = dc_texturemid
    p = pos
    if (buf >= 0) then
      lim = lumpsize(buf)
    else
      lim = compsize(-buf-1)
    end if
    do while (p < lim)
      td = srcbyte(buf, p)
      if (td == 255) exit
      n = srcbyte(buf, p+1)
      topscreen = sprtopscreen + spryscale*td
      bottomscreen = topscreen + spryscale*n
      dc_yl = max(shifta(topscreen + 65535, 16), ceilc + 1)
      dc_yh = min(shifta(bottomscreen - 1, 16), floorc - 1)
      if (dc_yl <= dc_yh) then
        dc_buf = buf; dc_pos = p + 3
        dc_texturemid = basemid - shiftl(td, 16)
        select case (colfunc)
        case (CF_BASE); call DrawColumn()
        case (CF_FUZZ); call DrawFuzzColumn()
        case (CF_TRANS); call DrawTranslatedColumn()
        end select
      end if
      p = p + n + 4
    end do
    dc_texturemid = basemid
  end subroutine

  ! ======================================================================= planes
  integer function new_plane(height, picnum, light, minx, maxx) result(n)
    integer, intent(in) :: height, picnum, light, minx, maxx
    if (nplanes >= PLANEPOOL) call I_Error('R_DrawPlanes: visplane overflow ('//itoa(nplanes)//')')
    n = nplanes
    nplanes = nplanes + 1
    planes(n)%height = height; planes(n)%picnum = picnum; planes(n)%lightlevel = light
    planes(n)%minx = minx; planes(n)%maxx = maxx
    planes(n)%top(0:319) = 255
  end function

  integer function FindPlane(height0, picnum, light0) result(r)
    integer, intent(in) :: height0, picnum, light0
    integer :: height, light
    height = height0; light = light0
    if (picnum == skyflatnum) then
      height = 0; light = 0
    end if
    do r = 0, nplanes-1
      if (height == planes(r)%height .and. picnum == planes(r)%picnum .and. light == planes(r)%lightlevel) return
    end do
    if (nplanes >= MAXVISPLANES) call I_Error('R_FindPlane: no more visplanes')
    r = new_plane(height, picnum, light, 320, -1)
  end function

  integer function CheckPlane(pl, start, stop) result(r)
    integer, intent(in) :: pl, start, stop
    integer :: intrl, intrh, unionl, unionh, x
    associate (p => planes(pl))
      intrl = max(start, p%minx); unionl = min(start, p%minx)
      intrh = min(stop, p%maxx); unionh = max(stop, p%maxx)
      do x = intrl, intrh
        if (p%top(x) /= 255) exit
      end do
      if (x > intrh) then
        p%minx = unionl; p%maxx = unionh
        r = pl
      else
        r = new_plane(p%height, p%picnum, p%lightlevel, start, stop)
      end if
    end associate
  end function

  subroutine DrawPlanes()
    integer :: i, x, l, o, t1, b1, t2, b2
    type(visplane_t), pointer :: p
    if (nplanes > MAXVISPLANES) call I_Error('R_DrawPlanes: visplane overflow ('//itoa(nplanes)//')')
    if (lastopening > MAXOPENINGS) call I_Error('R_DrawPlanes: opening overflow ('//itoa(lastopening)//')')
    do i = 0, nplanes-1
      p => planes(i)
      if (p%minx > p%maxx) cycle
      if (p%picnum == skyflatnum) then
        dc_iscale = shifta(pspriteiscale, detailshift)
        dc_colormap = 0
        dc_texturemid = 100*FRACUNIT
        do x = p%minx, p%maxx
          dc_yl = p%top(x); dc_yh = p%bottom(x)
          if (dc_yl <= dc_yh) then
            dc_x = x
            call R_GetColumn(skytexture, shiftr(viewangle + xtoviewangle(x), 22), dc_buf, dc_pos)
            call DrawColumn()
          end if
        end do
        cycle
      end if
      l = firstflat + flattranslation(p%picnum)
      if (l /= flat_lump) then
        flat_lump = l
        o = lumppos(l)
        flat = 0
        x = min(4096, lumpsize(l))
        flat(0:x-1) = iand(int(wad(o:o+x-1)), 255)
      end if
      planeheight = abs(p%height - viewz)
      planelight = max(0, min(15, shifta(p%lightlevel, 4) + extralight))
      p%top(p%maxx+1) = 255; p%top(p%minx-1) = 255
      do x = p%minx, p%maxx+1
        t1 = p%top(x-1); b1 = p%bottom(x-1); t2 = p%top(x); b2 = p%bottom(x)
        do while (t1 < t2 .and. t1 <= b1)
          call MapPlane(t1, spanstart(t1), x-1); t1 = t1 + 1
        end do
        do while (b1 > b2 .and. b1 >= t1)
          call MapPlane(b1, spanstart(b1), x-1); b1 = b1 - 1
        end do
        do while (t2 < t1 .and. t2 <= b2)
          spanstart(t2) = x; t2 = t2 + 1
        end do
        do while (b2 > b1 .and. b2 >= t2)
          spanstart(b2) = x; b2 = b2 - 1
        end do
      end do
    end do
  end subroutine

  subroutine MapPlane(y, x1, x2)
    integer, intent(in) :: y, x1, x2
    integer :: distance, xstep, ystep, length, a, xf, yf, cm, position, step, d, i, c
    if (planeheight /= cachedheight(y)) then
      cachedheight(y) = planeheight
      cacheddistance(y) = FixedMul(planeheight, yslope(y))
      cachedxstep(y) = FixedMul(cacheddistance(y), basexscale)
      cachedystep(y) = FixedMul(cacheddistance(y), baseyscale)
    end if
    distance = cacheddistance(y); xstep = cachedxstep(y); ystep = cachedystep(y)
    length = FixedMul(distance, distscale(x1))
    a = shiftr(viewangle + xtoviewangle(x1), 19)
    xf = viewx + FixedMul(finecos(a), length)
    yf = -viewy - FixedMul(finesine(a), length)
    if (fixedcolormap /= 0) then
      cm = fixedcolormap
    else
      cm = zlight(min(127, shiftr(distance, 20)), planelight)
    end if
    position = ior(iand(shiftl(xf, 10), not(65535)), iand(shifta(yf, 6), 65535))
    step = ior(iand(shiftl(xstep, 10), not(65535)), iand(shifta(ystep, 6), 65535))
    d = (y + viewwindowy)*320 + viewwindowx
    if (detailshift == 0) then
      do i = d + x1, d + x2
        screens(i,0) = colormaps(flat(ior(shiftr(position, 26), iand(shiftr(position, 4), 4032))), cm)
        position = position + step
      end do
    else
      do i = d + 2*x1, d + 2*x2, 2
        c = colormaps(flat(ior(shiftr(position, 26), iand(shiftr(position, 4), 4032))), cm)
        screens(i,0) = c; screens(i+1,0) = c
        position = position + step
      end do
    end if
  end subroutine

  ! ======================================================================= things
  subroutine AddSprites(s)
    integer, intent(in) :: s
    type(mobj_t), pointer :: th
    if (sectors(s)%validcount == validcount) return
    sectors(s)%validcount = validcount
    spritelights = scalelight(:, max(0, min(15, shifta(sectors(s)%lightlevel, 4) + extralight)))
    th => sectors(s)%thinglist
    do while (associated(th))
      call ProjectSprite(th)
      th => th%snext
    end do
  end subroutine

  subroutine ProjectSprite(th)
    type(mobj_t), intent(in) :: th
    integer :: trx, try_, gxt, gyt, tz, xscale, tx, lump, rot, x1, x2, iscale, fr
    logical :: flip
    type(vissprite_t), pointer :: vis
    trx = th%x - viewx; try_ = th%y - viewy
    gxt = FixedMul(trx, viewcos); gyt = -FixedMul(try_, viewsin)
    tz = gxt - gyt
    if (tz < 4*FRACUNIT) return
    xscale = FixedDiv(projection, tz)
    gxt = -FixedMul(trx, viewsin); gyt = FixedMul(try_, viewcos)
    tx = -(gyt + gxt)
    if (abs(tx) > shiftl(tz, 2)) return
    fr = iand(th%frame, 32767)
    if (fr >= sprnumframes(th%sprite)) call I_Error('R_ProjectSprite: invalid sprite frame '//itoa(th%sprite)//' : '//itoa(th%frame))
    associate (sf => sprframes(fr, th%sprite))
      rot = 0
      if (sf%rotate == 1) rot = shiftr(R_PointToAngle(th%x, th%y) - th%angle + (ANG45/2)*9, 29)
      lump = sf%lump(rot); flip = sf%flip(rot)
    end associate
    tx = tx - spriteoffset(lump)
    x1 = shifta(centerxfrac + FixedMul(tx, xscale), 16)
    if (x1 > viewwidth) return
    tx = tx + spritewidth(lump)
    x2 = shifta(centerxfrac + FixedMul(tx, xscale), 16) - 1
    if (x2 < 0) return
    vis => vissprites(nvis)                 ! entry MAXVISSPRITES is the overflow sprite
    if (nvis < MAXVISSPRITES) nvis = nvis + 1
    vis%flags = th%flags
    vis%scale = shiftl(xscale, detailshift)
    vis%gx = th%x; vis%gy = th%y; vis%gz = th%z
    vis%gzt = th%z + spritetopoffset(lump)
    vis%texturemid = vis%gzt - viewz
    vis%x1 = max(x1, 0); vis%x2 = min(x2, viewwidth-1)
    iscale = FixedDiv(FRACUNIT, xscale)
    if (flip) then
      vis%startfrac = spritewidth(lump) - 1; vis%xiscale = -iscale
    else
      vis%startfrac = 0; vis%xiscale = iscale
    end if
    if (vis%x1 > x1) vis%startfrac = vis%startfrac + vis%xiscale*(vis%x1 - x1)
    vis%patch = lump
    if (iand(th%flags, MF_SHADOW) /= 0) then
      vis%cmap = -1
    else if (fixedcolormap /= 0) then
      vis%cmap = fixedcolormap
    else if (iand(th%frame, FF_FULLBRIGHT) /= 0) then
      vis%cmap = 0
    else
      vis%cmap = spritelights(min(47, shiftr(xscale, 12 - detailshift)))
    end if
  end subroutine

  ! floorb/ceilb: base of the clip arrays in the openings pool, or NOREF for clipbot/cliptop
  subroutine DrawVisSprite(vis, psprite)
    type(vissprite_t), intent(in) :: vis
    logical, intent(in) :: psprite
    integer :: l, frac, x, tc, fc, cc
    l = vis%patch + firstspritelump
    dc_colormap = vis%cmap
    colfunc = CF_BASE
    if (vis%cmap < 0) then
      colfunc = CF_FUZZ
    else if (iand(vis%flags, MF_TRANSLATION) /= 0) then
      colfunc = CF_TRANS
      dc_trans = shiftr(iand(vis%flags, MF_TRANSLATION), 26) - 1
    end if
    dc_iscale = shifta(abs(vis%xiscale), detailshift)
    dc_texturemid = vis%texturemid
    frac = vis%startfrac
    spryscale = vis%scale
    sprtopscreen = centeryfrac - FixedMul(dc_texturemid, spryscale)
    fc = viewheight_; cc = -1
    do x = vis%x1, vis%x2
      dc_x = x
      tc = shifta(frac, 16)
      if (tc < 0 .or. tc >= patch_width(l)) call I_Error('R_DrawSpriteRange: bad texturecolumn')
      if (.not. psprite) then
        fc = clipbot(x); cc = cliptop(x)
      end if
      call DrawMaskedColumn(l, i32(lumppos(l) + 8 + 4*tc), fc, cc)
      frac = frac + vis%xiscale
    end do
    colfunc = CF_BASE
  end subroutine

  subroutine DrawSprite(spr)
    type(vissprite_t), intent(in) :: spr
    integer :: i, x, r1, r2, sil
    logical :: behind
    if (spr%x1 <= spr%x2) then
      clipbot(spr%x1:spr%x2) = -2; cliptop(spr%x1:spr%x2) = -2
    end if
    do i = nds-1, 0, -1
      associate (ds => drawsegs(i))
        if (ds%x1 > spr%x2 .or. ds%x2 < spr%x1) cycle
        if (ds%silhouette == 0 .and. ds%maskedtexturecol == NOREF) cycle
        r1 = max(ds%x1, spr%x1); r2 = min(ds%x2, spr%x2)
        behind = max(ds%scale1, ds%scale2) < spr%scale
        if (.not. behind) then
          if (min(ds%scale1, ds%scale2) < spr%scale) behind = PointOnSegSide(spr%gx, spr%gy, ds%seg) == 0
        end if
        if (behind) then
          if (ds%maskedtexturecol /= NOREF) call RenderMaskedSegRange(ds, r1, r2)
          cycle
        end if
        sil = ds%silhouette
        if (spr%gz >= ds%bsilheight) sil = iand(sil, not(SIL_BOTTOM))
        if (spr%gzt <= ds%tsilheight) sil = iand(sil, not(SIL_TOP))
        if (iand(sil, SIL_BOTTOM) /= 0) then
          do x = r1, r2
            if (clipbot(x) == -2) clipbot(x) = openings(ds%sprbottomclip + x)
          end do
        end if
        if (iand(sil, SIL_TOP) /= 0) then
          do x = r1, r2
            if (cliptop(x) == -2) cliptop(x) = openings(ds%sprtopclip + x)
          end do
        end if
      end associate
    end do
    do x = spr%x1, spr%x2
      if (clipbot(x) == -2) clipbot(x) = viewheight_
      if (cliptop(x) == -2) cliptop(x) = -1
    end do
    call DrawVisSprite(spr, .false.)
  end subroutine

  subroutine DrawMasked()
    integer :: order(0:MAXVISSPRITES), i, j, k, s, f
    type(sector_t), pointer :: sec
    ! stable insertion sort by ascending scale
    do i = 0, nvis-1
      k = i
      j = i - 1
      do while (j >= 0)
        if (vissprites(order(j))%scale <= vissprites(k)%scale) exit
        order(j+1) = order(j)
        j = j - 1
      end do
      order(j+1) = k
    end do
    do i = 0, nvis-1
      call DrawSprite(vissprites(order(i)))
    end do
    do i = nds-1, 0, -1
      if (drawsegs(i)%maskedtexturecol /= NOREF) call RenderMaskedSegRange(drawsegs(i), drawsegs(i)%x1, drawsegs(i)%x2)
    end do
    ! weapon
    sec => sectors(subsectors(viewplayer%mo%subsector)%sector)
    spritelights = scalelight(:, max(0, min(15, shifta(sec%lightlevel, 4) + extralight)))
    do i = 0, 1
      s = viewplayer%psprites(i)%state
      if (s == 0) cycle
      f = iand(st_frame(s), 32767)
      if (f >= sprnumframes(st_sprite(s))) call I_Error('R_ProjectSprite: invalid sprite frame')
      call DrawPSprite(viewplayer%psprites(i), sprframes(f, st_sprite(s))%lump(0), sprframes(f, st_sprite(s))%flip(0), &
        iand(st_frame(s), FF_FULLBRIGHT) /= 0)
    end do
  end subroutine

  subroutine DrawPSprite(psp, lump, flip, bright)
    type(pspdef_t), intent(in) :: psp
    integer, intent(in) :: lump
    logical, intent(in) :: flip, bright
    type(vissprite_t) :: vis
    integer :: tx, x1, x2, inv
    tx = psp%sx - 160*FRACUNIT - spriteoffset(lump)
    x1 = shifta(centerxfrac + FixedMul(tx, pspritescale), 16)
    if (x1 > viewwidth) return
    tx = tx + spritewidth(lump)
    x2 = shifta(centerxfrac + FixedMul(tx, pspritescale), 16) - 1
    if (x2 < 0) return
    vis%flags = 0
    vis%texturemid = 100*65536 + 32768 - (psp%sy - spritetopoffset(lump))
    vis%x1 = max(x1, 0); vis%x2 = min(x2, viewwidth-1)
    vis%scale = shiftl(pspritescale, detailshift)
    if (flip) then
      vis%xiscale = -pspriteiscale; vis%startfrac = spritewidth(lump) - 1
    else
      vis%xiscale = pspriteiscale; vis%startfrac = 0
    end if
    if (vis%x1 > x1) vis%startfrac = vis%startfrac + vis%xiscale*(vis%x1 - x1)
    vis%patch = lump
    inv = viewplayer%powers(pw_invisibility)
    if (inv > 128 .or. iand(inv, 8) /= 0) then
      vis%cmap = -1
    else if (fixedcolormap /= 0) then
      vis%cmap = fixedcolormap
    else if (bright) then
      vis%cmap = 0
    else
      vis%cmap = spritelights(47)
    end if
    call DrawVisSprite(vis, .true.)
  end subroutine

  ! ======================================================================= column drawers
  subroutine DrawColumn()
    integer :: d, frac, n, c, fs, cm
    n = dc_yh - dc_yl
    if (n < 0) return
    call fetch_texels()
    fs = dc_iscale; cm = dc_colormap
    frac = dc_texturemid + (dc_yl - centery)*fs
    d = (dc_yl + viewwindowy)*320 + viewwindowx + shiftl(dc_x, detailshift)
    if (detailshift == 0) then
      do n = n, 0, -1
        screens(d,0) = colormaps(texel(iand(shifta(frac, 16), 127)), cm)
        d = d + 320; frac = frac + fs
      end do
    else
      do n = n, 0, -1
        c = colormaps(texel(iand(shifta(frac, 16), 127)), cm)
        screens(d,0) = c; screens(d+1,0) = c
        d = d + 320; frac = frac + fs
      end do
    end if
  end subroutine

  subroutine DrawTranslatedColumn()
    integer :: d, frac, n, c
    n = dc_yh - dc_yl
    if (n < 0) return
    frac = dc_texturemid + (dc_yl - centery)*dc_iscale
    d = (dc_yl + viewwindowy)*320 + viewwindowx + shiftl(dc_x, detailshift)
    do n = n, 0, -1
      c = 0
      if (frac >= 0) c = srcbyte(dc_buf, dc_pos + shifta(frac, 16))
      c = colormaps(translation(c, dc_trans), dc_colormap)
      screens(d,0) = c
      if (detailshift /= 0) screens(d+1,0) = c
      d = d + 320; frac = frac + dc_iscale
    end do
  end subroutine

  subroutine DrawFuzzColumn()
    integer :: d, n, o
    if (dc_yl == 0) dc_yl = 1
    if (dc_yh == viewheight_-1) dc_yh = viewheight_ - 2
    n = dc_yh - dc_yl
    if (n < 0) return
    d = (dc_yl + viewwindowy)*320 + viewwindowx + shiftl(dc_x, detailshift)
    do n = n, 0, -1
      o = fuzzsign(fuzzpos)*320
      screens(d,0) = colormaps(screens(d+o,0), 6)
      if (detailshift /= 0) screens(d+1,0) = colormaps(screens(d+1+o,0), 6)
      fuzzpos = fuzzpos + 1
      if (fuzzpos == 50) fuzzpos = 0
      d = d + 320
    end do
  end subroutine

  ! ======================================================================= border
  subroutine R_FillBackScreen()
    integer :: x, y, o
    if (scaledviewwidth == 320) return
    if (gamemode == commercial) then
      o = lumppos(W_GetNumForName('GRNROCK'))
    else
      o = lumppos(W_GetNumForName('FLOOR7_2'))
    end if
    do y = 0, 167
      do x = 0, 319
        screens(y*320+x, 1) = u8(o + iand(y, 63)*64 + iand(x, 63))
      end do
    end do
    do x = 0, scaledviewwidth-1, 8
      call V_DrawPatch(viewwindowx+x, viewwindowy-8, 1, W_GetNumForName('BRDR_T'))
      call V_DrawPatch(viewwindowx+x, viewwindowy+viewheight_, 1, W_GetNumForName('BRDR_B'))
    end do
    do y = 0, viewheight_-1, 8
      call V_DrawPatch(viewwindowx-8, viewwindowy+y, 1, W_GetNumForName('BRDR_L'))
      call V_DrawPatch(viewwindowx+scaledviewwidth, viewwindowy+y, 1, W_GetNumForName('BRDR_R'))
    end do
    call V_DrawPatch(viewwindowx-8, viewwindowy-8, 1, W_GetNumForName('BRDR_TL'))
    call V_DrawPatch(viewwindowx+scaledviewwidth, viewwindowy-8, 1, W_GetNumForName('BRDR_TR'))
    call V_DrawPatch(viewwindowx-8, viewwindowy+viewheight_, 1, W_GetNumForName('BRDR_BL'))
    call V_DrawPatch(viewwindowx+scaledviewwidth, viewwindowy+viewheight_, 1, W_GetNumForName('BRDR_BR'))
  end subroutine

  subroutine R_DrawViewBorder()
    integer :: top, side, i, o
    if (scaledviewwidth == 320) return
    top = (168 - viewheight_)/2; side = (320 - scaledviewwidth)/2
    call erase(0, top*320 + side)
    call erase((viewheight_ + top)*320 - side, top*320 + side)
    o = top*320 + 320 - side
    do i = 1, viewheight_-1
      call erase(o, 2*side)
      o = o + 320
    end do
  contains
    subroutine erase(ofs, n)
      integer, intent(in) :: ofs, n
      screens(ofs:ofs+n-1, 0) = screens(ofs:ofs+n-1, 1)
    end subroutine
  end subroutine
end module m_render
