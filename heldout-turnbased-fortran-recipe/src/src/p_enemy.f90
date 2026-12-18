! Chapter 06 (monsters): sec. 1 hearing, 2 waking, 3 reach, 4 walking, 5 chasing (5.1 fast), 6 attacks,
! 7 pain and death (7.1 last boss; chapter 16 sec. 16.5.2-16.5.5), 8 Icon of Sin. Section 12 maps action labels to rules.
! Object actions a_* are called by p_callaction (p_action.f90).
submodule (m_play) p_enemy
  use m_sound
  implicit none

  integer(int32), parameter :: xspeed(0:7) = [65536, 47000, 0, -47000, -65536, -47000, 0, 47000]
  integer(int32), parameter :: yspeed(0:7) = [0, 47000, 65536, 47000, 0, -47000, -65536, -47000]
  integer(int32), parameter :: diags(0:3) = [DI_NORTHWEST, DI_NORTHEAST, DI_SOUTHWEST, DI_SOUTHEAST]
  integer(int32), parameter :: FATSPREAD = int(z'08000000', int32)
  integer(int32), parameter :: TRACEANGLE = int(z'0C000000', int32)
  integer(int32), parameter :: SKULLSPEED = 20 * FRACUNIT

  ! state of the noise spreading (06 sec. 1)
  integer(int32) :: soundtarget_ = 0
  ! arch-vile corpse search (06 sec. 6.6)
  integer(int32) :: viletryx = 0, viletryy = 0, corpsehit = 0

