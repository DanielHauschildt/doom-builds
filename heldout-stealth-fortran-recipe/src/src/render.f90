! The 3D picture (chapter 09) and the picture data it needs (chapter 03 §4).
! Structure: texture/sprite/colormap setup (r_data.inc), view size and tables,
! the walk through the split tree and wall clipping (r_bsp.inc), wall stretches (r_segs.inc),
! floors/ceilings/sky (r_plane.inc), objects, walls with holes and the weapon (r_things.inc),
! and the column/span drawers (r_draw.inc).
module render
  use iso_fortran_env, only: int8, int16, int32, int64
  use doomdata
  use wad
  use rdata
  implicit none
  private
  public :: R_Init, R_SetViewSize, R_ExecuteSetViewSize, R_RenderPlayerView
  public :: spriteframe_t, spritedef_t, sprdefs

  type spriteframe_t
    logical :: rotate = .false.
    integer :: lump(0:7) = -1          ! absolute lump number
    logical :: flip(0:7) = .false.
  end type
  type spritedef_t
    integer :: numframes = 0
    type(spriteframe_t), allocatable :: frames(:)   ! (0:numframes-1)
  end type
  type(spritedef_t), allocatable :: sprdefs(:)       ! (0:NUMSPRITES-1)

  ! ---- limits (§15) ----
  integer, parameter :: MAXDRAWSEGS = 256, MAXVISSPRITES = 128, MAXVISPLANES = 128, MAXOPENINGS = 20480
  integer, parameter :: NSOLID = 8192
  integer, parameter :: SIL_BOTTOM = 1, SIL_TOP = 2
  integer, parameter :: NOCLIP = -1000000          ! "no clip array" marker
  ! openings: [0,320) = view height, [320,640) = -1, remembered columns from 640 on
  integer, parameter :: OP_SCREENH = 0, OP_NEGONE = 320, OP_START = 640
  integer, parameter :: OP_SIZE = OP_START + MAXDRAWSEGS * 320 * 3 + 1024
  integer, parameter :: WADPAD = 70000
  integer, parameter :: BIGPOS = 2147483647

  ! ---- textures ----
  integer, allocatable :: tex_widthmask(:), tex_colbase(:), tex_compstart(:), tex_compend(:)
  integer, allocatable :: tex_colpos(:)     ! >=0: position in wadbytes; <0: -(position in texcomp)-1
  integer(int8), allocatable :: texcomp(:)
  integer :: tanx(0:8191)                   ! tangent table followed by the sine table (ch02 §4)
  integer(int8) :: cmaps(0:255, 0:33)
  integer :: trans(0:255, 0:3)
  integer :: zlight(0:127, 0:15)
  integer :: scalelight(0:47, 0:15)

  ! ---- view size ----
  integer :: setblocks = 9, setdetail = 0
  logical :: viewinit = .false.
  integer :: viewwidth = 288, vheight = 144, dshift = 0, vscaled = 288
  integer :: centerx = 144, centery = 72, centerxfrac = 0, centeryfrac = 0, projection = 0
  integer :: viewangletox(0:4095), xtoviewangle(0:320)
  integer :: clipangle = 0
  integer :: yslope(0:199), distscale(0:319)
  integer :: pspritescale = 0, pspriteiscale = 0
  integer :: columnofs(0:319), ylookup(0:199)

  ! ---- frame ----
  integer :: viewsin = 0, viewcos = 0, extralight = 0, fixedcm = -1
  integer :: framecount = 0
  integer, allocatable :: secframe(:)

  ! ---- clipping of walls ----
  integer :: ss_first(0:NSOLID), ss_last(0:NSOLID)
  integer :: newend = 2
  integer :: curline = 0, frontsector = 0, backsector = -1, rw_angle1 = 0

  ! ---- drawsegs (stretches) ----
  integer :: ndrawsegs = 0
  integer :: ds_x1(0:MAXDRAWSEGS-1), ds_x2(0:MAXDRAWSEGS-1), ds_seg(0:MAXDRAWSEGS-1)
  integer :: ds_scale1(0:MAXDRAWSEGS-1), ds_scale2(0:MAXDRAWSEGS-1), ds_scalestep(0:MAXDRAWSEGS-1)
  integer :: ds_sil(0:MAXDRAWSEGS-1), ds_bsil(0:MAXDRAWSEGS-1), ds_tsil(0:MAXDRAWSEGS-1)
  integer :: ds_top(0:MAXDRAWSEGS-1), ds_bot(0:MAXDRAWSEGS-1), ds_mask(0:MAXDRAWSEGS-1)
  integer :: openings(0:OP_SIZE-1)
  integer :: lastopening = OP_START
  integer :: ceilingclip(0:319), floorclip(0:319)

  ! ---- surfaces ----
  integer :: nplanes = 0
  integer :: pl_height(0:MAXVISPLANES-1), pl_pic(0:MAXVISPLANES-1), pl_light(0:MAXVISPLANES-1)
  integer :: pl_minx(0:MAXVISPLANES-1), pl_maxx(0:MAXVISPLANES-1)
  integer :: pl_top(-1:320, 0:MAXVISPLANES-1), pl_bot(-1:320, 0:MAXVISPLANES-1)
  integer :: floorplane = -1, ceilingplane = -1
  integer :: spanstart(0:255)
  integer :: basexscale = 0, baseyscale = 0
  integer :: cachedheight(0:199), cacheddist(0:199), cachedxstep(0:199), cachedystep(0:199)

  ! ---- objects ----
  integer :: nvis = 0
  integer :: vs_x1(0:MAXVISSPRITES-1), vs_x2(0:MAXVISSPRITES-1), vs_gx(0:MAXVISSPRITES-1), vs_gy(0:MAXVISSPRITES-1)
  integer :: vs_gz(0:MAXVISSPRITES-1), vs_gzt(0:MAXVISSPRITES-1), vs_mid(0:MAXVISSPRITES-1)
  integer :: vs_scale(0:MAXVISSPRITES-1), vs_startfrac(0:MAXVISSPRITES-1), vs_xiscale(0:MAXVISSPRITES-1)
  integer :: vs_lump(0:MAXVISSPRITES-1), vs_cm(0:MAXVISSPRITES-1), vs_flags(0:MAXVISSPRITES-1)
  integer :: vs_order(0:MAXVISSPRITES-1)
  integer :: spritelightrow = 0
  integer :: cliptop(0:319), clipbot(0:319)

  ! ---- shadows (§12.1): the pattern position is never reset ----
  integer :: fuzzpos = 0
  integer, parameter :: fuzzsign(0:49) = [ &
       1,-1,1,-1,1,1,-1,1,1,-1, 1,1,1,-1,1,1,1,-1,-1,-1, -1,1,-1,-1,1,1,1,1,-1,1, &
       -1,1,1,-1,-1,1,1,-1,-1,-1, -1,1,1,1,1,-1,1,1,-1,1 ]

