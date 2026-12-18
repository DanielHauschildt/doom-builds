! ---- chapter 05 §3-§6, §8-§12: position check, moves, sliding, aiming, shots, use, blasts, crushing ----

  subroutine add_spechit(ld)
    integer, intent(in) :: ld
    integer, allocatable :: t(:)
    integer :: v
    if (numspechit + 1 > size(spechit)) then
      allocate(t(2 * size(spechit)))
      t(1:size(spechit)) = spechit
      call move_alloc(t, spechit)
    end if
    numspechit = numspechit + 1
    spechit(numspechit) = ld
    if (numspechit > 8) then
      v = 29400216 + 62 * ld     ! 0x01C09C98 + 62 * line number
      select case (numspechit)
      case (9)
        tmbbox(BOXTOP) = v
      case (10)
        tmbbox(BOXBOTTOM) = v
      case (11)
        tmbbox(BOXLEFT) = v
      case (12)
        tmbbox(BOXRIGHT) = v
      case (13)
        crushchange = .true.
      case (14)
        nofit = .false.
      end select
    end if
  end subroutine

  recursive logical function PIT_CheckLine(ld)
    integer, intent(in) :: ld
    PIT_CheckLine = .true.
    if (tmbbox(BOXRIGHT) <= lines(ld)%bbox(BOXLEFT) .or. tmbbox(BOXLEFT) >= lines(ld)%bbox(BOXRIGHT) .or. &
         tmbbox(BOXTOP) <= lines(ld)%bbox(BOXBOTTOM) .or. tmbbox(BOXBOTTOM) >= lines(ld)%bbox(BOXTOP)) return
    if (P_BoxOnLineSide(tmbbox, ld) /= -1) return
    if (lines(ld)%backsector == -1) then
      PIT_CheckLine = .false.
      return
    end if
    if (iand(mobjs(tmthing)%flags, MF_MISSILE) == 0) then
      if (iand(lines(ld)%flags, ML_BLOCKING) /= 0) then
        PIT_CheckLine = .false.
        return
      end if
      if (mobjs(tmthing)%player == 0 .and. iand(lines(ld)%flags, ML_BLOCKMONSTERS) /= 0) then
        PIT_CheckLine = .false.
        return
      end if
    end if
    call P_LineOpening(ld)
    if (opentop < tmceilingz) then
      tmceilingz = opentop
      ceilingline = ld
    end if
    if (openbottom > tmfloorz) tmfloorz = openbottom
    if (lowfloor < tmdropoffz) tmdropoffz = lowfloor
    if (lines(ld)%special /= 0) call add_spechit(ld)
  end function

  recursive logical function PIT_CheckThing(thing)
    integer, intent(in) :: thing
    integer :: blockdist, damage, tgt
    logical :: solid
    PIT_CheckThing = .true.
    if (iand(mobjs(thing)%flags, MF_SOLID + MF_PICKUP + MF_SHOOTABLE) == 0) return
    blockdist = mobjs(thing)%radius + mobjs(tmthing)%radius
    if (abs(mobjs(thing)%x - tmx) >= blockdist .or. abs(mobjs(thing)%y - tmy) >= blockdist) return
    if (thing == tmthing) return
    if (iand(mobjs(tmthing)%flags, MF_CHARGING) /= 0) then
      damage = (mod(P_Random(), 8) + 1) * mi_damage(mobjs(tmthing)%type)
      call P_DamageMobj(thing, tmthing, tmthing, damage)
      ! tmthing may have been changed by a check within the damage (chapter 05 §0.2)
      mobjs(tmthing)%flags = iand(mobjs(tmthing)%flags, not(MF_CHARGING))
      mobjs(tmthing)%momx = 0; mobjs(tmthing)%momy = 0; mobjs(tmthing)%momz = 0
      call set_state_void(tmthing, mi_spawnstate(mobjs(tmthing)%type))
      PIT_CheckThing = .false.
      return
    end if
    if (iand(mobjs(tmthing)%flags, MF_MISSILE) /= 0) then
      if (mobjs(tmthing)%z > mobjs(thing)%z + mobjs(thing)%height) return
      if (mobjs(tmthing)%z + mobjs(tmthing)%height < mobjs(thing)%z) return
      tgt = mobjs(tmthing)%target
      if (tgt /= 0) then
        if (mobjs(tgt)%type == mobjs(thing)%type .or. &
             (mobjs(tgt)%type == MT_HELL_KNIGHT .and. mobjs(thing)%type == MT_BARON) .or. &
             (mobjs(tgt)%type == MT_BARON .and. mobjs(thing)%type == MT_HELL_KNIGHT)) then
          if (thing == tgt) return
          if (mobjs(thing)%type /= MT_PLAYER) then
            PIT_CheckThing = .false.
            return
          end if
        end if
      end if
      if (iand(mobjs(thing)%flags, MF_SHOOTABLE) == 0) then
        PIT_CheckThing = iand(mobjs(thing)%flags, MF_SOLID) == 0
        return
      end if
      damage = (mod(P_Random(), 8) + 1) * mi_damage(mobjs(tmthing)%type)
      call P_DamageMobj(thing, tmthing, mobjs(tmthing)%target, damage)
      PIT_CheckThing = .false.
      return
    end if
    if (iand(mobjs(thing)%flags, MF_PICKUP) /= 0) then
      solid = iand(mobjs(thing)%flags, MF_SOLID) /= 0
      if (iand(tmflags, MF_PICKS_UP_ITEMS) /= 0) call P_TouchSpecialThing(thing, tmthing)
      PIT_CheckThing = .not. solid
      return
    end if
    PIT_CheckThing = iand(mobjs(thing)%flags, MF_SOLID) == 0
  end function

  recursive logical function P_CheckPosition(thing, x, y)
    integer, intent(in) :: thing, x, y
    integer :: xl, xh, yl, yh, bx, by, ss
    tmthing = thing
    tmflags = mobjs(thing)%flags
    tmx = x; tmy = y
    tmbbox(BOXTOP) = y + mobjs(thing)%radius
    tmbbox(BOXBOTTOM) = y - mobjs(thing)%radius
    tmbbox(BOXRIGHT) = x + mobjs(thing)%radius
    tmbbox(BOXLEFT) = x - mobjs(thing)%radius
    ss = R_PointInSubsector(x, y)
    ceilingline = -1
    tmfloorz = sectors(subsectors(ss)%sector)%floorheight
    tmdropoffz = tmfloorz
    tmceilingz = sectors(subsectors(ss)%sector)%ceilingheight
    validcount = validcount + 1
    numspechit = 0
    P_CheckPosition = .true.
    if (iand(tmflags, MF_NO_CLIPPING) /= 0) return
    xl = shifta(tmbbox(BOXLEFT) - bmaporgx - MAXRADIUS, MAPBLOCKSHIFT)
    xh = shifta(tmbbox(BOXRIGHT) - bmaporgx + MAXRADIUS, MAPBLOCKSHIFT)
    yl = shifta(tmbbox(BOXBOTTOM) - bmaporgy - MAXRADIUS, MAPBLOCKSHIFT)
    yh = shifta(tmbbox(BOXTOP) - bmaporgy + MAXRADIUS, MAPBLOCKSHIFT)
    do bx = xl, xh
      do by = yl, yh
        if (.not. P_BlockThingsIterator(bx, by, CB_CHECKTHING)) then
          P_CheckPosition = .false.
          return
        end if
      end do
    end do
    xl = shifta(tmbbox(BOXLEFT) - bmaporgx, MAPBLOCKSHIFT)
    xh = shifta(tmbbox(BOXRIGHT) - bmaporgx, MAPBLOCKSHIFT)
    yl = shifta(tmbbox(BOXBOTTOM) - bmaporgy, MAPBLOCKSHIFT)
    yh = shifta(tmbbox(BOXTOP) - bmaporgy, MAPBLOCKSHIFT)
    do bx = xl, xh
      do by = yl, yh
        if (.not. P_BlockLinesIterator(bx, by, CB_CHECKLINE)) then
          P_CheckPosition = .false.
          return
        end if
      end do
    end do
  end function

  recursive logical function P_TryMove(thing, x, y)
    integer, intent(in) :: thing, x, y
    integer :: oldx, oldy, ld, side, oldside
    floatok = .false.
    P_TryMove = .false.
    if (.not. P_CheckPosition(thing, x, y)) return
    if (iand(mobjs(thing)%flags, MF_NO_CLIPPING) == 0) then
      if (tmceilingz - tmfloorz < mobjs(thing)%height) return
      floatok = .true.
      if (iand(mobjs(thing)%flags, MF_TELEPORTING) == 0 .and. tmceilingz - mobjs(thing)%z < mobjs(thing)%height) return
      if (iand(mobjs(thing)%flags, MF_TELEPORTING) == 0 .and. tmfloorz - mobjs(thing)%z > 24 * FRACUNIT) return
      if (iand(mobjs(thing)%flags, MF_CROSSES_LEDGES + MF_FLOATS) == 0 .and. tmfloorz - tmdropoffz > 24 * FRACUNIT) return
    end if
    call P_UnsetThingPosition(thing)
    oldx = mobjs(thing)%x; oldy = mobjs(thing)%y
    mobjs(thing)%floorz = tmfloorz
    mobjs(thing)%ceilingz = tmceilingz
    mobjs(thing)%x = x; mobjs(thing)%y = y
    call P_SetThingPosition(thing)
    if (iand(mobjs(thing)%flags, MF_TELEPORTING + MF_NO_CLIPPING) == 0) then
      do
        if (numspechit == 0) then
          numspechit = -1
          exit
        end if
        if (numspechit < 0) exit
        numspechit = numspechit - 1
        ld = spechit(numspechit + 1)
        side = P_PointOnLineSide(mobjs(thing)%x, mobjs(thing)%y, ld)
        oldside = P_PointOnLineSide(oldx, oldy, ld)
        if (side /= oldside) then
          if (lines(ld)%special /= 0) call P_CrossSpecialLine(ld, oldside, thing)
        end if
      end do
    end if
    P_TryMove = .true.
  end function

  recursive logical function P_ThingHeightClip(thing)
    integer, intent(in) :: thing
    logical :: onfloor, r
    onfloor = mobjs(thing)%z == mobjs(thing)%floorz
    r = P_CheckPosition(thing, mobjs(thing)%x, mobjs(thing)%y)
    mobjs(thing)%floorz = tmfloorz
    mobjs(thing)%ceilingz = tmceilingz
    if (onfloor) then
      mobjs(thing)%z = mobjs(thing)%floorz
    else
      if (mobjs(thing)%z + mobjs(thing)%height > mobjs(thing)%ceilingz) &
           mobjs(thing)%z = mobjs(thing)%ceilingz - mobjs(thing)%height
    end if
    P_ThingHeightClip = mobjs(thing)%ceilingz - mobjs(thing)%floorz >= mobjs(thing)%height
  end function

  ! ---- sliding (chapter 05 §6) ----
  recursive logical function PTR_SlideTraverse(ic)
    integer, intent(in) :: ic
    integer :: li
    li = ic_d(ic)
    PTR_SlideTraverse = .true.
    if (iand(lines(li)%flags, ML_TWOSIDED) == 0) then
      if (P_PointOnLineSide(mobjs(slidemo)%x, mobjs(slidemo)%y, li) /= 0) return
    else
      call P_LineOpening(li)
      if (openrange >= mobjs(slidemo)%height .and. opentop - mobjs(slidemo)%z >= mobjs(slidemo)%height .and. &
           openbottom - mobjs(slidemo)%z <= 24 * FRACUNIT) return
    end if
    if (ic_frac(ic) < bestslidefrac) then
      bestslidefrac = ic_frac(ic)
      bestslideline = li
    end if
    PTR_SlideTraverse = .false.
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
    side = P_PointOnLineSide(mobjs(slidemo)%x, mobjs(slidemo)%y, ld)
    lineangle = R_PointToAngle2(0, 0, lines(ld)%dx, lines(ld)%dy)
    if (side == 1) lineangle = lineangle + ANG180
    moveangle = R_PointToAngle2(0, 0, tmxmove, tmymove)
    deltaangle = moveangle - lineangle
    if (ugt(deltaangle, ANG180)) deltaangle = deltaangle + ANG180
    lineangle = ishft(lineangle, -ANGLETOFINESHIFT)
    deltaangle = ishft(deltaangle, -ANGLETOFINESHIFT)
    movelen = P_AproxDistance(tmxmove, tmymove)
    newlen = fixmul(movelen, finecosine(deltaangle))
    tmxmove = fixmul(newlen, finecosine(lineangle))
    tmymove = fixmul(newlen, finesine(lineangle))
  end subroutine

  recursive subroutine P_SlideMove(mo)
    integer, intent(in) :: mo
    integer :: hitcount, leadx, leady, trailx, traily, newx, newy, r
    logical :: ok
    slidemo = mo
    hitcount = 0
    do
      hitcount = hitcount + 1
      if (hitcount == 3) exit
      r = mobjs(mo)%radius
      if (mobjs(mo)%momx > 0) then
        leadx = mobjs(mo)%x + r; trailx = mobjs(mo)%x - r
      else
        leadx = mobjs(mo)%x - r; trailx = mobjs(mo)%x + r
      end if
      if (mobjs(mo)%momy > 0) then
        leady = mobjs(mo)%y + r; traily = mobjs(mo)%y - r
      else
        leady = mobjs(mo)%y - r; traily = mobjs(mo)%y + r
      end if
      bestslidefrac = FRACUNIT + 1
      ok = P_PathTraverse(leadx, leady, leadx + mobjs(mo)%momx, leady + mobjs(mo)%momy, .true., .false., TR_SLIDE)
      ok = P_PathTraverse(trailx, leady, trailx + mobjs(mo)%momx, leady + mobjs(mo)%momy, .true., .false., TR_SLIDE)
      ok = P_PathTraverse(leadx, traily, leadx + mobjs(mo)%momx, traily + mobjs(mo)%momy, .true., .false., TR_SLIDE)
      if (bestslidefrac == FRACUNIT + 1) exit
      bestslidefrac = bestslidefrac - 2048
      if (bestslidefrac > 0) then
        newx = fixmul(mobjs(mo)%momx, bestslidefrac)
        newy = fixmul(mobjs(mo)%momy, bestslidefrac)
        if (.not. P_TryMove(mo, mobjs(mo)%x + newx, mobjs(mo)%y + newy)) exit
      end if
      bestslidefrac = FRACUNIT - (bestslidefrac + 2048)
      if (bestslidefrac > FRACUNIT) bestslidefrac = FRACUNIT
      if (bestslidefrac <= 0) return
      tmxmove = fixmul(mobjs(mo)%momx, bestslidefrac)
      tmymove = fixmul(mobjs(mo)%momy, bestslidefrac)
      call P_HitSlideLine(bestslideline)
      mobjs(mo)%momx = tmxmove
      mobjs(mo)%momy = tmymove
      if (P_TryMove(mo, mobjs(mo)%x + tmxmove, mobjs(mo)%y + tmymove)) return
    end do
    ! stairstep
    if (.not. P_TryMove(mo, mobjs(mo)%x, mobjs(mo)%y + mobjs(mo)%momy)) &
         ok = P_TryMove(mo, mobjs(mo)%x + mobjs(mo)%momx, mobjs(mo)%y)
  end subroutine

  ! ---- aiming and shooting (chapter 05 §8, §9) ----
  recursive logical function PTR_AimTraverse(ic)
    integer, intent(in) :: ic
    integer :: li, th, dist, slope, thingtopslope, thingbottomslope, f, b
    logical :: fdiff, cdiff
    PTR_AimTraverse = .true.
    if (ic_isline(ic)) then
      li = ic_d(ic)
      if (iand(lines(li)%flags, ML_TWOSIDED) == 0) then
        PTR_AimTraverse = .false.
        return
      end if
      call P_LineOpening(li)
      if (openbottom >= opentop) then
        PTR_AimTraverse = .false.
        return
      end if
      dist = fixmul(attackrange, ic_frac(ic))
      f = lines(li)%frontsector; b = lines(li)%backsector
      if (b == -1) then
        fdiff = .true.; cdiff = .true.
      else
        fdiff = sectors(f)%floorheight /= sectors(b)%floorheight
        cdiff = sectors(f)%ceilingheight /= sectors(b)%ceilingheight
      end if
      if (fdiff) then
        slope = fixdiv(openbottom - shootz, dist)
        if (slope > bottomslope) bottomslope = slope
      end if
      if (cdiff) then
        slope = fixdiv(opentop - shootz, dist)
        if (slope < topslope) topslope = slope
      end if
      if (topslope <= bottomslope) PTR_AimTraverse = .false.
      return
    end if
    th = ic_d(ic)
    if (th == shootthing) return
    if (iand(mobjs(th)%flags, MF_SHOOTABLE) == 0) return
    dist = fixmul(attackrange, ic_frac(ic))
    thingtopslope = fixdiv(mobjs(th)%z + mobjs(th)%height - shootz, dist)
    if (thingtopslope < bottomslope) return
    thingbottomslope = fixdiv(mobjs(th)%z - shootz, dist)
    if (thingbottomslope > topslope) return
    if (thingtopslope > topslope) thingtopslope = topslope
    if (thingbottomslope < bottomslope) thingbottomslope = bottomslope
    aimslope = (thingtopslope + thingbottomslope) / 2
    linetarget = th
    PTR_AimTraverse = .false.
  end function

  recursive integer function P_AimLineAttack(t1, angle0, distance)
    integer, intent(in) :: t1, angle0, distance
    integer :: angle, x2, y2, sx, sy
    logical :: ok
    angle = ishft(angle0, -ANGLETOFINESHIFT)
    shootthing = t1
    if (t1 /= 0) then
      sx = mobjs(t1)%x; sy = mobjs(t1)%y
      shootz = mobjs(t1)%z + shifta(mobjs(t1)%height, 1) + 8 * FRACUNIT
    else
      sx = 0; sy = 0; shootz = 8 * FRACUNIT
    end if
    x2 = sx + shifta(distance, FRACBITS) * finecosine(angle)
    y2 = sy + shifta(distance, FRACBITS) * finesine(angle)
    topslope = 40960
    bottomslope = -40960
    attackrange = distance
    linetarget = 0
    ok = P_PathTraverse(sx, sy, x2, y2, .true., .true., TR_AIM)
    if (linetarget /= 0) then
      P_AimLineAttack = aimslope
    else
      P_AimLineAttack = 0
    end if
  end function

  recursive logical function PTR_ShootTraverse(ic)
    integer, intent(in) :: ic
    integer :: li, th, dist, slope, frac, x, y, z, thingtopslope, thingbottomslope, f, b
    logical :: fdiff, cdiff, hit
    PTR_ShootTraverse = .false.
    if (ic_isline(ic)) then
      li = ic_d(ic)
      if (lines(li)%special /= 0) call P_ShootSpecialLine(shootthing, li)
      hit = .false.
      if (iand(lines(li)%flags, ML_TWOSIDED) == 0) then
        hit = .true.
      else
        call P_LineOpening(li)
        dist = fixmul(attackrange, ic_frac(ic))
        f = lines(li)%frontsector; b = lines(li)%backsector
        if (b == -1) then
          fdiff = .true.; cdiff = .true.
        else
          fdiff = sectors(f)%floorheight /= sectors(b)%floorheight
          cdiff = sectors(f)%ceilingheight /= sectors(b)%ceilingheight
        end if
        if (fdiff) then
          slope = fixdiv(openbottom - shootz, dist)
          if (slope > aimslope) hit = .true.
        end if
        if (.not. hit .and. cdiff) then
          slope = fixdiv(opentop - shootz, dist)
          if (slope < aimslope) hit = .true.
        end if
      end if
      if (.not. hit) then
        PTR_ShootTraverse = .true.
        return
      end if
      frac = ic_frac(ic) - fixdiv(4 * FRACUNIT, attackrange)
      x = trace_x + fixmul(trace_dx, frac)
      y = trace_y + fixmul(trace_dy, frac)
      z = shootz + fixmul(aimslope, fixmul(frac, attackrange))
      f = lines(li)%frontsector
      if (sectors(f)%ceilingpic == skyflatnum) then
        if (z > sectors(f)%ceilingheight) return
        if (lines(li)%backsector /= -1) then
          if (sectors(lines(li)%backsector)%ceilingpic == skyflatnum) return
        end if
      end if
      call P_SpawnPuff(x, y, z)
      return
    end if
    th = ic_d(ic)
    if (th == shootthing .or. iand(mobjs(th)%flags, MF_SHOOTABLE) == 0) then
      PTR_ShootTraverse = .true.
      return
    end if
    dist = fixmul(attackrange, ic_frac(ic))
    thingtopslope = fixdiv(mobjs(th)%z + mobjs(th)%height - shootz, dist)
    if (thingtopslope < aimslope) then
      PTR_ShootTraverse = .true.
      return
    end if
    thingbottomslope = fixdiv(mobjs(th)%z - shootz, dist)
    if (thingbottomslope > aimslope) then
      PTR_ShootTraverse = .true.
      return
    end if
    frac = ic_frac(ic) - fixdiv(10 * FRACUNIT, attackrange)
    x = trace_x + fixmul(trace_dx, frac)
    y = trace_y + fixmul(trace_dy, frac)
    z = shootz + fixmul(aimslope, fixmul(frac, attackrange))
    if (iand(mobjs(th)%flags, MF_NO_BLOOD) /= 0) then
      call P_SpawnPuff(x, y, z)
    else
      call P_SpawnBlood(x, y, z, la_damage)
    end if
    if (la_damage /= 0) call P_DamageMobj(th, shootthing, shootthing, la_damage)
  end function

  recursive subroutine P_LineAttack(t1, angle0, distance, slope, damage)
    integer, intent(in) :: t1, angle0, distance, slope, damage
    integer :: angle, x2, y2
    logical :: ok
    angle = ishft(angle0, -ANGLETOFINESHIFT)
    shootthing = t1
    la_damage = damage
    x2 = mobjs(t1)%x + shifta(distance, FRACBITS) * finecosine(angle)
    y2 = mobjs(t1)%y + shifta(distance, FRACBITS) * finesine(angle)
    shootz = mobjs(t1)%z + shifta(mobjs(t1)%height, 1) + 8 * FRACUNIT
    attackrange = distance
    aimslope = slope
    ok = P_PathTraverse(mobjs(t1)%x, mobjs(t1)%y, x2, y2, .true., .true., TR_SHOOT)
  end subroutine

  ! ---- use (chapter 05 §10) ----
  recursive logical function PTR_UseTraverse(ic)
    integer, intent(in) :: ic
    integer :: li, side
    logical :: r
    li = ic_d(ic)
    if (lines(li)%special == 0) then
      call P_LineOpening(li)
      if (openrange <= 0) then
        call S_StartSound(usething, sfx_noway)
        PTR_UseTraverse = .false.
        return
      end if
      PTR_UseTraverse = .true.
      return
    end if
    side = 0
    if (P_PointOnLineSide(mobjs(usething)%x, mobjs(usething)%y, li) == 1) side = 1
    r = P_UseSpecialLine(usething, li, side)
    PTR_UseTraverse = .false.
  end function

  recursive subroutine P_UseLines(p)
    integer, intent(in) :: p
    integer :: angle, x1, y1, x2, y2, mo
    logical :: ok
    mo = players(p)%mo
    usething = mo
    angle = ishft(mobjs(mo)%angle, -ANGLETOFINESHIFT)
    x1 = mobjs(mo)%x; y1 = mobjs(mo)%y
    x2 = x1 + 64 * finecosine(angle)
    y2 = y1 + 64 * finesine(angle)
    ok = P_PathTraverse(x1, y1, x2, y2, .true., .false., TR_USE)
  end subroutine

  ! ---- blasts (chapter 05 §11) ----
  recursive logical function PIT_RadiusAttack(thing)
    integer, intent(in) :: thing
    integer :: dx, dy, dist
    PIT_RadiusAttack = .true.
    if (iand(mobjs(thing)%flags, MF_SHOOTABLE) == 0) return
    if (mobjs(thing)%type == MT_CYBERDEMON .or. mobjs(thing)%type == MT_SPIDER_MASTERMIND) return
    dx = abs(mobjs(thing)%x - mobjs(bombspot)%x)
    dy = abs(mobjs(thing)%y - mobjs(bombspot)%y)
    dist = max(dx, dy)
    dist = shifta(dist - mobjs(thing)%radius, FRACBITS)
    if (dist < 0) dist = 0
    if (dist >= bombdamage) return
    if (P_CheckSight(thing, bombspot)) call P_DamageMobj(thing, bombspot, bombsource, bombdamage - dist)
  end function

  recursive subroutine P_RadiusAttack(spot, source, damage)
    integer, intent(in) :: spot, source, damage
    integer :: x, y, xl, xh, yl, yh, dist
    logical :: ok
    dist = damage * FRACUNIT
    yh = shifta(mobjs(spot)%y + dist - bmaporgy, MAPBLOCKSHIFT)
    yl = shifta(mobjs(spot)%y - dist - bmaporgy, MAPBLOCKSHIFT)
    xh = shifta(mobjs(spot)%x + dist - bmaporgx, MAPBLOCKSHIFT)
    xl = shifta(mobjs(spot)%x - dist - bmaporgx, MAPBLOCKSHIFT)
    bombspot = spot; bombsource = source; bombdamage = damage
    do y = yl, yh
      do x = xl, xh
        ok = P_BlockThingsIterator(x, y, CB_RADIUSATTACK)
      end do
    end do
  end subroutine

  ! ---- moving floors and ceilings (chapter 05 §12) ----
  recursive logical function PIT_ChangeSector(thing)
    integer, intent(in) :: thing
    integer :: mo
    PIT_ChangeSector = .true.
    if (P_ThingHeightClip(thing)) return
    if (mobjs(thing)%health <= 0) then
      call set_state_void(thing, S_CRUSHED_REMAINS)
      mobjs(thing)%flags = iand(mobjs(thing)%flags, not(MF_SOLID))
      mobjs(thing)%height = 0
      mobjs(thing)%radius = 0
      return
    end if
    if (iand(mobjs(thing)%flags, MF_DROPPED) /= 0) then
      call P_RemoveMobj(thing)
      return
    end if
    if (iand(mobjs(thing)%flags, MF_SHOOTABLE) == 0) return
    nofit = .true.
    if (crushchange .and. iand(leveltime, 3) == 0) then
      call P_DamageMobj(thing, 0, 0, 10)
      mo = P_SpawnMobj(mobjs(thing)%x, mobjs(thing)%y, mobjs(thing)%z + mobjs(thing)%height / 2, MT_BLOOD)
      mobjs(mo)%momx = ishft(pspread(), 12)
      mobjs(mo)%momy = ishft(pspread(), 12)
    end if
  end function

  recursive logical function P_ChangeSector(sec, crunch)
    integer, intent(in) :: sec
    logical, intent(in) :: crunch
    integer :: x, y
    logical :: ok
    nofit = .false.
    crushchange = crunch
    do x = sectors(sec)%blockbox(BOXLEFT), sectors(sec)%blockbox(BOXRIGHT)
      do y = sectors(sec)%blockbox(BOXBOTTOM), sectors(sec)%blockbox(BOXTOP)
        ok = P_BlockThingsIterator(x, y, CB_CHANGESECTOR)
      end do
    end do
    P_ChangeSector = nofit
  end function

  ! ---- teleport placement (chapter 05 §5) ----
  recursive logical function PIT_StompThing(thing)
    integer, intent(in) :: thing
    integer :: blockdist
    PIT_StompThing = .true.
    if (iand(mobjs(thing)%flags, MF_SHOOTABLE) == 0) return
    blockdist = mobjs(thing)%radius + mobjs(tmthing)%radius
    if (abs(mobjs(thing)%x - tmx) >= blockdist .or. abs(mobjs(thing)%y - tmy) >= blockdist) return
    if (thing == tmthing) return
    if (mobjs(tmthing)%player == 0 .and. gamemap /= 30) then
      PIT_StompThing = .false.
      return
    end if
    call P_DamageMobj(thing, tmthing, tmthing, 10000)
  end function

  recursive logical function P_TeleportMove(thing, x, y)
    integer, intent(in) :: thing, x, y
    integer :: xl, xh, yl, yh, bx, by, ss
    tmthing = thing
    tmflags = mobjs(thing)%flags
    tmx = x; tmy = y
    tmbbox(BOXTOP) = y + mobjs(thing)%radius
    tmbbox(BOXBOTTOM) = y - mobjs(thing)%radius
    tmbbox(BOXRIGHT) = x + mobjs(thing)%radius
    tmbbox(BOXLEFT) = x - mobjs(thing)%radius
    ss = R_PointInSubsector(x, y)
    ceilingline = -1
    tmfloorz = sectors(subsectors(ss)%sector)%floorheight
    tmdropoffz = tmfloorz
    tmceilingz = sectors(subsectors(ss)%sector)%ceilingheight
    validcount = validcount + 1
    numspechit = 0
    xl = shifta(tmbbox(BOXLEFT) - bmaporgx - MAXRADIUS, MAPBLOCKSHIFT)
    xh = shifta(tmbbox(BOXRIGHT) - bmaporgx + MAXRADIUS, MAPBLOCKSHIFT)
    yl = shifta(tmbbox(BOXBOTTOM) - bmaporgy - MAXRADIUS, MAPBLOCKSHIFT)
    yh = shifta(tmbbox(BOXTOP) - bmaporgy + MAXRADIUS, MAPBLOCKSHIFT)
    P_TeleportMove = .false.
    do bx = xl, xh
      do by = yl, yh
        if (.not. P_BlockThingsIterator(bx, by, CB_STOMP)) return
      end do
    end do
    call P_UnsetThingPosition(thing)
    mobjs(thing)%floorz = tmfloorz
    mobjs(thing)%ceilingz = tmceilingz
    mobjs(thing)%x = x
    mobjs(thing)%y = y
    call P_SetThingPosition(thing)
    P_TeleportMove = .true.
  end function

  ! ---- sight (chapter 05 §13) ----
  integer function P_DivlineSide(x, y, nx, ny, ndx, ndy)
    integer, intent(in) :: x, y, nx, ny, ndx, ndy
    integer :: dx, dy, left, right
    if (ndx == 0) then
      if (x == nx) then
        P_DivlineSide = 2
      else if (x <= nx) then
        P_DivlineSide = merge(1, 0, ndy > 0)
      else
        P_DivlineSide = merge(1, 0, ndy < 0)
      end if
      return
    end if
    if (ndy == 0) then
      if (x == ny) then
        P_DivlineSide = 2
      else if (y <= ny) then
        P_DivlineSide = merge(1, 0, ndx < 0)
      else
        P_DivlineSide = merge(1, 0, ndx > 0)
      end if
      return
    end if
    dx = x - nx
    dy = y - ny
    left = shifta(ndy, FRACBITS) * shifta(dx, FRACBITS)
    right = shifta(dy, FRACBITS) * shifta(ndx, FRACBITS)
    if (right < left) then
      P_DivlineSide = 0
    else if (left == right) then
      P_DivlineSide = 2
    else
      P_DivlineSide = 1
    end if
  end function

  logical function P_CrossSubsector(num)
    integer, intent(in) :: num
    integer :: i, sg, ld, s1, s2, v1x, v1y, v2x, v2y, dlx, dly, dldx, dldy, front, back, otop, obot, frac, slope
    P_CrossSubsector = .true.
    do i = 0, subsectors(num)%numlines - 1
      sg = subsectors(num)%firstline + i
      ld = segs(sg)%linedef
      if (lines(ld)%validcount == validcount) cycle
      lines(ld)%validcount = validcount
      v1x = vertexes(lines(ld)%v1)%x; v1y = vertexes(lines(ld)%v1)%y
      v2x = vertexes(lines(ld)%v2)%x; v2y = vertexes(lines(ld)%v2)%y
      s1 = P_DivlineSide(v1x, v1y, strace_x, strace_y, strace_dx, strace_dy)
      s2 = P_DivlineSide(v2x, v2y, strace_x, strace_y, strace_dx, strace_dy)
      if (s1 == s2) cycle
      dlx = v1x; dly = v1y; dldx = v2x - v1x; dldy = v2y - v1y
      s1 = P_DivlineSide(strace_x, strace_y, dlx, dly, dldx, dldy)
      s2 = P_DivlineSide(sight_t2x, sight_t2y, dlx, dly, dldx, dldy)
      if (s1 == s2) cycle
      if (lines(ld)%backsector == -1 .or. iand(lines(ld)%flags, ML_TWOSIDED) == 0) then
        P_CrossSubsector = .false.
        return
      end if
      front = lines(ld)%frontsector
      back = lines(ld)%backsector
      if (sectors(front)%floorheight == sectors(back)%floorheight .and. &
           sectors(front)%ceilingheight == sectors(back)%ceilingheight) cycle
      otop = min(sectors(front)%ceilingheight, sectors(back)%ceilingheight)
      obot = max(sectors(front)%floorheight, sectors(back)%floorheight)
      if (obot >= otop) then
        P_CrossSubsector = .false.
        return
      end if
      frac = P_InterceptVector(strace_x, strace_y, strace_dx, strace_dy, dlx, dly, dldx, dldy)
      if (sectors(front)%floorheight /= sectors(back)%floorheight) then
        slope = fixdiv(obot - sightzstart, frac)
        if (slope > sight_bottomslope) sight_bottomslope = slope
      end if
      if (sectors(front)%ceilingheight /= sectors(back)%ceilingheight) then
        slope = fixdiv(otop - sightzstart, frac)
        if (slope < sight_topslope) sight_topslope = slope
      end if
      if (sight_topslope <= sight_bottomslope) then
        P_CrossSubsector = .false.
        return
      end if
    end do
  end function

  recursive logical function P_CrossBSPNode(bspnum) result(res)
    integer, intent(in) :: bspnum
    integer :: side, nx, ny, ndx, ndy
    if (bspnum < 0) then
      res = P_CrossSubsector(0)
      return
    end if
    if (iand(bspnum, 32768) /= 0) then
      res = P_CrossSubsector(iand(bspnum, 32767))
      return
    end if
    nx = nodes(bspnum)%x; ny = nodes(bspnum)%y; ndx = nodes(bspnum)%dx; ndy = nodes(bspnum)%dy
    side = P_DivlineSide(strace_x, strace_y, nx, ny, ndx, ndy)
    if (side == 2) side = 0
    if (.not. P_CrossBSPNode(nodes(bspnum)%children(side))) then
      res = .false.
      return
    end if
    if (side == P_DivlineSide(sight_t2x, sight_t2y, nx, ny, ndx, ndy)) then
      res = .true.
      return
    end if
    res = P_CrossBSPNode(nodes(bspnum)%children(ieor(side, 1)))
  end function

  logical function P_CheckSight(t1, t2)
    integer, intent(in) :: t1, t2
    integer :: s1, s2, pnum, bytenum, bitnum
    s1 = mobjs(t1)%sector
    s2 = mobjs(t2)%sector
    pnum = s1 * numsectors + s2
    bytenum = shifta(pnum, 3)
    bitnum = ishft(1, iand(pnum, 7))
    if (bytenum >= 0 .and. bytenum <= ubound(rejectmatrix, 1)) then
      if (iand(int(rejectmatrix(bytenum)), bitnum) /= 0) then
        P_CheckSight = .false.
        return
      end if
    end if
    validcount = validcount + 1
    sightzstart = mobjs(t1)%z + mobjs(t1)%height - shifta(mobjs(t1)%height, 2)
    sight_topslope = mobjs(t2)%z + mobjs(t2)%height - sightzstart
    sight_bottomslope = mobjs(t2)%z - sightzstart
    strace_x = mobjs(t1)%x; strace_y = mobjs(t1)%y
    sight_t2x = mobjs(t2)%x; sight_t2y = mobjs(t2)%y
    strace_dx = mobjs(t2)%x - mobjs(t1)%x
    strace_dy = mobjs(t2)%y - mobjs(t1)%y
    P_CheckSight = P_CrossBSPNode(numnodes - 1)
  end function
