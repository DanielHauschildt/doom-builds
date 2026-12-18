!> Automap (10 sec. 3)
submodule (m_ui) am_map
  implicit none

  integer(int32), parameter :: F_W = 320, F_H = 168, PLAYERRADIUS_AM = 16 * 65536
  integer(int32), parameter :: M_ZOOMIN = 66846, M_ZOOMOUT = 64250, F_PANINC = 4
  integer(int32), parameter :: TOP_ = 8, BOTTOM_ = 4, LEFT_ = 2, RIGHT_ = 1

  integer(int32) :: scale_mtof = 0, scale_ftom = 0
  integer(int32) :: m_x = 0, m_y = 0, m_w = 0, m_h = 0, m_x2 = 0, m_y2 = 0
  integer(int32) :: old_m_x = 0, old_m_y = 0, old_m_w = 0, old_m_h = 0
  integer(int32) :: min_x = 0, max_x = 0, min_y = 0, max_y = 0
  integer(int32) :: min_scale_mtof = 0, max_scale_mtof = 0
  integer(int32) :: paninc_x = 0, paninc_y = 0
  integer(int32) :: mtof_zoommul = 65536, ftom_zoommul = 65536
  integer(int32) :: f_oldloc_x = 0, f_oldloc_y = 0
  logical :: followplayer = .true., grid = .false., bigstate = .false., stopped = .true.
  integer(int32) :: cheating = 0
  integer(int32) :: lastlevel = -1, lastepisode = -1
  integer(int32) :: markx(0:9) = -1, marky(0:9) = -1, markpointnum = 0
  integer(int32) :: plrn = 0

  ! shapes (10 sec. 3.6): from x, from y, to x, to y
  integer(int32), parameter :: arrow(4, 7) = reshape([ &
      -1048576, 0, 1198372, 0, &
      1198372, 0, 599186, 299593, &
      1198372, 0, 599186, -299593, &
      -1048576, 0, -1348168, 299593, &
      -1048576, 0, -1348168, -299593, &
      -748983, 0, -1048576, 299593, &
      -748983, 0, -1048576, -299593], [4, 7])
  integer(int32), parameter :: cheatarrow(4, 16) = reshape([ &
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
  integer(int32), parameter :: thing(4, 3) = reshape([ &
      -524288, -734000, 1048576, 0, &
      1048576, 0, -524288, 734000, &
      -524288, 734000, -524288, -734000], [4, 3])

contains

  integer(int32) function mtof(x) result(r)
    integer(int32), intent(in) :: x
    r = shifta(fixedmul(x, scale_mtof), 16)
  end function mtof

  integer(int32) function ftom(x) result(r)
    integer(int32), intent(in) :: x
    r = fixedmul(x * 65536, scale_ftom)
  end function ftom

  integer(int32) function cxmtof(x) result(r)
    integer(int32), intent(in) :: x
    r = mtof(x - m_x)
  end function cxmtof

  integer(int32) function cymtof(y) result(r)
    integer(int32), intent(in) :: y
    r = F_H - mtof(y - m_y)
  end function cymtof

  subroutine activate_new_scale()
    m_x = m_x + m_w / 2
    m_y = m_y + m_h / 2
    m_w = ftom(F_W)
    m_h = ftom(F_H)
    m_x = m_x - m_w / 2
    m_y = m_y - m_h / 2
    m_x2 = m_x + m_w
    m_y2 = m_y + m_h
  end subroutine activate_new_scale

  subroutine minout_scale()
    scale_mtof = min_scale_mtof
    scale_ftom = fixeddiv(65536, scale_mtof)
    call activate_new_scale()
  end subroutine minout_scale

  subroutine maxout_scale()
    scale_mtof = max_scale_mtof
    scale_ftom = fixeddiv(65536, scale_mtof)
    call activate_new_scale()
  end subroutine maxout_scale

  subroutine change_window_scale()
    scale_mtof = fixedmul(scale_mtof, mtof_zoommul)
    scale_ftom = fixeddiv(65536, scale_mtof)
    if (scale_mtof < min_scale_mtof) then
      call minout_scale()
    else if (scale_mtof > max_scale_mtof) then
      call maxout_scale()
    else
      call activate_new_scale()
    end if
  end subroutine change_window_scale

  subroutine change_window_loc()
    if (paninc_x /= 0 .or. paninc_y /= 0) then
      followplayer = .false.
      f_oldloc_x = MAXINT
    end if
    m_x = m_x + paninc_x
    m_y = m_y + paninc_y
    if (m_x + m_w / 2 > max_x) then
      m_x = max_x - m_w / 2
    else if (m_x + m_w / 2 < min_x) then
      m_x = min_x - m_w / 2
    end if
    if (m_y + m_h / 2 > max_y) then
      m_y = max_y - m_h / 2
    else if (m_y + m_h / 2 < min_y) then
      m_y = min_y - m_h / 2
    end if
    m_x2 = m_x + m_w
    m_y2 = m_y + m_h
  end subroutine change_window_loc

  subroutine find_minmax()
    integer(int32) :: i, a, b
    min_x = MAXINT; min_y = MAXINT
    max_x = -MAXINT; max_y = -MAXINT
    do i = 0, numvertexes - 1
      if (vertexes(i)%x < min_x) then
        min_x = vertexes(i)%x
      else if (vertexes(i)%x > max_x) then
        max_x = vertexes(i)%x
      end if
      if (vertexes(i)%y < min_y) then
        min_y = vertexes(i)%y
      else if (vertexes(i)%y > max_y) then
        max_y = vertexes(i)%y
      end if
    end do
    a = fixeddiv(F_W * 65536, max_x - min_x)
    b = fixeddiv(F_H * 65536, max_y - min_y)
    if (a < b) then
      min_scale_mtof = a
    else
      min_scale_mtof = b
    end if
    max_scale_mtof = fixeddiv(F_H * 65536, 2 * PLAYERRADIUS_AM)
  end subroutine find_minmax

  subroutine clear_marks()
    markx = -1; marky = -1
    markpointnum = 0
  end subroutine clear_marks

  module procedure am_start
    integer(int32) :: pn, mo
    if (.not. stopped) call am_stop()
    stopped = .false.
    if (lastlevel /= gamemap .or. lastepisode /= gameepisode) then
      call clear_marks()
      call find_minmax()
      scale_mtof = fixeddiv(min_scale_mtof, 45875)
      if (scale_mtof > max_scale_mtof) scale_mtof = min_scale_mtof
      scale_ftom = fixeddiv(65536, scale_mtof)
      lastlevel = gamemap
      lastepisode = gameepisode
    end if
    ! AM_initVariables
    automapactive = .true.
    f_oldloc_x = MAXINT
    paninc_x = 0; paninc_y = 0
    ftom_zoommul = 65536; mtof_zoommul = 65536
    m_w = ftom(F_W)
    m_h = ftom(F_H)
    pn = consoleplayer
    if (.not. playeringame(pn)) then
      do pn = 0, MAXPLAYERS - 1
        if (playeringame(pn)) exit
      end do
      if (pn >= MAXPLAYERS) pn = consoleplayer
    end if
    plrn = pn
    mo = players(pn)%mo
    if (mo /= 0) then
      m_x = mobjs(mo)%x - m_w / 2
      m_y = mobjs(mo)%y - m_h / 2
    end if
    call change_window_loc()
    old_m_x = m_x; old_m_y = m_y; old_m_w = m_w; old_m_h = m_h
    st_firsttime = .true.      ! AM_MSGENTERED
    am_hidesview = .true.
  end procedure am_start

  module procedure am_stop
    automapactive = .false.
    stopped = .true.
    call st_feedcheats(0)      ! AM_MSGEXITED: the cheats get key 0 (10 sec. 3.2)
  end procedure am_stop

  subroutine do_follow()
    integer(int32) :: mo
    mo = players(plrn)%mo
    if (mo == 0) return
    if (f_oldloc_x /= mobjs(mo)%x .or. f_oldloc_y /= mobjs(mo)%y) then
      m_x = ftom(mtof(mobjs(mo)%x)) - m_w / 2
      m_y = ftom(mtof(mobjs(mo)%y)) - m_h / 2
      m_x2 = m_x + m_w
      m_y2 = m_y + m_h
      f_oldloc_x = mobjs(mo)%x
      f_oldloc_y = mobjs(mo)%y
    end if
  end subroutine do_follow

  module procedure am_ticker
    if (.not. automapactive) return
    if (followplayer) call do_follow()
    if (ftom_zoommul /= 65536) call change_window_scale()
    if (paninc_x /= 0 .or. paninc_y /= 0) call change_window_loc()
  end procedure am_ticker

  ! ---------------------------------------------------------------------- responder
  module procedure am_responder
    integer(int32) :: mo, k
    character(len=:), allocatable :: s
    eaten = .false.
    k = ev%data1
    if (.not. automapactive) then
      if (ev%type == EV_KEYDOWN .and. k == KEY_TAB) then
        call am_start()
        viewactive = .false.
        eaten = .true.
      end if
    else if (ev%type == EV_KEYDOWN) then
      eaten = .true.
      select case (k)
      case (KEY_RIGHTARROW)
        if (.not. followplayer) then
          paninc_x = ftom(F_PANINC)
        else
          eaten = .false.
        end if
      case (KEY_LEFTARROW)
        if (.not. followplayer) then
          paninc_x = -ftom(F_PANINC)
        else
          eaten = .false.
        end if
      case (KEY_UPARROW)
        if (.not. followplayer) then
          paninc_y = ftom(F_PANINC)
        else
          eaten = .false.
        end if
      case (KEY_DOWNARROW)
        if (.not. followplayer) then
          paninc_y = -ftom(F_PANINC)
        else
          eaten = .false.
        end if
      case (KEY_TAB)
        bigstate = .false.
        viewactive = .true.
        call am_stop()
        am_hidesview = .false.
      case (iachar('0'))
        bigstate = .not. bigstate
        if (bigstate) then
          old_m_x = m_x; old_m_y = m_y; old_m_w = m_w; old_m_h = m_h
          call minout_scale()
        else
          m_w = old_m_w
          m_h = old_m_h
          if (.not. followplayer) then
            m_x = old_m_x
            m_y = old_m_y
          else
            mo = players(plrn)%mo
            m_x = mobjs(mo)%x - m_w / 2
            m_y = mobjs(mo)%y - m_h / 2
          end if
          m_x2 = m_x + m_w
          m_y2 = m_y + m_h
          scale_mtof = fixeddiv(F_W * 65536, m_w)
          scale_ftom = fixeddiv(65536, scale_mtof)
        end if
      case (iachar('f'))
        followplayer = .not. followplayer
        f_oldloc_x = MAXINT
        if (followplayer) then
          players(consoleplayer)%message = get_text(TXT_FOLLOW_MODE_ON)
        else
          players(consoleplayer)%message = get_text(TXT_FOLLOW_MODE_OFF)
        end if
      case (iachar('g'))
        grid = .not. grid
        if (grid) then
          players(consoleplayer)%message = get_text(TXT_GRID_ON)
        else
          players(consoleplayer)%message = get_text(TXT_GRID_OFF)
        end if
      case (iachar('m'))
        players(consoleplayer)%message = get_text(TXT_MARKED_SPOT) // ' ' // itoa(markpointnum)
        markx(markpointnum) = m_x + m_w / 2
        marky(markpointnum) = m_y + m_h / 2
        markpointnum = mod(markpointnum + 1, 10)
      case (iachar('c'))
        call clear_marks()
        players(consoleplayer)%message = get_text(TXT_MARKS_CLEARED)
      case (KEY_MINUS)
        mtof_zoommul = M_ZOOMOUT
        ftom_zoommul = M_ZOOMIN
      case (KEY_EQUALS)
        mtof_zoommul = M_ZOOMIN
        ftom_zoommul = M_ZOOMOUT
      case default
        eaten = .false.
      end select
      if (deathmatch == 0) then
        if (cheat_check(CHT_MAP, k)) then
          eaten = .false.
          cheating = mod(cheating + 1, 3)
        end if
      end if
    else if (ev%type == EV_KEYUP) then
      select case (k)
      case (KEY_RIGHTARROW, KEY_LEFTARROW)
        if (.not. followplayer) paninc_x = 0
      case (KEY_UPARROW, KEY_DOWNARROW)
        if (.not. followplayer) paninc_y = 0
      case (KEY_MINUS, KEY_EQUALS)
        mtof_zoommul = 65536
        ftom_zoommul = 65536
      end select
    end if
  end procedure am_responder

  ! ---------------------------------------------------------------------- drawing
  subroutine put_dot(x, y, c)
    integer(int32), intent(in) :: x, y, c
    if (x >= 0 .and. x < F_W .and. y >= 0 .and. y < F_H) screens(x, y, 0) = int(c, int8)
  end subroutine put_dot

  integer(int32) function outcode(mx, my) result(oc)
    integer(int32), intent(in) :: mx, my
    oc = 0
    if (my < 0) then
      oc = TOP_
    else if (my >= F_H) then
      oc = BOTTOM_
    end if
    if (mx < 0) then
      oc = ior(oc, LEFT_)
    else if (mx >= F_W) then
      oc = ior(oc, RIGHT_)
    end if
  end function outcode

  !> AM_drawMline: clip (10 sec. 3.7) and draw a line given in map coordinates
  subroutine draw_mline(ax, ay, bx, by, color)
    integer(int32), intent(in) :: ax, ay, bx, by, color
    integer(int32) :: oc1, oc2, fax, fay, fbx, fby, outside, dx, dy, tx, ty, d, sx, sy, x, y, a2, b2
    ! outside the window (map units)
    oc1 = 0
    if (ay > m_y2) then
      oc1 = TOP_
    else if (ay < m_y) then
      oc1 = BOTTOM_
    end if
    if (ax < m_x) then
      oc1 = ior(oc1, LEFT_)
    else if (ax > m_x2) then
      oc1 = ior(oc1, RIGHT_)
    end if
    oc2 = 0
    if (by > m_y2) then
      oc2 = TOP_
    else if (by < m_y) then
      oc2 = BOTTOM_
    end if
    if (bx < m_x) then
      oc2 = ior(oc2, LEFT_)
    else if (bx > m_x2) then
      oc2 = ior(oc2, RIGHT_)
    end if
    if (iand(oc1, oc2) /= 0) return
    fax = cxmtof(ax); fay = cymtof(ay)
    fbx = cxmtof(bx); fby = cymtof(by)
    oc1 = outcode(fax, fay)
    oc2 = outcode(fbx, fby)
    if (iand(oc1, oc2) /= 0) return
    do while (ior(oc1, oc2) /= 0)
      if (oc1 /= 0) then
        outside = oc1
      else
        outside = oc2
      end if
      if (iand(outside, TOP_) /= 0) then
        dy = fay - fby
        dx = fbx - fax
        tx = fax + (dx * fay) / dy
        ty = 0
      else if (iand(outside, BOTTOM_) /= 0) then
        dy = fay - fby
        dx = fbx - fax
        tx = fax + (dx * (fay - F_H)) / dy
        ty = F_H - 1
      else if (iand(outside, RIGHT_) /= 0) then
        dy = fby - fay
        dx = fbx - fax
        ty = fay + (dy * (F_W - 1 - fax)) / dx
        tx = F_W - 1
      else
        dy = fby - fay
        dx = fbx - fax
        ty = fay + (dy * (-fax)) / dx
        tx = 0
      end if
      if (outside == oc1) then
        fax = tx; fay = ty
        oc1 = outcode(fax, fay)
      else
        fbx = tx; fby = ty
        oc2 = outcode(fbx, fby)
      end if
      if (iand(oc1, oc2) /= 0) return
    end do
    ! pixels
    dx = fbx - fax
    a2 = 2 * abs(dx)
    sx = merge(-1, 1, dx < 0)
    dy = fby - fay
    b2 = 2 * abs(dy)
    sy = merge(-1, 1, dy < 0)
    x = fax; y = fay
    if (a2 > b2) then
      d = b2 - a2 / 2
      do
        call put_dot(x, y, color)
        if (x == fbx) exit
        if (d >= 0) then
          y = y + sy
          d = d - a2
        end if
        x = x + sx
        d = d + b2
      end do
    else
      d = a2 - b2 / 2
      do
        call put_dot(x, y, color)
        if (y == fby) exit
        if (d >= 0) then
          x = x + sx
          d = d - b2
        end if
        y = y + sy
        d = d + a2
      end do
    end if
  end subroutine draw_mline

  subroutine draw_grid(color)
    integer(int32), intent(in) :: color
    integer(int32), parameter :: BU = 128 * 65536
    integer(int32) :: start, e, x, y, r
    start = m_x
    r = mod(start - bmaporgx, BU)
    if (r /= 0) start = start + BU - r
    e = m_x + m_w
    x = start
    do while (x < e)
      call draw_mline(x, m_y, x, m_y + m_h, color)
      x = x + BU
    end do
    start = m_y
    r = mod(start - bmaporgy, BU)
    if (r /= 0) start = start + BU - r
    e = m_y + m_h
    y = start
    do while (y < e)
      call draw_mline(m_x, y, m_x + m_w, y, color)
      y = y + BU
    end do
  end subroutine draw_grid

  subroutine draw_walls()
    integer(int32) :: i, v1, v2, fl, bs, fs, col
    type(player_t), pointer :: pl
    pl => players(plrn)
    do i = 0, numlines - 1
      v1 = lines(i)%v1; v2 = lines(i)%v2
      fl = lines(i)%flags
      col = -1
      if (cheating == 0 .and. iand(fl, ML_DONTDRAW) /= 0) then
        col = -1
      else if (cheating == 0 .and. iand(fl, ML_MAPPED) == 0) then
        if (pl%powers(PW_ALLMAP) /= 0) col = 99
      else
        bs = lines(i)%backsector
        fs = lines(i)%frontsector
        if (bs < 0) then
          col = 176
        else if (lines(i)%special == 39) then
          col = 184
        else if (iand(fl, ML_SECRET) /= 0) then
          col = 176
        else if (sectors(bs)%floorheight /= sectors(fs)%floorheight) then
          col = 64
        else if (sectors(bs)%ceilingheight /= sectors(fs)%ceilingheight) then
          col = 231
        else if (cheating /= 0) then
          col = 96
        end if
      end if
      if (col >= 0) call draw_mline(vertexes(v1)%x, vertexes(v1)%y, vertexes(v2)%x, vertexes(v2)%y, col)
    end do
  end subroutine draw_walls

  subroutine draw_shape(shape, n, angle, color, x, y)
    integer(int32), intent(in) :: n, shape(4, n), angle, color, x, y
    integer(int32) :: i, ax, ay, bx, by, c, s, t
    do i = 1, n
      ax = shape(1, i); ay = shape(2, i); bx = shape(3, i); by = shape(4, i)
      if (angle /= 0) then
        c = fcos(angle); s = fsin(angle)
        t = fixedmul(ax, c) - fixedmul(ay, s)
        ay = fixedmul(ax, s) + fixedmul(ay, c)
        ax = t
        t = fixedmul(bx, c) - fixedmul(by, s)
        by = fixedmul(bx, s) + fixedmul(by, c)
        bx = t
      end if
      call draw_mline(ax + x, ay + y, bx + x, by + y, color)
    end do
  end subroutine draw_shape

  subroutine draw_players()
    integer(int32) :: i, col
    integer(int32), parameter :: their(0:3) = [112, 96, 64, 176]
    integer(int32) :: mo
    if (.not. netgame) then
      mo = players(plrn)%mo
      if (mo == 0) return
      if (cheating /= 0) then
        call draw_shape(cheatarrow, 16, mobjs(mo)%angle, 209, mobjs(mo)%x, mobjs(mo)%y)
      else
        call draw_shape(arrow, 7, mobjs(mo)%angle, 209, mobjs(mo)%x, mobjs(mo)%y)
      end if
      return
    end if
    do i = 0, MAXPLAYERS - 1
      if ((deathmatch /= 0 .and. .not. singledemo) .and. i /= plrn) cycle
      if (.not. playeringame(i)) cycle
      if (players(i)%powers(PW_INVISIBILITY) /= 0) then
        col = 246
      else
        col = their(i)
      end if
      mo = players(i)%mo
      if (mo == 0) cycle
      call draw_shape(arrow, 7, mobjs(mo)%angle, col, mobjs(mo)%x, mobjs(mo)%y)
    end do
  end subroutine draw_players

  subroutine draw_things()
    integer(int32) :: i, t
    do i = 0, numsectors - 1
      t = sectors(i)%thinglist
      do while (t /= 0)
        call draw_shape(thing, 3, mobjs(t)%angle, 112, mobjs(t)%x, mobjs(t)%y)
        t = mobjs(t)%snext
      end do
    end do
  end subroutine draw_things

  module procedure am_drawer
    integer(int32) :: i, fx, fy
    if (.not. automapactive) return
    screens(0:F_W-1, 0:F_H-1, 0) = 0_int8
    if (grid) call draw_grid(104)
    call draw_walls()
    call draw_players()
    if (cheating == 2) call draw_things()
    screens(160, 84, 0) = 96_int8
    do i = 0, 9
      if (markx(i) /= -1) then
        fx = cxmtof(markx(i))
        fy = cymtof(marky(i))
        if (fx >= 0 .and. fx <= F_W - 5 .and. fy >= 0 .and. fy <= F_H - 6) call ui_dp(fx, fy, 'AMMNUM' // ui_i1(i))
      end if
    end do
  end procedure am_drawer

end submodule am_map
