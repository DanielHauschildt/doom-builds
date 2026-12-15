  ! ===== p_enemy: monster AI and action functions (chapter 06) =====
  subroutine P_NoiseAlert(target, emitter)
    type(mobj_t), target :: target, emitter
    soundtarget => target
    validcount = validcount + 1
    call P_RecursiveSound(mo_sector(emitter), 0)
  end subroutine

  recursive subroutine P_RecursiveSound(sec, soundblocks)
    integer, intent(in) :: sec, soundblocks
    integer :: i, li, other
    if (sectors(sec)%validcount == validcount .and. sectors(sec)%soundtraversed <= soundblocks + 1) return
    sectors(sec)%validcount = validcount
    sectors(sec)%soundtraversed = soundblocks + 1
    sectors(sec)%soundtarget => soundtarget
    do i = 0, sectors(sec)%linecount - 1
      li = linebuffer(sectors(sec)%firstline + i)
      if (iand(lines(li)%flags, ML_TWOSIDED) == 0) cycle
      call P_LineOpening(li)
      if (openrange <= 0) cycle
      if (sides(lines(li)%sidenum(0))%sector == sec) then
        other = sides(lines(li)%sidenum(1))%sector
      else
        other = sides(lines(li)%sidenum(0))%sector
      end if
      if (iand(lines(li)%flags, ML_SOUNDBLOCK) /= 0) then
        if (soundblocks == 0) call P_RecursiveSound(other, 1)
      else
        call P_RecursiveSound(other, soundblocks)
      end if
    end do
  end subroutine

  logical function P_CheckMeleeRange(actor) result(r)
    type(mobj_t), target :: actor
    integer :: dist, range
    r = .false.
    if (.not. associated(actor%target)) return
    dist = AproxDistance(actor%target%x - actor%x, actor%target%y - actor%y)
    range = MELEERANGE
    if (gameversion >= exe_doom_1_5) range = MELEERANGE - 20*FRACUNIT + mi_radius(actor%target%type)
    if (dist >= range) return
    r = P_CheckSight(actor, actor%target)
  end function

  logical function P_CheckMissileRange(actor) result(r)
    type(mobj_t), target :: actor
    integer :: dist
    r = .false.
    if (.not. P_CheckSight(actor, actor%target)) return
    if (iand(actor%flags, MF_JUSTHIT) /= 0) then
      actor%flags = iand(actor%flags, not(MF_JUSTHIT))
      r = .true.
      return
    end if
    if (actor%reactiontime /= 0) return
    dist = AproxDistance(actor%x - actor%target%x, actor%y - actor%target%y) - 64*FRACUNIT
    if (mi_meleestate(actor%type) == S_NULL) dist = dist - 128*FRACUNIT
    dist = shifta(dist, 16)
    if (actor%type == MT_VILE .and. dist > 896) return
    if (actor%type == MT_UNDEAD) then
      if (dist < 196) return
      dist = shifta(dist, 1)
    end if
    if (actor%type == MT_CYBORG .or. actor%type == MT_SPIDER .or. actor%type == MT_SKULL) dist = shifta(dist, 1)
    if (dist > 200) dist = 200
    if (actor%type == MT_CYBORG .and. dist > 160) dist = 160
    r = P_Random() >= dist
  end function

  logical function P_Move(actor) result(r)
    type(mobj_t), target :: actor
    integer :: tryx, tryy, li
    logical :: good
    r = .false.
    if (actor%movedir == 8) return
    if (actor%movedir < 0 .or. actor%movedir > 8) call I_Error('Weird actor->movedir!')
    tryx = actor%x + mi_speed(actor%type)*xspeed(actor%movedir)
    tryy = actor%y + mi_speed(actor%type)*yspeed(actor%movedir)
    if (.not. P_TryMove(actor, tryx, tryy)) then
      if (iand(actor%flags, MF_FLOAT) /= 0 .and. floatok) then
        if (actor%z < tmfloorz) then
          actor%z = actor%z + 4*FRACUNIT
        else
          actor%z = actor%z - 4*FRACUNIT
        end if
        actor%flags = ior(actor%flags, MF_INFLOAT)
        r = .true.
        return
      end if
      if (numspechit == 0) return
      actor%movedir = 8
      good = .false.
      do
        li = numspechit
        numspechit = numspechit - 1
        if (li <= 0) exit
        if (P_UseSpecialLine(actor, spechit(numspechit), 0)) good = .true.
      end do
      r = good
      return
    end if
    actor%flags = iand(actor%flags, not(MF_INFLOAT))
    if (iand(actor%flags, MF_FLOAT) == 0) actor%z = actor%floorz
    r = .true.
  end function

  logical function P_TryWalk(actor) result(r)
    type(mobj_t), target :: actor
    r = P_Move(actor)
    if (r) actor%movecount = iand(P_Random(), 15)
  end function

  subroutine P_NewChaseDir(actor)
    type(mobj_t), target :: actor
    integer :: olddir, turnaround, deltax, deltay, d1, d2, t, tdir
    if (.not. associated(actor%target)) call I_Error('P_NewChaseDir: called with no target')
    olddir = actor%movedir
    turnaround = opposite(olddir)
    deltax = actor%target%x - actor%x
    deltay = actor%target%y - actor%y
    d1 = 8; d2 = 8
    if (deltax > 10*FRACUNIT) then
      d1 = 0
    else if (deltax < -10*FRACUNIT) then
      d1 = 4
    end if
    if (deltay < -10*FRACUNIT) then
      d2 = 6
    else if (deltay > 10*FRACUNIT) then
      d2 = 2
    end if
    if (d1 /= 8 .and. d2 /= 8) then
      actor%movedir = diags(merge(2, 0, deltay < 0) + merge(1, 0, deltax > 0))
      if (actor%movedir /= turnaround) then
        if (P_TryWalk(actor)) return
      end if
    end if
    t = P_Random()
    if (t > 200 .or. abs(deltay) > abs(deltax)) then
      t = d1; d1 = d2; d2 = t
    end if
    if (d1 == turnaround) d1 = 8
    if (d2 == turnaround) d2 = 8
    if (d1 /= 8) then
      actor%movedir = d1
      if (P_TryWalk(actor)) return
    end if
    if (d2 /= 8) then
      actor%movedir = d2
      if (P_TryWalk(actor)) return
    end if
    if (olddir /= 8) then
      actor%movedir = olddir
      if (P_TryWalk(actor)) return
    end if
    if (iand(P_Random(), 1) /= 0) then
      do tdir = 0, 7
        if (tdir == turnaround) cycle
        actor%movedir = tdir
        if (P_TryWalk(actor)) return
      end do
    else
      do tdir = 7, 0, -1
        if (tdir == turnaround) cycle
        actor%movedir = tdir
        if (P_TryWalk(actor)) return
      end do
    end if
    if (turnaround /= 8) then
      actor%movedir = turnaround
      if (P_TryWalk(actor)) return
    end if
    actor%movedir = 8
  end subroutine

  logical function P_LookForPlayers(actor, allaround) result(r)
    type(mobj_t), target :: actor
    logical, intent(in) :: allaround
    type(mobj_t), pointer :: pm
    integer :: c, stop, an, dist
    r = .false.
    c = 0
    stop = iand(actor%lastlook - 1, 3)
    do
      if (playeringame(actor%lastlook)) then
        c = c + 1
        if (c == 3 .or. actor%lastlook == stop) return
        if (look_at(actor%lastlook)) then
          r = .true.
          return
        end if
      end if
      actor%lastlook = iand(actor%lastlook + 1, 3)
    end do
  contains
    logical function look_at(pn)
      integer, intent(in) :: pn
      look_at = .false.
      if (players(pn)%health <= 0) return
      pm => players(pn)%mo
      if (.not. P_CheckSight(actor, pm)) return
      if (.not. allaround) then
        an = PointToAngle2(actor%x, actor%y, pm%x, pm%y) - actor%angle
        if (bgt(an, ANG90) .and. blt(an, ANG270)) then
          dist = AproxDistance(pm%x - actor%x, pm%y - actor%y)
          if (dist > MELEERANGE) return
        end if
      end if
      actor%target => pm
      look_at = .true.
    end function
  end function

  ! true if another living mobj of the same type exists
  logical function other_alive(mo) result(r)
    type(mobj_t), target :: mo
    type(mobj_t), pointer :: th, me
    r = .false.
    me => mo
    th => thinkercap%next
    do while (.not. associated(th, thinkercap))
      if (th%func == TH_MOBJ) then
        if (th%type == mo%type .and. th%health > 0 .and. .not. associated(th, me)) then
          r = .true.
          return
        end if
      end if
      th => th%next
    end do
  end function

  recursive subroutine mobj_action(ac, mo)
    integer, intent(in) :: ac
    type(mobj_t), target :: mo
    type(mobj_t), pointer :: t, f
    integer :: an, damage, slope, i, bangle
    logical :: ok
    t => mo%target
    select case (ac)
    case (acA_Look); call A_Look(mo)
    case (acA_Chase); call A_Chase(mo)
    case (acA_Hoof); call S_StartSound(mo, sfx_hoof); call A_Chase(mo)
    case (acA_Metal); call S_StartSound(mo, sfx_metal); call A_Chase(mo)
    case (acA_BabyMetal); call S_StartSound(mo, sfx_bspwlk); call A_Chase(mo)
    case (acA_FaceTarget); call A_FaceTarget(mo)
    case (acA_PosAttack)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      an = mo%angle
      slope = P_AimLineAttack(mo, an, MISSILERANGE)
      call S_StartSound(mo, sfx_pistol)
      an = an + shiftl(P_SubRandom(), 20)
      damage = (mod(P_Random(), 5) + 1)*3
      call P_LineAttack(mo, an, MISSILERANGE, slope, damage)
    case (acA_SPosAttack, acA_CPosAttack)
      if (.not. associated(t)) return
      call S_StartSound(mo, sfx_shotgn)
      call A_FaceTarget(mo)
      bangle = mo%angle
      slope = P_AimLineAttack(mo, bangle, MISSILERANGE)
      do i = 1, merge(3, 1, ac == acA_SPosAttack)
        an = bangle + shiftl(P_SubRandom(), 20)
        damage = (mod(P_Random(), 5) + 1)*3
        call P_LineAttack(mo, an, MISSILERANGE, slope, damage)
      end do
    case (acA_CPosRefire, acA_SpidRefire)
      call A_FaceTarget(mo)
      if (P_Random() < merge(40, 10, ac == acA_CPosRefire)) return
      ok = .false.
      if (associated(mo%target)) then
        if (mo%target%health > 0) ok = P_CheckSight(mo, mo%target)
      end if
      if (.not. ok) call P_SetState(mo, mi_seestate(mo%type))
    case (acA_BspiAttack)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      f => P_SpawnMissile(mo, t, MT_ARACHPLAZ)
    case (acA_TroopAttack)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      if (P_CheckMeleeRange(mo)) then
        call S_StartSound(mo, sfx_claw)
        damage = (mod(P_Random(), 8) + 1)*3
        call P_DamageMobj(t, mo, mo, damage)
        return
      end if
      f => P_SpawnMissile(mo, t, MT_TROOPSHOT)
    case (acA_SargAttack)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      if (gameversion >= exe_doom_1_5) then
        if (.not. P_CheckMeleeRange(mo)) return
      end if
      damage = (mod(P_Random(), 10) + 1)*4
      if (gameversion < exe_doom_1_5) then
        call P_LineAttack(mo, mo%angle, MELEERANGE, 0, damage)
      else
        call P_DamageMobj(t, mo, mo, damage)
      end if
    case (acA_HeadAttack)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      if (P_CheckMeleeRange(mo)) then
        damage = (mod(P_Random(), 6) + 1)*10
        call P_DamageMobj(t, mo, mo, damage)
        return
      end if
      f => P_SpawnMissile(mo, t, MT_HEADSHOT)
    case (acA_CyberAttack)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      f => P_SpawnMissile(mo, t, MT_ROCKET)
    case (acA_BruisAttack)
      if (.not. associated(t)) return
      if (P_CheckMeleeRange(mo)) then
        call S_StartSound(mo, sfx_claw)
        damage = (mod(P_Random(), 8) + 1)*10
        call P_DamageMobj(t, mo, mo, damage)
        return
      end if
      f => P_SpawnMissile(mo, t, MT_BRUISERSHOT)
    case (acA_SkelMissile)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      mo%z = mo%z + 16*FRACUNIT
      f => P_SpawnMissile(mo, t, MT_TRACER)
      mo%z = mo%z - 16*FRACUNIT
      f%x = f%x + f%momx
      f%y = f%y + f%momy
      f%tracer => mo%target
    case (acA_Tracer); call A_Tracer(mo)
    case (acA_SkelWhoosh)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      call S_StartSound(mo, sfx_skeswg)
    case (acA_SkelFist)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      if (P_CheckMeleeRange(mo)) then
        damage = (mod(P_Random(), 10) + 1)*6
        call S_StartSound(mo, sfx_skepch)
        call P_DamageMobj(t, mo, mo, damage)
      end if
    case (acA_VileChase); call A_VileChase(mo)
    case (acA_VileStart); call S_StartSound(mo, sfx_vilatk)
    case (acA_VileTarget)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      f => P_SpawnMobj(t%x, t%x, t%z, MT_FIRE)
      mo%tracer => f
      f%target => mo
      f%tracer => mo%target
      call A_Fire(f)
    case (acA_Fire); call A_Fire(mo)
    case (acA_StartFire); call S_StartSound(mo, sfx_flamst); call A_Fire(mo)
    case (acA_FireCrackle); call S_StartSound(mo, sfx_flame); call A_Fire(mo)
    case (acA_VileAttack)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      if (.not. P_CheckSight(mo, t)) return
      call S_StartSound(mo, sfx_barexp)
      call P_DamageMobj(t, mo, mo, 20)
      t%momz = 1000*FRACUNIT/mi_mass(t%type)
      an = shiftr(mo%angle, 19)
      f => mo%tracer
      if (.not. associated(f)) return
      f%x = t%x - FixedMul(24*FRACUNIT, finecos(an))
      f%y = t%y - FixedMul(24*FRACUNIT, finesine(an))
      call P_RadiusAttack(f, mo, 70)
    case (acA_FatRaise); call A_FaceTarget(mo); call S_StartSound(mo, sfx_manatk)
    case (acA_FatAttack1)
      call A_FaceTarget(mo)
      mo%angle = mo%angle + FATSPREAD
      f => P_SpawnMissile(mo, t, MT_FATSHOT)
      call fatshot(FATSPREAD)
    case (acA_FatAttack2)
      call A_FaceTarget(mo)
      mo%angle = mo%angle - FATSPREAD
      f => P_SpawnMissile(mo, t, MT_FATSHOT)
      call fatshot(-FATSPREAD*2)
    case (acA_FatAttack3)
      call A_FaceTarget(mo)
      call fatshot(-FATSPREAD/2)
      call fatshot(FATSPREAD/2)
    case (acA_SkullAttack); call A_SkullAttack(mo)
    case (acA_PainAttack)
      if (.not. associated(t)) return
      call A_FaceTarget(mo)
      call A_PainShootSkull(mo, mo%angle)
    case (acA_PainDie)
      mo%flags = iand(mo%flags, not(MF_SOLID))
      call A_PainShootSkull(mo, mo%angle + ANG90)
      call A_PainShootSkull(mo, mo%angle + ANG180)
      call A_PainShootSkull(mo, mo%angle + ANG270)
    case (acA_Scream); call A_Scream(mo)
    case (acA_XScream); call S_StartSound(mo, sfx_slop)
    case (acA_Pain)
      if (mi_painsound(mo%type) /= 0) call S_StartSound(mo, mi_painsound(mo%type))
    case (acA_Fall); mo%flags = iand(mo%flags, not(MF_SOLID))
    case (acA_Explode); call P_RadiusAttack(mo, t, 128)
    case (acA_PlayerScream)
      i = sfx_pldeth
      if (gamemode == commercial .and. mo%health < -50) i = sfx_pdiehi
      call S_StartSound(mo, i)
    case (acA_KeenDie)
      mo%flags = iand(mo%flags, not(MF_SOLID))
      if (other_alive(mo)) return
      lines(-1)%tag = 666
      ok = EV_DoDoor(-1, dOpen)
    case (acA_BossDeath); call A_BossDeath(mo)
    case (acA_BFGSpray); call A_BFGSpray(mo)
    case (acA_BrainAwake)
      numbraintargets = 0; braintargeton = 0
      f => thinkercap%next
      do while (.not. associated(f, thinkercap))
        if (f%func == TH_MOBJ) then
          if (f%type == MT_BOSSTARGET .and. numbraintargets < 256) then
            braintargets(numbraintargets)%p => f
            numbraintargets = numbraintargets + 1
          end if
        end if
        f => f%next
      end do
      call S_StartGlobal(sfx_bossit)
    case (acA_BrainPain); call S_StartGlobal(sfx_bospn)
    case (acA_BrainScream)
      i = mo%x - 196*FRACUNIT
      do while (i < mo%x + 320*FRACUNIT)
        call brain_boom(i, mo%y - 320*FRACUNIT)
        i = i + 8*FRACUNIT
      end do
      call S_StartGlobal(sfx_bosdth)
    case (acA_BrainExplode)
      i = mo%x + P_SubRandom()*2048
      call brain_boom(i, mo%y)
    case (acA_BrainDie); call G_ExitLevel()
    case (acA_BrainSpit); call A_BrainSpit(mo)
    case (acA_SpawnSound); call S_StartSound(mo, sfx_boscub); call A_SpawnFly(mo)
    case (acA_SpawnFly); call A_SpawnFly(mo)
    end select
  contains
    subroutine fatshot(spread)
      integer, intent(in) :: spread
      integer :: a
      f => P_SpawnMissile(mo, t, MT_FATSHOT)
      f%angle = f%angle + spread
      a = shiftr(f%angle, 19)
      f%momx = FixedMul(mi_speed(MT_FATSHOT), finecos(a))
      f%momy = FixedMul(mi_speed(MT_FATSHOT), finesine(a))
    end subroutine
    subroutine brain_boom(x, y)
      integer, intent(in) :: x, y
      integer :: z
      z = 128 + P_Random()*2*FRACUNIT
      f => P_SpawnMobj(x, y, z, MT_ROCKET)
      f%momz = P_Random()*512
      call P_SetState(f, S_BRAINEXPLODE1)
      f%tics = f%tics - iand(P_Random(), 7)
      if (f%tics < 1) f%tics = 1
    end subroutine
  end subroutine

  subroutine A_Look(actor)
    type(mobj_t), target :: actor
    type(mobj_t), pointer :: targ
    integer :: sound
    logical :: see
    actor%threshold = 0
    targ => sectors(mo_sector(actor))%soundtarget
    see = .false.
    if (associated(targ)) then
      if (iand(targ%flags, MF_SHOOTABLE) /= 0) then
        actor%target => targ
        if (iand(actor%flags, MF_AMBUSH) /= 0) then
          see = P_CheckSight(actor, targ)
        else
          see = .true.
        end if
      end if
    end if
    if (.not. see) then
      if (.not. P_LookForPlayers(actor, .false.)) return
    end if
    sound = mi_seesound(actor%type)
    if (sound /= 0) then
      select case (sound)
      case (sfx_posit1, sfx_posit2, sfx_posit3); sound = sfx_posit1 + mod(P_Random(), 3)
      case (sfx_bgsit1, sfx_bgsit2); sound = sfx_bgsit1 + mod(P_Random(), 2)
      end select
      if (actor%type == MT_SPIDER .or. actor%type == MT_CYBORG) then
        call S_StartGlobal(sound)
      else
        call S_StartSound(actor, sound)
      end if
    end if
    call P_SetState(actor, mi_seestate(actor%type))
  end subroutine

  subroutine A_Chase(actor)
    type(mobj_t), target :: actor
    integer :: delta
    logical :: ok, try
    if (actor%reactiontime /= 0) actor%reactiontime = actor%reactiontime - 1
    if (actor%threshold /= 0) then
      ok = .true.
      if (gameversion >= exe_doom_1_5) then
        ok = .false.
        if (associated(actor%target)) ok = actor%target%health > 0
      end if
      if (ok) then
        actor%threshold = actor%threshold - 1
      else
        actor%threshold = 0
      end if
    end if
    if (actor%movedir < 8) then
      actor%angle = iand(actor%angle, int(z'E0000000'))
      delta = actor%angle - shiftl(actor%movedir, 29)
      if (delta > 0) then
        actor%angle = actor%angle - ANG45
      else if (delta < 0) then
        actor%angle = actor%angle + ANG45
      end if
    end if
    ok = .false.
    if (associated(actor%target)) ok = iand(actor%target%flags, MF_SHOOTABLE) /= 0
    if (.not. ok) then
      if (P_LookForPlayers(actor, .true.)) return
      call P_SetState(actor, mi_spawnstate(actor%type))
      return
    end if
    if (iand(actor%flags, MF_JUSTATTACKED) /= 0) then
      actor%flags = iand(actor%flags, not(MF_JUSTATTACKED))
      if (gameskill /= sk_nightmare .and. .not. fastparm) call P_NewChaseDir(actor)
      return
    end if
    if (mi_meleestate(actor%type) /= S_NULL) then
      if (P_CheckMeleeRange(actor)) then
        if (mi_attacksound(actor%type) /= 0) call S_StartSound(actor, mi_attacksound(actor%type))
        call P_SetState(actor, mi_meleestate(actor%type))
        return
      end if
    end if
    if (mi_missilestate(actor%type) /= S_NULL) then
      try = .not. (gameskill < sk_nightmare .and. .not. fastparm .and. actor%movecount /= 0)
      if (try) then
        if (P_CheckMissileRange(actor)) then
          call P_SetState(actor, mi_missilestate(actor%type))
          actor%flags = ior(actor%flags, MF_JUSTATTACKED)
          return
        end if
      end if
    end if
    if (netgame .and. actor%threshold == 0) then
      if (.not. P_CheckSight(actor, actor%target)) then
        if (P_LookForPlayers(actor, .true.)) return
      end if
    end if
    actor%movecount = actor%movecount - 1
    ok = actor%movecount >= 0
    if (ok) ok = P_Move(actor)
    if (.not. ok) call P_NewChaseDir(actor)
    if (mi_activesound(actor%type) /= 0) then
      if (P_Random() < 3) call S_StartSound(actor, mi_activesound(actor%type))
    end if
  end subroutine

  subroutine A_FaceTarget(actor)
    type(mobj_t), target :: actor
    if (.not. associated(actor%target)) return
    actor%flags = iand(actor%flags, not(MF_AMBUSH))
    actor%angle = PointToAngle2(actor%x, actor%y, actor%target%x, actor%target%y)
    if (iand(actor%target%flags, MF_SHADOW) /= 0) actor%angle = actor%angle + shiftl(P_SubRandom(), 21)
  end subroutine

  subroutine A_Tracer(actor)
    type(mobj_t), target :: actor
    type(mobj_t), pointer :: th, dest
    integer :: exact, f, dist, slope
    if (iand(gametic, 3) /= 0) return
    call P_SpawnPuff(actor%x, actor%y, actor%z)
    th => P_SpawnMobj(actor%x - actor%momx, actor%y - actor%momy, actor%z, MT_SMOKE)
    th%momz = FRACUNIT
    th%tics = th%tics - iand(P_Random(), 3)
    if (th%tics < 1) th%tics = 1
    dest => actor%tracer
    if (.not. associated(dest)) return
    if (dest%health <= 0) return
    exact = PointToAngle2(actor%x, actor%y, dest%x, dest%y)
    if (exact /= actor%angle) then
      if (bgt(exact - actor%angle, ANG180)) then
        actor%angle = actor%angle - TRACEANGLE
        if (blt(exact - actor%angle, ANG180)) actor%angle = exact
      else
        actor%angle = actor%angle + TRACEANGLE
        if (bgt(exact - actor%angle, ANG180)) actor%angle = exact
      end if
    end if
    f = shiftr(actor%angle, 19)
    actor%momx = FixedMul(mi_speed(actor%type), finecos(f))
    actor%momy = FixedMul(mi_speed(actor%type), finesine(f))
    dist = AproxDistance(dest%x - actor%x, dest%y - actor%y)/mi_speed(actor%type)
    if (dist < 1) dist = 1
    slope = (dest%z + 40*FRACUNIT - actor%z)/dist
    if (slope < actor%momz) then
      actor%momz = actor%momz - FRACUNIT/8
    else
      actor%momz = actor%momz + FRACUNIT/8
    end if
  end subroutine

  logical function PIT_VileCheck(thing) result(r)
    type(mobj_t), target :: thing
    integer :: maxdist
    logical :: check
    r = .true.
    if (iand(thing%flags, MF_CORPSE) == 0) return
    if (thing%tics /= -1) return
    if (mi_raisestate(thing%type) == S_NULL) return
    maxdist = mi_radius(thing%type) + mi_radius(MT_VILE)
    if (abs(thing%x - viletryx) > maxdist .or. abs(thing%y - viletryy) > maxdist) return
    corpsehit => thing
    thing%momx = 0; thing%momy = 0
    thing%height = shiftl(thing%height, 2)
    check = P_CheckPosition(thing, thing%x, thing%y)
    thing%height = shifta(thing%height, 2)
    r = .not. check
  end function

  subroutine A_VileChase(actor)
    type(mobj_t), target :: actor
    type(mobj_t), pointer :: temp, c
    integer :: xl, xh, yl, yh, bx, by
    if (actor%movedir /= 8) then
      viletryx = actor%x + mi_speed(actor%type)*xspeed(actor%movedir)
      viletryy = actor%y + mi_speed(actor%type)*yspeed(actor%movedir)
      xl = shifta(viletryx - bmaporgx - MAXRADIUS*2, 23)
      xh = shifta(viletryx - bmaporgx + MAXRADIUS*2, 23)
      yl = shifta(viletryy - bmaporgy - MAXRADIUS*2, 23)
      yh = shifta(viletryy - bmaporgy + MAXRADIUS*2, 23)
      vileobj => actor
      do bx = xl, xh
        do by = yl, yh
          if (.not. P_BlockThingsIterator(bx, by, PIT_VileCheck)) then
            c => corpsehit
            temp => actor%target
            actor%target => c
            call A_FaceTarget(actor)
            actor%target => temp
            call P_SetState(actor, S_VILE_HEAL1)
            call S_StartSound(c, sfx_slop)
            call P_SetState(c, mi_raisestate(c%type))
            c%height = shiftl(c%height, 2)
            c%flags = mi_flags(c%type)
            c%health = mi_spawnhealth(c%type)
            c%target => null()
            return
          end if
        end do
      end do
    end if
    call A_Chase(actor)
  end subroutine

  subroutine A_Fire(actor)
    type(mobj_t), target :: actor
    type(mobj_t), pointer :: dest
    integer :: an
    dest => actor%tracer
    if (.not. associated(dest)) return
    if (.not. P_CheckSight(actor%target, dest)) return
    an = shiftr(dest%angle, 19)
    call P_UnsetThingPosition(actor)
    actor%x = dest%x + FixedMul(24*FRACUNIT, finecos(an))
    actor%y = dest%y + FixedMul(24*FRACUNIT, finesine(an))
    actor%z = dest%z
    call P_SetThingPosition(actor)
  end subroutine

  subroutine A_SkullAttack(actor)
    type(mobj_t), target :: actor
    type(mobj_t), pointer :: dest
    integer, parameter :: SKULLSPEED = 20*FRACUNIT
    integer :: an, dist
    dest => actor%target
    if (.not. associated(dest)) return
    actor%flags = ior(actor%flags, MF_SKULLFLY)
    call S_StartSound(actor, mi_attacksound(actor%type))
    call A_FaceTarget(actor)
    an = shiftr(actor%angle, 19)
    actor%momx = FixedMul(SKULLSPEED, finecos(an))
    actor%momy = FixedMul(SKULLSPEED, finesine(an))
    dist = AproxDistance(dest%x - actor%x, dest%y - actor%y)/SKULLSPEED
    if (dist < 1) dist = 1
    actor%momz = (dest%z + shifta(dest%height, 1) - actor%z)/dist
  end subroutine

  subroutine A_PainShootSkull(actor, angle)
    type(mobj_t), target :: actor
    integer, intent(in) :: angle
    type(mobj_t), pointer :: th
    integer :: cnt, an, prestep, x, y, z
    cnt = 0
    th => thinkercap%next
    do while (.not. associated(th, thinkercap))
      if (th%func == TH_MOBJ .and. th%type == MT_SKULL) cnt = cnt + 1
      th => th%next
    end do
    if (cnt > 20) return
    an = shiftr(angle, 19)
    prestep = 4*FRACUNIT + 3*(mi_radius(actor%type) + mi_radius(MT_SKULL))/2
    x = actor%x + FixedMul(prestep, finecos(an))
    y = actor%y + FixedMul(prestep, finesine(an))
    z = actor%z + 8*FRACUNIT
    th => P_SpawnMobj(x, y, z, MT_SKULL)
    if (.not. P_TryMove(th, th%x, th%y)) then
      call P_DamageMobj(th, actor, actor, 10000)
      return
    end if
    th%target => actor%target
    call A_SkullAttack(th)
  end subroutine

  subroutine A_Scream(actor)
    type(mobj_t), target :: actor
    integer :: sound
    sound = mi_deathsound(actor%type)
    select case (sound)
    case (0); return
    case (sfx_podth1, sfx_podth2, sfx_podth3); sound = sfx_podth1 + mod(P_Random(), 3)
    case (sfx_bgdth1, sfx_bgdth2); sound = sfx_bgdth1 + mod(P_Random(), 2)
    end select
    if (actor%type == MT_SPIDER .or. actor%type == MT_CYBORG) then
      call S_StartGlobal(sound)
    else
      call S_StartSound(actor, sound)
    end if
  end subroutine

  subroutine A_BossDeath(mo)
    type(mobj_t), target :: mo
    integer :: i
    logical :: ok
    if (gamemode == commercial) then
      if (gamemap /= 7) return
      if (mo%type /= MT_FATSO .and. mo%type /= MT_BABY) return
    else if (gameversion < exe_ultimate) then
      if (gamemap /= 8) return
      if (mo%type == MT_BRUISER .and. gameepisode /= 1) return
    else
      select case (gameepisode)
      case (1); if (gamemap /= 8 .or. mo%type /= MT_BRUISER) return
      case (2); if (gamemap /= 8 .or. mo%type /= MT_CYBORG) return
      case (3); if (gamemap /= 8 .or. mo%type /= MT_SPIDER) return
      case (4)
        select case (gamemap)
        case (6); if (mo%type /= MT_CYBORG) return
        case (8); if (mo%type /= MT_SPIDER) return
        case default; return
        end select
      case default; if (gamemap /= 8) return
      end select
    end if
    ok = .false.
    do i = 0, 3
      if (playeringame(i) .and. players(i)%health > 0) ok = .true.
    end do
    if (.not. ok) return
    if (other_alive(mo)) return
    if (gamemode == commercial) then
      if (mo%type == MT_FATSO) then
        lines(-1)%tag = 666
        ok = EV_DoFloor(-1, lowerFloorToLowest)
        return
      end if
      if (mo%type == MT_BABY) then
        lines(-1)%tag = 667
        ok = EV_DoFloor(-1, raiseToTexture)
        return
      end if
    else
      select case (gameepisode)
      case (1)
        lines(-1)%tag = 666
        ok = EV_DoFloor(-1, lowerFloorToLowest)
        return
      case (4)
        lines(-1)%tag = 666
        if (gamemap == 6) then
          ok = EV_DoDoor(-1, dBlazeOpen)
          return
        else if (gamemap == 8) then
          ok = EV_DoFloor(-1, lowerFloorToLowest)
          return
        end if
      end select
    end if
    call G_ExitLevel()
  end subroutine

  subroutine A_BrainSpit(mo)
    type(mobj_t), target :: mo
    type(mobj_t), pointer :: targ, n
    brain_easy = ieor(brain_easy, 1)
    if (gameskill <= sk_easy .and. brain_easy == 0) return
    if (numbraintargets == 0) return
    targ => braintargets(braintargeton)%p
    braintargeton = mod(braintargeton + 1, numbraintargets)
    n => P_SpawnMissile(mo, targ, MT_SPAWNSHOT)
    n%target => targ
    if (n%momy == 0) call I_Error('A_BrainSpit: division by zero')
    n%reactiontime = ((targ%y - mo%y)/n%momy)/st_tics(n%state)
    call S_StartGlobal(sfx_bospit)
  end subroutine

  subroutine A_SpawnFly(mo)
    type(mobj_t), target :: mo
    type(mobj_t), pointer :: targ, n
    integer :: r, t
    logical :: ok
    mo%reactiontime = mo%reactiontime - 1
    if (mo%reactiontime /= 0) return
    targ => mo%target
    n => P_SpawnMobj(targ%x, targ%y, targ%z, MT_SPAWNFIRE)
    call S_StartSound(n, sfx_telept)
    r = P_Random()
    if (r < 50) then
      t = MT_TROOP
    else if (r < 90) then
      t = MT_SERGEANT
    else if (r < 120) then
      t = MT_SHADOWS
    else if (r < 130) then
      t = MT_PAIN
    else if (r < 160) then
      t = MT_HEAD
    else if (r < 162) then
      t = MT_VILE
    else if (r < 172) then
      t = MT_UNDEAD
    else if (r < 192) then
      t = MT_BABY
    else if (r < 222) then
      t = MT_FATSO
    else if (r < 246) then
      t = MT_KNIGHT
    else
      t = MT_BRUISER
    end if
    n => P_SpawnMobj(targ%x, targ%y, targ%z, t)
    if (P_LookForPlayers(n, .true.)) call P_SetState(n, mi_seestate(n%type))
    ok = P_TeleportMove(n, n%x, n%y)
    call P_RemoveMobj(mo)
  end subroutine
