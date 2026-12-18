! Stand-in for module render (agent R), only for compiling and testing the ui module
! before src/render.f90 exists. The 3D view is faked by a flat-colored rectangle.
module render
  use doomdata
  use wad
  use rdata
  implicit none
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
  integer :: setblocks = 9, setdetail = 0
  integer :: stub_viewcolor = 0     ! test hook: color of the fake view
contains
  subroutine R_Init()
    integer :: s, l, fr, rot, f2, r2
    character(len=8) :: nm
    ! minimal sprite table (chapter 03 §4.5) so the cast can be tested
    allocate(sprdefs(0:NUMSPRITES-1))
    do s = 0, NUMSPRITES - 1
      allocate(sprdefs(s)%frames(0:28))
      sprdefs(s)%numframes = 0
    end do
    do l = firstspritelump, lastspritelump
      nm = lumpname(l)
      do s = 0, NUMSPRITES - 1
        if (nm(1:4) == upper(sprnames(s))) exit
      end do
      if (s >= NUMSPRITES) cycle
      fr = iachar(nm(5:5)) - 65; rot = iachar(nm(6:6)) - 48
      if (fr < 0 .or. fr > 28) cycle
      call setv(s, fr, rot, l, .false.)
      if (len_trim(nm) >= 8) then
        f2 = iachar(nm(7:7)) - 65; r2 = iachar(nm(8:8)) - 48
        if (f2 >= 0 .and. f2 <= 28) call setv(s, f2, r2, l, .true.)
      end if
    end do
  contains
    subroutine setv(s, fr, rot, l, fl)
      integer, intent(in) :: s, fr, rot, l
      logical, intent(in) :: fl
      sprdefs(s)%numframes = max(sprdefs(s)%numframes, fr + 1)
      if (rot == 0) then
        sprdefs(s)%frames(fr)%lump = l
        sprdefs(s)%frames(fr)%flip = fl
      else if (rot >= 1 .and. rot <= 8) then
        sprdefs(s)%frames(fr)%rotate = .true.
        sprdefs(s)%frames(fr)%lump(rot - 1) = l
        sprdefs(s)%frames(fr)%flip(rot - 1) = fl
      end if
    end subroutine
  end subroutine

  subroutine R_SetViewSize(blocks, detail)
    integer, intent(in) :: blocks, detail
    setsizeneeded = .true.
    setblocks = blocks
    setdetail = detail
  end subroutine

  subroutine R_ExecuteSetViewSize()
    setsizeneeded = .false.
    if (setblocks == 11) then
      scaledviewwidth = 320; viewheight_px = 200
    else if (setblocks == 10) then
      scaledviewwidth = 320; viewheight_px = 168
    else
      scaledviewwidth = setblocks * 32
      viewheight_px = iand(setblocks * 168 / 10, not(7))
    end if
    detailshift = setdetail
    viewwindowx = (320 - scaledviewwidth) / 2
    if (scaledviewwidth == 320) then
      viewwindowy = 0
    else
      viewwindowy = (168 - viewheight_px) / 2
    end if
  end subroutine

  subroutine R_RenderPlayerView(pnum)
    integer, intent(in) :: pnum
    integer :: y
    do y = viewwindowy, viewwindowy + viewheight_px - 1
      screen(y * 320 + viewwindowx : y * 320 + viewwindowx + scaledviewwidth - 1) = &
           int(stub_viewcolor + mod(y, 8), kind(screen))
    end do
    if (pnum < 0) stop
  end subroutine
end module render
