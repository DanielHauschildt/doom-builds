! Frame composition (D_Display), frame dump and raw video output
module m_display
  use m_render
  use m_play
  implicit none
  integer, save :: videounit=-1
  integer, save :: oldgamestate=-1, borderdrawcount=0
  logical, save :: viewactivestate=.false., menuactivestate=.false., fullscreen=.false.
  logical, save :: wiped=.false.                ! this frame started a screen melt
  integer, save :: startscreen(0:63999)=0       ! old picture for the melt
  integer, save :: melt_y(0:319)=0
  procedure(drawer), pointer, save :: menu_drawer => null()
  abstract interface
    subroutine drawer()
    end subroutine
  end interface
contains
  subroutine D_InitDisplay(blocks, detail)
    integer, intent(in) :: blocks, detail
    call R_InitRender()
    call R_SetViewSize(max(3, min(11, blocks)), max(0, min(1, detail)))
  end subroutine

  subroutine D_Display()
    integer :: i, r
    logical :: redrawsbar
    redrawsbar = .false.
    if (setsizeneeded) then
      call R_ExecuteSetViewSize()
      oldgamestate = -1
      borderdrawcount = 3
    end if
    wiped = gamestate /= wipegamestate
    if (wiped) startscreen = screens(:,0)
    if (gamestate == GS_LEVEL .and. gametic > 0) call HU_Erase()
    select case (gamestate)
    case (GS_LEVEL)
      if (gametic > 0) then
        if (automapactive) call AM_Drawer()
        if (wiped .or. (viewhgt /= 200 .and. fullscreen)) redrawsbar = .true.
        call ST_Drawer(viewhgt == 200, redrawsbar)
        fullscreen = viewhgt == 200
      end if
    case (GS_INTERMISSION); call WI_Drawer()
    case (GS_FINALE); call F_Drawer()
    case (GS_DEMOSCREEN); call D_PageDrawer()
    end select
    if (gamestate == GS_LEVEL .and. gametic > 0) then
      if (.not. automapactive) call R_RenderPlayerView(displayplayer)
      call HU_Drawer()
    end if
    if (gamestate /= oldgamestate .and. gamestate /= GS_LEVEL) palnum = 0
    if (gamestate == GS_LEVEL .and. oldgamestate /= GS_LEVEL) then
      viewactivestate = .false.
      call R_FillBackScreen()
    end if
    if (gamestate == GS_LEVEL .and. .not. automapactive .and. scaledviewwidth /= 320) then
      if (menuactive .or. menuactivestate .or. .not. viewactivestate) borderdrawcount = 3
      if (borderdrawcount /= 0) then
        call R_DrawViewBorder()
        borderdrawcount = borderdrawcount - 1
      end if
    end if
    menuactivestate = menuactive
    viewactivestate = viewactive
    oldgamestate = gamestate
    wipegamestate = gamestate
    if (paused) call V_DrawPatch(viewwindowx + (scaledviewwidth - 68)/2, merge(4, viewwindowy + 4, automapactive), 0, &
      W_GetNumForName('M_PAUSE'))
    if (associated(menu_drawer)) call menu_drawer()
    if (wiped) then
      ! wipe_initMelt: always 320 random numbers
      melt_y(0) = -mod(M_Random(), 16)
      do i = 1, 319
        r = mod(M_Random(), 3) - 1
        melt_y(i) = melt_y(i-1) + r
        if (melt_y(i) > 0) then
          melt_y(i) = 0
        else if (melt_y(i) == -16) then
          melt_y(i) = -15
        end if
      end do
    end if
  end subroutine

  subroutine D_PageDrawer()
    call V_DrawPatch(0, 0, 0, W_GetNumForName(trim(pagename)))
  end subroutine

  ! palette component as shown by the VGA
  subroutine get_palette(pal, gamma)
    integer, intent(out) :: pal(0:767)
    integer, intent(in) :: gamma
    integer :: i, o
    o = lumppos(W_GetNumForName('PLAYPAL')) + 768*palnum
    do i = 0, 767
      pal(i) = iand(gammaflat(256*gamma + u8(o+i)), 252)
    end do
  end subroutine

  elemental integer(int8) function byte(v)
    integer, intent(in) :: v
    byte = int(merge(v - 256, v, v > 127), int8)
  end function

  subroutine frame_dump(name)
    character(len=*), intent(in) :: name
    integer :: u, ios, pal(0:767)
    open(newunit=u, file=name, access='stream', form='unformatted', status='replace', iostat=ios)
    if (ios /= 0) call I_Error("couldn't write "//name)
    call get_palette(pal, 0)
    write(u) byte(screens(:,0)), byte(pal)
    close(u)
  end subroutine

  subroutine video_open(name)
    character(len=*), intent(in) :: name
    integer :: ios
    open(newunit=videounit, file=name, access='stream', form='unformatted', status='replace', iostat=ios)
    if (ios /= 0) then
      videounit = -1
      call I_Error("couldn't write "//name)
    end if
  end subroutine
  subroutine video_frame()
    integer :: pal(0:767), i
    integer(int8) :: rgb(0:2,0:255), buf(0:2,0:63999)
    if (videounit == -1) return
    call get_palette(pal, 0)
    rgb = reshape(byte(pal), [3,256])
    do i = 0, 63999
      buf(:,i) = rgb(:, screens(i,0))
    end do
    write(videounit) buf
  end subroutine
  subroutine video_close()
    if (videounit /= -1) close(videounit)
    videounit = -1
  end subroutine
end module m_display
