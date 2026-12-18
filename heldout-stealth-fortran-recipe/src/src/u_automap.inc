! ---------------------------------------------------------------------------------------------
! Automap (chapter 10 §3).
! ---------------------------------------------------------------------------------------------

  subroutine AM_Init()
    integer :: i
    character(len=8) :: nm
    do i = 0, 9
      write(nm, '(a,i1)') 'AMMNUM', i
      lu_ammnum(i) = glump(nm)
    end do
  end subroutine

  integer function am_ftom(x)       ! pixels -> units
    integer, intent(in) :: x
    am_ftom = fixmul(ishft(x, 16), am_scale_ftom)
  end function
  integer function am_mtof(x)       ! units -> pixels
    integer, intent(in) :: x
    am_mtof = shifta(fixmul(x, am_scale_mtof), 16)
  end function
  integer function am_cx(x)
    integer, intent(in) :: x
    am_cx = am_mtof(x - am_m_x)
  end function
  integer function am_cy(y)
    integer, intent(in) :: y
    am_cy = 168 - am_mtof(y - am_m_y)
  end function

  subroutine AM_clearMarks()
    am_markx = -1
    am_marknum = 0
  end subroutine

  subroutine AM_findMinMaxBoundaries()
    integer :: i, max_w, max_h, a, b
    am_min_x = MAXINT; am_min_y = MAXINT
    am_max_x = -MAXINT; am_max_y = -MAXINT
    do i = 0, numvertexes - 1
      if (vertexes(i)%x < am_min_x) then
        am_min_x = vertexes(i)%x
      else if (vertexes(i)%x > am_max_x) then
        am_max_x = vertexes(i)%x
      end if
      if (vertexes(i)%y < am_min_y) then
        am_min_y = vertexes(i)%y
      else if (vertexes(i)%y > am_max_y) then
        am_max_y = vertexes(i)%y
      end if
    end do
    max_w = am_max_x - am_min_x
    max_h = am_max_y - am_min_y
    a = fixdiv(ishft(320, 16), max_w)
    b = fixdiv(ishft(168, 16), max_h)
    am_min_scale = min(a, b)
    am_max_scale = fixdiv(ishft(168, 16), 2 * 16 * FRACUNIT)
  end subroutine

  subroutine AM_LevelInit()
    call AM_clearMarks()
    call AM_findMinMaxBoundaries()
    am_scale_mtof = fixdiv(am_min_scale, 45875)
    if (am_scale_mtof > am_max_scale) am_scale_mtof = am_min_scale
    am_scale_ftom = fixdiv(FRACUNIT, am_scale_mtof)
  end subroutine

  subroutine AM_changeWindowLoc()
    if (am_paninc_x /= 0 .or. am_paninc_y /= 0) then
      am_follow = .false.
      am_oldloc_x = MAXINT
    end if
    am_m_x = am_m_x + am_paninc_x
    am_m_y = am_m_y + am_paninc_y
    if (am_m_x + am_m_w / 2 > am_max_x) then
      am_m_x = am_max_x - am_m_w / 2
    else if (am_m_x + am_m_w / 2 < am_min_x) then
      am_m_x = am_min_x - am_m_w / 2
    end if
    if (am_m_y + am_m_h / 2 > am_max_y) then
      am_m_y = am_max_y - am_m_h / 2
    else if (am_m_y + am_m_h / 2 < am_min_y) then
      am_m_y = am_min_y - am_m_h / 2
    end if
    am_m_x2 = am_m_x + am_m_w
    am_m_y2 = am_m_y + am_m_h
  end subroutine

  subroutine AM_activateNewScale()
    am_m_x = am_m_x + am_m_w / 2
    am_m_y = am_m_y + am_m_h / 2
    am_m_w = am_ftom(320)
    am_m_h = am_ftom(168)
    am_m_x = am_m_x - am_m_w / 2
    am_m_y = am_m_y - am_m_h / 2
    am_m_x2 = am_m_x + am_m_w
    am_m_y2 = am_m_y + am_m_h
  end subroutine

  subroutine AM_minOutWindowScale()
    am_scale_mtof = am_min_scale
    am_scale_ftom = fixdiv(FRACUNIT, am_scale_mtof)
    call AM_activateNewScale()
  end subroutine

  subroutine AM_maxOutWindowScale()
    am_scale_mtof = am_max_scale
    am_scale_ftom = fixdiv(FRACUNIT, am_scale_mtof)
    call AM_activateNewScale()
  end subroutine

  subroutine AM_saveScaleAndLoc()
    am_old_x = am_m_x; am_old_y = am_m_y
    am_old_w = am_m_w; am_old_h = am_m_h
  end subroutine

  subroutine AM_restoreScaleAndLoc()
    integer :: mo
    am_m_w = am_old_w
    am_m_h = am_old_h
    if (.not. am_follow) then
      am_m_x = am_old_x
      am_m_y = am_old_y
    else
      mo = players(am_plr)%mo
      am_m_x = mobjs(mo)%x - am_m_w / 2
      am_m_y = mobjs(mo)%y - am_m_h / 2
    end if
    am_m_x2 = am_m_x + am_m_w
    am_m_y2 = am_m_y + am_m_h
    am_scale_mtof = fixdiv(ishft(320, 16), am_m_w)
    am_scale_ftom = fixdiv(FRACUNIT, am_scale_mtof)
  end subroutine

  subroutine AM_initVariables()
    integer :: pnum, mo
    automapactive = .true.
    am_oldloc_x = MAXINT
    am_clock = 0
    am_paninc_x = 0; am_paninc_y = 0
    am_ftom_zoommul = FRACUNIT; am_mtof_zoommul = FRACUNIT
    am_m_w = am_ftom(320)
    am_m_h = am_ftom(168)
    pnum = consoleplayer
    if (.not. playeringame(pnum)) then
      do pnum = 0, MAXPLAYERS - 1
        if (playeringame(pnum)) exit
      end do
      if (pnum >= MAXPLAYERS) pnum = consoleplayer
    end if
    am_plr = pnum
    mo = players(am_plr)%mo
    am_m_x = mobjs(mo)%x - am_m_w / 2
    am_m_y = mobjs(mo)%y - am_m_h / 2
    call AM_changeWindowLoc()
    am_old_x = am_m_x; am_old_y = am_m_y; am_old_w = am_m_w; am_old_h = am_m_h
    ! the status bar is drawn completely
    st_firsttime = .true.
  end subroutine

  subroutine AM_Start()
    if (.not. am_stopped) call am_stop_internal()
    am_stopped = .false.
    if (am_lastlevel /= gamemap .or. am_lastepisode /= gameepisode) then
      call AM_LevelInit()
      am_lastlevel = gamemap
      am_lastepisode = gameepisode
    end if
    call AM_initVariables()
  end subroutine

  ! closes the map (Tab, death of the local player, level completed). Feeds key 0 to the cheats.
  ! A new or loaded game must instead only set automapactive = .false. (chapter 10 §3.2); the cheats
  ! then get their key 0 the next time the map is opened. Does nothing while the map is closed.
  subroutine AM_Stop()
    if (.not. automapactive) return
    call am_stop_internal()
  end subroutine

  subroutine am_stop_internal()
    automapactive = .false.
    am_stopped = .true.
    req_cheat_zero = .true.
  end subroutine

  subroutine AM_doFollowPlayer()
    integer :: mo
    mo = players(am_plr)%mo
    if (am_oldloc_x /= mobjs(mo)%x .or. am_oldloc_y /= mobjs(mo)%y) then
      am_m_x = am_ftom(am_mtof(mobjs(mo)%x)) - am_m_w / 2
      am_m_y = am_ftom(am_mtof(mobjs(mo)%y)) - am_m_h / 2
      am_m_x2 = am_m_x + am_m_w
      am_m_y2 = am_m_y + am_m_h
      am_oldloc_x = mobjs(mo)%x
      am_oldloc_y = mobjs(mo)%y
    end if
  end subroutine

  subroutine AM_changeWindowScale()
    am_scale_mtof = fixmul(am_scale_mtof, am_mtof_zoommul)
    am_scale_ftom = fixdiv(FRACUNIT, am_scale_mtof)
    if (am_scale_mtof < am_min_scale) then
      call AM_minOutWindowScale()
    else if (am_scale_mtof > am_max_scale) then
      call AM_maxOutWindowScale()
    else
      call AM_activateNewScale()
    end if
  end subroutine

  ! once per tic of a level while the map is open, also when paused
  subroutine AM_Ticker()
    if (.not. automapactive) return
    am_clock = am_clock + 1
    if (am_follow) call AM_doFollowPlayer()
    if (am_ftom_zoommul /= FRACUNIT) call AM_changeWindowScale()
    if (am_paninc_x /= 0 .or. am_paninc_y /= 0) call AM_changeWindowLoc()
  end subroutine

  ! cheat iddt by the rule of chapter 01 §9.1
  logical function am_cheatcheck(key)
    integer, intent(in) :: key
    integer :: n
    am_cheatcheck = .false.
    n = len_trim(cheat_mapseq)
    if (n == 0) then
      am_cheatcheck = .true.
      return
    end if
    if (am_cheatpos >= n) am_cheatpos = 0
    if (key == iachar(cheat_mapseq(am_cheatpos + 1:am_cheatpos + 1))) then
      am_cheatpos = am_cheatpos + 1
      if (am_cheatpos == n) then
        am_cheatpos = 0
        am_cheatcheck = .true.
      end if
    else
      am_cheatpos = 0
    end if
  end function

  logical function AM_Responder(ev) result(rc)
    type(event_t), intent(in) :: ev
    character(len=40) :: buf
    rc = .false.
    if (.not. automapactive) then
      if (ev%type == EV_KEYDOWN .and. ev%data1 == KEY_TAB) then
        call AM_Start()
        am_hides_view = .true.
        rc = .true.
      end if
    else if (ev%type == EV_KEYDOWN) then
      rc = .true.
      select case (ev%data1)
      case (KEY_RIGHTARROW)
        if (.not. am_follow) then
          am_paninc_x = am_ftom(4)
        else
          rc = .false.
        end if
      case (KEY_LEFTARROW)
        if (.not. am_follow) then
          am_paninc_x = -am_ftom(4)
        else
          rc = .false.
        end if
      case (KEY_UPARROW)
        if (.not. am_follow) then
          am_paninc_y = am_ftom(4)
        else
          rc = .false.
        end if
      case (KEY_DOWNARROW)
        if (.not. am_follow) then
          am_paninc_y = -am_ftom(4)
        else
          rc = .false.
        end if
      case (KEY_MINUS)
        am_mtof_zoommul = 64250
        am_ftom_zoommul = 66846
      case (KEY_EQUALS)
        am_mtof_zoommul = 66846
        am_ftom_zoommul = 64250
      case (KEY_TAB)
        am_bigstate = .false.
        am_hides_view = .false.
        call AM_Stop()
      case (48)   ! '0'
        am_bigstate = .not. am_bigstate
        if (am_bigstate) then
          call AM_saveScaleAndLoc()
          call AM_minOutWindowScale()
        else
          call AM_restoreScaleAndLoc()
        end if
      case (102)  ! 'f'
        am_follow = .not. am_follow
        am_oldloc_x = MAXINT
        if (am_follow) then
          call set_message(am_plr, txt(TXT_FOLLOW_MODE_ON)%s)
        else
          call set_message(am_plr, txt(TXT_FOLLOW_MODE_OFF)%s)
        end if
      case (103)  ! 'g'
        am_grid = .not. am_grid
        if (am_grid) then
          call set_message(am_plr, txt(TXT_GRID_ON)%s)
        else
          call set_message(am_plr, txt(TXT_GRID_OFF)%s)
        end if
      case (109)  ! 'm'
        write(buf, '(a,1x,i0)') txt(TXT_MARKED_SPOT)%s, am_marknum
        call set_message(am_plr, trim(buf))
        am_markx(am_marknum) = am_m_x + am_m_w / 2
        am_marky(am_marknum) = am_m_y + am_m_h / 2
        am_marknum = mod(am_marknum + 1, 10)
      case (99)   ! 'c'
        call AM_clearMarks()
        call set_message(am_plr, txt(TXT_MARKS_CLEARED)%s)
      case default
        rc = .false.
      end select
      if (deathmatch == 0) then
        if (am_cheatcheck(ev%data1)) then
          rc = .false.
          am_cheating = mod(am_cheating + 1, 3)
        end if
      end if
    else if (ev%type == EV_KEYUP) then
      rc = .false.
      select case (ev%data1)
      case (KEY_RIGHTARROW, KEY_LEFTARROW)
        if (.not. am_follow) am_paninc_x = 0
      case (KEY_UPARROW, KEY_DOWNARROW)
        if (.not. am_follow) am_paninc_y = 0
      case (KEY_MINUS, KEY_EQUALS)
        am_mtof_zoommul = FRACUNIT
        am_ftom_zoommul = FRACUNIT
      end select
    end if
  end function

  ! ---- drawing ----
  subroutine am_putdot(x, y, c)
    integer, intent(in) :: x, y, c
    screen(y * 320 + x) = b8(c)
  end subroutine

  integer function am_outcode(x, y)
    integer, intent(in) :: x, y
    am_outcode = 0
    if (y < 0) then
      am_outcode = 8
    else if (y >= 168) then
      am_outcode = 4
    end if
    if (x < 0) then
      am_outcode = ior(am_outcode, 1)
    else if (x >= 320) then
      am_outcode = ior(am_outcode, 2)
    end if
  end function

  ! a line in map units (chapter 10 §3.7)
  subroutine am_drawmline(ax, ay, bx, by, color)
    integer, intent(in) :: ax, ay, bx, by, color
    integer :: oc1, oc2, outside, fax, fay, fbx, fby, tx, ty, dx, dy
    integer :: ax2, ay2, sx, sy, x, y, d
    oc1 = 0; oc2 = 0
    if (ay > am_m_y2) then
      oc1 = 8
    else if (ay < am_m_y) then
      oc1 = 4
    end if
    if (by > am_m_y2) then
      oc2 = 8
    else if (by < am_m_y) then
      oc2 = 4
    end if
    if (iand(oc1, oc2) /= 0) return
    if (ax < am_m_x) then
      oc1 = ior(oc1, 1)
    else if (ax > am_m_x2) then
      oc1 = ior(oc1, 2)
    end if
    if (bx < am_m_x) then
      oc2 = ior(oc2, 1)
    else if (bx > am_m_x2) then
      oc2 = ior(oc2, 2)
    end if
    if (iand(oc1, oc2) /= 0) return
    fax = am_cx(ax); fay = am_cy(ay)
    fbx = am_cx(bx); fby = am_cy(by)
    oc1 = am_outcode(fax, fay)
    oc2 = am_outcode(fbx, fby)
    if (iand(oc1, oc2) /= 0) return
    do while (ior(oc1, oc2) /= 0)
      if (oc1 /= 0) then
        outside = oc1
      else
        outside = oc2
      end if
      if (iand(outside, 8) /= 0) then
        dy = fay - fby; dx = fbx - fax
        tx = fax + (dx * fay) / dy
        ty = 0
      else if (iand(outside, 4) /= 0) then
        dy = fay - fby; dx = fbx - fax
        tx = fax + (dx * (fay - 168)) / dy
        ty = 167
      else if (iand(outside, 2) /= 0) then
        dy = fby - fay; dx = fbx - fax
        ty = fay + (dy * (319 - fax)) / dx
        tx = 319
      else
        dy = fby - fay; dx = fbx - fax
        ty = fay + (dy * (-fax)) / dx
        tx = 0
      end if
      if (outside == oc1) then
        fax = tx; fay = ty
        oc1 = am_outcode(fax, fay)
      else
        fbx = tx; fby = ty
        oc2 = am_outcode(fbx, fby)
      end if
      if (iand(oc1, oc2) /= 0) return
    end do
    ! pixels
    if (fax < 0 .or. fax >= 320 .or. fay < 0 .or. fay >= 168 .or. &
        fbx < 0 .or. fbx >= 320 .or. fby < 0 .or. fby >= 168) return
    dx = fbx - fax
    ax2 = 2 * abs(dx)
    sx = merge(-1, 1, dx < 0)
    dy = fby - fay
    ay2 = 2 * abs(dy)
    sy = merge(-1, 1, dy < 0)
    x = fax; y = fay
    if (ax2 > ay2) then
      d = ay2 - ax2 / 2
      do
        call am_putdot(x, y, color)
        if (x == fbx) return
        if (d >= 0) then
          y = y + sy
          d = d - ax2
        end if
        x = x + sx
        d = d + ay2
      end do
    else
      d = ax2 - ay2 / 2
      do
        call am_putdot(x, y, color)
        if (y == fby) return
        if (d >= 0) then
          x = x + sx
          d = d - ay2
        end if
        y = y + sy
        d = d + ax2
      end do
    end if
  end subroutine

  subroutine am_rotate(x, y, a)
    integer, intent(inout) :: x, y
    integer, intent(in) :: a
    integer :: tmpx, i
    i = ishft(a, -ANGLETOFINESHIFT)
    tmpx = fixmul(x, finecosine(i)) - fixmul(y, finesine(i))
    y = fixmul(x, finesine(i)) + fixmul(y, finecosine(i))
    x = tmpx
  end subroutine

  ! shape: lines (4, n) = ax, ay, bx, by
  subroutine am_drawshape(sh, n, angle, color, x, y)
    integer, intent(in) :: n, sh(4, n), angle, color, x, y
    integer :: i, ax, ay, bx, by
    do i = 1, n
      ax = sh(1, i); ay = sh(2, i); bx = sh(3, i); by = sh(4, i)
      if (angle /= 0) then
        call am_rotate(ax, ay, angle)
        call am_rotate(bx, by, angle)
      end if
      call am_drawmline(ax + x, ay + y, bx + x, by + y, color)
    end do
  end subroutine

  subroutine AM_Drawer()
    integer :: i, start, x, y, ln, color, mo, s, t, fx, fy
    integer, parameter :: arrow(4, 7) = reshape([ &
         -1048576, 0, 1198372, 0, &
         1198372, 0, 599186, 299593, &
         1198372, 0, 599186, -299593, &
         -1048576, 0, -1348168, 299593, &
         -1048576, 0, -1348168, -299593, &
         -748983, 0, -1048576, 299593, &
         -748983, 0, -1048576, -299593], [4, 7])
    integer, parameter :: cheatarrow(4, 16) = reshape([ &
         -1048576, 0, 1198372, 0, &
         1198372, 0, 599186, 199728, &
         1198372, 0, 599186, -199728, &
         -1048576, 0, -1348168, 199728, &
         -1048576, 0, -1348168, -199728, &
         -748983, 0, -1048576, 199728, &
         -748983, 0, -1048576, -199728, &
         -599186, 0, -599186, -199728, &
         -599186, -199728, -399458, -199728, &
         -399458, -199728, -399458, 299593, &
         -199728, 0, -199728, -199728, &
         -199728, -199728, 0, -199728, &
         0, -199728, 0, 299593, &
         199728, 299593, 199728, -171196, &
         199728, -171196, 237177, -208645, &
         237177, -208645, 319565, -171196], [4, 16])
    integer, parameter :: thing(4, 3) = reshape([ &
         -524288, -734000, 1048576, 0, &
         1048576, 0, -524288, 734000, &
         -524288, 734000, -524288, -734000], [4, 3])
    integer, parameter :: their_colors(0:3) = [112, 96, 64, 176]
    integer, parameter :: blk = 128 * FRACUNIT
    if (.not. automapactive) return
    ! 1. clear
    screen(0 : 168 * 320 - 1) = 0_int8
    ! 2. grid
    if (am_grid) then
      start = am_m_x
      if (mod(start - bmaporgx, blk) /= 0) start = start + blk - mod(start - bmaporgx, blk)
      x = start
      do while (x < am_m_x + am_m_w)
        call am_drawmline(x, am_m_y, x, am_m_y + am_m_h, 104)
        x = x + blk
      end do
      start = am_m_y
      if (mod(start - bmaporgy, blk) /= 0) start = start + blk - mod(start - bmaporgy, blk)
      y = start
      do while (y < am_m_y + am_m_h)
        call am_drawmline(am_m_x, y, am_m_x + am_m_w, y, 104)
        y = y + blk
      end do
    end if
    ! 3. lines
    do ln = 0, numlines - 1
      color = -1
      if (am_cheating /= 0 .or. iand(lines(ln)%flags, ML_MAPPED) /= 0) then
        if (iand(lines(ln)%flags, ML_DONTDRAW) /= 0 .and. am_cheating == 0) cycle
        if (lines(ln)%backsector < 0) then
          color = 176
        else if (lines(ln)%special == 39) then
          color = 184
        else if (iand(lines(ln)%flags, ML_SECRET) /= 0) then
          color = 176
        else if (sectors(lines(ln)%backsector)%floorheight /= sectors(lines(ln)%frontsector)%floorheight) then
          color = 64
        else if (sectors(lines(ln)%backsector)%ceilingheight /= sectors(lines(ln)%frontsector)%ceilingheight) then
          color = 231
        else if (am_cheating /= 0) then
          color = 96
        end if
      else if (players(am_plr)%powers(PW_ALLMAP) /= 0) then
        if (iand(lines(ln)%flags, ML_DONTDRAW) == 0) color = 99
      end if
      if (color >= 0) call am_drawmline(vertexes(lines(ln)%v1)%x, vertexes(lines(ln)%v1)%y, &
           vertexes(lines(ln)%v2)%x, vertexes(lines(ln)%v2)%y, color)
    end do
    ! 4. players
    if (.not. netgame) then
      mo = players(am_plr)%mo
      if (am_cheating /= 0) then
        call am_drawshape(cheatarrow, 16, mobjs(mo)%angle, 209, mobjs(mo)%x, mobjs(mo)%y)
      else
        call am_drawshape(arrow, 7, mobjs(mo)%angle, 209, mobjs(mo)%x, mobjs(mo)%y)
      end if
    else
      do i = 0, MAXPLAYERS - 1
        if (deathmatch /= 0 .and. .not. singledemo .and. i /= am_plr) cycle
        if (.not. playeringame(i)) cycle
        mo = players(i)%mo
        if (mo <= 0) cycle
        if (players(i)%powers(PW_INVISIBILITY) /= 0) then
          color = 246
        else
          color = their_colors(i)
        end if
        call am_drawshape(arrow, 7, mobjs(mo)%angle, color, mobjs(mo)%x, mobjs(mo)%y)
      end do
    end if
    ! 5. things
    if (am_cheating == 2) then
      do s = 0, numsectors - 1
        t = sectors(s)%thinglist
        do while (t /= 0)
          call am_drawshape(thing, 3, mobjs(t)%angle, 112, mobjs(t)%x, mobjs(t)%y)
          t = mobjs(t)%snext
        end do
      end do
    end if
    ! 6. crosshair
    screen(84 * 320 + 160) = b8(96)
    ! 7. marks
    do i = 0, 9
      if (am_markx(i) /= -1) then
        fx = am_cx(am_markx(i))
        fy = am_cy(am_marky(i))
        if (fx >= 0 .and. fx <= 315 .and. fy >= 0 .and. fy <= 162) &
             call V_DrawPatch(fx, fy, lu_ammnum(i), .false.)
      end if
    end do
  end subroutine
