! Chapter 05 sec. 0-12: line sides (1.1/1.2), crossing fraction (1.4), openings (1.5), blocks and object lists (2),
! position check (3), moving (4), teleport placement (5), sliding (6), traces (7), aiming (8), shots (9), using (10),
! blasts (11), moving floors/ceilings (12), overflows (14). Results that outlive rules are globals in m_defs.
! Also the version 1.2 sight (16 sec. 16.5.9), because it uses the trace machinery.
! Every procedure here is declared in m_play.f90 (see the comment there for the spec section).
submodule (m_play) p_map
  use m_sound
  use m_data, only: r_pointinsubsector
  implicit none

  ! ---- traces (05 sec. 7)
  type(divline_t) :: trace
  logical :: earlyout = .false.
  type(intercept_t), allocatable :: intercepts(:)
  integer(int32) :: numintercepts = 0
  integer(int32) :: addmode = 0            ! 0 normal, 1 version 1.2 sight collecting

  ! ---- aiming / shots
  integer(int32) :: shootthing = 0, shootz = 0, la_damage = 0, aimslope = 0, topslope = 0, bottomslope = 0
  ! ---- sliding
  integer(int32) :: slidemo = 0, bestslidefrac = 0, bestslideline = -1, secondslidefrac = 0, secondslideline = -1
  integer(int32) :: tmxmove = 0, tmymove = 0
  ! ---- use
  integer(int32) :: usething = 0
  ! ---- blast
  integer(int32) :: bombspot = 0, bombsource = 0, bombdamage = 0
  ! ---- version 1.2 sight
  integer(int32) :: s12z = 0, s12top = 0, s12bot = 0

