  ! ---------------------------------------------------------------- callbacks
  logical function line_callback(code, ld)
    integer, intent(in) :: code, ld
    select case (code)
    case (CB_CHECKLINE)
      line_callback = pit_check_line(ld)
    case (CB_ADDLINES)
      line_callback = pit_add_line_intercepts(ld)
    case default
      line_callback = .true.
    end select
  end function

  logical function thing_callback(code, t)
    integer, intent(in) :: code, t
    select case (code)
    case (CB_CHECKTHING)
      thing_callback = pit_check_thing(t)
    case (CB_ADDTHINGS)
      thing_callback = pit_add_thing_intercepts(t)
    case (CB_STOMP)
      thing_callback = pit_stomp_thing(t)
    case (CB_RADIUS)
      thing_callback = pit_radius_attack(t)
    case (CB_CHANGESECTOR)
      thing_callback = pit_change_sector(t)
    case (CB_VILECHECK)
      thing_callback = pit_vile_check(t)
    case default
      thing_callback = .true.
    end select
  end function

  logical function traverse_callback(code, i)
    integer, intent(in) :: code, i
    select case (code)
    case (TRAV_SLIDE)
      traverse_callback = ptr_slide_traverse(i)
    case (TRAV_AIM)
      traverse_callback = ptr_aim_traverse(i)
    case (TRAV_SHOOT)
      traverse_callback = ptr_shoot_traverse(i)
    case (TRAV_USE)
      traverse_callback = ptr_use_traverse(i)
    case default
      traverse_callback = .true.
    end select
  end function

  ! ---------------------------------------------------------------- position check (chapter 05 section 3)
  logical function pit_check_thing(t)
    integer, intent(in) :: t
    integer(int32) :: blockdist
    integer :: damage, tgt
    logical :: solid
    pit_check_thing = .true.
    if (iand(mo(t)%flags, MF_SOLID + MF_PICKUP + MF_SHOOTABLE) == 0) return
    blockdist = mo(t)%radius + mo(tmthing)%radius
    if (iabs32(mo(t)%x - tmx) >= blockdist .or. iabs32(mo(t)%y - tmy) >= blockdist) return
    if (t == tmthing) return
    if (iand(mo(tmthing)%flags, MF_CHARGING) /= 0) then
      damage = (mod(p_random(), 8) + 1) * mi_damage(mo(tmthing)%type)
      call damage_mobj(t, tmthing, tmthing, damage)
      mo(tmthing)%flags = iand(mo(tmthing)%flags, not(MF_CHARGING))
      mo(tmthing)%momx = 0; mo(tmthing)%momy = 0; mo(tmthing)%momz = 0
      call set_mobj_state_s(tmthing, mi_spawnstate(mo(tmthing)%type))
      pit_check_thing = .false.
      return
    end if
    if (iand(mo(tmthing)%flags, MF_MISSILE) /= 0) then
      if (mo(tmthing)%z > mo(t)%z + mo(t)%height) return
      if (mo(tmthing)%z + mo(tmthing)%height < mo(t)%z) return
      tgt = mo(tmthing)%target
      if (tgt /= 0) then
        if (mo(tgt)%type == mo(t)%type .or. &
            (mo(tgt)%type == MT_HELL_KNIGHT .and. mo(t)%type == MT_BARON) .or. &
            (mo(tgt)%type == MT_BARON .and. mo(t)%type == MT_HELL_KNIGHT)) then
          if (t == tgt) return
          if (mo(t)%type /= MT_PLAYER) then
            pit_check_thing = .false.
            return
          end if
        end if
      end if
      if (iand(mo(t)%flags, MF_SHOOTABLE) == 0) then
        pit_check_thing = (iand(mo(t)%flags, MF_SOLID) == 0)
        return
      end if
      damage = (mod(p_random(), 8) + 1) * mi_damage(mo(tmthing)%type)
      call damage_mobj(t, tmthing, mo(tmthing)%target, damage)
      pit_check_thing = .false.
      return
    end if
    if (iand(mo(t)%flags, MF_PICKUP) /= 0) then
      solid = iand(mo(t)%flags, MF_SOLID) /= 0
      if (iand(tmflags, MF_PICKS_UP_ITEMS) /= 0) call touch_special_thing(t, tmthing)
      pit_check_thing = .not. solid
      return
    end if
    pit_check_thing = (iand(mo(t)%flags, MF_SOLID) == 0)
  end function

  logical function pit_check_line(ld)
    integer, intent(in) :: ld
    integer(int32) :: v
    integer, allocatable :: t(:)
    pit_check_line = .true.
    if (tmbbox(BOXRIGHT) <= lines(ld)%bbox(BOXLEFT) .or. tmbbox(BOXLEFT) >= lines(ld)%bbox(BOXRIGHT) .or. &
        tmbbox(BOXTOP) <= lines(ld)%bbox(BOXBOTTOM) .or. tmbbox(BOXBOTTOM) >= lines(ld)%bbox(BOXTOP)) return
    if (box_on_line_side(tmbbox, ld) /= -1) return
    if (lines(ld)%backsector == -1) then
      pit_check_line = .false.
      return
    end if
    if (iand(mo(tmthing)%flags, MF_MISSILE) == 0) then
      if (iand(lines(ld)%flags, 1) /= 0) then
        pit_check_line = .false.; return
      end if
      if (mo(tmthing)%player < 0 .and. iand(lines(ld)%flags, 2) /= 0) then
        pit_check_line = .false.; return
      end if
    end if
    call line_opening(ld)
    if (opentop < tmceilingz) then
      tmceilingz = opentop
      ceilingline = ld
    end if
    if (openbottom > tmfloorz) tmfloorz = openbottom
    if (lowfloor < tmdropoffz) tmdropoffz = lowfloor
    if (lines(ld)%special /= 0) then
      if (numspechit + 1 > size(spechit)) then
        allocate(t(size(spechit) * 2)); t(1:numspechit) = spechit(1:numspechit); call move_alloc(t, spechit)
      end if
      numspechit = numspechit + 1
      spechit(numspechit) = ld
      if (numspechit > 8) then
        v = int(z'01C09C98', int32) + 62 * ld
        select case (numspechit)
        case (9); tmbbox(BOXTOP) = v
        case (10); tmbbox(BOXBOTTOM) = v
        case (11); tmbbox(BOXLEFT) = v
        case (12); tmbbox(BOXRIGHT) = v
        case (13)
          if (in_change_sector) crushchange = .true.
        case (14)
          if (in_change_sector) nofit = .false.
        end select
      end if
    end if
  end function

  logical function check_position(thing, x, y)
    integer, intent(in) :: thing
    integer(int32), intent(in) :: x, y
    integer :: xl, xh, yl, yh, bx, by, ss
    tmthing = thing
    tmflags = mo(thing)%flags
    tmx = x; tmy = y
    tmbbox(BOXTOP) = y + mo(thing)%radius
    tmbbox(BOXBOTTOM) = y - mo(thing)%radius
    tmbbox(BOXRIGHT) = x + mo(thing)%radius
    tmbbox(BOXLEFT) = x - mo(thing)%radius
    ss = point_in_subsector(x, y)
    ceilingline = -1
    tmfloorz = sectors(subsectors(ss)%sector)%floorheight
    tmdropoffz = tmfloorz
    tmceilingz = sectors(subsectors(ss)%sector)%ceilingheight
    validcount = validcount + 1
    numspechit = 0
    if (iand(tmflags, MF_NO_CLIPPING) /= 0) then
      check_position = .true.
      return
    end if
    xl = shifta(tmbbox(BOXLEFT) - bmaporgx - MAXRADIUS, MAPBLOCKSHIFT)
    xh = shifta(tmbbox(BOXRIGHT) - bmaporgx + MAXRADIUS, MAPBLOCKSHIFT)
    yl = shifta(tmbbox(BOXBOTTOM) - bmaporgy - MAXRADIUS, MAPBLOCKSHIFT)
    yh = shifta(tmbbox(BOXTOP) - bmaporgy + MAXRADIUS, MAPBLOCKSHIFT)
    do bx = xl, xh
      do by = yl, yh
        if (.not. block_things_iterator(bx, by, CB_CHECKTHING)) then
          check_position = .false.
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
        if (.not. block_lines_iterator(bx, by, CB_CHECKLINE)) then
          check_position = .false.
          return
        end if
      end do
    end do
    check_position = .true.
  end function

  logical function try_move(thing, x, y)
    integer, intent(in) :: thing
    integer(int32), intent(in) :: x, y
    integer(int32) :: oldx, oldy
    integer :: ld, side, oldside
    floatok = .false.
    try_move = .false.
    if (.not. check_position(thing, x, y)) return
    if (iand(mo(thing)%flags, MF_NO_CLIPPING) == 0) then
      if (tmceilingz - tmfloorz < mo(thing)%height) return
      floatok = .true.
      if (iand(mo(thing)%flags, MF_TELEPORTING) == 0 .and. tmceilingz - mo(thing)%z < mo(thing)%height) return
      if (iand(mo(thing)%flags, MF_TELEPORTING) == 0 .and. tmfloorz - mo(thing)%z > 24*FRACUNIT) return
      if (iand(mo(thing)%flags, MF_CROSSES_LEDGES + MF_FLOATS) == 0 .and. tmfloorz - tmdropoffz > 24*FRACUNIT) return
    end if
    call unset_thing_position(thing)
    oldx = mo(thing)%x; oldy = mo(thing)%y
    mo(thing)%floorz = tmfloorz
    mo(thing)%ceilingz = tmceilingz
    mo(thing)%x = x; mo(thing)%y = y
    call set_thing_position(thing)
    if (iand(mo(thing)%flags, MF_TELEPORTING + MF_NO_CLIPPING) == 0) then
      do
        numspechit = numspechit - 1
        if (numspechit < 0) exit
        ld = spechit(numspechit + 1)
        side = point_on_line_side(mo(thing)%x, mo(thing)%y, ld)
        oldside = point_on_line_side(oldx, oldy, ld)
        if (side /= oldside) then
          if (lines(ld)%special /= 0) call cross_special_line(ld, oldside, thing)
        end if
      end do
    end if
    try_move = .true.
  end function

  logical function thing_height_clip(thing)
    integer, intent(in) :: thing
    logical :: onfloor, dummy
    onfloor = (mo(thing)%z == mo(thing)%floorz)
    dummy = check_position(thing, mo(thing)%x, mo(thing)%y)
    mo(thing)%floorz = tmfloorz
    mo(thing)%ceilingz = tmceilingz
    if (onfloor) then
      mo(thing)%z = mo(thing)%floorz
    else
      if (mo(thing)%z + mo(thing)%height > mo(thing)%ceilingz) mo(thing)%z = mo(thing)%ceilingz - mo(thing)%height
    end if
    thing_height_clip = .not. (mo(thing)%ceilingz - mo(thing)%floorz < mo(thing)%height)
  end function

  ! ---------------------------------------------------------------- sliding (chapter 05 section 6)
  logical function ptr_slide_traverse(i)
    integer, intent(in) :: i
    integer :: li
    logical :: blocking
    ptr_slide_traverse = .true.
    li = ic_ref(i)
    blocking = .false.
    if (iand(lines(li)%flags, 4) == 0) then
      if (point_on_line_side(mo(slidemo)%x, mo(slidemo)%y, li) /= 0) return
      blocking = .true.
    else
      call line_opening(li)
      if (openrange < mo(slidemo)%height) then
        blocking = .true.
      else if (opentop - mo(slidemo)%z < mo(slidemo)%height) then
        blocking = .true.
      else if (openbottom - mo(slidemo)%z > 24*FRACUNIT) then
        blocking = .true.
      end if
      if (.not. blocking) return
    end if
    if (ic_frac(i) < bestslidefrac) then
      bestslidefrac = ic_frac(i)
      bestslideline = li
    end if
    ptr_slide_traverse = .false.
  end function

  subroutine hit_slide_line(ld)
    integer, intent(in) :: ld
    integer :: side
    integer(int32) :: lineangle, moveangle, deltaangle, movelen, newlen
    if (lines(ld)%slopetype == ST_HORIZONTAL) then
      tmymove = 0; return
    end if
    if (lines(ld)%slopetype == ST_VERTICAL) then
      tmxmove = 0; return
    end if
    side = point_on_line_side(mo(slidemo)%x, mo(slidemo)%y, ld)
    lineangle = point_to_angle2(0, 0, lines(ld)%dx, lines(ld)%dy)
    if (side == 1) lineangle = lineangle + ANG180
    moveangle = point_to_angle2(0, 0, tmxmove, tmymove)
    deltaangle = moveangle - lineangle
    if (ugt(deltaangle, ANG180)) deltaangle = deltaangle + ANG180
    movelen = approx_distance(tmxmove, tmymove)
    newlen = fmul(movelen, finecosine(fineidx(deltaangle)))
    tmxmove = fmul(newlen, finecosine(fineidx(lineangle)))
    tmymove = fmul(newlen, finesine(fineidx(lineangle)))
  end subroutine

  subroutine slide_move(m)
    integer, intent(in) :: m
    integer :: hitcount
    integer(int32) :: leadx, leady, trailx, traily, newx, newy
    logical :: dummy
    slidemo = m
    hitcount = 0
    do
      hitcount = hitcount + 1
      if (hitcount == 3) exit
      if (mo(m)%momx > 0) then
        leadx = mo(m)%x + mo(m)%radius; trailx = mo(m)%x - mo(m)%radius
      else
        leadx = mo(m)%x - mo(m)%radius; trailx = mo(m)%x + mo(m)%radius
      end if
      if (mo(m)%momy > 0) then
        leady = mo(m)%y + mo(m)%radius; traily = mo(m)%y - mo(m)%radius
      else
        leady = mo(m)%y - mo(m)%radius; traily = mo(m)%y + mo(m)%radius
      end if
      bestslidefrac = FRACUNIT + 1
      dummy = path_traverse(leadx, leady, leadx + mo(m)%momx, leady + mo(m)%momy, .true., .false., TRAV_SLIDE)
      dummy = path_traverse(trailx, leady, trailx + mo(m)%momx, leady + mo(m)%momy, .true., .false., TRAV_SLIDE)
      dummy = path_traverse(leadx, traily, leadx + mo(m)%momx, traily + mo(m)%momy, .true., .false., TRAV_SLIDE)
      if (bestslidefrac == FRACUNIT + 1) exit
      bestslidefrac = bestslidefrac - 2048
      if (bestslidefrac > 0) then
        newx = fmul(mo(m)%momx, bestslidefrac)
        newy = fmul(mo(m)%momy, bestslidefrac)
        if (.not. try_move(m, mo(m)%x + newx, mo(m)%y + newy)) exit
      end if
      bestslidefrac = FRACUNIT - (bestslidefrac + 2048)
      if (bestslidefrac > FRACUNIT) bestslidefrac = FRACUNIT
      if (bestslidefrac <= 0) return
      tmxmove = fmul(mo(m)%momx, bestslidefrac)
      tmymove = fmul(mo(m)%momy, bestslidefrac)
      call hit_slide_line(bestslideline)
      mo(m)%momx = tmxmove
      mo(m)%momy = tmymove
      if (try_move(m, mo(m)%x + tmxmove, mo(m)%y + tmymove)) return
    end do
    ! stairstep
    if (.not. try_move(m, mo(m)%x, mo(m)%y + mo(m)%momy)) dummy = try_move(m, mo(m)%x + mo(m)%momx, mo(m)%y)
  end subroutine

  ! ---------------------------------------------------------------- aiming and shooting (sections 8, 9)
  logical function ptr_aim_traverse(i)
    integer, intent(in) :: i
    integer :: li, th
    integer(int32) :: dist, slope, thingtopslope, thingbottomslope
    integer(int32) :: shz, sh
    if (ic_isaline(i)) then
      li = ic_ref(i)
      ptr_aim_traverse = .false.
      if (iand(lines(li)%flags, 4) == 0) return
      call line_opening(li)
      if (openbottom >= opentop) return
      dist = fmul(attackrange, ic_frac(i))
      if (lines(li)%backsector == -1) then
        slope = fdiv(openbottom - shootz, dist)
        if (slope > bottomslope) bottomslope = slope
        slope = fdiv(opentop - shootz, dist)
        if (slope < topslope) topslope = slope
      else
        if (sectors(lines(li)%frontsector)%floorheight /= sectors(lines(li)%backsector)%floorheight) then
          slope = fdiv(openbottom - shootz, dist)
          if (slope > bottomslope) bottomslope = slope
        end if
        if (sectors(lines(li)%frontsector)%ceilingheight /= sectors(lines(li)%backsector)%ceilingheight) then
          slope = fdiv(opentop - shootz, dist)
          if (slope < topslope) topslope = slope
        end if
      end if
      if (topslope <= bottomslope) return
      ptr_aim_traverse = .true.
      return
    end if
    th = ic_ref(i)
    ptr_aim_traverse = .true.
    if (th == shootthing) return
    if (iand(mo(th)%flags, MF_SHOOTABLE) == 0) return
    dist = fmul(attackrange, ic_frac(i))
    shz = mo(th)%z; sh = mo(th)%height
    thingtopslope = fdiv(shz + sh - shootz, dist)
    if (thingtopslope < bottomslope) return
    thingbottomslope = fdiv(shz - shootz, dist)
    if (thingbottomslope > topslope) return
    if (thingtopslope > topslope) thingtopslope = topslope
    if (thingbottomslope < bottomslope) thingbottomslope = bottomslope
    aimslope = (thingtopslope + thingbottomslope) / 2
    linetarget = th
    ptr_aim_traverse = .false.
  end function

  subroutine shooter_pos(t1, x, y, z, h)
    integer, intent(in) :: t1
    integer(int32), intent(out) :: x, y, z, h
    if (t1 == 0) then
      x = 0; y = 0; z = 0; h = 0
    else
      x = mo(t1)%x; y = mo(t1)%y; z = mo(t1)%z; h = mo(t1)%height
    end if
  end subroutine

  integer(int32) function aim_line_attack(t1, angle, distance)
    integer, intent(in) :: t1
    integer(int32), intent(in) :: angle, distance
    integer(int32) :: x2, y2, x, y, z, h
    integer :: an
    logical :: dummy
    an = fineidx(angle)
    shootthing = t1
    call shooter_pos(t1, x, y, z, h)
    x2 = x + shifta(distance, 16) * finecosine(an)
    y2 = y + shifta(distance, 16) * finesine(an)
    shootz = z + shifta(h, 1) + 8*FRACUNIT
    topslope = 40960; bottomslope = -40960
    attackrange = distance
    linetarget = 0
    dummy = path_traverse(x, y, x2, y2, .true., .true., TRAV_AIM)
    if (linetarget /= 0) then
      aim_line_attack = aimslope
    else
      aim_line_attack = 0
    end if
  end function

  logical function ptr_shoot_traverse(i)
    integer, intent(in) :: i
    integer :: li, th, fs, bs
    integer(int32) :: dist, slope, frac, x, y, z, thingtopslope, thingbottomslope
    logical :: hit
    if (ic_isaline(i)) then
      li = ic_ref(i)
      if (lines(li)%special /= 0) call shoot_special_line(shootthing, li)
      hit = .false.
      if (iand(lines(li)%flags, 4) == 0) then
        hit = .true.
      else
        call line_opening(li)
        dist = fmul(attackrange, ic_frac(i))
        if (lines(li)%backsector == -1) then
          slope = fdiv(openbottom - shootz, dist)
          if (slope > aimslope) then
            hit = .true.
          else
            slope = fdiv(opentop - shootz, dist)
            if (slope < aimslope) hit = .true.
          end if
        else
          if (sectors(lines(li)%frontsector)%floorheight /= sectors(lines(li)%backsector)%floorheight) then
            slope = fdiv(openbottom - shootz, dist)
            if (slope > aimslope) hit = .true.
          end if
          if (.not. hit .and. sectors(lines(li)%frontsector)%ceilingheight /= &
              sectors(lines(li)%backsector)%ceilingheight) then
            slope = fdiv(opentop - shootz, dist)
            if (slope < aimslope) hit = .true.
          end if
        end if
      end if
      if (.not. hit) then
        ptr_shoot_traverse = .true.
        return
      end if
      ptr_shoot_traverse = .false.
      frac = ic_frac(i) - fdiv(4*FRACUNIT, attackrange)
      x = tr_x + fmul(tr_dx, frac)
      y = tr_y + fmul(tr_dy, frac)
      z = shootz + fmul(aimslope, fmul(frac, attackrange))
      fs = lines(li)%frontsector; bs = lines(li)%backsector
      if (sectors(fs)%ceilingpic == skyflatnum) then
        if (z > sectors(fs)%ceilingheight) return
        if (bs /= -1) then
          if (sectors(bs)%ceilingpic == skyflatnum) return
        end if
      end if
      call spawn_puff(x, y, z)
      return
    end if
    th = ic_ref(i)
    ptr_shoot_traverse = .true.
    if (th == shootthing) return
    if (iand(mo(th)%flags, MF_SHOOTABLE) == 0) return
    dist = fmul(attackrange, ic_frac(i))
    thingtopslope = fdiv(mo(th)%z + mo(th)%height - shootz, dist)
    if (thingtopslope < aimslope) return
    thingbottomslope = fdiv(mo(th)%z - shootz, dist)
    if (thingbottomslope > aimslope) return
    frac = ic_frac(i) - fdiv(10*FRACUNIT, attackrange)
    x = tr_x + fmul(tr_dx, frac)
    y = tr_y + fmul(tr_dy, frac)
    z = shootz + fmul(aimslope, fmul(frac, attackrange))
    if (iand(mo(th)%flags, MF_NO_BLOOD) /= 0) then
      call spawn_puff(x, y, z)
    else
      call spawn_blood(x, y, z, la_damage)
    end if
    if (la_damage /= 0) call damage_mobj(th, shootthing, shootthing, la_damage)
    ptr_shoot_traverse = .false.
  end function

  subroutine line_attack(t1, angle, distance, slope, damage)
    integer, intent(in) :: t1, damage
    integer(int32), intent(in) :: angle, distance, slope
    integer(int32) :: x2, y2
    integer :: an
    logical :: dummy
    an = fineidx(angle)
    shootthing = t1
    la_damage = damage
    x2 = mo(t1)%x + shifta(distance, 16) * finecosine(an)
    y2 = mo(t1)%y + shifta(distance, 16) * finesine(an)
    shootz = mo(t1)%z + shifta(mo(t1)%height, 1) + 8*FRACUNIT
    attackrange = distance
    aimslope = slope
    dummy = path_traverse(mo(t1)%x, mo(t1)%y, x2, y2, .true., .true., TRAV_SHOOT)
  end subroutine

  ! ---------------------------------------------------------------- use (section 10)
  logical function ptr_use_traverse(i)
    integer, intent(in) :: i
    integer :: li, side
    li = ic_ref(i)
    if (lines(li)%special == 0) then
      call line_opening(li)
      if (openrange <= 0) then
        call s_start_sound(usething, SFX_NOWAY)
        ptr_use_traverse = .false.
        return
      end if
      ptr_use_traverse = .true.
      return
    end if
    side = 0
    if (point_on_line_side(mo(usething)%x, mo(usething)%y, li) == 1) side = 1
    if (use_special_line(usething, li, side)) continue
    ptr_use_traverse = .false.
  end function

  subroutine use_lines(p)
    integer, intent(in) :: p
    integer :: an
    integer(int32) :: x1, y1, x2, y2
    logical :: dummy
    usething = players(p)%mo
    an = fineidx(mo(usething)%angle)
    x1 = mo(usething)%x; y1 = mo(usething)%y
    x2 = x1 + 64 * finecosine(an)
    y2 = y1 + 64 * finesine(an)
    dummy = path_traverse(x1, y1, x2, y2, .true., .false., TRAV_USE)
  end subroutine

  ! ---------------------------------------------------------------- blasts (section 11)
  logical function pit_radius_attack(t)
    integer, intent(in) :: t
    integer(int32) :: dx, dy, dist
    pit_radius_attack = .true.
    if (iand(mo(t)%flags, MF_SHOOTABLE) == 0) return
    if (mo(t)%type == MT_CYBERDEMON .or. mo(t)%type == MT_SPIDER_MASTERMIND) return
    dx = iabs32(mo(t)%x - mo(bombspot)%x)
    dy = iabs32(mo(t)%y - mo(bombspot)%y)
    if (dx > dy) then
      dist = dx
    else
      dist = dy
    end if
    dist = shifta(dist - mo(t)%radius, 16)
    if (dist < 0) dist = 0
    if (dist >= bombdamage) return
    if (check_sight(t, bombspot)) call damage_mobj(t, bombspot, bombsource, bombdamage - dist)
  end function

  subroutine radius_attack(spot, source, damage)
    integer, intent(in) :: spot, source, damage
    integer :: x, y, xl, xh, yl, yh
    integer(int32) :: dist
    logical :: dummy
    dist = shiftl(damage, 16)
    yh = shifta(mo(spot)%y + dist - bmaporgy, MAPBLOCKSHIFT)
    yl = shifta(mo(spot)%y - dist - bmaporgy, MAPBLOCKSHIFT)
    xh = shifta(mo(spot)%x + dist - bmaporgx, MAPBLOCKSHIFT)
    xl = shifta(mo(spot)%x - dist - bmaporgx, MAPBLOCKSHIFT)
    bombspot = spot
    bombsource = source
    bombdamage = damage
    do y = yl, yh
      do x = xl, xh
        dummy = block_things_iterator(x, y, CB_RADIUS)
      end do
    end do
  end subroutine

  ! ---------------------------------------------------------------- moving sectors (section 12)
  logical function pit_change_sector(t)
    integer, intent(in) :: t
    integer :: b
    pit_change_sector = .true.
    if (thing_height_clip(t)) return
    if (mo(t)%health <= 0) then
      call set_mobj_state_s(t, S_CRUSHED_REMAINS)
      mo(t)%flags = iand(mo(t)%flags, not(MF_SOLID))
      mo(t)%height = 0
      mo(t)%radius = 0
      return
    end if
    if (iand(mo(t)%flags, MF_DROPPED) /= 0) then
      call remove_mobj(t)
      return
    end if
    if (iand(mo(t)%flags, MF_SHOOTABLE) == 0) return
    nofit = .true.
    if (crushchange .and. iand(leveltime, 3) == 0) then
      call damage_mobj(t, 0, 0, 10)
      b = spawn_mobj(mo(t)%x, mo(t)%y, mo(t)%z + mo(t)%height / 2, MT_BLOOD)
      mo(b)%momx = p_spread(12)
      mo(b)%momy = p_spread(12)
    end if
  end function

  logical function change_sector(sec, crunch)
    integer, intent(in) :: sec
    logical, intent(in) :: crunch
    integer :: x, y
    logical :: dummy, saved
    nofit = .false.
    crushchange = crunch
    saved = in_change_sector
    in_change_sector = .true.
    do x = sectors(sec)%blockbox(BOXLEFT), sectors(sec)%blockbox(BOXRIGHT)
      do y = sectors(sec)%blockbox(BOXBOTTOM), sectors(sec)%blockbox(BOXTOP)
        dummy = block_things_iterator(x, y, CB_CHANGESECTOR)
      end do
    end do
    in_change_sector = saved
    change_sector = nofit
  end function

  ! ---------------------------------------------------------------- teleport placement (section 5)
  logical function pit_stomp_thing(t)
    integer, intent(in) :: t
    integer(int32) :: blockdist
    pit_stomp_thing = .true.
    if (iand(mo(t)%flags, MF_SHOOTABLE) == 0) return
    blockdist = mo(t)%radius + mo(tmthing)%radius
    if (iabs32(mo(t)%x - tmx) >= blockdist .or. iabs32(mo(t)%y - tmy) >= blockdist) return
    if (t == tmthing) return
    if (mo(tmthing)%player < 0 .and. gamemap /= 30) then
      pit_stomp_thing = .false.
      return
    end if
    call damage_mobj(t, tmthing, tmthing, 10000)
  end function

  logical function teleport_move(thing, x, y)
    integer, intent(in) :: thing
    integer(int32), intent(in) :: x, y
    integer :: xl, xh, yl, yh, bx, by, ss
    tmthing = thing
    tmflags = mo(thing)%flags
    tmx = x; tmy = y
    tmbbox(BOXTOP) = y + mo(thing)%radius
    tmbbox(BOXBOTTOM) = y - mo(thing)%radius
    tmbbox(BOXRIGHT) = x + mo(thing)%radius
    tmbbox(BOXLEFT) = x - mo(thing)%radius
    ss = point_in_subsector(x, y)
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
    do bx = xl, xh
      do by = yl, yh
        if (.not. block_things_iterator(bx, by, CB_STOMP)) then
          teleport_move = .false.
          return
        end if
      end do
    end do
    call unset_thing_position(thing)
    mo(thing)%floorz = tmfloorz
    mo(thing)%ceilingz = tmceilingz
    mo(thing)%x = x; mo(thing)%y = y
    call set_thing_position(thing)
    teleport_move = .true.
  end function
