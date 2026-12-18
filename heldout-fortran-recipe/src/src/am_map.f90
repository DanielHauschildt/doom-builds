! The automap (chapter 10 section 3).
module am_map
  use iso_fortran_env, only: int8, int32, int64
  use gen_tables
  use m_fixed
  use m_defs
  use m_info
  use p_sim
  use v_video
  implicit none
  integer, parameter :: F_W = 320, F_H = 168
  integer(int32), parameter :: INITSCALEMTOF = 13107     ! 0.2
  integer(int32) :: m_x = 0, m_y = 0, m_w = 0, m_h = 0, m_x2 = 0, m_y2 = 0
  integer(int32) :: min_x = 0, min_y = 0, max_x = 0, max_y = 0, max_w = 0, max_h = 0
  integer(int32) :: min_scale_mtof = 0, max_scale_mtof = 344064
  integer(int32) :: scale_mtof = INITSCALEMTOF, scale_ftom = 0
  integer(int32) :: old_m_x = 0, old_m_y = 0, old_m_w = 0, old_m_h = 0
  integer(int32) :: pan_x = 0, pan_y = 0
  integer(int32) :: mtof_zoommul = FRACUNIT, ftom_zoommul = FRACUNIT
  integer(int32) :: f_oldloc_x = MAXINT, f_oldloc_y = 0
  logical :: followplayer = .true., grid = .false., bigstate = .false.
  integer :: cheating = 0
  integer(int32) :: mark_x(0:9) = -1, mark_y(0:9) = -1
  integer :: markpointnum = 0
  integer :: lastlevel = -1, lastepisode = -1
  integer :: am_plr = 0
  logical :: am_isopen = .false.
  logical :: am_st_refresh = .false.          ! the status bar must be drawn completely
  logical :: am_feed_cheat_pending = .false.  ! cheats get a key 0
  logical :: am_closed_by_game = .false.
  integer :: iddt_prog = 0
  logical :: singledemo_am = .false.
