! Automap (spec chapter 10 §10.3)
module m_am
  use m_state
  use m_video
  use m_strings
  implicit none
  private
  public :: AM_Stop, AM_Ticker, AM_Drawer, AM_Responder, am_cheating, KEY_LEFTARROW, KEY_RIGHTARROW, KEY_UPARROW, KEY_DOWNARROW, KEY_TAB
  integer, parameter :: f_w=320, f_h=168
  integer, parameter :: KEY_TAB=9, KEY_LEFTARROW=int(z'AC'), KEY_UPARROW=int(z'AD'), KEY_RIGHTARROW=int(z'AE'), KEY_DOWNARROW=int(z'AF')
  integer, parameter :: M_ZOOMIN=66846, M_ZOOMOUT=64250
  integer, save :: m_x=0, m_y=0, m_w=0, m_h=0, m_x2=0, m_y2=0, min_x=0, min_y=0, max_x=0, max_y=0
  integer, save :: min_scale=0, max_scale=0, scale_mtof=13107, scale_ftom=0, mtof_zoom=65536, ftom_zoom=65536
  integer, save :: old_x=0, old_y=0, old_w=0, old_h=0, oldloc_x=MAXINT, oldloc_y=0, pan_x=0, pan_y=0
  integer, save :: lastmap=-1, lastepi=-1, am_plr=0, markpoints(2,0:9)=-1, marknum=0, am_cheating=0
  logical, save :: am_stopped=.true., followplayer=.true., grid=.false., bigstate=.false.
  integer, parameter :: R = 1198372                 ! 8*PLAYERRADIUS/7
  integer, parameter :: arrow(4,7) = reshape([ &
    -R+R/8,0, R,0,  R,0, R-R/2,R/4,  R,0, R-R/2,-R/4,  -R+R/8,0, -R-R/8,R/4,  -R+R/8,0, -R-R/8,-R/4, &
    -R+3*R/8,0, -R+R/8,R/4,  -R+3*R/8,0, -R+R/8,-R/4], [4,7])
  integer, parameter :: cheat_arrow(4,16) = reshape([ &
    -R+R/8,0, R,0,  R,0, R-R/2,R/6,  R,0, R-R/2,-R/6,  -R+R/8,0, -R-R/8,R/6,  -R+R/8,0, -R-R/8,-R/6, &
    -R+3*R/8,0, -R+R/8,R/6,  -R+3*R/8,0, -R+R/8,-R/6,  -R/2,0, -R/2,-R/6,  -R/2,-R/6, -R/2+R/6,-R/6, &
    -R/2+R/6,-R/6, -R/2+R/6,R/4,  -R/6,0, -R/6,-R/6,  -R/6,-R/6, 0,-R/6,  0,-R/6, 0,R/4,  R/6,R/4, R/6,-R/7, &
    R/6,-R/7, R/6+R/32,-R/7-R/32,  R/6+R/32,-R/7-R/32, R/6+R/10,-R/7], [4,16])
  integer, parameter :: thing_tri(4,3) = reshape([-32768,-45875,65536,0, 65536,0,-32768,45875, -32768,45875,-32768,-45875], [4,3])