contains

  ! ================================================================== 05 sec. 1
  pure integer(int32) function side_of_line(x, y, lx, ly, ldx, ldy) result(side)
    integer(int32), intent(in) :: x, y, lx, ly, ldx, ldy
    integer(int32) :: dx, dy, left, right
    if (ldx == 0) then
      if (x <= lx) then
        side = merge(1, 0, ldy > 0)
      else
        side = merge(1, 0, ldy < 0)
      end if
      return
    end if
    if (ldy == 0) then
      if (y <= ly) then
        side = merge(1, 0, ldx < 0)
      else
        side = merge(1, 0, ldx > 0)
      end if
      return
    end if
    dx = x - lx
    dy = y - ly
    left = fixedmul(shifta(ldy, FRACBITS), dx)
    right = fixedmul(dy, shifta(ldx, FRACBITS))
    side = merge(0, 1, right < left)
  end function side_of_line

  module procedure p_pointonlineside
    side = side_of_line(x, y, vertexes(lines(ld)%v1)%x, vertexes(lines(ld)%v1)%y, lines(ld)%dx, lines(ld)%dy)
  end procedure p_pointonlineside

  module procedure p_pointondivlineside
    integer(int32) :: dx, dy, left, right
    if (dl%dx == 0) then
      if (x <= dl%x) then
        side = merge(1, 0, dl%dy > 0)
      else
        side = merge(1, 0, dl%dy < 0)
      end if
      return
    end if
    if (dl%dy == 0) then
      if (y <= dl%y) then
        side = merge(1, 0, dl%dx < 0)
      else
        side = merge(1, 0, dl%dx > 0)
      end if
      return
    end if
    dx = x - dl%x
    dy = y - dl%y
    if (iand(ieor(ieor(dl%dy, dl%dx), ieor(dx, dy)), MININT) /= 0) then
      if (iand(ieor(dl%dy, dx), MININT) /= 0) then
        side = 1
      else
        side = 0
      end if
      return
    end if
    left = fixedmul(shifta(dl%dy, 8), shifta(dx, 8))
    right = fixedmul(shifta(dy, 8), shifta(dl%dx, 8))
    side = merge(0, 1, right < left)
  end procedure p_pointondivlineside

  module procedure p_boxonlineside
    integer(int32) :: p1, p2, vx, vy
    vx = vertexes(lines(ld)%v1)%x
    vy = vertexes(lines(ld)%v1)%y
    select case (lines(ld)%slopetype)
    case (ST_HORIZONTAL)
      p1 = merge(1, 0, box(BOXTOP) > vy)
      p2 = merge(1, 0, box(BOXBOTTOM) > vy)
      if (lines(ld)%dx < 0) then
        p1 = ieor(p1, 1); p2 = ieor(p2, 1)
      end if
    case (ST_VERTICAL)
      p1 = merge(1, 0, box(BOXRIGHT) < vx)
      p2 = merge(1, 0, box(BOXLEFT) < vx)
      if (lines(ld)%dy < 0) then
        p1 = ieor(p1, 1); p2 = ieor(p2, 1)
      end if
    case (ST_POSITIVE)
      p1 = p_pointonlineside(box(BOXLEFT), box(BOXTOP), ld)
      p2 = p_pointonlineside(box(BOXRIGHT), box(BOXBOTTOM), ld)
    case default
      p1 = p_pointonlineside(box(BOXRIGHT), box(BOXTOP), ld)
      p2 = p_pointonlineside(box(BOXLEFT), box(BOXBOTTOM), ld)
    end select
    if (p1 == p2) then
      side = p1
    else
      side = -1
    end if
  end procedure p_boxonlineside

  module procedure p_makedivline
    dl%x = vertexes(lines(ld)%v1)%x
    dl%y = vertexes(lines(ld)%v1)%y
    dl%dx = lines(ld)%dx
    dl%dy = lines(ld)%dy
  end procedure p_makedivline

  module procedure p_interceptvector
    integer(int32) :: den, num
    den = fixedmul(shifta(v1%dy, 8), v2%dx) - fixedmul(shifta(v1%dx, 8), v2%dy)
    if (den == 0) then
      frac = 0
      return
    end if
    num = fixedmul(shifta(v1%x - v2%x, 8), v1%dy) + fixedmul(shifta(v2%y - v1%y, 8), v1%dx)
    frac = fixeddiv(num, den)
  end procedure p_interceptvector

  module procedure p_lineopening
    integer(int32) :: f, b
    if (lines(ld)%sidenum(1) == -1 .or. lines(ld)%backsector < 0) then
      openrange = 0
      return
    end if
    f = lines(ld)%frontsector
    b = lines(ld)%backsector
    if (sectors(f)%ceilingheight < sectors(b)%ceilingheight) then
      opentop = sectors(f)%ceilingheight
    else
      opentop = sectors(b)%ceilingheight
    end if
    if (sectors(f)%floorheight > sectors(b)%floorheight) then
      openbottom = sectors(f)%floorheight
      lowfloor = sectors(b)%floorheight
    else
      openbottom = sectors(b)%floorheight
      lowfloor = sectors(f)%floorheight
    end if
    openrange = opentop - openbottom
  end procedure p_lineopening

  ! ================================================================== 05 sec. 2
  pure integer(int32) function blockx(x)
    integer(int32), intent(in) :: x
    blockx = shifta(x - bmaporgx, MAPBLOCKSHIFT)
  end function blockx

  pure integer(int32) function blocky(y)
    integer(int32), intent(in) :: y
    blocky = shifta(y - bmaporgy, MAPBLOCKSHIFT)
  end function blocky

  !> cell index for (bx, by) with the current grid, -1 if outside the grid or past the stored list (after 14.2)
  integer(int32) function cellindex(bx, by)
    integer(int32), intent(in) :: bx, by
    cellindex = -1
    if (bx < 0 .or. by < 0 .or. bx >= bmapwidth .or. by >= bmapheight) return
    cellindex = by * bmapwidth + bx
    if (cellindex < 0 .or. cellindex > ubound(blocklinks, 1)) cellindex = -1
  end function cellindex

  module procedure p_unsetthingposition
    integer(int32) :: c
    associate (m => mobjs(mo))
      if (iand(m%flags, MF_NOT_IN_SECTOR_LIST) == 0) then
        if (m%snext /= 0) mobjs(m%snext)%sprev = m%sprev
        if (m%sprev /= 0) then
          mobjs(m%sprev)%snext = m%snext
        else
          sectors(subsectors(m%subsector)%sector)%thinglist = m%snext
        end if
      end if
      if (iand(m%flags, MF_NOT_IN_BLOCKMAP) == 0) then
        if (m%bnext /= 0) mobjs(m%bnext)%bprev = m%bprev
        if (m%bprev /= 0) then
          mobjs(m%bprev)%bnext = m%bnext
        else
          c = cellindex(blockx(m%x), blocky(m%y))
          if (c >= 0) blocklinks(c) = m%bnext
        end if
        m%blockcell = -1
      end if
    end associate
  end procedure p_unsetthingposition

  module procedure p_setthingposition
    integer(int32) :: ss, sec, c
    ss = r_pointinsubsector(mobjs(mo)%x, mobjs(mo)%y)
    mobjs(mo)%subsector = ss
    if (iand(mobjs(mo)%flags, MF_NOT_IN_SECTOR_LIST) == 0) then
      sec = subsectors(ss)%sector
      mobjs(mo)%sprev = 0
      mobjs(mo)%snext = sectors(sec)%thinglist
      if (sectors(sec)%thinglist /= 0) mobjs(sectors(sec)%thinglist)%sprev = mo
      sectors(sec)%thinglist = mo
    end if
    if (iand(mobjs(mo)%flags, MF_NOT_IN_BLOCKMAP) == 0) then
      c = cellindex(blockx(mobjs(mo)%x), blocky(mobjs(mo)%y))
      if (c >= 0) then
        mobjs(mo)%bprev = 0
        mobjs(mo)%bnext = blocklinks(c)
        if (blocklinks(c) /= 0) mobjs(blocklinks(c))%bprev = mo
        blocklinks(c) = mo
        mobjs(mo)%blockcell = c
      else
        mobjs(mo)%bnext = 0
        mobjs(mo)%bprev = 0
        mobjs(mo)%blockcell = -1
      end if
    end if
  end procedure p_setthingposition

  module procedure p_blocklinesiterator
    integer(int32) :: cell, i, ld, ub
    cont = .true.
    if (x < 0 .or. y < 0 .or. x >= bmapwidth .or. y >= bmapheight) return
    ub = ubound(blockmaplump, 1)
    cell = y * bmapwidth + x
    if (cell < 0 .or. 4 + cell > ub) return
    i = iand(blockmaplump(4 + cell), 65535)
    do while (i <= ub)
      ld = blockmaplump(i)
      if (ld == -1) exit
      i = i + 1
      if (ld < 0 .or. ld >= numlines) cycle
      if (lines(ld)%validcount == validcount) cycle
      lines(ld)%validcount = validcount
      if (.not. func(ld)) then
        cont = .false.
        return
      end if
    end do
  end procedure p_blocklinesiterator

  module procedure p_blockthingsiterator
    integer(int32) :: mo, c
    cont = .true.
    c = cellindex(x, y)
    if (c < 0) return
    mo = blocklinks(c)
    do while (mo /= 0)
      if (.not. func(mo)) then
        cont = .false.
        return
      end if
      mo = mobjs(mo)%bnext
    end do
  end procedure p_blockthingsiterator

  ! ================================================================== 05 sec. 3
  !> a touched line joins the list (05 sec. 3.3 step 4), with the overflow of 14.1
  subroutine add_spechit(ld)
    integer(int32), intent(in) :: ld
    integer(int32), allocatable :: tmp(:)
    integer(int32) :: addr
    if (.not. allocated(spechit)) allocate (spechit(64))
    if (numspechit >= 0) then
      if (numspechit + 1 > size(spechit)) then
        allocate (tmp(2 * size(spechit))); tmp(1:size(spechit)) = spechit; call move_alloc(tmp, spechit)
      end if
      spechit(numspechit + 1) = ld
    end if
    numspechit = numspechit + 1
    if (numspechit >= 9 .and. numspechit <= 14) then
      addr = wrap32(int(z'01C09C98', int64) + 62_int64 * int(ld, int64))
      select case (numspechit)
      case (9)
        tmbbox(BOXTOP) = addr
      case (10)
        tmbbox(BOXBOTTOM) = addr
      case (11)
        tmbbox(BOXLEFT) = addr
      case (12)
        tmbbox(BOXRIGHT) = addr
      case (13)
        crushchange = .true.
      case (14)
        nofit = .false.
      end select
    end if
  end subroutine add_spechit

  logical function pit_checkline(ld) result(cont)
    integer(int32), intent(in) :: ld
    cont = .true.
    if (tmbbox(BOXRIGHT) <= lines(ld)%bbox(BOXLEFT) .or. tmbbox(BOXLEFT) >= lines(ld)%bbox(BOXRIGHT) .or. &
        tmbbox(BOXTOP) <= lines(ld)%bbox(BOXBOTTOM) .or. tmbbox(BOXBOTTOM) >= lines(ld)%bbox(BOXTOP)) return
    if (p_boxonlineside(tmbbox, ld) /= -1) return
    if (lines(ld)%backsector < 0) then
      cont = .false.
      return
    end if
    if (iand(mobjs(tmthing)%flags, MF_MISSILE) == 0) then
      if (iand(lines(ld)%flags, ML_BLOCKING) /= 0) then
        cont = .false.
        return
      end if
      if (mobjs(tmthing)%player == 0 .and. iand(lines(ld)%flags, ML_BLOCKMONSTERS) /= 0) then
        cont = .false.
        return
      end if
    end if
    call p_lineopening(ld)
    if (opentop < tmceilingz) then
      tmceilingz = opentop
      ceilingline = ld
    end if
    if (openbottom > tmfloorz) tmfloorz = openbottom
    if (lowfloor < tmdropoffz) tmdropoffz = lowfloor
    if (lines(ld)%special /= 0) call add_spechit(ld)
  end function pit_checkline

  logical function pit_checkthing(thing) result(cont)
    integer(int32), intent(in) :: thing
    integer(int32) :: blockdist, damage, r, tg, tt
    logical :: solid, ok
    cont = .true.
    if (iand(mobjs(thing)%flags, ior(MF_SOLID, ior(MF_PICKUP, MF_SHOOTABLE))) == 0) return
    blockdist = mobjs(thing)%radius + mobjs(tmthing)%radius
    if (iabs32(mobjs(thing)%x - tmx) >= blockdist .or. iabs32(mobjs(thing)%y - tmy) >= blockdist) return
    if (thing == tmthing) return
    ! charging lost soul
    if (iand(mobjs(tmthing)%flags, MF_CHARGING) /= 0) then
      r = p_random()
      damage = (mod(r, 8) + 1) * mobjinfo(mobjs(tmthing)%type)%damage
      tt = tmthing
      call p_damagemobj(thing, tt, tt, damage)
      ! tmthing is re-read: a check within the check may have changed it (05 sec. 3.2)
      mobjs(tmthing)%flags = iand(mobjs(tmthing)%flags, not(MF_CHARGING))
      mobjs(tmthing)%momx = 0
      mobjs(tmthing)%momy = 0
      mobjs(tmthing)%momz = 0
      ok = p_setmobjstate(tmthing, mobjinfo(mobjs(tmthing)%type)%spawnstate)
      cont = .false.
      return
    end if
    ! missile
    if (iand(mobjs(tmthing)%flags, MF_MISSILE) /= 0) then
      if (mobjs(tmthing)%z > mobjs(thing)%z + mobjs(thing)%height) return
      if (mobjs(tmthing)%z + mobjs(tmthing)%height < mobjs(thing)%z) return
      tg = mobjs(tmthing)%target
      if (tg /= 0) then
        tt = mobjs(tg)%type
        if (tt == mobjs(thing)%type .or. (tt == MT_HELL_KNIGHT .and. mobjs(thing)%type == MT_BARON) .or. &
            (tt == MT_BARON .and. mobjs(thing)%type == MT_HELL_KNIGHT)) then
          if (thing == tg) return
          if (mobjs(thing)%type /= MT_PLAYER) then
            cont = .false.
            return
          end if
        end if
      end if
      if (iand(mobjs(thing)%flags, MF_SHOOTABLE) == 0) then
        cont = iand(mobjs(thing)%flags, MF_SOLID) == 0
        return
      end if
      r = p_random()
      damage = (mod(r, 8) + 1) * mobjinfo(mobjs(tmthing)%type)%damage
      tt = tmthing
      tg = mobjs(tt)%target
      call p_damagemobj(thing, tt, tg, damage)
      cont = .false.
      return
    end if
    ! item
    if (iand(mobjs(thing)%flags, MF_PICKUP) /= 0) then
      solid = iand(mobjs(thing)%flags, MF_SOLID) /= 0
      if (iand(tmflags, MF_PICKS_UP_ITEMS) /= 0) call p_touchspecialthing(thing, tmthing)
      cont = .not. solid
      return
    end if
    cont = iand(mobjs(thing)%flags, MF_SOLID) == 0
  end function pit_checkthing

  !> step 1 of the position check (shared with the teleport placement)
  subroutine check_start(thing, x, y)
    integer(int32), intent(in) :: thing, x, y
    integer(int32) :: ss, sec
    tmthing = thing
    tmflags = mobjs(thing)%flags
    tmx = x
    tmy = y
    tmbbox(BOXTOP) = y + mobjs(thing)%radius
    tmbbox(BOXBOTTOM) = y - mobjs(thing)%radius
    tmbbox(BOXRIGHT) = x + mobjs(thing)%radius
    tmbbox(BOXLEFT) = x - mobjs(thing)%radius
    ss = r_pointinsubsector(x, y)
    sec = subsectors(ss)%sector
    ceilingline = -1
    tmfloorz = sectors(sec)%floorheight
    tmdropoffz = tmfloorz
    tmceilingz = sectors(sec)%ceilingheight
    validcount = validcount + 1
    numspechit = 0
  end subroutine check_start

  module procedure p_checkposition
    integer(int32) :: xl, xh, yl, yh, bx, by
    call check_start(thing, x, y)
    ok = .true.
    if (iand(tmflags, MF_NO_CLIPPING) /= 0) return
    xl = blockx(tmbbox(BOXLEFT) - MAXRADIUS)
    xh = blockx(tmbbox(BOXRIGHT) + MAXRADIUS)
    yl = blocky(tmbbox(BOXBOTTOM) - MAXRADIUS)
    yh = blocky(tmbbox(BOXTOP) + MAXRADIUS)
    do bx = xl, xh
      do by = yl, yh
        if (.not. p_blockthingsiterator(bx, by, pit_checkthing)) then
          ok = .false.
          return
        end if
      end do
    end do
    xl = blockx(tmbbox(BOXLEFT))
    xh = blockx(tmbbox(BOXRIGHT))
    yl = blocky(tmbbox(BOXBOTTOM))
    yh = blocky(tmbbox(BOXTOP))
    do bx = xl, xh
      do by = yl, yh
        if (.not. p_blocklinesiterator(bx, by, pit_checkline)) then
          ok = .false.
          return
        end if
      end do
    end do
  end procedure p_checkposition

  ! ================================================================== 05 sec. 4
  module procedure p_trymove
    integer(int32) :: oldx, oldy, ld, side, oldside
    logical :: more
    floatok = .false.
    ok = .false.
    if (.not. p_checkposition(thing, x, y)) return
    associate (m => mobjs(thing))
      if (iand(m%flags, MF_NO_CLIPPING) == 0) then
        if (tmceilingz - tmfloorz < m%height) return
        floatok = .true.
        if (iand(m%flags, MF_TELEPORTING) == 0 .and. tmceilingz - m%z < m%height) return
        if (iand(m%flags, MF_TELEPORTING) == 0 .and. tmfloorz - m%z > 24 * FRACUNIT) return
        if (iand(m%flags, ior(MF_CROSSES_LEDGES, MF_FLOATS)) == 0 .and. tmfloorz - tmdropoffz > 24 * FRACUNIT) return
      end if
    end associate
    call p_unsetthingposition(thing)
    oldx = mobjs(thing)%x
    oldy = mobjs(thing)%y
    mobjs(thing)%floorz = tmfloorz
    mobjs(thing)%ceilingz = tmceilingz
    mobjs(thing)%x = x
    mobjs(thing)%y = y
    call p_setthingposition(thing)
    ok = .true.
    if (iand(mobjs(thing)%flags, ior(MF_TELEPORTING, MF_NO_CLIPPING)) == 0) then
      do
        more = numspechit /= 0          ! while (numspechit--)
        numspechit = numspechit - 1
        if (.not. more) exit
        if (numspechit < 0) exit        ! (the original would read before the list; never happens normally)
        ld = spechit(numspechit + 1)
        side = p_pointonlineside(mobjs(thing)%x, mobjs(thing)%y, ld)
        oldside = p_pointonlineside(oldx, oldy, ld)
        if (side /= oldside) then
          if (lines(ld)%special /= 0) call p_crossspecialline(ld, oldside, thing)
        end if
      end do
    end if
  end procedure p_trymove

  ! ================================================================== 05 sec. 5
  logical function pit_stompthing(thing) result(cont)
    integer(int32), intent(in) :: thing
    integer(int32) :: blockdist, tt
    cont = .true.
    if (iand(mobjs(thing)%flags, MF_SHOOTABLE) == 0) return
    blockdist = mobjs(thing)%radius + mobjs(tmthing)%radius
    if (iabs32(mobjs(thing)%x - tmx) >= blockdist .or. iabs32(mobjs(thing)%y - tmy) >= blockdist) return
    if (thing == tmthing) return
    if (mobjs(tmthing)%player == 0 .and. gamemap /= 30) then
      cont = .false.
      return
    end if
    tt = tmthing
    call p_damagemobj(thing, tt, tt, 10000)
  end function pit_stompthing

  module procedure p_teleportmove
    integer(int32) :: xl, xh, yl, yh, bx, by
    call check_start(thing, x, y)
    ok = .false.
    xl = blockx(tmbbox(BOXLEFT) - MAXRADIUS)
    xh = blockx(tmbbox(BOXRIGHT) + MAXRADIUS)
    yl = blocky(tmbbox(BOXBOTTOM) - MAXRADIUS)
    yh = blocky(tmbbox(BOXTOP) + MAXRADIUS)
    do bx = xl, xh
      do by = yl, yh
        if (.not. p_blockthingsiterator(bx, by, pit_stompthing)) return
      end do
    end do
    call p_unsetthingposition(thing)
    mobjs(thing)%floorz = tmfloorz
    mobjs(thing)%ceilingz = tmceilingz
    mobjs(thing)%x = x
    mobjs(thing)%y = y
    call p_setthingposition(thing)
    ok = .true.
  end procedure p_teleportmove

  ! ================================================================== 05 sec. 6
  logical function ptr_slidetraverse(icpt) result(cont)
    type(intercept_t), intent(in) :: icpt
    integer(int32) :: li
    if (.not. icpt%isaline) call i_error('PTR_SlideTraverse: not a line?')
    li = icpt%line
    cont = .true.
    if (iand(lines(li)%flags, ML_TWOSIDED) == 0) then
      if (p_pointonlineside(mobjs(slidemo)%x, mobjs(slidemo)%y, li) /= 0) return   ! back side: ignore
    else
      call p_lineopening(li)
      if (.not. (openrange < mobjs(slidemo)%height .or. opentop - mobjs(slidemo)%z < mobjs(slidemo)%height .or. &
                 openbottom - mobjs(slidemo)%z > 24 * FRACUNIT)) return
    end if
    ! blocking
    if (icpt%frac < bestslidefrac) then
      secondslidefrac = bestslidefrac
      secondslideline = bestslideline
      bestslidefrac = icpt%frac
      bestslideline = li
    end if
    cont = .false.
  end function ptr_slidetraverse

  subroutine p_hitslideline(ld)
    integer(int32), intent(in) :: ld
    integer(int32) :: side, lineangle, moveangle, deltaangle, movelen, newlen
    if (lines(ld)%slopetype == ST_HORIZONTAL) then
      tmymove = 0
      return
    end if
    if (lines(ld)%slopetype == ST_VERTICAL) then
      tmxmove = 0
      return
    end if
    side = p_pointonlineside(mobjs(slidemo)%x, mobjs(slidemo)%y, ld)
    lineangle = point_to_angle(0, 0, lines(ld)%dx, lines(ld)%dy)
    if (side == 1) lineangle = lineangle + ANG180
    moveangle = point_to_angle(0, 0, tmxmove, tmymove)
    deltaangle = moveangle - lineangle
    if (ugt(deltaangle, ANG180)) deltaangle = deltaangle + ANG180
    movelen = approx_distance(tmxmove, tmymove)
    newlen = fixedmul(movelen, fcos(deltaangle))
    tmxmove = fixedmul(newlen, fcos(lineangle))
    tmymove = fixedmul(newlen, fsin(lineangle))
  end subroutine p_hitslideline

  module procedure p_slidemove
    integer(int32) :: hitcount, leadx, leady, trailx, traily, newx, newy
    logical :: ok
    slidemo = mo
    hitcount = 0
    do
      hitcount = hitcount + 1
      if (hitcount == 3) exit                    ! stairstep
      associate (m => mobjs(mo))
        if (m%momx > 0) then
          leadx = m%x + m%radius
          trailx = m%x - m%radius
        else
          leadx = m%x - m%radius
          trailx = m%x + m%radius
        end if
        if (m%momy > 0) then
          leady = m%y + m%radius
          traily = m%y - m%radius
        else
          leady = m%y - m%radius
          traily = m%y + m%radius
        end if
      end associate
      bestslidefrac = FRACUNIT + 1
      ok = p_pathtraverse(leadx, leady, leadx + mobjs(mo)%momx, leady + mobjs(mo)%momy, PT_ADDLINES, ptr_slidetraverse)
      ok = p_pathtraverse(trailx, leady, trailx + mobjs(mo)%momx, leady + mobjs(mo)%momy, PT_ADDLINES, &
                          ptr_slidetraverse)
      ok = p_pathtraverse(leadx, traily, leadx + mobjs(mo)%momx, traily + mobjs(mo)%momy, PT_ADDLINES, &
                          ptr_slidetraverse)
      if (bestslidefrac == FRACUNIT + 1) exit    ! stairstep
      bestslidefrac = bestslidefrac - 2048
      if (bestslidefrac > 0) then
        newx = fixedmul(mobjs(mo)%momx, bestslidefrac)
        newy = fixedmul(mobjs(mo)%momy, bestslidefrac)
        if (.not. p_trymove(mo, mobjs(mo)%x + newx, mobjs(mo)%y + newy)) exit   ! stairstep
      end if
      bestslidefrac = FRACUNIT - (bestslidefrac + 2048)
      if (bestslidefrac > FRACUNIT) bestslidefrac = FRACUNIT
      if (bestslidefrac <= 0) return
      tmxmove = fixedmul(mobjs(mo)%momx, bestslidefrac)
      tmymove = fixedmul(mobjs(mo)%momy, bestslidefrac)
      call p_hitslideline(bestslideline)
      mobjs(mo)%momx = tmxmove
      mobjs(mo)%momy = tmymove
      if (p_trymove(mo, mobjs(mo)%x + tmxmove, mobjs(mo)%y + tmymove)) return
    end do
    ! stairstep
    if (.not. p_trymove(mo, mobjs(mo)%x, mobjs(mo)%y + mobjs(mo)%momy)) &
      ok = p_trymove(mo, mobjs(mo)%x + mobjs(mo)%momx, mobjs(mo)%y)
  end procedure p_slidemove

  ! ================================================================== 05 sec. 7
  !> a crossing is noted, with the overflow effects of 05 sec. 14.2
  subroutine add_intercept(frac, isaline, line, thing)
    integer(int32), intent(in) :: frac, line, thing
    logical, intent(in) :: isaline
    type(intercept_t), allocatable :: tmp(:)
    integer(int32) :: n, kind, low, high
    if (.not. allocated(intercepts)) allocate (intercepts(256))
    if (numintercepts + 1 > size(intercepts)) then
      allocate (tmp(2 * size(intercepts))); tmp(1:numintercepts) = intercepts(1:numintercepts)
      call move_alloc(tmp, intercepts)
    end if
    numintercepts = numintercepts + 1
    n = numintercepts
    intercepts(n)%frac = frac
    intercepts(n)%isaline = isaline
    intercepts(n)%line = line
    intercepts(n)%thing = thing
    if (n < 131 .or. n > 150) return
    kind = merge(1, 0, isaline)
    low = iand(frac, 65535)
    if (low >= 32768) low = low - 65536
    high = shifta(frac, 16)
    select case (n)
    case (131)
      openbottom = kind
    case (143)
      bulletslope = kind
    case (145)
      playerstarts(0)%angle = low
      playerstarts(0)%type = high
      playerstarts(0)%options = kind
      playerstarts(1)%x = 0
    case (146)
      playerstarts(1)%type = low
      playerstarts(1)%options = high
      playerstarts(2)%x = kind
      playerstarts(2)%y = 0
    case (147)
      playerstarts(2)%options = low
      playerstarts(3)%x = high
      playerstarts(3)%y = kind
      playerstarts(3)%angle = 0
    case (148)
      bmapwidth = kind
    case (149)
      bmaporgx = frac
      bmaporgy = kind
    case (150)
      bmapheight = frac
    end select
  end subroutine add_intercept

  logical function pit_addlineintercepts(ld) result(cont)
    integer(int32), intent(in) :: ld
    integer(int32) :: s1, s2, frac
    type(divline_t) :: dl
    cont = .true.
    if (addmode == 1) then
      ! version 1.2 sight (16 sec. 16.5.9): both tests with the trace side test
      s1 = p_pointondivlineside(vertexes(lines(ld)%v1)%x, vertexes(lines(ld)%v1)%y, trace)
      s2 = p_pointondivlineside(vertexes(lines(ld)%v2)%x, vertexes(lines(ld)%v2)%y, trace)
      if (s1 == s2) return
      call p_makedivline(ld, dl)
      s1 = p_pointondivlineside(trace%x, trace%y, dl)
      s2 = p_pointondivlineside(trace%x + trace%dx, trace%y + trace%dy, dl)
      if (s1 == s2) return
      if (lines(ld)%backsector < 0) then
        cont = .false.
        return
      end if
      frac = p_interceptvector(trace, dl)
      call add_intercept(frac, .true., ld, 0)
      return
    end if
    if (trace%dx > FRACUNIT * 16 .or. trace%dy > FRACUNIT * 16 .or. trace%dx < -FRACUNIT * 16 .or. &
        trace%dy < -FRACUNIT * 16) then
      s1 = p_pointondivlineside(vertexes(lines(ld)%v1)%x, vertexes(lines(ld)%v1)%y, trace)
      s2 = p_pointondivlineside(vertexes(lines(ld)%v2)%x, vertexes(lines(ld)%v2)%y, trace)
    else
      s1 = p_pointonlineside(trace%x, trace%y, ld)
      s2 = p_pointonlineside(trace%x + trace%dx, trace%y + trace%dy, ld)
    end if
    if (s1 == s2) return
    call p_makedivline(ld, dl)
    frac = p_interceptvector(trace, dl)
    if (frac < 0) return
    if (earlyout .and. frac < FRACUNIT .and. lines(ld)%backsector < 0) then
      cont = .false.
      return
    end if
    call add_intercept(frac, .true., ld, 0)
  end function pit_addlineintercepts

  logical function pit_addthingintercepts(thing) result(cont)
    integer(int32), intent(in) :: thing
    integer(int32) :: x1, y1, x2, y2, s1, s2, frac, r
    type(divline_t) :: dl
    cont = .true.
    r = mobjs(thing)%radius
    if (ieor(trace%dx, trace%dy) > 0) then
      x1 = mobjs(thing)%x - r; y1 = mobjs(thing)%y + r
      x2 = mobjs(thing)%x + r; y2 = mobjs(thing)%y - r
    else
      x1 = mobjs(thing)%x - r; y1 = mobjs(thing)%y - r
      x2 = mobjs(thing)%x + r; y2 = mobjs(thing)%y + r
    end if
    s1 = p_pointondivlineside(x1, y1, trace)
    s2 = p_pointondivlineside(x2, y2, trace)
    if (s1 == s2) return
    dl%x = x1; dl%y = y1; dl%dx = x2 - x1; dl%dy = y2 - y1
    frac = p_interceptvector(trace, dl)
    if (frac < 0) return
    call add_intercept(frac, .false., -1, thing)
  end function pit_addthingintercepts

  logical function traverse_intercepts(func, maxfrac) result(cont)
    procedure(traverser_f) :: func
    integer(int32), intent(in) :: maxfrac
    integer(int32) :: count, i, inn, dist
    type(intercept_t) :: icpt
    cont = .true.
    count = numintercepts
    inn = 0
    do while (count > 0)
      count = count - 1
      dist = MAXINT
      do i = 1, numintercepts
        if (intercepts(i)%frac < dist) then
          dist = intercepts(i)%frac
          inn = i
        end if
      end do
      if (dist > maxfrac) return
      icpt = intercepts(inn)
      if (.not. func(icpt)) then
        cont = .false.
        return
      end if
      intercepts(inn)%frac = MAXINT
    end do
  end function traverse_intercepts

  !> the walk through the grid of 05 sec. 7.1; collects the crossings. .false. if an adder stopped it.
  logical function path_walk(x1in, y1in, x2in, y2in, flags) result(cont)
    integer(int32), intent(in) :: x1in, y1in, x2in, y2in, flags
    integer(int32) :: x1, y1, x2, y2, xt1, yt1, xt2, yt2, mapxstep, mapystep, partial, xstep, ystep
    integer(int32) :: xintercept, yintercept, mapx, mapy, count
    cont = .true.
    earlyout = iand(flags, PT_EARLYOUT) /= 0
    validcount = validcount + 1
    numintercepts = 0
    x1 = x1in; y1 = y1in; x2 = x2in; y2 = y2in
    if (iand(x1 - bmaporgx, MAPBLOCKSIZE - 1) == 0) x1 = x1 + FRACUNIT
    if (iand(y1 - bmaporgy, MAPBLOCKSIZE - 1) == 0) y1 = y1 + FRACUNIT
    trace%x = x1
    trace%y = y1
    trace%dx = x2 - x1
    trace%dy = y2 - y1
    x1 = x1 - bmaporgx
    y1 = y1 - bmaporgy
    xt1 = shifta(x1, MAPBLOCKSHIFT)
    yt1 = shifta(y1, MAPBLOCKSHIFT)
    x2 = x2 - bmaporgx
    y2 = y2 - bmaporgy
    xt2 = shifta(x2, MAPBLOCKSHIFT)
    yt2 = shifta(y2, MAPBLOCKSHIFT)
    if (xt2 > xt1) then
      mapxstep = 1
      partial = FRACUNIT - iand(shifta(x1, MAPBTOFRAC), FRACUNIT - 1)
      ystep = fixeddiv(y2 - y1, iabs32(x2 - x1))
    else if (xt2 < xt1) then
      mapxstep = -1
      partial = iand(shifta(x1, MAPBTOFRAC), FRACUNIT - 1)
      ystep = fixeddiv(y2 - y1, iabs32(x2 - x1))
    else
      mapxstep = 0
      partial = FRACUNIT
      ystep = 256 * FRACUNIT
    end if
    yintercept = shifta(y1, MAPBTOFRAC) + fixedmul(partial, ystep)
    if (yt2 > yt1) then
      mapystep = 1
      partial = FRACUNIT - iand(shifta(y1, MAPBTOFRAC), FRACUNIT - 1)
      xstep = fixeddiv(x2 - x1, iabs32(y2 - y1))
    else if (yt2 < yt1) then
      mapystep = -1
      partial = iand(shifta(y1, MAPBTOFRAC), FRACUNIT - 1)
      xstep = fixeddiv(x2 - x1, iabs32(y2 - y1))
    else
      mapystep = 0
      partial = FRACUNIT
      xstep = 256 * FRACUNIT
    end if
    xintercept = shifta(x1, MAPBTOFRAC) + fixedmul(partial, xstep)
    mapx = xt1
    mapy = yt1
    do count = 0, 63
      if (iand(flags, PT_ADDLINES) /= 0) then
        if (.not. p_blocklinesiterator(mapx, mapy, pit_addlineintercepts)) then
          cont = .false.
          return
        end if
      end if
      if (iand(flags, PT_ADDTHINGS) /= 0) then
        if (.not. p_blockthingsiterator(mapx, mapy, pit_addthingintercepts)) then
          cont = .false.
          return
        end if
      end if
      if (mapx == xt2 .and. mapy == yt2) exit
      if (shifta(yintercept, FRACBITS) == mapy) then
        yintercept = yintercept + ystep
        mapx = mapx + mapxstep
      else if (shifta(xintercept, FRACBITS) == mapx) then
        xintercept = xintercept + xstep
        mapy = mapy + mapystep
      end if
    end do
  end function path_walk

  module procedure p_pathtraverse
    addmode = 0
    cont = path_walk(x1, y1, x2, y2, flags)
    if (.not. cont) return
    cont = traverse_intercepts(trav, FRACUNIT)
  end procedure p_pathtraverse

  ! ================================================================== 05 sec. 8
  logical function ptr_aimtraverse(icpt) result(cont)
    type(intercept_t), intent(in) :: icpt
    integer(int32) :: li, dist, slope, th, thingtopslope, thingbottomslope, f, b
    cont = .false.
    if (icpt%isaline) then
      li = icpt%line
      if (iand(lines(li)%flags, ML_TWOSIDED) == 0) return
      call p_lineopening(li)
      if (openbottom >= opentop) return
      dist = fixedmul(attackrange, icpt%frac)
      f = lines(li)%frontsector
      b = lines(li)%backsector
      if (b < 0) then
        slope = fixeddiv(openbottom - shootz, dist)
        if (slope > bottomslope) bottomslope = slope
        slope = fixeddiv(opentop - shootz, dist)
        if (slope < topslope) topslope = slope
      else
        if (sectors(f)%floorheight /= sectors(b)%floorheight) then
          slope = fixeddiv(openbottom - shootz, dist)
          if (slope > bottomslope) bottomslope = slope
        end if
        if (sectors(f)%ceilingheight /= sectors(b)%ceilingheight) then
          slope = fixeddiv(opentop - shootz, dist)
          if (slope < topslope) topslope = slope
        end if
      end if
      if (topslope <= bottomslope) return
      cont = .true.
      return
    end if
    th = icpt%thing
    cont = .true.
    if (th == shootthing) return
    if (iand(mobjs(th)%flags, MF_SHOOTABLE) == 0) return
    dist = fixedmul(attackrange, icpt%frac)
    thingtopslope = fixeddiv(mobjs(th)%z + mobjs(th)%height - shootz, dist)
    if (thingtopslope < bottomslope) return
    thingbottomslope = fixeddiv(mobjs(th)%z - shootz, dist)
    if (thingbottomslope > topslope) return
    if (thingtopslope > topslope) thingtopslope = topslope
    if (thingbottomslope < bottomslope) thingbottomslope = bottomslope
    aimslope = (thingtopslope + thingbottomslope) / 2
    linetarget = th
    cont = .false.
  end function ptr_aimtraverse

  !> shooter position, trace end and shot height for aiming/shots (shooter 0: height 0 at 0,0,0)
  subroutine shot_setup(t1, angle, distance, x1, y1, x2, y2)
    integer(int32), intent(in) :: t1, angle, distance
    integer(int32), intent(out) :: x1, y1, x2, y2
    integer(int32) :: an, z, h
    an = fineidx(angle)
    x1 = 0; y1 = 0; z = 0; h = 0
    if (t1 /= 0) then
      x1 = mobjs(t1)%x; y1 = mobjs(t1)%y; z = mobjs(t1)%z; h = mobjs(t1)%height
    end if
    x2 = x1 + wrap32(int(shifta(distance, FRACBITS), int64) * int(finecosine(an), int64))
    y2 = y1 + wrap32(int(shifta(distance, FRACBITS), int64) * int(finesine(an), int64))
    shootz = z + shifta(h, 1) + 8 * FRACUNIT
    shootthing = t1
  end subroutine shot_setup

  module procedure p_aimlineattack
    integer(int32) :: x1, y1, x2, y2
    logical :: ok
    call shot_setup(t1, angle, distance, x1, y1, x2, y2)
    topslope = 40960
    bottomslope = -40960
    attackrange = distance
    linetarget = 0
    ok = p_pathtraverse(x1, y1, x2, y2, ior(PT_ADDLINES, PT_ADDTHINGS), ptr_aimtraverse)
    if (linetarget /= 0) then
      slope = aimslope
    else
      slope = 0
    end if
  end procedure p_aimlineattack

  ! ================================================================== 05 sec. 9
  logical function ptr_shoottraverse(icpt) result(cont)
    type(intercept_t), intent(in) :: icpt
    integer(int32) :: li, dist, slope, th, thingtopslope, thingbottomslope, f, b, frac, x, y, z, sh, dmg
    logical :: hit
    sh = shootthing
    dmg = la_damage
    if (icpt%isaline) then
      li = icpt%line
      if (lines(li)%special /= 0) call p_shootspecialline(sh, li)
      hit = iand(lines(li)%flags, ML_TWOSIDED) == 0
      if (.not. hit) then
        call p_lineopening(li)
        dist = fixedmul(attackrange, icpt%frac)
        f = lines(li)%frontsector
        b = lines(li)%backsector
        if (b < 0) then
          slope = fixeddiv(openbottom - shootz, dist)
          if (slope > aimslope) hit = .true.
          if (.not. hit) then
            slope = fixeddiv(opentop - shootz, dist)
            if (slope < aimslope) hit = .true.
          end if
        else
          if (sectors(f)%floorheight /= sectors(b)%floorheight) then
            slope = fixeddiv(openbottom - shootz, dist)
            if (slope > aimslope) hit = .true.
          end if
          if (.not. hit .and. sectors(f)%ceilingheight /= sectors(b)%ceilingheight) then
            slope = fixeddiv(opentop - shootz, dist)
            if (slope < aimslope) hit = .true.
          end if
        end if
      end if
      if (.not. hit) then
        cont = .true.
        return
      end if
      cont = .false.
      frac = icpt%frac - fixeddiv(4 * FRACUNIT, attackrange)
      x = trace%x + fixedmul(trace%dx, frac)
      y = trace%y + fixedmul(trace%dy, frac)
      z = shootz + fixedmul(aimslope, fixedmul(frac, attackrange))
      f = lines(li)%frontsector
      if (sectors(f)%ceilingpic == skyflatnum) then
        if (z > sectors(f)%ceilingheight) return
        b = lines(li)%backsector
        if (b >= 0) then
          if (sectors(b)%ceilingpic == skyflatnum) return
        end if
      end if
      call p_spawnpuff(x, y, z)
      return
    end if
    th = icpt%thing
    cont = .true.
    if (th == shootthing) return
    if (iand(mobjs(th)%flags, MF_SHOOTABLE) == 0) return
    dist = fixedmul(attackrange, icpt%frac)
    thingtopslope = fixeddiv(mobjs(th)%z + mobjs(th)%height - shootz, dist)
    if (thingtopslope < aimslope) return
    thingbottomslope = fixeddiv(mobjs(th)%z - shootz, dist)
    if (thingbottomslope > aimslope) return
    frac = icpt%frac - fixeddiv(10 * FRACUNIT, attackrange)
    x = trace%x + fixedmul(trace%dx, frac)
    y = trace%y + fixedmul(trace%dy, frac)
    z = shootz + fixedmul(aimslope, fixedmul(frac, attackrange))
    if (iand(mobjs(th)%flags, MF_NO_BLOOD) /= 0) then
      call p_spawnpuff(x, y, z)
    else
      call p_spawnblood(x, y, z, dmg)
    end if
    if (dmg /= 0) call p_damagemobj(th, sh, sh, dmg)
    cont = .false.
  end function ptr_shoottraverse

  module procedure p_lineattack
    integer(int32) :: x1, y1, x2, y2
    logical :: ok
    call shot_setup(t1, angle, distance, x1, y1, x2, y2)
    la_damage = damage
    attackrange = distance
    aimslope = slope
    ok = p_pathtraverse(x1, y1, x2, y2, ior(PT_ADDLINES, PT_ADDTHINGS), ptr_shoottraverse)
  end procedure p_lineattack

  ! ================================================================== 05 sec. 10
  logical function ptr_usetraverse(icpt) result(cont)
    type(intercept_t), intent(in) :: icpt
    integer(int32) :: side, ut, li
    logical :: used
    ut = usething
    li = icpt%line
    if (lines(icpt%line)%special == 0) then
      call p_lineopening(icpt%line)
      if (openrange <= 0) then
        call s_startsound(ut, SFX_NOWAY)
        cont = .false.
        return
      end if
      cont = .true.
      return
    end if
    side = 0
    if (p_pointonlineside(mobjs(usething)%x, mobjs(usething)%y, icpt%line) == 1) side = 1
    used = p_usespecialline(ut, li, side)
    cont = .false.
  end function ptr_usetraverse

  module procedure p_uselines
    integer(int32) :: an, x1, y1, x2, y2
    logical :: ok
    usething = players(pn)%mo
    an = fineidx(mobjs(usething)%angle)
    x1 = mobjs(usething)%x
    y1 = mobjs(usething)%y
    x2 = x1 + shifta(USERANGE, FRACBITS) * finecosine(an)
    y2 = y1 + shifta(USERANGE, FRACBITS) * finesine(an)
    ok = p_pathtraverse(x1, y1, x2, y2, PT_ADDLINES, ptr_usetraverse)
  end procedure p_uselines

  ! ================================================================== 05 sec. 11
  logical function pit_radiusattack(thing) result(cont)
    integer(int32), intent(in) :: thing
    integer(int32) :: dx, dy, dist, bs, bsrc, dmg
    cont = .true.
    if (iand(mobjs(thing)%flags, MF_SHOOTABLE) == 0) return
    if (mobjs(thing)%type == MT_CYBERDEMON .or. mobjs(thing)%type == MT_SPIDER_MASTERMIND) return
    dx = iabs32(mobjs(thing)%x - mobjs(bombspot)%x)
    dy = iabs32(mobjs(thing)%y - mobjs(bombspot)%y)
    dist = max(dx, dy)
    dist = shifta(dist - mobjs(thing)%radius, FRACBITS)
    if (dist < 0) dist = 0
    if (dist >= bombdamage) return
    bs = bombspot; bsrc = bombsource; dmg = bombdamage - dist
    if (p_checksight(thing, bs)) call p_damagemobj(thing, bs, bsrc, dmg)
  end function pit_radiusattack

  module procedure p_radiusattack
    integer(int32) :: dist, xl, xh, yl, yh, x, y
    logical :: ok
    dist = shiftl(damage, FRACBITS)      ! (damage + MAXRADIUS) << FRACBITS wraps to this: decision 6
    yh = blocky(mobjs(spot)%y + dist)
    yl = blocky(mobjs(spot)%y - dist)
    xh = blockx(mobjs(spot)%x + dist)
    xl = blockx(mobjs(spot)%x - dist)
    bombspot = spot
    bombsource = source
    bombdamage = damage
    do y = yl, yh
      do x = xl, xh
        ok = p_blockthingsiterator(x, y, pit_radiusattack)
      end do
    end do
  end procedure p_radiusattack

  ! ================================================================== 05 sec. 12
  logical function p_thingheightclip(thing) result(fits)
    integer(int32), intent(in) :: thing
    logical :: onfloor, ok
    onfloor = mobjs(thing)%z == mobjs(thing)%floorz
    ok = p_checkposition(thing, mobjs(thing)%x, mobjs(thing)%y)
    mobjs(thing)%floorz = tmfloorz
    mobjs(thing)%ceilingz = tmceilingz
    if (onfloor) then
      mobjs(thing)%z = mobjs(thing)%floorz
    else
      if (mobjs(thing)%z + mobjs(thing)%height > mobjs(thing)%ceilingz) &
        mobjs(thing)%z = mobjs(thing)%ceilingz - mobjs(thing)%height
    end if
    fits = .not. (mobjs(thing)%ceilingz - mobjs(thing)%floorz < mobjs(thing)%height)
  end function p_thingheightclip

  logical function pit_changesector(thing) result(cont)
    integer(int32), intent(in) :: thing
    integer(int32) :: mo
    logical :: ok
    cont = .true.
    if (p_thingheightclip(thing)) return
    if (mobjs(thing)%health <= 0) then
      ok = p_setmobjstate(thing, S_CRUSHED_REMAINS)
      if (gameversion > GV_1_2) mobjs(thing)%flags = iand(mobjs(thing)%flags, not(MF_SOLID))
      mobjs(thing)%height = 0
      mobjs(thing)%radius = 0
      return
    end if
    if (iand(mobjs(thing)%flags, MF_DROPPED) /= 0) then
      call p_removemobj(thing)
      return
    end if
    if (iand(mobjs(thing)%flags, MF_SHOOTABLE) == 0) return
    nofit = .true.
    if (crushchange .and. iand(leveltime, 3) == 0) then
      call p_damagemobj(thing, 0, 0, 10)
      mo = p_spawnmobj(mobjs(thing)%x, mobjs(thing)%y, mobjs(thing)%z + mobjs(thing)%height / 2, MT_BLOOD)
      mobjs(mo)%momx = shiftl(p_subrandom(), 12)
      mobjs(mo)%momy = shiftl(p_subrandom(), 12)
    end if
  end function pit_changesector

  module procedure p_changesector
    integer(int32) :: x, y
    logical :: ok
    nofit = .false.
    crushchange = crunch
    do x = sectors(sector)%blockbox(BOXLEFT), sectors(sector)%blockbox(BOXRIGHT)
      do y = sectors(sector)%blockbox(BOXBOTTOM), sectors(sector)%blockbox(BOXTOP)
        ok = p_blockthingsiterator(x, y, pit_changesector)
      end do
    end do
    nofit_ = nofit
  end procedure p_changesector

  ! ================================================================== 16 sec. 16.5.9 (version 1.2 sight)
  logical function ptr_sight12(icpt) result(cont)
    type(intercept_t), intent(in) :: icpt
    integer(int32) :: li, slope, f, b
    cont = .false.
    li = icpt%line
    call p_lineopening(li)
    if (openrange <= 0) return
    f = lines(li)%frontsector
    b = lines(li)%backsector
    if (sectors(f)%floorheight /= sectors(b)%floorheight) then
      slope = fixeddiv(openbottom - s12z, icpt%frac)
      if (slope > s12bot) s12bot = slope
    end if
    if (sectors(f)%ceilingheight /= sectors(b)%ceilingheight) then
      slope = fixeddiv(opentop - s12z, icpt%frac)
      if (slope < s12top) s12top = slope
    end if
    if (s12top <= s12bot) return
    cont = .true.
  end function ptr_sight12

  module procedure p_checksight12
    s12z = sz
    s12top = top
    s12bot = bottom
    addmode = 1
    seen = path_walk(mobjs(t1)%x, mobjs(t1)%y, mobjs(t2)%x, mobjs(t2)%y, PT_ADDLINES)
    addmode = 0
    if (.not. seen) return
    seen = traverse_intercepts(ptr_sight12, FRACUNIT)
  end procedure p_checksight12

end submodule p_map
