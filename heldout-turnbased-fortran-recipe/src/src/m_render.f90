!> Renderer interface (chapter 09: the 3D view, view size, view border). Implementation: submodule r_main.f90.
!> Screens, patch drawing, display colors, picture files and the melt are in m_video.
module m_render
  use iso_fortran_env, only: int8, int16, int32, int64
  use m_defs
  implicit none

  ! ---- settings (09 §2). Change with r_setviewsize; they take effect at r_executesetviewsize (start of a picture).
  integer(int32) :: setblocks = 9        ! pending view size 3..11
  integer(int32) :: setdetail = 0        ! pending detail: 0 high, 1 low
  logical :: setsizeneeded = .true.      ! r_executesetviewsize must run before the next picture

  ! ---- current view (after r_executesetviewsize)
  integer(int32) :: r_viewblocks = 9         ! view size in effect
  integer(int32) :: r_detailshift = 0        ! 0 high, 1 low
  integer(int32) :: r_scaledviewwidth = 288  ! V (screen pixels)
  integer(int32) :: r_viewwidth = 288        ! W (view columns)
  integer(int32) :: r_viewheight = 144       ! H
  integer(int32) :: r_viewwindowx = 16, r_viewwindowy = 12   ! top left corner on the screen
  !> 09 §3: -left / -right side screens: 90° (ANG90) or 270° (ANG270) added to the view angle; no weapon is drawn
  integer(int32) :: viewangleoffset = 0

  interface
    !> after d_init_data: light tables, view size (default 9, high detail)
    module subroutine r_init()
    end subroutine r_init

    !> 09 §2: request a view size 3..11 and detail 0/1 (takes effect at the next r_executesetviewsize)
    module subroutine r_setviewsize(blocks, detail)
      integer(int32), intent(in) :: blocks, detail
    end subroutine r_setviewsize

    !> apply the pending view size/detail (09 §2, 10 §0.4 step 1). Also refills the border backing (screen 1).
    module subroutine r_executesetviewsize()
    end subroutine r_executesetviewsize

    !> 09 §3-§13 steps 2-6: draw the 3D view of player pn (0..3) into screen 0
    module subroutine r_renderplayerview(pn)
      integer(int32), intent(in) :: pn
    end subroutine r_renderplayerview

    !> 09 §14.1: draw the border pattern into screen 1 (backing for r_drawviewborder / r_videoerase)
    module subroutine r_fillbackscreen()
    end subroutine r_fillbackscreen

    !> 09 §14.1: copy the whole border (rows 0..167 outside the view) from screen 1 to screen 0
    module subroutine r_drawviewborder()
    end subroutine r_drawviewborder

    !> R_VideoErase: copy count pixels at linear offset ofs (= y*320 + x, may run over row ends) from screen 1 to 0
    module subroutine r_videoerase(ofs, count)
      integer(int32), intent(in) :: ofs, count
    end subroutine r_videoerase

    !> 01 §4.1 step 10 / decision 11: choose skytexture from gamemode, gameepisode, gamemap (call at new game / load)
    module subroutine r_choosesky()
    end subroutine r_choosesky

    !> 09 §1.3 -devparm / screenshot helper: write screen 0 (with current palette and gamma) as PPM or BMP
    !> (by extension .bmp, else PPM)
    module subroutine r_screenshot(fname, ok)
      character(len=*), intent(in) :: fname
      logical, intent(out) :: ok
    end subroutine r_screenshot
  end interface
end module m_render
