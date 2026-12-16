! The automap (chapter 10 section 3)
module automap
  use state
  use video
  use cheat
  use statusbar, only: st_full
  implicit none
  private
  public :: am_responder, am_ticker, am_drawer, am_stop

  integer, parameter :: fw = 320, fh = 168
  integer, save :: mx = 0, my = 0, mx2 = 0, my2 = 0, mw = 0, mh = 0
  integer, save :: oldx = 0, oldy = 0, oldw = 0, oldh = 0
  integer, save :: minx = 0, miny = 0, maxx = 0, maxy = 0
  integer, save :: scale = 13107, invscale = 327680, minscale = 0
  integer, parameter :: maxscale = 344064, zoomin = 66846, zoomout = 64250
  integer, save :: zoom = fracunit, panx = 0, pany = 0
  integer, save :: lastlevel = -1, lastepisode = -1
  integer, save :: whox = 0, whoy = 0, who = 0
  logical, save :: whovalid = .false.
  logical, save :: follow = .true., grid = .false., overview = .false., stopped = .true.
  integer, save :: cheating = 0
  integer, save :: markx(0:9) = -1, marky(0:9) = 0, marknum = 0

contains

  pure integer function ftom(x)
    integer, intent(in) :: x
    ftom = fmul(shiftl(x, 16), invscale)
  end function
  pure integer function mtof(x)
    integer, intent(in) :: x
    mtof = shifta(fmul(x, scale), 16)
  end function

  subroutine set_scale(s)
    integer, intent(in) :: s
    scale = s
    invscale = fdiv(fracunit, scale)
  end subroutine

  subroutine rescale()
    mx = mx + mw/2; my = my + mh/2
    mw = ftom(fw); mh = ftom(fh)
    mx = mx - mw/2; my = my - mh/2
    mx2 = mx + mw; my2 = my + mh
  end subroutine

  subroutine level_init()
    integer :: i
    markx = -1
    marknum = 0
    minx = maxint; miny = maxint; maxx = -maxint; maxy = -maxint
    do i = 0, numverts - 1
      if (vx(i) < minx) then
        minx = vx(i)
      else if (vx(i) > maxx) then
        maxx = vx(i)
      end if
      if (vy(i) < miny) then
        miny = vy(i)
      else if (vy(i) > maxy) then
        maxy = vy(i)
      end if
    end do
    minscale = min(fdiv(shiftl(fw, 16), maxx - minx), fdiv(shiftl(fh, 16), maxy - miny))
    call set_scale(fdiv(minscale, 45875))
    if (scale > maxscale) call set_scale(minscale)
  end subroutine

  subroutine am_start()
    if (.not. stopped) call am_stop()
    stopped = .false.
    if (lastlevel /= gamemap .or. lastepisode /= gameepisode) then
      call level_init()
      lastlevel = gamemap
      lastepisode = gameepisode
    end if
    automapactive = .true.
    whovalid = .false.
    panx = 0; pany = 0; zoom = fracunit
    mw = ftom(fw); mh = ftom(fh)
    who = consoleplayer
    if (.not. playeringame(who)) then
      do who = 0, 3
        if (playeringame(who)) exit
      end do
      who = min(3, who)
    end if
    mx = players(who)%mo%x - mw/2
    my = players(who)%mo%y - mh/2
    call move_window()
    oldx = mx; oldy = my; oldw = mw; oldh = mh
    st_full = .true.
  end subroutine

  subroutine am_stop()
    automapactive = .false.
    stopped = .true.
    call cheat_key(0)
  end subroutine

  subroutine move_window()
    if (panx /= 0 .or. pany /= 0) then
      follow = .false.
      whovalid = .false.
    end if
    mx = mx + panx
    my = my + pany
    if (mx + mw/2 > maxx) then
      mx = maxx - mw/2
    else if (mx + mw/2 < minx) then
      mx = minx - mw/2
    end if
    if (my + mh/2 > maxy) then
      my = maxy - mh/2
    else if (my + mh/2 < miny) then
      my = miny - mh/2
    end if
    mx2 = mx + mw; my2 = my + mh
  end subroutine

  subroutine am_ticker()
    integer :: s
    if (.not. automapactive) return
    associate (mo => players(who)%mo)
      if (follow) then
        if (.not. whovalid .or. whox /= mo%x .or. whoy /= mo%y) then
          mx = ftom(mtof(mo%x)) - mw/2
          my = ftom(mtof(mo%y)) - mh/2
          mx2 = mx + mw; my2 = my + mh
          whox = mo%x; whoy = mo%y
          whovalid = .true.
        end if
      end if
    end associate
    if (zoom /= fracunit) then
      s = fmul(scale, zoom)
      call set_scale(max(minscale, min(maxscale, s)))
      call rescale()
    end if
    if (panx /= 0 .or. pany /= 0) call move_window()
  end subroutine

  logical function am_responder(ev) result(eaten)
    type(event_t), intent(in) :: ev
    eaten = .false.
    if (ev%kind == ev_mouse) return
    if (.not. automapactive) then
      if (ev%kind == ev_down .and. ev%a == key_tab) then
        call am_start()
        viewactive = .false.
        eaten = .true.
      end if
      return
    end if
    if (ev%kind == ev_up) then
      select case (ev%a)
      case (key_right, key_left); if (.not. follow) panx = 0
      case (key_up, key_down); if (.not. follow) pany = 0
      case (iachar('='), iachar('-')); zoom = fracunit
      end select
      return
    end if
    eaten = .true.
    select case (ev%a)
    case (key_right)
      if (follow) then
        eaten = .false.
      else
        panx = ftom(4)
      end if
    case (key_left)
      if (follow) then
        eaten = .false.
      else
        panx = -ftom(4)
      end if
    case (key_up)
      if (follow) then
        eaten = .false.
      else
        pany = ftom(4)
      end if
    case (key_down)
      if (follow) then
        eaten = .false.
      else
        pany = -ftom(4)
      end if
    case (iachar('-')); zoom = zoomout
    case (iachar('=')); zoom = zoomin
    case (key_tab)
      overview = .false.
      viewactive = .true.
      call am_stop()
    case (iachar('0'))
      overview = .not. overview
      if (overview) then
        oldx = mx; oldy = my; oldw = mw; oldh = mh
        call set_scale(minscale)
        call rescale()
      else
        mw = oldw; mh = oldh
        if (follow) then
          mx = players(who)%mo%x - mw/2
          my = players(who)%mo%y - mh/2
        else
          mx = oldx; my = oldy
        end if
        mx2 = mx + mw; my2 = my + mh
        call set_scale(fdiv(shiftl(fw, 16), mw))
      end if
    case (iachar('f'))
      follow = .not. follow
      whovalid = .false.
      if (follow) then
        call set_message(who, txt('follow mode on'))
      else
        call set_message(who, txt('follow mode off'))
      end if
    case (iachar('g'))
      grid = .not. grid
      if (grid) then
        call set_message(who, txt('grid on'))
      else
        call set_message(who, txt('grid off'))
      end if
    case (iachar('m'))
      call set_message(who, txt('marked spot') // ' ' // itoa(marknum))
      markx(marknum) = mx + mw/2
      marky(marknum) = my + mh/2
      marknum = mod(marknum + 1, 10)
    case (iachar('c'))
      markx = -1
      marknum = 0
      call set_message(who, txt('marks cleared'))
    case default; eaten = .false.
    end select
    if (deathmatch == 0 .or. version <= v_18) then
      if (check_cheat(cheats(cht_map), ev%a)) then
        eaten = .false.
        cheating = mod(cheating + 1, 3)
      end if
    end if
  end function

  ! ------------------------------------------------------------ drawing

  subroutine map_line(ax, ay, bx, by, color)
    integer, intent(in) :: ax, ay, bx, by, color
    integer :: x1, y1, x2, y2, o1, o2, o, tx, ty, a, b, d, sx, sy, x, y
    if (ay > my2 .and. by > my2) return
    if (ay < my .and. by < my) return
    if (ax < mx .and. bx < mx) return
    if (ax > mx2 .and. bx > mx2) return
    x1 = mtof(ax - mx); y1 = fh - mtof(ay - my)
    x2 = mtof(bx - mx); y2 = fh - mtof(by - my)
    o1 = outcode(x1, y1); o2 = outcode(x2, y2)
    if (iand(o1, o2) /= 0) return
    do while (ior(o1, o2) /= 0)
      o = merge(o1, o2, o1 /= 0)
      if (iand(o, 8) /= 0) then
        tx = x1 + (x2 - x1)*y1/(y1 - y2)
        ty = 0
      else if (iand(o, 4) /= 0) then
        tx = x1 + (x2 - x1)*(y1 - fh)/(y1 - y2)
        ty = fh - 1
      else if (iand(o, 2) /= 0) then
        ty = y1 + (y2 - y1)*(fw - 1 - x1)/(x2 - x1)
        tx = fw - 1
      else
        ty = y1 + (y2 - y1)*(0 - x1)/(x2 - x1)
        tx = 0
      end if
      if (o == o1) then
        x1 = tx; y1 = ty
        o1 = outcode(x1, y1)
      else
        x2 = tx; y2 = ty
        o2 = outcode(x2, y2)
      end if
      if (iand(o1, o2) /= 0) return
    end do
    a = 2*abs(x2 - x1); b = 2*abs(y2 - y1)
    sx = merge(-1, 1, x2 < x1); sy = merge(-1, 1, y2 < y1)
    x = x1; y = y1
    if (a > b) then
      d = b - a/2
      do
        scr(y*320 + x) = color
        if (x == x2) return
        if (d >= 0) then
          y = y + sy
          d = d - a
        end if
        x = x + sx
        d = d + b
      end do
    else
      d = a - b/2
      do
        scr(y*320 + x) = color
        if (y == y2) return
        if (d >= 0) then
          x = x + sx
          d = d - b
        end if
        y = y + sy
        d = d + a
      end do
    end if
  end subroutine

  pure integer function outcode(x, y) result(o)
    integer, intent(in) :: x, y
    o = 0
    if (y < 0) then
      o = 8
    else if (y >= fh) then
      o = 4
    end if
    if (x < 0) then
      o = ior(o, 1)
    else if (x >= fw) then
      o = ior(o, 2)
    end if
  end function

  subroutine draw_shape(shape, ang, x, y, color)
    integer, intent(in) :: shape(:,:), ang, x, y, color
    integer :: i
    do i = 1, size(shape, 2)
      call map_line(x + rx(shape(1,i), shape(2,i)), y + ry(shape(1,i), shape(2,i)), &
        x + rx(shape(3,i), shape(4,i)), y + ry(shape(3,i), shape(4,i)), color)
    end do
  contains
    integer function rx(a, b)
      integer, intent(in) :: a, b
      rx = a
      if (ang /= 0) rx = fmul(a, acos32(ang)) - fmul(b, asin32(ang))
    end function
    integer function ry(a, b)
      integer, intent(in) :: a, b
      ry = b
      if (ang /= 0) ry = fmul(a, asin32(ang)) + fmul(b, acos32(ang))
    end function
  end subroutine

  subroutine am_drawer()
    integer, parameter :: arrow(4,7) = reshape([-1048576, 0, 1198372, 0, 1198372, 0, 599186, 299593, &
      1198372, 0, 599186, -299593, -1048576, 0, -1348168, 299593, -1048576, 0, -1348168, -299593, &
      -748983, 0, -1048576, 299593, -748983, 0, -1048576, -299593], [4, 7])
    integer, parameter :: carrow(4,16) = reshape([-1048576, 0, 1198372, 0, 1198372, 0, 599186, 199728, &
      1198372, 0, 599186, -199728, -1048576, 0, -1348168, 199728, -1048576, 0, -1348168, -199728, &
      -748983, 0, -1048576, 199728, -748983, 0, -1048576, -199728, -599186, 0, -599186, -199728, &
      -599186, -199728, -399458, -199728, -399458, -199728, -399458, 299593, -199728, 0, -199728, -199728, &
      -199728, -199728, 0, -199728, 0, -199728, 0, 299593, 199728, 299593, 199728, -171196, &
      199728, -171196, 237177, -208645, 237177, -208645, 319565, -171196], [4, 16])
    integer, parameter :: thing(4,3) = reshape([-524288, -734000, 1048576, 0, 1048576, 0, -524288, 734000, &
      -524288, 734000, -524288, -734000], [4, 3])
    integer, parameter :: pcolor(0:3) = [112, 96, 64, 176], block = 128*fracunit
    integer :: i, p, c, r, col, row
    type(mobj), pointer :: t
    if (.not. automapactive) return
    scr(0:fw*fh-1) = 0
    if (grid) then
      p = mx
      r = mod(p - bmaporgx, block)
      if (r /= 0) p = p + block - r
      do while (p < mx + mw)
        call map_line(p, my, p, my + mh, 104)
        p = p + block
      end do
      p = my
      r = mod(p - bmaporgy, block)
      if (r /= 0) p = p + block - r
      do while (p < my + mh)
        call map_line(mx, p, mx + mw, p, 104)
        p = p + block
      end do
    end if
    do i = 0, numlines - 1
      associate (l => lines(i))
        if (cheating == 0) then
          if (iand(l%flags, ml_dontdraw) /= 0) cycle
          if (iand(l%flags, ml_mapped) == 0) then
            if (players(who)%powers(pw_allmap) /= 0) call map_line(vx(l%v1), vy(l%v1), vx(l%v2), vy(l%v2), 99)
            cycle
          end if
        end if
        if (l%back < 0) then
          c = 176
        else if (l%special == 39) then
          c = 184
        else if (iand(l%flags, ml_secret) /= 0) then
          c = 176
        else if (sectors(l%front)%floorh /= sectors(l%back)%floorh) then
          c = 64
        else if (sectors(l%front)%ceilh /= sectors(l%back)%ceilh) then
          c = 231
        else if (cheating /= 0) then
          c = 96
        else
          cycle
        end if
        call map_line(vx(l%v1), vy(l%v1), vx(l%v2), vy(l%v2), c)
      end associate
    end do
    if (.not. netgame) then
      associate (mo => players(who)%mo)
        if (cheating /= 0) then
          call draw_shape(carrow, mo%angle, mo%x, mo%y, 209)
        else
          call draw_shape(arrow, mo%angle, mo%x, mo%y, 209)
        end if
      end associate
    else
      do i = 0, 3
        if (.not. playeringame(i)) cycle
        if (deathmatch /= 0 .and. .not. singledemo .and. i /= who) cycle
        if (.not. associated(players(i)%mo)) cycle
        c = pcolor(i)
        if (players(i)%powers(pw_invis) /= 0) c = 246
        call draw_shape(arrow, players(i)%mo%angle, players(i)%mo%x, players(i)%mo%y, c)
      end do
    end if
    if (cheating == 2) then
      do i = 0, numsectors - 1
        t => sectors(i)%things
        do while (associated(t))
          call draw_shape(thing, t%angle, t%x, t%y, 112)
          t => t%snext
        end do
      end do
    end if
    scr(84*320 + 160) = 96
    do i = 0, 9
      if (markx(i) == -1) cycle
      col = mtof(markx(i) - mx)
      row = fh - mtof(marky(i) - my)
      if (col >= 0 .and. col <= 315 .and. row >= 0 .and. row <= 162) call draw_name(col, row, 'AMMNUM' // itoa(i))
    end do
  end subroutine
end module automap
