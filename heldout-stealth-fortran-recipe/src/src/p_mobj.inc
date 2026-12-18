! ---- chapter 04: objects, states, movement, creation, missiles, puffs, blood ----

  integer function pspread()
    integer :: a, b
    a = P_Random()
    b = P_Random()
    pspread = a - b
  end function

  ! makes t the target of m; the Stealth variant remembers the time (VARIANT §4)
  subroutine set_target(m, t)
    integer, intent(in) :: m, t
    mobjs(m)%target = t
    if (t /= 0) mobjs(m)%lastseen = leveltime
  end subroutine

  integer function P_SpawnMobj(x, y, z, type)
    integer, intent(in) :: x, y, z, type
    type(mobj_t), allocatable :: t(:)
    integer :: m, st
    if (nummobjs + 1 > size(mobjs)) then
      allocate(t(1:2*size(mobjs)))
      t(1:nummobjs) = mobjs(1:nummobjs)
      call move_alloc(t, mobjs)
    end if
    nummobjs = nummobjs + 1
    m = nummobjs
    mobjs(m) = mobj_t()
    mobjs(m)%type = type
    mobjs(m)%x = x
    mobjs(m)%y = y
    mobjs(m)%radius = mi_radius(type)
    mobjs(m)%height = mi_height(type)
    mobjs(m)%flags = mi_flags(type)
    mobjs(m)%health = mi_spawnhealth(type)
    if (gameskill /= 4) mobjs(m)%reactiontime = mi_reactiontime(type)
    mobjs(m)%lastlook = mod(P_Random(), 4)
    st = mi_spawnstate(type)
    mobjs(m)%state = st
    mobjs(m)%tics = st_tics(st)
    mobjs(m)%sprite = st_sprite(st)
    mobjs(m)%frame = st_frame(st)
    mobjs(m)%lastseen = 0
    call P_SetThingPosition(m)
    mobjs(m)%floorz = sectors(mobjs(m)%sector)%floorheight
    mobjs(m)%ceilingz = sectors(mobjs(m)%sector)%ceilingheight
    if (z == ONFLOORZ) then
      mobjs(m)%z = mobjs(m)%floorz
    else if (z == ONCEILINGZ) then
      mobjs(m)%z = mobjs(m)%ceilingz - mi_height(type)
    else
      mobjs(m)%z = z
    end if
    mobjs(m)%thinker = P_AddThinker(TK_MOBJ, m)
    P_SpawnMobj = m
  end function

  subroutine P_RemoveMobj(m)
    integer, intent(in) :: m
    if (mobjs(m)%removed) return
    if (iand(mobjs(m)%flags, MF_PICKUP) /= 0 .and. iand(mobjs(m)%flags, MF_DROPPED) == 0 .and. &
         mobjs(m)%type /= MT_INVULNERABILITY .and. mobjs(m)%type /= MT_PARTIAL_INVISIBILITY) then
      itemrespawnque(1, iquehead) = mobjs(m)%sp_x
      itemrespawnque(2, iquehead) = mobjs(m)%sp_y
      itemrespawnque(3, iquehead) = mobjs(m)%sp_angle
      itemrespawnque(4, iquehead) = mobjs(m)%sp_type
      itemrespawnque(5, iquehead) = mobjs(m)%sp_options
      itemrespawntime(iquehead) = leveltime
      iquehead = iand(iquehead + 1, 127)
      if (iquehead == iquetail) iquetail = iand(iquetail + 1, 127)
    end if
    call P_UnsetThingPosition(m)
    call S_StopSound(m)
    call P_RemoveThinker(mobjs(m)%thinker)
    mobjs(m)%removed = .true.
  end subroutine

  ! enters a state (chapter 04 §2). Returns false if the object was removed by state 0.
  logical function P_SetMobjState(m, state0)
    integer, intent(in) :: m, state0
    integer :: state, cnt
    state = state0
    cnt = 0
    do
      if (state == 0) then
        mobjs(m)%state = 0
        call P_RemoveMobj(m)
        P_SetMobjState = .false.
        return
      end if
      mobjs(m)%state = state
      mobjs(m)%tics = st_tics(state)
      mobjs(m)%sprite = st_sprite(state)
      mobjs(m)%frame = st_frame(state)
      if (st_action(state) /= 0) call call_action(m, st_action(state))
      state = st_next(state)
      if (mobjs(m)%tics /= 0) exit
      cnt = cnt + 1
      if (cnt > 100000) call I_Error('P_SetMobjState: endless chain of states')
    end do
    P_SetMobjState = .true.
  end function

  subroutine set_state_void(m, st)
    integer, intent(in) :: m, st
    logical :: r
    r = P_SetMobjState(m, st)
  end subroutine

  ! ---- §4.1 ----
  subroutine P_XYMovement(mo)
    integer, intent(in) :: mo
    integer :: xmove, ymove, ptryx, ptryy, p, cl, bs, sec
    integer, parameter :: MAXMOVE = 30 * FRACUNIT, STOPSPEED = 4096, FRICTION = 59392
    if (mobjs(mo)%momx == 0 .and. mobjs(mo)%momy == 0) then
      if (iand(mobjs(mo)%flags, MF_CHARGING) /= 0) then
        mobjs(mo)%flags = iand(mobjs(mo)%flags, not(MF_CHARGING))
        mobjs(mo)%momx = 0; mobjs(mo)%momy = 0; mobjs(mo)%momz = 0
        call set_state_void(mo, mi_spawnstate(mobjs(mo)%type))
      end if
      return
    end if
    p = mobjs(mo)%player
    mobjs(mo)%momx = max(-MAXMOVE, min(MAXMOVE, mobjs(mo)%momx))
    mobjs(mo)%momy = max(-MAXMOVE, min(MAXMOVE, mobjs(mo)%momy))
    xmove = mobjs(mo)%momx
    ymove = mobjs(mo)%momy
    do
      if (xmove > MAXMOVE / 2 .or. ymove > MAXMOVE / 2) then
        ptryx = mobjs(mo)%x + xmove / 2
        ptryy = mobjs(mo)%y + ymove / 2
        xmove = shifta(xmove, 1)
        ymove = shifta(ymove, 1)
      else
        ptryx = mobjs(mo)%x + xmove
        ptryy = mobjs(mo)%y + ymove
        xmove = 0; ymove = 0
      end if
      if (.not. P_TryMove(mo, ptryx, ptryy)) then
        if (mobjs(mo)%player /= 0) then
          call P_SlideMove(mo)
        else if (iand(mobjs(mo)%flags, MF_MISSILE) /= 0) then
          cl = ceilingline
          bs = -1
          if (cl >= 0) bs = lines(cl)%backsector
          if (bs >= 0) then
            if (sectors(bs)%ceilingpic == skyflatnum) then
              call P_RemoveMobj(mo)
              return
            end if
          end if
          call P_ExplodeMissile(mo)
        else
          mobjs(mo)%momx = 0
          mobjs(mo)%momy = 0
        end if
      end if
      if (xmove == 0 .and. ymove == 0) exit
    end do
    ! slowing down
    if (p /= 0) then
      if (iand(players(p-1)%cheats, CF_NOMOMENTUM) /= 0) then
        mobjs(mo)%momx = 0; mobjs(mo)%momy = 0
        return
      end if
    end if
    if (iand(mobjs(mo)%flags, MF_MISSILE + MF_CHARGING) /= 0) return
    if (mobjs(mo)%z > mobjs(mo)%floorz) return
    if (iand(mobjs(mo)%flags, MF_CORPSE) /= 0) then
      if (mobjs(mo)%momx > FRACUNIT / 4 .or. mobjs(mo)%momx < -FRACUNIT / 4 .or. &
           mobjs(mo)%momy > FRACUNIT / 4 .or. mobjs(mo)%momy < -FRACUNIT / 4) then
        sec = subsectors(mobjs(mo)%subsector)%sector
        if (mobjs(mo)%floorz /= sectors(sec)%floorheight) return
      end if
    end if
    if (mobjs(mo)%momx > -STOPSPEED .and. mobjs(mo)%momx < STOPSPEED .and. &
         mobjs(mo)%momy > -STOPSPEED .and. mobjs(mo)%momy < STOPSPEED .and. &
         (p == 0 .or. (players(max(p,1)-1)%cmd%forwardmove == 0 .and. players(max(p,1)-1)%cmd%sidemove == 0))) then
      if (p /= 0) then
        if (players(p-1)%mo /= 0) then
          if (mobjs(players(p-1)%mo)%state >= S_PLAYER_CHASE_1 .and. mobjs(players(p-1)%mo)%state <= S_PLAYER_CHASE_4) &
               call set_state_void(players(p-1)%mo, S_PLAYER)
        end if
      end if
      mobjs(mo)%momx = 0
      mobjs(mo)%momy = 0
    else
      mobjs(mo)%momx = fixmul(mobjs(mo)%momx, FRICTION)
      mobjs(mo)%momy = fixmul(mobjs(mo)%momy, FRICTION)
    end if
  end subroutine

  ! ---- §4.2 ----
  subroutine P_ZMovement(mo)
    integer, intent(in) :: mo
    integer :: p, dist, delta, tg
    integer, parameter :: GRAVITY = FRACUNIT, FLOATSPEED = 4 * FRACUNIT
    p = mobjs(mo)%player
    if (p /= 0 .and. mobjs(mo)%z < mobjs(mo)%floorz) then
      players(p-1)%viewheight = players(p-1)%viewheight - (mobjs(mo)%floorz - mobjs(mo)%z)
      players(p-1)%deltaviewheight = shifta(VIEWHEIGHT - players(p-1)%viewheight, 3)
    end if
    mobjs(mo)%z = mobjs(mo)%z + mobjs(mo)%momz
    tg = mobjs(mo)%target
    if (iand(mobjs(mo)%flags, MF_FLOATS) /= 0 .and. tg /= 0) then
      if (iand(mobjs(mo)%flags, MF_CHARGING + MF_ADJUSTING_HEIGHT) == 0) then
        dist = P_AproxDistance(mobjs(mo)%x - mobjs(tg)%x, mobjs(mo)%y - mobjs(tg)%y)
        delta = mobjs(tg)%z + shifta(mobjs(mo)%height, 1) - mobjs(mo)%z
        if (delta < 0 .and. dist < -(delta * 3)) then
          mobjs(mo)%z = mobjs(mo)%z - FLOATSPEED
        else if (delta > 0 .and. dist < delta * 3) then
          mobjs(mo)%z = mobjs(mo)%z + FLOATSPEED
        end if
      end if
    end if
    if (mobjs(mo)%z <= mobjs(mo)%floorz) then
      if (gameversion >= GV_ULTIMATE .and. iand(mobjs(mo)%flags, MF_CHARGING) /= 0) mobjs(mo)%momz = -mobjs(mo)%momz
      if (mobjs(mo)%momz < 0) then
        if (p /= 0 .and. mobjs(mo)%momz < -GRAVITY * 8) then
          players(p-1)%deltaviewheight = shifta(mobjs(mo)%momz, 3)
          call S_StartSound(mo, sfx_oof)
        end if
        mobjs(mo)%momz = 0
      end if
      mobjs(mo)%z = mobjs(mo)%floorz
      if (gameversion < GV_ULTIMATE .and. iand(mobjs(mo)%flags, MF_CHARGING) /= 0) mobjs(mo)%momz = -mobjs(mo)%momz
      if (iand(mobjs(mo)%flags, MF_MISSILE) /= 0 .and. iand(mobjs(mo)%flags, MF_NO_CLIPPING) == 0) then
        call P_ExplodeMissile(mo)
        return
      end if
    else if (iand(mobjs(mo)%flags, MF_NO_GRAVITY) == 0) then
      if (mobjs(mo)%momz == 0) then
        mobjs(mo)%momz = -GRAVITY * 2
      else
        mobjs(mo)%momz = mobjs(mo)%momz - GRAVITY
      end if
    end if
    if (mobjs(mo)%z + mobjs(mo)%height > mobjs(mo)%ceilingz) then
      if (mobjs(mo)%momz > 0) mobjs(mo)%momz = 0
      mobjs(mo)%z = mobjs(mo)%ceilingz - mobjs(mo)%height
      if (iand(mobjs(mo)%flags, MF_CHARGING) /= 0) mobjs(mo)%momz = -mobjs(mo)%momz
      if (iand(mobjs(mo)%flags, MF_MISSILE) /= 0 .and. iand(mobjs(mo)%flags, MF_NO_CLIPPING) == 0) then
        call P_ExplodeMissile(mo)
        return
      end if
    end if
  end subroutine

  ! ---- §8.1 ----
  subroutine P_NightmareRespawn(mobj)
    integer, intent(in) :: mobj
    integer :: x, y, z, mo, sec, t
    x = mobjs(mobj)%sp_x * FRACUNIT
    y = mobjs(mobj)%sp_y * FRACUNIT
    if (.not. P_CheckPosition(mobj, x, y)) return
    sec = subsectors(mobjs(mobj)%subsector)%sector
    mo = P_SpawnMobj(mobjs(mobj)%x, mobjs(mobj)%y, sectors(sec)%floorheight, MT_TELEPORT_FOG)
    call S_StartSound(mo, sfx_telept)
    sec = sector_at(x, y)
    mo = P_SpawnMobj(x, y, sectors(sec)%floorheight, MT_TELEPORT_FOG)
    call S_StartSound(mo, sfx_telept)
    t = mobjs(mobj)%type
    if (iand(mi_flags(t), MF_HANGS_FROM_CEILING) /= 0) then
      z = ONCEILINGZ
    else
      z = ONFLOORZ
    end if
    mo = P_SpawnMobj(x, y, z, t)
    mobjs(mo)%sp_x = mobjs(mobj)%sp_x; mobjs(mo)%sp_y = mobjs(mobj)%sp_y
    mobjs(mo)%sp_angle = mobjs(mobj)%sp_angle; mobjs(mo)%sp_type = mobjs(mobj)%sp_type
    mobjs(mo)%sp_options = mobjs(mobj)%sp_options
    mobjs(mo)%angle = ANG45 * (mobjs(mobj)%sp_angle / 45)
    if (iand(mobjs(mobj)%sp_options, 8) /= 0) mobjs(mo)%flags = ior(mobjs(mo)%flags, MF_AMBUSH)
    mobjs(mo)%reactiontime = 18
    call P_RemoveMobj(mobj)
  end subroutine

  ! ---- §4 ----
  subroutine P_MobjThinker(mo)
    integer, intent(in) :: mo
    if (mobjs(mo)%removed) return
    if (mobjs(mo)%momx /= 0 .or. mobjs(mo)%momy /= 0 .or. iand(mobjs(mo)%flags, MF_CHARGING) /= 0) then
      call P_XYMovement(mo)
      if (mobjs(mo)%removed) return
    end if
    if (mobjs(mo)%z /= mobjs(mo)%floorz .or. mobjs(mo)%momz /= 0) then
      call P_ZMovement(mo)
      if (mobjs(mo)%removed) return
    end if
    if (mobjs(mo)%tics /= -1) then
      mobjs(mo)%tics = mobjs(mo)%tics - 1
      if (mobjs(mo)%tics == 0) then
        call set_state_void(mo, st_next(mobjs(mo)%state))
      end if
    else
      if (iand(mobjs(mo)%flags, MF_COUNTS_AS_KILL) == 0) return
      if (.not. respawnmonsters) return
      mobjs(mo)%movecount = mobjs(mo)%movecount + 1
      if (mobjs(mo)%movecount < 12 * 35) return
      if (iand(leveltime, 31) /= 0) return
      if (P_Random() > 4) return
      call P_NightmareRespawn(mo)
    end if
  end subroutine

  ! ---- §8.2 ----
  subroutine P_RespawnSpecials()
    integer :: x, y, z, sec, mo, i, t
    if (deathmatch /= 2) return
    if (iquehead == iquetail) return
    if (leveltime - itemrespawntime(iquetail) < 30 * 35) return
    x = itemrespawnque(1, iquetail) * FRACUNIT
    y = itemrespawnque(2, iquetail) * FRACUNIT
    sec = sector_at(x, y)
    z = sectors(sec)%floorheight
    mo = P_SpawnMobj(x, y, z, MT_ITEM_FOG)
    call S_StartSound(mo, sfx_itmbk)
    t = -1
    do i = 0, NUMMOBJTYPES - 1
      if (mi_doomednum(i) == itemrespawnque(4, iquetail)) then
        t = i
        exit
      end if
    end do
    if (t < 0) call I_Error('P_RespawnSpecials: failed to find mobj type')
    if (iand(mi_flags(t), MF_HANGS_FROM_CEILING) /= 0) then
      z = ONCEILINGZ
    else
      z = ONFLOORZ
    end if
    mo = P_SpawnMobj(x, y, z, t)
    mobjs(mo)%sp_x = itemrespawnque(1, iquetail); mobjs(mo)%sp_y = itemrespawnque(2, iquetail)
    mobjs(mo)%sp_angle = itemrespawnque(3, iquetail); mobjs(mo)%sp_type = itemrespawnque(4, iquetail)
    mobjs(mo)%sp_options = itemrespawnque(5, iquetail)
    mobjs(mo)%angle = ANG45 * (itemrespawnque(3, iquetail) / 45)
    iquetail = iand(iquetail + 1, 127)
  end subroutine

  ! ---- §7.1 ----
  subroutine P_SpawnPlayer(mt)
    integer, intent(in) :: mt(5)
    integer :: p, mobj, i
    p = mt(4) - 1
    if (p < 0 .or. p > 3) return
    if (.not. playeringame(p)) return
    if (players(p)%playerstate == PST_REBORN) call G_PlayerReborn(p)
    mobj = P_SpawnMobj(mt(1) * FRACUNIT, mt(2) * FRACUNIT, ONFLOORZ, MT_PLAYER)
    if (mt(4) > 1) mobjs(mobj)%flags = mobjs(mobj)%flags + (mt(4) - 1) * 67108864
    mobjs(mobj)%angle = ANG45 * (mt(3) / 45)
    mobjs(mobj)%player = p + 1
    mobjs(mobj)%health = players(p)%health
    players(p)%mo = mobj
    players(p)%playerstate = PST_LIVE
    players(p)%refire = 0
    players(p)%hasmessage = .false.
    players(p)%damagecount = 0
    players(p)%bonuscount = 0
    players(p)%extralight = 0
    players(p)%fixedcolormap = 0
    players(p)%viewheight = VIEWHEIGHT
    call P_SetupPsprites(p)
    if (deathmatch /= 0) then
      do i = 0, 5
        players(p)%cards(i) = .true.
      end do
    end if
    if (p == consoleplayer) then
      call ST_Start()
      call HU_Start()
    end if
  end subroutine

  ! chapter 04 §7.4
  subroutine G_PlayerReborn(p)
    integer, intent(in) :: p
    integer :: frags(0:3), kc, ic, sc
    frags = players(p)%frags
    kc = players(p)%killcount; ic = players(p)%itemcount; sc = players(p)%secretcount
    players(p) = player_t()
    players(p)%frags = frags
    players(p)%killcount = kc; players(p)%itemcount = ic; players(p)%secretcount = sc
    players(p)%usedown = .true.
    players(p)%attackdown = .true.
    players(p)%playerstate = PST_LIVE
    players(p)%health = deh_initial_health
    players(p)%readyweapon = WP_PISTOL
    players(p)%pendingweapon = WP_PISTOL
    players(p)%weaponowned(WP_FIST) = .true.
    players(p)%weaponowned(WP_PISTOL) = .true.
    players(p)%ammo(AM_CLIP) = deh_initial_bullets
    players(p)%maxammo = maxammo_start
  end subroutine

  ! ---- §5.2 ----
  subroutine P_SpawnMapThing(mt)
    integer, intent(in) :: mt(5)
    integer :: bit, i, t, x, y, z, mobj
    if (mt(4) == 11) then
      if (numdmstarts < 10) then
        numdmstarts = numdmstarts + 1
        deathmatchstarts(:, numdmstarts) = mt
      end if
      return
    end if
    if (mt(4) <= 0) return
    if (mt(4) <= 4) then
      playerstarts(:, mt(4) - 1) = mt
      playerstart_set(mt(4) - 1) = .true.
      if (deathmatch == 0) call P_SpawnPlayer(mt)
      return
    end if
    if (.not. netgame .and. iand(mt(5), 16) /= 0) return
    if (gameskill == 0) then
      bit = 1
    else if (gameskill == 4) then
      bit = 4
    else if (gameskill < 0) then
      bit = ishft(1, 30)
    else
      bit = ishft(1, gameskill - 1)
    end if
    if (iand(mt(5), bit) == 0) return
    t = -1
    do i = 0, NUMMOBJTYPES - 1
      if (mi_doomednum(i) == mt(4)) then
        t = i
        exit
      end if
    end do
    if (t < 0) call I_Error('P_SpawnMapThing: Unknown type ' // itoa(mt(4)) // ' at (' // itoa(mt(1)) // ', ' // &
         itoa(mt(2)) // ')')
    if (deathmatch /= 0 .and. iand(mi_flags(t), MF_NOT_IN_DEATHMATCH) /= 0) return
    if (nomonsters .and. (t == MT_LOST_SOUL .or. iand(mi_flags(t), MF_COUNTS_AS_KILL) /= 0)) return
    x = mt(1) * FRACUNIT
    y = mt(2) * FRACUNIT
    if (iand(mi_flags(t), MF_HANGS_FROM_CEILING) /= 0) then
      z = ONCEILINGZ
    else
      z = ONFLOORZ
    end if
    mobj = P_SpawnMobj(x, y, z, t)
    mobjs(mobj)%sp_x = mt(1); mobjs(mobj)%sp_y = mt(2); mobjs(mobj)%sp_angle = mt(3)
    mobjs(mobj)%sp_type = mt(4); mobjs(mobj)%sp_options = mt(5)
    if (mobjs(mobj)%tics > 0) mobjs(mobj)%tics = 1 + mod(P_Random(), mobjs(mobj)%tics)
    if (iand(mobjs(mobj)%flags, MF_COUNTS_AS_KILL) /= 0) totalkills = totalkills + 1
    if (iand(mobjs(mobj)%flags, MF_COUNTS_AS_ITEM) /= 0) totalitems = totalitems + 1
    mobjs(mobj)%angle = ANG45 * (mt(3) / 45)
    if (iand(mt(5), 8) /= 0) mobjs(mobj)%flags = ior(mobjs(mobj)%flags, MF_AMBUSH)
  end subroutine

  ! ---- §6 ----
  subroutine shorten_tics(m)
    integer, intent(in) :: m
    mobjs(m)%tics = mobjs(m)%tics - iand(P_Random(), 3)
    if (mobjs(m)%tics < 1) mobjs(m)%tics = 1
  end subroutine

  subroutine P_SpawnPuff(x, y, z0)
    integer, intent(in) :: x, y, z0
    integer :: z, th
    z = z0 + pspread() * 1024
    th = P_SpawnMobj(x, y, z, MT_BULLET_PUFF)
    mobjs(th)%momz = FRACUNIT
    call shorten_tics(th)
    if (attackrange == MELEERANGE) call set_state_void(th, S_BULLET_PUFF_3)
  end subroutine

  subroutine P_SpawnBlood(x, y, z0, damage)
    integer, intent(in) :: x, y, z0, damage
    integer :: z, th
    z = z0 + pspread() * 1024
    th = P_SpawnMobj(x, y, z, MT_BLOOD)
    mobjs(th)%momz = 2 * FRACUNIT
    call shorten_tics(th)
    if (damage <= 12 .and. damage >= 9) then
      call set_state_void(th, S_BLOOD_2)
    else if (damage < 9) then
      call set_state_void(th, S_BLOOD_3)
    end if
  end subroutine

  subroutine P_ExplodeMissile(mo)
    integer, intent(in) :: mo
    mobjs(mo)%momx = 0; mobjs(mo)%momy = 0; mobjs(mo)%momz = 0
    call set_state_void(mo, mi_deathstate(mobjs(mo)%type))
    call shorten_tics(mo)
    mobjs(mo)%flags = iand(mobjs(mo)%flags, not(MF_MISSILE))
    if (mi_deathsound(mobjs(mo)%type) /= 0) call S_StartSound(mo, mi_deathsound(mobjs(mo)%type))
  end subroutine

  subroutine P_CheckMissileSpawn(th)
    integer, intent(in) :: th
    call shorten_tics(th)
    mobjs(th)%x = mobjs(th)%x + shifta(mobjs(th)%momx, 1)
    mobjs(th)%y = mobjs(th)%y + shifta(mobjs(th)%momy, 1)
    mobjs(th)%z = mobjs(th)%z + shifta(mobjs(th)%momz, 1)
    if (.not. P_TryMove(th, mobjs(th)%x, mobjs(th)%y)) call P_ExplodeMissile(th)
  end subroutine

  integer function P_SpawnMissile(source, dest, type)
    integer, intent(in) :: source, dest, type
    integer :: th, an, dist, sp, dx, dy, dz, df
    dx = 0; dy = 0; dz = 0; df = 0
    if (dest /= 0) then
      dx = mobjs(dest)%x; dy = mobjs(dest)%y; dz = mobjs(dest)%z; df = mobjs(dest)%flags
    end if
    th = P_SpawnMobj(mobjs(source)%x, mobjs(source)%y, mobjs(source)%z + 32 * FRACUNIT, type)
    if (mi_seesound(type) /= 0) call S_StartSound(th, mi_seesound(type))
    call set_target(th, source)
    an = R_PointToAngle2(mobjs(source)%x, mobjs(source)%y, dx, dy)
    if (iand(df, MF_SHADOWED) /= 0) an = an + pspread() * 1048576
    mobjs(th)%angle = an
    an = ishft(an, -ANGLETOFINESHIFT)
    sp = mi_speed(type)
    mobjs(th)%momx = fixmul(sp, finecosine(an))
    mobjs(th)%momy = fixmul(sp, finesine(an))
    dist = P_AproxDistance(dx - mobjs(source)%x, dy - mobjs(source)%y)
    dist = dist / sp
    if (dist < 1) dist = 1
    mobjs(th)%momz = (dz - mobjs(source)%z) / dist
    call P_CheckMissileSpawn(th)
    P_SpawnMissile = th
  end function

  subroutine P_SpawnPlayerMissile(source, type)
    integer, intent(in) :: source, type
    integer :: an, slope, th, sp
    an = mobjs(source)%angle
    slope = P_AimLineAttack(source, an, 16 * 64 * FRACUNIT)
    if (linetarget == 0) then
      an = an + 67108864
      slope = P_AimLineAttack(source, an, 16 * 64 * FRACUNIT)
      if (linetarget == 0) then
        an = an - 134217728
        slope = P_AimLineAttack(source, an, 16 * 64 * FRACUNIT)
      end if
      if (linetarget == 0) then
        an = mobjs(source)%angle
        slope = 0
      end if
    end if
    th = P_SpawnMobj(mobjs(source)%x, mobjs(source)%y, mobjs(source)%z + 32 * FRACUNIT, type)
    if (mi_seesound(type) /= 0) call S_StartSound(th, mi_seesound(type))
    call set_target(th, source)
    mobjs(th)%angle = an
    sp = mi_speed(type)
    mobjs(th)%momx = fixmul(sp, finecosine(ishft(an, -ANGLETOFINESHIFT)))
    mobjs(th)%momy = fixmul(sp, finesine(ishft(an, -ANGLETOFINESHIFT)))
    mobjs(th)%momz = fixmul(sp, slope)
    call P_CheckMissileSpawn(th)
  end subroutine