contains

  ! ---------------------------------------------------------------- helpers
  subroutine setstate(mo, st)
    integer(int32), intent(in) :: mo, st
    logical :: alive
    alive = p_setmobjstate(mo, st)
  end subroutine setstate

  integer(int32) function opposite(d)
    integer(int32), intent(in) :: d
    if (d >= 8) then
      opposite = DI_NODIR
    else
      opposite = mod(d + 4, 8)
    end if
  end function opposite

  integer(int32) function mobj_sector(mo)
    integer(int32), intent(in) :: mo
    mobj_sector = subsectors(mobjs(mo)%subsector)%sector
  end function mobj_sector

  !> object at x 0, y 0, z 0 with nothing set, for rules that act "as if" a missing object were there
  integer(int32) function dummy_mobj() result(id)
    id = mobj_alloc()
    mobjs(id)%removed = .true.
  end function dummy_mobj

  !> run a floor/door rule on the sectors tagged `tag` (the original's made-up line "junk")
  integer(int32) function junk_floor(tag, type) result(r)
    integer(int32), intent(in) :: tag, type
    integer(int32) :: saved
    saved = lines(0)%tag
    lines(0)%tag = tag
    r = ev_dofloor(0, type)
    lines(0)%tag = saved
  end function junk_floor

  integer(int32) function junk_door(tag, type) result(r)
    integer(int32), intent(in) :: tag, type
    integer(int32) :: saved
    saved = lines(0)%tag
    lines(0)%tag = tag
    r = ev_dodoor(0, type)
    lines(0)%tag = saved
  end function junk_door

  subroutine exit_level()
    secretexit = .false.
    gameaction = GA_COMPLETED
  end subroutine exit_level

  ! ---------------------------------------------------------------- 06 sec. 1 hearing
  recursive subroutine recursive_sound(sec, soundblocks)
    integer(int32), intent(in) :: sec, soundblocks
    integer(int32) :: i, ld, other
    if (sectors(sec)%validcount == validcount .and. sectors(sec)%soundtraversed <= soundblocks + 1) return
    sectors(sec)%validcount = validcount
    sectors(sec)%soundtraversed = soundblocks + 1
    sectors(sec)%soundtarget = soundtarget_
    do i = 0, sectors(sec)%linecount - 1
      ld = linebuffer(sectors(sec)%firstline + i)
      if (iand(lines(ld)%flags, ML_TWOSIDED) == 0) cycle
      call p_lineopening(ld)
      if (openrange <= 0) cycle
      if (lines(ld)%sidenum(1) < 0) cycle
      if (sides(lines(ld)%sidenum(0))%sector == sec) then
        other = sides(lines(ld)%sidenum(1))%sector
      else
        other = sides(lines(ld)%sidenum(0))%sector
      end if
      if (iand(lines(ld)%flags, ML_SOUNDBLOCK) /= 0) then
        if (soundblocks == 0) call recursive_sound(other, 1)
      else
        call recursive_sound(other, soundblocks)
      end if
    end do
  end subroutine recursive_sound

  module procedure p_noisealert
    soundtarget_ = target
    validcount = validcount + 1
    call recursive_sound(mobj_sector(emitter), 0)
  end procedure p_noisealert

  ! ---------------------------------------------------------------- 06 sec. 3
  module procedure p_checkmeleerange
    integer(int32) :: pl, dist, reach
    ok = .false.
    pl = mobjs(actor)%target
    if (pl == 0) return
    dist = approx_distance(mobjs(pl)%x - mobjs(actor)%x, mobjs(pl)%y - mobjs(actor)%y)
    if (gameversion < GV_1_5) then
      reach = MELEERANGE
    else
      reach = MELEERANGE - 20 * FRACUNIT + mobjinfo(mobjs(pl)%type)%radius
    end if
    if (dist >= reach) return
    if (.not. p_checksight(actor, pl)) return
    ok = .true.
  end procedure p_checkmeleerange

  module procedure p_checkmissilerange
    integer(int32) :: dist, t
    ok = .false.
    associate (a => mobjs(actor))
      if (.not. p_checksight(actor, a%target)) return
      if (iand(a%flags, MF_JUST_HURT) /= 0) then
        a%flags = iand(a%flags, not(MF_JUST_HURT))
        ok = .true.
        return
      end if
      if (a%reactiontime /= 0) return
      t = a%target
      dist = approx_distance(a%x - mobjs(t)%x, a%y - mobjs(t)%y) - 64 * FRACUNIT
      if (mobjinfo(a%type)%meleestate == 0) dist = dist - 128 * FRACUNIT
      dist = sar(dist, 16)
      if (a%type == MT_ARCH_VILE) then
        if (dist > 14 * 64) return
      end if
      if (a%type == MT_REVENANT) then
        if (dist < 196) return
        dist = sar(dist, 1)
      end if
      if (a%type == MT_CYBERDEMON .or. a%type == MT_SPIDER_MASTERMIND .or. a%type == MT_LOST_SOUL) dist = sar(dist, 1)
      if (dist > 200) dist = 200
      if (a%type == MT_CYBERDEMON .and. dist > 160) dist = 160
    end associate
    if (p_random() < dist) return
    ok = .true.
  end procedure p_checkmissilerange

  ! ---------------------------------------------------------------- 06 sec. 4 walking
  module procedure p_move
    integer(int32) :: tryx, tryy, ld, d
    logical :: try_ok, good
    ok = .false.
    d = mobjs(actor)%movedir
    if (d == DI_NODIR) return
    if (d < 0 .or. d >= 8) call i_error('Weird actor->movedir!')
    tryx = mobjs(actor)%x + mobjinfo(mobjs(actor)%type)%speed * xspeed(d)
    tryy = mobjs(actor)%y + mobjinfo(mobjs(actor)%type)%speed * yspeed(d)
    try_ok = p_trymove(actor, tryx, tryy)
    if (.not. try_ok) then
      if (iand(mobjs(actor)%flags, MF_FLOATS) /= 0 .and. floatok) then
        if (mobjs(actor)%z < tmfloorz) then
          mobjs(actor)%z = mobjs(actor)%z + FLOATSPEED
        else
          mobjs(actor)%z = mobjs(actor)%z - FLOATSPEED
        end if
        mobjs(actor)%flags = ior(mobjs(actor)%flags, MF_ADJUSTING_HEIGHT)
        ok = .true.
        return
      end if
      ! a count of -1 (decision 27) is taken as "no lines" here
      if (numspechit <= 0) return
      mobjs(actor)%movedir = DI_NODIR
      good = .false.
      do while (numspechit > 0)
        numspechit = numspechit - 1
        ld = spechit(numspechit + 1)
        if (p_usespecialline(actor, ld, 0)) good = .true.
      end do
      numspechit = -1
      ok = good
      return
    else
      mobjs(actor)%flags = iand(mobjs(actor)%flags, not(MF_ADJUSTING_HEIGHT))
    end if
    if (iand(mobjs(actor)%flags, MF_FLOATS) == 0) mobjs(actor)%z = mobjs(actor)%floorz
    ok = .true.
  end procedure p_move

  module procedure p_trywalk
    ok = .false.
    if (.not. p_move(actor)) return
    mobjs(actor)%movecount = iand(p_random(), 15)
    ok = .true.
  end procedure p_trywalk

  module procedure p_newchasedir
    integer(int32) :: olddir, turnaround, deltax, deltay, d(1:2), tdir, tmp, t, idx, r
    t = mobjs(actor)%target
    if (t == 0) call i_error('P_NewChaseDir: called with no target')
    olddir = mobjs(actor)%movedir
    turnaround = opposite(olddir)
    deltax = mobjs(t)%x - mobjs(actor)%x
    deltay = mobjs(t)%y - mobjs(actor)%y
    if (deltax > 10 * FRACUNIT) then
      d(1) = DI_EAST
    else if (deltax < -10 * FRACUNIT) then
      d(1) = DI_WEST
    else
      d(1) = DI_NODIR
    end if
    if (deltay < -10 * FRACUNIT) then
      d(2) = DI_SOUTH
    else if (deltay > 10 * FRACUNIT) then
      d(2) = DI_NORTH
    else
      d(2) = DI_NODIR
    end if
    ! diagonal
    if (d(1) /= DI_NODIR .and. d(2) /= DI_NODIR) then
      idx = 0
      if (deltay < 0) idx = 2
      if (deltax > 0) idx = idx + 1
      mobjs(actor)%movedir = diags(idx)
      if (mobjs(actor)%movedir /= turnaround) then
        if (p_trywalk(actor)) return
      end if
    end if
    ! straight (the draw is always made)
    r = p_random()   ! own statement: Fortran may skip an operand of .or.
    if (r > 200 .or. iabs32(deltay) > iabs32(deltax)) then
      tmp = d(1); d(1) = d(2); d(2) = tmp
    end if
    if (d(1) == turnaround) d(1) = DI_NODIR
    if (d(2) == turnaround) d(2) = DI_NODIR
    if (d(1) /= DI_NODIR) then
      mobjs(actor)%movedir = d(1)
      if (p_trywalk(actor)) return
    end if
    if (d(2) /= DI_NODIR) then
      mobjs(actor)%movedir = d(2)
      if (p_trywalk(actor)) return
    end if
    ! old way
    if (olddir /= DI_NODIR) then
      mobjs(actor)%movedir = olddir
      if (p_trywalk(actor)) return
    end if
    ! any way
    if (iand(p_random(), 1) /= 0) then
      do tdir = DI_EAST, DI_SOUTHEAST
        if (tdir /= turnaround) then
          mobjs(actor)%movedir = tdir
          if (p_trywalk(actor)) return
        end if
      end do
    else
      do tdir = DI_SOUTHEAST, DI_EAST, -1
        if (tdir /= turnaround) then
          mobjs(actor)%movedir = tdir
          if (p_trywalk(actor)) return
        end if
      end do
    end if
    ! back
    if (turnaround /= DI_NODIR) then
      mobjs(actor)%movedir = turnaround
      if (p_trywalk(actor)) return
    end if
    mobjs(actor)%movedir = DI_NODIR
  end procedure p_newchasedir

  ! ---------------------------------------------------------------- 06 sec. 2.1
  module procedure p_lookforplayers
    integer(int32) :: c, stop_, an, dist, pmo
    found = .false.
    if (.not. any(playeringame)) return     ! the original would loop forever
    c = 0
    associate (a => mobjs(actor))
      stop_ = iand(a%lastlook - 1, 3)
      do
        if (playeringame(a%lastlook)) then
          if (c == 2 .or. a%lastlook == stop_) return
          c = c + 1
          if (players(a%lastlook)%health > 0) then
            pmo = players(a%lastlook)%mo
            if (p_checksight(actor, pmo)) then
              if (.not. allaround) then
                an = point_to_angle(a%x, a%y, mobjs(pmo)%x, mobjs(pmo)%y) - a%angle
                if (ugt(an, ANG90) .and. ult(an, ANG270)) then
                  dist = approx_distance(mobjs(pmo)%x - a%x, mobjs(pmo)%y - a%y)
                  if (dist > MELEERANGE) goto 10
                end if
              end if
              a%target = pmo
              found = .true.
              return
            end if
          end if
        end if
10      a%lastlook = iand(a%lastlook + 1, 3)
      end do
    end associate
  end procedure p_lookforplayers

  ! ---------------------------------------------------------------- 06 sec. 2 waking
  module procedure a_look_for_a_target
    integer(int32) :: targ, sound
    logical :: see
    mobjs(mo)%threshold = 0
    targ = sectors(mobj_sector(mo))%soundtarget
    see = .false.
    if (targ /= 0) then
      if (iand(mobjs(targ)%flags, MF_SHOOTABLE) /= 0) then
        mobjs(mo)%target = targ
        if (iand(mobjs(mo)%flags, MF_AMBUSH) /= 0) then
          see = p_checksight(mo, targ)
        else
          see = .true.
        end if
      end if
    end if
    if (.not. see) then
      if (.not. p_lookforplayers(mo, .false.)) return
    end if
    ! seeyou
    sound = mobjinfo(mobjs(mo)%type)%seesound
    if (sound /= 0) then
      select case (sound)
      case (SFX_POSIT1, SFX_POSIT2, SFX_POSIT3)
        sound = SFX_POSIT1 + mod(p_random(), 3)
      case (SFX_BGSIT1, SFX_BGSIT2)
        sound = SFX_BGSIT1 + mod(p_random(), 2)
      end select
      if (mobjs(mo)%type == MT_SPIDER_MASTERMIND .or. mobjs(mo)%type == MT_CYBERDEMON) then
        call s_startsound(0, sound)
      else
        call s_startsound(mo, sound)
      end if
    end if
    call setstate(mo, mobjinfo(mobjs(mo)%type)%seestate)
  end procedure a_look_for_a_target

  ! ---------------------------------------------------------------- 06 sec. 5 chasing
  module procedure a_chase
    integer(int32) :: delta, t
    associate (a => mobjs(mo))
      if (a%reactiontime /= 0) a%reactiontime = a%reactiontime - 1
      if (a%threshold /= 0) then
        t = a%target
        if (gameversion > GV_1_2 .and. t == 0) then
          a%threshold = 0
        else if (gameversion > GV_1_2 .and. t /= 0) then
          if (mobjs(t)%health <= 0) then
            a%threshold = 0
          else
            a%threshold = a%threshold - 1
          end if
        else
          a%threshold = a%threshold - 1
        end if
      end if
      if (a%movedir < 8) then
        a%angle = iand(a%angle, shiftl(7, 29))
        delta = a%angle - shiftl(a%movedir, 29)
        if (delta > 0) then
          a%angle = a%angle - ANG45
        else if (delta < 0) then
          a%angle = a%angle + ANG45
        end if
      end if
    end associate
    t = mobjs(mo)%target
    if (t == 0) then
      call lost_target()
      return
    else if (iand(mobjs(t)%flags, MF_SHOOTABLE) == 0) then
      call lost_target()
      return
    end if
    if (iand(mobjs(mo)%flags, MF_JUST_ATTACKED) /= 0) then
      mobjs(mo)%flags = iand(mobjs(mo)%flags, not(MF_JUST_ATTACKED))
      if (gameskill /= SK_NIGHTMARE .and. .not. fastparm) call p_newchasedir(mo)
      return
    end if
    if (mobjinfo(mobjs(mo)%type)%meleestate /= 0) then
      if (p_checkmeleerange(mo)) then
        if (mobjinfo(mobjs(mo)%type)%attacksound /= 0) call s_startsound(mo, mobjinfo(mobjs(mo)%type)%attacksound)
        call setstate(mo, mobjinfo(mobjs(mo)%type)%meleestate)
        return
      end if
    end if
    if (mobjinfo(mobjs(mo)%type)%missilestate /= 0) then
      if (.not. (gameskill < SK_NIGHTMARE .and. .not. fastparm .and. mobjs(mo)%movecount /= 0)) then
        if (p_checkmissilerange(mo)) then
          call setstate(mo, mobjinfo(mobjs(mo)%type)%missilestate)
          mobjs(mo)%flags = ior(mobjs(mo)%flags, MF_JUST_ATTACKED)
          return
        end if
      end if
    end if
    ! nomissile
    if (netgame .and. mobjs(mo)%threshold == 0) then
      if (.not. p_checksight(mo, mobjs(mo)%target)) then
        if (p_lookforplayers(mo, .true.)) return
      end if
    end if
    mobjs(mo)%movecount = mobjs(mo)%movecount - 1
    if (mobjs(mo)%movecount < 0) then
      call p_newchasedir(mo)
    else if (.not. p_move(mo)) then
      call p_newchasedir(mo)
    end if
    if (mobjinfo(mobjs(mo)%type)%activesound /= 0) then
      if (p_random() < 3) call s_startsound(mo, mobjinfo(mobjs(mo)%type)%activesound)
    end if
  contains
    subroutine lost_target()
      if (p_lookforplayers(mo, .true.)) return
      call setstate(mo, mobjinfo(mobjs(mo)%type)%spawnstate)
    end subroutine lost_target
  end procedure a_chase

  module procedure a_chase_with_hoof_step
    call s_startsound(mo, SFX_HOOF)
    call a_chase(mo)
  end procedure a_chase_with_hoof_step

  module procedure a_chase_with_metal_step
    call s_startsound(mo, SFX_METAL)
    call a_chase(mo)
  end procedure a_chase_with_metal_step

  module procedure a_chase_with_arachnotron_step
    call s_startsound(mo, SFX_BSPWLK)
    call a_chase(mo)
  end procedure a_chase_with_arachnotron_step

  ! ---------------------------------------------------------------- 06 sec. 6.1
  module procedure a_face_target
    integer(int32) :: t
    t = mobjs(mo)%target
    if (t == 0) return
    mobjs(mo)%flags = iand(mobjs(mo)%flags, not(MF_AMBUSH))
    mobjs(mo)%angle = point_to_angle(mobjs(mo)%x, mobjs(mo)%y, mobjs(t)%x, mobjs(t)%y)
    if (iand(mobjs(t)%flags, MF_SHADOWED) /= 0) mobjs(mo)%angle = mobjs(mo)%angle + shiftl(p_subrandom(), 21)
  end procedure a_face_target

  ! ---------------------------------------------------------------- 06 sec. 6.2 bullets
  !> one monster bullet: spread first, then damage
  subroutine monster_bullet(mo, bangle, slope)
    integer(int32), intent(in) :: mo, bangle, slope
    integer(int32) :: angle, damage
    angle = bangle + shiftl(p_subrandom(), 20)
    damage = (mod(p_random(), 5) + 1) * 3
    call p_lineattack(mo, angle, MISSILERANGE, slope, damage)
  end subroutine monster_bullet

  module procedure a_zombieman_shot
    integer(int32) :: slope
    if (mobjs(mo)%target == 0) return
    call a_face_target(mo)
    slope = p_aimlineattack(mo, mobjs(mo)%angle, MISSILERANGE)
    call s_startsound(mo, SFX_PISTOL)
    call monster_bullet(mo, mobjs(mo)%angle, slope)
  end procedure a_zombieman_shot

  module procedure a_shotgun_guy_shot
    integer(int32) :: slope, bangle, i
    if (mobjs(mo)%target == 0) return
    call s_startsound(mo, SFX_SHOTGN)
    call a_face_target(mo)
    bangle = mobjs(mo)%angle
    slope = p_aimlineattack(mo, bangle, MISSILERANGE)
    do i = 1, 3
      call monster_bullet(mo, bangle, slope)
    end do
  end procedure a_shotgun_guy_shot

  module procedure a_chaingunner_shot
    integer(int32) :: slope, bangle
    if (mobjs(mo)%target == 0) return
    call s_startsound(mo, SFX_SHOTGN)
    call a_face_target(mo)
    bangle = mobjs(mo)%angle
    slope = p_aimlineattack(mo, bangle, MISSILERANGE)
    call monster_bullet(mo, bangle, slope)
  end procedure a_chaingunner_shot

  subroutine keep_firing(mo, chance)
    integer(int32), intent(in) :: mo, chance
    integer(int32) :: t
    call a_face_target(mo)
    if (p_random() < chance) return
    t = mobjs(mo)%target
    if (t == 0) then
      call setstate(mo, mobjinfo(mobjs(mo)%type)%seestate)
    else if (mobjs(t)%health <= 0) then
      call setstate(mo, mobjinfo(mobjs(mo)%type)%seestate)
    else if (.not. p_checksight(mo, t)) then
      call setstate(mo, mobjinfo(mobjs(mo)%type)%seestate)
    end if
  end subroutine keep_firing

  module procedure a_chaingunner_keeps_firing
    call keep_firing(mo, 40)
  end procedure a_chaingunner_keeps_firing

  module procedure a_mastermind_keeps_firing
    call keep_firing(mo, 10)
  end procedure a_mastermind_keeps_firing

  ! ---------------------------------------------------------------- 06 sec. 6.3
  subroutine launch(mo, type)
    integer(int32), intent(in) :: mo, type
    integer(int32) :: th
    th = p_spawnmissile(mo, mobjs(mo)%target, type)
  end subroutine launch

  module procedure a_imp_attack
    integer(int32) :: damage
    if (mobjs(mo)%target == 0) return
    call a_face_target(mo)
    if (p_checkmeleerange(mo)) then
      call s_startsound(mo, SFX_CLAW)
      damage = (mod(p_random(), 8) + 1) * 3
      call p_damagemobj(mobjs(mo)%target, mo, mo, damage)
      return
    end if
    call launch(mo, MT_IMP_SHOT)
  end procedure a_imp_attack

  module procedure a_demon_bite
    integer(int32) :: damage
    if (mobjs(mo)%target == 0) return
    call a_face_target(mo)
    if (gameversion >= GV_1_5) then
      if (.not. p_checkmeleerange(mo)) return
      damage = (mod(p_random(), 10) + 1) * 4
      call p_damagemobj(mobjs(mo)%target, mo, mo, damage)
    else
      ! version 1.2 (16.5.5): no reach check, fired like a bullet
      damage = (mod(p_random(), 10) + 1) * 4
      call p_lineattack(mo, mobjs(mo)%angle, MELEERANGE, 0, damage)
    end if
  end procedure a_demon_bite

  module procedure a_cacodemon_attack
    integer(int32) :: damage
    if (mobjs(mo)%target == 0) return
    call a_face_target(mo)
    if (p_checkmeleerange(mo)) then
      damage = (mod(p_random(), 6) + 1) * 10
      call p_damagemobj(mobjs(mo)%target, mo, mo, damage)
      return
    end if
    call launch(mo, MT_CACODEMON_SHOT)
  end procedure a_cacodemon_attack

  module procedure a_baron_attack
    integer(int32) :: damage
    if (mobjs(mo)%target == 0) return
    if (p_checkmeleerange(mo)) then
      call s_startsound(mo, SFX_CLAW)
      damage = (mod(p_random(), 8) + 1) * 10
      call p_damagemobj(mobjs(mo)%target, mo, mo, damage)
      return
    end if
    call launch(mo, MT_BARON_SHOT)
  end procedure a_baron_attack

  module procedure a_cyberdemon_rocket
    if (mobjs(mo)%target == 0) return
    call a_face_target(mo)
    call launch(mo, MT_ROCKET)
  end procedure a_cyberdemon_rocket

  module procedure a_arachnotron_shot
    if (mobjs(mo)%target == 0) return
    call a_face_target(mo)
    call launch(mo, MT_ARACHNOTRON_SHOT)
  end procedure a_arachnotron_shot

  module procedure a_revenant_swing
    if (mobjs(mo)%target == 0) return
    call a_face_target(mo)
    call s_startsound(mo, SFX_SKESWG)
  end procedure a_revenant_swing

  module procedure a_revenant_punch
    integer(int32) :: damage
    if (mobjs(mo)%target == 0) return
    call a_face_target(mo)
    if (p_checkmeleerange(mo)) then
      damage = (mod(p_random(), 10) + 1) * 6
      call s_startsound(mo, SFX_SKEPCH)
      call p_damagemobj(mobjs(mo)%target, mo, mo, damage)
    end if
  end procedure a_revenant_punch

  ! ---------------------------------------------------------------- 06 sec. 6.4
  module procedure a_revenant_launch
    integer(int32) :: th
    if (mobjs(mo)%target == 0) return
    call a_face_target(mo)
    mobjs(mo)%z = mobjs(mo)%z + 16 * FRACUNIT
    th = p_spawnmissile(mo, mobjs(mo)%target, MT_REVENANT_MISSILE)
    mobjs(mo)%z = mobjs(mo)%z - 16 * FRACUNIT
    mobjs(th)%x = mobjs(th)%x + mobjs(th)%momx
    mobjs(th)%y = mobjs(th)%y + mobjs(th)%momy
    mobjs(th)%tracer = mobjs(mo)%target
  end procedure a_revenant_launch

  module procedure a_homing
    integer(int32) :: th, dest, exact, dist, slope, speed
    if (iand(gametic, 3) /= 0) return
    call p_spawnpuff(mobjs(mo)%x, mobjs(mo)%y, mobjs(mo)%z)
    th = p_spawnmobj(mobjs(mo)%x - mobjs(mo)%momx, mobjs(mo)%y - mobjs(mo)%momy, mobjs(mo)%z, MT_SMOKE)
    mobjs(th)%momz = FRACUNIT
    mobjs(th)%tics = mobjs(th)%tics - iand(p_random(), 3)
    if (mobjs(th)%tics < 1) mobjs(th)%tics = 1
    dest = mobjs(mo)%tracer
    if (dest == 0) return
    if (mobjs(dest)%health <= 0) return
    associate (a => mobjs(mo))
      exact = point_to_angle(a%x, a%y, mobjs(dest)%x, mobjs(dest)%y)
      if (exact /= a%angle) then
        if (ugt(exact - a%angle, ANG180)) then
          a%angle = a%angle - TRACEANGLE
          if (ult(exact - a%angle, ANG180)) a%angle = exact
        else
          a%angle = a%angle + TRACEANGLE
          if (ugt(exact - a%angle, ANG180)) a%angle = exact
        end if
      end if
      speed = mobjinfo(a%type)%speed
      a%momx = fixedmul(speed, fcos(a%angle))
      a%momy = fixedmul(speed, fsin(a%angle))
      dist = approx_distance(mobjs(dest)%x - a%x, mobjs(dest)%y - a%y)
      if (speed /= 0) dist = dist / speed
      if (dist < 1) dist = 1
      slope = (mobjs(dest)%z + 40 * FRACUNIT - a%z) / dist
      if (slope < a%momz) then
        a%momz = a%momz - FRACUNIT / 8
      else
        a%momz = a%momz + FRACUNIT / 8
      end if
    end associate
  end procedure a_homing

  ! ---------------------------------------------------------------- 06 sec. 6.5 mancubus
  module procedure a_mancubus_ready
    call a_face_target(mo)
    call s_startsound(mo, SFX_MANATK)
  end procedure a_mancubus_ready

  !> launch a mancubus shot at the target (or at an object at 0,0,0 if there is none)
  integer(int32) function fatshot(mo) result(th)
    integer(int32), intent(in) :: mo
    integer(int32) :: t
    t = mobjs(mo)%target
    if (t == 0) t = dummy_mobj()
    th = p_spawnmissile(mo, t, MT_MANCUBUS_SHOT)
  end function fatshot

  subroutine turn_shot(th, delta)
    integer(int32), intent(in) :: th, delta
    mobjs(th)%angle = mobjs(th)%angle + delta
    mobjs(th)%momx = fixedmul(mobjinfo(mobjs(th)%type)%speed, fcos(mobjs(th)%angle))
    mobjs(th)%momy = fixedmul(mobjinfo(mobjs(th)%type)%speed, fsin(mobjs(th)%angle))
  end subroutine turn_shot

  module procedure a_mancubus_volley_1
    integer(int32) :: th
    call a_face_target(mo)
    mobjs(mo)%angle = mobjs(mo)%angle + FATSPREAD
    th = fatshot(mo)
    th = fatshot(mo)
    call turn_shot(th, FATSPREAD)
  end procedure a_mancubus_volley_1

  module procedure a_mancubus_volley_2
    integer(int32) :: th
    call a_face_target(mo)
    mobjs(mo)%angle = mobjs(mo)%angle - FATSPREAD
    th = fatshot(mo)
    th = fatshot(mo)
    call turn_shot(th, -2 * FATSPREAD)
  end procedure a_mancubus_volley_2

  module procedure a_mancubus_volley_3
    integer(int32) :: th
    call a_face_target(mo)
    th = fatshot(mo)
    call turn_shot(th, -FATSPREAD / 2)
    th = fatshot(mo)
    call turn_shot(th, FATSPREAD / 2)
  end procedure a_mancubus_volley_3

  ! ---------------------------------------------------------------- 06 sec. 6.6 arch-vile
  logical function pit_vilecheck(thing) result(cont)
    integer(int32), intent(in) :: thing
    integer(int32) :: maxdist
    logical :: check
    cont = .true.
    if (iand(mobjs(thing)%flags, MF_CORPSE) == 0) return
    if (mobjs(thing)%tics /= -1) return
    if (mobjinfo(mobjs(thing)%type)%raisestate == 0) return
    maxdist = mobjinfo(mobjs(thing)%type)%radius + mobjinfo(MT_ARCH_VILE)%radius
    if (iabs32(mobjs(thing)%x - viletryx) > maxdist .or. iabs32(mobjs(thing)%y - viletryy) > maxdist) return
    corpsehit = thing
    mobjs(thing)%momx = 0
    mobjs(thing)%momy = 0
    mobjs(thing)%height = shiftl(mobjs(thing)%height, 2)
    check = p_checkposition(thing, mobjs(thing)%x, mobjs(thing)%y)
    mobjs(thing)%height = sar(mobjs(thing)%height, 2)
    if (.not. check) return
    cont = .false.
  end function pit_vilecheck

  module procedure a_arch_vile_chase
    integer(int32) :: xl, xh, yl, yh, bx, by, temp, sp, ch
    if (mobjs(mo)%movedir /= DI_NODIR) then
      sp = mobjinfo(mobjs(mo)%type)%speed
      viletryx = mobjs(mo)%x + sp * xspeed(mobjs(mo)%movedir)
      viletryy = mobjs(mo)%y + sp * yspeed(mobjs(mo)%movedir)
      xl = sar(viletryx - bmaporgx - MAXRADIUS * 2, MAPBLOCKSHIFT)
      xh = sar(viletryx - bmaporgx + MAXRADIUS * 2, MAPBLOCKSHIFT)
      yl = sar(viletryy - bmaporgy - MAXRADIUS * 2, MAPBLOCKSHIFT)
      yh = sar(viletryy - bmaporgy + MAXRADIUS * 2, MAPBLOCKSHIFT)
      do bx = xl, xh
        do by = yl, yh
          if (.not. p_blockthingsiterator(bx, by, pit_vilecheck)) then
            ch = corpsehit
            temp = mobjs(mo)%target
            mobjs(mo)%target = ch
            call a_face_target(mo)
            mobjs(mo)%target = temp
            call setstate(mo, S_ARCH_VILE_HEAL_1)
            call s_startsound(ch, SFX_SLOP)
            call setstate(ch, mobjinfo(mobjs(ch)%type)%raisestate)
            mobjs(ch)%height = shiftl(mobjs(ch)%height, 2)
            mobjs(ch)%flags = mobjinfo(mobjs(ch)%type)%flags
            mobjs(ch)%health = mobjinfo(mobjs(ch)%type)%spawnhealth
            mobjs(ch)%target = 0
            return
          end if
        end do
      end do
    end if
    call a_chase(mo)
  end procedure a_arch_vile_chase

  module procedure a_arch_vile_start
    call s_startsound(mo, SFX_VILATK)
  end procedure a_arch_vile_start

  !> keep the fire on the victim
  subroutine vile_fire(mo)
    integer(int32), intent(in) :: mo
    integer(int32) :: dest
    dest = mobjs(mo)%tracer
    if (dest == 0) return
    if (mobjs(mo)%target == 0) return
    if (.not. p_checksight(mobjs(mo)%target, dest)) return
    call p_unsetthingposition(mo)
    mobjs(mo)%x = mobjs(dest)%x + fixedmul(24 * FRACUNIT, fcos(mobjs(dest)%angle))
    mobjs(mo)%y = mobjs(dest)%y + fixedmul(24 * FRACUNIT, fsin(mobjs(dest)%angle))
    mobjs(mo)%z = mobjs(dest)%z
    call p_setthingposition(mo)
  end subroutine vile_fire

  module procedure a_fire_follows
    call vile_fire(mo)
  end procedure a_fire_follows

  module procedure a_fire_follows_with_crackle
    call s_startsound(mo, SFX_FLAME)
    call vile_fire(mo)
  end procedure a_fire_follows_with_crackle

  module procedure a_fire_starts
    call s_startsound(mo, SFX_FLAMST)
    call vile_fire(mo)
  end procedure a_fire_starts

  module procedure a_arch_vile_mark
    integer(int32) :: t, fog
    t = mobjs(mo)%target
    if (t == 0) return
    call a_face_target(mo)
    fog = p_spawnmobj(mobjs(t)%x, mobjs(t)%x, mobjs(t)%z, MT_ARCH_VILE_FIRE)   ! (x, x): original mistake
    mobjs(mo)%tracer = fog
    mobjs(fog)%target = mo
    mobjs(fog)%tracer = t
    call vile_fire(fog)
  end procedure a_arch_vile_mark

  module procedure a_arch_vile_blast
    integer(int32) :: t, fire
    t = mobjs(mo)%target
    if (t == 0) return
    call a_face_target(mo)
    if (.not. p_checksight(mo, t)) return
    call s_startsound(mo, SFX_BAREXP)
    call p_damagemobj(t, mo, mo, 20)
    mobjs(t)%momz = 1000 * FRACUNIT / mobjinfo(mobjs(t)%type)%mass
    fire = mobjs(mo)%tracer
    if (fire == 0) return
    mobjs(fire)%x = mobjs(t)%x - fixedmul(24 * FRACUNIT, fcos(mobjs(mo)%angle))
    mobjs(fire)%y = mobjs(t)%y - fixedmul(24 * FRACUNIT, fsin(mobjs(mo)%angle))
    call p_radiusattack(fire, mo, 70)
  end procedure a_arch_vile_blast

  ! ---------------------------------------------------------------- 06 sec. 6.7 lost soul
  module procedure a_lost_soul_charge
    integer(int32) :: dest, dist
    dest = mobjs(mo)%target
    if (dest == 0) return
    mobjs(mo)%flags = ior(mobjs(mo)%flags, MF_CHARGING)
    call s_startsound(mo, mobjinfo(mobjs(mo)%type)%attacksound)
    call a_face_target(mo)
    associate (a => mobjs(mo))
      a%momx = fixedmul(SKULLSPEED, fcos(a%angle))
      a%momy = fixedmul(SKULLSPEED, fsin(a%angle))
      dist = approx_distance(mobjs(dest)%x - a%x, mobjs(dest)%y - a%y)
      dist = dist / SKULLSPEED
      if (dist < 1) dist = 1
      a%momz = (mobjs(dest)%z + sar(mobjs(dest)%height, 1) - a%z) / dist
    end associate
  end procedure a_lost_soul_charge

  ! ---------------------------------------------------------------- 06 sec. 6.8 pain elemental
  subroutine pain_shoot_skull(actor, angle)
    integer(int32), intent(in) :: actor, angle
    integer(int32) :: count, t, prestep, x, y, z, newmobj
    count = 0
    t = th_next_mobj(0)
    do while (t /= 0)
      if (mobjs(th_ref(t))%type == MT_LOST_SOUL) count = count + 1
      t = th_next_mobj(t)
    end do
    if (count > 20) return
    prestep = 4 * FRACUNIT + 3 * (mobjinfo(mobjs(actor)%type)%radius + mobjinfo(MT_LOST_SOUL)%radius) / 2
    x = mobjs(actor)%x + fixedmul(prestep, fcos(angle))
    y = mobjs(actor)%y + fixedmul(prestep, fsin(angle))
    z = mobjs(actor)%z + 8 * FRACUNIT
    newmobj = p_spawnmobj(x, y, z, MT_LOST_SOUL)
    if (.not. p_trymove(newmobj, mobjs(newmobj)%x, mobjs(newmobj)%y)) then
      call p_damagemobj(newmobj, actor, actor, 10000)
      return
    end if
    mobjs(newmobj)%target = mobjs(actor)%target
    call a_lost_soul_charge(newmobj)
  end subroutine pain_shoot_skull

  module procedure a_pain_elemental_attack
    if (mobjs(mo)%target == 0) return
    call a_face_target(mo)
    call pain_shoot_skull(mo, mobjs(mo)%angle)
  end procedure a_pain_elemental_attack

  module procedure a_pain_elemental_death
    call a_become_passable(mo)
    call pain_shoot_skull(mo, mobjs(mo)%angle + ANG90)
    call pain_shoot_skull(mo, mobjs(mo)%angle + ANG180)
    call pain_shoot_skull(mo, mobjs(mo)%angle + ANG270)
  end procedure a_pain_elemental_death

  ! ---------------------------------------------------------------- 06 sec. 7
  module procedure a_pain_sound
    if (mobjinfo(mobjs(mo)%type)%painsound /= 0) call s_startsound(mo, mobjinfo(mobjs(mo)%type)%painsound)
  end procedure a_pain_sound

  module procedure a_become_passable
    mobjs(mo)%flags = iand(mobjs(mo)%flags, not(MF_SOLID))
  end procedure a_become_passable

  module procedure a_death_cry
    integer(int32) :: sound
    sound = mobjinfo(mobjs(mo)%type)%deathsound
    select case (sound)
    case (0)
      return
    case (SFX_PODTH1, SFX_PODTH2, SFX_PODTH3)
      sound = SFX_PODTH1 + mod(p_random(), 3)
    case (SFX_BGDTH1, SFX_BGDTH2)
      sound = SFX_BGDTH1 + mod(p_random(), 2)
    end select
    if (mobjs(mo)%type == MT_SPIDER_MASTERMIND .or. mobjs(mo)%type == MT_CYBERDEMON) then
      call s_startsound(0, sound)
    else
      call s_startsound(mo, sound)
    end if
  end procedure a_death_cry

  module procedure a_gib_sound
    call s_startsound(mo, SFX_SLOP)
  end procedure a_gib_sound

  module procedure a_player_death_cry
    integer(int32) :: sound
    sound = SFX_PLDETH
    if (gamemode == GM_COMMERCIAL .and. mobjs(mo)%health < -50) sound = SFX_PDIEHI
    call s_startsound(mo, sound)
  end procedure a_player_death_cry

  module procedure a_explode
    call p_radiusattack(mo, mobjs(mo)%target, 128)
  end procedure a_explode

  ! ---------------------------------------------------------------- 06 sec. 7.1 / 16.5.2
  !> is there another object of type `type` (other than mo) with health left?
  logical function other_alive(mo) result(yes)
    integer(int32), intent(in) :: mo
    integer(int32) :: t, m
    yes = .false.
    t = th_next_mobj(0)
    do while (t /= 0)
      m = th_ref(t)
      if (m /= mo .and. mobjs(m)%type == mobjs(mo)%type .and. mobjs(m)%health > 0) then
        yes = .true.
        return
      end if
      t = th_next_mobj(t)
    end do
  end function other_alive

  module procedure a_last_boss
    integer(int32) :: ty, i, r
    logical :: alive
    ty = mobjs(mo)%type
    if (gamemode == GM_COMMERCIAL) then
      if (gamemap /= 7) return
      if (ty /= MT_MANCUBUS .and. ty /= MT_ARACHNOTRON) return
    else if (gameversion >= GV_ULTIMATE) then
      select case (gameepisode)
      case (1)
        if (gamemap /= 8) return
        if (ty /= MT_BARON) return
      case (2)
        if (gamemap /= 8) return
        if (ty /= MT_CYBERDEMON) return
      case (3)
        if (gamemap /= 8) return
        if (ty /= MT_SPIDER_MASTERMIND) return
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
    alive = .false.
    do i = 0, MAXPLAYERS - 1
      if (playeringame(i) .and. players(i)%health > 0) alive = .true.
    end do
    if (.not. alive) return
    if (other_alive(mo)) return
    if (gamemode == GM_COMMERCIAL) then
      if (gamemap == 7) then
        if (ty == MT_MANCUBUS) then
          r = junk_floor(666, FL_LOWERFLOORTOLOWEST)
          return
        end if
        if (ty == MT_ARACHNOTRON) then
          r = junk_floor(667, FL_RAISETOTEXTURE)
          return
        end if
      end if
    else
      select case (gameepisode)
      case (1)
        r = junk_floor(666, FL_LOWERFLOORTOLOWEST)
        return
      case (4)
        select case (gamemap)
        case (6)
          r = junk_door(666, DR_BLAZEOPEN)
          return
        case (8)
          r = junk_floor(666, FL_LOWERFLOORTOLOWEST)
          return
        end select
      end select
    end if
    call exit_level()
  end procedure a_last_boss

  module procedure a_last_keen
    integer(int32) :: r
    call a_become_passable(mo)
    if (other_alive(mo)) return
    r = junk_door(666, DR_OPEN)
  end procedure a_last_keen

  ! ---------------------------------------------------------------- 06 sec. 8 Icon of Sin
  module procedure a_icon_wakes
    integer(int32) :: t, m
    numbraintargets = 0
    braintargeton = 0
    if (.not. allocated(braintargets)) allocate (braintargets(32))
    t = th_next_mobj(0)
    do while (t /= 0)
      m = th_ref(t)
      if (mobjs(m)%type == MT_CUBE_TARGET) then
        if (numbraintargets >= size(braintargets)) call grow(braintargets)
        numbraintargets = numbraintargets + 1
        braintargets(numbraintargets) = m
      end if
      t = th_next_mobj(t)
    end do
    call s_startsound(0, SFX_BOSSIT)
  contains
    subroutine grow(a)
      integer(int32), allocatable, intent(inout) :: a(:)
      integer(int32), allocatable :: b(:)
      allocate (b(2 * size(a)))
      b = 0
      b(1:size(a)) = a
      call move_alloc(b, a)
    end subroutine grow
  end procedure a_icon_wakes

  module procedure a_icon_pain
    call s_startsound(0, SFX_BOSPN)
  end procedure a_icon_pain

  !> one explosion of the dying Icon: height draw, rocket, momentum draw, state, duration draw
  subroutine icon_explosion(x, y)
    integer(int32), intent(in) :: x, y
    integer(int32) :: z, th
    z = 128 + p_random() * 2 * FRACUNIT
    th = p_spawnmobj(x, y, z, MT_ROCKET)
    mobjs(th)%momz = p_random() * 512
    call setstate(th, S_ICON_EXPLOSION_1)
    mobjs(th)%tics = mobjs(th)%tics - iand(p_random(), 7)
    if (mobjs(th)%tics < 1) mobjs(th)%tics = 1
  end subroutine icon_explosion

  module procedure a_icon_death_explosions
    integer(int32) :: x, y
    x = mobjs(mo)%x - 196 * FRACUNIT
    do while (x < mobjs(mo)%x + 320 * FRACUNIT)
      y = mobjs(mo)%y - 320 * FRACUNIT
      call icon_explosion(x, y)
      x = x + 8 * FRACUNIT
    end do
    call s_startsound(0, SFX_BOSDTH)
  end procedure a_icon_death_explosions

  module procedure a_icon_ends_level
    call exit_level()
  end procedure a_icon_ends_level

  module procedure a_icon_explosion_again
    integer(int32) :: x
    x = mobjs(mo)%x + p_subrandom() * 2048
    call icon_explosion(x, mobjs(mo)%y)
  end procedure a_icon_explosion_again

  module procedure a_spit_cube
    integer(int32) :: targ, newmobj, st, q
    brain_easy = .not. brain_easy
    if (gameskill <= SK_EASY .and. .not. brain_easy) return
    if (numbraintargets <= 0) return       ! decision 24
    targ = braintargets(braintargeton + 1)
    braintargeton = mod(braintargeton + 1, numbraintargets)
    newmobj = p_spawnmissile(mo, targ, MT_SPAWN_CUBE)
    mobjs(newmobj)%target = targ
    st = states(mobjs(newmobj)%state)%tics
    if (mobjs(newmobj)%momy /= 0 .and. st /= 0) then
      q = (mobjs(targ)%y - mobjs(mo)%y) / mobjs(newmobj)%momy
      mobjs(newmobj)%reactiontime = q / st
    else
      mobjs(newmobj)%reactiontime = 0       ! undefined in the original
    end if
    call s_startsound(0, SFX_BOSPIT)
  end procedure a_spit_cube

  module procedure a_cube_flies
    integer(int32) :: targ, fog, r, ty, newmobj
    logical :: ok
    mobjs(mo)%reactiontime = mobjs(mo)%reactiontime - 1
    if (mobjs(mo)%reactiontime /= 0) return
    targ = mobjs(mo)%target
    if (targ == 0) targ = dummy_mobj()
    fog = p_spawnmobj(mobjs(targ)%x, mobjs(targ)%y, mobjs(targ)%z, MT_SPAWN_FIRE)
    call s_startsound(fog, SFX_TELEPT)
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
    newmobj = p_spawnmobj(mobjs(targ)%x, mobjs(targ)%y, mobjs(targ)%z, ty)
    if (p_lookforplayers(newmobj, .true.)) call setstate(newmobj, mobjinfo(mobjs(newmobj)%type)%seestate)
    ok = p_teleportmove(newmobj, mobjs(newmobj)%x, mobjs(newmobj)%y)
    call p_removemobj(mo)
  end procedure a_cube_flies

  module procedure a_cube_flies_with_sound
    call s_startsound(mo, SFX_BOSCUB)
    call a_cube_flies(mo)
  end procedure a_cube_flies_with_sound

  ! ---------------------------------------------------------------- 06 sec. 5.1 fast monsters
  module procedure p_applyfastmonsters
    integer(int32) :: i
    if (fastparm .or. (skill == SK_NIGHTMARE .and. gameskill /= SK_NIGHTMARE)) then
      do i = 477, 489
        states(i)%tics = sar(states(i)%tics, 1)
      end do
      mobjinfo(MT_BARON_SHOT)%speed = 20 * FRACUNIT
      mobjinfo(MT_CACODEMON_SHOT)%speed = 20 * FRACUNIT
      mobjinfo(MT_IMP_SHOT)%speed = 20 * FRACUNIT
    else if (skill /= SK_NIGHTMARE .and. gameskill == SK_NIGHTMARE) then
      do i = 477, 489
        states(i)%tics = shiftl(states(i)%tics, 1)
      end do
      mobjinfo(MT_BARON_SHOT)%speed = 15 * FRACUNIT
      mobjinfo(MT_CACODEMON_SHOT)%speed = 10 * FRACUNIT
      mobjinfo(MT_IMP_SHOT)%speed = 10 * FRACUNIT
    end if
  end procedure p_applyfastmonsters

end submodule p_enemy