contains

  integer(int32) function ftom(x)
    integer(int32), intent(in) :: x
    ftom = fmul(shiftl(x, 16), scale_ftom)
  end function

  integer(int32) function mtof(x)
    integer(int32), intent(in) :: x
    mtof = shifta(fmul(x, scale_mtof), 16)
  end function

  integer function cxmtof(x)
    integer(int32), intent(in) :: x
    cxmtof = mtof(x - m_x)
  end function

  integer function cymtof(y)
    integer(int32), intent(in) :: y
    cymtof = F_H - mtof(y - m_y)
  end function

  subroutine activate_new_scale()
    m_x = m_x + m_w / 2
    m_y = m_y + m_h / 2
    m_w = ftom(F_W)
    m_h = ftom(F_H)
    m_x = m_x - m_w / 2
    m_y = m_y - m_h / 2
    m_x2 = m_x + m_w
    m_y2 = m_y + m_h
  end subroutine

  subroutine find_min_max()
    integer :: i
    integer(int32) :: a, b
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
    max_w = max_x - min_x
    max_h = max_y - min_y
    a = fdiv(shiftl(F_W, 16), max_w)
    b = fdiv(shiftl(F_H, 16), max_h)
    min_scale_mtof = min(a, b)
    max_scale_mtof = fdiv(shiftl(F_H, 16), 2 * 16 * FRACUNIT)
  end subroutine

  subroutine change_window_loc()
    if (pan_x /= 0 .or. pan_y /= 0) then
      followplayer = .false.
      f_oldloc_x = MAXINT
    end if
    m_x = m_x + pan_x
    m_y = m_y + pan_y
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
  end subroutine

  subroutine init_variables()
    integer :: m, i
    automapactive = .true.
    f_oldloc_x = MAXINT
    pan_x = 0; pan_y = 0
    ftom_zoommul = FRACUNIT; mtof_zoommul = FRACUNIT
    m_w = ftom(F_W)
    m_h = ftom(F_H)
    am_plr = consoleplayer
    if (.not. playeringame(am_plr)) then
      do i = 0, 3
        if (playeringame(i)) then
          am_plr = i
          exit
        end if
      end do
    end if
    m = players(am_plr)%mo
    m_x = mo(m)%x - m_w / 2
    m_y = mo(m)%y - m_h / 2
    call change_window_loc()
    old_m_x = m_x; old_m_y = m_y; old_m_w = m_w; old_m_h = m_h
    am_st_refresh = .true.
  end subroutine

  subroutine am_start()
    if (am_feed_cheat_pending) then
      am_feed_cheat_pending = .false.
    end if
    if (lastlevel /= gamemap .or. lastepisode /= gameepisode) then
      mark_x = -1
      markpointnum = 0
      call find_min_max()
      scale_mtof = fdiv(min_scale_mtof, 45875)
      if (scale_mtof > max_scale_mtof) scale_mtof = min_scale_mtof
      scale_ftom = fdiv(FRACUNIT, scale_mtof)
      lastlevel = gamemap
      lastepisode = gameepisode
    end if
    call init_variables()
    am_isopen = .true.
  end subroutine

  subroutine am_stop()
    automapactive = .false.
    am_isopen = .false.
    viewactive = .true.
  end subroutine

  ! keys while in a level; returns true if used. A cheat key 0 is requested through am_feed_cheat_pending.
  logical function am_responder(t, k) result(used)
    integer, intent(in) :: t, k
    character(len=8) :: nm
    used = .false.
    if (.not. automapactive) then
      if (t == 0 .and. k == 9) then
        if (am_closed_by_game) then
          am_closed_by_game = .false.
          am_feed_cheat_pending = .true.
        end if
        call am_start()
        viewactive = .false.
        used = .true.
      end if
      return
    end if
    if (t == 0) then
      used = .true.
      select case (k)
      case (174)
        if (.not. followplayer) then
          pan_x = ftom(4)
        else
          used = .false.
        end if
      case (172)
        if (.not. followplayer) then
          pan_x = -ftom(4)
        else
          used = .false.
        end if
      case (173)
        if (.not. followplayer) then
          pan_y = ftom(4)
        else
          used = .false.
        end if
      case (175)
        if (.not. followplayer) then
          pan_y = -ftom(4)
        else
          used = .false.
        end if
      case (45)
        mtof_zoommul = 64250
        ftom_zoommul = 66846
      case (61)
        mtof_zoommul = 66846
        ftom_zoommul = 64250
      case (9)
        bigstate = .false.
        viewactive = .true.
        call am_stop()
        am_feed_cheat_pending = .true.
      case (48)
        bigstate = .not. bigstate
        if (bigstate) then
          old_m_x = m_x; old_m_y = m_y; old_m_w = m_w; old_m_h = m_h
          scale_mtof = min_scale_mtof
          scale_ftom = fdiv(FRACUNIT, scale_mtof)
          call activate_new_scale()
        else
          m_w = old_m_w; m_h = old_m_h
          if (.not. followplayer) then
            m_x = old_m_x; m_y = old_m_y
          else
            m_x = mo(players(am_plr)%mo)%x - m_w / 2
            m_y = mo(players(am_plr)%mo)%y - m_h / 2
          end if
          m_x2 = m_x + m_w; m_y2 = m_y + m_h
          scale_mtof = fdiv(shiftl(F_W, 16), m_w)
          scale_ftom = fdiv(FRACUNIT, scale_mtof)
        end if
      case (102)
        followplayer = .not. followplayer
        f_oldloc_x = MAXINT
        if (followplayer) then
          call am_msg(txt('follow mode on'))
        else
          call am_msg(txt('follow mode off'))
        end if
      case (103)
        grid = .not. grid
        if (grid) then
          call am_msg(txt('grid on'))
        else
          call am_msg(txt('grid off'))
        end if
      case (109)
        write(nm, '(i0)') markpointnum
        call am_msg(txt('marked spot') // ' ' // trim(nm))
        mark_x(markpointnum) = m_x + m_w / 2
        mark_y(markpointnum) = m_y + m_h / 2
        markpointnum = mod(markpointnum + 1, 10)
      case (99)
        mark_x = -1
        markpointnum = 0
        call am_msg(txt('marks cleared'))
      case default
        cheating_key: block
          used = .false.
        end block cheating_key
      end select
      if (deathmatch == 0) then
        if (iddt_check(k)) then
          cheating = mod(cheating + 1, 3)
          used = .false.
        end if
      end if
    else
      used = .false.
      select case (k)
      case (174, 172)
        if (.not. followplayer) pan_x = 0
      case (173, 175)
        if (.not. followplayer) pan_y = 0
      case (45, 61)
        mtof_zoommul = FRACUNIT
        ftom_zoommul = FRACUNIT
      end select
    end if
  end function

  logical function iddt_check(k)
    integer, intent(in) :: k
    character(len=:), allocatable :: s
    s = cheat_code(CH_MAP)%s
    iddt_check = .false.
    if (len(s) == 0) return
    if (k == iachar(s(iddt_prog + 1:iddt_prog + 1))) then
      iddt_prog = iddt_prog + 1
    else
      iddt_prog = 0
    end if
    if (iddt_prog == len(s)) then
      iddt_prog = 0
      iddt_check = .true.
    end if
  end function

  subroutine am_msg(s)
    character(len=*), intent(in) :: s
    players(consoleplayer)%message = s
    players(consoleplayer)%hasmessage = .true.
  end subroutine

  subroutine am_ticker()
    integer :: m
    if (.not. automapactive) then
      if (am_isopen) then
        ! closed by a rule of the game
        am_isopen = .false.
        am_feed_cheat_pending = .not. am_closed_by_game
      end if
      return
    end if
    m = players(am_plr)%mo
    if (followplayer .and. m /= 0) then
      if (f_oldloc_x /= mo(m)%x .or. f_oldloc_y /= mo(m)%y) then
        m_x = ftom(mtof(mo(m)%x)) - m_w / 2
        m_y = ftom(mtof(mo(m)%y)) - m_h / 2
        m_x2 = m_x + m_w
        m_y2 = m_y + m_h
        f_oldloc_x = mo(m)%x
        f_oldloc_y = mo(m)%y
      end if
    end if
    if (ftom_zoommul /= FRACUNIT) then
      scale_mtof = fmul(scale_mtof, mtof_zoommul)
      scale_ftom = fdiv(FRACUNIT, scale_mtof)
      if (scale_mtof < min_scale_mtof) then
        scale_mtof = min_scale_mtof
        scale_ftom = fdiv(FRACUNIT, scale_mtof)
      else if (scale_mtof > max_scale_mtof) then
        scale_mtof = max_scale_mtof
        scale_ftom = fdiv(FRACUNIT, scale_mtof)
      end if
      call activate_new_scale()
    end if
    if (pan_x /= 0 .or. pan_y /= 0) call change_window_loc()
  end subroutine

  ! ------------------------------------------------------------------ drawing
  subroutine draw_mline(ax, ay, bx, by, color)
    integer(int32), intent(in) :: ax, ay, bx, by
    integer, intent(in) :: color
    integer :: x1, y1, x2, y2, o1, o2, ox, oy, dx, dy, x, y, sx, sy, d, outside
    integer, parameter :: LEFT = 1, RIGHT = 2, BOTTOM = 4, TOP = 8
    if (ay > m_y2 .and. by > m_y2) return
    if (ay < m_y .and. by < m_y) return
    if (ax > m_x2 .and. bx > m_x2) return
    if (ax < m_x .and. bx < m_x) return
    x1 = cxmtof(ax); y1 = cymtof(ay)
    x2 = cxmtof(bx); y2 = cymtof(by)
    o1 = outcode(x1, y1); o2 = outcode(x2, y2)
    if (iand(o1, o2) /= 0) return
    do while (ior(o1, o2) /= 0)
      if (o1 /= 0) then
        outside = o1
      else
        outside = o2
      end if
      if (iand(outside, TOP) /= 0) then
        dy = y1 - y2; dx = x2 - x1
        ox = x1 + (dx * y1) / dy
        oy = 0
      else if (iand(outside, BOTTOM) /= 0) then
        dy = y1 - y2; dx = x2 - x1
        ox = x1 + (dx * (y1 - F_H)) / dy
        oy = F_H - 1
      else if (iand(outside, RIGHT) /= 0) then
        dy = y2 - y1; dx = x2 - x1
        oy = y1 + (dy * (F_W - 1 - x1)) / dx
        ox = F_W - 1
      else
        dy = y2 - y1; dx = x2 - x1
        oy = y1 + (dy * (-x1)) / dx
        ox = 0
      end if
      if (outside == o1) then
        x1 = ox; y1 = oy
        o1 = outcode(x1, y1)
      else
        x2 = ox; y2 = oy
        o2 = outcode(x2, y2)
      end if
      if (iand(o1, o2) /= 0) return
    end do
    ! Bresenham
    dx = x2 - x1; sx = merge(-1, 1, dx < 0); ax_: block
    end block ax_
    dx = 2 * abs(dx)
    dy = y2 - y1; sy = merge(-1, 1, dy < 0)
    dy = 2 * abs(dy)
    x = x1; y = y1
    if (dx > dy) then
      d = dy - dx / 2
      do
        call putpix(x, y, color)
        if (x == x2) return
        if (d >= 0) then
          y = y + sy
          d = d - dx
        end if
        x = x + sx
        d = d + dy
      end do
    else
      d = dx - dy / 2
      do
        call putpix(x, y, color)
        if (y == y2) return
        if (d >= 0) then
          x = x + sx
          d = d - dy
        end if
        y = y + sy
        d = d + dx
      end do
    end if
  contains
    integer function outcode(px, py)
      integer, intent(in) :: px, py
      outcode = 0
      if (py < 0) then
        outcode = TOP
      else if (py >= F_H) then
        outcode = BOTTOM
      end if
      if (px < 0) then
        outcode = ior(outcode, LEFT)
      else if (px >= F_W) then
        outcode = ior(outcode, RIGHT)
      end if
    end function
  end subroutine

  subroutine putpix(x, y, c)
    integer, intent(in) :: x, y, c
    if (x < 0 .or. x >= F_W .or. y < 0 .or. y >= F_H) return
    screen(y * SCREENWIDTH + x) = int(c, int8)
  end subroutine

  subroutine draw_grid()
    integer(int32) :: x, y, start, endv
    start = m_x
    if (mod(start - bmaporgx, shiftl(MAPBLOCKUNITS, 16)) /= 0) &
      start = start + shiftl(MAPBLOCKUNITS, 16) - mod(start - bmaporgx, shiftl(MAPBLOCKUNITS, 16))
    endv = m_x + m_w
    x = start
    do while (x < endv)
      call draw_mline(x, m_y, x, m_y + m_h, 104)
      x = x + shiftl(MAPBLOCKUNITS, 16)
    end do
    start = m_y
    if (mod(start - bmaporgy, shiftl(MAPBLOCKUNITS, 16)) /= 0) &
      start = start + shiftl(MAPBLOCKUNITS, 16) - mod(start - bmaporgy, shiftl(MAPBLOCKUNITS, 16))
    endv = m_y + m_h
    y = start
    do while (y < endv)
      call draw_mline(m_x, y, m_x + m_w, y, 104)
      y = y + shiftl(MAPBLOCKUNITS, 16)
    end do
  end subroutine

  subroutine draw_walls()
    integer :: i, c, fs, bs
    integer(int32) :: ax, ay, bx, by
    do i = 0, numlines - 1
      ax = vertexes(lines(i)%v1)%x; ay = vertexes(lines(i)%v1)%y
      bx = vertexes(lines(i)%v2)%x; by = vertexes(lines(i)%v2)%y
      fs = lines(i)%frontsector; bs = lines(i)%backsector
      c = -1
      if (cheating /= 0 .or. iand(lines(i)%flags, 256) /= 0) then
        if (iand(lines(i)%flags, 128) /= 0 .and. cheating == 0) cycle
        if (bs < 0) then
          c = 176
        else if (lines(i)%special == 39) then
          c = 184
        else if (iand(lines(i)%flags, 32) /= 0) then
          c = 176
        else if (sectors(bs)%floorheight /= sectors(fs)%floorheight) then
          c = 64
        else if (sectors(bs)%ceilingheight /= sectors(fs)%ceilingheight) then
          c = 231
        else if (cheating /= 0) then
          c = 96
        end if
      else if (players(am_plr)%powers(PW_ALLMAP) /= 0) then
        if (iand(lines(i)%flags, 128) == 0) c = 99
      end if
      if (c >= 0) call draw_mline(ax, ay, bx, by, c)
    end do
  end subroutine

  subroutine draw_shape(xs, ys, n, angle, x, y, color)
    integer, intent(in) :: n, color
    integer(int32), intent(in) :: xs(2 * n), ys(2 * n), angle, x, y
    integer :: i
    integer(int32) :: px(2), py(2), tx, ty
    integer :: k
    do i = 0, n - 1
      do k = 1, 2
        tx = xs(2 * i + k); ty = ys(2 * i + k)
        if (angle /= 0) then
          px(k) = fmul(tx, finecosine(fineidx(angle))) - fmul(ty, finesine(fineidx(angle)))
          py(k) = fmul(tx, finesine(fineidx(angle))) + fmul(ty, finecosine(fineidx(angle)))
        else
          px(k) = tx; py(k) = ty
        end if
        px(k) = px(k) + x; py(k) = py(k) + y
      end do
      call draw_mline(px(1), py(1), px(2), py(2), color)
    end do
  end subroutine

  subroutine draw_players()
    integer(int32), parameter :: AX(14) = [-1048576, 1198372, 1198372, 599186, 1198372, 599186, -1048576, -1348168, &
         -1048576, -1348168, -748983, -1048576, -748983, -1048576]
    integer(int32), parameter :: AY(14) = [0, 0, 0, 299593, 0, -299593, 0, 299593, 0, -299593, 0, 299593, 0, -299593]
    integer(int32), parameter :: CX(32) = [-1048576, 1198372, 1198372, 599186, 1198372, 599186, -1048576, -1348168, &
         -1048576, -1348168, -748983, -1048576, -748983, -1048576, -599186, -599186, -599186, -399458, -399458, -399458, &
         -199728, -199728, -199728, 0, 0, 0, 199728, 199728, 199728, 237177, 237177, 319565]
    integer(int32), parameter :: CY(32) = [0, 0, 0, 199728, 0, -199728, 0, 199728, 0, -199728, 0, 199728, 0, -199728, &
         0, -199728, -199728, -199728, -199728, 299593, 0, -199728, -199728, -199728, -199728, 299593, 299593, -171196, &
         -171196, -208645, -208645, -171196]
    integer, parameter :: COLORS(0:3) = [112, 96, 64, 176]
    integer :: i, m, c
    if (.not. netgame .or. (deathmatch /= 0 .and. .not. singledemo_am)) then
      m = players(am_plr)%mo
      if (cheating /= 0) then
        call draw_shape(CX, CY, 16, mo(m)%angle, mo(m)%x, mo(m)%y, 209)
      else
        call draw_shape(AX, AY, 7, mo(m)%angle, mo(m)%x, mo(m)%y, 209)
      end if
      return
    end if
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      m = players(i)%mo
      if (m == 0) cycle
      if (players(i)%powers(PW_INVIS) /= 0) then
        c = 246
      else
        c = COLORS(i)
      end if
      call draw_shape(AX, AY, 7, mo(m)%angle, mo(m)%x, mo(m)%y, c)
    end do
  end subroutine

  subroutine draw_things()
    integer(int32), parameter :: TX(6) = [-524288, 1048576, 1048576, -524288, -524288, -524288]
    integer(int32), parameter :: TY(6) = [-734000, 0, 0, 734000, 734000, -734000]
    integer :: s, t
    do s = 0, numsectors - 1
      t = sectors(s)%thinglist
      do while (t /= 0)
        call draw_shape(TX, TY, 3, mo(t)%angle, mo(t)%x, mo(t)%y, 112)
        t = mo(t)%snext
      end do
    end do
  end subroutine

  subroutine draw_marks()
    integer :: i, fx, fy, l
    character(len=8) :: nm
    do i = 0, 9
      if (mark_x(i) == -1) cycle
      fx = cxmtof(mark_x(i))
      fy = cymtof(mark_y(i))
      if (fx >= 0 .and. fx <= F_W - 5 .and. fy >= 0 .and. fy <= F_H - 6) then
        write(nm, '(a,i1)') 'AMMNUM', i
        l = get_num_for_name(trim(nm))
        call v_draw_patch(fx, fy, l)
      end if
    end do
  end subroutine

  subroutine am_drawer()
    if (.not. automapactive) return
    screen(0:F_W * F_H - 1) = 0
    if (grid) call draw_grid()
    call draw_walls()
    call draw_players()
    if (cheating == 2) call draw_things()
    call putpix(F_W / 2, F_H / 2, 96)
    call draw_marks()
  end subroutine
end module am_map
