!> Chapter 09: the 3D view. BSP walk and wall clipping (§5.1), walls (§5.2-5.5), floors/ceilings/sky (§6),
!> objects (§8, §9), walls with holes (§10), weapon (§11), shadows and player colors (§12), limits (§15),
!> view size (§2), angles (§3.1), light tables (§4), view border (§14.1).
submodule (m_render) r_main
  use m_fixed
  use m_wad, only: w_lump, w_filedata, w_getnumforname, w_checknumforname, lumpinfo, rd_s16, rd_s32, rd_u8
  use m_data
  use m_video
  implicit none

  integer(int32), parameter :: MAXDRAWSEGS = 256, MAXVISSPRITES = 128, MAXVISPLANES = 128, MAXOPENINGS = 20480
  integer(int32), parameter :: MAXSEGS = 32, SSMAX = 4096
  integer(int32), parameter :: LIGHTLEVELS = 16, MAXLIGHTSCALE = 48, MAXLIGHTZ = 128
  integer(int32), parameter :: SIL_BOTTOM = 1, SIL_TOP = 2
  integer(int32), parameter :: NOCLIP = -1000000000     ! "no array" for drawseg clip pointers
  integer(int32), parameter :: SCREENHEIGHTARRAY = 0, NEGONEARRAY = 320, FIRSTOPENING = 640
  integer(int32), parameter :: FUZZTABLE = 50
  integer(int32), parameter :: fuzzoffset(0:49) = [ &
     1,-1, 1,-1, 1, 1,-1, 1, 1,-1,   1, 1, 1,-1, 1, 1, 1,-1,-1,-1, &
    -1, 1,-1,-1, 1, 1, 1, 1,-1, 1,  -1, 1, 1,-1,-1, 1, 1,-1,-1,-1, &
    -1, 1, 1, 1, 1,-1, 1, 1,-1, 1 ]

  type :: drawseg_t
    integer(int32) :: curline = 0, x1 = 0, x2 = 0
    integer(int32) :: scale1 = 0, scale2 = 0, scalestep = 0
    integer(int32) :: silhouette = 0, bsilheight = 0, tsilheight = 0
    integer(int32) :: sprtopclip = NOCLIP, sprbottomclip = NOCLIP, maskedtexturecol = NOCLIP  ! base: openings(base+x)
  end type drawseg_t

  type :: visplane_t
    integer(int32) :: height = 0, picnum = 0, lightlevel = 0, minx = 0, maxx = 0
    integer(int32) :: top(-1:SCREENWIDTH) = 255, bottom(-1:SCREENWIDTH) = 0
  end type visplane_t

  type :: vissprite_t
    integer(int32) :: x1 = 0, x2 = 0, gx = 0, gy = 0, gz = 0, gzt = 0
    integer(int32) :: startfrac = 0, scale = 0, xiscale = 0, texturemid = 0
    integer(int32) :: patch = 0          ! absolute lump
    integer(int32) :: colormap = 0       ! light table, -1 = shadow
    integer(int32) :: mobjflags = 0
  end type vissprite_t

  ! view geometry
  integer(int32) :: centerx = 144, centery = 72, centerxfrac = 0, centeryfrac = 0, projection = 0
  integer(int32) :: viewangletox(0:4095) = 0, xtoviewangle(0:SCREENWIDTH) = 0, clipangle = 0
  integer(int32) :: yslope(0:SCREENHEIGHT-1) = 0, distscale(0:SCREENWIDTH-1) = 0
  integer(int32) :: scalelight(0:MAXLIGHTSCALE-1, 0:LIGHTLEVELS-1) = 0
  integer(int32) :: zlight(0:MAXLIGHTZ-1, 0:LIGHTLEVELS-1) = 0
  integer(int32) :: pspritescale = 0, pspriteiscale = 0
  logical :: tables_ok = .false.

  ! frame state
  integer(int32) :: viewx = 0, viewy = 0, viewz = 0, viewangle = 0, viewsin = 0, viewcos = 0
  integer(int32) :: extralight = 0, fixedcolormap = 0, viewpn = 0
  integer(int32) :: floorclip(0:SCREENWIDTH-1) = 0, ceilingclip(0:SCREENWIDTH-1) = 0
  integer(int32) :: ss_first(0:SSMAX) = 0, ss_last(0:SSMAX) = 0, newend = 0
  type(drawseg_t), target :: drawsegs(0:MAXDRAWSEGS-1)
  integer(int32) :: ds_p = 0
  integer(int32), allocatable :: openings(:)
  integer(int32) :: lastopening = 0
  type(visplane_t), target :: visplanes(0:MAXVISPLANES-1)
  integer(int32) :: lastvisplane = 0, floorplane = -1, ceilingplane = -1
  integer(int32), allocatable :: sec_frame(:)
  integer(int32) :: framecount = 0
  type(vissprite_t), target :: vissprites(0:MAXVISSPRITES-1)
  integer(int32) :: numvissprites = 0
  integer(int32) :: spritelightnum = 0
  integer(int32) :: fuzzpos = 0          ! never reset (§12.1)
  integer(int32) :: spanstart(0:255) = 0
  integer(int32) :: basexscale = 0, baseyscale = 0

  ! current wall piece (R_AddLine / R_StoreWallRange)
  integer(int32) :: curline = 0, frontsector = 0, backsector = -1, rw_angle1 = 0

