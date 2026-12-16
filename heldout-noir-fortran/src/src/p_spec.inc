  ! ===================================================== sectors and specials (chapter 08)

  ! The sector on the other side of a two-sided line, or -1
  pure integer function next_sector(l, s) result(r)
    integer, intent(in) :: l, s
    r = -1
    if (iand(lines(l)%flags, ml_twosided) == 0) return
    if (lines(l)%front == s) then
      r = lines(l)%back
    else
      r = lines(l)%front
    end if
  end function

  integer function lowest_floor(s) result(h)
    integer, intent(in) :: s
    integer :: i, o
    h = sectors(s)%floorh
    do i = 0, sectors(s)%nlines - 1
      o = next_sector(seclines(sectors(s)%firstline + i), s)
      if (o >= 0) h = min(h, sectors(o)%floorh)
    end do
  end function
  integer function highest_floor(s) result(h)
    integer, intent(in) :: s
    integer :: i, o
    h = -500*fracunit
    do i = 0, sectors(s)%nlines - 1
      o = next_sector(seclines(sectors(s)%firstline + i), s)
      if (o >= 0) h = max(h, sectors(o)%floorh)
    end do
  end function
  integer function next_floor(s) result(h)
    integer, intent(in) :: s
    integer :: i, o, n, limit
    limit = sectors(s)%floorh
    h = maxint
    n = 0
    do i = 0, sectors(s)%nlines - 1
      o = next_sector(seclines(sectors(s)%firstline + i), s)
      if (o < 0) cycle
      if (sectors(o)%floorh > limit) then
        n = n + 1
        if (n == 23) call fatal('Sector with more than 22 adjoining sectors')
        if (n == 22) limit = sectors(o)%floorh
        h = min(h, sectors(o)%floorh)
      end if
    end do
    if (n == 0) h = sectors(s)%floorh
  end function
  integer function lowest_ceiling(s) result(h)
    integer, intent(in) :: s
    integer :: i, o
    h = maxint
    do i = 0, sectors(s)%nlines - 1
      o = next_sector(seclines(sectors(s)%firstline + i), s)
      if (o >= 0) h = min(h, sectors(o)%ceilh)
    end do
  end function
  integer function highest_ceiling(s) result(h)
    integer, intent(in) :: s
    integer :: i, o
    h = 0
    do i = 0, sectors(s)%nlines - 1
      o = next_sector(seclines(sectors(s)%firstline + i), s)
      if (o >= 0) h = max(h, sectors(o)%ceilh)
    end do
  end function
  integer function darkest_light(s) result(h)
    integer, intent(in) :: s
    integer :: i, o
    h = sectors(s)%light
    do i = 0, sectors(s)%nlines - 1
      o = next_sector(seclines(sectors(s)%firstline + i), s)
      if (o >= 0) h = min(h, sectors(o)%light)
    end do
  end function

  integer function next_tagged(tag, start) result(s)
    integer, intent(in) :: tag, start
    do s = start + 1, numsectors - 1
      if (sectors(s)%tag == tag) return
    end do
    s = -1
  end function

  function new_mover(kind, s, attach) result(m)
    integer, intent(in) :: kind, s
    logical, intent(in) :: attach
    type(mobj), pointer :: m
    m => new_thinker()
    m%kind = kind
    m%sec = s
    if (attach) sectors(s)%mover => m
  end function

  subroutine end_mover(m)
    type(mobj), pointer, intent(in) :: m
    nullify (sectors(m%sec)%mover)
    m%removed = .true.
  end subroutine

  ! Moves a floor (what 0) or ceiling (what 1). 0 moved, 1 blocked, 2 arrived
  recursive integer function move_plane(s, speed, dest, crush, what, dir) result(r)
    integer, intent(in) :: s, speed, dest, crush, what, dir
    integer :: last, h
    logical :: f
    r = 0
    if (what == 0) then
      h = sectors(s)%floorh
    else
      h = sectors(s)%ceilh
    end if
    last = h
    if (dir == -1) then
      f = h - speed < dest
    else if (dir == 1) then
      f = h + speed > dest
    else
      return
    end if
    if (f) then
      call set_plane(s, what, dest)
      if (change_sector(s, crush)) then
        call set_plane(s, what, last)
        f = change_sector(s, crush)
      end if
      r = 2
      return
    end if
    call set_plane(s, what, h + dir*speed)
    if (.not. change_sector(s, crush)) return
    if (what == 1 .and. dir == 1) return
    r = 1
    if (.not. (what == 0 .and. dir == -1) .and. crush == 1) return
    call set_plane(s, what, last)
    f = change_sector(s, crush)
  end function

  subroutine set_plane(s, what, h)
    integer, intent(in) :: s, what, h
    if (what == 0) then
      sectors(s)%floorh = h
    else
      sectors(s)%ceilh = h
    end if
  end subroutine

  recursive subroutine mover_thinker(m)
    type(mobj), pointer, intent(in) :: m
    integer :: a
    select case (m%kind)
    case (k_door); call t_door(m)
    case (k_floor); call t_floor(m)
    case (k_ceil); call t_ceiling(m)
    case (k_plat); call t_plat(m)
    case (k_lightflash)
      m%cnt = m%cnt - 1
      if (m%cnt /= 0) return
      if (sectors(m%sec)%light == m%maxlight) then
        sectors(m%sec)%light = m%minlight
        m%cnt = iand(p_random(), m%mintime) + 1
      else
        sectors(m%sec)%light = m%maxlight
        m%cnt = iand(p_random(), m%maxtime) + 1
      end if
    case (k_strobe)
      m%cnt = m%cnt - 1
      if (m%cnt /= 0) return
      if (sectors(m%sec)%light == m%minlight) then
        sectors(m%sec)%light = m%maxlight
        m%cnt = m%maxtime
      else
        sectors(m%sec)%light = m%minlight
        m%cnt = m%mintime
      end if
    case (k_glow)
      sectors(m%sec)%light = sectors(m%sec)%light + 8*m%direction
      if (m%direction == -1) then
        if (sectors(m%sec)%light <= m%minlight) then
          sectors(m%sec)%light = sectors(m%sec)%light + 8
          m%direction = 1
        end if
      else if (sectors(m%sec)%light >= m%maxlight) then
        sectors(m%sec)%light = sectors(m%sec)%light - 8
        m%direction = -1
      end if
    case (k_fire)
      m%cnt = m%cnt - 1
      if (m%cnt /= 0) return
      a = iand(p_random(), 3)*16
      if (sectors(m%sec)%light - a < m%minlight) then
        sectors(m%sec)%light = m%minlight
      else
        sectors(m%sec)%light = m%maxlight - a
      end if
      m%cnt = 4
    end select
  end subroutine

  ! ----------------------------------------------------- doors

  recursive subroutine t_door(d)
    type(mobj), pointer, intent(in) :: d
    integer :: r
    select case (d%direction)
    case (0)
      d%countdown = d%countdown - 1
      if (d%countdown /= 0) return
      select case (d%mtype)
      case (0); d%direction = -1; call s_start_sector(d%sec, sfx_dorcls)
      case (5); d%direction = -1; call s_start_sector(d%sec, sfx_bdcls)
      case (1); d%direction = 1; call s_start_sector(d%sec, sfx_doropn)
      end select
    case (2)
      d%countdown = d%countdown - 1
      if (d%countdown /= 0) return
      if (d%mtype == 4) then
        d%direction = 1
        d%mtype = 0
        call s_start_sector(d%sec, sfx_doropn)
      end if
    case (-1)
      r = move_plane(d%sec, d%speed, sectors(d%sec)%floorh, 0, 1, -1)
      if (r == 2) then
        select case (d%mtype)
        case (5, 7)
          call end_mover(d)
          call s_start_sector(d%sec, sfx_bdcls)
        case (0, 2); call end_mover(d)
        case (1)
          d%direction = 0
          d%countdown = 35*30
        end select
      else if (r == 1) then
        if (d%mtype /= 2 .and. d%mtype /= 7) then
          d%direction = 1
          call s_start_sector(d%sec, sfx_doropn)
        end if
      end if
    case (1)
      r = move_plane(d%sec, d%speed, d%top, 0, 1, 1)
      if (r == 2) then
        select case (d%mtype)
        case (0, 5)
          d%direction = 0
          d%countdown = d%wait
        case (1, 3, 6); call end_mover(d)
        end select
      end if
    end select
  end subroutine

  logical function ev_do_door(tag, typ) result(rtn)
    integer, intent(in) :: tag, typ
    integer :: s
    type(mobj), pointer :: d
    rtn = .false.
    s = next_tagged(tag, -1)
    do while (s >= 0)
      if (.not. associated(sectors(s)%mover)) then
        rtn = .true.
        d => new_mover(k_door, s, .true.)
        d%mtype = typ
        d%wait = 150
        d%speed = 2*fracunit
        if (typ >= 5) d%speed = 8*fracunit
        d%top = lowest_ceiling(s) - 4*fracunit
        select case (typ)
        case (1, 2, 7)
          if (typ == 1) d%top = sectors(s)%ceilh
          d%direction = -1
          call s_start_sector(s, merge(sfx_bdcls, sfx_dorcls, typ == 7))
        case default
          d%direction = 1
          if (d%top /= sectors(s)%ceilh) call s_start_sector(s, merge(sfx_bdopn, sfx_doropn, typ == 5 .or. typ == 6))
        end select
      end if
      s = next_tagged(tag, s)
    end do
  end function

  ! Has the player of this body the card or skull of a colour (0 blue, 1 yellow, 2 red)? If not, says so.
  logical function has_key(th, color, forswitch) result(ok)
    type(mobj), pointer, intent(in) :: th
    integer, intent(in) :: color
    logical, intent(in) :: forswitch
    character(len=6), parameter :: names(0:2) = ['blue  ', 'yellow', 'red   ']
    ok = .false.
    if (th%player < 0) return
    associate (pl => players(th%player))
      ok = pl%cards(color) .or. pl%cards(color + 3)
      if (.not. ok) then
        if (forswitch) then
          call set_message(th%player, txt('need ' // trim(names(color)) // ' key for switch'))
        else
          call set_message(th%player, txt('need ' // trim(names(color)) // ' key for door'))
        end if
        call s_start_none(sfx_oof)
      end if
    end associate
  end function

  subroutine ev_vertical_door(l, th)
    integer, intent(in) :: l
    type(mobj), pointer, intent(in) :: th
    type(mobj), pointer :: d
    integer :: s, sp, v
    sp = lines(l)%special
    select case (sp)
    case (26, 32); if (.not. has_key(th, 0, .false.)) return
    case (27, 34); if (.not. has_key(th, 1, .false.)) return
    case (28, 33); if (.not. has_key(th, 2, .false.)) return
    end select
    if (lines(l)%back < 0) call fatal('EV_VerticalDoor: line without a back side')
    s = lines(l)%back
    if (associated(sectors(s)%mover)) then
      if (sp == 1 .or. sp == 26 .or. sp == 27 .or. sp == 28 .or. sp == 117) then
        d => sectors(s)%mover
        select case (d%kind)
        case (k_plat); v = d%wait
        case (k_ceil); v = d%speed
        case (k_floor); v = d%newspecial
        case default; v = d%direction
        end select
        if (v == -1) then
          v = 1
        else
          if (th%player < 0) return
          v = -1
        end if
        select case (d%kind)
        case (k_plat); d%wait = v
        case (k_ceil); d%speed = v
        case (k_floor); d%newspecial = v
        case default; d%direction = v
        end select
        return
      end if
    end if
    if (sp == 117 .or. sp == 118) then
      call s_start_sector(s, sfx_bdopn)
    else
      call s_start_sector(s, sfx_doropn)
    end if
    d => new_mover(k_door, s, .true.)
    d%direction = 1
    d%speed = 2*fracunit
    d%wait = 150
    select case (sp)
    case (1, 26, 27, 28); d%mtype = 0
    case (31, 32, 33, 34)
      d%mtype = 3
      lines(l)%special = 0
    case (117)
      d%mtype = 5
      d%speed = 8*fracunit
    case (118)
      d%mtype = 6
      d%speed = 8*fracunit
      lines(l)%special = 0
    end select
    d%top = lowest_ceiling(s) - 4*fracunit
  end subroutine

  ! ----------------------------------------------------- floors

  recursive subroutine t_floor(f)
    type(mobj), pointer, intent(in) :: f
    integer :: r
    r = move_plane(f%sec, f%speed, f%dest, f%crush, 0, f%direction)
    if (iand(leveltime, 7) == 0) call s_start_sector(f%sec, sfx_stnmov)
    if (r /= 2) return
    if ((f%direction == 1 .and. f%mtype == 11) .or. (f%direction == -1 .and. f%mtype == 6)) then
      sectors(f%sec)%special = f%newspecial
      sectors(f%sec)%floorpic = f%newflat
    end if
    call end_mover(f)
    call s_start_sector(f%sec, sfx_pstop)
  end subroutine

  ! l: the line (for types that copy from its front), or -1
  logical function ev_do_floor(l, tag, typ) result(rtn)
    integer, intent(in) :: l, tag, typ
    type(mobj), pointer :: f
    integer :: s, i, k, n, o, m, li, b
    rtn = .false.
    s = next_tagged(tag, -1)
    do while (s >= 0)
      if (.not. associated(sectors(s)%mover)) then
        rtn = .true.
        f => new_mover(k_floor, s, .true.)
        f%mtype = typ
        f%direction = 1
        f%speed = fracunit
        select case (typ)
        case (0)
          f%direction = -1
          f%dest = highest_floor(s)
        case (1)
          f%direction = -1
          f%dest = lowest_floor(s)
        case (2)
          f%direction = -1
          f%speed = 4*fracunit
          f%dest = highest_floor(s)
          if (f%dest /= sectors(s)%floorh) f%dest = f%dest + 8*fracunit
        case (3, 9)
          f%dest = min(lowest_ceiling(s), sectors(s)%ceilh)
          if (typ == 9) then
            f%dest = f%dest - 8*fracunit
            f%crush = 1
          end if
        case (4, 10)
          if (typ == 10) f%speed = 4*fracunit
          f%dest = next_floor(s)
        case (5)
          m = maxint
          do i = 0, sectors(s)%nlines - 1
            li = seclines(sectors(s)%firstline + i)
            if (iand(lines(li)%flags, ml_twosided) == 0) cycle
            do k = 0, 1
              if (lines(li)%side(k) < 0) cycle
              b = sides(lines(li)%side(k))%bottom
              m = min(m, shiftl(textures(b)%height, 16))
            end do
          end do
          f%dest = sectors(s)%floorh + m
        case (6)
          f%direction = -1
          f%dest = lowest_floor(s)
          f%newflat = sectors(s)%floorpic
          n = sectors(s)%nlines
          i = 0
          do while (i < n .and. sectors(s)%firstline + i < totalseclines)
            li = seclines(sectors(s)%firstline + i)
            i = i + 1
            if (iand(lines(li)%flags, ml_twosided) == 0) cycle
            o = merge(lines(li)%back, lines(li)%front, lines(li)%front == s)
            if (o < 0) cycle
            n = sectors(o)%nlines
            if (sectors(o)%floorh == f%dest) then
              f%newflat = sectors(o)%floorpic
              f%newspecial = sectors(o)%special
              exit
            end if
          end do
        case (7); f%dest = sectors(s)%floorh + 24*fracunit
        case (8)
          f%dest = sectors(s)%floorh + 24*fracunit
          if (l >= 0) then
            sectors(s)%floorpic = sectors(lines(l)%front)%floorpic
            sectors(s)%special = sectors(lines(l)%front)%special
          end if
        case (12); f%dest = sectors(s)%floorh + 512*fracunit
        end select
      end if
      s = next_tagged(tag, s)
    end do
  end function

  logical function ev_build_stairs(tag, fast) result(rtn)
    integer, intent(in) :: tag
    logical, intent(in) :: fast
    type(mobj), pointer :: f
    integer :: s, cur, i, li, o, height, step, speed, flat
    logical :: more
    rtn = .false.
    step = merge(16, 8, fast)*fracunit
    speed = merge(4*fracunit, fracunit/4, fast)
    s = next_tagged(tag, -1)
    do while (s >= 0)
      cur = s
      if (.not. associated(sectors(s)%mover)) then
        rtn = .true.
        flat = sectors(s)%floorpic
        height = sectors(s)%floorh + step
        call add_step(s)
        do
          more = .false.
          do i = 0, sectors(cur)%nlines - 1
            li = seclines(sectors(cur)%firstline + i)
            if (iand(lines(li)%flags, ml_twosided) == 0) cycle
            if (lines(li)%front /= cur) cycle
            o = lines(li)%back
            if (o < 0) cycle
            if (sectors(o)%floorpic /= flat) cycle
            height = height + step
            if (associated(sectors(o)%mover)) cycle
            cur = o
            call add_step(o)
            more = .true.
            exit
          end do
          if (.not. more) exit
        end do
      end if
      s = next_tagged(tag, cur)
    end do
  contains
    subroutine add_step(sec)
      integer, intent(in) :: sec
      f => new_mover(k_floor, sec, .true.)
      f%direction = 1
      f%speed = speed
      f%dest = height
      f%crush = 10
    end subroutine
  end function

  logical function ev_donut(tag) result(rtn)
    integer, intent(in) :: tag
    type(mobj), pointer :: f
    integer :: s1, s2, s3, i, li, h, flat
    rtn = .false.
    s1 = -1
    do
      s1 = next_tagged(tag, s1)
      if (s1 < 0) return
      if (associated(sectors(s1)%mover)) cycle
      rtn = .true.
      if (sectors(s1)%nlines == 0) return
      s2 = next_sector(seclines(sectors(s1)%firstline), s1)
      if (s2 < 0) return
      do i = 0, sectors(s2)%nlines - 1
        li = seclines(sectors(s2)%firstline + i)
        s3 = lines(li)%back
        if (s3 == s1) cycle
        if (s3 >= 0) then
          h = sectors(s3)%floorh
          flat = sectors(s3)%floorpic
        else
          h = 0
          flat = 22
        end if
        f => new_mover(k_floor, s2, .true.)
        f%mtype = 11
        f%direction = 1
        f%speed = fracunit/2
        f%newflat = flat
        f%dest = h
        f => new_mover(k_floor, s1, .true.)
        f%mtype = 0
        f%direction = -1
        f%speed = fracunit/2
        f%dest = h
        exit
      end do
    end do
  end function

  ! ----------------------------------------------------- ceilings

  recursive subroutine t_ceiling(c)
    type(mobj), pointer, intent(in) :: c
    integer :: r
    select case (c%direction)
    case (1)
      r = move_plane(c%sec, c%speed, c%top, 0, 1, 1)
      if (iand(leveltime, 7) == 0 .and. c%mtype /= 5) call s_start_sector(c%sec, sfx_stnmov)
      if (r == 2) then
        select case (c%mtype)
        case (1); call end_ceiling(c)
        case (3, 4); c%direction = -1
        case (5)
          call s_start_sector(c%sec, sfx_pstop)
          c%direction = -1
        end select
      end if
    case (-1)
      r = move_plane(c%sec, c%speed, c%bottom, c%crush, 1, -1)
      if (iand(leveltime, 7) == 0 .and. c%mtype /= 5) call s_start_sector(c%sec, sfx_stnmov)
      if (r == 2) then
        select case (c%mtype)
        case (5)
          call s_start_sector(c%sec, sfx_pstop)
          c%speed = fracunit
          c%direction = 1
        case (3)
          c%speed = fracunit
          c%direction = 1
        case (4); c%direction = 1
        case (0, 2); call end_ceiling(c)
        end select
      else if (r == 1) then
        if (c%mtype == 5 .or. c%mtype == 3 .or. c%mtype == 2) c%speed = fracunit/8
      end if
    end select
  end subroutine

  ! A ceiling that isn't listed can't end
  subroutine end_ceiling(c)
    type(mobj), pointer, intent(in) :: c
    integer :: i
    do i = 0, 29
      if (associated(activeceilings(i)%p, c)) then
        nullify (activeceilings(i)%p)
        call end_mover(c)
        return
      end if
    end do
  end subroutine

  logical function ev_do_ceiling(tag, typ) result(rtn)
    integer, intent(in) :: tag, typ
    type(mobj), pointer :: c
    integer :: s, i
    rtn = .false.
    if (typ >= 3) then
      do i = 0, 29
        c => activeceilings(i)%p
        if (associated(c)) then
          if (c%tag == tag .and. c%direction == 0) then
            c%direction = c%olddir
            c%paused = .false.
          end if
        end if
      end do
    end if
    s = next_tagged(tag, -1)
    do while (s >= 0)
      if (.not. associated(sectors(s)%mover)) then
        rtn = .true.
        c => new_mover(k_ceil, s, .true.)
        c%mtype = typ
        c%tag = sectors(s)%tag
        c%direction = -1
        c%speed = fracunit
        select case (typ)
        case (0); c%bottom = sectors(s)%floorh
        case (1)
          c%direction = 1
          c%top = highest_ceiling(s)
        case (2); c%bottom = sectors(s)%floorh + 8*fracunit
        case (3, 4, 5)
          c%bottom = sectors(s)%floorh + 8*fracunit
          c%top = sectors(s)%ceilh
          c%crush = 1
          if (typ == 4) c%speed = 2*fracunit
        end select
        call list_ceiling(c)
      end if
      s = next_tagged(tag, s)
    end do
  end function

  subroutine list_ceiling(c)
    type(mobj), pointer, intent(in) :: c
    integer :: i
    do i = 0, 29
      if (.not. associated(activeceilings(i)%p)) then
        activeceilings(i)%p => c
        return
      end if
    end do
  end subroutine

  subroutine ev_pause_ceilings(tag)
    integer, intent(in) :: tag
    type(mobj), pointer :: c
    integer :: i
    do i = 0, 29
      c => activeceilings(i)%p
      if (.not. associated(c)) cycle
      if (c%tag == tag .and. c%direction /= 0) then
        c%olddir = c%direction
        c%direction = 0
        c%paused = .true.
      end if
    end do
  end subroutine

  ! ----------------------------------------------------- lifts

  recursive subroutine t_plat(p)
    type(mobj), pointer, intent(in) :: p
    integer :: r, i
    select case (p%status)
    case (0)
      r = move_plane(p%sec, p%speed, p%high, p%crush, 0, 1)
      if (p%mtype == 2 .or. p%mtype == 3) then
        if (iand(leveltime, 7) == 0) call s_start_sector(p%sec, sfx_stnmov)
      end if
      if (r == 1 .and. p%crush == 0) then
        p%cnt = p%wait
        p%status = 1
        call s_start_sector(p%sec, sfx_pstart)
      else if (r == 2) then
        p%cnt = p%wait
        p%status = 2
        call s_start_sector(p%sec, sfx_pstop)
        if (p%mtype /= 0) then
          do i = 0, 29
            if (associated(activeplats(i)%p, p)) nullify (activeplats(i)%p)
          end do
          call end_mover(p)
        end if
      end if
    case (1)
      r = move_plane(p%sec, p%speed, p%low, 0, 0, -1)
      if (r == 2) then
        p%cnt = p%wait
        p%status = 2
        call s_start_sector(p%sec, sfx_pstop)
      end if
    case (2)
      p%cnt = p%cnt - 1
      if (p%cnt == 0) then
        p%status = merge(0, 1, sectors(p%sec)%floorh == p%low)
        call s_start_sector(p%sec, sfx_pstart)
      end if
    end select
  end subroutine

  logical function ev_do_plat(l, typ, amount) result(rtn)
    integer, intent(in) :: l, typ, amount
    type(mobj), pointer :: p
    integer :: s, i, tag
    rtn = .false.
    tag = lines(l)%tag
    if (typ == 0) then
      do i = 0, 29
        p => activeplats(i)%p
        if (associated(p)) then
          if (p%tag == tag .and. p%status == 3) then
            p%status = p%oldstatus
            p%paused = .false.
          end if
        end if
      end do
    end if
    s = next_tagged(tag, -1)
    do while (s >= 0)
      if (.not. associated(sectors(s)%mover)) then
        rtn = .true.
        p => new_mover(k_plat, s, .true.)
        p%mtype = typ
        p%tag = tag
        select case (typ)
        case (2, 3)
          p%speed = fracunit/2
          sectors(s)%floorpic = sectors(lines(l)%front)%floorpic
          if (typ == 3) then
            p%high = next_floor(s)
            sectors(s)%special = 0
          else
            p%high = sectors(s)%floorh + amount*fracunit
          end if
          p%status = 0
          call s_start_sector(s, sfx_stnmov)
        case (1, 4)
          p%speed = merge(8, 4, typ == 4)*fracunit
          p%low = min(lowest_floor(s), sectors(s)%floorh)
          p%high = sectors(s)%floorh
          p%wait = 105
          p%status = 1
          call s_start_sector(s, sfx_pstart)
        case (0)
          p%speed = fracunit
          p%low = min(lowest_floor(s), sectors(s)%floorh)
          p%high = max(highest_floor(s), sectors(s)%floorh)
          p%wait = 105
          p%status = iand(p_random(), 1)
          call s_start_sector(s, sfx_pstart)
        end select
        call list_plat(p)
      end if
      s = next_tagged(tag, s)
    end do
  end function

  subroutine list_plat(p)
    type(mobj), pointer, intent(in) :: p
    integer :: i
    do i = 0, 29
      if (.not. associated(activeplats(i)%p)) then
        activeplats(i)%p => p
        return
      end if
    end do
    call fatal('P_AddActivePlat: no more plats!')
  end subroutine

  subroutine ev_pause_plats(tag)
    integer, intent(in) :: tag
    type(mobj), pointer :: p
    integer :: i
    do i = 0, 29
      p => activeplats(i)%p
      if (.not. associated(p)) cycle
      if (p%tag == tag .and. p%status /= 3) then
        p%oldstatus = p%status
        p%status = 3
        p%paused = .true.
      end if
    end do
  end subroutine

  ! ----------------------------------------------------- lights

  subroutine spawn_strobe(s, darktime, insync)
    integer, intent(in) :: s, darktime
    logical, intent(in) :: insync
    type(mobj), pointer :: m
    m => new_mover(k_strobe, s, .false.)
    m%mintime = darktime
    m%maxtime = 5
    m%maxlight = sectors(s)%light
    m%minlight = darkest_light(s)
    if (m%minlight == m%maxlight) m%minlight = 0
    sectors(s)%special = 0
    if (insync) then
      m%cnt = 1
    else
      m%cnt = iand(p_random(), 7) + 1
    end if
  end subroutine

  subroutine ev_light_turn_on(tag, bright0)
    integer, intent(in) :: tag, bright0
    integer :: s, i, o, bright
    bright = bright0
    do s = 0, numsectors - 1
      if (sectors(s)%tag /= tag) cycle
      if (bright == 0) then
        do i = 0, sectors(s)%nlines - 1
          o = next_sector(seclines(sectors(s)%firstline + i), s)
          if (o >= 0) bright = max(bright, sectors(o)%light)
        end do
      end if
      sectors(s)%light = bright
    end do
  end subroutine

  subroutine ev_turn_tag_lights_off(tag)
    integer, intent(in) :: tag
    integer :: s
    do s = 0, numsectors - 1
      if (sectors(s)%tag == tag) sectors(s)%light = darkest_light(s)
    end do
  end subroutine

  subroutine ev_start_strobing(tag)
    integer, intent(in) :: tag
    integer :: s
    s = next_tagged(tag, -1)
    do while (s >= 0)
      if (.not. associated(sectors(s)%mover)) call spawn_strobe(s, 35, .false.)
      s = next_tagged(tag, s)
    end do
  end subroutine

  ! ----------------------------------------------------- teleport

  recursive subroutine ev_teleport(tag, side, th)
    integer, intent(in) :: tag, side
    type(mobj), pointer, intent(in) :: th
    type(mobj), pointer :: t, f
    integer :: s, ox, oy, oz
    if (iand(th%flags, mf_missile) /= 0) return
    if (side == 1) return
    do s = 0, numsectors - 1
      if (sectors(s)%tag /= tag) cycle
      t => thinkhead%next
      do while (.not. associated(t, thinkhead))
        if (t%kind == k_mobj .and. .not. t%removed .and. t%typ == mt_teleport_destination) then
          if (t%sec == s) then
            ox = th%x; oy = th%y; oz = th%z
            if (.not. teleport_move(th, t%x, t%y)) return
            if (version /= v_final) th%z = th%floorz
            if (th%player >= 0) players(th%player)%viewz = th%z + players(th%player)%viewheight
            f => spawn_mobj(ox, oy, oz, mt_teleport_fog)
            call s_start_mobj(f, sfx_telept)
            f => spawn_mobj(t%x + 20*acos32(t%angle), t%y + 20*asin32(t%angle), th%z, mt_teleport_fog)
            call s_start_mobj(f, sfx_telept)
            if (th%player >= 0) th%reactiontime = 18
            th%angle = t%angle
            th%momx = 0; th%momy = 0; th%momz = 0
            return
          end if
        end if
        t => t%next
      end do
    end do
  end subroutine

  ! ----------------------------------------------------- switches

  subroutine init_switches()
    integer :: i, m
    m = 1
    if (edition == ed_registered .or. edition == ed_retail) m = 2
    if (isdoom2()) m = 3
    allocate (swtex(0:2*size(sw_game)-1))
    numswitches = 0
    do i = 0, size(sw_game) - 1
      if (sw_game(i) > m) cycle
      swtex(2*numswitches) = texture_num(sw_off(i))
      swtex(2*numswitches+1) = texture_num(sw_on(i))
      numswitches = numswitches + 1
    end do
  end subroutine

  subroutine change_switch_texture(l, again)
    integer, intent(in) :: l
    logical, intent(in) :: again
    integer :: i, sd, w, t
    if (.not. again) lines(l)%special = 0
    sd = lines(l)%side(0)
    do i = 0, 2*numswitches - 1
      t = swtex(i)
      if (t == sides(sd)%top) then
        w = 0
      else if (t == sides(sd)%mid) then
        w = 1
      else if (t == sides(sd)%bottom) then
        w = 2
      else
        cycle
      end if
      if (btn_timer(0) /= 0 .or. btn_sector(0) >= 0) then
        call s_start_sector(btn_sector(0), sfx_swtchn)
      else
        call s_start_none(sfx_swtchn)
      end if
      call set_side_texture(sd, w, swtex(ieor(i, 1)))
      if (again) call start_button(l, w, t)
      return
    end do
  end subroutine

  subroutine set_side_texture(sd, w, t)
    integer, intent(in) :: sd, w, t
    select case (w)
    case (0); sides(sd)%top = t
    case (1); sides(sd)%mid = t
    case (2); sides(sd)%bottom = t
    end select
  end subroutine

  subroutine start_button(l, w, t)
    integer, intent(in) :: l, w, t
    integer :: i
    do i = 0, 15
      if (btn_timer(i) /= 0 .and. btn_line(i) == l) return
    end do
    do i = 0, 15
      if (btn_timer(i) == 0) then
        btn_line(i) = l
        btn_where(i) = w
        btn_texture(i) = t
        btn_timer(i) = 35
        btn_sector(i) = lines(l)%front
        if (i > 0) button_x(i-1) = 35
        return
      end if
    end do
    call fatal('P_StartButton: no button slots left!')
  end subroutine

  ! ----------------------------------------------------- lines that are crossed, used or shot

  recursive subroutine cross_special_line(l, side, th)
    integer, intent(in) :: l, side
    type(mobj), pointer, intent(in) :: th
    integer :: sp, tag
    logical :: d, once
    sp = lines(l)%special
    tag = lines(l)%tag
    if (th%player < 0) then
      select case (th%typ)
      case (mt_rocket, mt_plasma_shot, mt_bfg_shot, mt_imp_shot, mt_cacodemon_shot, mt_baron_shot); return
      end select
      select case (sp)
      case (39, 97, 125, 126, 4, 10, 88)
      case default; return
      end select
    end if
    once = .true.
    select case (sp)
    case (2); d = ev_do_door(tag, 3)
    case (3); d = ev_do_door(tag, 2)
    case (4); d = ev_do_door(tag, 0)
    case (5); d = ev_do_floor(l, tag, 3)
    case (6); d = ev_do_ceiling(tag, 4)
    case (8); d = ev_build_stairs(tag, .false.)
    case (10); d = ev_do_plat(l, 1, 0)
    case (12); call ev_light_turn_on(tag, 0)
    case (13); call ev_light_turn_on(tag, 255)
    case (16); d = ev_do_door(tag, 1)
    case (17); call ev_start_strobing(tag)
    case (19); d = ev_do_floor(l, tag, 0)
    case (22); d = ev_do_plat(l, 3, 0)
    case (25); d = ev_do_ceiling(tag, 3)
    case (30); d = ev_do_floor(l, tag, 5)
    case (35); call ev_light_turn_on(tag, 35)
    case (36); d = ev_do_floor(l, tag, 2)
    case (37); d = ev_do_floor(l, tag, 6)
    case (38); d = ev_do_floor(l, tag, 1)
    case (39); call ev_teleport(tag, side, th)
    case (40); d = ev_do_ceiling(tag, 1); d = ev_do_floor(l, tag, 1)
    case (44); d = ev_do_ceiling(tag, 2)
    case (53); d = ev_do_plat(l, 0, 0)
    case (54); call ev_pause_plats(tag)
    case (56); d = ev_do_floor(l, tag, 9)
    case (57); call ev_pause_ceilings(tag)
    case (58); d = ev_do_floor(l, tag, 7)
    case (59); d = ev_do_floor(l, tag, 8)
    case (100); d = ev_build_stairs(tag, .true.)
    case (104); call ev_turn_tag_lights_off(tag)
    case (108); d = ev_do_door(tag, 5)
    case (109); d = ev_do_door(tag, 6)
    case (110); d = ev_do_door(tag, 7)
    case (119); d = ev_do_floor(l, tag, 4)
    case (121); d = ev_do_plat(l, 4, 0)
    case (125)
      if (th%player >= 0) return
      call ev_teleport(tag, side, th)
    case (130); d = ev_do_floor(l, tag, 10)
    case (141); d = ev_do_ceiling(tag, 5)
    case default; once = .false.
    end select
    if (once) then
      lines(l)%special = 0
      return
    end if
    select case (sp)
    case (52); call exit_level(.false.)
    case (72); d = ev_do_ceiling(tag, 2)
    case (73); d = ev_do_ceiling(tag, 3)
    case (74); call ev_pause_ceilings(tag)
    case (75); d = ev_do_door(tag, 2)
    case (76); d = ev_do_door(tag, 1)
    case (77); d = ev_do_ceiling(tag, 4)
    case (79); call ev_light_turn_on(tag, 35)
    case (80); call ev_light_turn_on(tag, 0)
    case (81); call ev_light_turn_on(tag, 255)
    case (82); d = ev_do_floor(l, tag, 1)
    case (83); d = ev_do_floor(l, tag, 0)
    case (84); d = ev_do_floor(l, tag, 6)
    case (86); d = ev_do_door(tag, 3)
    case (87); d = ev_do_plat(l, 0, 0)
    case (88); d = ev_do_plat(l, 1, 0)
    case (89); call ev_pause_plats(tag)
    case (90); d = ev_do_door(tag, 0)
    case (91); d = ev_do_floor(l, tag, 3)
    case (92); d = ev_do_floor(l, tag, 7)
    case (93); d = ev_do_floor(l, tag, 8)
    case (94); d = ev_do_floor(l, tag, 9)
    case (95); d = ev_do_plat(l, 3, 0)
    case (96); d = ev_do_floor(l, tag, 5)
    case (97); call ev_teleport(tag, side, th)
    case (98); d = ev_do_floor(l, tag, 2)
    case (105); d = ev_do_door(tag, 5)
    case (106); d = ev_do_door(tag, 6)
    case (107); d = ev_do_door(tag, 7)
    case (120); d = ev_do_plat(l, 4, 0)
    case (124); call exit_level(.true.)
    case (126); if (th%player < 0) call ev_teleport(tag, side, th)
    case (128); d = ev_do_floor(l, tag, 4)
    case (129); d = ev_do_floor(l, tag, 10)
    end select
  end subroutine

  recursive logical function use_special_line(th, l, side) result(ok)
    type(mobj), pointer, intent(in) :: th
    integer, intent(in) :: l, side
    integer :: sp, tag, i
    logical :: started, again
    integer, parameter :: keyspecial(6) = [99, 133, 134, 135, 136, 137], keycolor(6) = [0, 0, 2, 2, 1, 1]
    sp = lines(l)%special
    tag = lines(l)%tag
    if (side /= 0) then
      ok = sp == 124
      return
    end if
    ok = .false.
    if (th%player < 0) then
      if (iand(lines(l)%flags, ml_secret) /= 0) return
      if (sp /= 1 .and. (sp < 32 .or. sp > 34)) return
    end if
    ok = .true.
    started = .false.
    again = .false.
    do i = 1, 6
      if (sp == keyspecial(i)) then
        if (.not. has_key(th, keycolor(i), .true.)) return
      end if
    end do
    select case (sp)
    case (1, 26, 27, 28, 31, 32, 33, 34, 117, 118); call ev_vertical_door(l, th)
      ! once
    case (7); started = ev_build_stairs(tag, .false.)
    case (9); started = ev_donut(tag)
    case (11)
      call change_switch_texture(l, .false.)
      call exit_level(.false.)
    case (14); started = ev_do_plat(l, 2, 32)
    case (15); started = ev_do_plat(l, 2, 24)
    case (18); started = ev_do_floor(l, tag, 4)
    case (20); started = ev_do_plat(l, 3, 0)
    case (21); started = ev_do_plat(l, 1, 0)
    case (23); started = ev_do_floor(l, tag, 1)
    case (29); started = ev_do_door(tag, 0)
    case (41); started = ev_do_ceiling(tag, 0)
    case (49); started = ev_do_ceiling(tag, 3)
    case (50); started = ev_do_door(tag, 2)
    case (51)
      call change_switch_texture(l, .false.)
      call exit_level(.true.)
    case (55); started = ev_do_floor(l, tag, 9)
    case (71); started = ev_do_floor(l, tag, 2)
    case (101); started = ev_do_floor(l, tag, 3)
    case (102); started = ev_do_floor(l, tag, 0)
    case (103); started = ev_do_door(tag, 3)
    case (111); started = ev_do_door(tag, 5)
    case (112); started = ev_do_door(tag, 6)
    case (113); started = ev_do_door(tag, 7)
    case (122); started = ev_do_plat(l, 4, 0)
    case (127); started = ev_build_stairs(tag, .true.)
    case (131); started = ev_do_floor(l, tag, 10)
    case (133, 135, 137); started = ev_do_door(tag, 6)
    case (140); started = ev_do_floor(l, tag, 12)
    case default; again = .true.
    end select
    if (started) call change_switch_texture(l, .false.)
    if (.not. again) return
    select case (sp)
    case (42); started = ev_do_door(tag, 2)
    case (43); started = ev_do_ceiling(tag, 0)
    case (45); started = ev_do_floor(l, tag, 0)
    case (60); started = ev_do_floor(l, tag, 1)
    case (61); started = ev_do_door(tag, 3)
    case (62); started = ev_do_plat(l, 1, 1)
    case (63); started = ev_do_door(tag, 0)
    case (64); started = ev_do_floor(l, tag, 3)
    case (65); started = ev_do_floor(l, tag, 9)
    case (66); started = ev_do_plat(l, 2, 24)
    case (67); started = ev_do_plat(l, 2, 32)
    case (68); started = ev_do_plat(l, 3, 0)
    case (69); started = ev_do_floor(l, tag, 4)
    case (70); started = ev_do_floor(l, tag, 2)
    case (99, 134, 136); started = ev_do_door(tag, 6)
    case (114); started = ev_do_door(tag, 5)
    case (115); started = ev_do_door(tag, 6)
    case (116); started = ev_do_door(tag, 7)
    case (123); started = ev_do_plat(l, 4, 0)
    case (132); started = ev_do_floor(l, tag, 10)
    case (138)
      call ev_light_turn_on(tag, 255)
      started = .true.
    case (139)
      call ev_light_turn_on(tag, 35)
      started = .true.
    end select
    if (started) call change_switch_texture(l, .true.)
  end function

  recursive subroutine shoot_special_line(th, l)
    type(mobj), pointer, intent(in) :: th
    integer, intent(in) :: l
    logical :: d
    integer :: sp
    sp = lines(l)%special
    if (th%player < 0 .and. sp /= 46) return
    select case (sp)
    case (24)
      d = ev_do_floor(l, lines(l)%tag, 3)
      call change_switch_texture(l, .false.)
    case (46)
      d = ev_do_door(lines(l)%tag, 3)
      call change_switch_texture(l, .true.)
    case (47)
      d = ev_do_plat(l, 3, 0)
      call change_switch_texture(l, .false.)
    end select
  end subroutine

  recursive subroutine player_in_special_sector(p)
    integer, intent(in) :: p
    type(mobj), pointer :: none
    integer :: s
    logical :: hurt
    nullify (none)
    associate (pl => players(p))
      s = pl%mo%sec
      if (pl%mo%z /= sectors(s)%floorh) return
      select case (sectors(s)%special)
      case (5)
        if (pl%powers(pw_ironfeet) == 0 .and. iand(leveltime, 31) == 0) call damage_mobj(pl%mo, none, none, 10)
      case (7)
        if (pl%powers(pw_ironfeet) == 0 .and. iand(leveltime, 31) == 0) call damage_mobj(pl%mo, none, none, 5)
      case (4, 16)
        hurt = pl%powers(pw_ironfeet) == 0
        if (.not. hurt) hurt = p_random() < 5
        if (hurt .and. iand(leveltime, 31) == 0) call damage_mobj(pl%mo, none, none, 20)
      case (9)
        pl%secrets = pl%secrets + 1
        sectors(s)%special = 0
      case (11)
        pl%cheats = iand(pl%cheats, not(cf_godmode))
        if (iand(leveltime, 31) == 0) call damage_mobj(pl%mo, none, none, 20)
        if (pl%health <= 10) call exit_level(.false.)
      case default
        call fatal('P_PlayerInSpecialSector: unknown special ' // itoa(sectors(s)%special))
      end select
    end associate
  end subroutine

  subroutine exit_level(secret)
    logical, intent(in) :: secret
    secretexit = secret
    if (secret .and. isdoom2()) then
      if (find_lump('MAP31') < 0) secretexit = .false.
    end if
    gameaction = ga_completed
  end subroutine

  ! ----------------------------------------------------- at the end of each tic, and at the start

  subroutine init_pic_anims()
    integer :: i, f, l
    numanims = 0
    do i = 0, size(an_istex) - 1
      if (an_istex(i) == 1) then
        f = check_texture(an_first(i))
        if (f < 0) cycle
        l = texture_num(an_last(i))
      else
        if (find_lump(an_first(i)) < 0) cycle
        f = flat_num(an_first(i))
        l = flat_num(an_last(i))
      end if
      an_tex(numanims) = an_istex(i) == 1
      an_base(numanims) = f
      an_num(numanims) = l - f + 1
      if (an_num(numanims) < 2) call fatal('P_InitPicAnims: bad cycle from ' // trim(an_first(i)) // ' to ' // trim(an_last(i)))
      numanims = numanims + 1
    end do
  end subroutine

  subroutine update_specials()
    integer :: i, k, n
    if (leveltimer) then
      leveltimecount = leveltimecount - 1
      if (leveltimecount == 0) call exit_level(.false.)
    end if
    do i = 0, numanims - 1
      do k = an_base(i), an_base(i) + an_num(i) - 1
        n = an_base(i) + mod(leveltime/8 + k, an_num(i))
        if (an_tex(i)) then
          textrans(k) = n
        else if (k >= 0 .and. k <= ubound(flattrans, 1)) then
          flattrans(k) = n
        end if
      end do
    end do
    do i = 0, numscrollers - 1
      if (lines(scrollers(i))%special == 48) then
        associate (sd => sides(lines(scrollers(i))%side(0)))
          sd%xoff = sd%xoff + fracunit
        end associate
      end if
    end do
    do i = 0, 15
      if (btn_timer(i) == 0) cycle
      btn_timer(i) = btn_timer(i) - 1
      if (i > 0) button_x(i-1) = btn_timer(i)
      if (btn_timer(i) == 0) then
        call set_side_texture(lines(btn_line(i))%side(0), btn_where(i), btn_texture(i))
        call s_start_button(i, sfx_swtchn)
        btn_line(i) = -1; btn_where(i) = 0; btn_texture(i) = 0; btn_sector(i) = -1
      end if
    end do
  end subroutine

  subroutine spawn_specials()
    type(mobj), pointer :: m
    integer :: s, l, i
    leveltimer = .false.
    if (deathmatch /= 0 .and. timelimit > 0) then
      leveltimer = .true.
      leveltimecount = timelimit*60*35
    end if
    do s = 0, numsectors - 1
      select case (sectors(s)%special)
      case (1)
        m => new_mover(k_lightflash, s, .false.)
        m%maxlight = sectors(s)%light
        m%minlight = darkest_light(s)
        m%maxtime = 64
        m%mintime = 7
        m%cnt = iand(p_random(), 64) + 1
        sectors(s)%special = 0
      case (2); call spawn_strobe(s, 15, .false.)
      case (3); call spawn_strobe(s, 35, .false.)
      case (4)
        call spawn_strobe(s, 15, .false.)
        sectors(s)%special = 4
      case (8)
        m => new_mover(k_glow, s, .false.)
        m%maxlight = sectors(s)%light
        m%minlight = darkest_light(s)
        m%direction = -1
        sectors(s)%special = 0
      case (9); totalsecret = totalsecret + 1
      case (10)
        m => new_mover(k_door, s, .true.)
        m%speed = 2*fracunit
        m%countdown = 30*35
        sectors(s)%special = 0
      case (12); call spawn_strobe(s, 35, .true.)
      case (13); call spawn_strobe(s, 15, .true.)
      case (14)
        m => new_mover(k_door, s, .true.)
        m%mtype = 4
        m%speed = 2*fracunit
        m%direction = 2
        m%countdown = 5*60*35
        m%wait = 150
        m%top = lowest_ceiling(s) - 4*fracunit
        sectors(s)%special = 0
      case (17)
        m => new_mover(k_fire, s, .false.)
        m%maxlight = sectors(s)%light
        m%minlight = darkest_light(s) + 16
        m%cnt = 4
        sectors(s)%special = 0
      end select
    end do
    numscrollers = 0
    do l = 0, numlines - 1
      if (lines(l)%special == 48) then
        if (numscrollers >= 64) call fatal('Too many scrolling wall linedefs!')
        scrollers(numscrollers) = l
        numscrollers = numscrollers + 1
      end if
    end do
    do i = 0, 29
      nullify (activeceilings(i)%p, activeplats(i)%p)
    end do
    btn_line = -1; btn_where = 0; btn_texture = 0; btn_timer = 0; btn_sector = -1
    button_x = 0
  end subroutine
