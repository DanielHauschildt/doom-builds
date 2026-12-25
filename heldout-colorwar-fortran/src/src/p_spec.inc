! Doors, floors, ceilings, lifts, lights, switches, teleports (chapter 08).
  ! ------------------------------------------------------------------ neighbors
  pure integer function nb(l, s)                           ! the sector on the other side, or -1
    integer, intent(in) :: l, s
    nb = -1
    if (iand(ln(l)%flags, 4) == 0 .or. ln(l)%bsec < 0) return
    nb = merge(ln(l)%bsec, ln(l)%fsec, ln(l)%fsec == s)
  end function nb
  pure integer function sline(s, i)
    integer, intent(in) :: s, i
    sline = linebuf(sc(s)%first + i)
  end function sline
  pure integer function lowestfloor(s)
    integer, intent(in) :: s
    integer :: i, o
    lowestfloor = sc(s)%fh
    do i = 0, sc(s)%nlines-1
      o = nb(sline(s, i), s); if (o >= 0) lowestfloor = min(lowestfloor, sc(o)%fh)
    end do
  end function lowestfloor
  pure integer function highestfloor(s)
    integer, intent(in) :: s
    integer :: i, o
    highestfloor = -500*FU
    do i = 0, sc(s)%nlines-1
      o = nb(sline(s, i), s); if (o >= 0) highestfloor = max(highestfloor, sc(o)%fh)
    end do
  end function highestfloor
  integer function nextfloor(s)
    integer, intent(in) :: s
    integer :: i, o, n, lim, low
    lim = sc(s)%fh; n = 0; low = MAXINT
    do i = 0, sc(s)%nlines-1
      o = nb(sline(s, i), s); if (o < 0) cycle
      if (sc(o)%fh > lim) then
        n = n + 1
        if (n == 22) lim = sc(o)%fh
        if (n > 22) call fatal('Sector with more than 22 adjoining sectors. Vanilla will crash here')
        low = min(low, sc(o)%fh)
      end if
    end do
    nextfloor = merge(low, sc(s)%fh, n > 0)
  end function nextfloor
  pure integer function lowestceil(s)
    integer, intent(in) :: s
    integer :: i, o
    lowestceil = MAXINT
    do i = 0, sc(s)%nlines-1
      o = nb(sline(s, i), s); if (o >= 0) lowestceil = min(lowestceil, sc(o)%ch)
    end do
  end function lowestceil
  pure integer function highestceil(s)
    integer, intent(in) :: s
    integer :: i, o
    highestceil = 0
    do i = 0, sc(s)%nlines-1
      o = nb(sline(s, i), s); if (o >= 0) highestceil = max(highestceil, sc(o)%ch)
    end do
  end function highestceil
  pure integer function darkest(s)
    integer, intent(in) :: s
    integer :: i, o
    darkest = sc(s)%light
    do i = 0, sc(s)%nlines-1
      o = nb(sline(s, i), s); if (o >= 0) darkest = min(darkest, sc(o)%light)
    end do
  end function darkest
  pure integer function nexttag(tag, after)                ! the next tagged sector, or -1
    integer, intent(in) :: tag, after
    integer :: i
    nexttag = -1
    do i = after + 1, nsc-1
      if (sc(i)%tag == tag) then; nexttag = i; return; end if
    end do
  end function nexttag
  ! ------------------------------------------------------------------ moving a floor or ceiling
  recursive integer function moveplane(s, speed, dest, crush, ceil, dir) result(r)   ! 0 moved, 1 blocked, 2 arrived
    integer, intent(in) :: s, speed, dest, crush, dir
    logical, intent(in) :: ceil
    integer :: old, nw
    logical :: b, last
    old = merge(sc(s)%ch, sc(s)%fh, ceil); nw = old + dir*speed
    last = merge(nw < dest, nw > dest, dir < 0)
    if (last) nw = dest
    call put(nw)
    b = changesector(s, crush /= 0)
    if (last) then
      if (b) then; call put(old); b = changesector(s, crush /= 0); end if
      r = 2; return
    end if
    r = 0
    if (.not. b) return
    if (ceil .and. dir > 0) return
    r = 1
    if (ceil .neqv. dir > 0) then                          ! floor up or ceiling down
      if (crush == 1) return
    end if
    call put(old); b = changesector(s, crush /= 0)
  contains
    subroutine put(h)
      integer, intent(in) :: h
      if (ceil) then; sc(s)%ch = h; else; sc(s)%fh = h; end if
    end subroutine put
  end function moveplane
  ! ------------------------------------------------------------------ turns
  recursive subroutine moverthink(i)
    integer, intent(in) :: i
    integer :: s, r, d
    logical :: hum
    s = mv(i)%sec; hum = iand(leveltime, 7) == 0
    associate (t => mv(i))
      select case (t%kind)
      case (K_DOOR)
        select case (t%dir)
        case (0)
          t%count = t%count - 1
          if (t%count == 0) then
            select case (t%typ)
            case (0); t%dir = -1; call snd_sec(s, SFX_dorcls)
            case (5); t%dir = -1; call snd_sec(s, SFX_bdcls)
            case (1); t%dir = 1; call snd_sec(s, SFX_doropn)
            end select
          end if
        case (2)
          t%count = t%count - 1
          if (t%count == 0 .and. t%typ == 4) then; t%typ = 0; t%dir = 1; call snd_sec(s, SFX_doropn); end if
        case (-1)
          r = moveplane(s, t%speed, sc(s)%fh, 0, .true., -1)
          if (r == 2) then
            select case (t%typ)
            case (5, 7); call endmover(i); call snd_sec(s, SFX_bdcls)
            case (0, 2); call endmover(i)
            case (1); t%dir = 0; t%count = 1050
            end select
          else if (r == 1) then
            if (t%typ /= 2 .and. t%typ /= 7) then; t%dir = 1; call snd_sec(s, SFX_doropn); end if
          end if
        case (1)
          r = moveplane(s, t%speed, t%top, 0, .true., 1)
          if (r == 2) then
            select case (t%typ)
            case (0, 5); t%dir = 0; t%count = t%wait
            case (1, 3, 6); call endmover(i)
            end select
          end if
        end select
      case (K_FLOOR)
        r = moveplane(s, t%speed, t%dest, t%crush, .false., t%dir)
        if (hum) call snd_sec(s, SFX_stnmov)
        if (r == 2) then
          d = t%newflat
          call endmover(i)
          if ((t%dir == 1 .and. t%typ == 11) .or. (t%dir == -1 .and. t%typ == 6)) then
            sc(s)%special = t%newspec; sc(s)%fpic = d
          end if
          call snd_sec(s, SFX_pstop)
        end if
      case (K_CEIL)
        if (t%dir == 0) return
        if (t%dir == 1) then
          r = moveplane(s, t%speed, t%top, 0, .true., 1)
          if (hum .and. t%typ /= 5) call snd_sec(s, SFX_stnmov)
          if (r == 2) then
            select case (t%typ)
            case (1); call endceil(i)
            case (5); call snd_sec(s, SFX_pstop); t%dir = -1
            case (3, 4); t%dir = -1
            end select
          end if
        else
          r = moveplane(s, t%speed, t%bottom, t%crush, .true., -1)
          if (hum .and. t%typ /= 5) call snd_sec(s, SFX_stnmov)
          if (r == 2) then
            select case (t%typ)
            case (5); call snd_sec(s, SFX_pstop); t%speed = FU; t%dir = 1
            case (3); t%speed = FU; t%dir = 1
            case (4); t%dir = 1
            case (0, 2); call endceil(i)
            end select
          else if (r == 1) then
            if (t%typ == 2 .or. t%typ == 3 .or. t%typ == 5) t%speed = FU/8
          end if
        end if
      case (K_PLAT)
        select case (t%phase)
        case (0)
          r = moveplane(s, t%speed, t%high, t%crush, .false., 1)
          if ((t%typ == 2 .or. t%typ == 3) .and. hum) call snd_sec(s, SFX_stnmov)
          if (r == 1 .and. t%crush == 0) then
            t%count = t%wait; t%phase = 1; call snd_sec(s, SFX_pstart)
          else if (r == 2) then
            t%count = t%wait; t%phase = 2; call snd_sec(s, SFX_pstop)
            if (t%typ /= 0) call endplat(i)
          end if
        case (1)
          r = moveplane(s, t%speed, t%low, 0, .false., -1)
          if (r == 2) then; t%count = t%wait; t%phase = 2; call snd_sec(s, SFX_pstop); end if
        case (2)
          t%count = t%count - 1
          if (t%count == 0) then
            t%phase = merge(0, 1, sc(s)%fh == t%low); call snd_sec(s, SFX_pstart)
          end if
        end select
      case (K_FLASH)
        t%count = t%count - 1; if (t%count /= 0) return
        if (sc(s)%light == t%bright) then
          sc(s)%light = t%dark; t%count = iand(p_rnd(), t%dtime) + 1
        else
          sc(s)%light = t%bright; t%count = iand(p_rnd(), t%btime) + 1
        end if
      case (K_STROBE)
        t%count = t%count - 1; if (t%count /= 0) return
        if (sc(s)%light == t%dark) then
          sc(s)%light = t%bright; t%count = t%btime
        else
          sc(s)%light = t%dark; t%count = t%dtime
        end if
      case (K_FIRE)
        t%count = t%count - 1; if (t%count /= 0) return
        d = iand(p_rnd(), 3)*16
        if (sc(s)%light - d < t%dark) then; sc(s)%light = t%dark; else; sc(s)%light = t%bright - d; end if
        t%count = 4
      case (K_GLOW)
        if (t%dir == -1) then
          sc(s)%light = sc(s)%light - 8
          if (sc(s)%light <= t%dark) then; sc(s)%light = sc(s)%light + 8; t%dir = 1; end if
        else
          sc(s)%light = sc(s)%light + 8
          if (sc(s)%light >= t%bright) then; sc(s)%light = sc(s)%light - 8; t%dir = -1; end if
        end if
      end select
    end associate
  end subroutine moverthink
  subroutine endceil(i)
    integer, intent(in) :: i
    integer :: k
    do k = 1, 30
      if (actceil(k) == i) then; actceil(k) = 0; call endmover(i); return; end if
    end do
  end subroutine endceil
  subroutine endplat(i)
    integer, intent(in) :: i
    integer :: k
    do k = 1, 30
      if (actplat(k) == i) then; actplat(k) = 0; call endmover(i); return; end if
    end do
    call fatal("P_RemoveActivePlat: can't find plat!")
  end subroutine endplat
  subroutine listceil(i)
    integer, intent(in) :: i
    integer :: k
    do k = 1, 30
      if (actceil(k) == 0) then; actceil(k) = i; return; end if
    end do
  end subroutine listceil
  subroutine listplat(i)
    integer, intent(in) :: i
    integer :: k
    do k = 1, 30
      if (actplat(k) == 0) then; actplat(k) = i; return; end if
    end do
    call fatal('P_AddActivePlat: no more plats!')
  end subroutine listplat
  ! ------------------------------------------------------------------ starting them
  logical function evdoor(tag, typ)
    integer, intent(in) :: tag, typ
    integer :: s, i
    evdoor = .false.; s = -1
    do
      s = nexttag(tag, s); if (s < 0) exit
      if (sc(s)%mover /= 0) cycle
      evdoor = .true.
      i = newmover(K_DOOR, s, .true.)
      associate (t => mv(i))
        t%typ = typ; t%wait = 150; t%speed = merge(8, 2, typ >= 5)*FU; t%top = lowestceil(s) - 4*FU; t%dir = 1
        select case (typ)
        case (7); t%dir = -1; call snd_sec(s, SFX_bdcls)
        case (2); t%dir = -1; call snd_sec(s, SFX_dorcls)
        case (1); t%top = sc(s)%ch; t%dir = -1; call snd_sec(s, SFX_dorcls)
        case (5, 6); if (t%top /= sc(s)%ch) call snd_sec(s, SFX_bdopn)
        case (0, 3); if (t%top /= sc(s)%ch) call snd_sec(s, SFX_doropn)
        end select
      end associate
    end do
  end function evdoor
  logical function haskey(m, color, what)                  ! color 0 blue, 1 yellow, 2 red
    integer, intent(in) :: m, color
    character(len=1), intent(in) :: what                   ! O object, K door
    character(len=6), parameter :: nm(0:2) = ['BLUE  ', 'YELLOW', 'RED   ']
    integer :: p
    haskey = .false.
    p = mo(m)%player - 1; if (p < 0) return
    haskey = pl(p)%key(color) .or. pl(p)%key(color + 3)
    if (haskey) return
    call setmsg(p, text('PD_'//trim(nm(color))//what))
    call snd_none(SFX_oof)
  end function haskey
  subroutine directdoor(l, m)
    integer, intent(in) :: l, m
    integer :: s, i, sp
    sp = ln(l)%special
    select case (sp)
    case (26, 32); if (.not. haskey(m, 0, 'K')) return
    case (27, 34); if (.not. haskey(m, 1, 'K')) return
    case (28, 33); if (.not. haskey(m, 2, 'K')) return
    end select
    if (ln(l)%bsec < 0) call fatal('EV_VerticalDoor: DR special type on 1-sided linedef')
    s = ln(l)%bsec; i = sc(s)%mover
    if (i /= 0 .and. (sp == 1 .or. sp == 26 .or. sp == 27 .or. sp == 28 .or. sp == 117)) then
      associate (t => mv(i))
        select case (t%kind)
        case (K_DOOR); call flipdir(t%dir)
        case (K_PLAT); call flipdir(t%wait)
        case (K_CEIL); call flipdir(t%speed)
        case (K_FLOOR); call flipdir(t%newspec)
        end select
      end associate
      return
    end if
    call snd_sec(s, merge(SFX_bdopn, SFX_doropn, sp == 117 .or. sp == 118))
    i = newmover(K_DOOR, s, .true.)
    associate (t => mv(i))
      t%dir = 1; t%speed = 2*FU; t%wait = 150; t%typ = 0
      select case (sp)
      case (31:34); t%typ = 3; ln(l)%special = 0
      case (117); t%typ = 5; t%speed = 8*FU
      case (118); t%typ = 6; t%speed = 8*FU; ln(l)%special = 0
      end select
      t%top = lowestceil(s) - 4*FU
    end associate
  contains
    subroutine flipdir(v)
      integer, intent(inout) :: v
      if (v == -1) then; v = 1; else if (mo(m)%player /= 0) then; v = -1; end if
    end subroutine flipdir
  end subroutine directdoor
  logical function evfloor(tag, l, typ)
    integer, intent(in) :: tag, l, typ
    integer :: s, i, k, n, o, h, g
    evfloor = .false.; s = -1
    do
      s = nexttag(tag, s); if (s < 0) exit
      if (sc(s)%mover /= 0) cycle
      evfloor = .true.
      i = newmover(K_FLOOR, s, .true.)
      associate (t => mv(i))
        t%typ = typ; t%dir = 1; t%speed = FU
        select case (typ)
        case (0); t%dir = -1; t%dest = highestfloor(s)
        case (1); t%dir = -1; t%dest = lowestfloor(s)
        case (2)
          t%dir = -1; t%speed = 4*FU; t%dest = highestfloor(s); if (t%dest /= sc(s)%fh) t%dest = t%dest + 8*FU
        case (3, 9)
          t%dest = min(lowestceil(s), sc(s)%ch); if (typ == 9) then; t%dest = t%dest - 8*FU; t%crush = 1; end if
        case (4); t%dest = nextfloor(s)
        case (10); t%speed = 4*FU; t%dest = nextfloor(s)
        case (7); t%dest = sc(s)%fh + 24*FU
        case (12); t%dest = sc(s)%fh + 512*FU
        case (8)
          t%dest = sc(s)%fh + 24*FU
          sc(s)%fpic = sc(ln(l)%fsec)%fpic; sc(s)%special = sc(ln(l)%fsec)%special
        case (5)
          h = MAXINT
          do k = 0, sc(s)%nlines-1
            n = sline(s, k); if (iand(ln(n)%flags, 4) == 0) cycle
            do g = 0, 1
              if (ln(n)%side(g) >= 0) h = min(h, tex(sd(ln(n)%side(g))%bot)%h*FU)
            end do
          end do
          t%dest = sc(s)%fh + h
        case (6)
          t%dir = -1; t%dest = lowestfloor(s); t%newflat = sc(s)%fpic
          k = 0; n = sc(s)%nlines
          do while (k < n)
            if (sc(s)%first + k > nlb - 1) exit
            g = sline(s, k); k = k + 1
            if (iand(ln(g)%flags, 4) == 0) cycle
            o = merge(ln(g)%bsec, ln(g)%fsec, ln(g)%fsec == s)
            if (o < 0) cycle
            if (sc(o)%fh == t%dest) then; t%newflat = sc(o)%fpic; t%newspec = sc(o)%special; exit; end if
            n = sc(o)%nlines
          end do
        end select
      end associate
    end do
  end function evfloor
  logical function evstairs(tag, fast)
    integer, intent(in) :: tag
    logical, intent(in) :: fast
    integer :: s, n, i, k, l, o, h, st, sp, flat
    logical :: ok
    evstairs = .false.; s = -1
    st = merge(16, 8, fast)*FU; sp = merge(4*FU, FU/4, fast)
    do
      s = nexttag(tag, s); if (s < 0) exit
      if (sc(s)%mover /= 0) cycle
      evstairs = .true.
      h = sc(s)%fh + st; flat = sc(s)%fpic
      call stair(s)
      do
        ok = .false.
        do k = 0, sc(s)%nlines-1
          l = sline(s, k)
          if (iand(ln(l)%flags, 4) == 0 .or. ln(l)%fsec /= s .or. ln(l)%bsec < 0) cycle
          o = ln(l)%bsec
          if (sc(o)%fpic /= flat) cycle
          h = h + st
          if (sc(o)%mover /= 0) cycle
          s = o; call stair(s); ok = .true.; exit
        end do
        if (.not. ok) exit
      end do
    end do
  contains
    subroutine stair(q)
      integer, intent(in) :: q
      i = newmover(K_FLOOR, q, .true.)
      mv(i)%typ = 0; mv(i)%dir = 1; mv(i)%speed = sp; mv(i)%dest = h; mv(i)%crush = 10
    end subroutine stair
  end function evstairs
  logical function evdonut(tag)
    integer, intent(in) :: tag
    integer :: s, r, i, k, l, h, f
    evdonut = .false.; s = -1
    do
      s = nexttag(tag, s); if (s < 0) exit
      if (sc(s)%mover /= 0) cycle
      evdonut = .true.
      if (sc(s)%nlines == 0) return
      r = nb(sline(s, 0), s); if (r < 0) return
      do k = 0, sc(r)%nlines-1
        l = sline(r, k)
        if (ln(l)%bsec == s) cycle
        if (ln(l)%bsec < 0) then; h = 0; f = 22; else; h = sc(ln(l)%bsec)%fh; f = sc(ln(l)%bsec)%fpic; end if
        i = newmover(K_FLOOR, r, .true.)
        mv(i)%typ = 11; mv(i)%dir = 1; mv(i)%speed = FU/2; mv(i)%newflat = f; mv(i)%dest = h
        i = newmover(K_FLOOR, s, .true.)
        mv(i)%typ = 0; mv(i)%dir = -1; mv(i)%speed = FU/2; mv(i)%dest = h
        exit
      end do
    end do
  end function evdonut
  logical function evceil(tag, typ)
    integer, intent(in) :: tag, typ
    integer :: s, i, k
    evceil = .false.; s = -1
    if (typ >= 3) then
      do k = 1, 30
        if (actceil(k) /= 0) then
          if (mv(actceil(k))%tag == tag .and. mv(actceil(k))%dir == 0) mv(actceil(k))%dir = mv(actceil(k))%olddir
        end if
      end do
    end if
    do
      s = nexttag(tag, s); if (s < 0) exit
      if (sc(s)%mover /= 0) cycle
      evceil = .true.
      i = newmover(K_CEIL, s, .true.)
      associate (t => mv(i))
        t%typ = typ; t%tag = sc(s)%tag; t%dir = -1; t%speed = FU
        select case (typ)
        case (0); t%bottom = sc(s)%fh
        case (1); t%dir = 1; t%top = highestceil(s)
        case (2); t%bottom = sc(s)%fh + 8*FU
        case (3, 4, 5)
          t%bottom = sc(s)%fh + 8*FU; t%top = sc(s)%ch; t%crush = 1; if (typ == 4) t%speed = 2*FU
        end select
      end associate
      call listceil(i)
    end do
  end function evceil
  subroutine stopceil(tag)
    integer, intent(in) :: tag
    integer :: k
    do k = 1, 30
      if (actceil(k) == 0) cycle
      associate (t => mv(actceil(k)))
        if (t%tag == tag .and. t%dir /= 0) then; t%olddir = t%dir; t%dir = 0; end if
      end associate
    end do
  end subroutine stopceil
  logical function evplat(l, typ, amount)
    integer, intent(in) :: l, typ, amount
    integer :: s, i, k, tag
    evplat = .false.; s = -1; tag = ln(l)%tag
    if (typ == 0) then
      do k = 1, 30
        if (actplat(k) /= 0) then
          if (mv(actplat(k))%tag == tag .and. mv(actplat(k))%phase == 3) mv(actplat(k))%phase = mv(actplat(k))%oldphase
        end if
      end do
    end if
    do
      s = nexttag(tag, s); if (s < 0) exit
      if (sc(s)%mover /= 0) cycle
      evplat = .true.
      i = newmover(K_PLAT, s, .true.)
      associate (t => mv(i))
        t%typ = typ; t%tag = tag
        select case (typ)
        case (3)
          t%speed = FU/2; sc(s)%fpic = sc(ln(l)%fsec)%fpic; t%high = nextfloor(s); sc(s)%special = 0; call snd_sec(s, SFX_stnmov)
        case (2)
          t%speed = FU/2; sc(s)%fpic = sc(ln(l)%fsec)%fpic; t%high = sc(s)%fh + amount*FU; call snd_sec(s, SFX_stnmov)
        case (1, 4)
          t%speed = merge(8, 4, typ == 4)*FU; t%low = lowestfloor(s); t%high = sc(s)%fh; t%wait = 105; t%phase = 1
          call snd_sec(s, SFX_pstart)
        case (0)
          t%speed = FU; t%low = lowestfloor(s); t%high = max(highestfloor(s), sc(s)%fh); t%wait = 105
          t%phase = iand(p_rnd(), 1); call snd_sec(s, SFX_pstart)
        end select
      end associate
      call listplat(i)
    end do
  end function evplat
  subroutine stopplat(tag)
    integer, intent(in) :: tag
    integer :: k
    do k = 1, 30
      if (actplat(k) == 0) cycle
      associate (t => mv(actplat(k)))
        if (t%tag == tag .and. t%phase /= 3) then; t%oldphase = t%phase; t%phase = 3; end if
      end associate
    end do
  end subroutine stopplat
  subroutine evlight(tag, v0)                              ! 0: like the brightest neighbor
    integer, intent(in) :: tag, v0
    integer :: s, v, i, o
    v = v0; s = -1
    do
      s = nexttag(tag, s); if (s < 0) exit
      if (v == 0) then
        do i = 0, sc(s)%nlines-1
          o = nb(sline(s, i), s); if (o >= 0) v = max(v, sc(o)%light)
        end do
      end if
      sc(s)%light = v
    end do
  end subroutine evlight
  subroutine evdark(tag)
    integer, intent(in) :: tag
    integer :: s
    s = -1
    do
      s = nexttag(tag, s); if (s < 0) exit
      sc(s)%light = darkest(s)
    end do
  end subroutine evdark
  subroutine startstrobe(s, dt, instep)
    integer, intent(in) :: s, dt
    logical, intent(in) :: instep
    integer :: i
    i = newmover(K_STROBE, s, .false.)
    associate (t => mv(i))
      t%bright = sc(s)%light; t%dark = darkest(s); if (t%dark == t%bright) t%dark = 0
      t%btime = 5; t%dtime = dt; sc(s)%special = 0
      if (instep) then; t%count = 1; else; t%count = iand(p_rnd(), 7) + 1; end if
    end associate
  end subroutine startstrobe
  subroutine evstrobe(tag)
    integer, intent(in) :: tag
    integer :: s
    s = -1
    do
      s = nexttag(tag, s); if (s < 0) exit
      if (sc(s)%mover /= 0) cycle
      call startstrobe(s, 35, .false.)
    end do
  end subroutine evstrobe
  ! ------------------------------------------------------------------ teleports
  recursive logical function teleport(l, side, m)
    integer, intent(in) :: l, side, m
    integer :: s, t
    teleport = .false.
    if (side == 1 .or. iand(mo(m)%flags, MF_missile) /= 0) return
    s = -1
    do
      s = nexttag(ln(l)%tag, s); if (s < 0) exit
      t = thnext(0)
      do while (t /= 0)
        if (t <= MAXMO) then
          if (mo(t)%alive .and. mo(t)%typ == MT_teleport_destination .and. mo(t)%sec == s) then
            teleport = teleportto(m, mo(t)%x, mo(t)%y, mo(t)%angle); return
          end if
        end if
        t = thnext(t)
      end do
    end do
  end function teleport
  recursive logical function teleportto(m, x, y, angle)
    integer, intent(in) :: m, x, y, angle
    integer :: ox, oy, oz, f, p
    teleportto = .false.
    ox = mo(m)%x; oy = mo(m)%y; oz = mo(m)%z
    if (.not. teleportmove(m, x, y)) return
    if (version /= V_FINAL) mo(m)%z = mo(m)%floorz
    p = mo(m)%player - 1
    if (p >= 0) pl(p)%viewz = mo(m)%z + pl(p)%viewh
    f = spawnmobj(ox, oy, oz, MT_teleport_fog); call snd_mo(f, SFX_telept)
    f = spawnmobj(x + 20*fcos(angle), y + 20*fsin(angle), mo(m)%z, MT_teleport_fog); call snd_mo(f, SFX_telept)
    if (p >= 0) mo(m)%reaction = 18
    mo(m)%angle = angle; mo(m)%momx = 0; mo(m)%momy = 0; mo(m)%momz = 0
    teleportto = .true.
  end function teleportto
  subroutine exitlevel(secret)
    logical, intent(in) :: secret
    secretexit = secret
    if (secret .and. edition == ED_DOOM2) secretexit = findlump('MAP31') >= 0
    gaction = GA_COMPLETED
  end subroutine exitlevel
  ! ------------------------------------------------------------------ switches
  subroutine changeswitch(l, again)
    integer, intent(in) :: l
    logical, intent(in) :: again
    integer :: i, k, w, t, o
    if (.not. again) ln(l)%special = 0
    associate (s => sd(ln(l)%side(0)))
      do i = 1, nswitch*2
        t = swtex(i); o = swtex(ieor(i - 1, 1) + 1)
        w = -1
        if (t == s%top) then; w = 0; s%top = o; else if (t == s%mid) then; w = 1; s%mid = o; else if (t == s%bot) then; w = 2; s%bot = o; end if
        if (w < 0) cycle
        if (btn_line(1) >= 0) then; call snd_sec(btn_sec(1), SFX_swtchn); else; call snd_none(SFX_swtchn); end if
        if (again) then
          do k = 1, MAXBTN
            if (btn_line(k) == l) return
          end do
          do k = 1, MAXBTN
            if (btn_line(k) < 0) then
              btn_line(k) = l; btn_where(k) = w; btn_tex(k) = t; btn_time(k) = 35; btn_sec(k) = ln(l)%fsec; return
            end if
          end do
          call fatal('P_StartButton: no button slots left!')
        end if
        return
      end do
    end associate
  end subroutine changeswitch
  ! ------------------------------------------------------------------ what starts them
  recursive subroutine crossline(l, side, m)
    integer, intent(in) :: l, side, m
    integer :: sp, tag
    logical :: r, isp
    sp = ln(l)%special; tag = ln(l)%tag; isp = mo(m)%player /= 0
    if (.not. isp) then
      if (version > V_12) then
        select case (mo(m)%typ)
        case (MT_rocket, MT_plasma_shot, MT_BFG_shot, MT_imp_shot, MT_cacodemon_shot, MT_baron_shot); return
        end select
      end if
      select case (sp)
      case (4, 10, 88, 39, 97, 125, 126)
      case default; return
      end select
    end if
    select case (sp)
    ! once
    case (2); r = evdoor(tag, 3); call once()
    case (3); r = evdoor(tag, 2); call once()
    case (4); r = evdoor(tag, 0); call once()
    case (5); r = evfloor(tag, l, 3); call once()
    case (6); r = evceil(tag, 4); call once()
    case (8); r = evstairs(tag, .false.); call once()
    case (10); r = evplat(l, 1, 0); call once()
    case (12); call evlight(tag, 0); call once()
    case (13); call evlight(tag, 255); call once()
    case (16); r = evdoor(tag, 1); call once()
    case (17); call evstrobe(tag); call once()
    case (19); r = evfloor(tag, l, 0); call once()
    case (22); r = evplat(l, 3, 0); call once()
    case (25); r = evceil(tag, 3); call once()
    case (30); r = evfloor(tag, l, 5); call once()
    case (35); call evlight(tag, 35); call once()
    case (36); r = evfloor(tag, l, 2); call once()
    case (37); r = evfloor(tag, l, 6); call once()
    case (38); r = evfloor(tag, l, 1); call once()
    case (39); r = teleport(l, side, m); call once()
    case (40); r = evceil(tag, 1); r = evfloor(tag, l, 1); call once()
    case (44); r = evceil(tag, 2); call once()
    case (52); call exitlevel(.false.)
    case (53); r = evplat(l, 0, 0); call once()
    case (54); call stopplat(tag); call once()
    case (56); r = evfloor(tag, l, 9); call once()
    case (57); call stopceil(tag); call once()
    case (58); r = evfloor(tag, l, 7); call once()
    case (59); r = evfloor(tag, l, 8); call once()
    case (104); call evdark(tag); call once()
    case (108); r = evdoor(tag, 5); call once()
    case (109); r = evdoor(tag, 6); call once()
    case (100); r = evstairs(tag, .true.); call once()
    case (110); r = evdoor(tag, 7); call once()
    case (119); r = evfloor(tag, l, 4); call once()
    case (121); r = evplat(l, 4, 0); call once()
    case (124); call exitlevel(.true.)
    case (125); if (.not. isp) then; r = teleport(l, side, m); call once(); end if
    case (130); r = evfloor(tag, l, 10); call once()
    case (141); r = evceil(tag, 5); call once()
    ! again
    case (72); r = evceil(tag, 2)
    case (73); r = evceil(tag, 3)
    case (74); call stopceil(tag)
    case (75); r = evdoor(tag, 2)
    case (76); r = evdoor(tag, 1)
    case (77); r = evceil(tag, 4)
    case (79); call evlight(tag, 35)
    case (80); call evlight(tag, 0)
    case (81); call evlight(tag, 255)
    case (82); r = evfloor(tag, l, 1)
    case (83); r = evfloor(tag, l, 0)
    case (84); r = evfloor(tag, l, 6)
    case (86); r = evdoor(tag, 3)
    case (87); r = evplat(l, 0, 0)
    case (88); r = evplat(l, 1, 0)
    case (89); call stopplat(tag)
    case (90); r = evdoor(tag, 0)
    case (91); r = evfloor(tag, l, 3)
    case (92); r = evfloor(tag, l, 7)
    case (93); r = evfloor(tag, l, 8)
    case (94); r = evfloor(tag, l, 9)
    case (95); r = evplat(l, 3, 0)
    case (96); r = evfloor(tag, l, 5)
    case (97); r = teleport(l, side, m)
    case (98); r = evfloor(tag, l, 2)
    case (105); r = evdoor(tag, 5)
    case (106); r = evdoor(tag, 6)
    case (107); r = evdoor(tag, 7)
    case (120); r = evplat(l, 4, 0)
    case (126); if (.not. isp) r = teleport(l, side, m)
    case (128); r = evfloor(tag, l, 4)
    case (129); r = evfloor(tag, l, 10)
    end select
  contains
    subroutine once()
      ln(l)%special = 0
    end subroutine once
  end subroutine crossline
  recursive logical function useline(m, l, side)
    integer, intent(in) :: m, l, side
    integer :: sp, tag
    logical :: r
    sp = ln(l)%special; tag = ln(l)%tag
    if (side /= 0) then; useline = sp == 124; return; end if
    useline = .false.
    if (mo(m)%player == 0) then
      if (iand(ln(l)%flags, 32) /= 0) return
      if (sp /= 1 .and. (sp < 32 .or. sp > 34)) return
    end if
    useline = .true.
    select case (sp)
    case (1, 26, 27, 28, 31, 32, 33, 34, 117, 118); call directdoor(l, m); return
    ! once
    case (7); call sw(evstairs(tag, .false.), .false.)
    case (9); call sw(evdonut(tag), .false.)
    case (11); call changeswitch(l, .false.); call exitlevel(.false.)
    case (14); call sw(evplat(l, 2, 32), .false.)
    case (15); call sw(evplat(l, 2, 24), .false.)
    case (18); call sw(evfloor(tag, l, 4), .false.)
    case (20); call sw(evplat(l, 3, 0), .false.)
    case (21); call sw(evplat(l, 1, 0), .false.)
    case (23); call sw(evfloor(tag, l, 1), .false.)
    case (29); call sw(evdoor(tag, 0), .false.)
    case (41); call sw(evceil(tag, 0), .false.)
    case (49); call sw(evceil(tag, 3), .false.)
    case (50); call sw(evdoor(tag, 2), .false.)
    case (51); call changeswitch(l, .false.); call exitlevel(.true.)
    case (55); call sw(evfloor(tag, l, 9), .false.)
    case (71); call sw(evfloor(tag, l, 2), .false.)
    case (101); call sw(evfloor(tag, l, 3), .false.)
    case (102); call sw(evfloor(tag, l, 0), .false.)
    case (103); call sw(evdoor(tag, 3), .false.)
    case (111); call sw(evdoor(tag, 5), .false.)
    case (112); call sw(evdoor(tag, 6), .false.)
    case (113); call sw(evdoor(tag, 7), .false.)
    case (122); call sw(evplat(l, 4, 0), .false.)
    case (127); call sw(evstairs(tag, .true.), .false.)
    case (131); call sw(evfloor(tag, l, 10), .false.)
    case (133, 135, 137)
      if (haskey(m, merge(0, merge(2, 1, sp == 135), sp == 133), 'O')) call sw(evdoor(tag, 6), .false.)
    case (140); call sw(evfloor(tag, l, 12), .false.)
    ! again
    case (42); call sw(evdoor(tag, 2), .true.)
    case (43); call sw(evceil(tag, 0), .true.)
    case (45); call sw(evfloor(tag, l, 0), .true.)
    case (60); call sw(evfloor(tag, l, 1), .true.)
    case (61); call sw(evdoor(tag, 3), .true.)
    case (62); call sw(evplat(l, 1, 0), .true.)
    case (63); call sw(evdoor(tag, 0), .true.)
    case (64); call sw(evfloor(tag, l, 3), .true.)
    case (65); call sw(evfloor(tag, l, 9), .true.)
    case (66); call sw(evplat(l, 2, 24), .true.)
    case (67); call sw(evplat(l, 2, 32), .true.)
    case (68); call sw(evplat(l, 3, 0), .true.)
    case (69); call sw(evfloor(tag, l, 4), .true.)
    case (70); call sw(evfloor(tag, l, 2), .true.)
    case (114); call sw(evdoor(tag, 5), .true.)
    case (115); call sw(evdoor(tag, 6), .true.)
    case (116); call sw(evdoor(tag, 7), .true.)
    case (123); call sw(evplat(l, 4, 0), .true.)
    case (132); call sw(evfloor(tag, l, 10), .true.)
    case (99, 134, 136)
      if (haskey(m, merge(0, merge(2, 1, sp == 134), sp == 99), 'O')) call sw(evdoor(tag, 6), .true.)
    case (138); call evlight(tag, 255); call changeswitch(l, .true.)
    case (139); call evlight(tag, 35); call changeswitch(l, .true.)
    end select
    r = .false.
  contains
    subroutine sw(started, again)
      logical, intent(in) :: started, again
      if (started) call changeswitch(l, again)
    end subroutine sw
  end function useline
  recursive subroutine shootline(m, l)
    integer, intent(in) :: m, l
    logical :: r
    if (mo(m)%player == 0 .and. ln(l)%special /= 46) return
    select case (ln(l)%special)
    case (24); r = evfloor(ln(l)%tag, l, 3); call changeswitch(l, .false.)
    case (46); r = evdoor(ln(l)%tag, 3); call changeswitch(l, .true.)
    case (47); r = evplat(l, 3, 0); call changeswitch(l, .false.)
    end select
  end subroutine shootline
  recursive subroutine specialsector(p)
    integer, intent(in) :: p
    integer :: s, m
    logical :: tick
    m = pl(p)%mo; s = mo(m)%sec
    if (mo(m)%z /= sc(s)%fh) return
    tick = iand(leveltime, 31) == 0
    select case (sc(s)%special)
    case (5); if (pl(p)%power(3) == 0 .and. tick) call damage(m, 0, 0, 10)
    case (7); if (pl(p)%power(3) == 0 .and. tick) call damage(m, 0, 0, 5)
    case (4, 16)
      if (pl(p)%power(3) /= 0) then; if (p_rnd() >= 5) return; end if
      if (tick) call damage(m, 0, 0, 20)
    case (9); pl(p)%secrets = pl(p)%secrets + 1; sc(s)%special = 0
    case (11)
      pl(p)%cheats = iand(pl(p)%cheats, not(2))
      if (tick) call damage(m, 0, 0, 20)
      if (pl(p)%health <= 10) call exitlevel(.false.)
    case default; call fatal('P_PlayerInSpecialSector: unknown special '//itoa(sc(s)%special))
    end select
  end subroutine specialsector
  ! ------------------------------------------------------------------ the end of each tic
  subroutine update_specials()
    integer :: i, p, k
    if (leveltimer > 0) then
      leveltimer = leveltimer - 1; if (leveltimer == 0) call exitlevel(.false.)
    end if
    do i = 1, nanim
      do p = anfirst(i), anfirst(i) + ancount(i) - 1
        k = anfirst(i) + mod(leveltime/8 + p, ancount(i))
        if (anflat(i)) then; if (p >= 0 .and. p <= ubound(flattrans, 1)) flattrans(p) = k; else; textrans(p) = k; end if
      end do
    end do
    do i = 1, nscroll
      if (ln(scrolls(i))%special == 48) sd(ln(scrolls(i))%side(0))%xoff = sd(ln(scrolls(i))%side(0))%xoff + FU
    end do
    do i = 1, MAXBTN
      if (btn_line(i) < 0) cycle
      btn_time(i) = btn_time(i) - 1
      if (btn_time(i) == 0) then
        associate (s => sd(ln(btn_line(i))%side(0)))
          select case (btn_where(i))
          case (0); s%top = btn_tex(i)
          case (1); s%mid = btn_tex(i)
          case (2); s%bot = btn_tex(i)
          end select
        end associate
        call startsnd(SRC_BTN, i, SFX_swtchn)
        btn_line(i) = -1; btn_sec(i) = -1; btn_tex(i) = 0; btn_where(i) = 0
      end if
    end do
  end subroutine update_specials
  ! ------------------------------------------------------------------ start of the program, start of a level
  subroutine init_specials()
    integer :: i, a, b, g
    nanim = 0
    do i = 0, NUMAN-1
      if (an_flat(i) /= 0) then
        if (findlump(an_first(i)) < 0) cycle
        a = flatnum(an_first(i)); b = flatnum(an_last(i))
      else
        if (texfind(an_first(i)) < 0) cycle
        a = texnum(an_first(i)); b = texnum(an_last(i))
      end if
      nanim = nanim + 1; anfirst(nanim) = a; ancount(nanim) = b - a + 1; anflat(nanim) = an_flat(i) /= 0
      if (b - a + 1 < 2) call fatal('P_InitPicAnims: bad cycle from '//trim(an_first(i))//' to '//trim(an_last(i)))
    end do
    g = 1; if (edition == ED_REGISTERED .or. edition == ED_RETAIL) g = 2
    if (edition == ED_DOOM2) g = 3
    nswitch = 0
    do i = 0, NUMSW-1
      if (sw_game(i) > g) cycle
      nswitch = nswitch + 1; swtex(2*nswitch-1) = texnum(sw_off(i)); swtex(2*nswitch) = texnum(sw_on(i))
    end do
  end subroutine init_specials
  subroutine spawnspecials()
    integer :: s, i, l
    leveltimer = 0
    if (deathmatch /= 0 .and. timelimit > 0) leveltimer = timelimit*2100
    actceil = 0; actplat = 0; btn_line = -1; btn_sec = -1; btn_time = 0; btn_tex = 0; btn_where = 0
    do s = 0, nsc-1
      select case (sc(s)%special)
      case (1)
        i = newmover(K_FLASH, s, .false.); sc(s)%special = 0
        mv(i)%bright = sc(s)%light; mv(i)%dark = darkest(s); mv(i)%btime = 64; mv(i)%dtime = 7
        mv(i)%count = iand(p_rnd(), 64) + 1
      case (2); call startstrobe(s, 15, .false.)
      case (3); call startstrobe(s, 35, .false.)
      case (4); call startstrobe(s, 15, .false.); sc(s)%special = 4
      case (8)
        i = newmover(K_GLOW, s, .false.); sc(s)%special = 0
        mv(i)%bright = sc(s)%light; mv(i)%dark = darkest(s); mv(i)%dir = -1
      case (9); totsecrets = totsecrets + 1
      case (10)
        i = newmover(K_DOOR, s, .true.); sc(s)%special = 0
        mv(i)%typ = 0; mv(i)%speed = 2*FU; mv(i)%dir = 0; mv(i)%count = 1050
      case (12); call startstrobe(s, 35, .true.)
      case (13); call startstrobe(s, 15, .true.)
      case (14)
        i = newmover(K_DOOR, s, .true.); sc(s)%special = 0
        mv(i)%typ = 4; mv(i)%speed = 2*FU; mv(i)%dir = 2; mv(i)%count = 10500; mv(i)%wait = 150; mv(i)%top = lowestceil(s) - 4*FU
      case (17)
        if (version > V_12) then
          i = newmover(K_FIRE, s, .false.); sc(s)%special = 0
          mv(i)%bright = sc(s)%light; mv(i)%dark = darkest(s) + 16; mv(i)%count = 4
        end if
      end select
    end do
    nscroll = 0
    do l = 0, nln-1
      if (ln(l)%special == 48) then
        if (nscroll >= 64) call fatal('Too many scrolling wall linedefs! (Vanilla limit is 64)')
        nscroll = nscroll + 1; scrolls(nscroll) = l
      end if
    end do
  end subroutine spawnspecials