contains

  ! ====================================================================== small helpers
  pure integer(int32) function wrap16(v)
    integer(int32), intent(in) :: v
    wrap16 = iand(v, 65535)
    if (wrap16 >= 32768) wrap16 = wrap16 - 65536
  end function wrap16

  pure integer(int32) function clampi(v, lo, hi)
    integer(int32), intent(in) :: v, lo, hi
    clampi = max(lo, min(hi, v))
  end function clampi

  integer(int32) function texheight(t)
    integer(int32), intent(in) :: t
    if (t >= 0 .and. t < numtextures) then
      texheight = shiftl(textures(t)%height, FRACBITS)
    else
      texheight = 0
    end if
  end function texheight

  integer(int32) function textrans(t)
    integer(int32), intent(in) :: t
    textrans = t
    if (t > 0 .and. t <= ubound(texturetranslation, 1)) textrans = texturetranslation(t)
  end function textrans

  !> wall column source (R_GetColumn): column & widthmask
  subroutine getcolumn(tex, col, src, ofs)
    integer(int32), intent(in) :: tex, col
    integer(int8), pointer, intent(out) :: src(:)
    integer(int32), intent(out) :: ofs
    call r_texcolumn(tex, iand(col, textures(tex)%widthmask), src, ofs)
  end subroutine getcolumn

  !> 05 §1.3 / 09 §5.6 point on side of a line from (lx,ly) with lengths (ldx,ldy): 0 front, 1 back
  pure integer(int32) function pointonside_l(x, y, lx, ly, ldx, ldy) result(side)
    integer(int32), intent(in) :: x, y, lx, ly, ldx, ldy
    integer(int32) :: dx, dy, left, right
    if (ldx == 0) then
      if (x <= lx) then
        side = merge(1, 0, ldy > 0)
      else
        side = merge(1, 0, ldy < 0)
      end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then
        side = merge(1, 0, ldx < 0)
      else
        side = merge(1, 0, ldx > 0)
      end if
      return
    end if
    dx = x - lx
    dy = y - ly
    if (ieor(ieor(ldy, ldx), ieor(dx, dy)) < 0) then
      if (ieor(ldy, dx) < 0) then
        side = 1
      else
        side = 0
      end if
      return
    end if
    left = fixedmul(shifta(ldy, FRACBITS), dx)
    right = fixedmul(dy, shifta(ldx, FRACBITS))
    if (right < left) then
      side = 0
    else
      side = 1
    end if
  end function pointonside_l

  ! ====================================================================== setup
  module procedure r_init
    integer(int32) :: i, j, startmap, level
    do i = 0, LIGHTLEVELS - 1
      startmap = (LIGHTLEVELS - 1 - i) * 4
      do j = 0, MAXLIGHTZ - 1
        level = startmap - 80 / (j + 1)
        zlight(j, i) = clampi(level, 0, 31)
      end do
    end do
    if (.not. allocated(openings)) allocate (openings(0:FIRSTOPENING + MAXDRAWSEGS * SCREENWIDTH * 3 + 1024))
    setsizeneeded = .true.
    call r_executesetviewsize()
  end procedure r_init

  module procedure r_setviewsize
    setblocks = clampi(blocks, 3, 11)
    setdetail = clampi(detail, 0, 1)
    setsizeneeded = .true.
  end procedure r_setviewsize

  module procedure r_executesetviewsize
    integer(int32) :: i, j, t, focal, startmap, level, dy, cosadj
    setsizeneeded = .false.
    r_viewblocks = setblocks
    if (setblocks == 11) then
      r_scaledviewwidth = SCREENWIDTH
      r_viewheight = SCREENHEIGHT
    else
      r_scaledviewwidth = setblocks * 32
      r_viewheight = iand(setblocks * 168 / 10, not(7))
    end if
    r_detailshift = setdetail
    r_viewwidth = shiftr(r_scaledviewwidth, r_detailshift)
    centery = r_viewheight / 2
    centerx = r_viewwidth / 2
    centerxfrac = shiftl(centerx, FRACBITS)
    centeryfrac = shiftl(centery, FRACBITS)
    projection = centerxfrac
    r_viewwindowx = (SCREENWIDTH - r_scaledviewwidth) / 2
    if (r_scaledviewwidth == SCREENWIDTH) then
      r_viewwindowy = 0
    else
      r_viewwindowy = (SCREENHEIGHT - 32 - r_viewheight) / 2
    end if

    ! 09 §3.1
    focal = fixeddiv(centerxfrac, finetangent(3072))
    do i = 0, 4095
      if (finetangent(i) > 2 * FRACUNIT) then
        t = 0
      else if (finetangent(i) < -2 * FRACUNIT) then
        t = r_viewwidth
      else
        t = fixedmul(finetangent(i), focal)
        t = shifta(centerxfrac - t + FRACUNIT - 1, FRACBITS)
        t = clampi(t, 0, r_viewwidth)
      end if
      viewangletox(i) = t
    end do
    do i = 0, r_viewwidth
      j = 0
      do while (viewangletox(j) > i)
        j = j + 1
      end do
      xtoviewangle(i) = shiftl(j, ANGLETOFINESHIFT) - ANG90
    end do
    clipangle = xtoviewangle(0)

    pspritescale = FRACUNIT * r_viewwidth / SCREENWIDTH
    pspriteiscale = FRACUNIT * SCREENWIDTH / r_viewwidth
    do i = 0, r_viewheight - 1
      dy = shiftl(i - r_viewheight / 2, FRACBITS) + FRACUNIT / 2
      dy = iabs32(dy)
      yslope(i) = fixeddiv(shiftl(r_scaledviewwidth / 2, FRACBITS), dy)
    end do
    do i = 0, r_viewwidth - 1
      cosadj = iabs32(finecosine(shiftr(xtoviewangle(i), ANGLETOFINESHIFT)))
      distscale(i) = fixeddiv(FRACUNIT, cosadj)
    end do
    do i = 0, LIGHTLEVELS - 1
      startmap = (LIGHTLEVELS - 1 - i) * 4
      do j = 0, MAXLIGHTSCALE - 1
        level = startmap - j * SCREENWIDTH / r_scaledviewwidth / 2
        scalelight(j, i) = clampi(level, 0, 31)
      end do
    end do
    tables_ok = .true.
    if (numlumps_ok()) call r_fillbackscreen()
  contains
    logical function numlumps_ok()
      numlumps_ok = w_checknumforname('BRDR_T') >= 0 .and. firstflat > 0
    end function numlumps_ok
  end procedure r_executesetviewsize

  module procedure r_choosesky
    character(len=8) :: nm
    if (gamemode == GM_COMMERCIAL) then
      if (gamemap < 12) then
        nm = 'SKY1'
      else if (gamemap < 21) then
        nm = 'SKY2'
      else
        nm = 'SKY3'
      end if
    else
      select case (gameepisode)
      case (2); nm = 'SKY2'
      case (3); nm = 'SKY3'
      case (4); nm = 'SKY4'
      case default; nm = 'SKY1'
      end select
    end if
    skytexture = r_texturenumforname(trim(nm))
  end procedure r_choosesky

  module procedure r_screenshot
    integer :: l
    l = len_trim(fname)
    if (l >= 4) then
      if (upper(fname(l-3:l)) == '.BMP') then
        call v_write_bmp(fname, ok)
        return
      end if
    end if
    call v_write_ppm(fname, ok)
  end procedure r_screenshot

  ! ====================================================================== view border (09 §14.1)
  module procedure r_fillbackscreen
    integer(int32) :: x, y, l, t, b, r
    character(len=8) :: nm
    if (r_scaledviewwidth == SCREENWIDTH) return
    if (gamemode == GM_COMMERCIAL) then
      nm = 'GRNROCK'
    else
      nm = 'FLOOR7_2'
    end if
    call v_tileflat(1, w_getnumforname(trim(nm)), 0, 0, SCREENWIDTH, SCREENHEIGHT - 32)
    l = r_viewwindowx; t = r_viewwindowy
    r = l + r_scaledviewwidth - 1; b = t + r_viewheight - 1
    do x = 0, r_scaledviewwidth - 1, 8
      call v_drawpatchname(l + x, t - 8, 1, 'BRDR_T')
    end do
    do x = 0, r_scaledviewwidth - 1, 8
      call v_drawpatchname(l + x, b + 1, 1, 'BRDR_B')
    end do
    do y = 0, r_viewheight - 1, 8
      call v_drawpatchname(l - 8, t + y, 1, 'BRDR_L')
    end do
    do y = 0, r_viewheight - 1, 8
      call v_drawpatchname(r + 1, t + y, 1, 'BRDR_R')
    end do
    call v_drawpatchname(l - 8, t - 8, 1, 'BRDR_TL')
    call v_drawpatchname(r + 1, t - 8, 1, 'BRDR_TR')
    call v_drawpatchname(l - 8, b + 1, 1, 'BRDR_BL')
    call v_drawpatchname(r + 1, b + 1, 1, 'BRDR_BR')
  end procedure r_fillbackscreen

  module procedure r_drawviewborder
    integer(int32) :: top, side, ofs, i
    if (r_scaledviewwidth == SCREENWIDTH) return
    top = ((SCREENHEIGHT - 32) - r_viewheight) / 2
    side = (SCREENWIDTH - r_scaledviewwidth) / 2
    call r_videoerase(0, top * SCREENWIDTH + side)           ! top + left side of the first view row
    ofs = (r_viewheight + top) * SCREENWIDTH - side
    call r_videoerase(ofs, top * SCREENWIDTH + side)          ! bottom + right side of the last view row
    ofs = top * SCREENWIDTH + SCREENWIDTH - side
    side = side * 2
    do i = 1, r_viewheight - 1
      call r_videoerase(ofs, side)
      ofs = ofs + SCREENWIDTH
    end do
  end procedure r_drawviewborder

  module procedure r_videoerase
    integer(int32) :: k, p
    do k = 0, count - 1
      p = ofs + k
      if (p < 0 .or. p >= SCREENWIDTH * SCREENHEIGHT) cycle
      screens(mod(p, SCREENWIDTH), p / SCREENWIDTH, 0) = screens(mod(p, SCREENWIDTH), p / SCREENWIDTH, 1)
    end do
  end procedure r_videoerase

  ! ====================================================================== the frame (09 §13 steps 2-6)
  module procedure r_renderplayerview
    integer(int32) :: mo, i
    if (setsizeneeded .or. .not. tables_ok) call r_executesetviewsize()
    viewpn = pn
    mo = players(pn)%mo
    if (mo <= 0) return
    viewx = mobjs(mo)%x
    viewy = mobjs(mo)%y
    viewangle = mobjs(mo)%angle + viewangleoffset
    extralight = players(pn)%extralight
    viewz = players(pn)%viewz
    viewsin = fsin(viewangle)
    viewcos = fcos(viewangle)
    fixedcolormap = players(pn)%fixedcolormap
    framecount = framecount + 1
    if (.not. allocated(sec_frame)) allocate (sec_frame(0:0))
    if (size(sec_frame) < numsectors + 1) then
      deallocate (sec_frame)
      allocate (sec_frame(0:numsectors))
      sec_frame = 0
    end if
    if (.not. allocated(openings)) allocate (openings(0:FIRSTOPENING + MAXDRAWSEGS * SCREENWIDTH * 3 + 1024))

    ! R_ClearClipSegs
    ss_first(0) = -huge(1); ss_last(0) = -1
    ss_first(1) = r_viewwidth; ss_last(1) = huge(1)
    newend = 2
    ! R_ClearDrawSegs
    ds_p = 0
    ! R_ClearPlanes
    do i = 0, r_viewwidth - 1
      floorclip(i) = r_viewheight
      ceilingclip(i) = -1
    end do
    openings(SCREENHEIGHTARRAY:SCREENHEIGHTARRAY + SCREENWIDTH - 1) = r_viewheight
    openings(NEGONEARRAY:NEGONEARRAY + SCREENWIDTH - 1) = -1
    lastopening = FIRSTOPENING
    lastvisplane = 0
    basexscale = fixeddiv(fcos(viewangle - ANG90), centerxfrac)
    baseyscale = -fixeddiv(fsin(viewangle - ANG90), centerxfrac)
    ! R_ClearSprites
    numvissprites = 0

    if (numnodes == 0) then
      call r_subsector(0)
    else
      call r_renderbspnode(numnodes - 1)
    end if
    ! remembered columns (§15)
    if (lastopening - FIRSTOPENING > MAXOPENINGS) &
      call i_error('R_DrawPlanes: opening overflow (' // itoa(lastopening - FIRSTOPENING) // ')')
    call r_drawplanes()
    call r_drawmasked()
  end procedure r_renderplayerview

  ! ====================================================================== BSP (09 §5.1)
  recursive subroutine r_renderbspnode(bspnum)
    integer(int32), intent(in) :: bspnum
    integer(int32) :: side
    if (iand(bspnum, NF_SUBSECTOR) /= 0) then
      call r_subsector(iand(bspnum, not(NF_SUBSECTOR)))
      return
    end if
    side = r_pointonside(viewx, viewy, nodes(bspnum))
    call r_renderbspnode(nodes(bspnum)%children(side))
    if (r_checkbbox(nodes(bspnum)%bbox(:, ieor(side, 1)))) call r_renderbspnode(nodes(bspnum)%children(ieor(side, 1)))
  end subroutine r_renderbspnode

  logical function r_checkbbox(bspcoord) result(vis)
    integer(int32), intent(in) :: bspcoord(0:3)
    integer(int32), parameter :: checkcoord(0:3, 0:11) = reshape([ &
      3,0,2,1, 3,0,2,0, 3,1,2,0, 0,0,0,0, 2,0,2,1, 0,0,0,0, 3,1,3,0, 0,0,0,0, 2,0,3,1, 2,1,3,1, 2,1,3,0, 0,0,0,0], [4, 12])
    integer(int32) :: boxx, boxy, boxpos, x1, y1, x2, y2, angle1, angle2, span, tspan, sx1, sx2, s
    if (viewx <= bspcoord(BOXLEFT)) then
      boxx = 0
    else if (viewx < bspcoord(BOXRIGHT)) then
      boxx = 1
    else
      boxx = 2
    end if
    if (viewy >= bspcoord(BOXTOP)) then
      boxy = 0
    else if (viewy > bspcoord(BOXBOTTOM)) then
      boxy = 1
    else
      boxy = 2
    end if
    boxpos = shiftl(boxy, 2) + boxx
    vis = .true.
    if (boxpos == 5) return
    x1 = bspcoord(checkcoord(0, boxpos)); y1 = bspcoord(checkcoord(1, boxpos))
    x2 = bspcoord(checkcoord(2, boxpos)); y2 = bspcoord(checkcoord(3, boxpos))
    angle1 = point_to_angle(viewx, viewy, x1, y1) - viewangle
    angle2 = point_to_angle(viewx, viewy, x2, y2) - viewangle
    span = angle1 - angle2
    if (uge(span, ANG180)) return
    tspan = angle1 + clipangle
    if (ugt(tspan, 2 * clipangle)) then
      tspan = tspan - 2 * clipangle
      if (uge(tspan, span)) then
        vis = .false.; return
      end if
      angle1 = clipangle
    end if
    tspan = clipangle - angle2
    if (ugt(tspan, 2 * clipangle)) then
      tspan = tspan - 2 * clipangle
      if (uge(tspan, span)) then
        vis = .false.; return
      end if
      angle2 = -clipangle
    end if
    sx1 = viewangletox(shiftr(angle1 + ANG90, ANGLETOFINESHIFT))
    sx2 = viewangletox(shiftr(angle2 + ANG90, ANGLETOFINESHIFT))
    if (sx1 == sx2) then
      vis = .false.; return
    end if
    sx2 = sx2 - 1
    s = 0
    do while (ss_last(s) < sx2)
      s = s + 1
    end do
    if (sx1 >= ss_first(s) .and. sx2 <= ss_last(s)) vis = .false.
  end function r_checkbbox

  subroutine r_subsector(num)
    integer(int32), intent(in) :: num
    integer(int32) :: i
    if (num < 0 .or. num >= numsubsectors) call i_error('R_Subsector: ss ' // itoa(num) // ' with numss = ' // &
                                                       itoa(numsubsectors))
    frontsector = subsectors(num)%sector
    associate (fs => sectors(frontsector))
      if (fs%floorheight < viewz) then
        floorplane = r_findplane(fs%floorheight, fs%floorpic, fs%lightlevel)
      else
        floorplane = -1
      end if
      if (fs%ceilingheight > viewz .or. fs%ceilingpic == skyflatnum) then
        ceilingplane = r_findplane(fs%ceilingheight, fs%ceilingpic, fs%lightlevel)
      else
        ceilingplane = -1
      end if
    end associate
    call r_addsprites(frontsector)
    do i = subsectors(num)%firstline, subsectors(num)%firstline + subsectors(num)%numlines - 1
      call r_addline(i)
    end do
    if (newend > MAXSEGS) call i_error('R_Subsector: solidsegs overflow')
  end subroutine r_subsector

  subroutine r_addline(seg)
    integer(int32), intent(in) :: seg
    integer(int32) :: angle1, angle2, span, tspan, x1, x2
    curline = seg
    associate (sg => segs(seg))
      angle1 = point_to_angle(viewx, viewy, vertexes(sg%v1)%x, vertexes(sg%v1)%y)
      angle2 = point_to_angle(viewx, viewy, vertexes(sg%v2)%x, vertexes(sg%v2)%y)
      span = angle1 - angle2
      if (uge(span, ANG180)) return
      rw_angle1 = angle1
      angle1 = angle1 - viewangle
      angle2 = angle2 - viewangle
      tspan = angle1 + clipangle
      if (ugt(tspan, 2 * clipangle)) then
        tspan = tspan - 2 * clipangle
        if (uge(tspan, span)) return
        angle1 = clipangle
      end if
      tspan = clipangle - angle2
      if (ugt(tspan, 2 * clipangle)) then
        tspan = tspan - 2 * clipangle
        if (uge(tspan, span)) return
        angle2 = -clipangle
      end if
      x1 = viewangletox(shiftr(angle1 + ANG90, ANGLETOFINESHIFT))
      x2 = viewangletox(shiftr(angle2 + ANG90, ANGLETOFINESHIFT))
      if (x1 == x2) return
      backsector = sg%backsector
      if (backsector < 0) then
        call r_clipsolidwallsegment(x1, x2 - 1)
        return
      end if
      associate (fs => sectors(frontsector), bs => sectors(backsector))
        if (bs%ceilingheight <= fs%floorheight .or. bs%floorheight >= fs%ceilingheight) then
          call r_clipsolidwallsegment(x1, x2 - 1)
          return
        end if
        if (bs%ceilingheight /= fs%ceilingheight .or. bs%floorheight /= fs%floorheight) then
          call r_clippasswallsegment(x1, x2 - 1)
          return
        end if
        if (bs%ceilingpic == fs%ceilingpic .and. bs%floorpic == fs%floorpic .and. bs%lightlevel == fs%lightlevel &
            .and. sides(sg%sidedef)%midtexture == 0) return
        call r_clippasswallsegment(x1, x2 - 1)
      end associate
    end associate
  end subroutine r_addline

  subroutine r_clipsolidwallsegment(first, last)
    integer(int32), intent(in) :: first, last
    integer(int32) :: start, next
    start = 0
    do while (ss_last(start) < first - 1)
      start = start + 1
    end do
    if (first < ss_first(start)) then
      if (last < ss_first(start) - 1) then
        call r_storewallrange(first, last)
        next = newend
        newend = newend + 1
        if (newend > SSMAX) call i_error('R_ClipSolidWallSegment: solidsegs overflow')
        do while (next /= start)
          ss_first(next) = ss_first(next - 1); ss_last(next) = ss_last(next - 1)
          next = next - 1
        end do
        ss_first(next) = first; ss_last(next) = last
        return
      end if
      call r_storewallrange(first, ss_first(start) - 1)
      ss_first(start) = first
    end if
    if (last <= ss_last(start)) return
    next = start
    do while (last >= ss_first(next + 1) - 1)
      call r_storewallrange(ss_last(next) + 1, ss_first(next + 1) - 1)
      next = next + 1
      if (last <= ss_last(next)) then
        ss_last(start) = ss_last(next)
        goto 10
      end if
    end do
    call r_storewallrange(ss_last(next) + 1, last)
    ss_last(start) = last
10  continue
    ! crunch (copies one entry too many: the count stays one higher, §15)
    if (next == start) return
    do
      if (next == newend) exit
      next = next + 1
      start = start + 1
      ss_first(start) = ss_first(next); ss_last(start) = ss_last(next)
    end do
    newend = start + 1
  end subroutine r_clipsolidwallsegment

  subroutine r_clippasswallsegment(first, last)
    integer(int32), intent(in) :: first, last
    integer(int32) :: start
    start = 0
    do while (ss_last(start) < first - 1)
      start = start + 1
    end do
    if (first < ss_first(start)) then
      if (last < ss_first(start) - 1) then
        call r_storewallrange(first, last)
        return
      end if
      call r_storewallrange(first, ss_first(start) - 1)
    end if
    if (last <= ss_last(start)) return
    do while (last >= ss_first(start + 1) - 1)
      call r_storewallrange(ss_last(start) + 1, ss_first(start + 1) - 1)
      start = start + 1
      if (last <= ss_last(start)) return
    end do
    call r_storewallrange(ss_last(start) + 1, last)
  end subroutine r_clippasswallsegment

  ! ====================================================================== planes (09 §6)
  integer(int32) function r_findplane(height0, picnum, lightlevel0) result(p)
    integer(int32), intent(in) :: height0, picnum, lightlevel0
    integer(int32) :: height, lightlevel
    height = height0; lightlevel = lightlevel0
    if (picnum == skyflatnum) then
      height = 0
      lightlevel = 0
    end if
    do p = 0, lastvisplane - 1
      if (height == visplanes(p)%height .and. picnum == visplanes(p)%picnum .and. &
          lightlevel == visplanes(p)%lightlevel) return
    end do
    if (lastvisplane == MAXVISPLANES) call i_error('R_FindPlane: no more visplanes')
    p = lastvisplane
    lastvisplane = lastvisplane + 1
    visplanes(p)%height = height
    visplanes(p)%picnum = picnum
    visplanes(p)%lightlevel = lightlevel
    visplanes(p)%minx = SCREENWIDTH
    visplanes(p)%maxx = -1
    visplanes(p)%top = 255
  end function r_findplane

  integer(int32) function r_checkplane(pl, start, stop) result(p)
    integer(int32), intent(in) :: pl, start, stop
    integer(int32) :: intrl, intrh, unionl, unionh, x
    if (start < visplanes(pl)%minx) then
      intrl = visplanes(pl)%minx; unionl = start
    else
      unionl = visplanes(pl)%minx; intrl = start
    end if
    if (stop > visplanes(pl)%maxx) then
      intrh = visplanes(pl)%maxx; unionh = stop
    else
      unionh = visplanes(pl)%maxx; intrh = stop
    end if
    x = intrl
    do while (x <= intrh)
      if (visplanes(pl)%top(x) /= 255) exit
      x = x + 1
    end do
    if (x > intrh) then
      visplanes(pl)%minx = unionl
      visplanes(pl)%maxx = unionh
      p = pl
      return
    end if
    if (lastvisplane == MAXVISPLANES) call i_error('R_CheckPlane: no more visplanes')
    p = lastvisplane
    lastvisplane = lastvisplane + 1
    visplanes(p)%height = visplanes(pl)%height
    visplanes(p)%picnum = visplanes(pl)%picnum
    visplanes(p)%lightlevel = visplanes(pl)%lightlevel
    visplanes(p)%minx = start
    visplanes(p)%maxx = stop
    visplanes(p)%top = 255
  end function r_checkplane

  subroutine r_drawplanes()
    integer(int32) :: p, x, light, planeheight, angle, stop, sky
    integer(int8), pointer :: src(:), flat(:)
    integer(int32) :: ofs, zl
    do p = 0, lastvisplane - 1
      associate (pl => visplanes(p))
        if (pl%minx > pl%maxx) cycle
        if (pl%picnum == skyflatnum) then
          sky = skytexture
          if (sky < 0 .or. sky >= numtextures) sky = 0
          do x = pl%minx, pl%maxx
            if (pl%top(x) <= pl%bottom(x)) then
              angle = shiftr(viewangle + xtoviewangle(x), 22)
              call getcolumn(sky, angle, src, ofs)
              call draw_column(x, pl%top(x), pl%bottom(x), 0, src, ofs, &
                               pspriteiscale / shiftl(1, r_detailshift), 100 * FRACUNIT)
            end if
          end do
          cycle
        end if
        flat => w_lump(flat_lump(pl%picnum))
        planeheight = iabs32(pl%height - viewz)
        light = clampi(shifta(pl%lightlevel, 4) + extralight, 0, LIGHTLEVELS - 1)
        zl = light
        pl%top(pl%maxx + 1) = 255
        pl%top(pl%minx - 1) = 255
        stop = pl%maxx + 1
        do x = pl%minx, stop
          call r_makespans(x, pl%top(x - 1), pl%bottom(x - 1), pl%top(x), pl%bottom(x))
        end do
      end associate
    end do
  contains
    subroutine r_makespans(x, t1i, b1i, t2i, b2i)
      integer(int32), intent(in) :: x, t1i, b1i, t2i, b2i
      integer(int32) :: t1, b1, t2, b2
      t1 = t1i; b1 = b1i; t2 = t2i; b2 = b2i
      do while (t1 < t2 .and. t1 <= b1)
        call r_mapplane(t1, spanstart(t1), x - 1)
        t1 = t1 + 1
      end do
      do while (b1 > b2 .and. b1 >= t1)
        call r_mapplane(b1, spanstart(b1), x - 1)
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
    end subroutine r_makespans

    subroutine r_mapplane(y, x1, x2)
      integer(int32), intent(in) :: y, x1, x2
      integer(int32) :: distance, xstep, ystep, length, ang, xfrac, yfrac, cmap, idx, pos, step, xx, spot, c, sx, sy
      integer(int32) :: nflat
      if (x2 < x1 .or. x1 < 0 .or. x2 >= r_viewwidth .or. y < 0 .or. y >= r_viewheight) then
        if (x2 < x1) return
        call i_error('R_MapPlane: ' // itoa(x1) // ', ' // itoa(x2) // ' at ' // itoa(y))
      end if
      distance = fixedmul(planeheight, yslope(y))
      xstep = fixedmul(distance, basexscale)
      ystep = fixedmul(distance, baseyscale)
      length = fixedmul(distance, distscale(x1))
      ang = viewangle + xtoviewangle(x1)
      xfrac = viewx + fixedmul(fcos(ang), length)
      yfrac = -viewy - fixedmul(fsin(ang), length)
      if (fixedcolormap /= 0) then
        cmap = fixedcolormap
      else
        idx = shiftr(distance, 20)
        if (idx >= MAXLIGHTZ .or. idx < 0) idx = MAXLIGHTZ - 1
        cmap = zlight(idx, zl)
      end if
      ! decision 16: packed 6.10 + 6.10 steps
      pos = ior(shiftl(iand(shifta(xfrac, 6), 65535), 16), iand(shifta(yfrac, 6), 65535))
      step = ior(shiftl(iand(shifta(xstep, 6), 65535), 16), iand(shifta(ystep, 6), 65535))
      nflat = size(flat)
      sy = r_viewwindowy + y
      if (sy > SCREENHEIGHT - 1) return
      do xx = x1, x2
        spot = ior(shiftr(pos, 26), shiftl(iand(shiftr(pos, 10), 63), 6))
        if (spot < nflat) then
          c = iand(int(flat(spot), int32), 255)
        else
          c = 0
        end if
        sx = r_viewwindowx + shiftl(xx, r_detailshift)
        screens(sx, sy, 0) = colormaps(c, cmap)
        if (r_detailshift == 1) screens(sx + 1, sy, 0) = colormaps(c, cmap)
        pos = pos + step
      end do
    end subroutine r_mapplane
  end subroutine r_drawplanes

  ! ====================================================================== column drawing
  !> R_DrawColumn: rows yl..yh of view column x, pixel src(ofs + ((frac>>16) & 127)), light table cmap
  subroutine draw_column(x, yl, yh, cmap, src, ofs, iscale, texmid)
    integer(int32), intent(in) :: x, yl, yh, cmap, ofs, iscale, texmid
    integer(int8), intent(in) :: src(0:)
    integer(int32) :: frac, y, sx, sy, idx, hi, c
    integer(int8) :: pix
    if (yh < yl) return
    if (x < 0 .or. x >= r_viewwidth .or. yl < 0 .or. yh >= SCREENHEIGHT) &
      call i_error('R_DrawColumn: ' // itoa(yl) // ' to ' // itoa(yh) // ' at ' // itoa(x))
    frac = texmid + (yl - centery) * iscale
    sx = r_viewwindowx + shiftl(x, r_detailshift)
    hi = ubound(src, 1)
    if (ofs >= 0 .and. ofs + 127 <= hi) then
      do y = yl, yh
        sy = r_viewwindowy + y
        if (sy >= SCREENHEIGHT) exit
        idx = iand(shifta(frac, 16), 127)
        c = iand(int(src(ofs + idx), int32), 255)
        pix = colormaps(c, cmap)
        screens(sx, sy, 0) = pix
        if (r_detailshift == 1) screens(sx + 1, sy, 0) = pix
        frac = frac + iscale
      end do
    else
      do y = yl, yh
        sy = r_viewwindowy + y
        if (sy >= SCREENHEIGHT) exit
        idx = ofs + iand(shifta(frac, 16), 127)
        if (idx >= 0 .and. idx <= hi) then
          c = iand(int(src(idx), int32), 255)
        else
          c = 0
        end if
        pix = colormaps(c, cmap)
        screens(sx, sy, 0) = pix
        if (r_detailshift == 1) screens(sx + 1, sy, 0) = pix
        frac = frac + iscale
      end do
    end if
  end subroutine draw_column

  !> R_DrawTranslatedColumn (§12.2): no remainder by 128
  subroutine draw_column_trans(x, yl, yh, cmap, src, ofs, iscale, texmid, trans)
    integer(int32), intent(in) :: x, yl, yh, cmap, ofs, iscale, texmid, trans
    integer(int8), intent(in) :: src(0:)
    integer(int32) :: frac, y, sx, sy, idx, hi, c
    integer(int8) :: pix
    if (yh < yl) return
    if (x < 0 .or. x >= r_viewwidth .or. yl < 0 .or. yh >= SCREENHEIGHT) &
      call i_error('R_DrawColumn: ' // itoa(yl) // ' to ' // itoa(yh) // ' at ' // itoa(x))
    frac = texmid + (yl - centery) * iscale
    sx = r_viewwindowx + shiftl(x, r_detailshift)
    hi = ubound(src, 1)
    do y = yl, yh
      sy = r_viewwindowy + y
      if (sy >= SCREENHEIGHT) exit
      idx = ofs + shifta(frac, 16)
      if (idx >= 0 .and. idx <= hi) then
        c = iand(int(src(idx), int32), 255)
      else
        c = 0
      end if
      c = iand(int(translationtables(c, trans), int32), 255)
      pix = colormaps(c, cmap)
      screens(sx, sy, 0) = pix
      if (r_detailshift == 1) screens(sx + 1, sy, 0) = pix
      frac = frac + iscale
    end do
  end subroutine draw_column_trans

  !> R_DrawFuzzColumn (§12.1, decision 17)
  subroutine draw_column_fuzz(x, yl0, yh0)
    integer(int32), intent(in) :: x, yl0, yh0
    integer(int32) :: yl, yh, y, sx, sy, k, c
    yl = yl0; yh = yh0
    if (yl == 0) yl = 1
    if (yh == r_viewheight - 1) yh = r_viewheight - 2
    if (yh < yl) return
    if (x < 0 .or. x >= r_viewwidth .or. yl < 0 .or. yh >= SCREENHEIGHT) &
      call i_error('R_DrawFuzzColumn: ' // itoa(yl) // ' to ' // itoa(yh) // ' at ' // itoa(x))
    sx = r_viewwindowx + shiftl(x, r_detailshift)
    do y = yl, yh
      sy = r_viewwindowy + y
      if (sy >= SCREENHEIGHT) exit
      do k = 0, r_detailshift
        c = iand(int(screens(sx + k, clampi(sy + fuzzoffset(fuzzpos), 0, SCREENHEIGHT - 1), 0), int32), 255)
        screens(sx + k, sy, 0) = colormaps(c, 6)
      end do
      fuzzpos = fuzzpos + 1
      if (fuzzpos == FUZZTABLE) fuzzpos = 0
    end do
  end subroutine draw_column_fuzz

  !> R_DrawMaskedColumn (§8.3): strips of a column starting at src(p); stops at a strip head 255 or at position
  !> plimit. mode: cmap >= 0 normal or translated (trans > 0), cmap -1 shadow.
  subroutine draw_masked_column(x, src, p0, plimit, spryscale, sprtopscreen, texmid, iscale, cmap, trans, ctop, cbot)
    integer(int32), intent(in) :: x, p0, plimit, spryscale, sprtopscreen, texmid, iscale, cmap, trans, ctop, cbot
    integer(int8), intent(in) :: src(0:)
    integer(int32) :: p, topdelta, length, topscreen, bottomscreen, yl, yh, hi, nstrips
    hi = ubound(src, 1)
    p = p0
    nstrips = 0
    do
      if (p < 0 .or. p > hi .or. p >= plimit) exit
      topdelta = iand(int(src(p), int32), 255)
      if (topdelta == 255) exit
      if (p + 1 <= hi) then
        length = iand(int(src(p + 1), int32), 255)
      else
        length = 0
      end if
      topscreen = sprtopscreen + spryscale * topdelta
      bottomscreen = topscreen + spryscale * length
      yl = shifta(topscreen + FRACUNIT - 1, FRACBITS)
      yh = shifta(bottomscreen - 1, FRACBITS)
      if (yh >= cbot) yh = cbot - 1
      if (yl <= ctop) yl = ctop + 1
      if (yl <= yh) then
        if (cmap < 0) then
          call draw_column_fuzz(x, yl, yh)
        else if (trans > 0) then
          call draw_column_trans(x, yl, yh, cmap, src, p + 3, iscale, texmid - shiftl(topdelta, FRACBITS), trans)
        else
          call draw_column(x, yl, yh, cmap, src, p + 3, iscale, texmid - shiftl(topdelta, FRACBITS))
        end if
      end if
      p = p + length + 4
      nstrips = nstrips + 1
      if (nstrips > 4096) exit
    end do
  end subroutine draw_masked_column

  ! ====================================================================== walls (09 §5.2-5.5)
  integer(int32) function scalefromglobalangle(visangle, normalangle, distance) result(scale)
    integer(int32), intent(in) :: visangle, normalangle, distance
    integer(int32) :: anglea, angleb, sinea, sineb, num, den
    anglea = ANG90 + (visangle - viewangle)
    angleb = ANG90 + (visangle - normalangle)
    sinea = fsin(anglea)
    sineb = fsin(angleb)
    num = shiftl(fixedmul(projection, sineb), r_detailshift)
    den = fixedmul(distance, sinea)
    if (den > shifta(num, FRACBITS)) then
      scale = fixeddiv(num, den)
      if (scale > 64 * FRACUNIT) then
        scale = 64 * FRACUNIT
      else if (scale < 256) then
        scale = 256
      end if
    else
      scale = 64 * FRACUNIT
    end if
  end function scalefromglobalangle

  subroutine r_storewallrange(start, stop)
    integer(int32), intent(in) :: start, stop
    integer(int32) :: sidedef, linedef, rw_normalangle, offsetangle, distangle, hyp, sineval, rw_distance
    integer(int32) :: rw_x, rw_stopx, rw_scale, rw_scalestep, worldtop, worldbottom, worldhigh, worldlow
    integer(int32) :: midtexture, toptexture, bottomtexture, vtop
    logical :: maskedtexture, markfloor, markceiling, segtextured
    integer(int32) :: rw_midtexturemid, rw_toptexturemid, rw_bottomtexturemid, rw_offset, rw_centerangle
    integer(int32) :: lightnum, topstep, topfrac, bottomstep, bottomfrac, pixhigh, pixhighstep, pixlow, pixlowstep
    integer(int32) :: maskedcol, yl, yh, top, bottom, mid, texturecolumn, idx, cmap, iscale, angle, ofs, n
    integer(int8), pointer :: src(:)
    type(drawseg_t), pointer :: ds

    if (ds_p == MAXDRAWSEGS) return
    if (start >= r_viewwidth .or. start > stop) call i_error('Bad R_RenderWallRange: ' // itoa(start) // ' to ' // itoa(stop))
    ds => drawsegs(ds_p)
    sidedef = segs(curline)%sidedef
    linedef = segs(curline)%linedef
    lines(linedef)%flags = ior(lines(linedef)%flags, ML_MAPPED)

    rw_normalangle = segs(curline)%angle + ANG90
    offsetangle = iabs32(rw_normalangle - rw_angle1)
    if (ugt(offsetangle, ANG90)) offsetangle = ANG90
    distangle = ANG90 - offsetangle
    hyp = point_to_dist(viewx, viewy, vertexes(segs(curline)%v1)%x, vertexes(segs(curline)%v1)%y)
    sineval = fsin(distangle)
    rw_distance = fixedmul(hyp, sineval)

    rw_x = start
    ds%x1 = start
    ds%x2 = stop
    ds%curline = curline
    rw_stopx = stop + 1

    rw_scale = scalefromglobalangle(viewangle + xtoviewangle(start), rw_normalangle, rw_distance)
    ds%scale1 = rw_scale
    if (stop > start) then
      ds%scale2 = scalefromglobalangle(viewangle + xtoviewangle(stop), rw_normalangle, rw_distance)
      rw_scalestep = (ds%scale2 - rw_scale) / (stop - start)
    else
      ds%scale2 = ds%scale1
      rw_scalestep = 0
    end if
    ds%scalestep = rw_scalestep

    associate (fs => sectors(frontsector), sd => sides(sidedef), ld => lines(linedef))
    worldtop = fs%ceilingheight - viewz
    worldbottom = fs%floorheight - viewz
    midtexture = 0; toptexture = 0; bottomtexture = 0
    maskedtexture = .false.
    ds%maskedtexturecol = NOCLIP
    rw_midtexturemid = 0; rw_toptexturemid = 0; rw_bottomtexturemid = 0
    worldhigh = 0; worldlow = 0
    pixhigh = 0; pixhighstep = 0; pixlow = 0; pixlowstep = 0
    maskedcol = NOCLIP

    if (backsector < 0) then
      midtexture = textrans(sd%midtexture)
      markfloor = .true.
      markceiling = .true.
      if (iand(ld%flags, ML_DONTPEGBOTTOM) /= 0) then
        vtop = fs%floorheight + texheight(sd%midtexture)
        rw_midtexturemid = vtop - viewz
      else
        rw_midtexturemid = worldtop
      end if
      rw_midtexturemid = rw_midtexturemid + sd%rowoffset
      ds%silhouette = SIL_BOTTOM + SIL_TOP
      ds%sprtopclip = SCREENHEIGHTARRAY
      ds%sprbottomclip = NEGONEARRAY
      ds%bsilheight = MAXINT
      ds%tsilheight = MININT
    else
      associate (bs => sectors(backsector))
      ds%sprtopclip = NOCLIP
      ds%sprbottomclip = NOCLIP
      ds%silhouette = 0
      ds%bsilheight = 0
      ds%tsilheight = 0
      if (fs%floorheight > bs%floorheight) then
        ds%silhouette = SIL_BOTTOM
        ds%bsilheight = fs%floorheight
      else if (bs%floorheight > viewz) then
        ds%silhouette = SIL_BOTTOM
        ds%bsilheight = MAXINT
      end if
      if (fs%ceilingheight < bs%ceilingheight) then
        ds%silhouette = ior(ds%silhouette, SIL_TOP)
        ds%tsilheight = fs%ceilingheight
      else if (bs%ceilingheight < viewz) then
        ds%silhouette = ior(ds%silhouette, SIL_TOP)
        ds%tsilheight = MININT
      end if
      if (bs%ceilingheight <= fs%floorheight) then
        ds%sprbottomclip = NEGONEARRAY
        ds%bsilheight = MAXINT
        ds%silhouette = ior(ds%silhouette, SIL_BOTTOM)
      end if
      if (bs%floorheight >= fs%ceilingheight) then
        ds%sprtopclip = SCREENHEIGHTARRAY
        ds%tsilheight = MININT
        ds%silhouette = ior(ds%silhouette, SIL_TOP)
      end if
      worldhigh = bs%ceilingheight - viewz
      worldlow = bs%floorheight - viewz
      if (fs%ceilingpic == skyflatnum .and. bs%ceilingpic == skyflatnum) worldtop = worldhigh
      markfloor = worldlow /= worldbottom .or. bs%floorpic /= fs%floorpic .or. bs%lightlevel /= fs%lightlevel
      markceiling = worldhigh /= worldtop .or. bs%ceilingpic /= fs%ceilingpic .or. bs%lightlevel /= fs%lightlevel
      if (bs%ceilingheight <= fs%floorheight .or. bs%floorheight >= fs%ceilingheight) then
        markceiling = .true.
        markfloor = .true.
      end if
      if (worldhigh < worldtop) then
        toptexture = textrans(sd%toptexture)
        if (iand(ld%flags, ML_DONTPEGTOP) /= 0) then
          rw_toptexturemid = worldtop
        else
          vtop = bs%ceilingheight + texheight(sd%toptexture)
          rw_toptexturemid = vtop - viewz
        end if
      end if
      if (worldlow > worldbottom) then
        bottomtexture = textrans(sd%bottomtexture)
        if (iand(ld%flags, ML_DONTPEGBOTTOM) /= 0) then
          rw_bottomtexturemid = worldtop
        else
          rw_bottomtexturemid = worldlow
        end if
      end if
      rw_toptexturemid = rw_toptexturemid + sd%rowoffset
      rw_bottomtexturemid = rw_bottomtexturemid + sd%rowoffset
      if (sd%midtexture /= 0) then
        maskedtexture = .true.
        maskedcol = lastopening - rw_x
        ds%maskedtexturecol = maskedcol
        lastopening = lastopening + rw_stopx - rw_x
      end if
      end associate
    end if

    segtextured = midtexture /= 0 .or. toptexture /= 0 .or. bottomtexture /= 0 .or. maskedtexture
    rw_offset = 0; rw_centerangle = 0; lightnum = 0
    if (segtextured) then
      offsetangle = rw_normalangle - rw_angle1
      if (ugt(offsetangle, ANG180)) offsetangle = -offsetangle
      if (ugt(offsetangle, ANG90)) offsetangle = ANG90
      sineval = fsin(offsetangle)
      rw_offset = fixedmul(hyp, sineval)
      if (ult(rw_normalangle - rw_angle1, ANG180)) rw_offset = -rw_offset
      rw_offset = rw_offset + sd%textureoffset + segs(curline)%offset
      rw_centerangle = ANG90 + viewangle - rw_normalangle
      lightnum = shifta(fs%lightlevel, 4) + extralight
      if (vertexes(segs(curline)%v1)%y == vertexes(segs(curline)%v2)%y) then
        lightnum = lightnum - 1
      else if (vertexes(segs(curline)%v1)%x == vertexes(segs(curline)%v2)%x) then
        lightnum = lightnum + 1
      end if
      lightnum = clampi(lightnum, 0, LIGHTLEVELS - 1)
    end if

    if (fs%floorheight >= viewz) markfloor = .false.
    if (fs%ceilingheight <= viewz .and. fs%ceilingpic /= skyflatnum) markceiling = .false.
    end associate

    worldtop = shifta(worldtop, 4)
    worldbottom = shifta(worldbottom, 4)
    topstep = -fixedmul(rw_scalestep, worldtop)
    topfrac = shifta(centeryfrac, 4) - fixedmul(worldtop, rw_scale)
    bottomstep = -fixedmul(rw_scalestep, worldbottom)
    bottomfrac = shifta(centeryfrac, 4) - fixedmul(worldbottom, rw_scale)
    if (backsector >= 0) then
      worldhigh = shifta(worldhigh, 4)
      worldlow = shifta(worldlow, 4)
      if (worldhigh < worldtop) then
        pixhigh = shifta(centeryfrac, 4) - fixedmul(worldhigh, rw_scale)
        pixhighstep = -fixedmul(rw_scalestep, worldhigh)
      end if
      if (worldlow > worldbottom) then
        pixlow = shifta(centeryfrac, 4) - fixedmul(worldlow, rw_scale)
        pixlowstep = -fixedmul(rw_scalestep, worldlow)
      end if
    end if

    if (markceiling .and. ceilingplane >= 0) ceilingplane = r_checkplane(ceilingplane, rw_x, rw_stopx - 1)
    if (markfloor .and. floorplane >= 0) floorplane = r_checkplane(floorplane, rw_x, rw_stopx - 1)
    if (ceilingplane < 0) markceiling = .false.
    if (floorplane < 0) markfloor = .false.

    ! ---- R_RenderSegLoop
    texturecolumn = 0; cmap = 0; iscale = 0
    do while (rw_x < rw_stopx)
      yl = shifta(topfrac + 4095, 12)
      if (yl < ceilingclip(rw_x) + 1) yl = ceilingclip(rw_x) + 1
      if (markceiling) then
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
      if (markfloor) then
        top = yh + 1
        bottom = floorclip(rw_x) - 1
        if (top <= ceilingclip(rw_x)) top = ceilingclip(rw_x) + 1
        if (top <= bottom) then
          visplanes(floorplane)%top(rw_x) = iand(top, 255)
          visplanes(floorplane)%bottom(rw_x) = iand(bottom, 255)
        end if
      end if
      if (segtextured) then
        angle = shiftr(rw_centerangle + xtoviewangle(rw_x), ANGLETOFINESHIFT)
        texturecolumn = rw_offset - fixedmul(finetangent_x(angle), rw_distance)
        texturecolumn = shifta(texturecolumn, FRACBITS)
        if (fixedcolormap /= 0) then
          cmap = fixedcolormap
        else
          idx = shiftr(rw_scale, 12)
          if (idx >= MAXLIGHTSCALE .or. idx < 0) idx = MAXLIGHTSCALE - 1
          cmap = scalelight(idx, lightnum)
        end if
        iscale = udiv(-1, rw_scale)
      end if
      if (midtexture /= 0) then
        call getcolumn(midtexture, texturecolumn, src, ofs)
        call draw_column(rw_x, yl, yh, cmap, src, ofs, iscale, rw_midtexturemid)
        ceilingclip(rw_x) = r_viewheight
        floorclip(rw_x) = -1
      else
        if (toptexture /= 0) then
          mid = shifta(pixhigh, 12)
          pixhigh = pixhigh + pixhighstep
          if (mid >= floorclip(rw_x)) mid = floorclip(rw_x) - 1
          if (mid >= yl) then
            call getcolumn(toptexture, texturecolumn, src, ofs)
            call draw_column(rw_x, yl, mid, cmap, src, ofs, iscale, rw_toptexturemid)
            ceilingclip(rw_x) = wrap16(mid)
          else
            ceilingclip(rw_x) = wrap16(yl - 1)
          end if
        else if (markceiling) then
          ceilingclip(rw_x) = wrap16(yl - 1)
        end if
        if (bottomtexture /= 0) then
          mid = shifta(pixlow + 4095, 12)
          pixlow = pixlow + pixlowstep
          if (mid <= ceilingclip(rw_x)) mid = ceilingclip(rw_x) + 1
          if (mid <= yh) then
            call getcolumn(bottomtexture, texturecolumn, src, ofs)
            call draw_column(rw_x, mid, yh, cmap, src, ofs, iscale, rw_bottomtexturemid)
            floorclip(rw_x) = wrap16(mid)
          else
            floorclip(rw_x) = wrap16(yh + 1)
          end if
        else if (markfloor) then
          floorclip(rw_x) = wrap16(yh + 1)
        end if
        if (maskedtexture) openings(maskedcol + rw_x) = wrap16(texturecolumn)
      end if
      rw_scale = rw_scale + rw_scalestep
      topfrac = topfrac + topstep
      bottomfrac = bottomfrac + bottomstep
      rw_x = rw_x + 1
    end do

    ! save sprite clipping info
    n = rw_stopx - start
    if ((iand(ds%silhouette, SIL_TOP) /= 0 .or. maskedtexture) .and. ds%sprtopclip == NOCLIP) then
      openings(lastopening:lastopening + n - 1) = ceilingclip(start:stop)
      ds%sprtopclip = lastopening - start
      lastopening = lastopening + n
    end if
    if ((iand(ds%silhouette, SIL_BOTTOM) /= 0 .or. maskedtexture) .and. ds%sprbottomclip == NOCLIP) then
      openings(lastopening:lastopening + n - 1) = floorclip(start:stop)
      ds%sprbottomclip = lastopening - start
      lastopening = lastopening + n
    end if
    if (maskedtexture .and. iand(ds%silhouette, SIL_TOP) == 0) then
      ds%silhouette = ior(ds%silhouette, SIL_TOP)
      ds%tsilheight = MININT
    end if
    if (maskedtexture .and. iand(ds%silhouette, SIL_BOTTOM) == 0) then
      ds%silhouette = ior(ds%silhouette, SIL_BOTTOM)
      ds%bsilheight = MAXINT
    end if
    ds_p = ds_p + 1
  end subroutine r_storewallrange

  ! ====================================================================== objects (09 §8)
  subroutine r_addsprites(sec)
    integer(int32), intent(in) :: sec
    integer(int32) :: th, n
    if (sec_frame(sec) == framecount) return
    sec_frame(sec) = framecount
    spritelightnum = clampi(shifta(sectors(sec)%lightlevel, 4) + extralight, 0, LIGHTLEVELS - 1)
    th = sectors(sec)%thinglist
    n = 0
    do while (th > 0)
      call r_projectsprite(th)
      th = mobjs(th)%snext
      n = n + 1
      if (n > size(mobjs)) exit
    end do
  end subroutine r_addsprites

  subroutine r_projectsprite(th)
    integer(int32), intent(in) :: th
    integer(int32) :: tr_x, tr_y, gxt, gyt, tz, xscale, tx, rot, lump, x1, x2, iscale, idx, fr, width, ang
    logical :: flip
    integer(int8), pointer :: p(:)
    type(vissprite_t), pointer :: vis
    type(vissprite_t), target, save :: overflow
    associate (mo => mobjs(th))
      tr_x = mo%x - viewx
      tr_y = mo%y - viewy
      gxt = fixedmul(tr_x, viewcos)
      gyt = -fixedmul(tr_y, viewsin)
      tz = gxt - gyt
      if (tz < 4 * FRACUNIT) return
      xscale = fixeddiv(projection, tz)
      gxt = -fixedmul(tr_x, viewsin)
      gyt = fixedmul(tr_y, viewcos)
      tx = -(gyt + gxt)
      if (iabs32(tx) > shiftl(tz, 2)) return
      if (mo%sprite < 0 .or. mo%sprite >= NUMSPRITES) call i_error('R_ProjectSprite: invalid sprite number ' // itoa(mo%sprite))
      fr = iand(mo%frame, 32767)
      if (fr >= sprites(mo%sprite)%numframes) &
        call i_error('R_ProjectSprite: invalid sprite frame ' // itoa(mo%sprite) // ' : ' // itoa(mo%frame))
      associate (sf => sprites(mo%sprite)%frames(fr))
        if (sf%rotate == 1) then
          ang = point_to_angle(viewx, viewy, mo%x, mo%y)
          rot = shiftr(ang - mo%angle + int(z'90000000', int32), 29)
          lump = sf%lump(rot)
          flip = sf%flip(rot)
        else
          lump = sf%lump(0)
          flip = sf%flip(0)
        end if
      end associate
      if (lump < 0) call i_error('R_ProjectSprite: invalid sprite frame ' // itoa(mo%sprite) // ' : ' // itoa(mo%frame))
      p => w_lump(lump)
      width = shiftl(rd_s16(p, 0), FRACBITS)
      tx = tx - shiftl(rd_s16(p, 4), FRACBITS)
      x1 = shifta(centerxfrac + fixedmul(tx, xscale), FRACBITS)
      if (x1 > r_viewwidth) return
      tx = tx + width
      x2 = shifta(centerxfrac + fixedmul(tx, xscale), FRACBITS) - 1
      if (x2 < 0) return
      if (numvissprites >= MAXVISSPRITES) then
        vis => overflow
      else
        vis => vissprites(numvissprites)
      end if
      numvissprites = numvissprites + 1
      vis%mobjflags = mo%flags
      vis%scale = shiftl(xscale, r_detailshift)
      vis%gx = mo%x
      vis%gy = mo%y
      vis%gz = mo%z
      vis%gzt = mo%z + shiftl(rd_s16(p, 6), FRACBITS)
      vis%texturemid = vis%gzt - viewz
      vis%x1 = max(x1, 0)
      vis%x2 = min(x2, r_viewwidth - 1)
      iscale = fixeddiv(FRACUNIT, xscale)
      if (flip) then
        vis%startfrac = width - 1
        vis%xiscale = -iscale
      else
        vis%startfrac = 0
        vis%xiscale = iscale
      end if
      if (vis%x1 > x1) vis%startfrac = vis%startfrac + vis%xiscale * (vis%x1 - x1)
      vis%patch = lump
      if (iand(mo%flags, MF_SHADOWED) /= 0) then
        vis%colormap = -1
      else if (fixedcolormap /= 0) then
        vis%colormap = fixedcolormap
      else if (iand(mo%frame, 32768) /= 0) then
        vis%colormap = 0
      else
        idx = shifta(xscale, 12 - r_detailshift)
        if (idx >= MAXLIGHTSCALE) idx = MAXLIGHTSCALE - 1
        if (idx < 0) idx = 0
        vis%colormap = scalelight(idx, spritelightnum)
      end if
    end associate
  end subroutine r_projectsprite

  !> R_DrawVisSprite with the column limits ctop/cbot (per view column)
  subroutine r_drawvissprite(vis, ctop, cbot)
    type(vissprite_t), intent(in) :: vis
    integer(int32), intent(in) :: ctop(0:), cbot(0:)
    integer(int8), pointer :: fd(:)
    integer(int32) :: base, width, trans, iscale, spryscale, sprtopscreen, frac, x, col, colofs, cmap
    fd => w_filedata(vis%patch)
    base = lumpinfo(vis%patch)%filepos
    width = rd_s16(fd, base)
    cmap = vis%colormap
    trans = 0
    if (cmap >= 0) trans = shiftr(iand(vis%mobjflags, MF_COLOR), MF_TRANSSHIFT)
    iscale = shifta(iabs32(vis%xiscale), r_detailshift)
    spryscale = vis%scale
    sprtopscreen = centeryfrac - fixedmul(vis%texturemid, spryscale)
    frac = vis%startfrac
    do x = vis%x1, vis%x2
      col = shifta(frac, FRACBITS)
      if (col < 0 .or. col >= width) call i_error('R_DrawSpriteRange: bad texturecolumn')
      colofs = rd_s32(fd, base + 8 + 4 * col)
      call draw_masked_column(x, fd, base + colofs, huge(1), spryscale, sprtopscreen, vis%texturemid, iscale, &
                              cmap, trans, ctop(x), cbot(x))
      frac = frac + vis%xiscale
    end do
  end subroutine r_drawvissprite

  !> R_DrawSprite (§9.2)
  subroutine r_drawsprite(vis)
    type(vissprite_t), intent(in) :: vis
    integer(int32) :: clipbot(0:SCREENWIDTH-1), cliptop(0:SCREENWIDTH-1)
    integer(int32) :: d, r1, r2, lowscale, scale, sil, x
    clipbot(vis%x1:vis%x2) = -2
    cliptop(vis%x1:vis%x2) = -2
    do d = ds_p - 1, 0, -1
      associate (ds => drawsegs(d))
        if (ds%x1 > vis%x2 .or. ds%x2 < vis%x1 .or. (ds%silhouette == 0 .and. ds%maskedtexturecol == NOCLIP)) cycle
        r1 = max(ds%x1, vis%x1)
        r2 = min(ds%x2, vis%x2)
        if (ds%scale1 > ds%scale2) then
          lowscale = ds%scale2; scale = ds%scale1
        else
          lowscale = ds%scale1; scale = ds%scale2
        end if
        if (scale < vis%scale .or. (lowscale < vis%scale .and. segside(vis%gx, vis%gy, ds%curline) == 0)) then
          if (ds%maskedtexturecol /= NOCLIP) call r_rendermaskedsegrange(d, r1, r2)
          cycle
        end if
        sil = ds%silhouette
        if (vis%gz >= ds%bsilheight) sil = iand(sil, not(SIL_BOTTOM))
        if (vis%gzt <= ds%tsilheight) sil = iand(sil, not(SIL_TOP))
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
    do x = vis%x1, vis%x2
      if (clipbot(x) == -2) clipbot(x) = r_viewheight
      if (cliptop(x) == -2) cliptop(x) = -1
    end do
    call r_drawvissprite(vis, cliptop, clipbot)
  end subroutine r_drawsprite

  integer(int32) function segside(x, y, seg)
    integer(int32), intent(in) :: x, y, seg
    integer(int32) :: lx, ly
    lx = vertexes(segs(seg)%v1)%x
    ly = vertexes(segs(seg)%v1)%y
    segside = pointonside_l(x, y, lx, ly, vertexes(segs(seg)%v2)%x - lx, vertexes(segs(seg)%v2)%y - ly)
  end function segside

  !> R_RenderMaskedSegRange (§10)
  subroutine r_rendermaskedsegrange(d, x1, x2)
    integer(int32), intent(in) :: d, x1, x2
    integer(int32) :: seg, fs, bs, texnum, lightnum, spryscale, texmid, x, idx, cmap, sprtopscreen, iscale, col, ofs
    integer(int32) :: plimit, p0
    integer(int8), pointer :: src(:)
    associate (ds => drawsegs(d))
      seg = ds%curline
      fs = segs(seg)%frontsector
      bs = segs(seg)%backsector
      if (bs < 0) bs = numsectors
      texnum = textrans(sides(segs(seg)%sidedef)%midtexture)
      lightnum = shifta(sectors(fs)%lightlevel, 4) + extralight
      if (vertexes(segs(seg)%v1)%y == vertexes(segs(seg)%v2)%y) then
        lightnum = lightnum - 1
      else if (vertexes(segs(seg)%v1)%x == vertexes(segs(seg)%v2)%x) then
        lightnum = lightnum + 1
      end if
      lightnum = clampi(lightnum, 0, LIGHTLEVELS - 1)
      spryscale = ds%scale1 + (x1 - ds%x1) * ds%scalestep
      if (iand(lines(segs(seg)%linedef)%flags, ML_DONTPEGBOTTOM) /= 0) then
        texmid = max(sectors(fs)%floorheight, sectors(bs)%floorheight)
        texmid = texmid + texheight(texnum) - viewz
      else
        texmid = min(sectors(fs)%ceilingheight, sectors(bs)%ceilingheight)
        texmid = texmid - viewz
      end if
      texmid = texmid + sides(segs(seg)%sidedef)%rowoffset
      cmap = fixedcolormap
      do x = x1, x2
        if (openings(ds%maskedtexturecol + x) /= 32767) then
          if (fixedcolormap == 0) then
            idx = shiftr(spryscale, 12)
            if (idx >= MAXLIGHTSCALE .or. idx < 0) idx = MAXLIGHTSCALE - 1
            cmap = scalelight(idx, lightnum)
          end if
          sprtopscreen = centeryfrac - fixedmul(texmid, spryscale)
          iscale = udiv(-1, spryscale)
          col = openings(ds%maskedtexturecol + x)
          call getcolumn(texnum, col, src, ofs)
          p0 = ofs - 3
          plimit = huge(1)
          if (textures(texnum)%columnlump(iand(col, textures(texnum)%widthmask)) < 0) then
            ! put together: read as strips; nothing for the first one, stop at the end of the columns
            plimit = textures(texnum)%compositesize
            if (ofs == 0) p0 = -1
          end if
          if (p0 >= 0) call draw_masked_column(x, src, p0, plimit, spryscale, sprtopscreen, texmid, iscale, cmap, 0, &
                                                openings(ds%sprtopclip + x), openings(ds%sprbottomclip + x))
          openings(ds%maskedtexturecol + x) = 32767
        end if
        spryscale = spryscale + ds%scalestep
      end do
    end associate
  end subroutine r_rendermaskedsegrange

  !> R_DrawMasked: sorted objects, remaining walls with holes, weapon (§13 steps 4-6)
  subroutine r_drawmasked()
    integer(int32) :: n, i, j, order(0:MAXVISSPRITES-1), k, d
    n = min(numvissprites, MAXVISSPRITES)
    ! stable sort by scale, smallest first
    do i = 0, n - 1
      order(i) = i
    end do
    do i = 1, n - 1
      k = order(i)
      j = i - 1
      do while (j >= 0)
        if (vissprites(order(j))%scale <= vissprites(k)%scale) exit
        order(j + 1) = order(j)
        j = j - 1
      end do
      order(j + 1) = k
    end do
    do i = 0, n - 1
      call r_drawsprite(vissprites(order(i)))
    end do
    do d = ds_p - 1, 0, -1
      if (drawsegs(d)%maskedtexturecol /= NOCLIP) call r_rendermaskedsegrange(d, drawsegs(d)%x1, drawsegs(d)%x2)
    end do
    if (viewangleoffset == 0) call r_drawplayersprites()
  end subroutine r_drawmasked

  ! ====================================================================== weapon (09 §11)
  subroutine r_drawplayersprites()
    integer(int32) :: mo, i, lightnum
    integer(int32) :: ctop(0:SCREENWIDTH-1), cbot(0:SCREENWIDTH-1)
    mo = players(viewpn)%mo
    lightnum = shifta(sectors(subsectors(mobjs(mo)%subsector)%sector)%lightlevel, 4) + extralight
    spritelightnum = clampi(lightnum, 0, LIGHTLEVELS - 1)
    ctop = -1
    cbot = r_viewheight
    do i = 0, NUMPSPRITES - 1
      if (players(viewpn)%psprites(i)%state /= 0) call r_drawpsprite(players(viewpn)%psprites(i), ctop, cbot)
    end do
  end subroutine r_drawplayersprites

  subroutine r_drawpsprite(psp, ctop, cbot)
    type(pspdef_t), intent(in) :: psp
    integer(int32), intent(in) :: ctop(0:), cbot(0:)
    integer(int32) :: st, spr, fr, lump, tx, x1, x2, width, inv
    logical :: flip
    integer(int8), pointer :: p(:)
    type(vissprite_t) :: vis
    st = psp%state
    spr = states(st)%sprite
    fr = iand(states(st)%frame, 32767)
    if (spr < 0 .or. spr >= NUMSPRITES) call i_error('R_ProjectSprite: invalid sprite number ' // itoa(spr))
    if (fr >= sprites(spr)%numframes) call i_error('R_ProjectSprite: invalid sprite frame ' // itoa(spr) // ' : ' // itoa(fr))
    lump = sprites(spr)%frames(fr)%lump(0)
    flip = sprites(spr)%frames(fr)%flip(0)
    if (lump < 0) call i_error('R_ProjectSprite: invalid sprite frame ' // itoa(spr) // ' : ' // itoa(fr))
    p => w_lump(lump)
    width = shiftl(rd_s16(p, 0), FRACBITS)
    tx = psp%sx - 160 * FRACUNIT
    tx = tx - shiftl(rd_s16(p, 4), FRACBITS)
    x1 = shifta(centerxfrac + fixedmul(tx, pspritescale), FRACBITS)
    if (x1 > r_viewwidth) return
    tx = tx + width
    x2 = shifta(centerxfrac + fixedmul(tx, pspritescale), FRACBITS) - 1
    if (x2 < 0) return
    vis%mobjflags = 0
    vis%texturemid = 100 * FRACUNIT + FRACUNIT / 2 - (psp%sy - shiftl(rd_s16(p, 6), FRACBITS))
    vis%x1 = max(x1, 0)
    vis%x2 = min(x2, r_viewwidth - 1)
    vis%scale = shiftl(pspritescale, r_detailshift)
    if (flip) then
      vis%xiscale = -pspriteiscale
      vis%startfrac = width - 1
    else
      vis%xiscale = pspriteiscale
      vis%startfrac = 0
    end if
    if (vis%x1 > x1) vis%startfrac = vis%startfrac + vis%xiscale * (vis%x1 - x1)
    vis%patch = lump
    inv = players(viewpn)%powers(PW_INVISIBILITY)
    if (inv > 4 * 32 .or. iand(inv, 8) /= 0) then
      vis%colormap = -1
    else if (fixedcolormap /= 0) then
      vis%colormap = fixedcolormap
    else if (iand(states(st)%frame, 32768) /= 0) then
      vis%colormap = 0
    else
      vis%colormap = scalelight(MAXLIGHTSCALE - 1, spritelightnum)
    end if
    call r_drawvissprite(vis, ctop, cbot)
  end subroutine r_drawpsprite
end submodule r_main
