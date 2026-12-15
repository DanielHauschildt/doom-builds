  ! ===== p_map: movement, hitscan, use, radius attack, sector changes (chapter 05) =====
  logical function PIT_CheckThing(thing) result(r)
    type(mobj_t), target :: thing
    integer :: blockdist, damage
    type(mobj_t), pointer :: tm, shooter
    logical :: solid
    r = .true.
    if (iand(thing%flags, ior(MF_SOLID, ior(MF_SPECIAL, MF_SHOOTABLE))) == 0) return
    tm => tmthing
    blockdist = thing%radius + tm%radius
    if (abs(thing%x - tmx) >= blockdist .or. abs(thing%y - tmy) >= blockdist) return
    if (associated(tm, thing)) return
    if (iand(tm%flags, MF_SKULLFLY) /= 0) then
      damage = (mod(P_Random(), 8) + 1)*mi_damage(tm%type)
      call P_DamageMobj(thing, tm, tm, damage)
      tm%flags = iand(tm%flags, not(MF_SKULLFLY))
      tm%momx = 0; tm%momy = 0; tm%momz = 0
      call P_SetState(tm, mi_spawnstate(tm%type))
      r = .false.
      return
    end if
    if (iand(tm%flags, MF_MISSILE) /= 0) then
      if (tm%z > thing%z + thing%height) return
      if (tm%z + tm%height < thing%z) return
      shooter => tm%target
      if (associated(shooter)) then
        if (shooter%type == thing%type .or. (shooter%type == MT_KNIGHT .and. thing%type == MT_BRUISER) .or. &
            (shooter%type == MT_BRUISER .and. thing%type == MT_KNIGHT)) then
          if (associated(shooter, thing)) return
          if (thing%type /= MT_PLAYER) then
            r = .false.
            return
          end if
        end if
      end if
      if (iand(thing%flags, MF_SHOOTABLE) == 0) then
        r = iand(thing%flags, MF_SOLID) == 0
        return
      end if
      damage = (mod(P_Random(), 8) + 1)*mi_damage(tm%type)
      call P_DamageMobj(thing, tm, shooter, damage)
      r = .false.
      return
    end if
    if (iand(thing%flags, MF_SPECIAL) /= 0) then
      solid = iand(thing%flags, MF_SOLID) /= 0
      if (iand(tmflags, MF_PICKUP) /= 0) call P_TouchSpecialThing(thing, tm)
      r = .not. solid
      return
    end if
    r = iand(thing%flags, MF_SOLID) == 0
  end function

  logical function PIT_CheckLine(li) result(r)
    integer, value :: li
    r = .true.
    if (tmbbox(BOXRIGHT) <= lines(li)%bbox(BOXLEFT) .or. tmbbox(BOXLEFT) >= lines(li)%bbox(BOXRIGHT) .or. &
        tmbbox(BOXTOP) <= lines(li)%bbox(BOXBOTTOM) .or. tmbbox(BOXBOTTOM) >= lines(li)%bbox(BOXTOP)) return
    if (P_BoxOnLineSide(tmbbox, li) /= -1) return
    r = .false.
    if (lines(li)%back == -1) return
    if (iand(tmthing%flags, MF_MISSILE) == 0) then
      if (iand(lines(li)%flags, ML_BLOCKING) /= 0) return
      if (tmthing%player < 0 .and. iand(lines(li)%flags, ML_BLOCKMONSTERS) /= 0) return
    end if
    r = .true.
    call P_LineOpening(li)
    if (opentop < tmceilingz) then
      tmceilingz = opentop; ceilingline = li
    end if
    if (openbottom > tmfloorz) tmfloorz = openbottom
    if (lowfloor < tmdropoffz) tmdropoffz = lowfloor
    if (lines(li)%special /= 0) then
      if (numspechit >= SPECHITMAX) call I_Error('spechit overflow')
      spechit(numspechit) = li
      numspechit = numspechit + 1
      if (numspechit > 8) call SpechitOverrun(li)
    end if
  end function

  subroutine SpechitOverrun(li)
    integer, intent(in) :: li
    integer :: addr
    addr = int(z'01C09C98') + li*62
    select case (numspechit)
    case (9:12); tmbbox(numspechit-9) = addr
    case (13); crushchange = addr
    case (14); nofit = addr /= 0
    end select
  end subroutine

  logical function P_CheckPosition(thing, x, y) result(r)
    type(mobj_t), target :: thing
    integer, intent(in) :: x, y
    integer :: xl, xh, yl, yh, bx, by, s
    call tm_setup(thing, x, y, s)
    r = .true.
    if (iand(tmflags, MF_NOCLIP) /= 0) return
    r = .false.
    xl = shifta(tmbbox(BOXLEFT) - bmaporgx - MAXRADIUS, 23)
    xh = shifta(tmbbox(BOXRIGHT) - bmaporgx + MAXRADIUS, 23)
    yl = shifta(tmbbox(BOXBOTTOM) - bmaporgy - MAXRADIUS, 23)
    yh = shifta(tmbbox(BOXTOP) - bmaporgy + MAXRADIUS, 23)
    do bx = xl, xh
      do by = yl, yh
        if (.not. P_BlockThingsIterator(bx, by, PIT_CheckThing)) return
      end do
    end do
    xl = shifta(tmbbox(BOXLEFT) - bmaporgx, 23)
    xh = shifta(tmbbox(BOXRIGHT) - bmaporgx, 23)
    yl = shifta(tmbbox(BOXBOTTOM) - bmaporgy, 23)
    yh = shifta(tmbbox(BOXTOP) - bmaporgy, 23)
    do bx = xl, xh
      do by = yl, yh
        if (.not. P_BlockLinesIterator(bx, by, PIT_CheckLine)) return
      end do
    end do
    r = .true.
  end function

  subroutine tm_setup(thing, x, y, s)
    type(mobj_t), target :: thing
    integer, intent(in) :: x, y
    integer, intent(out) :: s
    tmthing => thing; tmflags = thing%flags
    tmx = x; tmy = y
    tmbbox(BOXTOP) = y + thing%radius; tmbbox(BOXBOTTOM) = y - thing%radius
    tmbbox(BOXRIGHT) = x + thing%radius; tmbbox(BOXLEFT) = x - thing%radius
    s = subsectors(R_PointInSubsector(x, y))%sector
    ceilingline = -1
    tmfloorz = sectors(s)%floorheight; tmdropoffz = tmfloorz
    tmceilingz = sectors(s)%ceilingheight
    validcount = validcount + 1
    numspechit = 0
  end subroutine

  logical function P_TryMove(thing, x, y) result(r)
    type(mobj_t), target :: thing
    integer, intent(in) :: x, y
    integer :: oldx, oldy, old, ld, side, oldside
    r = .false.
    floatok = .false.
    if (.not. P_CheckPosition(thing, x, y)) return
    if (iand(thing%flags, MF_NOCLIP) == 0) then
      if (tmceilingz - tmfloorz < thing%height) return
      floatok = .true.
      if (iand(thing%flags, MF_TELEPORT) == 0) then
        if (tmceilingz - thing%z < thing%height) return
        if (tmfloorz - thing%z > 24*FRACUNIT) return
      end if
      if (iand(thing%flags, ior(MF_DROPOFF, MF_FLOAT)) == 0 .and. tmfloorz - tmdropoffz > 24*FRACUNIT) return
    end if
    call P_UnsetThingPosition(thing)
    oldx = thing%x; oldy = thing%y
    thing%floorz = tmfloorz; thing%ceilingz = tmceilingz
    thing%x = x; thing%y = y
    call P_SetThingPosition(thing)
    if (iand(thing%flags, ior(MF_TELEPORT, MF_NOCLIP)) == 0) then
      do
        old = numspechit; numspechit = old - 1
        if (old == 0) exit
        ld = spechit(numspechit)
        side = P_PointOnLineSide(thing%x, thing%y, ld)
        oldside = P_PointOnLineSide(oldx, oldy, ld)
        if (side /= oldside .and. lines(ld)%special /= 0) call P_CrossSpecialLine(ld, oldside, thing)
      end do
    end if
    r = .true.
  end function

  logical function P_ThingHeightClip(thing) result(r)
    type(mobj_t), target :: thing
    logical :: onfloor, dummy
    onfloor = thing%z == thing%floorz
    dummy = P_CheckPosition(thing, thing%x, thing%y)
    thing%floorz = tmfloorz; thing%ceilingz = tmceilingz
    if (onfloor) then
      thing%z = thing%floorz
    else if (thing%z + thing%height > thing%ceilingz) then
      thing%z = thing%ceilingz - thing%height
    end if
    r = .not. (thing%ceilingz - thing%floorz < thing%height)
  end function

  logical function PIT_StompThing(thing) result(r)
    type(mobj_t), target :: thing
    integer :: blockdist
    type(mobj_t), pointer :: tm
    r = .true.
    if (iand(thing%flags, MF_SHOOTABLE) == 0) return
    tm => tmthing
    blockdist = thing%radius + tm%radius
    if (abs(thing%x - tmx) >= blockdist .or. abs(thing%y - tmy) >= blockdist) return
    if (associated(tm, thing)) return
    if (tm%player < 0 .and. gamemap /= 30) then
      r = .false.
      return
    end if
    call P_DamageMobj(thing, tm, tm, 10000)
  end function

  logical function P_TeleportMove(thing, x, y) result(r)
    type(mobj_t), target :: thing
    integer, intent(in) :: x, y
    integer :: xl, xh, yl, yh, bx, by, s
    call tm_setup(thing, x, y, s)
    r = .false.
    xl = shifta(tmbbox(BOXLEFT) - bmaporgx - MAXRADIUS, 23)
    xh = shifta(tmbbox(BOXRIGHT) - bmaporgx + MAXRADIUS, 23)
    yl = shifta(tmbbox(BOXBOTTOM) - bmaporgy - MAXRADIUS, 23)
    yh = shifta(tmbbox(BOXTOP) - bmaporgy + MAXRADIUS, 23)
    do bx = xl, xh
      do by = yl, yh
        if (.not. P_BlockThingsIterator(bx, by, PIT_StompThing)) return
      end do
    end do
    call P_UnsetThingPosition(thing)
    thing%floorz = tmfloorz; thing%ceilingz = tmceilingz
    thing%x = x; thing%y = y
    call P_SetThingPosition(thing)
    r = .true.
  end function

  subroutine P_HitSlideLine(ld)
    integer, intent(in) :: ld
    integer :: side, lineangle, moveangle, deltaangle, movelen, newlen
    if (lines(ld)%slopetype == ST_HORIZONTAL) then
      tmymove = 0
      return
    end if
    if (lines(ld)%slopetype == ST_VERTICAL) then
      tmxmove = 0
      return
    end if
    side = P_PointOnLineSide(slidemo%x, slidemo%y, ld)
    lineangle = PointToAngle2(0, 0, lines(ld)%dx, lines(ld)%dy)
    if (side == 1) lineangle = lineangle + ANG180
    moveangle = PointToAngle2(0, 0, tmxmove, tmymove)
    deltaangle = moveangle - lineangle
    if (bgt(deltaangle, ANG180)) deltaangle = deltaangle + ANG180
    lineangle = shiftr(lineangle, 19); deltaangle = shiftr(deltaangle, 19)
    movelen = AproxDistance(tmxmove, tmymove)
    newlen = FixedMul(movelen, finecos(deltaangle))
    tmxmove = FixedMul(newlen, finecos(lineangle))
    tmymove = FixedMul(newlen, finesine(lineangle))
  end subroutine

  logical function PTR_SlideTraverse(in) result(r)
    type(intercept_t), intent(in) :: in
    integer :: li
    li = in%line
    r = .true.
    if (iand(lines(li)%flags, ML_TWOSIDED) == 0) then
      if (P_PointOnLineSide(slidemo%x, slidemo%y, li) /= 0) return
    else
      call P_LineOpening(li)
      if (.not. (openrange < slidemo%height .or. opentop - slidemo%z < slidemo%height .or. &
                 openbottom - slidemo%z > 24*FRACUNIT)) return
    end if
    if (in%frac < bestslidefrac) then
      secondslidefrac = bestslidefrac; secondslideline = bestslideline
      bestslidefrac = in%frac; bestslideline = li
    end if
    r = .false.
  end function

  subroutine P_SlideMove(mo)
    type(mobj_t), target :: mo
    integer :: hitcount, leadx, leady, trailx, traily, newx, newy
    logical :: ok
    slidemo => mo; hitcount = 0
    do
      hitcount = hitcount + 1
      if (hitcount == 3) exit
      if (mo%momx > 0) then
        leadx = mo%x + mo%radius; trailx = mo%x - mo%radius
      else
        leadx = mo%x - mo%radius; trailx = mo%x + mo%radius
      end if
      if (mo%momy > 0) then
        leady = mo%y + mo%radius; traily = mo%y - mo%radius
      else
        leady = mo%y - mo%radius; traily = mo%y + mo%radius
      end if
      bestslidefrac = FRACUNIT + 1
      ok = P_PathTraverse(leadx, leady, leadx + mo%momx, leady + mo%momy, .true., .false., PTR_SlideTraverse)
      ok = P_PathTraverse(trailx, leady, trailx + mo%momx, leady + mo%momy, .true., .false., PTR_SlideTraverse)
      ok = P_PathTraverse(leadx, traily, leadx + mo%momx, traily + mo%momy, .true., .false., PTR_SlideTraverse)
      if (bestslidefrac == FRACUNIT + 1) exit
      bestslidefrac = bestslidefrac - int(z'800')
      if (bestslidefrac > 0) then
        newx = FixedMul(mo%momx, bestslidefrac); newy = FixedMul(mo%momy, bestslidefrac)
        if (.not. P_TryMove(mo, mo%x + newx, mo%y + newy)) exit
      end if
      bestslidefrac = FRACUNIT - (bestslidefrac + int(z'800'))
      if (bestslidefrac > FRACUNIT) bestslidefrac = FRACUNIT
      if (bestslidefrac <= 0) return
      tmxmove = FixedMul(mo%momx, bestslidefrac)
      tmymove = FixedMul(mo%momy, bestslidefrac)
      call P_HitSlideLine(bestslideline)
      mo%momx = tmxmove; mo%momy = tmymove
      if (P_TryMove(mo, mo%x + tmxmove, mo%y + tmymove)) return
    end do
    ! stairstep
    if (.not. P_TryMove(mo, mo%x, mo%y + mo%momy)) ok = P_TryMove(mo, mo%x + mo%momx, mo%y)
  end subroutine

  integer function P_AimLineAttack(t1, angle, distance) result(r)
    type(mobj_t), target :: t1
    integer, intent(in) :: angle, distance
    integer :: a, x2, y2
    logical :: ok
    a = shiftr(angle, 19)
    shootthing => t1
    x2 = t1%x + shifta(distance, 16)*finecos(a)
    y2 = t1%y + shifta(distance, 16)*finesine(a)
    shootz = t1%z + shifta(t1%height, 1) + 8*FRACUNIT
    topslope = 100*FRACUNIT/160; bottomslope = -100*FRACUNIT/160
    attackrange = distance
    linetarget => null()
    ok = P_PathTraverse(t1%x, t1%y, x2, y2, .true., .true., PTR_AimTraverse)
    r = 0
    if (associated(linetarget)) r = aimslope
  end function

  logical function PTR_AimTraverse(in) result(r)
    type(intercept_t), intent(in) :: in
    integer :: li, dist, slope, ts, bs
    type(mobj_t), pointer :: th
    if (in%isaline) then
      li = in%line
      r = .false.
      if (iand(lines(li)%flags, ML_TWOSIDED) == 0) return
      call P_LineOpening(li)
      if (openbottom >= opentop) return
      dist = FixedMul(attackrange, in%frac)
      if (sectors(lines(li)%front)%floorheight /= sectors(lines(li)%back)%floorheight) then
        slope = FixedDiv(openbottom - shootz, dist)
        if (slope > bottomslope) bottomslope = slope
      end if
      if (sectors(lines(li)%front)%ceilingheight /= sectors(lines(li)%back)%ceilingheight) then
        slope = FixedDiv(opentop - shootz, dist)
        if (slope < topslope) topslope = slope
      end if
      r = topslope > bottomslope
      return
    end if
    th => in%thing
    r = .true.
    if (associated(th, shootthing)) return
    if (iand(th%flags, MF_SHOOTABLE) == 0) return
    dist = FixedMul(attackrange, in%frac)
    ts = FixedDiv(th%z + th%height - shootz, dist)
    if (ts < bottomslope) return
    bs = FixedDiv(th%z - shootz, dist)
    if (bs > topslope) return
    if (ts > topslope) ts = topslope
    if (bs < bottomslope) bs = bottomslope
    aimslope = (ts + bs)/2
    linetarget => th
    r = .false.
  end function

  subroutine P_LineAttack(t1, angle, distance, slope, damage)
    type(mobj_t), target :: t1
    integer, intent(in) :: angle, distance, slope, damage
    integer :: a, x2, y2
    logical :: ok
    a = shiftr(angle, 19)
    shootthing => t1; la_damage = damage
    x2 = t1%x + shifta(distance, 16)*finecos(a)
    y2 = t1%y + shifta(distance, 16)*finesine(a)
    shootz = t1%z + shifta(t1%height, 1) + 8*FRACUNIT
    attackrange = distance
    aimslope = slope
    ok = P_PathTraverse(t1%x, t1%y, x2, y2, .true., .true., PTR_ShootTraverse)
  end subroutine

  logical function PTR_ShootTraverse(in) result(r)
    type(intercept_t), intent(in) :: in
    integer :: li, dist, x, y, z, frac, f, b
    type(mobj_t), pointer :: th, st
    logical :: hit
    st => shootthing
    if (in%isaline) then
      li = in%line
      if (lines(li)%special /= 0) call P_ShootSpecialLine(st, li)
      f = lines(li)%front; b = lines(li)%back
      hit = iand(lines(li)%flags, ML_TWOSIDED) == 0
      if (.not. hit) then
        call P_LineOpening(li)
        dist = FixedMul(attackrange, in%frac)
        if (sectors(f)%floorheight /= sectors(b)%floorheight) hit = FixedDiv(openbottom - shootz, dist) > aimslope
        if (.not. hit .and. sectors(f)%ceilingheight /= sectors(b)%ceilingheight) &
          hit = FixedDiv(opentop - shootz, dist) < aimslope
        if (.not. hit) then
          r = .true.
          return
        end if
      end if
      r = .false.
      frac = in%frac - FixedDiv(4*FRACUNIT, attackrange)
      x = trace%x + FixedMul(trace%dx, frac)
      y = trace%y + FixedMul(trace%dy, frac)
      z = shootz + FixedMul(aimslope, FixedMul(frac, attackrange))
      if (sectors(f)%ceilingpic == skyflatnum) then
        if (z > sectors(f)%ceilingheight) return
        if (b /= -1) then
          if (sectors(b)%ceilingpic == skyflatnum) return
        end if
      end if
      call P_SpawnPuff(x, y, z)
      return
    end if
    th => in%thing
    r = .true.
    if (associated(th, st)) return
    if (iand(th%flags, MF_SHOOTABLE) == 0) return
    dist = FixedMul(attackrange, in%frac)
    if (FixedDiv(th%z + th%height - shootz, dist) < aimslope) return
    if (FixedDiv(th%z - shootz, dist) > aimslope) return
    frac = in%frac - FixedDiv(10*FRACUNIT, attackrange)
    x = trace%x + FixedMul(trace%dx, frac)
    y = trace%y + FixedMul(trace%dy, frac)
    z = shootz + FixedMul(aimslope, FixedMul(frac, attackrange))
    if (iand(th%flags, MF_NOBLOOD) /= 0) then
      call P_SpawnPuff(x, y, z)
    else
      call P_SpawnBlood(x, y, z, la_damage)
    end if
    if (la_damage /= 0) call P_DamageMobj(th, st, st, la_damage)
    r = .false.
  end function

  subroutine P_UseLines(p)
    integer, intent(in) :: p
    type(mobj_t), pointer :: mo
    integer :: a
    logical :: ok
    mo => players(p)%mo
    usething => mo
    a = shiftr(mo%angle, 19)
    ok = P_PathTraverse(mo%x, mo%y, mo%x + 64*finecos(a), mo%y + 64*finesine(a), .true., .false., PTR_UseTraverse)
  end subroutine

  logical function PTR_UseTraverse(in) result(r)
    type(intercept_t), intent(in) :: in
    integer :: side
    logical :: ok
    type(mobj_t), pointer :: u
    u => usething
    if (lines(in%line)%special == 0) then
      call P_LineOpening(in%line)
      if (openrange <= 0) then
        call S_StartSound(u, sfx_noway)
        r = .false.
      else
        r = .true.
      end if
      return
    end if
    side = P_PointOnLineSide(u%x, u%y, in%line)
    ok = P_UseSpecialLine(u, in%line, side)
    r = .false.
  end function

  subroutine P_RadiusAttack(spot, source, damage)
    type(mobj_t), target :: spot
    type(mobj_t), target, optional :: source
    integer, intent(in) :: damage
    integer :: dist, xl, xh, yl, yh, x, y
    logical :: ok
    dist = shiftl(damage, 16)
    yh = shifta(spot%y + dist - bmaporgy, 23); yl = shifta(spot%y - dist - bmaporgy, 23)
    xh = shifta(spot%x + dist - bmaporgx, 23); xl = shifta(spot%x - dist - bmaporgx, 23)
    bombspot => spot
    bombsource => null()
    if (present(source)) bombsource => source
    bombdamage = damage
    do y = yl, yh
      do x = xl, xh
        ok = P_BlockThingsIterator(x, y, PIT_RadiusAttack)
      end do
    end do
  end subroutine

  logical function PIT_RadiusAttack(thing) result(r)
    type(mobj_t), target :: thing
    integer :: dist
    type(mobj_t), pointer :: bs, src
    r = .true.
    if (iand(thing%flags, MF_SHOOTABLE) == 0) return
    if (thing%type == MT_CYBORG .or. thing%type == MT_SPIDER) return
    dist = max(abs(thing%x - bombspot%x), abs(thing%y - bombspot%y))
    dist = shifta(dist - thing%radius, 16)
    if (dist < 0) dist = 0
    if (dist >= bombdamage) return
    bs => bombspot; src => bombsource
    if (P_CheckSight(thing, bs)) call P_DamageMobj(thing, bs, src, bombdamage - dist)
  end function

  logical function P_ChangeSector(sec, crunch) result(r)
    integer, intent(in) :: sec, crunch
    integer :: x, y
    logical :: ok
    nofit = .false.; crushchange = crunch
    do x = sectors(sec)%blockbox(BOXLEFT), sectors(sec)%blockbox(BOXRIGHT)
      do y = sectors(sec)%blockbox(BOXBOTTOM), sectors(sec)%blockbox(BOXTOP)
        ok = P_BlockThingsIterator(x, y, PIT_ChangeSector)
      end do
    end do
    r = nofit
  end function

  logical function PIT_ChangeSector(thing) result(r)
    type(mobj_t), target :: thing
    type(mobj_t), pointer :: mo
    integer :: t
    r = .true.
    if (P_ThingHeightClip(thing)) return
    if (thing%health <= 0) then
      call P_SetState(thing, S_GIBS)
      if (gameversion > exe_doom_1_2) thing%flags = iand(thing%flags, not(MF_SOLID))
      thing%height = 0; thing%radius = 0
      return
    end if
    if (iand(thing%flags, MF_DROPPED) /= 0) then
      call P_RemoveMobj(thing)
      return
    end if
    if (iand(thing%flags, MF_SHOOTABLE) == 0) return
    nofit = .true.
    if (crushchange /= 0 .and. iand(leveltime, 3) == 0) then
      call P_DamageMobj(thing, damage=10)
      mo => P_SpawnMobj(thing%x, thing%y, thing%z + thing%height/2, MT_BLOOD)
      t = P_SubRandom(); mo%momx = shiftl(t, 12)
      t = P_SubRandom(); mo%momy = shiftl(t, 12)
    end if
  end function
