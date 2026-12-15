  ! ===== p_tick / p_mobj: thinkers and map objects (chapter 04) =====
  function new_node() result(m)
    type(mobj_t), pointer :: m
    allocate(m)
    m%alloc_next => allnodes
    allnodes => m
  end function

  subroutine free_all_nodes()
    type(mobj_t), pointer :: m, n
    integer :: i
    m => allnodes
    do while (associated(m))
      n => m%alloc_next
      if (associated(m%sp)) deallocate(m%sp)
      deallocate(m)
      m => n
    end do
    allnodes => null()
    ! drop every reference into the freed level
    do i = 0, 3
      players(i)%mo => null(); players(i)%attacker => null()
    end do
    do i = 0, 31
      bodyque(i)%p => null()
    end do
    do i = 0, 255
      braintargets(i)%p => null()
    end do
    do i = 0, MAXCEILINGS-1
      activeceilings(i)%p => null()
    end do
    do i = 0, MAXPLATS-1
      activeplats(i)%p => null()
    end do
    linetarget => null(); tmthing => null(); soundtarget => null(); corpsehit => null(); vileobj => null()
    shootthing => null(); slidemo => null(); usething => null(); bombspot => null(); bombsource => null()
  end subroutine

  subroutine P_InitThinkers()
    thinkercap%prev => thinkercap
    thinkercap%next => thinkercap
  end subroutine

  subroutine P_AddThinker(t)
    type(mobj_t), target :: t
    thinkercap%prev%next => t
    t%next => thinkercap
    t%prev => thinkercap%prev
    thinkercap%prev => t
  end subroutine

  subroutine P_RunThinkers()
    type(mobj_t), pointer :: cur
    cur => thinkercap%next
    do while (.not. associated(cur, thinkercap))
      select case (cur%func)
      case (TH_REMOVED)
        cur%next%prev => cur%prev
        cur%prev%next => cur%next
      case (TH_MOBJ); call P_MobjThinker(cur)
      case (TH_NULL); continue
      case (TH_DOOR); call T_VerticalDoor(cur%sp)
      case (TH_FLOOR); call T_MoveFloor(cur%sp)
      case (TH_CEILING); call T_MoveCeiling(cur%sp)
      case (TH_PLAT); call T_PlatRaise(cur%sp)
      case (TH_LIGHTFLASH); call T_LightFlash(cur%sp)
      case (TH_STROBE); call T_StrobeFlash(cur%sp)
      case (TH_GLOW); call T_Glow(cur%sp)
      case (TH_FLICKER); call T_FireFlicker(cur%sp)
      end select
      cur => cur%next
    end do
  end subroutine

  subroutine P_Ticker()
    integer :: i
    if (paused) return
    if (.not. netgame .and. menuactive .and. .not. demoplayback .and. players(consoleplayer)%viewz /= 1) return
    do i = 0, 3
      if (playeringame(i)) call P_PlayerThink(i)
    end do
    call P_RunThinkers()
    call P_UpdateSpecials()
    call P_RespawnSpecials()
    leveltime = leveltime + 1
  end subroutine

  logical function P_SetMobjState(mo, st0) result(r)
    type(mobj_t), target :: mo
    integer, intent(in) :: st0
    integer :: st
    st = st0
    do
      if (st == S_NULL) then
        mo%state = S_NULL
        call P_RemoveMobj(mo)
        r = .false.
        return
      end if
      mo%state = st
      mo%tics = st_tics(st)
      mo%sprite = st_sprite(st)
      mo%frame = st_frame(st)
      if (st_action(st) /= 0) call mobj_action(st_action(st), mo)
      st = st_next(st)
      if (mo%tics /= 0) exit
    end do
    r = .true.
  end function
  subroutine P_SetState(mo, st)      ! same, result ignored
    type(mobj_t), target :: mo
    integer, intent(in) :: st
    logical :: ok
    ok = P_SetMobjState(mo, st)
  end subroutine

  subroutine P_ExplodeMissile(mo)
    type(mobj_t), target :: mo
    mo%momx = 0; mo%momy = 0; mo%momz = 0
    call P_SetState(mo, mi_deathstate(mo%type))
    mo%tics = mo%tics - iand(P_Random(), 3)
    if (mo%tics < 1) mo%tics = 1
    mo%flags = iand(mo%flags, not(MF_MISSILE))
    if (mi_deathsound(mo%type) /= 0) call S_StartSound(mo, mi_deathsound(mo%type))
  end subroutine

  subroutine P_MobjThinker(mo)
    type(mobj_t), target :: mo
    if (mo%momx /= 0 .or. mo%momy /= 0 .or. iand(mo%flags, MF_SKULLFLY) /= 0) then
      call P_XYMovement(mo)
      if (mo%func == TH_REMOVED) return
    end if
    if (mo%z /= mo%floorz .or. mo%momz /= 0) then
      call P_ZMovement(mo)
      if (mo%func == TH_REMOVED) return
    end if
    if (mo%tics /= -1) then
      mo%tics = mo%tics - 1
      if (mo%tics == 0) call P_SetState(mo, st_next(mo%state))
    else
      if (iand(mo%flags, MF_COUNTKILL) == 0) return
      if (.not. respawnmonsters) return
      mo%movecount = mo%movecount + 1
      if (mo%movecount < 12*35) return
      if (iand(leveltime, 31) /= 0) return
      if (P_Random() > 4) return
      call P_NightmareRespawn(mo)
    end if
  end subroutine

  subroutine P_XYMovement(mo)
    type(mobj_t), target :: mo
    integer, parameter :: MAXMOVE=30*FRACUNIT, STOPSPEED=4096, FRICTION=59392
    integer :: xmove, ymove, ptryx, ptryy
    logical :: still
    if (mo%momx == 0 .and. mo%momy == 0) then
      if (iand(mo%flags, MF_SKULLFLY) /= 0) then
        mo%flags = iand(mo%flags, not(MF_SKULLFLY))
        mo%momx = 0; mo%momy = 0; mo%momz = 0
        call P_SetState(mo, mi_spawnstate(mo%type))
      end if
      return
    end if
    mo%momx = max(-MAXMOVE, min(MAXMOVE, mo%momx))
    mo%momy = max(-MAXMOVE, min(MAXMOVE, mo%momy))
    xmove = mo%momx; ymove = mo%momy
    do
      if (xmove > MAXMOVE/2 .or. ymove > MAXMOVE/2) then
        ptryx = mo%x + xmove/2; ptryy = mo%y + ymove/2
        xmove = shifta(xmove, 1); ymove = shifta(ymove, 1)
      else
        ptryx = mo%x + xmove; ptryy = mo%y + ymove
        xmove = 0; ymove = 0
      end if
      if (.not. P_TryMove(mo, ptryx, ptryy)) then
        if (mo%player >= 0) then
          call P_SlideMove(mo)
        else if (iand(mo%flags, MF_MISSILE) /= 0) then
          if (ceilingline /= -1) then
            if (lines(ceilingline)%back /= -1) then
              if (sectors(lines(ceilingline)%back)%ceilingpic == skyflatnum) then
                call P_RemoveMobj(mo)
                return
              end if
            end if
          end if
          call P_ExplodeMissile(mo)
        else
          mo%momx = 0; mo%momy = 0
        end if
      end if
      if (xmove == 0 .and. ymove == 0) exit
    end do
    ! friction
    if (mo%player >= 0) then
      if (iand(players(mo%player)%cheats, CF_NOMOMENTUM) /= 0) then
        mo%momx = 0; mo%momy = 0
        return
      end if
    end if
    if (iand(mo%flags, ior(MF_MISSILE, MF_SKULLFLY)) /= 0) return
    if (mo%z > mo%floorz) return
    if (iand(mo%flags, MF_CORPSE) /= 0) then
      if (mo%momx > FRACUNIT/4 .or. mo%momx < -FRACUNIT/4 .or. mo%momy > FRACUNIT/4 .or. mo%momy < -FRACUNIT/4) then
        if (mo%floorz /= sectors(mo_sector(mo))%floorheight) return
      end if
    end if
    still = mo%momx > -STOPSPEED .and. mo%momx < STOPSPEED .and. mo%momy > -STOPSPEED .and. mo%momy < STOPSPEED
    if (still .and. mo%player >= 0) still = players(mo%player)%cmd%forwardmove == 0 .and. players(mo%player)%cmd%sidemove == 0
    if (still) then
      if (mo%player >= 0) then
        if (players(mo%player)%mo%state >= S_PLAY_RUN1 .and. players(mo%player)%mo%state < S_PLAY_RUN1+4) &
          call P_SetState(players(mo%player)%mo, S_PLAY)
      end if
      mo%momx = 0; mo%momy = 0
    else
      mo%momx = FixedMul(mo%momx, FRICTION)
      mo%momy = FixedMul(mo%momy, FRICTION)
    end if
  end subroutine

  subroutine P_ZMovement(mo)
    type(mobj_t), target :: mo
    integer :: dist, delta
    logical :: ult
    ult = gameversion >= exe_ultimate
    if (mo%player >= 0 .and. mo%z < mo%floorz) then
      players(mo%player)%viewheight = players(mo%player)%viewheight - (mo%floorz - mo%z)
      players(mo%player)%deltaviewheight = shifta(VIEWHEIGHT - players(mo%player)%viewheight, 3)
    end if
    mo%z = mo%z + mo%momz
    if (iand(mo%flags, MF_FLOAT) /= 0 .and. associated(mo%target)) then
      if (iand(mo%flags, ior(MF_SKULLFLY, MF_INFLOAT)) == 0) then
        dist = AproxDistance(mo%x - mo%target%x, mo%y - mo%target%y)
        delta = (mo%target%z + shifta(mo%height, 1)) - mo%z
        if (delta < 0 .and. dist < -(delta*3)) then
          mo%z = mo%z - 4*FRACUNIT
        else if (delta > 0 .and. dist < delta*3) then
          mo%z = mo%z + 4*FRACUNIT
        end if
      end if
    end if
    if (mo%z <= mo%floorz) then
      if (ult .and. iand(mo%flags, MF_SKULLFLY) /= 0) mo%momz = -mo%momz
      if (mo%momz < 0) then
        if (mo%player >= 0 .and. mo%momz < -FRACUNIT*8) then
          players(mo%player)%deltaviewheight = shifta(mo%momz, 3)
          call S_StartSound(mo, sfx_oof)
        end if
        mo%momz = 0
      end if
      mo%z = mo%floorz
      if (.not. ult .and. iand(mo%flags, MF_SKULLFLY) /= 0) mo%momz = -mo%momz
      if (iand(mo%flags, MF_MISSILE) /= 0 .and. iand(mo%flags, MF_NOCLIP) == 0) then
        call P_ExplodeMissile(mo)
        return
      end if
    else if (iand(mo%flags, MF_NOGRAVITY) == 0) then
      if (mo%momz == 0) then
        mo%momz = -FRACUNIT*2
      else
        mo%momz = mo%momz - FRACUNIT
      end if
    end if
    if (mo%z + mo%height > mo%ceilingz) then
      if (mo%momz > 0) mo%momz = 0
      mo%z = mo%ceilingz - mo%height
      if (iand(mo%flags, MF_SKULLFLY) /= 0) mo%momz = -mo%momz
      if (iand(mo%flags, MF_MISSILE) /= 0 .and. iand(mo%flags, MF_NOCLIP) == 0) call P_ExplodeMissile(mo)
    end if
  end subroutine

  subroutine P_NightmareRespawn(mobj)
    type(mobj_t), target :: mobj
    type(mobj_t), pointer :: mo
    integer :: x, y, z, s
    x = mobj%spawnpoint%x*65536; y = mobj%spawnpoint%y*65536
    if (.not. P_CheckPosition(mobj, x, y)) return
    mo => P_SpawnMobj(mobj%x, mobj%y, sectors(mo_sector(mobj))%floorheight, MT_TFOG)
    call S_StartSound(mo, sfx_telept)
    s = subsectors(R_PointInSubsector(x, y))%sector
    mo => P_SpawnMobj(x, y, sectors(s)%floorheight, MT_TFOG)
    call S_StartSound(mo, sfx_telept)
    z = merge(ONCEILINGZ, ONFLOORZ, iand(mi_flags(mobj%type), MF_SPAWNCEILING) /= 0)
    mo => P_SpawnMobj(x, y, z, mobj%type)
    mo%spawnpoint = mobj%spawnpoint
    mo%angle = ANG45*(mobj%spawnpoint%angle/45)
    if (iand(mobj%spawnpoint%options, 8) /= 0) mo%flags = ior(mo%flags, MF_AMBUSH)
    mo%reactiontime = 18
    call P_RemoveMobj(mobj)
  end subroutine

  function P_SpawnMobj(x, y, z, type) result(mo)
    integer, intent(in) :: x, y, z, type
    type(mobj_t), pointer :: mo
    integer :: st, s
    mo => new_node()
    mo%type = type
    mo%x = x; mo%y = y
    mo%radius = mi_radius(type); mo%height = mi_height(type)
    mo%flags = mi_flags(type); mo%health = mi_spawnhealth(type)
    if (gameskill /= sk_nightmare) mo%reactiontime = mi_reactiontime(type)
    mo%lastlook = mod(P_Random(), 4)
    st = mi_spawnstate(type)
    mo%state = st; mo%tics = st_tics(st); mo%sprite = st_sprite(st); mo%frame = st_frame(st)
    call P_SetThingPosition(mo)
    s = mo_sector(mo)
    mo%floorz = sectors(s)%floorheight
    mo%ceilingz = sectors(s)%ceilingheight
    if (z == ONFLOORZ) then
      mo%z = mo%floorz
    else if (z == ONCEILINGZ) then
      mo%z = mo%ceilingz - mi_height(type)
    else
      mo%z = z
    end if
    mo%func = TH_MOBJ
    call P_AddThinker(mo)
  end function

  subroutine P_RemoveMobj(mo)
    type(mobj_t), target :: mo
    if (iand(mo%flags, MF_SPECIAL) /= 0 .and. iand(mo%flags, MF_DROPPED) == 0 .and. &
        mo%type /= MT_INV .and. mo%type /= MT_INS) then
      itemrespawnque(iquehead) = mo%spawnpoint
      itemrespawntime(iquehead) = leveltime
      iquehead = iand(iquehead + 1, 127)
      if (iquehead == iquetail) iquetail = iand(iquetail + 1, 127)
    end if
    call P_UnsetThingPosition(mo)
    call S_StopSound(mo)
    mo%func = TH_REMOVED
  end subroutine

  subroutine P_RespawnSpecials()
    type(mapthing_t) :: mt
    type(mobj_t), pointer :: mo
    integer :: x, y, z, i, s
    if (deathmatch /= 2) return
    if (iquehead == iquetail) return
    if (leveltime - itemrespawntime(iquetail) < 30*35) return
    mt = itemrespawnque(iquetail)
    x = mt%x*65536; y = mt%y*65536
    s = subsectors(R_PointInSubsector(x, y))%sector
    mo => P_SpawnMobj(x, y, sectors(s)%floorheight, MT_IFOG)
    call S_StartSound(mo, sfx_itmbk)
    do i = 0, NUMMOBJTYPES-1
      if (mi_doomednum(i) == mt%type) exit
    end do
    if (i < NUMMOBJTYPES) then
      z = merge(ONCEILINGZ, ONFLOORZ, iand(mi_flags(i), MF_SPAWNCEILING) /= 0)
      mo => P_SpawnMobj(x, y, z, i)
      mo%spawnpoint = mt
      mo%angle = ANG45*(mt%angle/45)
    end if
    iquetail = iand(iquetail + 1, 127)
  end subroutine

  subroutine P_SpawnPuff(x, y, z)
    integer, intent(in) :: x, y, z
    type(mobj_t), pointer :: th
    integer :: zz
    zz = z + shiftl(P_SubRandom(), 10)
    th => P_SpawnMobj(x, y, zz, MT_PUFF)
    th%momz = FRACUNIT
    th%tics = th%tics - iand(P_Random(), 3)
    if (th%tics < 1) th%tics = 1
    if (attackrange == MELEERANGE) call P_SetState(th, S_PUFF3)
  end subroutine

  subroutine P_SpawnBlood(x, y, z, damage)
    integer, intent(in) :: x, y, z, damage
    type(mobj_t), pointer :: th
    integer :: zz
    zz = z + shiftl(P_SubRandom(), 10)
    th => P_SpawnMobj(x, y, zz, MT_BLOOD)
    th%momz = FRACUNIT*2
    th%tics = th%tics - iand(P_Random(), 3)
    if (th%tics < 1) th%tics = 1
    if (damage <= 12 .and. damage >= 9) then
      call P_SetState(th, S_BLOOD2)
    else if (damage < 9) then
      call P_SetState(th, S_BLOOD3)
    end if
  end subroutine

  subroutine P_CheckMissileSpawn(th)
    type(mobj_t), target :: th
    th%tics = th%tics - iand(P_Random(), 3)
    if (th%tics < 1) th%tics = 1
    th%x = th%x + shifta(th%momx, 1)
    th%y = th%y + shifta(th%momy, 1)
    th%z = th%z + shifta(th%momz, 1)
    if (.not. P_TryMove(th, th%x, th%y)) call P_ExplodeMissile(th)
  end subroutine

  function P_SpawnMissile(source, dest, type) result(th)
    type(mobj_t), target :: source, dest
    integer, intent(in) :: type
    type(mobj_t), pointer :: th
    integer :: an, dist
    th => P_SpawnMobj(source%x, source%y, source%z + 32*FRACUNIT, type)
    if (mi_seesound(type) /= 0) call S_StartSound(th, mi_seesound(type))
    th%target => source
    an = PointToAngle2(source%x, source%y, dest%x, dest%y)
    if (iand(dest%flags, MF_SHADOW) /= 0) an = an + shiftl(P_SubRandom(), 20)
    th%angle = an
    an = shiftr(an, 19)
    th%momx = FixedMul(mi_speed(type), finecos(an))
    th%momy = FixedMul(mi_speed(type), finesine(an))
    dist = AproxDistance(dest%x - source%x, dest%y - source%y)/mi_speed(type)
    if (dist < 1) dist = 1
    th%momz = (dest%z - source%z)/dist
    call P_CheckMissileSpawn(th)
  end function

  subroutine P_SpawnPlayerMissile(source, type)
    type(mobj_t), target :: source
    integer, intent(in) :: type
    type(mobj_t), pointer :: th
    integer :: an, slope
    an = source%angle
    slope = P_AimLineAttack(source, an, 1024*FRACUNIT)
    if (.not. associated(linetarget)) then
      an = an + shiftl(1, 26)
      slope = P_AimLineAttack(source, an, 1024*FRACUNIT)
      if (.not. associated(linetarget)) then
        an = an - shiftl(2, 26)
        slope = P_AimLineAttack(source, an, 1024*FRACUNIT)
      end if
      if (.not. associated(linetarget)) then
        an = source%angle; slope = 0
      end if
    end if
    th => P_SpawnMobj(source%x, source%y, source%z + 32*FRACUNIT, type)
    if (mi_seesound(type) /= 0) call S_StartSound(th, mi_seesound(type))
    th%target => source
    th%angle = an
    an = shiftr(an, 19)
    th%momx = FixedMul(mi_speed(type), finecos(an))
    th%momy = FixedMul(mi_speed(type), finesine(an))
    th%momz = FixedMul(mi_speed(type), slope)
    call P_CheckMissileSpawn(th)
  end subroutine