contains

  include 'r_data.inc'
  include 'r_draw.inc'
  include 'r_bsp.inc'
  include 'r_segs.inc'
  include 'r_plane.inc'
  include 'r_things.inc'

  ! signed 16-bit wraparound
  pure integer function w16(v)
    integer, intent(in) :: v
    w16 = iand(v + 32768, 65535) - 32768
  end function

  ! ------------------------------------------------------------------
  ! View size (§2, §3.1, §4)
  ! ------------------------------------------------------------------
  subroutine R_SetViewSize(blocks, detail)
    integer, intent(in) :: blocks, detail
    setsizeneeded = .true.
    setblocks = blocks
    setdetail = detail
  end subroutine

  subroutine R_ExecuteSetViewSize()
    integer :: i, j, t, x, focal, level, startmap, dy, cosadj
    setsizeneeded = .false.
    if (setblocks >= 11) then
      vscaled = 320; vheight = 200
    else
      vscaled = setblocks * 32
      vheight = iand((setblocks * 168) / 10, not(7))
    end if
    dshift = setdetail
    viewwidth = ishft(vscaled, -dshift)
    centery = vheight / 2
    centerx = viewwidth / 2
    centerxfrac = centerx * FRACUNIT
    centeryfrac = centery * FRACUNIT
    projection = centerxfrac
    viewwindowx = (SCREENWIDTH - vscaled) / 2
    if (vscaled == SCREENWIDTH) then
      viewwindowy = 0
    else
      viewwindowy = (168 - vheight) / 2
    end if
    scaledviewwidth = vscaled
    viewheight_px = vheight
    detailshift = dshift
    do x = 0, 319
      columnofs(x) = viewwindowx + min(x * ishft(1, dshift), 319)
    end do
    do i = 0, 199
      ylookup(i) = (viewwindowy + i) * SCREENWIDTH
    end do

    ! §3.1 columns and angles
    focal = fixdiv(centerxfrac, finetangent(3072))
    do i = 0, 4095
      if (finetangent(i) > 2 * FRACUNIT) then
        t = 0
      else if (finetangent(i) < -2 * FRACUNIT) then
        t = viewwidth
      else
        t = fixmul(finetangent(i), focal)
        t = shifta(centerxfrac - t + FRACUNIT - 1, 16)
        if (t < 0) t = 0
        if (t > viewwidth) t = viewwidth
      end if
      viewangletox(i) = t
    end do
    do x = 0, viewwidth
      i = 0
      do while (viewangletox(i) > x)
        i = i + 1
      end do
      xtoviewangle(x) = ishft(i, 19) - ANG90
    end do
    clipangle = xtoviewangle(0)

    pspritescale = FRACUNIT * viewwidth / SCREENWIDTH
    pspriteiscale = FRACUNIT * SCREENWIDTH / viewwidth

    openings(OP_SCREENH:OP_SCREENH+319) = vheight
    openings(OP_NEGONE:OP_NEGONE+319) = -1

    do i = 0, vheight - 1
      dy = (i - vheight / 2) * FRACUNIT + FRACUNIT / 2
      dy = abs(dy)
      yslope(i) = fixdiv(vscaled / 2 * FRACUNIT, dy)
    end do
    do i = 0, viewwidth - 1
      cosadj = abs(finesine(ishft(xtoviewangle(i), -19) + 2048))
      distscale(i) = fixdiv(FRACUNIT, cosadj)
    end do

    ! §4 wall and object light tables
    do i = 0, 15
      startmap = 60 - 4 * i
      do j = 0, 47
        level = startmap - (160 * j) / vscaled
        if (level < 0) level = 0
        if (level > 31) level = 31
        scalelight(j, i) = level
      end do
    end do
    viewinit = .true.
  end subroutine

  ! ------------------------------------------------------------------
  ! The whole view (§13 steps 2 to 6)
  ! ------------------------------------------------------------------
  subroutine R_RenderPlayerView(pnum)
    integer, intent(in) :: pnum
    integer :: mo
    if (.not. viewinit) call R_ExecuteSetViewSize()
    mo = players(pnum)%mo
    if (mo <= 0) return
    viewx = mobjs(mo)%x
    viewy = mobjs(mo)%y
    viewangle = mobjs(mo)%angle + viewangleoffset
    viewz = players(pnum)%viewz
    extralight = players(pnum)%extralight
    viewsin = finesine(ishft(viewangle, -19))
    viewcos = finesine(ishft(viewangle, -19) + 2048)
    if (players(pnum)%fixedcolormap /= 0) then
      fixedcm = players(pnum)%fixedcolormap
    else
      fixedcm = -1
    end if
    framecount = framecount + 1
    if (.not. allocated(secframe)) then
      allocate(secframe(0:numsectors)); secframe = 0
    else if (ubound(secframe, 1) /= numsectors) then
      deallocate(secframe); allocate(secframe(0:numsectors)); secframe = 0
    end if

    call clear_clipsegs()
    ndrawsegs = 0
    call clear_planes()
    nvis = 0

    if (numnodes == 0) then
      call render_subsector(0)
    else
      call render_bsp_node(numnodes - 1)
    end if

    call draw_planes()
    call draw_masked()
    if (viewangleoffset == 0) call draw_player_sprites(pnum)
  end subroutine

end module render
