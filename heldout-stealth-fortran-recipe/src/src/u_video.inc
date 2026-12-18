! ---------------------------------------------------------------------------------------------
! Flat pictures (chapter 09 §1.2), font (chapter 10 §0.3), view border (chapter 09 §14.1),
! melt (chapter 09 §14.2, chapter 10 §7) and the order of one picture (chapter 10 §0.4).
! ---------------------------------------------------------------------------------------------

  ! ---- picture header ----
  integer function pwidth(l)
    integer, intent(in) :: l
    pwidth = rd16(lumppos(l))
  end function
  integer function pheight(l)
    integer, intent(in) :: l
    pheight = rd16(lumppos(l) + 2)
  end function
  integer function pleft(l)
    integer, intent(in) :: l
    pleft = rd16(lumppos(l) + 4)
  end function
  integer function ptop(l)
    integer, intent(in) :: l
    ptop = rd16(lumppos(l) + 6)
  end function

  ! lump of a graphic, fatal if missing
  integer function glump(name)
    character(len=*), intent(in) :: name
    glump = W_GetNumForName(name)
  end function

  ! ---- draw a picture into a 320x200 buffer (chapter 09 §1.2) ----
  subroutine draw_patch_buf(buf, x0, y0, lump, flipped)
    integer(int8), intent(inout) :: buf(0:)
    integer, intent(in) :: x0, y0, lump
    logical, intent(in) :: flipped
    integer :: p, w, h, x, y, col, scol, cp, td, n, k, dest
    p = lumppos(lump)
    w = rd16(p); h = rd16(p + 2)
    x = x0 - rd16(p + 4)
    y = y0 - rd16(p + 6)
    if (x < 0 .or. x + w > SCREENWIDTH .or. y < 0 .or. y + h > SCREENHEIGHT) &
         call I_Error('Bad V_DrawPatch')
    do col = 0, w - 1
      if (flipped) then
        scol = w - 1 - col
      else
        scol = col
      end if
      cp = p + rd32(p + 8 + 4 * scol)
      do
        td = rd8(cp)
        if (td == 255) exit
        n = rd8(cp + 1)
        dest = (y + td) * SCREENWIDTH + x + col
        do k = 0, n - 1
          if (dest + k * SCREENWIDTH <= 63999) buf(dest + k * SCREENWIDTH) = wadbytes(cp + 3 + k)
        end do
        cp = cp + n + 4
      end do
    end do
  end subroutine

  ! public: draw a graphic on the screen
  subroutine V_DrawPatch(x, y, lump, flipped)
    integer, intent(in) :: x, y, lump
    logical, intent(in) :: flipped
    call draw_patch_buf(screen, x, y, lump, flipped)
  end subroutine

  subroutine V_DrawPatchName(x, y, name)
    integer, intent(in) :: x, y
    character(len=*), intent(in) :: name
    call draw_patch_buf(screen, x, y, glump(name), .false.)
  end subroutine

  ! copy a rectangle from src (sx,sy) to dst (dx,dy)
  subroutine copy_rect(src, sx, sy, w, h, dst, dx, dy)
    integer(int8), intent(in) :: src(0:)
    integer(int8), intent(inout) :: dst(0:)
    integer, intent(in) :: sx, sy, w, h, dx, dy
    integer :: r
    if (w <= 0 .or. h <= 0) return
    do r = 0, h - 1
      dst((dy + r) * 320 + dx : (dy + r) * 320 + dx + w - 1) = src((sy + r) * 320 + sx : (sy + r) * 320 + sx + w - 1)
    end do
  end subroutine

  ! tile a flat (by lump) over rows y0..y1 of a buffer
  subroutine tile_flat(buf, lump, y0, y1)
    integer(int8), intent(inout) :: buf(0:)
    integer, intent(in) :: lump, y0, y1
    integer :: x, y, p
    p = lumppos(lump)
    do y = y0, y1
      do x = 0, 319
        buf(y * 320 + x) = wadbytes(p + iand(y, 63) * 64 + iand(x, 63))
      end do
    end do
  end subroutine

  ! ---- font (chapter 10 §0.3) ----
  ! font index 0..62 of a character, or -1 for "moves on by 4"
  integer function font_index(ch)
    character, intent(in) :: ch
    integer :: c
    c = iachar(ch)
    if (c >= 97 .and. c <= 122) c = c - 32
    if (c >= 33 .and. c <= 95) then
      font_index = c - 33
    else
      font_index = -1
    end if
  end function

  integer function text_width(s)
    character(len=*), intent(in) :: s
    integer :: i, f
    text_width = 0
    do i = 1, len(s)
      f = font_index(s(i:i))
      if (f < 0) then
        text_width = text_width + 4
      else
        text_width = text_width + pwidth(hu_font(f))
      end if
    end do
  end function

  ! menu text (chapter 10 §4.1): line break goes back to x and 12 down; a character beyond 320 ends it
  subroutine M_WriteText(x, y, s)
    integer, intent(in) :: x, y
    character(len=*), intent(in) :: s
    integer :: cx, cy, i, f, w
    cx = x; cy = y
    do i = 1, len(s)
      if (iachar(s(i:i)) == 0) exit
      if (s(i:i) == achar(10)) then
        cx = x; cy = cy + 12
        cycle
      end if
      f = font_index(s(i:i))
      if (f < 0) then
        cx = cx + 4
        cycle
      end if
      w = pwidth(hu_font(f))
      if (cx + w > SCREENWIDTH) exit
      call V_DrawPatch(cx, cy, hu_font(f), .false.)
      cx = cx + w
    end do
  end subroutine

  ! ---- view border (chapter 09 §14.1) ----
  subroutine R_FillBackScreen()
    integer :: x, y, l
    if (scaledviewwidth == 320) return
    if (gamemode == GM_COMMERCIAL) then
      l = glump('GRNROCK')
    else
      l = glump('FLOOR7_2')
    end if
    call tile_flat(backscreen, l, 0, 167)
    l = glump('BRDR_T')
    do x = 0, scaledviewwidth - 1, 8
      call draw_patch_buf(backscreen, viewwindowx + x, viewwindowy - 8, l, .false.)
    end do
    l = glump('BRDR_B')
    do x = 0, scaledviewwidth - 1, 8
      call draw_patch_buf(backscreen, viewwindowx + x, viewwindowy + viewheight_px, l, .false.)
    end do
    l = glump('BRDR_L')
    do y = 0, viewheight_px - 1, 8
      call draw_patch_buf(backscreen, viewwindowx - 8, viewwindowy + y, l, .false.)
    end do
    l = glump('BRDR_R')
    do y = 0, viewheight_px - 1, 8
      call draw_patch_buf(backscreen, viewwindowx + scaledviewwidth, viewwindowy + y, l, .false.)
    end do
    call draw_patch_buf(backscreen, viewwindowx - 8, viewwindowy - 8, glump('BRDR_TL'), .false.)
    call draw_patch_buf(backscreen, viewwindowx + scaledviewwidth, viewwindowy - 8, glump('BRDR_TR'), .false.)
    call draw_patch_buf(backscreen, viewwindowx - 8, viewwindowy + viewheight_px, glump('BRDR_BL'), .false.)
    call draw_patch_buf(backscreen, viewwindowx + scaledviewwidth, viewwindowy + viewheight_px, &
         glump('BRDR_BR'), .false.)
  end subroutine

  ! restore count pixels from the back screen, starting at offset ofs
  subroutine video_erase(ofs, count)
    integer, intent(in) :: ofs, count
    if (count <= 0) return
    screen(ofs:ofs + count - 1) = backscreen(ofs:ofs + count - 1)
  end subroutine

  subroutine R_DrawViewBorder()
    integer :: top, side, ofs, i
    if (scaledviewwidth == SCREENWIDTH) return
    top = ((SCREENHEIGHT - 32) - viewheight_px) / 2
    side = (SCREENWIDTH - scaledviewwidth) / 2
    call video_erase(0, top * SCREENWIDTH + side)
    ofs = (viewheight_px + top) * SCREENWIDTH - side
    call video_erase(ofs, top * SCREENWIDTH + side)
    ofs = top * SCREENWIDTH + SCREENWIDTH - side
    side = side * 2
    do i = 1, viewheight_px - 1
      call video_erase(ofs, side)
      ofs = ofs + SCREENWIDTH
    end do
  end subroutine

  ! strips of the border behind a text line (chapter 10 §0.5), including the low-detail mistake
  subroutine erase_textline(ly)
    integer, intent(in) :: ly
    integer :: y, vw
    if (automapactive .or. viewwindowx == 0) return
    vw = ishft(scaledviewwidth, -detailshift)
    do y = ly, ly + font_height
      if (y < viewwindowy .or. y >= viewwindowy + viewheight_px) then
        call video_erase(y * SCREENWIDTH, SCREENWIDTH)
      else
        call video_erase(y * SCREENWIDTH, viewwindowx)
        call video_erase(y * SCREENWIDTH + viewwindowx + vw, viewwindowx)
      end if
    end do
  end subroutine

  subroutine HU_Erase()
    call erase_textline(0)
    call erase_textline(font_height + 1)
  end subroutine

  ! ---- melt (chapter 09 §14.2) ----
  subroutine melt_init()
    integer :: i, r
    melt_y(0) = -mod(M_Random(), 16)
    do i = 1, 319
      r = mod(M_Random(), 3) - 1
      melt_y(i) = melt_y(i - 1) + r
      if (melt_y(i) > 0) then
        melt_y(i) = 0
      else if (melt_y(i) == -16) then
        melt_y(i) = -15
      end if
    end do
  end subroutine

  ! one call per refresh: ticks steps, then the menu on top. done when no band changed.
  subroutine UI_MeltStep(tics, done)
    integer, intent(in) :: tics
    logical, intent(out) :: done
    integer :: t, i, dy, j, x
    done = .true.
    if (.not. melt_running) return
    do t = 1, max(tics, 0)
      do i = 0, 159
        if (melt_y(i) < 0) then
          melt_y(i) = melt_y(i) + 1
          done = .false.
        else if (melt_y(i) < 200) then
          if (melt_y(i) < 16) then
            dy = melt_y(i) + 1
          else
            dy = 8
          end if
          if (melt_y(i) + dy >= 200) dy = 200 - melt_y(i)
          x = 2 * i
          ! new picture rows y..y+dy-1
          do j = melt_y(i), melt_y(i) + dy - 1
            screen(j * 320 + x : j * 320 + x + 1) = wipe_new(j * 320 + x : j * 320 + x + 1)
          end do
          melt_y(i) = melt_y(i) + dy
          ! old picture below, moved down
          do j = melt_y(i), 199
            screen(j * 320 + x : j * 320 + x + 1) = wipe_old((j - melt_y(i)) * 320 + x : (j - melt_y(i)) * 320 + x + 1)
          end do
          done = .false.
        end if
      end do
    end do
    call M_Drawer()
    if (done) melt_running = .false.
  end subroutine

  ! ---- initialization ----
  subroutine UI_Init()
    integer :: i
    character(len=8) :: nm
    do i = 0, 62
      write(nm, '(a,i3.3)') 'STCFN', i + 33
      hu_font(i) = W_GetNumForName(nm)
    end do
    font_height = pheight(hu_font(0))
    do i = 0, 9
      chat_macros(i) = txt(TXT_CHAT_MACRO_0 + i)%s
    end do
    st_startplayer = consoleplayer
    call ST_Init()
    call AM_Init()
    call WI_Init()
    call M_Init()
  end subroutine

  ! ---- one picture (chapter 10 §0.4) ----
  subroutine UI_Display(dowipe)
    logical, intent(out) :: dowipe
    logical :: wipe, redrawsbar
    integer :: y
    dowipe = .false.
    if (nodrawers) return
    redrawsbar = .false.
    ! 1. a changed view size takes effect
    if (setsizeneeded) then
      call R_ExecuteSetViewSize()
      oldgamestate = -1
      borderdrawcount = 3
    end if
    ! 2. melt?
    wipe = (gamestate /= wipegamestate) .or. force_wipe
    if (wipe) wipe_old = screen
    ! 3. strips behind message and chat
    if (gamestate == GS_LEVEL .and. gametic /= 0) call HU_Erase()
    ! 4. the screen itself
    select case (gamestate)
    case (GS_LEVEL)
      if (gametic /= 0) then
        if (automapactive) call AM_Drawer()
        if (wipe .or. (viewheight_px /= 200 .and. fullscreen_prev)) redrawsbar = .true.
        if (inhelpscreensstate .and. .not. inhelpscreens) redrawsbar = .true.
        call ST_Drawer(viewheight_px == 200, redrawsbar)
        fullscreen_prev = viewheight_px == 200
      end if
    case (GS_INTERMISSION)
      call WI_Drawer()
    case (GS_FINALE)
      call F_Drawer()
    case (GS_DEMOSCREEN)
      call V_DrawPatch(0, 0, glump(trim(pagename)), .false.)
    end select
    if (gamestate == GS_LEVEL .and. .not. automapactive .and. gametic /= 0) &
         call R_RenderPlayerView(displayplayer)
    if (gamestate == GS_LEVEL .and. gametic /= 0) call HU_Drawer()
    ! 5. palette 0 for a new kind of screen that isn't a level
    if (gamestate /= oldgamestate .and. gamestate /= GS_LEVEL) cur_palette = 0
    ! 6. view border
    if (gamestate == GS_LEVEL .and. oldgamestate /= GS_LEVEL) then
      viewactivestate = .false.
      call R_FillBackScreen()
    end if
    if (gamestate == GS_LEVEL .and. .not. automapactive .and. scaledviewwidth /= 320) then
      if (menuactive .or. menuactivestate .or. .not. viewactivestate) borderdrawcount = 3
      if (borderdrawcount > 0) then
        call R_DrawViewBorder()
        borderdrawcount = borderdrawcount - 1
      end if
    end if
    menuactivestate = menuactive
    viewactivestate = .not. am_hides_view
    inhelpscreensstate = inhelpscreens
    oldgamestate = gamestate
    wipegamestate = gamestate
    force_wipe = .false.
    ! 7. pause sign
    if (paused) then
      if (automapactive) then
        y = 4
      else
        y = viewwindowy + 4
      end if
      call V_DrawPatch(viewwindowx + (scaledviewwidth - 68) / 2, y, glump('M_PAUSE'), .false.)
    end if
    ! 8. menu
    call M_Drawer()
    if (.not. wipe) return
    ! melt: keep the new picture, show the old one again, 320 display draws
    wipe_new = screen
    screen = wipe_old
    call melt_init()
    melt_running = .true.
    dowipe = .true.
  end subroutine
