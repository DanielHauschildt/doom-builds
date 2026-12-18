! Chapter 04 (objects and thinkers): sec. 2 states, sec. 3 creating/removing, sec. 4 an object's turn (4.1 sideways,
! 4.2 vertical; chapter 16 sec. 16.5.1 for charging objects), sec. 5 placing map things, sec. 6 missiles/puffs/blood,
! sec. 7 players' bodies (7.1-7.4, incl. G_CheckSpot / deathmatch starts / reborn), sec. 8 coming back.
! Every procedure here is declared in m_play.f90 (see the comment there for the spec section).
submodule (m_play) p_mobj
  use m_sound
  use m_data, only: r_pointinsubsector
  implicit none

  ! 04 sec. 7.4 starting values (Misc patch values; the Freedoom files don't change them)
  integer(int32), parameter :: INITIAL_HEALTH = 100, INITIAL_BULLETS = 50
  integer(int32), parameter :: MAXSTATECHAIN = 100000   ! endless chain of 0-duration states: fatal (04 sec. 2)
  ! 04 sec. 7.2 fog shift table by direction (angle / 45 mod 8), raw values (original mistake from 180 deg on kept)
  integer(int32), parameter :: FOGDX(0:7) = [1310700, 926460, -500, -927160, 500, 1311720, 500, 927160]
  integer(int32), parameter :: FOGDY(0:7) = [500, 927160, 1310700, 926460, 876761216, -1309700, 500, 1311720]

contains

  !> angle of a map entry: angle / 45 (toward zero) times 45 degrees, wrapping (04 sec. 5.2 step 13)
  pure integer(int32) function mapangle(a)
    integer(int32), intent(in) :: a
    mapangle = wrap32(int(ANG45, int64) * int(a / 45, int64))
  end function mapangle

  !> shortening a duration: one draw, remainder by 4 subtracted, at least 1 (04 sec. 6)
  subroutine shorten_tics(mo)
    integer(int32), intent(in) :: mo
    integer(int32) :: r
    r = p_random()
    mobjs(mo)%tics = mobjs(mo)%tics - iand(r, 3)
    if (mobjs(mo)%tics < 1) mobjs(mo)%tics = 1
  end subroutine shorten_tics

  integer(int32) function sector_of(mo)
    integer(int32), intent(in) :: mo
    sector_of = subsectors(mobjs(mo)%subsector)%sector
  end function sector_of

  ! ------------------------------------------------------------------ 04 sec. 3.1
  module procedure p_spawnmobj
    integer(int32) :: st, sec
    mo = mobj_alloc()
    associate (m => mobjs(mo), info => mobjinfo(type))
      m%type = type
      m%x = x
      m%y = y
      m%radius = info%radius
      m%height = info%height
      m%flags = info%flags
      m%health = info%spawnhealth
      if (gameskill /= SK_NIGHTMARE) m%reactiontime = info%reactiontime
      m%lastlook = mod(p_random(), MAXPLAYERS)
      st = info%spawnstate
      m%state = st
      m%tics = states(st)%tics
      m%sprite = states(st)%sprite
      m%frame = states(st)%frame
    end associate
    call p_setthingposition(mo)
    sec = subsectors(mobjs(mo)%subsector)%sector
    mobjs(mo)%floorz = sectors(sec)%floorheight
    mobjs(mo)%ceilingz = sectors(sec)%ceilingheight
    if (z == ONFLOORZ) then
      mobjs(mo)%z = mobjs(mo)%floorz
    else if (z == ONCEILINGZ) then
      mobjs(mo)%z = mobjs(mo)%ceilingz - mobjinfo(type)%height
    else
      mobjs(mo)%z = z
    end if
    mobjs(mo)%thinker = th_add(TH_MOBJ, mo)
  end procedure p_spawnmobj

  ! ------------------------------------------------------------------ 04 sec. 3.2
  module procedure p_removemobj
    if (mo <= 0) return
    if (mobjs(mo)%removed) return     ! guard: never unlink twice
    associate (m => mobjs(mo))
      if (iand(m%flags, MF_PICKUP) /= 0 .and. iand(m%flags, MF_DROPPED) == 0 .and. &
          m%type /= MT_INVULNERABILITY .and. m%type /= MT_PARTIAL_INVISIBILITY) then
        itemrespawnque(iquehead) = m%spawnpoint
        itemrespawntime(iquehead) = leveltime
        iquehead = iand(iquehead + 1, ITEMQUESIZE - 1)
        if (iquehead == iquetail) iquetail = iand(iquetail + 1, ITEMQUESIZE - 1)
      end if
    end associate
    call p_unsetthingposition(mo)
    call s_stopsound(mo)
    mobjs(mo)%removed = .true.
    call th_remove(mobjs(mo)%thinker)
  end procedure p_removemobj

  ! ------------------------------------------------------------------ 04 sec. 2
  module procedure p_setmobjstate
    integer(int32) :: st, n
    st = state
    n = 0
    do
      if (st == 0) then
        mobjs(mo)%state = 0
        call p_removemobj(mo)
        alive = .false.
        return
      end if
      mobjs(mo)%state = st
      mobjs(mo)%tics = states(st)%tics
      mobjs(mo)%sprite = states(st)%sprite
      mobjs(mo)%frame = states(st)%frame
      if (states(st)%action /= 0) call p_callaction(states(st)%action, mo, -1, -1)
      st = states(st)%nextstate
      if (mobjs(mo)%tics /= 0) exit
      n = n + 1
      if (n > MAXSTATECHAIN) call i_error('P_SetMobjState: endless chain of states of duration 0')
    end do
    alive = .true.
  end procedure p_setmobjstate

  ! ------------------------------------------------------------------ 04 sec. 4
  module procedure p_mobjthinker
    logical :: ok
    integer(int32) :: r
    if (mobjs(mo)%momx /= 0 .or. mobjs(mo)%momy /= 0 .or. iand(mobjs(mo)%flags, MF_CHARGING) /= 0) then
      call p_xymovement(mo)
      if (mobjs(mo)%removed) return
    end if
    if (mobjs(mo)%z /= mobjs(mo)%floorz .or. mobjs(mo)%momz /= 0) then
      call p_zmovement(mo)
      if (mobjs(mo)%removed) return
    end if
    if (mobjs(mo)%tics /= -1) then
      mobjs(mo)%tics = mobjs(mo)%tics - 1
      if (mobjs(mo)%tics == 0) ok = p_setmobjstate(mo, states(mobjs(mo)%state)%nextstate)
    else
      if (iand(mobjs(mo)%flags, MF_COUNTS_AS_KILL) == 0) return
      if (.not. respawnmonsters) return
      mobjs(mo)%movecount = mobjs(mo)%movecount + 1
      if (mobjs(mo)%movecount < 12 * TICRATE) return
      if (iand(leveltime, 31) /= 0) return
      r = p_random()
      if (r > 4) return
      call p_nightmarerespawn(mo)
    end if
  end procedure p_mobjthinker

  ! ------------------------------------------------------------------ 04 sec. 4.1
  module procedure p_xymovement
    integer(int32) :: pl, xmove, ymove, ptryx, ptryy, bl
    logical :: ok
    associate (m => mobjs(mo))
      if (m%momx == 0 .and. m%momy == 0) then
        if (iand(m%flags, MF_CHARGING) /= 0) then
          m%flags = iand(m%flags, not(MF_CHARGING))
          m%momx = 0; m%momy = 0; m%momz = 0
          ok = p_setmobjstate(mo, mobjinfo(m%type)%spawnstate)
        end if
        return
      end if
    end associate
    pl = mobjs(mo)%player     ! 0 none, else pn + 1 (as at the start)
    if (mobjs(mo)%momx > MAXMOVE) then
      mobjs(mo)%momx = MAXMOVE
    else if (mobjs(mo)%momx < -MAXMOVE) then
      mobjs(mo)%momx = -MAXMOVE
    end if
    if (mobjs(mo)%momy > MAXMOVE) then
      mobjs(mo)%momy = MAXMOVE
    else if (mobjs(mo)%momy < -MAXMOVE) then
      mobjs(mo)%momy = -MAXMOVE
    end if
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
        xmove = 0
        ymove = 0
      end if
      if (.not. p_trymove(mo, ptryx, ptryy)) then
        if (mobjs(mo)%player /= 0) then
          call p_slidemove(mo)
        else if (iand(mobjs(mo)%flags, MF_MISSILE) /= 0) then
          bl = ceilingline
          if (bl >= 0) then
            if (lines(bl)%backsector >= 0) then
              if (sectors(lines(bl)%backsector)%ceilingpic == skyflatnum) then
                call p_removemobj(mo)     ! vanishes into the sky
                return
              end if
            end if
          end if
          call p_explodemissile(mo)
        else
          mobjs(mo)%momx = 0
          mobjs(mo)%momy = 0
        end if
      end if
      if (xmove == 0 .and. ymove == 0) exit
    end do

    ! slowing down
    associate (m => mobjs(mo))
      if (pl /= 0) then
        if (iand(players(pl - 1)%cheats, CF_NOMOMENTUM) /= 0) then
          m%momx = 0; m%momy = 0
          return
        end if
      end if
      if (iand(m%flags, ior(MF_MISSILE, MF_CHARGING)) /= 0) return
      if (m%z > m%floorz) return
      if (iand(m%flags, MF_CORPSE) /= 0) then
        if (m%momx > FRACUNIT / 4 .or. m%momx < -FRACUNIT / 4 .or. m%momy > FRACUNIT / 4 .or. &
            m%momy < -FRACUNIT / 4) then
          if (m%floorz /= sectors(subsectors(m%subsector)%sector)%floorheight) return
        end if
      end if
      if (m%momx > -STOPSPEED .and. m%momx < STOPSPEED .and. m%momy > -STOPSPEED .and. m%momy < STOPSPEED) then
        ok = .true.
        if (pl /= 0) ok = players(pl - 1)%cmd%forwardmove == 0 .and. players(pl - 1)%cmd%sidemove == 0
      else
        ok = .false.
      end if
    end associate
    if (ok) then
      if (pl /= 0) then
        if (players(pl - 1)%mo /= 0) then
          if (mobjs(players(pl - 1)%mo)%state >= S_PLAYER_CHASE_1 .and. &
              mobjs(players(pl - 1)%mo)%state <= S_PLAYER_CHASE_1 + 3) then
            ok = p_setmobjstate(players(pl - 1)%mo, S_PLAYER)
          end if
        end if
      end if
      mobjs(mo)%momx = 0
      mobjs(mo)%momy = 0
    else
      mobjs(mo)%momx = fixedmul(mobjs(mo)%momx, FRICTION)
      mobjs(mo)%momy = fixedmul(mobjs(mo)%momy, FRICTION)
    end if
  end procedure p_xymovement

  ! ------------------------------------------------------------------ 04 sec. 4.2 (16.5.1)
  module procedure p_zmovement
    integer(int32) :: pn, dist, delta, tg
    logical :: newbounce
    newbounce = gameversion >= GV_ULTIMATE
    pn = mobjs(mo)%player - 1
    if (pn >= 0) then
      if (mobjs(mo)%z < mobjs(mo)%floorz) then
        players(pn)%viewheight = players(pn)%viewheight - (mobjs(mo)%floorz - mobjs(mo)%z)
        players(pn)%deltaviewheight = shifta(VIEWHEIGHT - players(pn)%viewheight, 3)
      end if
    end if
    mobjs(mo)%z = mobjs(mo)%z + mobjs(mo)%momz
    tg = mobjs(mo)%target
    if (iand(mobjs(mo)%flags, MF_FLOATS) /= 0 .and. tg /= 0) then
      if (iand(mobjs(mo)%flags, ior(MF_CHARGING, MF_ADJUSTING_HEIGHT)) == 0) then
        dist = approx_distance(mobjs(mo)%x - mobjs(tg)%x, mobjs(mo)%y - mobjs(tg)%y)
        delta = (mobjs(tg)%z + shifta(mobjs(mo)%height, 1)) - mobjs(mo)%z
        if (delta < 0 .and. dist < -(delta * 3)) then
          mobjs(mo)%z = mobjs(mo)%z - FLOATSPEED
        else if (delta > 0 .and. dist < delta * 3) then
          mobjs(mo)%z = mobjs(mo)%z + FLOATSPEED
        end if
      end if
    end if
    associate (m => mobjs(mo))
      if (m%z <= m%floorz) then
        if (newbounce .and. iand(m%flags, MF_CHARGING) /= 0) m%momz = -m%momz
        if (m%momz < 0) then
          if (pn >= 0 .and. m%momz < -GRAVITY * 8) then
            players(pn)%deltaviewheight = shifta(m%momz, 3)
            call s_startsound(mo, SFX_OOF)
          end if
          m%momz = 0
        end if
        m%z = m%floorz
        if (.not. newbounce .and. iand(m%flags, MF_CHARGING) /= 0) m%momz = -m%momz
        if (iand(m%flags, MF_MISSILE) /= 0 .and. iand(m%flags, MF_NO_CLIPPING) == 0) then
          call p_explodemissile(mo)
          return
        end if
      else if (iand(m%flags, MF_NO_GRAVITY) == 0) then
        if (m%momz == 0) then
          m%momz = -GRAVITY * 2
        else
          m%momz = m%momz - GRAVITY
        end if
      end if
      if (m%z + m%height > m%ceilingz) then
        if (m%momz > 0) m%momz = 0
        m%z = m%ceilingz - m%height
        if (iand(m%flags, MF_CHARGING) /= 0) m%momz = -m%momz
        if (iand(m%flags, MF_MISSILE) /= 0 .and. iand(m%flags, MF_NO_CLIPPING) == 0) then
          call p_explodemissile(mo)
          return
        end if
      end if
    end associate
  end procedure p_zmovement

  ! ------------------------------------------------------------------ 04 sec. 8.1
  module procedure p_nightmarerespawn
    integer(int32) :: x, y, z, ss, fog, nm
    type(mapthing_t) :: mt
    x = shiftl(mobjs(mo)%spawnpoint%x, FRACBITS)
    y = shiftl(mobjs(mo)%spawnpoint%y, FRACBITS)
    if (.not. p_checkposition(mo, x, y)) return
    fog = p_spawnmobj(mobjs(mo)%x, mobjs(mo)%y, sectors(sector_of(mo))%floorheight, MT_TELEPORT_FOG)
    call s_startsound(fog, SFX_TELEPT)
    ss = r_pointinsubsector(x, y)
    fog = p_spawnmobj(x, y, sectors(subsectors(ss)%sector)%floorheight, MT_TELEPORT_FOG)
    call s_startsound(fog, SFX_TELEPT)
    mt = mobjs(mo)%spawnpoint
    if (iand(mobjinfo(mobjs(mo)%type)%flags, MF_HANGS_FROM_CEILING) /= 0) then
      z = ONCEILINGZ
    else
      z = ONFLOORZ
    end if
    nm = p_spawnmobj(x, y, z, mobjs(mo)%type)
    mobjs(nm)%spawnpoint = mt
    mobjs(nm)%angle = mapangle(mt%angle)
    if (iand(mt%options, MTF_AMBUSH) /= 0) mobjs(nm)%flags = ior(mobjs(nm)%flags, MF_AMBUSH)
    mobjs(nm)%reactiontime = 18
    call p_removemobj(mo)
  end procedure p_nightmarerespawn

  ! ------------------------------------------------------------------ 04 sec. 8.2
  module procedure p_respawnspecials
    integer(int32) :: x, y, z, ss, mo, i, t
    type(mapthing_t) :: mt
    if (deathmatch /= 2) return
    if (iquehead == iquetail) return
    if (leveltime - itemrespawntime(iquetail) < 30 * 35) return
    mt = itemrespawnque(iquetail)
    x = shiftl(mt%x, FRACBITS)
    y = shiftl(mt%y, FRACBITS)
    ss = r_pointinsubsector(x, y)
    mo = p_spawnmobj(x, y, sectors(subsectors(ss)%sector)%floorheight, MT_ITEM_FOG)
    call s_startsound(mo, SFX_ITMBK)
    t = -1
    do i = 0, NUMMOBJTYPES - 1
      if (mt%type == mobjinfo(i)%doomednum) then
        t = i
        exit
      end if
    end do
    if (t < 0) call i_error('P_RespawnSpecials: Failed to find mobj type with doomednum ' // itoa(mt%type))
    if (iand(mobjinfo(t)%flags, MF_HANGS_FROM_CEILING) /= 0) then
      z = ONCEILINGZ
    else
      z = ONFLOORZ
    end if
    mo = p_spawnmobj(x, y, z, t)
    mobjs(mo)%spawnpoint = mt
    mobjs(mo)%angle = mapangle(mt%angle)
    iquetail = iand(iquetail + 1, ITEMQUESIZE - 1)
  end procedure p_respawnspecials

  ! ------------------------------------------------------------------ 04 sec. 5.2
  module procedure p_spawnmapthing
    integer(int32) :: bit, i, t, z, mo, r
    if (mt%type == 11) then
      if (numdeathmatchstarts < MAX_DM_STARTS) then
        numdeathmatchstarts = numdeathmatchstarts + 1
        deathmatchstarts(numdeathmatchstarts) = mt
      end if
      return
    end if
    if (mt%type <= 0) return
    if (mt%type <= 4) then
      playerstarts(mt%type - 1) = mt
      if (deathmatch == 0) call p_spawnplayer(mt)
      return
    end if
    if (.not. netgame .and. iand(mt%options, MTF_NOTSINGLE) /= 0) return
    if (gameskill == SK_BABY) then
      bit = 1
    else if (gameskill == SK_NIGHTMARE) then
      bit = 4
    else
      bit = shiftl(1, iand(gameskill - 1, 31))
    end if
    if (iand(mt%options, bit) == 0) return
    t = -1
    do i = 0, NUMMOBJTYPES - 1
      if (mt%type == mobjinfo(i)%doomednum) then
        t = i
        exit
      end if
    end do
    if (t < 0) call i_error('P_SpawnMapThing: Unknown type ' // itoa(mt%type) // ' at (' // itoa(mt%x) // ', ' // &
                            itoa(mt%y) // ')')
    if (deathmatch /= 0 .and. iand(mobjinfo(t)%flags, MF_NOT_IN_DEATHMATCH) /= 0) return
    if (nomonsters .and. (t == MT_LOST_SOUL .or. iand(mobjinfo(t)%flags, MF_COUNTS_AS_KILL) /= 0)) return
    if (iand(mobjinfo(t)%flags, MF_HANGS_FROM_CEILING) /= 0) then
      z = ONCEILINGZ
    else
      z = ONFLOORZ
    end if
    mo = p_spawnmobj(shiftl(mt%x, FRACBITS), shiftl(mt%y, FRACBITS), z, t)
    mobjs(mo)%spawnpoint = mt
    if (mobjs(mo)%tics > 0) then
      r = p_random()
      mobjs(mo)%tics = 1 + mod(r, mobjs(mo)%tics)
    end if
    if (iand(mobjs(mo)%flags, MF_COUNTS_AS_KILL) /= 0) totalkills = totalkills + 1
    if (iand(mobjs(mo)%flags, MF_COUNTS_AS_ITEM) /= 0) totalitems = totalitems + 1
    mobjs(mo)%angle = mapangle(mt%angle)
    if (iand(mt%options, MTF_AMBUSH) /= 0) mobjs(mo)%flags = ior(mobjs(mo)%flags, MF_AMBUSH)
  end procedure p_spawnmapthing

  ! ------------------------------------------------------------------ 04 sec. 7.1
  module procedure p_spawnplayer
    integer(int32) :: pn, mo, i
    pn = mt%type - 1
    if (pn < 0 .or. pn >= MAXPLAYERS) return     ! type 0 (or out of range after 05 sec. 14.2): no body
    if (.not. playeringame(pn)) return
    if (players(pn)%playerstate == PST_REBORN) call p_playerreborn(pn)
    mo = p_spawnmobj(shiftl(mt%x, FRACBITS), shiftl(mt%y, FRACBITS), ONFLOORZ, MT_PLAYER)
    if (mt%type > 1) mobjs(mo)%flags = mobjs(mo)%flags + shiftl(mt%type - 1, MF_TRANSSHIFT)
    mobjs(mo)%angle = mapangle(mt%angle)
    mobjs(mo)%player = pn + 1
    mobjs(mo)%health = players(pn)%health
    associate (p => players(pn))
      p%mo = mo
      p%playerstate = PST_LIVE
      p%refire = 0
      p%message = ''
      p%damagecount = 0
      p%bonuscount = 0
      p%extralight = 0
      p%fixedcolormap = 0
      p%viewheight = VIEWHEIGHT
    end associate
    call p_setuppsprites(pn)
    if (deathmatch /= 0) then
      do i = 0, NUMCARDS - 1
        players(pn)%cards(i) = .true.
      end do
    end if
    ! 7.1 step 9: for the local player the status bar and messages start anew (ST_Start, HU_Start, chapter 10).
    ! UI-only: through the hook that the game loop / UI sets (m_defs).
    if (pn == consoleplayer) then
      if (associated(playerspawn_hook)) call playerspawn_hook()
    end if
  end procedure p_spawnplayer

  ! ------------------------------------------------------------------ 04 sec. 7.4
  module procedure p_playerreborn
    integer(int32) :: frags(0:MAXPLAYERS-1), kc, ic, sc
    logical :: tm
    frags = players(pn)%frags
    kc = players(pn)%killcount
    ic = players(pn)%itemcount
    sc = players(pn)%secretcount
    tm = players(pn)%turbo_marked
    players(pn) = player_t()
    associate (p => players(pn))
      p%pendingweapon = 0
      p%frags = frags
      p%killcount = kc
      p%itemcount = ic
      p%secretcount = sc
      p%turbo_marked = tm
      p%message = ''
      p%usedown = .true.
      p%attackdown = .true.
      p%playerstate = PST_LIVE
      p%health = INITIAL_HEALTH
      p%readyweapon = WP_PISTOL
      p%pendingweapon = WP_PISTOL
      p%weaponowned(WP_FIST) = .true.
      p%weaponowned(WP_PISTOL) = .true.
      p%ammo(AM_CLIP) = INITIAL_BULLETS
      p%maxammo = maxammo_default
    end associate
  end procedure p_playerreborn

  ! ------------------------------------------------------------------ 04 sec. 7.2 / 7.3 (G_CheckSpot)
  module procedure p_checkspot
    integer(int32) :: x, y, i, ss, an, fog
    x = shiftl(mt%x, FRACBITS)
    y = shiftl(mt%y, FRACBITS)
    if (players(pn)%mo == 0) then
      ! first spawn of the level, before bodies: the start is free unless a lower player's body stands exactly there
      ok = .true.
      do i = 0, pn - 1
        if (.not. playeringame(i)) cycle
        if (players(i)%mo == 0) cycle
        if (mobjs(players(i)%mo)%x == x .and. mobjs(players(i)%mo)%y == y) then
          ok = .false.
          return
        end if
      end do
      return
    end if
    ok = p_checkposition(players(pn)%mo, x, y)
    if (.not. ok) return
    if (bodyqueslot >= BODYQUESIZE) call p_removemobj(bodyque(mod(bodyqueslot, BODYQUESIZE)))
    bodyque(mod(bodyqueslot, BODYQUESIZE)) = players(pn)%mo
    bodyqueslot = bodyqueslot + 1
    ss = r_pointinsubsector(x, y)
    an = iand(mt%angle / 45, 7)
    fog = p_spawnmobj(x + FOGDX(an), y + FOGDY(an), sectors(subsectors(ss)%sector)%floorheight, MT_TELEPORT_FOG)
    if (players(consoleplayer)%viewz /= 1) call s_startsound(fog, SFX_TELEPT)
  end procedure p_checkspot

  ! ------------------------------------------------------------------ 04 sec. 7.3
  module procedure p_deathmatchspawnplayer
    integer(int32) :: j, i, r, sel
    sel = numdeathmatchstarts
    if (sel < 4) call i_error('Only ' // itoa(sel) // ' deathmatch spots, 4 required')
    do j = 1, 20
      r = p_random()
      i = mod(r, sel) + 1
      if (p_checkspot(pn, deathmatchstarts(i))) then
        deathmatchstarts(i)%type = pn + 1
        call p_spawnplayer(deathmatchstarts(i))
        return
      end if
    end do
    if (players(pn)%mo == 0 .and. playerstarts(pn)%type == 0) &
      call i_error('P_SpawnPlayer: no start for player ' // itoa(pn + 1))
    call p_spawnplayer(playerstarts(pn))
  end procedure p_deathmatchspawnplayer

  ! ------------------------------------------------------------------ 04 sec. 7.2
  module procedure p_rebornnet
    integer(int32) :: i
    if (players(pn)%mo /= 0) mobjs(players(pn)%mo)%player = 0
    if (deathmatch /= 0) then
      call p_deathmatchspawnplayer(pn)
      return
    end if
    if (p_checkspot(pn, playerstarts(pn))) then
      call p_spawnplayer(playerstarts(pn))
      return
    end if
    do i = 0, MAXPLAYERS - 1
      if (p_checkspot(pn, playerstarts(i))) then
        playerstarts(i)%type = pn + 1
        call p_spawnplayer(playerstarts(i))
        playerstarts(i)%type = i + 1
        return
      end if
    end do
    call p_spawnplayer(playerstarts(pn))
  end procedure p_rebornnet

  ! ------------------------------------------------------------------ 04 sec. 6.3
  module procedure p_spawnpuff
    integer(int32) :: th, zz
    logical :: ok
    zz = z + shiftl(p_subrandom(), 10)
    th = p_spawnmobj(x, y, zz, MT_BULLET_PUFF)
    mobjs(th)%momz = FRACUNIT
    call shorten_tics(th)
    if (attackrange == MELEERANGE) ok = p_setmobjstate(th, S_BULLET_PUFF_3)
  end procedure p_spawnpuff

  ! ------------------------------------------------------------------ 04 sec. 6.4
  module procedure p_spawnblood
    integer(int32) :: th, zz
    logical :: ok
    zz = z + shiftl(p_subrandom(), 10)
    th = p_spawnmobj(x, y, zz, MT_BLOOD)
    mobjs(th)%momz = FRACUNIT * 2
    call shorten_tics(th)
    if (damage <= 12 .and. damage >= 9) then
      ok = p_setmobjstate(th, S_BLOOD_2)
    else if (damage < 9) then
      ok = p_setmobjstate(th, S_BLOOD_3)
    end if
  end procedure p_spawnblood

  ! ------------------------------------------------------------------ 04 sec. 6.2 launch check
  module procedure p_checkmissilespawn
    call shorten_tics(th)
    mobjs(th)%x = mobjs(th)%x + shifta(mobjs(th)%momx, 1)
    mobjs(th)%y = mobjs(th)%y + shifta(mobjs(th)%momy, 1)
    mobjs(th)%z = mobjs(th)%z + shifta(mobjs(th)%momz, 1)
    if (.not. p_trymove(th, mobjs(th)%x, mobjs(th)%y)) call p_explodemissile(th)
  end procedure p_checkmissilespawn

  ! ------------------------------------------------------------------ 04 sec. 6.1
  module procedure p_explodemissile
    logical :: ok
    mobjs(mo)%momx = 0
    mobjs(mo)%momy = 0
    mobjs(mo)%momz = 0
    ok = p_setmobjstate(mo, mobjinfo(mobjs(mo)%type)%deathstate)
    call shorten_tics(mo)
    mobjs(mo)%flags = iand(mobjs(mo)%flags, not(MF_MISSILE))
    if (mobjinfo(mobjs(mo)%type)%deathsound /= 0) call s_startsound(mo, mobjinfo(mobjs(mo)%type)%deathsound)
  end procedure p_explodemissile

  ! ------------------------------------------------------------------ 04 sec. 6.2 monster's missile
  module procedure p_spawnmissile
    integer(int32) :: an, dist, speed
    th = p_spawnmobj(mobjs(source)%x, mobjs(source)%y, mobjs(source)%z + 4 * 8 * FRACUNIT, type)
    if (mobjinfo(type)%seesound /= 0) call s_startsound(th, mobjinfo(type)%seesound)
    mobjs(th)%target = source
    an = point_to_angle(mobjs(source)%x, mobjs(source)%y, mobjs(dest)%x, mobjs(dest)%y)
    if (iand(mobjs(dest)%flags, MF_SHADOWED) /= 0) an = an + shiftl(p_subrandom(), 20)
    mobjs(th)%angle = an
    speed = mobjinfo(type)%speed
    mobjs(th)%momx = fixedmul(speed, fcos(an))
    mobjs(th)%momy = fixedmul(speed, fsin(an))
    dist = approx_distance(mobjs(dest)%x - mobjs(source)%x, mobjs(dest)%y - mobjs(source)%y)
    if (speed /= 0) then
      dist = dist / speed
    else
      dist = 1
    end if
    if (dist < 1) dist = 1
    mobjs(th)%momz = (mobjs(dest)%z - mobjs(source)%z) / dist
    call p_checkmissilespawn(th)
  end procedure p_spawnmissile

  ! ------------------------------------------------------------------ 04 sec. 6.2 player's missile
  module procedure p_spawnplayermissile
    integer(int32) :: an, slope, th, speed
    an = mobjs(source)%angle
    slope = p_aimlineattack(source, an, 16 * 64 * FRACUNIT)
    if (linetarget == 0) then
      an = an + shiftl(1, 26)
      slope = p_aimlineattack(source, an, 16 * 64 * FRACUNIT)
      if (linetarget == 0) then
        an = an - shiftl(2, 26)
        slope = p_aimlineattack(source, an, 16 * 64 * FRACUNIT)
      end if
      if (linetarget == 0) then
        an = mobjs(source)%angle
        slope = 0
      end if
    end if
    th = p_spawnmobj(mobjs(source)%x, mobjs(source)%y, mobjs(source)%z + 4 * 8 * FRACUNIT, type)
    if (mobjinfo(type)%seesound /= 0) call s_startsound(th, mobjinfo(type)%seesound)
    mobjs(th)%target = source
    mobjs(th)%angle = an
    speed = mobjinfo(type)%speed
    mobjs(th)%momx = fixedmul(speed, fcos(an))
    mobjs(th)%momy = fixedmul(speed, fsin(an))
    mobjs(th)%momz = fixedmul(speed, slope)
    call p_checkmissilespawn(th)
  end procedure p_spawnplayermissile

end submodule p_mobj
