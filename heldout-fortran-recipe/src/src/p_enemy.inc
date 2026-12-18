  ! ---------------------------------------------------------------- monsters (chapter 06)
  subroutine mobj_action(code, a)
    integer, intent(in) :: code, a
    select case (code)
    case (AC_LOOK_FOR_A_TARGET); call a_look(a)
    case (AC_CHASE); call a_chase(a)
    case (AC_CHASE_WITH_HOOF_STEP); call s_start_sound(a, SFX_HOOF); call a_chase(a)
    case (AC_CHASE_WITH_METAL_STEP); call s_start_sound(a, SFX_METAL); call a_chase(a)
    case (AC_CHASE_WITH_ARACHNOTRON_STEP); call s_start_sound(a, SFX_BSPWLK); call a_chase(a)
    case (AC_FACE_TARGET); call a_face_target(a)
    case (AC_ZOMBIEMAN_SHOT); call a_pos_attack(a)
    case (AC_SHOTGUN_GUY_SHOT); call a_spos_attack(a)
    case (AC_CHAINGUNNER_SHOT); call a_cpos_attack(a)
    case (AC_CHAINGUNNER_KEEPS_FIRING); call a_refire_monster(a, 40)
    case (AC_MASTERMIND_KEEPS_FIRING); call a_refire_monster(a, 10)
    case (AC_IMP_ATTACK); call a_troop_attack(a)
    case (AC_DEMON_BITE); call a_sarg_attack(a)
    case (AC_CACODEMON_ATTACK); call a_head_attack(a)
    case (AC_BARON_ATTACK); call a_bruis_attack(a)
    case (AC_CYBERDEMON_ROCKET); call a_simple_missile(a, MT_ROCKET)
    case (AC_ARACHNOTRON_SHOT); call a_simple_missile(a, MT_ARACHNOTRON_SHOT)
    case (AC_REVENANT_SWING)
      if (mo(a)%target == 0) return
      call a_face_target(a)
      call s_start_sound(a, SFX_SKESWG)
    case (AC_REVENANT_PUNCH); call a_skel_fist(a)
    case (AC_REVENANT_LAUNCH); call a_skel_missile(a)
    case (AC_HOMING); call a_tracer(a)
    case (AC_MANCUBUS_READY)
      call a_face_target(a)
      call s_start_sound(a, SFX_MANATK)
    case (AC_MANCUBUS_VOLLEY_1); call a_fat_attack(a, 1)
    case (AC_MANCUBUS_VOLLEY_2); call a_fat_attack(a, 2)
    case (AC_MANCUBUS_VOLLEY_3); call a_fat_attack(a, 3)
    case (AC_ARCH_VILE_CHASE); call a_vile_chase(a)
    case (AC_ARCH_VILE_START); call s_start_sound(a, SFX_VILATK)
    case (AC_ARCH_VILE_MARK); call a_vile_target(a)
    case (AC_ARCH_VILE_BLAST); call a_vile_attack(a)
    case (AC_FIRE_FOLLOWS); call a_fire(a)
    case (AC_FIRE_FOLLOWS_WITH_CRACKLE); call s_start_sound(a, SFX_FLAME); call a_fire(a)
    case (AC_FIRE_STARTS); call s_start_sound(a, SFX_FLAMST); call a_fire(a)
    case (AC_LOST_SOUL_CHARGE); call a_skull_attack(a)
    case (AC_PAIN_ELEMENTAL_ATTACK)
      if (mo(a)%target == 0) return
      call a_face_target(a)
      call a_pain_shoot_skull(a, mo(a)%angle)
    case (AC_PAIN_ELEMENTAL_DEATH)
      mo(a)%flags = iand(mo(a)%flags, not(MF_SOLID))
      call a_pain_shoot_skull(a, mo(a)%angle + ANG90)
      call a_pain_shoot_skull(a, mo(a)%angle + ANG180)
      call a_pain_shoot_skull(a, mo(a)%angle + ANG270)
    case (AC_PAIN_SOUND)
      if (mi_painsound(mo(a)%type) /= 0) call s_start_sound(a, mi_painsound(mo(a)%type))
    case (AC_BECOME_PASSABLE); mo(a)%flags = iand(mo(a)%flags, not(MF_SOLID))
    case (AC_DEATH_CRY); call a_scream(a)
    case (AC_GIB_SOUND); call s_start_sound(a, SFX_SLOP)
    case (AC_PLAYER_DEATH_CRY)
      if (is_doom2 .and. mo(a)%health < -50) then
        call s_start_sound(a, SFX_PDIEHI)
      else
        call s_start_sound(a, SFX_PLDETH)
      end if
    case (AC_EXPLODE); call radius_attack(a, mo(a)%target, 128)
    case (AC_LAST_BOSS); call a_boss_death(a)
    case (AC_LAST_KEEN); call a_keen_die(a)
    case (AC_ICON_WAKES); call a_brain_awake(a)
    case (AC_ICON_PAIN); call s_start_sound(0, SFX_BOSPN)
    case (AC_ICON_DEATH_EXPLOSIONS); call a_brain_scream(a)
    case (AC_ICON_ENDS_LEVEL); call exit_level()
    case (AC_ICON_EXPLOSION_AGAIN); call a_brain_explode(a)
    case (AC_SPIT_CUBE); call a_brain_spit(a)
    case (AC_CUBE_FLIES); call a_spawn_fly(a)
    case (AC_CUBE_FLIES_WITH_SOUND); call s_start_sound(a, SFX_BOSCUB); call a_spawn_fly(a)
    case (AC_BFG_RAYS); call a_bfg_spray(a)
    case default
      ! weapon actions on objects do nothing
    end select
  end subroutine

  ! ---- noise
  recursive subroutine recursive_sound(sec, soundblocks)
    integer, intent(in) :: sec, soundblocks
    integer :: i, chk, other, f, b
    integer(int32) :: otop, obot
    if (sectors(sec)%validcount == validcount .and. sectors(sec)%soundtraversed <= soundblocks + 1) return
    sectors(sec)%validcount = validcount
    sectors(sec)%soundtraversed = soundblocks + 1
    sectors(sec)%soundtarget = soundtarget
    do i = 0, sectors(sec)%linecount - 1
      chk = linebuffer(sectors(sec)%lines + i)
      if (iand(lines(chk)%flags, 4) == 0) cycle
      if (lines(chk)%sidenum(2) == -1) cycle
      f = lines(chk)%frontsector; b = lines(chk)%backsector
      otop = min(sectors(f)%ceilingheight, sectors(b)%ceilingheight)
      obot = max(sectors(f)%floorheight, sectors(b)%floorheight)
      if (otop - obot <= 0) cycle
      if (sides(lines(chk)%sidenum(1))%sector == sec) then
        other = sides(lines(chk)%sidenum(2))%sector
      else
        other = sides(lines(chk)%sidenum(1))%sector
      end if
      if (iand(lines(chk)%flags, 64) /= 0) then
        if (soundblocks == 0) call recursive_sound(other, 1)
      else
        call recursive_sound(other, soundblocks)
      end if
    end do
  end subroutine

  subroutine noise_alert(target, emitter)
    integer, intent(in) :: target, emitter
    soundtarget = target
    validcount = validcount + 1
    call recursive_sound(mobj_sector(emitter), 0)
  end subroutine

  logical function check_melee_range(a)
    integer, intent(in) :: a
    integer :: pl
    integer(int32) :: dist
    check_melee_range = .false.
    if (mo(a)%target == 0) return
    pl = mo(a)%target
    dist = approx_distance(mo(pl)%x - mo(a)%x, mo(pl)%y - mo(a)%y)
    if (dist >= MELEERANGE - 20*FRACUNIT + mi_radius(mo(pl)%type)) return
    if (.not. check_sight(a, mo(a)%target)) return
    check_melee_range = .true.
  end function

  logical function check_missile_range(a)
    integer, intent(in) :: a
    integer(int32) :: dist
    check_missile_range = .false.
    if (.not. check_sight(a, mo(a)%target)) return
    if (iand(mo(a)%flags, MF_JUST_HURT) /= 0) then
      mo(a)%flags = iand(mo(a)%flags, not(MF_JUST_HURT))
      check_missile_range = .true.
      return
    end if
    if (mo(a)%reactiontime /= 0) return
    dist = approx_distance(mo(a)%x - mo(mo(a)%target)%x, mo(a)%y - mo(mo(a)%target)%y) - 64*FRACUNIT
    if (mi_meleestate(mo(a)%type) == 0) dist = dist - 128*FRACUNIT
    dist = shifta(dist, 16)
    if (mo(a)%type == MT_ARCH_VILE) then
      if (dist > 14*64) return
    end if
    if (mo(a)%type == MT_REVENANT) then
      if (dist < 196) return
      dist = shifta(dist, 1)
    end if
    if (mo(a)%type == MT_CYBERDEMON .or. mo(a)%type == MT_SPIDER_MASTERMIND .or. mo(a)%type == MT_LOST_SOUL) &
      dist = shifta(dist, 1)
    if (dist > 200) dist = 200
    if (mo(a)%type == MT_CYBERDEMON .and. dist > 160) dist = 160
    if (p_random() < dist) return
    check_missile_range = .true.
  end function

  logical function p_move(a)
    integer, intent(in) :: a
    integer(int32) :: tryx, tryy
    integer :: ld
    logical :: good
    integer(int32), parameter :: XSPEED(0:7) = [65536, 47000, 0, -47000, -65536, -47000, 0, 47000]
    integer(int32), parameter :: YSPEED(0:7) = [0, 47000, 65536, 47000, 0, -47000, -65536, -47000]
    p_move = .false.
    if (mo(a)%movedir == 8) return
    if (mo(a)%movedir < 0 .or. mo(a)%movedir >= 8) call fatal('Weird actor->movedir!')
    tryx = mo(a)%x + mi_speed(mo(a)%type) * XSPEED(mo(a)%movedir)
    tryy = mo(a)%y + mi_speed(mo(a)%type) * YSPEED(mo(a)%movedir)
    if (.not. try_move(a, tryx, tryy)) then
      if (iand(mo(a)%flags, MF_FLOATS) /= 0 .and. floatok) then
        if (mo(a)%z < tmfloorz) then
          mo(a)%z = mo(a)%z + FLOATSPEED
        else
          mo(a)%z = mo(a)%z - FLOATSPEED
        end if
        mo(a)%flags = ior(mo(a)%flags, MF_ADJUSTING_HEIGHT)
        p_move = .true.
        return
      end if
      if (numspechit == 0) return
      mo(a)%movedir = 8
      good = .false.
      do
        numspechit = numspechit - 1
        if (numspechit < 0) exit
        ld = spechit(numspechit + 1)
        if (use_special_line(a, ld, 0)) good = .true.
      end do
      p_move = good
      return
    else
      mo(a)%flags = iand(mo(a)%flags, not(MF_ADJUSTING_HEIGHT))
    end if
    if (iand(mo(a)%flags, MF_FLOATS) == 0) mo(a)%z = mo(a)%floorz
    p_move = .true.
  end function

  logical function try_walk(a)
    integer, intent(in) :: a
    try_walk = .false.
    if (.not. p_move(a)) return
    mo(a)%movecount = iand(p_random(), 15)
    try_walk = .true.
  end function

  subroutine new_chase_dir(a)
    integer, intent(in) :: a
    integer :: olddir, turnaround, d1, d2, tdir, tg, k
    integer(int32) :: deltax, deltay
    integer, parameter :: OPPOSITE(0:8) = [4, 5, 6, 7, 0, 1, 2, 3, 8]
    integer, parameter :: DIAGS(0:3) = [3, 1, 5, 7]
    tg = mo(a)%target
    if (tg == 0) call fatal('P_NewChaseDir: called with no target')
    olddir = mo(a)%movedir
    turnaround = OPPOSITE(olddir)
    deltax = mo(tg)%x - mo(a)%x
    deltay = mo(tg)%y - mo(a)%y
    if (deltax > 10*FRACUNIT) then
      d1 = 0
    else if (deltax < -10*FRACUNIT) then
      d1 = 4
    else
      d1 = 8
    end if
    if (deltay < -10*FRACUNIT) then
      d2 = 6
    else if (deltay > 10*FRACUNIT) then
      d2 = 2
    else
      d2 = 8
    end if
    if (d1 /= 8 .and. d2 /= 8) then
      k = 0
      if (deltay < 0) k = 2
      if (deltax > 0) k = k + 1
      mo(a)%movedir = DIAGS(k)
      if (mo(a)%movedir /= turnaround) then
        if (try_walk(a)) return
      end if
    end if
    if (p_random() > 200 .or. iabs32(deltay) > iabs32(deltax)) then
      tdir = d1; d1 = d2; d2 = tdir
    end if
    if (d1 == turnaround) d1 = 8
    if (d2 == turnaround) d2 = 8
    if (d1 /= 8) then
      mo(a)%movedir = d1
      if (try_walk(a)) return
    end if
    if (d2 /= 8) then
      mo(a)%movedir = d2
      if (try_walk(a)) return
    end if
    if (olddir /= 8) then
      mo(a)%movedir = olddir
      if (try_walk(a)) return
    end if
    if (iand(p_random(), 1) /= 0) then
      do tdir = 0, 7
        if (tdir /= turnaround) then
          mo(a)%movedir = tdir
          if (try_walk(a)) return
        end if
      end do
    else
      do tdir = 7, 0, -1
        if (tdir /= turnaround) then
          mo(a)%movedir = tdir
          if (try_walk(a)) return
        end if
      end do
    end if
    if (turnaround /= 8) then
      mo(a)%movedir = turnaround
      if (try_walk(a)) return
    end if
    mo(a)%movedir = 8
  end subroutine

  logical function look_for_players(a, allaround)
    integer, intent(in) :: a
    logical, intent(in) :: allaround
    integer :: c, stop, pm
    integer(int32) :: an, dist
    c = 0
    stop = iand(mo(a)%lastlook - 1, 3)
    look_for_players = .false.
    do
      if (playeringame(mo(a)%lastlook)) then
        if (c == 2 .or. mo(a)%lastlook == stop) return
        c = c + 1
        pm = players(mo(a)%lastlook)%mo
        if (players(mo(a)%lastlook)%health > 0 .and. pm /= 0) then
          if (check_sight(a, pm)) then
            if (.not. allaround) then
              an = point_to_angle2(mo(a)%x, mo(a)%y, mo(pm)%x, mo(pm)%y) - mo(a)%angle
              if (ugt(an, ANG90) .and. ult(an, ANG270)) then
                dist = approx_distance(mo(pm)%x - mo(a)%x, mo(pm)%y - mo(a)%y)
                if (dist > MELEERANGE) goto 10
              end if
            end if
            mo(a)%target = pm
            look_for_players = .true.
            return
          end if
        end if
      end if
