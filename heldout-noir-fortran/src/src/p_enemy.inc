  ! ===================================================== monsters (chapter 06)

  recursive subroutine recursive_sound(s, blocks, emitter)
    integer, intent(in) :: s, blocks
    type(mobj), pointer, intent(in) :: emitter
    integer :: i, l, other
    if (sectors(s)%validcount == validcount .and. sectors(s)%soundtraversed <= blocks + 1) return
    sectors(s)%validcount = validcount
    sectors(s)%soundtraversed = blocks + 1
    sectors(s)%soundtarget => emitter
    do i = 0, sectors(s)%nlines - 1
      l = seclines(sectors(s)%firstline + i)
      if (iand(lines(l)%flags, ml_twosided) == 0) cycle
      call line_opening(l)
      if (openrange <= 0) cycle
      other = merge(lines(l)%back, lines(l)%front, lines(l)%front == s)
      if (iand(lines(l)%flags, ml_soundblock) /= 0) then
        if (blocks == 0) call recursive_sound(other, 1, emitter)
      else
        call recursive_sound(other, blocks, emitter)
      end if
    end do
  end subroutine

  subroutine noise_alert(target, emitter)
    type(mobj), pointer, intent(in) :: target, emitter
    validcount = validcount + 1
    call recursive_sound(emitter%sec, 0, target)
  end subroutine

  logical function check_melee_range(mo) result(ok)
    type(mobj), pointer, intent(in) :: mo
    ok = .false.
    if (.not. associated(mo%target)) return
    if (approx_distance(mo%target%x - mo%x, mo%target%y - mo%y) >= meleerange - 20*fracunit + mi_radius(mo%target%typ)) return
    ok = check_sight(mo, mo%target)
  end function

  logical function check_missile_range(mo) result(ok)
    type(mobj), pointer, intent(in) :: mo
    integer :: dist
    ok = .false.
    if (.not. check_sight(mo, mo%target)) return
    if (iand(mo%flags, mf_just_hurt) /= 0) then
      mo%flags = iand(mo%flags, not(mf_just_hurt))
      ok = .true.
      return
    end if
    if (mo%reactiontime /= 0) return
    dist = approx_distance(mo%x - mo%target%x, mo%y - mo%target%y) - 64*fracunit
    if (mi_meleestate(mo%typ) == 0) dist = dist - 128*fracunit
    dist = shifta(dist, 16)
    if (mo%typ == mt_arch_vile) then
      if (dist > 14*64) return
    end if
    if (mo%typ == mt_revenant) then
      if (dist < 196) return
      dist = shifta(dist, 1)
    end if
    if (mo%typ == mt_cyberdemon .or. mo%typ == mt_spider_mastermind .or. mo%typ == mt_lost_soul) dist = shifta(dist, 1)
    if (dist > 200) dist = 200
    if (mo%typ == mt_cyberdemon .and. dist > 160) dist = 160
    ok = p_random() >= dist
  end function

  recursive logical function p_move(mo) result(good)
    type(mobj), pointer, intent(in) :: mo
    integer :: tryx, tryy
    good = .false.
    if (mo%movedir == 8) return
    if (mo%movedir < 0 .or. mo%movedir > 8) call fatal('Weird actor->movedir!')
    tryx = mo%x + mi_speed(mo%typ)*xspeed(mo%movedir)
    tryy = mo%y + mi_speed(mo%typ)*yspeed(mo%movedir)
    if (.not. try_move(mo, tryx, tryy)) then
      if (iand(mo%flags, mf_floats) /= 0 .and. floatok) then
        if (mo%z < tmfloorz) then
          mo%z = mo%z + 4*fracunit
        else
          mo%z = mo%z - 4*fracunit
        end if
        mo%flags = ior(mo%flags, mf_adjusting_height)
        good = .true.
        return
      end if
      if (numspechit <= 0) return
      mo%movedir = 8
      do while (numspechit > 0)
        numspechit = numspechit - 1
        if (use_special_line(mo, spechit(numspechit), 0)) good = .true.
      end do
      numspechit = -1
      return
    end if
    mo%flags = iand(mo%flags, not(mf_adjusting_height))
    if (iand(mo%flags, mf_floats) == 0) mo%z = mo%floorz
    good = .true.
  end function

  recursive logical function try_walk(mo, dir) result(ok)
    type(mobj), pointer, intent(in) :: mo
    integer, intent(in) :: dir
    mo%movedir = dir
    ok = p_move(mo)
    if (ok) mo%movecount = iand(p_random(), 15)
  end function

  recursive subroutine new_chase_dir(mo)
    type(mobj), pointer, intent(in) :: mo
    integer :: dx, dy, d1, d2, olddir, turn, i, t, draw
    if (.not. associated(mo%target)) call fatal('P_NewChaseDir: called with no target')
    olddir = mo%movedir
    turn = opposite(olddir)
    dx = mo%target%x - mo%x
    dy = mo%target%y - mo%y
    d1 = 8; d2 = 8
    if (dx > 10*fracunit) d1 = 0
    if (dx < -10*fracunit) d1 = 4
    if (dy < -10*fracunit) d2 = 6
    if (dy > 10*fracunit) d2 = 2
    if (d1 /= 8 .and. d2 /= 8) then
      if (dy < 0) then
        t = merge(7, 5, dx > 0)
      else
        t = merge(1, 3, dx > 0)
      end if
      if (t /= turn) then
        if (try_walk(mo, t)) return
      else
        mo%movedir = t
      end if
    end if
    draw = p_random()
    if (draw > 200 .or. iabs(dy) > iabs(dx)) then
      t = d1; d1 = d2; d2 = t
    end if
    if (d1 == turn) d1 = 8
    if (d2 == turn) d2 = 8
    if (d1 /= 8) then
      if (try_walk(mo, d1)) return
    end if
    if (d2 /= 8) then
      if (try_walk(mo, d2)) return
    end if
    if (olddir /= 8) then
      if (try_walk(mo, olddir)) return
    end if
    if (iand(p_random(), 1) /= 0) then
      do i = 0, 7
        if (i /= turn) then
          if (try_walk(mo, i)) return
        end if
      end do
    else
      do i = 7, 0, -1
        if (i /= turn) then
          if (try_walk(mo, i)) return
        end if
      end do
    end if
    if (turn /= 8) then
      if (try_walk(mo, turn)) return
    end if
    mo%movedir = 8
  end subroutine

  logical function look_for_players(mo, allaround) result(ok)
    type(mobj), pointer, intent(in) :: mo
    logical, intent(in) :: allaround
    integer :: c, stopp, an
    type(mobj), pointer :: pm
    ok = .false.
    if (.not. any(playeringame)) return
    c = 0
    stopp = iand(mo%lastlook - 1, 3)
    do
      if (playeringame(mo%lastlook)) then
        if (c == 2 .or. mo%lastlook == stopp) return
        c = c + 1
        pm => players(mo%lastlook)%mo
        if (players(mo%lastlook)%health > 0 .and. associated(pm)) then
          if (check_sight(mo, pm)) then
            ok = .true.
            if (.not. allaround) then
              an = point_to_angle2(mo%x, mo%y, pm%x, pm%y) - mo%angle
              if (bgt(an, ang90) .and. blt(an, ang270)) then
                if (approx_distance(pm%x - mo%x, pm%y - mo%y) > meleerange) ok = .false.
              end if
            end if
            if (ok) then
              mo%target => pm
              return
            end if
          end if
        end if
      end if
      mo%lastlook = iand(mo%lastlook + 1, 3)
    end do
  end function

  recursive subroutine a_do_look(mo)
    type(mobj), pointer, intent(in) :: mo
    type(mobj), pointer :: t
    integer :: s
    logical :: seen
    mo%threshold = 0
    seen = .false.
    t => sectors(mo%sec)%soundtarget
    if (associated(t)) then
      if (iand(t%flags, mf_shootable) /= 0) then
        mo%target => t
        if (iand(mo%flags, mf_ambush) /= 0) then
          seen = check_sight(mo, t)
        else
          seen = .true.
        end if
      end if
    end if
    if (.not. seen) then
      if (.not. look_for_players(mo, .false.)) return
    end if
    s = mi_seesound(mo%typ)
    if (s /= 0) then
      if (s >= sfx_posit1 .and. s <= sfx_posit3) then
        s = sfx_posit1 + mod(p_random(), 3)
      else if (s == sfx_bgsit1 .or. s == sfx_bgsit2) then
        s = sfx_bgsit1 + mod(p_random(), 2)
      end if
      if (mo%typ == mt_spider_mastermind .or. mo%typ == mt_cyberdemon) then
        call s_start_none(s)
      else
        call s_start_mobj(mo, s)
      end if
    end if
    call set_state(mo, mi_seestate(mo%typ))
  end subroutine

  recursive subroutine a_do_chase(mo)
    type(mobj), pointer, intent(in) :: mo
    integer :: delta
    logical :: fast
    fast = gameskill == 4 .or. fastparm
    if (mo%reactiontime /= 0) mo%reactiontime = mo%reactiontime - 1
    if (mo%threshold /= 0) then
      if (.not. associated(mo%target)) then
        mo%threshold = 0
      else if (mo%target%health <= 0) then
        mo%threshold = 0
      else
        mo%threshold = mo%threshold - 1
      end if
    end if
    if (mo%movedir < 8) then
      mo%angle = iand(mo%angle, shiftl(7, 29))
      delta = mo%angle - shiftl(mo%movedir, 29)
      if (delta > 0) then
        mo%angle = mo%angle - ang45
      else if (delta < 0) then
        mo%angle = mo%angle + ang45
      end if
    end if
    if (associated(mo%target)) then
      delta = iand(mo%target%flags, mf_shootable)
    else
      delta = 0
    end if
    if (delta == 0) then
      if (look_for_players(mo, .true.)) return
      call set_state(mo, mi_spawnstate(mo%typ))
      return
    end if
    if (iand(mo%flags, mf_just_attacked) /= 0) then
      mo%flags = iand(mo%flags, not(mf_just_attacked))
      if (.not. fast) call new_chase_dir(mo)
      return
    end if
    if (mi_meleestate(mo%typ) /= 0) then
      if (check_melee_range(mo)) then
        if (mi_attacksound(mo%typ) /= 0) call s_start_mobj(mo, mi_attacksound(mo%typ))
        call set_state(mo, mi_meleestate(mo%typ))
        return
      end if
    end if
    if (mi_missilestate(mo%typ) /= 0) then
      if (fast .or. mo%movecount == 0) then
        if (check_missile_range(mo)) then
          call set_state(mo, mi_missilestate(mo%typ))
          mo%flags = ior(mo%flags, mf_just_attacked)
          return
        end if
      end if
    end if
    if (netgame .and. mo%threshold == 0) then
      if (.not. check_sight(mo, mo%target)) then
        if (look_for_players(mo, .true.)) return
      end if
    end if
    mo%movecount = mo%movecount - 1
    if (mo%movecount < 0) then
      call new_chase_dir(mo)
    else if (.not. p_move(mo)) then
      call new_chase_dir(mo)
    end if
    if (mi_activesound(mo%typ) /= 0) then
      if (p_random() < 3) call s_start_mobj(mo, mi_activesound(mo%typ))
    end if
  end subroutine

  subroutine face_target(mo)
    type(mobj), pointer, intent(in) :: mo
    if (.not. associated(mo%target)) return
    mo%flags = iand(mo%flags, not(mf_ambush))
    mo%angle = point_to_angle2(mo%x, mo%y, mo%target%x, mo%target%y)
    if (iand(mo%target%flags, mf_shadowed) /= 0) mo%angle = mo%angle + shiftl(p_subrandom(), 21)
  end subroutine

  recursive subroutine monster_bullets(mo, n, sfx, soundlast)
    type(mobj), pointer, intent(in) :: mo
    integer, intent(in) :: n, sfx
    logical, intent(in) :: soundlast
    integer :: i, bang, ang, slope, damage
    if (.not. associated(mo%target)) return
    if (.not. soundlast) call s_start_mobj(mo, sfx)
    call face_target(mo)
    bang = mo%angle
    slope = aim_line_attack(mo, bang, missilerange)
    if (soundlast) call s_start_mobj(mo, sfx)
    do i = 1, n
      ang = bang + shiftl(p_subrandom(), 20)
      damage = (mod(p_random(), 5) + 1)*3
      call line_attack(mo, ang, missilerange, slope, damage)
    end do
  end subroutine

  recursive subroutine keep_firing(mo, limit)
    type(mobj), pointer, intent(in) :: mo
    integer, intent(in) :: limit
    logical :: quit
    call face_target(mo)
    if (p_random() < limit) return
    quit = .true.
    if (associated(mo%target)) then
      if (mo%target%health > 0) quit = .not. check_sight(mo, mo%target)
    end if
    if (quit) call set_state(mo, mi_seestate(mo%typ))
  end subroutine

  ! Strike if near enough, else launch a missile (missile < 0: none)
  recursive subroutine melee_or_missile(mo, sides, mult, sfx, missile, face)
    type(mobj), pointer, intent(in) :: mo
    integer, intent(in) :: sides, mult, sfx, missile
    logical, intent(in) :: face
    type(mobj), pointer :: m
    integer :: damage
    if (.not. associated(mo%target)) return
    if (face) call face_target(mo)
    if (check_melee_range(mo)) then
      if (sfx /= 0 .and. sfx /= sfx_skepch) call s_start_mobj(mo, sfx)
      damage = (mod(p_random(), sides) + 1)*mult
      if (sfx == sfx_skepch) call s_start_mobj(mo, sfx)
      call damage_mobj(mo%target, mo, mo, damage)
      return
    end if
    if (missile >= 0) m => spawn_missile(mo, mo%target, missile)
  end subroutine

  recursive subroutine a_do_homing(mo)
    type(mobj), pointer, intent(in) :: mo
    type(mobj), pointer :: dest, th
    integer :: exact, dist, slope
    integer, parameter :: turn = int(z'0C000000')
    if (iand(gametic, 3) /= 0) return
    call spawn_puff(mo%x, mo%y, mo%z)
    th => spawn_mobj(mo%x - mo%momx, mo%y - mo%momy, mo%z, mt_smoke)
    th%momz = fracunit
    th%tics = max(1, th%tics - iand(p_random(), 3))
    dest => mo%tracer
    if (.not. associated(dest)) return
    if (dest%health <= 0) return
    exact = point_to_angle2(mo%x, mo%y, dest%x, dest%y)
    if (exact /= mo%angle) then
      if (bgt(exact - mo%angle, ang180)) then
        mo%angle = mo%angle - turn
        if (blt(exact - mo%angle, ang180)) mo%angle = exact
      else
        mo%angle = mo%angle + turn
        if (bgt(exact - mo%angle, ang180)) mo%angle = exact
      end if
    end if
    mo%momx = fmul(mi_speed(mo%typ), acos32(mo%angle))
    mo%momy = fmul(mi_speed(mo%typ), asin32(mo%angle))
    dist = approx_distance(dest%x - mo%x, dest%y - mo%y) / mi_speed(mo%typ)
    if (dist < 1) dist = 1
    slope = (dest%z + 40*fracunit - mo%z) / dist
    if (slope < mo%momz) then
      mo%momz = mo%momz - fracunit/8
    else
      mo%momz = mo%momz + fracunit/8
    end if
  end subroutine

  recursive subroutine turned_fatshot(mo, da)
    type(mobj), pointer, intent(in) :: mo
    integer, intent(in) :: da
    type(mobj), pointer :: m
    m => spawn_missile(mo, mo%target, mt_mancubus_shot)
    if (da == 0) return
    m%angle = m%angle + da
    m%momx = fmul(mi_speed(m%typ), acos32(m%angle))
    m%momy = fmul(mi_speed(m%typ), asin32(m%angle))
  end subroutine

  subroutine fire_follows(mo)
    type(mobj), pointer, intent(in) :: mo
    type(mobj), pointer :: dest, t
    integer :: an
    dest => mo%tracer
    if (.not. associated(dest)) return
    t => mo%target
    if (.not. associated(t)) t => nobody
    if (.not. check_sight(t, dest)) return
    an = dest%angle
    call unset_thing_position(mo)
    mo%x = dest%x + fmul(24*fracunit, acos32(an))
    mo%y = dest%y + fmul(24*fracunit, asin32(an))
    mo%z = dest%z
    call set_thing_position(mo)
  end subroutine

  recursive subroutine a_do_vile_chase(mo)
    type(mobj), pointer, intent(in) :: mo
    type(mobj), pointer :: m, temp
    integer :: tx, ty, xl, xh, yl, yh, bx, by, maxdist
    logical :: fits
    if (mo%movedir /= 8) then
      tx = mo%x + mi_speed(mo%typ)*xspeed(mo%movedir)
      ty = mo%y + mi_speed(mo%typ)*yspeed(mo%movedir)
      xl = shifta(tx - bmaporgx - maxradius*2, 23)
      xh = shifta(tx - bmaporgx + maxradius*2, 23)
      yl = shifta(ty - bmaporgy - maxradius*2, 23)
      yh = shifta(ty - bmaporgy + maxradius*2, 23)
      do bx = xl, xh
        do by = yl, yh
          m => cell_things(bx, by)
          do while (associated(m))
            if (iand(m%flags, mf_corpse) /= 0 .and. m%tics == -1 .and. mi_raisestate(m%typ) /= 0) then
              maxdist = mi_radius(m%typ) + mi_radius(mt_arch_vile)
              if (iabs(m%x - tx) <= maxdist .and. iabs(m%y - ty) <= maxdist) then
                m%momx = 0; m%momy = 0
                m%height = shiftl(m%height, 2)
                fits = check_position(m, m%x, m%y)
                m%height = shifta(m%height, 2)
                if (fits) then
                  temp => mo%target
                  mo%target => m
                  call face_target(mo)
                  mo%target => temp
                  call set_state(mo, s_vile_heal1)
                  call s_start_mobj(m, sfx_slop)
                  call set_state(m, mi_raisestate(m%typ))
                  m%height = shiftl(m%height, 2)
                  m%flags = mi_flags(m%typ)
                  m%health = mi_spawnhealth(m%typ)
                  nullify (m%target)
                  return
                end if
              end if
            end if
            m => m%bnext
          end do
        end do
      end do
    end if
    call a_do_chase(mo)
  end subroutine

  recursive subroutine a_do_vile_attack(mo)
    type(mobj), pointer, intent(in) :: mo
    type(mobj), pointer :: fire
    if (.not. associated(mo%target)) return
    call face_target(mo)
    if (.not. check_sight(mo, mo%target)) return
    call s_start_mobj(mo, sfx_barexp)
    call damage_mobj(mo%target, mo, mo, 20)
    mo%target%momz = 1000*fracunit / mi_mass(mo%target%typ)
    fire => mo%tracer
    if (.not. associated(fire)) return
    fire%x = mo%target%x - fmul(24*fracunit, acos32(mo%angle))
    fire%y = mo%target%y - fmul(24*fracunit, asin32(mo%angle))
    call radius_attack(fire, mo, 70)
  end subroutine

  recursive subroutine skull_attack(mo)
    type(mobj), pointer, intent(in) :: mo
    integer :: dist
    if (.not. associated(mo%target)) return
    mo%flags = ior(mo%flags, mf_charging)
    if (mi_attacksound(mo%typ) /= 0) call s_start_mobj(mo, mi_attacksound(mo%typ))
    call face_target(mo)
    mo%momx = fmul(20*fracunit, acos32(mo%angle))
    mo%momy = fmul(20*fracunit, asin32(mo%angle))
    dist = approx_distance(mo%target%x - mo%x, mo%target%y - mo%y) / (20*fracunit)
    if (dist < 1) dist = 1
    mo%momz = (mo%target%z + shifta(mo%target%height, 1) - mo%z) / dist
  end subroutine

  recursive subroutine spit_skull(mo, angle)
    type(mobj), pointer, intent(in) :: mo
    integer, intent(in) :: angle
    type(mobj), pointer :: t, m
    integer :: n, prestep
    n = 0
    t => thinkhead%next
    do while (.not. associated(t, thinkhead))
      if (t%kind == k_mobj .and. .not. t%removed .and. t%typ == mt_lost_soul) n = n + 1
      t => t%next
    end do
    if (n > 20) return
    prestep = 4*fracunit + 3*(mi_radius(mo%typ) + mi_radius(mt_lost_soul))/2
    m => spawn_mobj(mo%x + fmul(prestep, acos32(angle)), mo%y + fmul(prestep, asin32(angle)), mo%z + 8*fracunit, mt_lost_soul)
    if (.not. try_move(m, m%x, m%y)) then
      call damage_mobj(m, mo, mo, 10000)
      return
    end if
    m%target => mo%target
    call skull_attack(m)
  end subroutine

  ! No other living object of this type?
  logical function last_of_type(mo)
    type(mobj), pointer, intent(in) :: mo
    type(mobj), pointer :: t
    last_of_type = .false.
    t => thinkhead%next
    do while (.not. associated(t, thinkhead))
      if (t%kind == k_mobj .and. .not. t%removed) then
        if (t%typ == mo%typ .and. .not. associated(t, mo) .and. t%health > 0) return
      end if
      t => t%next
    end do
    last_of_type = .true.
  end function

  subroutine a_do_boss_death(mo)
    type(mobj), pointer, intent(in) :: mo
    logical :: counts, alive, dummy
    integer :: i, ep
    ep = gameepisode
    if (isdoom2()) then
      counts = gamemap == 7 .and. (mo%typ == mt_mancubus .or. mo%typ == mt_arachnotron)
    else if (version < v_ultimate) then
      counts = gamemap == 8 .and. (mo%typ /= mt_baron .or. ep == 1)
    else
      select case (ep)
      case (1); counts = gamemap == 8 .and. mo%typ == mt_baron
      case (2); counts = gamemap == 8 .and. mo%typ == mt_cyberdemon
      case (3); counts = gamemap == 8 .and. mo%typ == mt_spider_mastermind
      case (4); counts = (gamemap == 6 .and. mo%typ == mt_cyberdemon) .or. (gamemap == 8 .and. mo%typ == mt_spider_mastermind)
      case default; counts = gamemap == 8
      end select
    end if
    if (.not. counts) return
    alive = .false.
    do i = 0, 3
      if (playeringame(i) .and. players(i)%health > 0) alive = .true.
    end do
    if (.not. alive) return
    if (.not. last_of_type(mo)) return
    if (isdoom2()) then
      if (mo%typ == mt_mancubus) dummy = ev_do_floor(-1, 666, 1)
      if (mo%typ == mt_arachnotron) dummy = ev_do_floor(-1, 667, 5)
      return
    end if
    select case (ep)
    case (1)
      dummy = ev_do_floor(-1, 666, 1)
      return
    case (4)
      if (gamemap == 6) then
        dummy = ev_do_door(666, 6)
        return
      else if (gamemap == 8) then
        dummy = ev_do_floor(-1, 666, 1)
        return
      end if
    end select
    call exit_level(.false.)
  end subroutine

  subroutine brain_explosion(x, y)
    integer, intent(in) :: x, y
    type(mobj), pointer :: th
    integer :: z
    z = 128 + p_random()*2*fracunit
    th => spawn_mobj(x, y, z, mt_rocket)
    th%momz = p_random()*512
    call set_state(th, s_brainexplode1)
    th%tics = max(1, th%tics - iand(p_random(), 7))
  end subroutine

  recursive subroutine a_do_spit(mo)
    type(mobj), pointer, intent(in) :: mo
    type(mobj), pointer :: targ, m
    integer :: t
    braineasy = ieor(braineasy, 1)
    if (gameskill <= 1 .and. braineasy == 0) return
    if (numbraintargets == 0) return
    targ => braintargets(braintargeton)%p
    braintargeton = mod(braintargeton + 1, numbraintargets)
    m => spawn_missile(mo, targ, mt_spawn_cube)
    m%target => targ
    t = 0
    if (m%momy /= 0) t = (targ%y - mo%y) / m%momy
    if (st_tics(m%state) /= 0) t = t / st_tics(m%state)
    m%reactiontime = t
    call s_start_none(sfx_bospit)
  end subroutine

  recursive subroutine a_do_cube_fly(mo)
    type(mobj), pointer, intent(in) :: mo
    type(mobj), pointer :: targ, f, m
    integer :: r, typ
    logical :: dummy
    mo%reactiontime = mo%reactiontime - 1
    if (mo%reactiontime /= 0) return
    targ => mo%target
    if (.not. associated(targ)) targ => nobody
    f => spawn_mobj(targ%x, targ%y, targ%z, mt_spawn_fire)
    call s_start_mobj(f, sfx_telept)
    r = p_random()
    if (r < 50) then
      typ = mt_imp
    else if (r < 90) then
      typ = mt_demon
    else if (r < 120) then
      typ = mt_spectre
    else if (r < 130) then
      typ = mt_pain_elemental
    else if (r < 160) then
      typ = mt_cacodemon
    else if (r < 162) then
      typ = mt_arch_vile
    else if (r < 172) then
      typ = mt_revenant
    else if (r < 192) then
      typ = mt_arachnotron
    else if (r < 222) then
      typ = mt_mancubus
    else if (r < 246) then
      typ = mt_hell_knight
    else
      typ = mt_baron
    end if
    m => spawn_mobj(targ%x, targ%y, targ%z, typ)
    if (look_for_players(m, .true.)) call set_state(m, mi_seestate(typ))
    dummy = teleport_move(m, m%x, m%y)
    call remove_mobj(mo)
  end subroutine

  recursive subroutine a_do_bfg_rays(mo)
    type(mobj), pointer, intent(in) :: mo
    type(mobj), pointer :: src, m, lt
    integer :: i, j, an, damage, dummy
    do i = 0, 39
      an = mo%angle - ang90/2 + (ang90/40)*i
      src => mo%target
      dummy = aim_line_attack(src, an, 16*64*fracunit)
      if (.not. associated(linetarget)) cycle
      lt => linetarget
      m => spawn_mobj(lt%x, lt%y, lt%z + shifta(lt%height, 2), mt_bfg_hit)
      damage = 0
      do j = 1, 15
        damage = damage + iand(p_random(), 7) + 1
      end do
      call damage_mobj(lt, src, src, damage)
    end do
  end subroutine

  recursive subroutine mobj_action(mo, a)
    type(mobj), pointer, intent(in) :: mo
    integer, intent(in) :: a
    type(mobj), pointer :: m, t
    integer :: s, x
    integer, parameter :: swing = ang90/8
    logical :: dummy
    select case (a)
    case (a_look_for_a_target); call a_do_look(mo)
    case (a_chase); call a_do_chase(mo)
    case (a_chase_with_hoof_step)
      call s_start_mobj(mo, sfx_hoof)
      call a_do_chase(mo)
    case (a_chase_with_metal_step)
      call s_start_mobj(mo, sfx_metal)
      call a_do_chase(mo)
    case (a_chase_with_arachnotron_step)
      call s_start_mobj(mo, sfx_bspwlk)
      call a_do_chase(mo)
    case (a_face_target); call face_target(mo)
    case (a_zombieman_shot); call monster_bullets(mo, 1, sfx_pistol, .true.)
    case (a_shotgun_guy_shot); call monster_bullets(mo, 3, sfx_shotgn, .false.)
    case (a_chaingunner_shot); call monster_bullets(mo, 1, sfx_shotgn, .false.)
    case (a_chaingunner_keeps_firing); call keep_firing(mo, 40)
    case (a_mastermind_keeps_firing); call keep_firing(mo, 10)
    case (a_imp_attack); call melee_or_missile(mo, 8, 3, sfx_claw, mt_imp_shot, .true.)
    case (a_demon_bite); call melee_or_missile(mo, 10, 4, 0, -1, .true.)
    case (a_cacodemon_attack); call melee_or_missile(mo, 6, 10, 0, mt_cacodemon_shot, .true.)
    case (a_baron_attack); call melee_or_missile(mo, 8, 10, sfx_claw, mt_baron_shot, .false.)
    case (a_revenant_punch); call melee_or_missile(mo, 10, 6, sfx_skepch, -1, .true.)
    case (a_revenant_swing)
      if (.not. associated(mo%target)) return
      call face_target(mo)
      call s_start_mobj(mo, sfx_skeswg)
    case (a_cyberdemon_rocket)
      if (.not. associated(mo%target)) return
      call face_target(mo)
      m => spawn_missile(mo, mo%target, mt_rocket)
    case (a_arachnotron_shot)
      if (.not. associated(mo%target)) return
      call face_target(mo)
      m => spawn_missile(mo, mo%target, mt_arachnotron_shot)
    case (a_revenant_launch)
      if (.not. associated(mo%target)) return
      call face_target(mo)
      mo%z = mo%z + 16*fracunit
      m => spawn_missile(mo, mo%target, mt_revenant_missile)
      mo%z = mo%z - 16*fracunit
      m%x = m%x + m%momx
      m%y = m%y + m%momy
      m%tracer => mo%target
    case (a_homing); call a_do_homing(mo)
    case (a_mancubus_ready)
      call face_target(mo)
      call s_start_mobj(mo, sfx_manatk)
    case (a_mancubus_volley_1)
      call face_target(mo)
      mo%angle = mo%angle + swing
      call turned_fatshot(mo, 0)
      call turned_fatshot(mo, swing)
    case (a_mancubus_volley_2)
      call face_target(mo)
      mo%angle = mo%angle - swing
      call turned_fatshot(mo, 0)
      call turned_fatshot(mo, -swing*2)
    case (a_mancubus_volley_3)
      call face_target(mo)
      call turned_fatshot(mo, -swing/2)
      call turned_fatshot(mo, swing/2)
    case (a_arch_vile_chase); call a_do_vile_chase(mo)
    case (a_arch_vile_start); call s_start_mobj(mo, sfx_vilatk)
    case (a_arch_vile_mark)
      if (.not. associated(mo%target)) return
      call face_target(mo)
      m => spawn_mobj(mo%target%x, mo%target%x, mo%target%z, mt_arch_vile_fire)
      mo%tracer => m
      m%target => mo
      m%tracer => mo%target
      call fire_follows(m)
    case (a_arch_vile_blast); call a_do_vile_attack(mo)
    case (a_fire_starts)
      call s_start_mobj(mo, sfx_flamst)
      call fire_follows(mo)
    case (a_fire_follows); call fire_follows(mo)
    case (a_fire_follows_with_crackle)
      call s_start_mobj(mo, sfx_flame)
      call fire_follows(mo)
    case (a_lost_soul_charge); call skull_attack(mo)
    case (a_pain_elemental_attack)
      if (.not. associated(mo%target)) return
      call face_target(mo)
      call spit_skull(mo, mo%angle)
    case (a_pain_elemental_death)
      mo%flags = iand(mo%flags, not(mf_solid))
      call spit_skull(mo, mo%angle + ang90)
      call spit_skull(mo, mo%angle + ang180)
      call spit_skull(mo, mo%angle + ang270)
    case (a_pain_sound)
      if (mi_painsound(mo%typ) /= 0) call s_start_mobj(mo, mi_painsound(mo%typ))
    case (a_become_passable); mo%flags = iand(mo%flags, not(mf_solid))
    case (a_death_cry)
      s = mi_deathsound(mo%typ)
      if (s == 0) return
      if (s >= sfx_podth1 .and. s <= sfx_podth3) then
        s = sfx_podth1 + mod(p_random(), 3)
      else if (s == sfx_bgdth1 .or. s == sfx_bgdth2) then
        s = sfx_bgdth1 + mod(p_random(), 2)
      end if
      if (mo%typ == mt_spider_mastermind .or. mo%typ == mt_cyberdemon) then
        call s_start_none(s)
      else
        call s_start_mobj(mo, s)
      end if
    case (a_gib_sound); call s_start_mobj(mo, sfx_slop)
    case (a_player_death_cry)
      s = sfx_pldeth
      if (isdoom2() .and. mo%health < -50) s = sfx_pdiehi
      call s_start_mobj(mo, s)
    case (a_explode); call radius_attack(mo, mo%target, 128)
    case (a_last_boss); call a_do_boss_death(mo)
    case (a_last_keen)
      mo%flags = iand(mo%flags, not(mf_solid))
      if (last_of_type(mo)) dummy = ev_do_door(666, 3)
    case (a_icon_wakes)
      numbraintargets = 0
      braintargeton = 0
      t => thinkhead%next
      do while (.not. associated(t, thinkhead))
        if (t%kind == k_mobj .and. .not. t%removed .and. t%typ == mt_cube_target .and. numbraintargets <= ubound(braintargets, 1)) then
          braintargets(numbraintargets)%p => t
          numbraintargets = numbraintargets + 1
        end if
        t => t%next
      end do
      call s_start_none(sfx_bossit)
    case (a_icon_pain); call s_start_none(sfx_bospn)
    case (a_icon_death_explosions)
      do x = mo%x - 196*fracunit, mo%x + 320*fracunit - 1, 8*fracunit
        call brain_explosion(x, mo%y - 320*fracunit)
      end do
      call s_start_none(sfx_bosdth)
    case (a_icon_explosion_again)
      x = mo%x + p_subrandom()*2048
      call brain_explosion(x, mo%y)
    case (a_icon_ends_level); call exit_level(.false.)
    case (a_spit_cube); call a_do_spit(mo)
    case (a_cube_flies); call a_do_cube_fly(mo)
    case (a_cube_flies_with_sound)
      call s_start_mobj(mo, sfx_boscub)
      call a_do_cube_fly(mo)
    case (a_bfg_rays); call a_do_bfg_rays(mo)
    end select
  end subroutine
