! ---- chapter 06: monsters, with the Stealth variant (VARIANT §2-§4) ----

  ! VARIANT §2: does monster m notice player body b?
  logical function P_Notice(m, b, ahead)
    integer, intent(in) :: m, b
    logical, intent(in) :: ahead
    integer :: p, dist, range, an
    P_Notice = .false.
    p = mobjs(b)%player - 1
    if (p < 0) return
    if (players(p)%health <= 0) return
    if (.not. P_CheckSight(m, b)) return
    dist = P_AproxDistance(mobjs(b)%x - mobjs(m)%x, mobjs(b)%y - mobjs(m)%y)
    if (dist <= 64 * FRACUNIT) then
      P_Notice = .true.
      return
    end if
    range = P_SightRange(p)
    if (ahead) then
      an = R_PointToAngle2(mobjs(m)%x, mobjs(m)%y, mobjs(b)%x, mobjs(b)%y) - mobjs(m)%angle
      if (ugt(an, ANG180)) an = -an
      if (ult(an, ANG45)) then
        continue
      else if (ult(an, ANG90)) then
        range = (range / FRACUNIT / 2) * FRACUNIT
      else
        range = 0
      end if
    end if
    P_Notice = dist < range
    if (stealth_log .and. .not. P_Notice) write(0,'(a,i0,a,i0,a,i0,a,i0,a,l1)') 'STEALTH tic ', leveltime, &
         ' notice-fail mobj ', m, ' dist ', dist / FRACUNIT, ' range ', range / FRACUNIT, ' ahead ', ahead
    if (stealth_log .and. P_Notice) write(0,'(a,i0,a,i0,a,i0,a,i0,a,l1)') 'STEALTH tic ', leveltime, &
         ' notice mobj ', m, ' dist ', dist / FRACUNIT, ' range ', range / FRACUNIT, ' ahead ', ahead
  end function

  ! sight of a monster's target: noticing for a player's body, plain sight otherwise
  logical function can_see(m, t)
    integer, intent(in) :: m, t
    if (t == 0) then
      can_see = .false.
    else if (mobjs(t)%player /= 0) then
      can_see = P_Notice(m, t, .false.)
    else
      can_see = P_CheckSight(m, t)
    end if
  end function

  ! ---- §1 and VARIANT §3: noise ----
  recursive subroutine P_RecursiveSound(sec, soundblocks)
    integer, intent(in) :: sec, soundblocks
    integer :: i, ld, other, f, b, otop, obot
    if (sectors(sec)%noiseshot == soundtarget_shot .and. sectors(sec)%soundtraversed <= soundblocks + 1) return
    sectors(sec)%noiseshot = soundtarget_shot
    sectors(sec)%soundtraversed = soundblocks + 1
    do i = 0, sectors(sec)%linecount - 1
      ld = linebuffer(sectors(sec)%firstline + i)
      if (iand(lines(ld)%flags, ML_TWOSIDED) == 0) cycle
      f = lines(ld)%frontsector; b = lines(ld)%backsector
      if (b < 0) cycle
      otop = min(sectors(f)%ceilingheight, sectors(b)%ceilingheight)
      obot = max(sectors(f)%floorheight, sectors(b)%floorheight)
      if (otop - obot <= 0) cycle
      if (sides(lines(ld)%sidenum(0))%sector == sec) then
        other = sides(lines(ld)%sidenum(1))%sector
      else
        other = sides(lines(ld)%sidenum(0))%sector
      end if
      if (iand(lines(ld)%flags, ML_SOUNDBLOCK) /= 0) then
        if (soundblocks == 0) call P_RecursiveSound(other, 1)
      else
        call P_RecursiveSound(other, soundblocks)
      end if
    end do
  end subroutine

  subroutine P_NoiseAlert(target, emitter)
    integer, intent(in) :: target, emitter
    integer :: o, reach, dist, sec, p, r
    soundtarget_shot = soundtarget_shot + 1
    call P_RecursiveSound(mobjs(emitter)%sector, 0)
    p = mobjs(target)%player - 1
    if (p < 0) return
    select case (players(p)%readyweapon)
    case (WP_FIST)
      reach = 0
    case (WP_CHAINSAW)
      reach = 384
    case (WP_PISTOL)
      reach = 640
    case (WP_PLASMA)
      reach = 768
    case (WP_BFG)
      reach = 1536
    case default
      reach = 1024
    end select
    do o = 1, nummobjs
      if (mobjs(o)%removed) cycle
      if (mobjs(o)%health <= 0) cycle
      if (st_action(mobjs(o)%state) /= A_look_for_a_target) cycle
      sec = mobjs(o)%sector
      if (sectors(sec)%noiseshot /= soundtarget_shot) cycle
      r = reach
      if (sectors(sec)%soundtraversed == 2) r = reach / 2
      dist = P_AproxDistance(mobjs(o)%x - mobjs(target)%x, mobjs(o)%y - mobjs(target)%y)
      if (dist < r * FRACUNIT) then
        call set_target(o, target)
        if (stealth_log) write(0,'(a,i0,a,i0,a,i0,a,i0,a,i0)') 'STEALTH tic ', leveltime, ' hear mobj ', o, &
             ' dist ', dist / FRACUNIT, ' reach ', r, ' noise ', sectors(sec)%soundtraversed
      else if (stealth_log) then
        write(0,'(a,i0,a,i0,a,i0,a,i0)') 'STEALTH tic ', leveltime, ' hear-fail mobj ', o, ' dist ', dist / FRACUNIT, &
             ' reach ', r
      end if
    end do
  end subroutine

  ! ---- §3 ----
  logical function P_CheckMeleeRange(actor)
    integer, intent(in) :: actor
    integer :: pl, dist
    P_CheckMeleeRange = .false.
    pl = mobjs(actor)%target
    if (pl == 0) return
    dist = P_AproxDistance(mobjs(pl)%x - mobjs(actor)%x, mobjs(pl)%y - mobjs(actor)%y)
    if (dist >= MELEERANGE - 20 * FRACUNIT + mi_radius(mobjs(pl)%type)) return
    if (.not. can_see(actor, pl)) return
    P_CheckMeleeRange = .true.
  end function

  logical function P_CheckMissileRange(actor)
    integer, intent(in) :: actor
    integer :: dist, t, tg
    P_CheckMissileRange = .false.
    tg = mobjs(actor)%target
    if (.not. can_see(actor, tg)) return
    if (iand(mobjs(actor)%flags, MF_JUST_HURT) /= 0) then
      mobjs(actor)%flags = iand(mobjs(actor)%flags, not(MF_JUST_HURT))
      P_CheckMissileRange = .true.
      return
    end if
    if (mobjs(actor)%reactiontime /= 0) return
    t = mobjs(actor)%type
    dist = P_AproxDistance(mobjs(actor)%x - mobjs(tg)%x, mobjs(actor)%y - mobjs(tg)%y) - 64 * FRACUNIT
    if (mi_meleestate(t) == 0) dist = dist - 128 * FRACUNIT
    dist = shifta(dist, FRACBITS)
    if (t == MT_ARCH_VILE) then
      if (dist > 14 * 64) return
    end if
    if (t == MT_REVENANT) then
      if (dist < 196) return
      dist = shifta(dist, 1)
    end if
    if (t == MT_CYBERDEMON .or. t == MT_SPIDER_MASTERMIND .or. t == MT_LOST_SOUL) dist = shifta(dist, 1)
    if (dist > 200) dist = 200
    if (t == MT_CYBERDEMON .and. dist > 160) dist = 160
    if (P_Random() < dist) return
    P_CheckMissileRange = .true.
  end function

  ! ---- §4 ----
  logical function P_Move(actor)
    integer, intent(in) :: actor
    integer :: tryx, tryy, d, ld
    logical :: good
    integer, parameter :: xspeed(0:7) = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000]
    integer, parameter :: yspeed(0:7) = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000]
    P_Move = .false.
    d = mobjs(actor)%movedir
    if (d == 8) return
    if (d > 8 .or. d < 0) call I_Error('Weird actor->movedir!')
    tryx = mobjs(actor)%x + mi_speed(mobjs(actor)%type) * xspeed(d)
    tryy = mobjs(actor)%y + mi_speed(mobjs(actor)%type) * yspeed(d)
    if (.not. P_TryMove(actor, tryx, tryy)) then
      if (iand(mobjs(actor)%flags, MF_FLOATS) /= 0 .and. floatok) then
        if (mobjs(actor)%z < tmfloorz) then
          mobjs(actor)%z = mobjs(actor)%z + 4 * FRACUNIT
        else
          mobjs(actor)%z = mobjs(actor)%z - 4 * FRACUNIT
        end if
        mobjs(actor)%flags = ior(mobjs(actor)%flags, MF_ADJUSTING_HEIGHT)
        P_Move = .true.
        return
      end if
      if (numspechit <= 0) return
      mobjs(actor)%movedir = 8
      good = .false.
      do while (numspechit > 0)
        numspechit = numspechit - 1
        ld = spechit(numspechit + 1)
        if (P_UseSpecialLine(actor, ld, 0)) good = .true.
      end do
      numspechit = -1
      P_Move = good
      return
    end if
    mobjs(actor)%flags = iand(mobjs(actor)%flags, not(MF_ADJUSTING_HEIGHT))
    if (iand(mobjs(actor)%flags, MF_FLOATS) == 0) mobjs(actor)%z = mobjs(actor)%floorz
    P_Move = .true.
  end function

  logical function P_TryWalk(actor)
    integer, intent(in) :: actor
    P_TryWalk = .false.
    if (.not. P_Move(actor)) return
    mobjs(actor)%movecount = iand(P_Random(), 15)
    P_TryWalk = .true.
  end function

  subroutine P_NewChaseDir(actor)
    integer, intent(in) :: actor
    integer :: olddir, turnaround, deltax, deltay, d1, d2, tdir, tg, idx, r
    integer, parameter :: opposite(0:8) = [4, 5, 6, 7, 0, 1, 2, 3, 8]
    integer, parameter :: diags(0:3) = [3, 1, 5, 7]
    tg = mobjs(actor)%target
    if (tg == 0) call I_Error('P_NewChaseDir: called with no target')
    olddir = mobjs(actor)%movedir
    turnaround = opposite(olddir)
    deltax = mobjs(tg)%x - mobjs(actor)%x
    deltay = mobjs(tg)%y - mobjs(actor)%y
    if (deltax > 10 * FRACUNIT) then
      d1 = 0
    else if (deltax < -10 * FRACUNIT) then
      d1 = 4
    else
      d1 = 8
    end if
    if (deltay < -10 * FRACUNIT) then
      d2 = 6
    else if (deltay > 10 * FRACUNIT) then
      d2 = 2
    else
      d2 = 8
    end if
    if (d1 /= 8 .and. d2 /= 8) then
      idx = 0
      if (deltay < 0) idx = 2
      if (deltax > 0) idx = idx + 1
      mobjs(actor)%movedir = diags(idx)
      if (mobjs(actor)%movedir /= turnaround) then
        if (P_TryWalk(actor)) return
      end if
    end if
    r = P_Random()
    if (r > 200 .or. abs(deltay) > abs(deltax)) then
      tdir = d1; d1 = d2; d2 = tdir
    end if
    if (d1 == turnaround) d1 = 8
    if (d2 == turnaround) d2 = 8
    if (d1 /= 8) then
      mobjs(actor)%movedir = d1
      if (P_TryWalk(actor)) return
    end if
    if (d2 /= 8) then
      mobjs(actor)%movedir = d2
      if (P_TryWalk(actor)) return
    end if
    if (olddir /= 8) then
      mobjs(actor)%movedir = olddir
      if (P_TryWalk(actor)) return
    end if
    if (iand(P_Random(), 1) /= 0) then
      do tdir = 0, 7
        if (tdir /= turnaround) then
          mobjs(actor)%movedir = tdir
          if (P_TryWalk(actor)) return
        end if
      end do
    else
      do tdir = 7, 0, -1
        if (tdir /= turnaround) then
          mobjs(actor)%movedir = tdir
          if (P_TryWalk(actor)) return
        end if
      end do
    end if
    if (turnaround /= 8) then
      mobjs(actor)%movedir = turnaround
      if (P_TryWalk(actor)) return
    end if
    mobjs(actor)%movedir = 8
  end subroutine

  ! ---- §2.1 with noticing ----
  logical function P_LookForPlayers(actor, allaround)
    integer, intent(in) :: actor
    logical, intent(in) :: allaround
    integer :: c, stop, mo
    P_LookForPlayers = .false.
    c = 0
    stop = iand(mobjs(actor)%lastlook - 1, 3)
    do
      if (playeringame(mobjs(actor)%lastlook)) then
        if (c == 2 .or. mobjs(actor)%lastlook == stop) return
        c = c + 1
        mo = players(mobjs(actor)%lastlook)%mo
        if (mo /= 0) then
          if (P_Notice(actor, mo, .not. allaround)) then
            call set_target(actor, mo)
            P_LookForPlayers = .true.
            return
          end if
        end if
      end if
      mobjs(actor)%lastlook = iand(mobjs(actor)%lastlook + 1, 3)
    end do
  end function

  ! ---- §2 with VARIANT §3 waking ----
  subroutine A_Look(actor)
    integer, intent(in) :: actor
    integer :: targ, snd, t
    logical :: wake
    mobjs(actor)%threshold = 0
    targ = mobjs(actor)%target
    wake = .false.
    if (targ /= 0) then
      if (iand(mobjs(targ)%flags, MF_SHOOTABLE) /= 0) then
        if (iand(mobjs(actor)%flags, MF_AMBUSH) /= 0) then
          wake = can_see(actor, targ)
          if (stealth_log) write(0,'(a,i0,a,i0,a,l1)') 'STEALTH tic ', leveltime, ' ambush-wake-check mobj ', actor, &
               ' wake ', wake
        else
          wake = .true.
        end if
      end if
    end if
    if (.not. wake) then
      if (.not. P_LookForPlayers(actor, .false.)) return
    end if
    t = mobjs(actor)%type
    if (mi_seesound(t) /= 0) then
      snd = mi_seesound(t)
      if (snd >= sfx_posit1 .and. snd <= sfx_posit3) then
        snd = sfx_posit1 + mod(P_Random(), 3)
      else if (snd == sfx_bgsit1 .or. snd == sfx_bgsit2) then
        snd = sfx_bgsit1 + mod(P_Random(), 2)
      end if
      if (t == MT_SPIDER_MASTERMIND .or. t == MT_CYBERDEMON) then
        call S_StartSound(0, snd)
      else
        call S_StartSound(actor, snd)
      end if
    end if
    call set_state_void(actor, mi_seestate(t))
  end subroutine

  ! ---- §5 with VARIANT §4 ----
  subroutine Chase_Act(actor)
    integer, intent(in) :: actor
    integer :: delta, t, tg
    t = mobjs(actor)%type
    if (mobjs(actor)%reactiontime /= 0) mobjs(actor)%reactiontime = mobjs(actor)%reactiontime - 1
    if (mobjs(actor)%threshold /= 0) then
      tg = mobjs(actor)%target
      if (tg == 0) then
        mobjs(actor)%threshold = 0
      else if (mobjs(tg)%health <= 0) then
        mobjs(actor)%threshold = 0
      else
        mobjs(actor)%threshold = mobjs(actor)%threshold - 1
      end if
    end if
    if (mobjs(actor)%movedir < 8) then
      mobjs(actor)%angle = iand(mobjs(actor)%angle, ishft(7, 29))
      delta = mobjs(actor)%angle - ishft(mobjs(actor)%movedir, 29)
      if (delta > 0) then
        mobjs(actor)%angle = mobjs(actor)%angle - ANG45
      else if (delta < 0) then
        mobjs(actor)%angle = mobjs(actor)%angle + ANG45
      end if
    end if
    tg = mobjs(actor)%target
    if (tg == 0) then
      if (P_LookForPlayers(actor, .true.)) return
      call set_state_void(actor, mi_spawnstate(t))
      return
    end if
    if (iand(mobjs(tg)%flags, MF_SHOOTABLE) == 0) then
      if (P_LookForPlayers(actor, .true.)) return
      call set_state_void(actor, mi_spawnstate(t))
      return
    end if
    ! Stealth: losing the player
    if (mobjs(tg)%player /= 0) then
      if (P_Notice(actor, tg, .false.)) then
        mobjs(actor)%lastseen = leveltime
      else if (leveltime - mobjs(actor)%lastseen >= 175) then
        mobjs(actor)%target = 0
        if (stealth_log) write(0,'(a,i0,a,i0)') 'STEALTH tic ', leveltime, ' giveup mobj ', actor
        call set_state_void(actor, mi_spawnstate(t))
        return
      end if
    end if
    if (iand(mobjs(actor)%flags, MF_JUST_ATTACKED) /= 0) then
      mobjs(actor)%flags = iand(mobjs(actor)%flags, not(MF_JUST_ATTACKED))
      if (gameskill /= 4 .and. .not. fastparm) call P_NewChaseDir(actor)
      return
    end if
    if (mi_meleestate(t) /= 0) then
      if (P_CheckMeleeRange(actor)) then
        if (mi_attacksound(t) /= 0) call S_StartSound(actor, mi_attacksound(t))
        call set_state_void(actor, mi_meleestate(t))
        return
      end if
    end if
    if (mi_missilestate(t) /= 0) then
      if (.not. (gameskill < 4 .and. .not. fastparm .and. mobjs(actor)%movecount /= 0)) then
        if (P_CheckMissileRange(actor)) then
          call set_state_void(actor, mi_missilestate(t))
          mobjs(actor)%flags = ior(mobjs(actor)%flags, MF_JUST_ATTACKED)
          return
        end if
      end if
    end if
    if (netgame .and. mobjs(actor)%threshold == 0) then
      if (.not. can_see(actor, mobjs(actor)%target)) then
        if (P_LookForPlayers(actor, .true.)) return
      end if
    end if
    mobjs(actor)%movecount = mobjs(actor)%movecount - 1
    if (mobjs(actor)%movecount < 0) then
      call P_NewChaseDir(actor)
    else if (.not. P_Move(actor)) then
      call P_NewChaseDir(actor)
    end if
    if (mi_activesound(t) /= 0) then
      if (P_Random() < 3) call S_StartSound(actor, mi_activesound(t))
    end if
  end subroutine

  ! ---- §6 ----
  subroutine A_FaceTarget(actor)
    integer, intent(in) :: actor
    integer :: tg
    tg = mobjs(actor)%target
    if (tg == 0) return
    mobjs(actor)%flags = iand(mobjs(actor)%flags, not(MF_AMBUSH))
    mobjs(actor)%angle = R_PointToAngle2(mobjs(actor)%x, mobjs(actor)%y, mobjs(tg)%x, mobjs(tg)%y)
    if (iand(mobjs(tg)%flags, MF_SHADOWED) /= 0) mobjs(actor)%angle = mobjs(actor)%angle + pspread() * 2097152
  end subroutine

  subroutine monster_bullets(actor, n, sound_first)
    integer, intent(in) :: actor, n
    logical, intent(in) :: sound_first
    integer :: bangle, slope, i, angle, damage
    if (mobjs(actor)%target == 0) return
    if (sound_first) call S_StartSound(actor, sfx_shotgn)
    call A_FaceTarget(actor)
    bangle = mobjs(actor)%angle
    slope = P_AimLineAttack(actor, bangle, MISSILERANGE)
    if (.not. sound_first) call S_StartSound(actor, sfx_pistol)
    do i = 1, n
      angle = bangle + pspread() * 1048576
      damage = (mod(P_Random(), 5) + 1) * 3
      call P_LineAttack(actor, angle, MISSILERANGE, slope, damage)
    end do
  end subroutine

  subroutine Mon_Refire(actor, chance)
    integer, intent(in) :: actor, chance
    integer :: tg
    call A_FaceTarget(actor)
    if (P_Random() < chance) return
    tg = mobjs(actor)%target
    if (tg == 0) then
      call set_state_void(actor, mi_seestate(mobjs(actor)%type))
    else if (mobjs(tg)%health <= 0 .or. .not. can_see(actor, tg)) then
      call set_state_void(actor, mi_seestate(mobjs(actor)%type))
    end if
  end subroutine

  subroutine melee_or_missile(actor, face, snd, sides, mult, mtype, snd_after)
    integer, intent(in) :: actor, snd, sides, mult, mtype
    logical, intent(in) :: face, snd_after
    integer :: damage, m
    if (mobjs(actor)%target == 0) return
    if (face) call A_FaceTarget(actor)
    if (P_CheckMeleeRange(actor)) then
      if (snd /= 0 .and. .not. snd_after) call S_StartSound(actor, snd)
      damage = (mod(P_Random(), sides) + 1) * mult
      if (snd /= 0 .and. snd_after) call S_StartSound(actor, snd)
      call P_DamageMobj(mobjs(actor)%target, actor, actor, damage)
      return
    end if
    if (mtype >= 0) m = P_SpawnMissile(actor, mobjs(actor)%target, mtype)
  end subroutine

  subroutine A_SkelMissile(actor)
    integer, intent(in) :: actor
    integer :: mo
    if (mobjs(actor)%target == 0) return
    call A_FaceTarget(actor)
    mobjs(actor)%z = mobjs(actor)%z + 16 * FRACUNIT
    mo = P_SpawnMissile(actor, mobjs(actor)%target, MT_REVENANT_MISSILE)
    mobjs(actor)%z = mobjs(actor)%z - 16 * FRACUNIT
    mobjs(mo)%x = mobjs(mo)%x + mobjs(mo)%momx
    mobjs(mo)%y = mobjs(mo)%y + mobjs(mo)%momy
    mobjs(mo)%tracer = mobjs(actor)%target
  end subroutine

  subroutine A_Tracer(actor)
    integer, intent(in) :: actor
    integer :: th, dest, exact, dist, slope, sp
    integer, parameter :: TRACEANGLE = 201326592
    if (iand(gametic, 3) /= 0) return
    call P_SpawnPuff(mobjs(actor)%x, mobjs(actor)%y, mobjs(actor)%z)
    th = P_SpawnMobj(mobjs(actor)%x - mobjs(actor)%momx, mobjs(actor)%y - mobjs(actor)%momy, mobjs(actor)%z, MT_SMOKE)
    mobjs(th)%momz = FRACUNIT
    call shorten_tics(th)
    dest = mobjs(actor)%tracer
    if (dest == 0) return
    if (mobjs(dest)%health <= 0) return
    exact = R_PointToAngle2(mobjs(actor)%x, mobjs(actor)%y, mobjs(dest)%x, mobjs(dest)%y)
    if (exact /= mobjs(actor)%angle) then
      if (ugt(exact - mobjs(actor)%angle, ANG180)) then
        mobjs(actor)%angle = mobjs(actor)%angle - TRACEANGLE
        if (ult(exact - mobjs(actor)%angle, ANG180)) mobjs(actor)%angle = exact
      else
        mobjs(actor)%angle = mobjs(actor)%angle + TRACEANGLE
        if (ugt(exact - mobjs(actor)%angle, ANG180)) mobjs(actor)%angle = exact
      end if
    end if
    exact = ishft(mobjs(actor)%angle, -ANGLETOFINESHIFT)
    sp = mi_speed(mobjs(actor)%type)
    mobjs(actor)%momx = fixmul(sp, finecosine(exact))
    mobjs(actor)%momy = fixmul(sp, finesine(exact))
    dist = P_AproxDistance(mobjs(dest)%x - mobjs(actor)%x, mobjs(dest)%y - mobjs(actor)%y)
    dist = dist / sp
    if (dist < 1) dist = 1
    slope = (mobjs(dest)%z + 40 * FRACUNIT - mobjs(actor)%z) / dist
    if (slope < mobjs(actor)%momz) then
      mobjs(actor)%momz = mobjs(actor)%momz - FRACUNIT / 8
    else
      mobjs(actor)%momz = mobjs(actor)%momz + FRACUNIT / 8
    end if
  end subroutine

  subroutine turn_missile(mo, delta)
    integer, intent(in) :: mo, delta
    integer :: an, sp
    mobjs(mo)%angle = mobjs(mo)%angle + delta
    an = ishft(mobjs(mo)%angle, -ANGLETOFINESHIFT)
    sp = mi_speed(mobjs(mo)%type)
    mobjs(mo)%momx = fixmul(sp, finecosine(an))
    mobjs(mo)%momy = fixmul(sp, finesine(an))
  end subroutine

  subroutine A_FatAttack(actor, volley)
    integer, intent(in) :: actor, volley
    integer :: mo, tg
    integer, parameter :: FATSPREAD = 134217728
    call A_FaceTarget(actor)
    tg = mobjs(actor)%target
    select case (volley)
    case (1)
      mobjs(actor)%angle = mobjs(actor)%angle + FATSPREAD
      mo = P_SpawnMissile(actor, tg, MT_MANCUBUS_SHOT)
      mo = P_SpawnMissile(actor, tg, MT_MANCUBUS_SHOT)
      call turn_missile(mo, FATSPREAD)
    case (2)
      mobjs(actor)%angle = mobjs(actor)%angle - FATSPREAD
      mo = P_SpawnMissile(actor, tg, MT_MANCUBUS_SHOT)
      mo = P_SpawnMissile(actor, tg, MT_MANCUBUS_SHOT)
      call turn_missile(mo, -2 * FATSPREAD)
    case (3)
      mo = P_SpawnMissile(actor, tg, MT_MANCUBUS_SHOT)
      call turn_missile(mo, -FATSPREAD / 2)
      mo = P_SpawnMissile(actor, tg, MT_MANCUBUS_SHOT)
      call turn_missile(mo, FATSPREAD / 2)
    end select
  end subroutine

  ! ---- §6.6 arch-vile ----
  logical function PIT_VileCheck(thing)
    integer, intent(in) :: thing
    integer :: maxdist
    logical :: check
    PIT_VileCheck = .true.
    if (iand(mobjs(thing)%flags, MF_CORPSE) == 0) return
    if (mobjs(thing)%tics /= -1) return
    if (mi_raisestate(mobjs(thing)%type) == 0) return
    maxdist = mi_radius(mobjs(thing)%type) + mi_radius(MT_ARCH_VILE)
    if (abs(mobjs(thing)%x - viletryx) > maxdist .or. abs(mobjs(thing)%y - viletryy) > maxdist) return
    corpsehit = thing
    mobjs(thing)%momx = 0; mobjs(thing)%momy = 0
    mobjs(thing)%height = ishft(mobjs(thing)%height, 2)
    check = P_CheckPosition(thing, mobjs(thing)%x, mobjs(thing)%y)
    mobjs(thing)%height = shifta(mobjs(thing)%height, 2)
    if (.not. check) return
    PIT_VileCheck = .false.
  end function

  subroutine A_VileChase(actor)
    integer, intent(in) :: actor
    integer :: xl, xh, yl, yh, bx, by, temp, t, sp, d
    integer, parameter :: xspeed(0:7) = [FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000, 0, 47000]
    integer, parameter :: yspeed(0:7) = [0, 47000, FRACUNIT, 47000, 0, -47000, -FRACUNIT, -47000]
    d = mobjs(actor)%movedir
    if (d /= 8) then
      sp = mi_speed(mobjs(actor)%type)
      viletryx = mobjs(actor)%x + sp * xspeed(d)
      viletryy = mobjs(actor)%y + sp * yspeed(d)
      xl = shifta(viletryx - bmaporgx - MAXRADIUS * 2, MAPBLOCKSHIFT)
      xh = shifta(viletryx - bmaporgx + MAXRADIUS * 2, MAPBLOCKSHIFT)
      yl = shifta(viletryy - bmaporgy - MAXRADIUS * 2, MAPBLOCKSHIFT)
      yh = shifta(viletryy - bmaporgy + MAXRADIUS * 2, MAPBLOCKSHIFT)
      vileobj = actor
      do bx = xl, xh
        do by = yl, yh
          if (.not. P_BlockThingsIterator(bx, by, CB_VILECHECK)) then
            temp = mobjs(actor)%target
            mobjs(actor)%target = corpsehit
            call A_FaceTarget(actor)
            mobjs(actor)%target = temp
            call set_state_void(actor, S_ARCH_VILE_HEAL_1)
            call S_StartSound(corpsehit, sfx_slop)
            t = mobjs(corpsehit)%type
            call set_state_void(corpsehit, mi_raisestate(t))
            mobjs(corpsehit)%height = ishft(mobjs(corpsehit)%height, 2)
            mobjs(corpsehit)%flags = mi_flags(t)
            mobjs(corpsehit)%health = mi_spawnhealth(t)
            mobjs(corpsehit)%target = 0
            return
          end if
        end do
      end do
    end if
    call Chase_Act(actor)
  end subroutine

  subroutine A_Fire(actor)
    integer, intent(in) :: actor
    integer :: dest, an
    dest = mobjs(actor)%tracer
    if (dest == 0) return
    if (.not. can_see(mobjs(actor)%target, dest)) return
    an = ishft(mobjs(dest)%angle, -ANGLETOFINESHIFT)
    call P_UnsetThingPosition(actor)
    mobjs(actor)%x = mobjs(dest)%x + fixmul(24 * FRACUNIT, finecosine(an))
    mobjs(actor)%y = mobjs(dest)%y + fixmul(24 * FRACUNIT, finesine(an))
    mobjs(actor)%z = mobjs(dest)%z
    call P_SetThingPosition(actor)
  end subroutine

  subroutine A_VileTarget(actor)
    integer, intent(in) :: actor
    integer :: fog, tg
    tg = mobjs(actor)%target
    if (tg == 0) return
    call A_FaceTarget(actor)
    fog = P_SpawnMobj(mobjs(tg)%x, mobjs(tg)%x, mobjs(tg)%z, MT_ARCH_VILE_FIRE)
    mobjs(actor)%tracer = fog
    call set_target(fog, actor)
    mobjs(fog)%tracer = tg
    call A_Fire(fog)
  end subroutine

  subroutine A_VileAttack(actor)
    integer, intent(in) :: actor
    integer :: fire, an, tg
    tg = mobjs(actor)%target
    if (tg == 0) return
    call A_FaceTarget(actor)
    if (.not. can_see(actor, tg)) return
    call S_StartSound(actor, sfx_barexp)
    call P_DamageMobj(tg, actor, actor, 20)
    mobjs(tg)%momz = 1000 * FRACUNIT / mi_mass(mobjs(tg)%type)
    an = ishft(mobjs(actor)%angle, -ANGLETOFINESHIFT)
    fire = mobjs(actor)%tracer
    if (fire == 0) return
    mobjs(fire)%x = mobjs(tg)%x - fixmul(24 * FRACUNIT, finecosine(an))
    mobjs(fire)%y = mobjs(tg)%y - fixmul(24 * FRACUNIT, finesine(an))
    call P_RadiusAttack(fire, actor, 70)
  end subroutine

  ! ---- §6.7, §6.8 ----
  subroutine A_SkullAttack(actor)
    integer, intent(in) :: actor
    integer :: dest, an, dist
    integer, parameter :: SKULLSPEED = 20 * FRACUNIT
    dest = mobjs(actor)%target
    if (dest == 0) return
    mobjs(actor)%flags = ior(mobjs(actor)%flags, MF_CHARGING)
    call S_StartSound(actor, mi_attacksound(mobjs(actor)%type))
    call A_FaceTarget(actor)
    an = ishft(mobjs(actor)%angle, -ANGLETOFINESHIFT)
    mobjs(actor)%momx = fixmul(SKULLSPEED, finecosine(an))
    mobjs(actor)%momy = fixmul(SKULLSPEED, finesine(an))
    dist = P_AproxDistance(mobjs(dest)%x - mobjs(actor)%x, mobjs(dest)%y - mobjs(actor)%y)
    dist = dist / SKULLSPEED
    if (dist < 1) dist = 1
    mobjs(actor)%momz = (mobjs(dest)%z + shifta(mobjs(dest)%height, 1) - mobjs(actor)%z) / dist
  end subroutine

  subroutine A_PainShootSkull(actor, angle)
    integer, intent(in) :: actor, angle
    integer :: cnt, o, an, prestep, x, y, z, nm
    cnt = 0
    do o = 1, nummobjs
      if (.not. mobjs(o)%removed .and. mobjs(o)%type == MT_LOST_SOUL) cnt = cnt + 1
    end do
    if (cnt > 20) return
    an = ishft(angle, -ANGLETOFINESHIFT)
    prestep = 4 * FRACUNIT + 3 * (mi_radius(mobjs(actor)%type) + mi_radius(MT_LOST_SOUL)) / 2
    x = mobjs(actor)%x + fixmul(prestep, finecosine(an))
    y = mobjs(actor)%y + fixmul(prestep, finesine(an))
    z = mobjs(actor)%z + 8 * FRACUNIT
    nm = P_SpawnMobj(x, y, z, MT_LOST_SOUL)
    if (.not. P_TryMove(nm, mobjs(nm)%x, mobjs(nm)%y)) then
      call P_DamageMobj(nm, actor, actor, 10000)
      return
    end if
    call set_target(nm, mobjs(actor)%target)
    call A_SkullAttack(nm)
  end subroutine

  ! ---- §7 ----
  subroutine A_Scream(actor)
    integer, intent(in) :: actor
    integer :: snd, t
    t = mobjs(actor)%type
    snd = mi_deathsound(t)
    if (snd == 0) return
    if (snd >= sfx_podth1 .and. snd <= sfx_podth3) then
      snd = sfx_podth1 + mod(P_Random(), 3)
    else if (snd == sfx_bgdth1 .or. snd == sfx_bgdth2) then
      snd = sfx_bgdth1 + mod(P_Random(), 2)
    end if
    if (t == MT_SPIDER_MASTERMIND .or. t == MT_CYBERDEMON) then
      call S_StartSound(0, snd)
    else
      call S_StartSound(actor, snd)
    end if
  end subroutine

  logical function others_alive(actor)
    integer, intent(in) :: actor
    integer :: o
    others_alive = .true.
    do o = 1, nummobjs
      if (o == actor .or. mobjs(o)%removed) cycle
      if (mobjs(o)%type == mobjs(actor)%type .and. mobjs(o)%health > 0) return
    end do
    others_alive = .false.
  end function

  subroutine A_BossDeath(actor)
    integer, intent(in) :: actor
    integer :: t, i
    logical :: alive
    t = mobjs(actor)%type
    if (gamemode == GM_COMMERCIAL) then
      if (gamemap /= 7) return
      if (t /= MT_MANCUBUS .and. t /= MT_ARACHNOTRON) return
    else if (gameversion >= GV_ULTIMATE) then
      select case (gameepisode)
      case (1)
        if (gamemap /= 8 .or. t /= MT_BARON) return
      case (2)
        if (gamemap /= 8 .or. t /= MT_CYBERDEMON) return
      case (3)
        if (gamemap /= 8 .or. t /= MT_SPIDER_MASTERMIND) return
      case (4)
        if (gamemap == 6) then
          if (t /= MT_CYBERDEMON) return
        else if (gamemap == 8) then
          if (t /= MT_SPIDER_MASTERMIND) return
        else
          return
        end if
      case default
        if (gamemap /= 8) return
      end select
    else
      if (gamemap /= 8) return
      if (t == MT_BARON .and. gameepisode /= 1) return
    end if
    alive = .false.
    do i = 0, 3
      if (playeringame(i)) then
        if (players(i)%health > 0) alive = .true.
      end if
    end do
    if (.not. alive) return
    if (others_alive(actor)) return
    if (gamemode == GM_COMMERCIAL) then
      if (gamemap == 7) then
        if (t == MT_MANCUBUS) then
          call P_BossSpecial(1, 666)
          return
        end if
        if (t == MT_ARACHNOTRON) then
          call P_BossSpecial(2, 667)
          return
        end if
      end if
    else
      select case (gameepisode)
      case (1)
        call P_BossSpecial(1, 666)
        return
      case (4)
        if (gamemap == 6) then
          call P_BossSpecial(3, 666)
          return
        else if (gamemap == 8) then
          call P_BossSpecial(1, 666)
          return
        end if
      end select
    end if
    gameaction = GA_COMPLETED
    secretexit = .false.
  end subroutine

  subroutine A_KeenDie(actor)
    integer, intent(in) :: actor
    mobjs(actor)%flags = iand(mobjs(actor)%flags, not(MF_SOLID))
    if (others_alive(actor)) return
    call P_BossSpecial(4, 666)
  end subroutine

  ! ---- §8 Icon of Sin ----
  subroutine icon_explosion(x, y)
    integer, intent(in) :: x, y
    integer :: z, th
    z = 128 + P_Random() * 2 * FRACUNIT
    th = P_SpawnMobj(x, y, z, MT_ROCKET)
    mobjs(th)%momz = P_Random() * 512
    call set_state_void(th, S_ICON_EXPLOSION_1)
    mobjs(th)%tics = mobjs(th)%tics - iand(P_Random(), 7)
    if (mobjs(th)%tics < 1) mobjs(th)%tics = 1
  end subroutine

  subroutine A_BrainAwake()
    integer :: o
    numbraintargets = 0
    braintargeton = 0
    do o = 1, nummobjs
      if (mobjs(o)%removed) cycle
      if (mobjs(o)%type == MT_CUBE_TARGET .and. numbraintargets <= ubound(braintargets, 1)) then
        braintargets(numbraintargets) = o
        numbraintargets = numbraintargets + 1
      end if
    end do
    call S_StartSound(0, sfx_bossit)
  end subroutine

  subroutine A_BrainScream(mo)
    integer, intent(in) :: mo
    integer :: x
    x = mobjs(mo)%x - 196 * FRACUNIT
    do while (x < mobjs(mo)%x + 320 * FRACUNIT)
      call icon_explosion(x, mobjs(mo)%y - 320 * FRACUNIT)
      x = x + FRACUNIT * 8
    end do
    call S_StartSound(0, sfx_bosdth)
  end subroutine

  subroutine A_BrainSpit(mo)
    integer, intent(in) :: mo
    integer :: targ, nm
    brain_easy = .not. brain_easy
    if (gameskill <= 1 .and. .not. brain_easy) return
    if (numbraintargets == 0) return
    targ = braintargets(braintargeton)
    braintargeton = mod(braintargeton + 1, numbraintargets)
    nm = P_SpawnMissile(mo, targ, MT_SPAWN_CUBE)
    call set_target(nm, targ)
    if (mobjs(nm)%momy /= 0 .and. st_tics(mobjs(nm)%state) /= 0) &
         mobjs(nm)%reactiontime = ((mobjs(targ)%y - mobjs(mo)%y) / mobjs(nm)%momy) / st_tics(mobjs(nm)%state)
    call S_StartSound(0, sfx_bospit)
  end subroutine

  subroutine A_SpawnFly(mo)
    integer, intent(in) :: mo
    integer :: targ, fog, r, t, nm, tx, ty, tz
    logical :: ok
    mobjs(mo)%reactiontime = mobjs(mo)%reactiontime - 1
    if (mobjs(mo)%reactiontime /= 0) return
    targ = mobjs(mo)%target
    tx = 0; ty = 0; tz = 0
    if (targ /= 0) then
      tx = mobjs(targ)%x; ty = mobjs(targ)%y; tz = mobjs(targ)%z
    end if
    fog = P_SpawnMobj(tx, ty, tz, MT_SPAWN_FIRE)
    call S_StartSound(fog, sfx_telept)
    r = P_Random()
    if (r < 50) then
      t = MT_IMP
    else if (r < 90) then
      t = MT_DEMON
    else if (r < 120) then
      t = MT_SPECTRE
    else if (r < 130) then
      t = MT_PAIN_ELEMENTAL
    else if (r < 160) then
      t = MT_CACODEMON
    else if (r < 162) then
      t = MT_ARCH_VILE
    else if (r < 172) then
      t = MT_REVENANT
    else if (r < 192) then
      t = MT_ARACHNOTRON
    else if (r < 222) then
      t = MT_MANCUBUS
    else if (r < 246) then
      t = MT_HELL_KNIGHT
    else
      t = MT_BARON
    end if
    nm = P_SpawnMobj(tx, ty, tz, t)
    if (P_LookForPlayers(nm, .true.)) call set_state_void(nm, mi_seestate(t))
    ok = P_TeleportMove(nm, mobjs(nm)%x, mobjs(nm)%y)
    call P_RemoveMobj(mo)
  end subroutine

  ! ---- action dispatch for objects ----
  subroutine call_action(m, a)
    integer, intent(in) :: m, a
    integer :: nm
    select case (a)
    case (A_look_for_a_target)
      call A_Look(m)
    case (A_chase)
      call Chase_Act(m)
    case (A_chase_with_hoof_step)
      call S_StartSound(m, sfx_hoof)
      call Chase_Act(m)
    case (A_chase_with_metal_step)
      call S_StartSound(m, sfx_metal)
      call Chase_Act(m)
    case (A_chase_with_arachnotron_step)
      call S_StartSound(m, sfx_bspwlk)
      call Chase_Act(m)
    case (A_face_target)
      call A_FaceTarget(m)
    case (A_zombieman_shot)
      call monster_bullets(m, 1, .false.)
    case (A_shotgun_guy_shot)
      call monster_bullets(m, 3, .true.)
    case (A_chaingunner_shot)
      call monster_bullets(m, 1, .true.)
    case (A_chaingunner_keeps_firing)
      call Mon_Refire(m, 40)
    case (A_mastermind_keeps_firing)
      call Mon_Refire(m, 10)
    case (A_imp_attack)
      call melee_or_missile(m, .true., sfx_claw, 8, 3, MT_IMP_SHOT, .false.)
    case (A_demon_bite)
      call melee_or_missile(m, .true., 0, 10, 4, -1, .false.)
    case (A_cacodemon_attack)
      call melee_or_missile(m, .true., 0, 6, 10, MT_CACODEMON_SHOT, .false.)
    case (A_baron_attack)
      call melee_or_missile(m, .false., sfx_claw, 8, 10, MT_BARON_SHOT, .false.)
    case (A_revenant_punch)
      call melee_or_missile(m, .true., sfx_skepch, 10, 6, -1, .true.)
    case (A_revenant_swing)
      if (mobjs(m)%target /= 0) then
        call A_FaceTarget(m)
        call S_StartSound(m, sfx_skeswg)
      end if
    case (A_cyberdemon_rocket)
      if (mobjs(m)%target /= 0) then
        call A_FaceTarget(m)
        nm = P_SpawnMissile(m, mobjs(m)%target, MT_ROCKET)
      end if
    case (A_arachnotron_shot)
      if (mobjs(m)%target /= 0) then
        call A_FaceTarget(m)
        nm = P_SpawnMissile(m, mobjs(m)%target, MT_ARACHNOTRON_SHOT)
      end if
    case (A_revenant_launch)
      call A_SkelMissile(m)
    case (A_homing)
      call A_Tracer(m)
    case (A_mancubus_ready)
      call A_FaceTarget(m)
      call S_StartSound(m, sfx_manatk)
    case (A_mancubus_volley_1)
      call A_FatAttack(m, 1)
    case (A_mancubus_volley_2)
      call A_FatAttack(m, 2)
    case (A_mancubus_volley_3)
      call A_FatAttack(m, 3)
    case (A_arch_vile_chase)
      call A_VileChase(m)
    case (A_arch_vile_start)
      call S_StartSound(m, sfx_vilatk)
    case (A_arch_vile_mark)
      call A_VileTarget(m)
    case (A_arch_vile_blast)
      call A_VileAttack(m)
    case (A_fire_follows)
      call A_Fire(m)
    case (A_fire_follows_with_crackle)
      call S_StartSound(m, sfx_flame)
      call A_Fire(m)
    case (A_fire_starts)
      call S_StartSound(m, sfx_flamst)
      call A_Fire(m)
    case (A_lost_soul_charge)
      call A_SkullAttack(m)
    case (A_pain_elemental_attack)
      if (mobjs(m)%target /= 0) then
        call A_FaceTarget(m)
        call A_PainShootSkull(m, mobjs(m)%angle)
      end if
    case (A_pain_elemental_death)
      mobjs(m)%flags = iand(mobjs(m)%flags, not(MF_SOLID))
      call A_PainShootSkull(m, mobjs(m)%angle + ANG90)
      call A_PainShootSkull(m, mobjs(m)%angle + ANG180)
      call A_PainShootSkull(m, mobjs(m)%angle + ANG270)
    case (A_pain_sound)
      if (mi_painsound(mobjs(m)%type) /= 0) call S_StartSound(m, mi_painsound(mobjs(m)%type))
    case (A_become_passable)
      mobjs(m)%flags = iand(mobjs(m)%flags, not(MF_SOLID))
    case (A_death_cry)
      call A_Scream(m)
    case (A_gib_sound)
      call S_StartSound(m, sfx_slop)
    case (A_player_death_cry)
      if (gamemode == GM_COMMERCIAL .and. mobjs(m)%health < -50) then
        call S_StartSound(m, sfx_pdiehi)
      else
        call S_StartSound(m, sfx_pldeth)
      end if
    case (A_explode)
      call P_RadiusAttack(m, mobjs(m)%target, 128)
    case (A_last_boss)
      call A_BossDeath(m)
    case (A_last_keen)
      call A_KeenDie(m)
    case (A_icon_wakes)
      call A_BrainAwake()
    case (A_icon_pain)
      call S_StartSound(0, sfx_bospn)
    case (A_icon_death_explosions)
      call A_BrainScream(m)
    case (A_icon_ends_level)
      gameaction = GA_COMPLETED
      secretexit = .false.
    case (A_icon_explosion_again)
      call icon_explosion(mobjs(m)%x + pspread() * 2048, mobjs(m)%y)
    case (A_spit_cube)
      call A_BrainSpit(m)
    case (A_cube_flies)
      call A_SpawnFly(m)
    case (A_cube_flies_with_sound)
      call S_StartSound(m, sfx_boscub)
      call A_SpawnFly(m)
    case default
      ! weapon actions are handled by the weapon pictures (p_pspr)
    end select
  end subroutine
