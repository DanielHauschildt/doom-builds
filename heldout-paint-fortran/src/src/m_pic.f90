! Puts the whole picture together: level, status bar, texts, border, menus, melt, palette (chapter 10 §0.4, §0.5, §7).
module m_pic
  use m_view0
  use m_view1
  use m_view2
  use m_scene
  use m_game, inter_noise => noise
  implicit none
  public
  integer(int16) :: out(0:639, 0:399) = 0                  ! the finished picture, ow x oh
  integer :: ow = 320, oh = 200
  integer(int16) :: oldpic(0:639, 0:399) = 0               ! before a melt
  logical :: melting = .false.
  integer :: melt(0:159) = 0
  integer :: lastkind = GS_DEMO, bordercount = 0, lastsize = -1, lastdetail = -1, shownview = -1
  logical :: lastmenu = .false., lastfull = .false., lastactive = .true., lastmap = .false.
  integer :: thelp = 0
contains
  subroutine make_back()                                   ! the border of chapter 09 §14.1
    integer :: x, y, l, r, t, b
    call tile(back, 200, flatnum(merge('GRNROCK ', 'FLOOR7_2', edition == ED_DOOM2)))
    l = vleft; r = vleft + vwidth - 1; t = vtop; b = vtop + vheight - 1
    if (vwidth == 320) return
    do x = l, r, 8; call patchto(back, 200, x, t - 8, getpicn('BRDR_T')); end do
    do x = l, r, 8; call patchto(back, 200, x, b + 1, getpicn('BRDR_B')); end do
    do y = t, b, 8; call patchto(back, 200, l - 8, y, getpicn('BRDR_L')); end do
    do y = t, b, 8; call patchto(back, 200, r + 1, y, getpicn('BRDR_R')); end do
    call patchto(back, 200, l - 8, t - 8, getpicn('BRDR_TL')); call patchto(back, 200, r + 1, t - 8, getpicn('BRDR_TR'))
    call patchto(back, 200, l - 8, b + 1, getpicn('BRDR_BL')); call patchto(back, 200, r + 1, b + 1, getpicn('BRDR_BR'))
  end subroutine make_back
  subroutine unborder(y1, y2)                              ! the border comes back in these rows
    integer, intent(in) :: y1, y2
    integer :: y
    do y = y1, y2
      if (y < vtop .or. y >= vtop + vheight) then; scr(:, y) = back(:, y)
      else; scr(0:vleft-1, y) = back(0:vleft-1, y); scr(vleft+vwidth:319, y) = back(vleft+vwidth:319, y); end if
    end do
  end subroutine unborder
  subroutine draw_picture()
    logical :: newkind, begin, full, big, fresh, full3
    integer :: i, b, d
    call init_look()
    fresh = shownview /= view .and. (shownview < 0 .or. (view == 0 .neqv. shownview == 0))
    if (sizechanged .or. fresh) then
      sizechanged = .false.; call view0_size(); call make_back(); bordercount = 3
    end if
    big = view /= 0
    newkind = gstate /= lastkind; begin = newkind .or. wantmelt; wantmelt = .false.
    if (begin) then; oldpic = out; if (ow == 320 .and. big) call double(oldpic); end if
    if (fresh .and. shownview >= 0) scr = 0
    if (begin .or. fresh) st_first = .true.
    helpstate = merge(2, max(0, helpstate - 1), helpshown)
    if (gstate == GS_LEVEL .and. gametic > 0) then
      if (automap) then
        where (scr < 0) scr = 0
        call am_draw(); call st_draw(thelp == 1); call hud_draw()
        call seen_lines(); if (big) lev = 0
      else if (big) then
        scr = -1; haveholes = .false.; call st_draw(.true.); haveholes = .false.
        call seen_lines()
        if (view == 1) then; call view1_draw(vplayer); else; call view2_draw(vplayer); end if
        call hud_draw()
      else
        full = vheight == 200
        if (vwidth < 320) call unborder(0, 63)
        if (.not. full) call st_draw(lastfull .or. thelp == 1)
        b = pl(vplayer)%mo; eyeoff = 0
        if (divelev(vplayer) > 0) then
          d = mo(b)%z + 12*FU - pl(vplayer)%viewz; if (d < 0) eyeoff = d/8*divelev(vplayer)
        end if
        call view0_draw(vplayer, .false.)
        call hud_draw(); lastfull = full
      end if
      call st_setpalette()
    else if (gstate == GS_INTER) then; where (scr < 0) scr = 0; call inter_draw()
    else if (gstate == GS_FINALE) then; where (scr < 0) scr = 0; call finale_draw()
    else if (gstate == GS_DEMO) then; where (scr < 0) scr = 0; call patch(0, 0, trim(titlepage)); end if
    if (newkind .and. gstate /= GS_LEVEL) shownpal = 0
    full3 = gstate == GS_LEVEL .and. .not. automap .and. .not. big
    if (full3 .and. vwidth < 320) then
      if (menu_shown() .or. lastmenu .or. .not. lastactive .or. (newkind)) bordercount = 3
      if (bordercount > 0) then; bordercount = bordercount - 1; call unborder(0, 167); end if
    end if
    lastmenu = menu_shown(); lastactive = viewactive
    if (gstate == GS_LEVEL .and. gametic > 0) then
      if (.not. automap) call covered_look(big)
      call painttexts()
    end if
    if (paused) then
      if (big) then; call patch(126, merge(4, 4, automap), 'M_PAUSE')
      else; call patch(vleft + (vwidth - 68)/2, merge(4, vtop + 4, automap), 'M_PAUSE'); end if
    end if
    call menu_draw()
    thelp = helpstate
    ow = merge(640, 320, big); oh = merge(400, 200, big)
    if (big) then
      full = gstate == GS_LEVEL .and. .not. automap .and. gametic > 0
      do i = 0, 199
        do b = 0, 319
          if (scr(b, i) >= 0) then; out(2*b:2*b+1, 2*i:2*i+1) = scr(b, i)
          else if (full .and. i < 168) then; out(2*b:2*b+1, 2*i:2*i+1) = lev(2*b:2*b+1, 2*i:2*i+1)
          else; out(2*b:2*b+1, 2*i:2*i+1) = 0; end if
        end do
      end do
    else
      out(0:319, 0:199) = scr
    end if
    lastkind = gstate; shownview = view
    if (begin) call start_melt()
  end subroutine draw_picture
  logical function menu_shown()
    menu_shown = menu_open .or. qkind >= 0
  end function menu_shown
  subroutine double(a)
    integer(int16), intent(inout) :: a(0:639, 0:399)
    integer :: x, y
    do y = 399, 0, -1; do x = 639, 0, -1; a(x, y) = a(x/2, y/2); end do; end do
  end subroutine double
  subroutine seen_lines()                                  ! marks what view 0 would draw
    if (view /= 0 .and. .not. automap) call view0_draw(vplayer, .true.)
  end subroutine seen_lines
  ! ------------------------------------------------------------------ covered in blue (VARIANT §7)
  subroutine covered_look(big)                             ! blobs of paint that slide down, with tails
    logical, intent(in) :: big
    integer :: t, k, x, y, n, sc1, w, h, x1, x2, y1, y2, c, x0, y0
    real :: cx, cy, r, f, u, v, d, tail, a, shade, wd, edge(-256:256)
    logical :: done(0:639, 0:399)
    t = gametic - coverfx(vplayer); if (t < 0 .or. t >= 35) return
    sc1 = 1; w = vwidth; h = vheight; x0 = vleft; y0 = vtop
    if (big) then; sc1 = 2; w = LW; h = LH; x0 = 0; y0 = 0; end if
    n = 48; done = .false.
    do k = n - 1, 0, -1                                    ! from front to back, so that each place is worked out once
      ! a grid of 8 x 6, shaken; the upper ones are drawn last and leave last
      cx = (mod(k, 8) + 0.5 + 0.35*(hash2(k, 1, 31)/32768.0 - 1))*w/8.0
      cy = (5 - k/8 + 0.4 + 0.4*(hash2(k, 2, 31)/32768.0 - 1))*h/6.0
      r = (17 + 12*hash2(k, 3, 31)/65536.0)*sc1*max(0.6, w/(320.0*sc1))
      a = max(0.0, t - 2 - 9*hash2(k, 4, 31)/65536.0)
      f = a*a*(0.42 + 0.45*hash2(k, 5, 31)/65536.0)*sc1*h/(168.0*sc1)
      tail = min(f, 85.0*sc1); cy = cy + f
      r = r*max(0.35, 1 - a/55)
      x1 = max(0, int(cx - 1.3*r)); x2 = min(w-1, int(cx + 1.3*r)); y1 = max(0, int(cy - tail - r)); y2 = min(h-1, int(cy + 1.3*r))
      do x = -256, 256
        a = x*acos(-1.0)/256; edge(x) = 1 + 0.16*noise(a*2 + 20, real(k), 1, 64, 33) + 0.12*noise(a*5 + 40, real(k), 1, 64, 34)
      end do
      do y = y1, y2
        v = (y + 0.5 - cy)/r; wd = 0
        if (v < 0 .and. tail > 1) then                     ! the tail gets thinner towards the top
          d = -v*r/(tail + r*0.9); if (d >= 1) cycle
          wd = (1 - d)**0.6*(0.45 + 0.55*exp(v*1.3))
        end if
        do x = x1, x2
          if (done(x, y)) cycle
          u = (x + 0.5 - cx)/r
          if (v < 0 .and. tail > 1) then
            if (abs(u) > wd) cycle
            shade = 1 - (u/wd)**2
            d = abs(u)/wd
          else
            d = u*u + v*v; if (d > 1.64) cycle
            d = sqrt(d)/edge(nint(atan2(v, u)*(256/acos(-1.0)))); if (d > 1) cycle
            shade = 1 - d*d
          end if
          c = nint(203 - 4*shade + 3*u*(1 - shade) + 2.5*max(v, 0.0)*d)
          if (d > 0.93) c = 203
          if ((u + 0.38)**2*5 + (v + 0.4)**2*9 < 0.18) c = 194
          c = max(193, min(206, c))
          done(x, y) = .true.
          if (big) then; lev(x, y) = int(c, int16); else; scr(x0 + x, y0 + y) = int(c, int16); end if
        end do
      end do
    end do
  end subroutine covered_look
  ! ------------------------------------------------------------------ melt
  subroutine start_melt()
    integer :: i, r, v
    v = -mod(m_rnd(), 16); melt(0) = v
    do i = 1, 319
      r = mod(m_rnd(), 3) - 1; v = v + r
      if (v > 0) then; v = 0; else if (v == -16) then; v = -15; end if
      if (i < 160) melt(i) = v
    end do
    melting = .true.
  end subroutine start_melt
  logical function melt_step()                             ! true: something moved
    integer :: i
    melt_step = .false.
    do i = 0, 159
      if (melt(i) >= 200) cycle
      melt_step = .true.
      if (melt(i) < 0) then; melt(i) = melt(i) + 1
      else; melt(i) = min(200, melt(i) + merge(melt(i) + 1, 8, melt(i) < 16)); end if
    end do
  end function melt_step
  subroutine melt_picture(a)                               ! the picture during the melt
    integer(int16), intent(out) :: a(0:639, 0:399)
    integer :: i, k, x, y, v
    k = ow/320
    do i = 0, 159
      v = max(0, melt(i))*k
      do x = i*2*k, i*2*k + 2*k - 1
        do y = 0, oh-1
          if (y < v) then; a(x, y) = out(x, y); else; a(x, y) = oldpic(x, y - v); end if
        end do
      end do
    end do
  end subroutine melt_picture
  ! ------------------------------------------------------------------ colors
  subroutine colors(gammalevel, rgb)                       ! what the display shows for each color number
    integer, intent(in) :: gammalevel
    integer, intent(out) :: rgb(3, 0:255)
    integer :: i, k, v
    real :: s
    do i = 0, 255
      do k = 1, 3
        v = pal(k, i, shownpal)
        if (shownpal >= 1 .and. shownpal <= 8) then        ! blue where it would be red (VARIANT §7)
          s = pal(1, 0, shownpal)/255.0
          v = nint(pal(k, i, 0)*(1 - s) + merge(255, 0, k == 3)*s)
        end if
        rgb(k, i) = iand(gammatab(v, gammalevel), 252)
      end do
    end do
  end subroutine colors
end module m_pic
