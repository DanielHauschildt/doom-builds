! One picture: which parts are drawn, in which order (chapter 10 section 0)
module display
  use state
  use video
  use render
  use statusbar
  use hud
  use automap
  use intermission
  use finale
  use menu
  use game, only: pagename
  implicit none
  private
  public :: draw_picture

  integer, save :: border(0:63999) = 0
  integer, save :: bordercount = 0, oldgamestate = -1
  logical, save :: oldviewactive = .false., oldmenu = .false., oldhelp = .false., wasfull = .false.

contains

  ! Draws the next picture. True: it begins with a melt. Then the old picture is in oldscr and the new one in newscr and scr
  logical function draw_picture() result(melt)
    logical :: redraw, shown
    if (setsizeneeded) then
      setsizeneeded = .false.
      call set_view(cfg_blocks, cfg_detail)
      call fill_border()
      oldgamestate = -1
      bordercount = 3
    end if
    melt = gamestate /= wipegamestate .or. force_melt
    force_melt = .false.
    if (melt) oldscr = scr
    shown = gamestate == gs_level .and. gametic /= 0
    if (shown) call hu_erase(border)
    redraw = .false.
    select case (gamestate)
    case (gs_level)
      if (shown) then
        if (automapactive) call am_drawer()
        if (melt .or. (viewheight /= 200 .and. wasfull)) redraw = .true.
        if (oldhelp .and. .not. inhelp) redraw = .true.
        call st_drawer(viewheight == 200, redraw)
        wasfull = viewheight == 200
      end if
    case (gs_intermission); call wi_drawer()
    case (gs_finale); call f_drawer()
    case (gs_demoscreen); call draw_name(0, 0, pagename)
    end select
    if (shown .and. .not. automapactive) call render_view(displayplayer)
    if (shown) call hu_drawer()
    if (gamestate /= oldgamestate .and. gamestate /= gs_level) palnum = 0
    if (gamestate == gs_level .and. oldgamestate /= gs_level) oldviewactive = .false.
    if (gamestate == gs_level .and. .not. automapactive .and. scaledviewwidth /= 320) then
      if (menuactive .or. oldmenu .or. .not. oldviewactive) bordercount = 3
      if (bordercount /= 0) then
        call draw_border()
        bordercount = bordercount - 1
      end if
    end if
    oldmenu = menuactive
    oldviewactive = viewactive
    oldhelp = inhelp
    oldgamestate = gamestate
    wipegamestate = gamestate
    if (paused) call draw_name(viewwindowx + (scaledviewwidth - 68)/2, merge(4, viewwindowy + 4, automapactive), 'M_PAUSE')
    call m_drawer()
    if (melt) then
      newscr = scr
      call melt_init()
    end if
  end function

  subroutine fill_border()
    integer :: keep(0:63999), x, y, l, r, t, b
    if (scaledviewwidth == 320) return
    keep = scr
    call fill_flat(merge('GRNROCK ', 'FLOOR7_2', isdoom2()))
    l = viewwindowx; r = l + scaledviewwidth - 1
    t = viewwindowy; b = t + viewheight - 1
    do x = l, r, 8
      call draw_name(x, t - 8, 'BRDR_T')
    end do
    do x = l, r, 8
      call draw_name(x, b + 1, 'BRDR_B')
    end do
    do y = t, b, 8
      call draw_name(l - 8, y, 'BRDR_L')
    end do
    do y = t, b, 8
      call draw_name(r + 1, y, 'BRDR_R')
    end do
    call draw_name(l - 8, t - 8, 'BRDR_TL')
    call draw_name(r + 1, t - 8, 'BRDR_TR')
    call draw_name(l - 8, b + 1, 'BRDR_BL')
    call draw_name(r + 1, b + 1, 'BRDR_BR')
    border = scr
    scr = keep
  end subroutine

  subroutine draw_border()
    integer :: y, a
    do y = 0, 167
      a = y*320
      if (y < viewwindowy .or. y >= viewwindowy + viewheight) then
        scr(a:a+319) = border(a:a+319)
      else
        scr(a:a+viewwindowx-1) = border(a:a+viewwindowx-1)
        scr(a+viewwindowx+scaledviewwidth:a+319) = border(a+viewwindowx+scaledviewwidth:a+319)
      end if
    end do
  end subroutine
end module display