contains
  pure integer function MTOF(x)
    integer, intent(in) :: x
    MTOF = shifta(FixedMul(x, scale_mtof), 16)
  end function
  pure integer function FTOM(x)
    integer, intent(in) :: x
    FTOM = FixedMul(x*65536, scale_ftom)
  end function

  subroutine AM_Stop()
    automapactive = .false.
    am_stopped = .true.
  end subroutine

  subroutine AM_Start()
    integer :: i
    if (.not. am_stopped) call AM_Stop()
    am_stopped = .false.
    if (lastmap /= gamemap .or. lastepi /= gameepisode) then
      call level_init()
      lastmap = gamemap; lastepi = gameepisode
    end if
    automapactive = .true.
    oldloc_x = MAXINT
    pan_x = 0; pan_y = 0; mtof_zoom = FRACUNIT; ftom_zoom = FRACUNIT
    m_w = FTOM(f_w); m_h = FTOM(f_h)
    am_plr = consoleplayer
    if (.not. playeringame(am_plr)) then
      do i = 0, 3
        if (playeringame(i)) exit
      end do
      am_plr = min(i, 3)
    end if
    m_x = players(am_plr)%mo%x - m_w/2
    m_y = players(am_plr)%mo%y - m_h/2
    call change_loc()
    old_x = m_x; old_y = m_y; old_w = m_w; old_h = m_h
  end subroutine

  subroutine level_init()
    integer :: i, k, x, y, a, b
    markpoints = -1; marknum = 0
    min_x = MAXINT; min_y = MAXINT; max_x = -MAXINT; max_y = -MAXINT
    do i = 0, numlines-1
      do k = 1, 2
        x = merge(lines(i)%x1, lines(i)%x2, k == 1); y = merge(lines(i)%y1, lines(i)%y2, k == 1)
        min_x = min(min_x, x); max_x = max(max_x, x); min_y = min(min_y, y); max_y = max(max_y, y)
      end do
    end do
    a = FixedDiv(f_w*65536, max_x - min_x); b = FixedDiv(f_h*65536, max_y - min_y)
    min_scale = min(a, b)
    max_scale = FixedDiv(f_h*65536, 2*16*65536)
    scale_mtof = FixedDiv(min_scale, 45875)
    if (scale_mtof > max_scale) scale_mtof = min_scale
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof)
  end subroutine

  subroutine set_corner()
    m_x2 = m_x + m_w; m_y2 = m_y + m_h
  end subroutine

  subroutine change_loc()
    if (pan_x /= 0 .or. pan_y /= 0) then
      followplayer = .false.; oldloc_x = MAXINT
    end if
    m_x = m_x + pan_x; m_y = m_y + pan_y
    if (m_x + m_w/2 > max_x) then
      m_x = max_x - m_w/2
    else if (m_x + m_w/2 < min_x) then
      m_x = min_x - m_w/2
    end if
    if (m_y + m_h/2 > max_y) then
      m_y = max_y - m_h/2
    else if (m_y + m_h/2 < min_y) then
      m_y = min_y - m_h/2
    end if
    call set_corner()
  end subroutine

  subroutine set_scale(s)
    integer, intent(in) :: s
    scale_mtof = s
    scale_ftom = FixedDiv(FRACUNIT, scale_mtof)
    m_x = m_x + m_w/2; m_y = m_y + m_h/2
    m_w = FTOM(f_w); m_h = FTOM(f_h)
    m_x = m_x - m_w/2; m_y = m_y - m_h/2
    call set_corner()
  end subroutine

  logical function AM_Responder(down, key) result(rc)
    logical, intent(in) :: down
    integer, intent(in) :: key
    rc = .false.
    if (.not. automapactive) then
      if (down .and. key == KEY_TAB) then
        call AM_Start()
        viewactive = .false.
        rc = .true.
      end if
      return
    end if
    if (.not. down) then
      if (.not. followplayer) then
        if (key == KEY_RIGHTARROW .or. key == KEY_LEFTARROW) pan_x = 0
        if (key == KEY_UPARROW .or. key == KEY_DOWNARROW) pan_y = 0
      end if
      if (key == iachar('-') .or. key == iachar('=')) then
        mtof_zoom = FRACUNIT; ftom_zoom = FRACUNIT
      end if
      return
    end if
    rc = .true.
    select case (key)
    case (KEY_RIGHTARROW); if (followplayer) rc = .false.; if (rc) pan_x = FTOM(4)
    case (KEY_LEFTARROW); if (followplayer) rc = .false.; if (rc) pan_x = -FTOM(4)
    case (KEY_UPARROW); if (followplayer) rc = .false.; if (rc) pan_y = FTOM(4)
    case (KEY_DOWNARROW); if (followplayer) rc = .false.; if (rc) pan_y = -FTOM(4)
    case (45); mtof_zoom = M_ZOOMOUT; ftom_zoom = M_ZOOMIN
    case (61); mtof_zoom = M_ZOOMIN; ftom_zoom = M_ZOOMOUT
    case (KEY_TAB); bigstate = .false.; viewactive = .true.; call AM_Stop()
    case (48)
      bigstate = .not. bigstate
      if (bigstate) then
        old_x = m_x; old_y = m_y; old_w = m_w; old_h = m_h
        call set_scale(min_scale)
      else
        m_w = old_w; m_h = old_h
        if (.not. followplayer) then
          m_x = old_x; m_y = old_y
        else
          m_x = players(am_plr)%mo%x - m_w/2; m_y = players(am_plr)%mo%y - m_h/2
        end if
        call set_corner()
        scale_mtof = FixedDiv(f_w*65536, m_w)
        scale_ftom = FixedDiv(FRACUNIT, scale_mtof)
      end if
    case (102)
      followplayer = .not. followplayer; oldloc_x = MAXINT
      call set_message(am_plr, trim(strtab(merge(str_AMSTR_FOLLOWON, str_AMSTR_FOLLOWOFF, followplayer))))
    case (103)
      grid = .not. grid
      call set_message(am_plr, trim(strtab(merge(str_AMSTR_GRIDON, str_AMSTR_GRIDOFF, grid))))
    case (109)
      call set_message(am_plr, trim(strtab(str_AMSTR_MARKEDSPOT))//' '//itoa(marknum))
      markpoints(1,marknum) = m_x + m_w/2; markpoints(2,marknum) = m_y + m_h/2
      marknum = mod(marknum + 1, 10)
    case (99)
      markpoints = -1; marknum = 0
      call set_message(am_plr, trim(strtab(str_AMSTR_MARKSCLEARED)))
    case default; rc = .false.
    end select
  end function

  subroutine AM_Ticker()
    type(mobj_t), pointer :: mo
    integer :: s
    if (.not. automapactive) return
    if (followplayer) then
      mo => players(am_plr)%mo
      if (oldloc_x /= mo%x .or. oldloc_y /= mo%y) then
        m_x = FTOM(MTOF(mo%x)) - m_w/2; m_y = FTOM(MTOF(mo%y)) - m_h/2
        call set_corner()
        oldloc_x = mo%x; oldloc_y = mo%y
      end if
    end if
    if (ftom_zoom /= FRACUNIT) then
      s = FixedMul(scale_mtof, mtof_zoom)
      call set_scale(max(min_scale, min(max_scale, s)))
    end if
    if (pan_x /= 0 .or. pan_y /= 0) call change_loc()
  end subroutine

  subroutine AM_Drawer()
    integer :: i, x, y, f, b, col, w
    integer, parameter :: BLK = 128*65536, pcol(0:3) = [112, 96, 64, 176]
    type(mobj_t), pointer :: t
    if (.not. automapactive) return
    screens(0:f_w*f_h-1, 0) = 0
    if (grid) then
      x = m_x
      if (mod(x - bmaporgx, BLK) /= 0) x = x + BLK - mod(x - bmaporgx, BLK)
      do while (x < m_x + m_w)
        call mline(x, m_y, x, m_y + m_h, 104); x = x + BLK
      end do
      y = m_y
      if (mod(y - bmaporgy, BLK) /= 0) y = y + BLK - mod(y - bmaporgy, BLK)
      do while (y < m_y + m_h)
        call mline(m_x, y, m_x + m_w, y, 104); y = y + BLK
      end do
    end if
    do i = 0, numlines-1
      associate (l => lines(i))
        if (am_cheating /= 0 .or. iand(l%flags, ML_MAPPED) /= 0) then
          if (iand(l%flags, ML_DONTDRAW) /= 0 .and. am_cheating == 0) cycle
          f = l%front; b = l%back
          if (b < 0) then
            col = 176
          else if (l%special == 39) then
            col = 184
          else if (iand(l%flags, ML_SECRET) /= 0) then
            col = 176
          else if (sectors(b)%floorheight /= sectors(f)%floorheight) then
            col = 64
          else if (sectors(b)%ceilingheight /= sectors(f)%ceilingheight) then
            col = 231
          else if (am_cheating /= 0) then
            col = 96
          else
            cycle
          end if
        else if (players(am_plr)%powers(pw_allmap) /= 0) then
          if (iand(l%flags, ML_DONTDRAW) /= 0) cycle
          col = 99
        else
          cycle
        end if
        call mline(l%x1, l%y1, l%x2, l%y2, col)
      end associate
    end do
    if (.not. netgame) then
      if (am_cheating /= 0) then
        call character(cheat_arrow, 0, players(am_plr)%mo, 209)
      else
        call character(arrow, 0, players(am_plr)%mo, 209)
      end if
    else
      do i = 0, 3
        if (deathmatch /= 0 .and. .not. singledemo .and. i /= am_plr) cycle
        if (.not. playeringame(i)) cycle
        call character(arrow, 0, players(i)%mo, merge(246, pcol(i), players(i)%powers(pw_invisibility) /= 0))
      end do
    end if
    if (am_cheating == 2) then
      do i = 0, numsectors-1
        t => sectors(i)%thinglist
        do while (associated(t))
          call character(thing_tri, 16*65536, t, 112)
          t => t%snext
        end do
      end do
    end if
    screens((f_w*(f_h+1))/2, 0) = 96
    do i = 0, 9
      if (markpoints(1,i) == -1) cycle
      x = MTOF(markpoints(1,i) - m_x); y = f_h - MTOF(markpoints(2,i) - m_y)
      w = W_CheckNumForName('AMMNUM'//achar(48+i))
      if (x >= 0 .and. x <= f_w-5 .and. y >= 0 .and. y <= f_h-6) call V_DrawPatch(x, y, 0, w)
    end do
  end subroutine

  subroutine character(ln, scale, mo, color)
    integer, intent(in) :: ln(:,:), scale, color
    type(mobj_t), intent(in) :: mo
    integer :: i, k, p(4), x, y, a
    do i = 1, size(ln, 2)
      p = ln(:,i)
      do k = 1, 3, 2
        x = p(k); y = p(k+1)
        if (scale /= 0) then
          x = FixedMul(scale, x); y = FixedMul(scale, y)
        end if
        if (mo%angle /= 0) then
          a = shiftr(mo%angle, 19)
          p(k) = FixedMul(x, finecos(a)) - FixedMul(y, finesine(a))
          p(k+1) = FixedMul(x, finesine(a)) + FixedMul(y, finecos(a))
        else
          p(k) = x; p(k+1) = y
        end if
        p(k) = p(k) + mo%x; p(k+1) = p(k+1) + mo%y
      end do
      call mline(p(1), p(2), p(3), p(4), color)
    end do
  end subroutine

  ! outcode of a frame buffer point: LEFT=1 RIGHT=2 BOTTOM=4 TOP=8
  pure integer function outcode(x, y) result(c)
    integer, intent(in) :: x, y
    c = 0
    if (y < 0) then
      c = 8
    else if (y >= f_h) then
      c = 4
    end if
    if (x < 0) then
      c = c + 1
    else if (x >= f_w) then
      c = c + 2
    end if
  end function

  subroutine mline(ax, ay, bx, by, color)
    integer, intent(in) :: ax, ay, bx, by, color
    integer :: x1, y1, x2, y2, o1, o2, o, tx, ty, dx, dy, sx, sy, d, ix, iy
    if (ay > m_y2 .and. by > m_y2) return
    if (ay < m_y .and. by < m_y) return
    if (ax < m_x .and. bx < m_x) return
    if (ax > m_x2 .and. bx > m_x2) return
    x1 = MTOF(ax - m_x); y1 = f_h - MTOF(ay - m_y)
    x2 = MTOF(bx - m_x); y2 = f_h - MTOF(by - m_y)
    o1 = outcode(x1, y1); o2 = outcode(x2, y2)
    if (iand(o1, o2) /= 0) return
    do while (ior(o1, o2) /= 0)
      o = merge(o1, o2, o1 /= 0)
      if (iand(o, 8) /= 0) then
        tx = x1 + ((x2-x1)*y1)/(y1-y2); ty = 0
      else if (iand(o, 4) /= 0) then
        tx = x1 + ((x2-x1)*(y1-f_h))/(y1-y2); ty = f_h - 1
      else if (iand(o, 2) /= 0) then
        ty = y1 + ((y2-y1)*(f_w-1-x1))/(x2-x1); tx = f_w - 1
      else
        ty = y1 + ((y2-y1)*(-x1))/(x2-x1); tx = 0
      end if
      if (o == o1) then
        x1 = tx; y1 = ty; o1 = outcode(x1, y1)
      else
        x2 = tx; y2 = ty; o2 = outcode(x2, y2)
      end if
      if (iand(o1, o2) /= 0) return
    end do
    dx = 2*abs(x2-x1); sx = merge(-1, 1, x2 < x1)
    dy = 2*abs(y2-y1); sy = merge(-1, 1, y2 < y1)
    ix = x1; iy = y1
    if (dx > dy) then
      d = dy - dx/2
      do
        screens(iy*320+ix, 0) = color
        if (ix == x2) return
        if (d >= 0) then
          iy = iy + sy; d = d - dx
        end if
        ix = ix + sx; d = d + dy
      end do
    else
      d = dx - dy/2
      do
        screens(iy*320+ix, 0) = color
        if (iy == y2) return
        if (d >= 0) then
          ix = ix + sx; d = d - dy
        end if
        iy = iy + sy; d = d + dx
      end do
    end if
  end subroutine
end module m_am