10    mo(a)%lastlook = iand(mo(a)%lastlook + 1, 3)
    end do
  end function

  subroutine a_look(a)
    integer, intent(in) :: a
    integer :: targ, snd
    logical :: see
    mo(a)%threshold = 0
    targ = sectors(mobj_sector(a))%soundtarget
    see = .false.
    if (targ /= 0) then
      if (iand(mo(targ)%flags, MF_SHOOTABLE) /= 0) then
        mo(a)%target = targ
        if (iand(mo(a)%flags, MF_AMBUSH) /= 0) then
          if (check_sight(a, mo(a)%target)) see = .true.
        else
          see = .true.
        end if
      end if
    end if
    if (.not. see) then
      if (.not. look_for_players(a, .false.)) return
    end if
    if (mi_seesound(mo(a)%type) /= 0) then
      select case (mi_seesound(mo(a)%type))
      case (SFX_POSIT1, SFX_POSIT2, SFX_POSIT3)
        snd = SFX_POSIT1 + mod(p_random(), 3)
      case (SFX_BGSIT1, SFX_BGSIT2)
        snd = SFX_BGSIT1 + mod(p_random(), 2)
      case default
        snd = mi_seesound(mo(a)%type)
      end select
      if (mo(a)%type == MT_SPIDER_MASTERMIND .or. mo(a)%type == MT_CYBERDEMON) then
        call s_start_sound(0, snd)
      else
        call s_start_sound(a, snd)
      end if
    end if
    call set_mobj_state_s(a, mi_seestate(mo(a)%type))
  end subroutine

  subroutine a_chase(a)
    integer, intent(in) :: a
    integer(int32) :: delta
    integer :: tg
    logical :: dummy
    if (mo(a)%reactiontime /= 0) mo(a)%reactiontime = mo(a)%reactiontime - 1
    if (mo(a)%threshold /= 0) then
      tg = mo(a)%target
      if (tg == 0) then
        mo(a)%threshold = 0
      else if (mo(tg)%health <= 0) then
        mo(a)%threshold = 0
      else
        mo(a)%threshold = mo(a)%threshold - 1
      end if
    end if
    if (mo(a)%movedir < 8) then
      mo(a)%angle = iand(mo(a)%angle, shiftl(7, 29))
      delta = mo(a)%angle - shiftl(mo(a)%movedir, 29)
      if (delta > 0) then
        mo(a)%angle = mo(a)%angle - ANG45
      else if (delta < 0) then
        mo(a)%angle = mo(a)%angle + ANG45
      end if
    end if
    tg = mo(a)%target
    dummy = .false.
    if (tg == 0) then
      dummy = .true.
    else if (iand(mo(tg)%flags, MF_SHOOTABLE) == 0) then
      dummy = .true.
    end if
    if (dummy) then
      if (look_for_players(a, .true.)) return
      call set_mobj_state_s(a, mi_spawnstate(mo(a)%type))
      return
    end if
    if (iand(mo(a)%flags, MF_JUST_ATTACKED) /= 0) then
      mo(a)%flags = iand(mo(a)%flags, not(MF_JUST_ATTACKED))
      if (gameskill /= 4 .and. .not. fastparm) call new_chase_dir(a)
      return
    end if
    if (mi_meleestate(mo(a)%type) /= 0) then
      if (check_melee_range(a)) then
        if (mi_attacksound(mo(a)%type) /= 0) call s_start_sound(a, mi_attacksound(mo(a)%type))
        call set_mobj_state_s(a, mi_meleestate(mo(a)%type))
        return
      end if
    end if
    if (mi_missilestate(mo(a)%type) /= 0) then
      if (.not. (gameskill < 4 .and. .not. fastparm .and. mo(a)%movecount /= 0)) then
        if (check_missile_range(a)) then
          call set_mobj_state_s(a, mi_missilestate(mo(a)%type))
          mo(a)%flags = ior(mo(a)%flags, MF_JUST_ATTACKED)
          return
        end if
      end if
    end if
    if (netgame .and. mo(a)%threshold == 0) then
      if (.not. check_sight(a, mo(a)%target)) then
        if (look_for_players(a, .true.)) return
      end if
    end if
    mo(a)%movecount = mo(a)%movecount - 1
    if (mo(a)%movecount < 0) then
      call new_chase_dir(a)
    else if (.not. p_move(a)) then
      call new_chase_dir(a)
    end if
    if (mi_activesound(mo(a)%type) /= 0) then
      if (p_random() < 3) call s_start_sound(a, mi_activesound(mo(a)%type))
    end if
  end subroutine

  subroutine a_face_target(a)
    integer, intent(in) :: a
    integer :: tg
    tg = mo(a)%target
    if (tg == 0) return
    mo(a)%flags = iand(mo(a)%flags, not(MF_AMBUSH))
    mo(a)%angle = point_to_angle2(mo(a)%x, mo(a)%y, mo(tg)%x, mo(tg)%y)
    if (iand(mo(tg)%flags, MF_SHADOWED) /= 0) mo(a)%angle = mo(a)%angle + p_spread(21)
  end subroutine

  subroutine a_pos_attack(a)
    integer, intent(in) :: a
    integer(int32) :: angle, slope
    integer :: damage
    if (mo(a)%target == 0) return
    call a_face_target(a)
    angle = mo(a)%angle
    slope = aim_line_attack(a, angle, MISSILERANGE)
    call s_start_sound(a, SFX_PISTOL)
    angle = angle + p_spread(20)
    damage = (mod(p_random(), 5) + 1) * 3
    call line_attack(a, angle, MISSILERANGE, slope, damage)
  end subroutine

  subroutine a_spos_attack(a)
    integer, intent(in) :: a
    integer(int32) :: angle, bangle, slope
    integer :: damage, i
    if (mo(a)%target == 0) return
    call s_start_sound(a, SFX_SHOTGN)
    call a_face_target(a)
    bangle = mo(a)%angle
    slope = aim_line_attack(a, bangle, MISSILERANGE)
    do i = 1, 3
      angle = bangle + p_spread(20)
      damage = (mod(p_random(), 5) + 1) * 3
      call line_attack(a, angle, MISSILERANGE, slope, damage)
    end do
  end subroutine

  subroutine a_cpos_attack(a)
    integer, intent(in) :: a
    integer(int32) :: angle, bangle, slope
    integer :: damage
    if (mo(a)%target == 0) return
    call s_start_sound(a, SFX_SHOTGN)
    call a_face_target(a)
    bangle = mo(a)%angle
    slope = aim_line_attack(a, bangle, MISSILERANGE)
    angle = bangle + p_spread(20)
    damage = (mod(p_random(), 5) + 1) * 3
    call line_attack(a, angle, MISSILERANGE, slope, damage)
  end subroutine

  subroutine a_refire_monster(a, chance)
    integer, intent(in) :: a, chance
    integer :: tg
    call a_face_target(a)
    if (p_random() < chance) return
    tg = mo(a)%target
    if (tg == 0) then
      call set_mobj_state_s(a, mi_seestate(mo(a)%type))
    else if (mo(tg)%health <= 0) then
      call set_mobj_state_s(a, mi_seestate(mo(a)%type))
    else if (.not. check_sight(a, tg)) then
      call set_mobj_state_s(a, mi_seestate(mo(a)%type))
    end if
  end subroutine

  subroutine a_simple_missile(a, type)
    integer, intent(in) :: a, type
    integer :: m
    if (mo(a)%target == 0) return
    call a_face_target(a)
    m = spawn_missile(a, mo(a)%target, type)
  end subroutine

  subroutine a_troop_attack(a)
    integer, intent(in) :: a
    integer :: damage, m
    if (mo(a)%target == 0) return
    call a_face_target(a)
    if (check_melee_range(a)) then
      call s_start_sound(a, SFX_CLAW)
      damage = (mod(p_random(), 8) + 1) * 3
      call damage_mobj(mo(a)%target, a, a, damage)
      return
    end if
    m = spawn_missile(a, mo(a)%target, MT_IMP_SHOT)
  end subroutine

  subroutine a_sarg_attack(a)
    integer, intent(in) :: a
    integer :: damage
    if (mo(a)%target == 0) return
    call a_face_target(a)
    if (check_melee_range(a)) then
      damage = (mod(p_random(), 10) + 1) * 4
      call damage_mobj(mo(a)%target, a, a, damage)
    end if
  end subroutine

  subroutine a_head_attack(a)
    integer, intent(in) :: a
    integer :: damage, m
    if (mo(a)%target == 0) return
    call a_face_target(a)
    if (check_melee_range(a)) then
      damage = (mod(p_random(), 6) + 1) * 10
      call damage_mobj(mo(a)%target, a, a, damage)
      return
    end if
    m = spawn_missile(a, mo(a)%target, MT_CACODEMON_SHOT)
  end subroutine

  subroutine a_bruis_attack(a)
    integer, intent(in) :: a
    integer :: damage, m
    if (mo(a)%target == 0) return
    if (check_melee_range(a)) then
      call s_start_sound(a, SFX_CLAW)
      damage = (mod(p_random(), 8) + 1) * 10
      call damage_mobj(mo(a)%target, a, a, damage)
      return
    end if
    m = spawn_missile(a, mo(a)%target, MT_BARON_SHOT)
  end subroutine

  subroutine a_skel_fist(a)
    integer, intent(in) :: a
    integer :: damage
    if (mo(a)%target == 0) return
    call a_face_target(a)
    if (check_melee_range(a)) then
      damage = (mod(p_random(), 10) + 1) * 6
      call s_start_sound(a, SFX_SKEPCH)
      call damage_mobj(mo(a)%target, a, a, damage)
    end if
  end subroutine

  subroutine a_skel_missile(a)
    integer, intent(in) :: a
    integer :: m
    if (mo(a)%target == 0) return
    call a_face_target(a)
    mo(a)%z = mo(a)%z + 16*FRACUNIT
    m = spawn_missile(a, mo(a)%target, MT_REVENANT_MISSILE)
    mo(a)%z = mo(a)%z - 16*FRACUNIT
    mo(m)%x = mo(m)%x + mo(m)%momx
    mo(m)%y = mo(m)%y + mo(m)%momy
    mo(m)%tracer = mo(a)%target
  end subroutine

  subroutine a_tracer(a)
    integer, intent(in) :: a
    integer :: th, dest
    integer(int32) :: exact, dist, slope
    if (iand(gametic, 3) /= 0) return
    call spawn_puff(mo(a)%x, mo(a)%y, mo(a)%z)
    th = spawn_mobj(mo(a)%x - mo(a)%momx, mo(a)%y - mo(a)%momy, mo(a)%z, MT_SMOKE)
    mo(th)%momz = FRACUNIT
    mo(th)%tics = mo(th)%tics - iand(p_random(), 3)
    if (mo(th)%tics < 1) mo(th)%tics = 1
    dest = mo(a)%tracer
    if (dest == 0) return
    if (mo(dest)%health <= 0) return
    exact = point_to_angle2(mo(a)%x, mo(a)%y, mo(dest)%x, mo(dest)%y)
    if (exact /= mo(a)%angle) then
      if (ugt(exact - mo(a)%angle, ANG180)) then
        mo(a)%angle = mo(a)%angle - int(z'0C000000', int32)
        if (ult(exact - mo(a)%angle, ANG180)) mo(a)%angle = exact
      else
        mo(a)%angle = mo(a)%angle + int(z'0C000000', int32)
        if (ugt(exact - mo(a)%angle, ANG180)) mo(a)%angle = exact
      end if
    end if
    exact = fineidx(mo(a)%angle)
    mo(a)%momx = fmul(mi_speed(mo(a)%type), finecosine(exact))
    mo(a)%momy = fmul(mi_speed(mo(a)%type), finesine(exact))
    dist = approx_distance(mo(dest)%x - mo(a)%x, mo(dest)%y - mo(a)%y)
    dist = dist / mi_speed(mo(a)%type)
    if (dist < 1) dist = 1
    slope = (mo(dest)%z + 40*FRACUNIT - mo(a)%z) / dist
    if (slope < mo(a)%momz) then
      mo(a)%momz = mo(a)%momz - FRACUNIT/8
    else
      mo(a)%momz = mo(a)%momz + FRACUNIT/8
    end if
  end subroutine

  subroutine a_fat_attack(a, volley)
    integer, intent(in) :: a, volley
    integer :: m, tg
    integer(int32), parameter :: FATSPREAD = int(z'08000000', int32)
    call a_face_target(a)
    tg = mo(a)%target
    select case (volley)
    case (1)
      mo(a)%angle = mo(a)%angle + FATSPREAD
      m = spawn_missile(a, tg, MT_MANCUBUS_SHOT)
      m = spawn_missile(a, tg, MT_MANCUBUS_SHOT)
      call turn_shot(m, FATSPREAD)
    case (2)
      mo(a)%angle = mo(a)%angle - FATSPREAD
      m = spawn_missile(a, tg, MT_MANCUBUS_SHOT)
      m = spawn_missile(a, tg, MT_MANCUBUS_SHOT)
      call turn_shot(m, -FATSPREAD * 2)
    case (3)
      m = spawn_missile(a, tg, MT_MANCUBUS_SHOT)
      call turn_shot(m, -FATSPREAD / 2)
      m = spawn_missile(a, tg, MT_MANCUBUS_SHOT)
      call turn_shot(m, FATSPREAD / 2)
    end select
  contains
    subroutine turn_shot(s, d)
      integer, intent(in) :: s
      integer(int32), intent(in) :: d
      mo(s)%angle = mo(s)%angle + d
      mo(s)%momx = fmul(mi_speed(mo(s)%type), finecosine(fineidx(mo(s)%angle)))
      mo(s)%momy = fmul(mi_speed(mo(s)%type), finesine(fineidx(mo(s)%angle)))
    end subroutine
  end subroutine

  logical function pit_vile_check(t)
    integer, intent(in) :: t
    integer(int32) :: maxdist
    logical :: chk
    pit_vile_check = .true.
    if (iand(mo(t)%flags, MF_CORPSE) == 0) return
    if (mo(t)%tics /= -1) return
    if (mi_raisestate(mo(t)%type) == 0) return
    maxdist = mi_radius(mo(t)%type) + mi_radius(MT_ARCH_VILE)
    if (iabs32(mo(t)%x - viletryx) > maxdist .or. iabs32(mo(t)%y - viletryy) > maxdist) return
    corpsehit = t
    mo(t)%momx = 0; mo(t)%momy = 0
    mo(t)%height = shiftl(mo(t)%height, 2)
    chk = check_position(t, mo(t)%x, mo(t)%y)
    mo(t)%height = shifta(mo(t)%height, 2)
    if (.not. chk) return
    pit_vile_check = .false.
  end function

  subroutine a_vile_chase(a)
    integer, intent(in) :: a
    integer :: xl, xh, yl, yh, bx, by, temp, ty
    integer(int32), parameter :: XSPEED(0:7) = [65536, 47000, 0, -47000, -65536, -47000, 0, 47000]
    integer(int32), parameter :: YSPEED(0:7) = [0, 47000, 65536, 47000, 0, -47000, -65536, -47000]
    if (mo(a)%movedir /= 8) then
      viletryx = mo(a)%x + mi_speed(mo(a)%type) * XSPEED(mo(a)%movedir)
      viletryy = mo(a)%y + mi_speed(mo(a)%type) * YSPEED(mo(a)%movedir)
      xl = shifta(viletryx - bmaporgx - MAXRADIUS*2, MAPBLOCKSHIFT)
      xh = shifta(viletryx - bmaporgx + MAXRADIUS*2, MAPBLOCKSHIFT)
      yl = shifta(viletryy - bmaporgy - MAXRADIUS*2, MAPBLOCKSHIFT)
      yh = shifta(viletryy - bmaporgy + MAXRADIUS*2, MAPBLOCKSHIFT)
      do bx = xl, xh
        do by = yl, yh
          if (.not. block_things_iterator(bx, by, CB_VILECHECK)) then
            temp = mo(a)%target
            mo(a)%target = corpsehit
            call a_face_target(a)
            mo(a)%target = temp
            call set_mobj_state_s(a, S_ARCH_VILE_HEAL_1)
            call s_start_sound(corpsehit, SFX_SLOP)
            ty = mo(corpsehit)%type
            call set_mobj_state_s(corpsehit, mi_raisestate(ty))
            mo(corpsehit)%height = shiftl(mo(corpsehit)%height, 2)
            mo(corpsehit)%flags = mi_flags(ty)
            mo(corpsehit)%health = mi_spawnhealth(ty)
            mo(corpsehit)%target = 0
            return
          end if
        end do
      end do
    end if
    call a_chase(a)
  end subroutine

  subroutine a_fire(a)
    integer, intent(in) :: a
    integer :: dest, tg, an
    dest = mo(a)%tracer
    if (dest == 0) return
    tg = mo(a)%target
    if (tg == 0) return
    if (.not. check_sight(tg, dest)) return
    an = fineidx(mo(dest)%angle)
    call unset_thing_position(a)
    mo(a)%x = mo(dest)%x + fmul(24*FRACUNIT, finecosine(an))
    mo(a)%y = mo(dest)%y + fmul(24*FRACUNIT, finesine(an))
    mo(a)%z = mo(dest)%z
    call set_thing_position(a)
  end subroutine

  subroutine a_vile_target(a)
    integer, intent(in) :: a
    integer :: fog, tg
    tg = mo(a)%target
    if (tg == 0) return
    call a_face_target(a)
    fog = spawn_mobj(mo(tg)%x, mo(tg)%x, mo(tg)%z, MT_ARCH_VILE_FIRE)
    mo(a)%tracer = fog
    mo(fog)%target = a
    mo(fog)%tracer = tg
    call a_fire(fog)
  end subroutine

  subroutine a_vile_attack(a)
    integer, intent(in) :: a
    integer :: tg, an, fire
    tg = mo(a)%target
    if (tg == 0) return
    call a_face_target(a)
    if (.not. check_sight(a, tg)) return
    call s_start_sound(a, SFX_BAREXP)
    call damage_mobj(tg, a, a, 20)
    mo(tg)%momz = (1000*FRACUNIT) / mi_mass(mo(tg)%type)
    an = fineidx(mo(a)%angle)
    fire = mo(a)%tracer
    if (fire == 0) return
    mo(fire)%x = mo(tg)%x - fmul(24*FRACUNIT, finecosine(an))
    mo(fire)%y = mo(tg)%y - fmul(24*FRACUNIT, finesine(an))
    call radius_attack(fire, a, 70)
  end subroutine

  subroutine a_skull_attack(a)
    integer, intent(in) :: a
    integer :: dest, an
    integer(int32) :: dist
    dest = mo(a)%target
    if (dest == 0) return
    mo(a)%flags = ior(mo(a)%flags, MF_CHARGING)
    call s_start_sound(a, mi_attacksound(mo(a)%type))
    call a_face_target(a)
    an = fineidx(mo(a)%angle)
    mo(a)%momx = fmul(20*FRACUNIT, finecosine(an))
    mo(a)%momy = fmul(20*FRACUNIT, finesine(an))
    dist = approx_distance(mo(dest)%x - mo(a)%x, mo(dest)%y - mo(a)%y)
    dist = dist / (20*FRACUNIT)
    if (dist < 1) dist = 1
    mo(a)%momz = (mo(dest)%z + shifta(mo(dest)%height, 1) - mo(a)%z) / dist
  end subroutine

  subroutine a_pain_shoot_skull(a, angle)
    integer, intent(in) :: a
    integer(int32), intent(in) :: angle
    integer :: count, n, an, nm
    integer(int32) :: prestep, x, y, z
    count = 0
    n = th_head
    do while (n /= 0)
      if (.not. th_removed(n) .and. th_kind(n) == TK_MOBJ) then
        if (mo(th_ref(n))%type == MT_LOST_SOUL) count = count + 1
      end if
      n = th_next(n)
    end do
    if (count > 20) return
    an = fineidx(angle)
    prestep = 4*FRACUNIT + 3 * (mi_radius(mo(a)%type) + mi_radius(MT_LOST_SOUL)) / 2
    x = mo(a)%x + fmul(prestep, finecosine(an))
    y = mo(a)%y + fmul(prestep, finesine(an))
    z = mo(a)%z + 8*FRACUNIT
    nm = spawn_mobj(x, y, z, MT_LOST_SOUL)
    if (.not. try_move(nm, mo(nm)%x, mo(nm)%y)) then
      call damage_mobj(nm, a, a, 10000)
      return
    end if
    mo(nm)%target = mo(a)%target
    call a_skull_attack(nm)
  end subroutine

  subroutine a_scream(a)
    integer, intent(in) :: a
    integer :: snd
    select case (mi_deathsound(mo(a)%type))
    case (0)
      return
    case (SFX_PODTH1, SFX_PODTH2, SFX_PODTH3)
      snd = SFX_PODTH1 + mod(p_random(), 3)
    case (SFX_BGDTH1, SFX_BGDTH2)
      snd = SFX_BGDTH1 + mod(p_random(), 2)
    case default
      snd = mi_deathsound(mo(a)%type)
    end select
    if (mo(a)%type == MT_SPIDER_MASTERMIND .or. mo(a)%type == MT_CYBERDEMON) then
      call s_start_sound(0, snd)
    else
      call s_start_sound(a, snd)
    end if
  end subroutine

  logical function others_alive(a)
    integer, intent(in) :: a
    integer :: n, m
    others_alive = .false.
    n = th_head
    do while (n /= 0)
      if (.not. th_removed(n) .and. th_kind(n) == TK_MOBJ) then
        m = th_ref(n)
        if (m /= a .and. mo(m)%type == mo(a)%type .and. mo(m)%health > 0) then
          others_alive = .true.
          return
        end if
      end if
      n = th_next(n)
    end do
  end function

  subroutine a_boss_death(a)
    integer, intent(in) :: a
    integer :: i, ty
    logical :: any_alive, dummy
    ty = mo(a)%type
    if (is_doom2) then
      if (gamemap /= 7) return
      if (ty /= MT_MANCUBUS .and. ty /= MT_ARACHNOTRON) return
    else if (gameversion >= GV_ULTIMATE) then
      select case (gameepisode)
      case (1)
        if (gamemap /= 8 .or. ty /= MT_BARON) return
      case (2)
        if (gamemap /= 8 .or. ty /= MT_CYBERDEMON) return
      case (3)
        if (gamemap /= 8 .or. ty /= MT_SPIDER_MASTERMIND) return
      case (4)
        select case (gamemap)
        case (6)
          if (ty /= MT_CYBERDEMON) return
        case (8)
          if (ty /= MT_SPIDER_MASTERMIND) return
        case default
          return
        end select
      case default
        if (gamemap /= 8) return
      end select
    else
      if (gamemap /= 8) return
      if (ty == MT_BARON .and. gameepisode /= 1) return
    end if
    any_alive = .false.
    do i = 0, 3
      if (playeringame(i) .and. players(i)%health > 0) any_alive = .true.
    end do
    if (.not. any_alive) return
    if (others_alive(a)) return
    if (is_doom2) then
      if (gamemap == 7) then
        if (ty == MT_MANCUBUS) then
          dummy = ev_do_floor(666, -1, FT_LOWERTOLOWEST)
          return
        end if
        if (ty == MT_ARACHNOTRON) then
          dummy = ev_do_floor(667, -1, FT_RAISETOTEXTURE)
          return
        end if
      end if
    else
      select case (gameepisode)
      case (1)
        dummy = ev_do_floor(666, -1, FT_LOWERTOLOWEST)
        return
      case (4)
        if (gamemap == 6) then
          dummy = ev_do_door(666, -1, DR_BLAZEOPEN)
          return
        else if (gamemap == 8) then
          dummy = ev_do_floor(666, -1, FT_LOWERTOLOWEST)
          return
        end if
      end select
    end if
    call exit_level()
  end subroutine

  subroutine a_keen_die(a)
    integer, intent(in) :: a
    logical :: dummy
    mo(a)%flags = iand(mo(a)%flags, not(MF_SOLID))
    if (others_alive(a)) return
    dummy = ev_do_door(666, -1, DR_OPEN)
  end subroutine

  subroutine a_brain_awake(a)
    integer, intent(in) :: a
    integer :: n, m
    numbraintargets = 0
    braintargeton = 0
    n = th_head
    do while (n /= 0)
      if (.not. th_removed(n) .and. th_kind(n) == TK_MOBJ) then
        m = th_ref(n)
        if (mo(m)%type == MT_CUBE_TARGET .and. numbraintargets < 32) then
          braintargets(numbraintargets) = m
          numbraintargets = numbraintargets + 1
        end if
      end if
      n = th_next(n)
    end do
    call s_start_sound(0, SFX_BOSSIT)
    if (a < 0) return
  end subroutine

  subroutine a_brain_scream(a)
    integer, intent(in) :: a
    integer(int32) :: x, y, z
    integer :: th
    x = mo(a)%x - 196*FRACUNIT
    do while (x < mo(a)%x + 320*FRACUNIT)
      y = mo(a)%y - 320*FRACUNIT
      z = 128 + p_random() * 2 * FRACUNIT
      th = spawn_mobj(x, y, z, MT_ROCKET)
      mo(th)%momz = p_random() * 512
      call set_mobj_state_s(th, S_ICON_EXPLOSION_1)
      mo(th)%tics = mo(th)%tics - iand(p_random(), 7)
      if (mo(th)%tics < 1) mo(th)%tics = 1
      x = x + FRACUNIT * 8
    end do
    call s_start_sound(0, SFX_BOSDTH)
  end subroutine

  subroutine a_brain_explode(a)
    integer, intent(in) :: a
    integer(int32) :: x, y, z
    integer :: th
    x = mo(a)%x + p_spread(11)
    y = mo(a)%y
    z = 128 + p_random() * 2 * FRACUNIT
    th = spawn_mobj(x, y, z, MT_ROCKET)
    mo(th)%momz = p_random() * 512
    call set_mobj_state_s(th, S_ICON_EXPLOSION_1)
    mo(th)%tics = mo(th)%tics - iand(p_random(), 7)
    if (mo(th)%tics < 1) mo(th)%tics = 1
  end subroutine

  subroutine a_brain_spit(a)
    integer, intent(in) :: a
    integer :: targ, nm, st
    brain_easy = ieor(brain_easy, 1)
    if (gameskill <= 1 .and. brain_easy == 0) return
    if (numbraintargets == 0) return
    targ = braintargets(braintargeton)
    braintargeton = mod(braintargeton + 1, numbraintargets)
    nm = spawn_missile(a, targ, MT_SPAWN_CUBE)
    mo(nm)%target = targ
    st = st_tics(mo(nm)%state)
    if (mo(nm)%momy /= 0 .and. st /= 0) then
      mo(nm)%reactiontime = ((mo(targ)%y - mo(a)%y) / mo(nm)%momy) / st
    else
      mo(nm)%reactiontime = 0
    end if
    call s_start_sound(0, SFX_BOSPIT)
  end subroutine

  subroutine a_spawn_fly(a)
    integer, intent(in) :: a
    integer :: targ, fog, r, ty, nm
    integer(int32) :: tx, ty2, tz
    logical :: dummy
    mo(a)%reactiontime = mo(a)%reactiontime - 1
    if (mo(a)%reactiontime /= 0) return
    targ = mo(a)%target
    if (targ /= 0) then
      tx = mo(targ)%x; ty2 = mo(targ)%y; tz = mo(targ)%z
    else
      tx = 0; ty2 = 0; tz = 0
    end if
    fog = spawn_mobj(tx, ty2, tz, MT_SPAWN_FIRE)
    call s_start_sound(fog, SFX_TELEPT)
    r = p_random()
    if (r < 50) then
      ty = MT_IMP
    else if (r < 90) then
      ty = MT_DEMON
    else if (r < 120) then
      ty = MT_SPECTRE
    else if (r < 130) then
      ty = MT_PAIN_ELEMENTAL
    else if (r < 160) then
      ty = MT_CACODEMON
    else if (r < 162) then
      ty = MT_ARCH_VILE
    else if (r < 172) then
      ty = MT_REVENANT
    else if (r < 192) then
      ty = MT_ARACHNOTRON
    else if (r < 222) then
      ty = MT_MANCUBUS
    else if (r < 246) then
      ty = MT_HELL_KNIGHT
    else
      ty = MT_BARON
    end if
    nm = spawn_mobj(tx, ty2, tz, ty)
    if (look_for_players(nm, .true.)) call set_mobj_state_s(nm, mi_seestate(ty))
    dummy = teleport_move(nm, mo(nm)%x, mo(nm)%y)
    call remove_mobj(a)
  end subroutine

  subroutine a_bfg_spray(a)
    integer, intent(in) :: a
    integer :: i, j, damage, lt, dummy
    integer(int32) :: an, slope
    do i = 0, 39
      an = mo(a)%angle - ANG45 + int(z'01999999', int32) * i
      slope = aim_line_attack(mo(a)%target, an, 16*64*FRACUNIT)
      if (linetarget == 0) cycle
      lt = linetarget
      dummy = spawn_mobj(mo(lt)%x, mo(lt)%y, mo(lt)%z + shifta(mo(lt)%height, 2), MT_BFG_HIT)
      damage = 0
      do j = 1, 15
        damage = damage + iand(p_random(), 7) + 1
      end do
      call damage_mobj(lt, mo(a)%target, mo(a)%target, damage)
    end do
  end subroutine
