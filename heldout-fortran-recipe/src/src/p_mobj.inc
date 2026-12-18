  ! ---------------------------------------------------------------- objects (chapter 04)
  logical function set_mobj_state(m, state0)
    integer, intent(in) :: m, state0
    integer :: state, guard
    state = state0
    guard = 0
    do
      if (state == 0) then
        mo(m)%state = 0
        call remove_mobj(m)
        set_mobj_state = .false.
        return
      end if
      mo(m)%state = state
      mo(m)%tics = st_tics(state)
      mo(m)%sprite = st_sprite(state)
      mo(m)%frame = st_frame(state)
      if (st_action(state) /= 0) call mobj_action(st_action(state), m)
      state = st_next(state)
      if (mo(m)%tics /= 0) exit
      guard = guard + 1
      if (guard > 100000) call fatal('P_SetMobjState: Infinite state cycle detected!')
    end do
    set_mobj_state = .true.
  end function

  subroutine set_mobj_state_s(m, state)
    integer, intent(in) :: m, state
    logical :: dummy
    dummy = set_mobj_state(m, state)
  end subroutine

  integer function spawn_mobj(x, y, z, type)
    integer(int32), intent(in) :: x, y, z
    integer, intent(in) :: type
    integer :: m, st
    m = new_mobj_slot()
    mo(m)%type = type
    mo(m)%x = x; mo(m)%y = y
    mo(m)%radius = mi_radius(type)
    mo(m)%height = mi_height(type)
    mo(m)%flags = mi_flags(type)
    mo(m)%health = mi_spawnhealth(type)
    if (gameskill /= 4) mo(m)%reactiontime = mi_reactiontime(type)
    mo(m)%lastlook = mod(p_random(), MAXPLAYERS)
    st = mi_spawnstate(type)
    mo(m)%state = st
    mo(m)%tics = st_tics(st)
    mo(m)%sprite = st_sprite(st)
    mo(m)%frame = st_frame(st)
    call set_thing_position(m)
    mo(m)%floorz = sectors(subsectors(mo(m)%subsector)%sector)%floorheight
    mo(m)%ceilingz = sectors(subsectors(mo(m)%subsector)%sector)%ceilingheight
    if (z == ONFLOORZ) then
      mo(m)%z = mo(m)%floorz
    else if (z == ONCEILINGZ) then
      mo(m)%z = mo(m)%ceilingz - mi_height(type)
    else
      mo(m)%z = z
    end if
    mo(m)%thinker = thinker_add(TK_MOBJ, m)
    spawn_mobj = m
  end function

  subroutine remove_mobj(m)
    integer, intent(in) :: m
    if (mo(m)%removed) return
    if (iand(mo(m)%flags, MF_PICKUP) /= 0 .and. iand(mo(m)%flags, MF_DROPPED) == 0 .and. &
        mo(m)%type /= MT_INVULNERABILITY .and. mo(m)%type /= MT_PARTIAL_INVISIBILITY) then
      itemrespawnmt(iquehead) = mo(m)%spawnpoint
      itemrespawntime(iquehead) = leveltime
      iquehead = iand(iquehead + 1, 127)
      if (iquehead == iquetail) iquetail = iand(iquetail + 1, 127)
    end if
    call unset_thing_position(m)
    call s_stop_sound(m)
    mo(m)%removed = .true.
    th_removed(mo(m)%thinker) = .true.
  end subroutine

  subroutine mobj_thinker(m)
    integer, intent(in) :: m
    if (mo(m)%momx /= 0 .or. mo(m)%momy /= 0 .or. iand(mo(m)%flags, MF_CHARGING) /= 0) then
      call xy_movement(m)
      if (mo(m)%removed) return
    end if
    if (mo(m)%z /= mo(m)%floorz .or. mo(m)%momz /= 0) then
      call z_movement(m)
      if (mo(m)%removed) return
    end if
    if (mo(m)%tics /= -1) then
      mo(m)%tics = mo(m)%tics - 1
      if (mo(m)%tics == 0) then
        if (.not. set_mobj_state(m, st_next(mo(m)%state))) return
      end if
    else
      if (iand(mo(m)%flags, MF_COUNTS_AS_KILL) == 0) return
      if (.not. respawnmonsters) return
      mo(m)%movecount = mo(m)%movecount + 1
      if (mo(m)%movecount < 12*35) return
      if (iand(leveltime, 31) /= 0) return
      if (p_random() > 4) return
      call nightmare_respawn(m)
    end if
  end subroutine

  subroutine xy_movement(m)
    integer, intent(in) :: m
    integer :: pl
    integer(int32) :: xmove, ymove, ptryx, ptryy
    logical :: dummy
    if (mo(m)%momx == 0 .and. mo(m)%momy == 0) then
      if (iand(mo(m)%flags, MF_CHARGING) /= 0) then
        mo(m)%flags = iand(mo(m)%flags, not(MF_CHARGING))
        mo(m)%momx = 0; mo(m)%momy = 0; mo(m)%momz = 0
        dummy = set_mobj_state(m, mi_spawnstate(mo(m)%type))
      end if
      return
    end if
    pl = mo(m)%player
    if (mo(m)%momx > MAXMOVE) then
      mo(m)%momx = MAXMOVE
    else if (mo(m)%momx < -MAXMOVE) then
      mo(m)%momx = -MAXMOVE
    end if
    if (mo(m)%momy > MAXMOVE) then
      mo(m)%momy = MAXMOVE
    else if (mo(m)%momy < -MAXMOVE) then
      mo(m)%momy = -MAXMOVE
    end if
    xmove = mo(m)%momx; ymove = mo(m)%momy
    do
      if (xmove > MAXMOVE/2 .or. ymove > MAXMOVE/2) then
        ptryx = mo(m)%x + xmove / 2
        ptryy = mo(m)%y + ymove / 2
        xmove = shifta(xmove, 1); ymove = shifta(ymove, 1)
      else
        ptryx = mo(m)%x + xmove
        ptryy = mo(m)%y + ymove
        xmove = 0; ymove = 0
      end if
      if (.not. try_move(m, ptryx, ptryy)) then
        if (mo(m)%player >= 0) then
          call slide_move(m)
        else if (iand(mo(m)%flags, MF_MISSILE) /= 0) then
          if (ceilingline /= -1) then
            if (lines(ceilingline)%backsector /= -1) then
              if (sectors(lines(ceilingline)%backsector)%ceilingpic == skyflatnum) then
                call remove_mobj(m)
                return
              end if
            end if
          end if
          call explode_missile(m)
        else
          mo(m)%momx = 0; mo(m)%momy = 0
        end if
      end if
      if (xmove == 0 .and. ymove == 0) exit
    end do
    if (pl >= 0) then
      if (iand(players(pl)%cheats, CF_NOMOMENTUM) /= 0) then
        mo(m)%momx = 0; mo(m)%momy = 0
        return
      end if
    end if
    if (iand(mo(m)%flags, MF_MISSILE + MF_CHARGING) /= 0) return
    if (mo(m)%z > mo(m)%floorz) return
    if (iand(mo(m)%flags, MF_CORPSE) /= 0) then
      if (mo(m)%momx > FRACUNIT/4 .or. mo(m)%momx < -FRACUNIT/4 .or. &
          mo(m)%momy > FRACUNIT/4 .or. mo(m)%momy < -FRACUNIT/4) then
        if (mo(m)%floorz /= sectors(mobj_sector(m))%floorheight) return
      end if
    end if
    if (mo(m)%momx > -STOPSPEED .and. mo(m)%momx < STOPSPEED .and. &
        mo(m)%momy > -STOPSPEED .and. mo(m)%momy < STOPSPEED .and. &
        (pl < 0 .or. (pl >= 0 .and. players(max(pl,0))%cmd%forwardmove == 0 .and. &
        players(max(pl,0))%cmd%sidemove == 0))) then
      if (pl >= 0) then
        if (players(pl)%mo /= 0) then
          if (mo(players(pl)%mo)%state >= S_PLAYER_CHASE_1 .and. mo(players(pl)%mo)%state <= S_PLAYER_CHASE_4) &
            dummy = set_mobj_state(players(pl)%mo, S_PLAYER)
        end if
      end if
      mo(m)%momx = 0; mo(m)%momy = 0
    else
      mo(m)%momx = fmul(mo(m)%momx, FRICTION)
      mo(m)%momy = fmul(mo(m)%momy, FRICTION)
    end if
  end subroutine

  subroutine z_movement(m)
    integer, intent(in) :: m
    integer :: pl, tg
    integer(int32) :: dist, delta
    logical :: bounce_first
    pl = mo(m)%player
    bounce_first = (gameversion >= GV_ULTIMATE)
    if (pl >= 0 .and. mo(m)%z < mo(m)%floorz) then
      players(pl)%viewheight = players(pl)%viewheight - (mo(m)%floorz - mo(m)%z)
      players(pl)%deltaviewheight = shifta(VIEWHEIGHT - players(pl)%viewheight, 3)
    end if
    mo(m)%z = mo(m)%z + mo(m)%momz
    tg = mo(m)%target
    if (iand(mo(m)%flags, MF_FLOATS) /= 0 .and. tg /= 0) then
      if (iand(mo(m)%flags, MF_CHARGING) == 0 .and. iand(mo(m)%flags, MF_ADJUSTING_HEIGHT) == 0) then
        dist = approx_distance(mo(m)%x - mo(tg)%x, mo(m)%y - mo(tg)%y)
        delta = (mo(tg)%z + shifta(mo(m)%height, 1)) - mo(m)%z
        if (delta < 0 .and. dist < -(delta * 3)) then
          mo(m)%z = mo(m)%z - FLOATSPEED
        else if (delta > 0 .and. dist < delta * 3) then
          mo(m)%z = mo(m)%z + FLOATSPEED
        end if
      end if
    end if
    if (mo(m)%z <= mo(m)%floorz) then
      if (bounce_first .and. iand(mo(m)%flags, MF_CHARGING) /= 0) mo(m)%momz = -mo(m)%momz
      if (mo(m)%momz < 0) then
        if (pl >= 0 .and. mo(m)%momz < -GRAVITY*8) then
          players(pl)%deltaviewheight = shifta(mo(m)%momz, 3)
          call s_start_sound(m, SFX_OOF)
        end if
        mo(m)%momz = 0
      end if
      mo(m)%z = mo(m)%floorz
      if (.not. bounce_first .and. iand(mo(m)%flags, MF_CHARGING) /= 0) mo(m)%momz = -mo(m)%momz
      if (iand(mo(m)%flags, MF_MISSILE) /= 0 .and. iand(mo(m)%flags, MF_NO_CLIPPING) == 0) then
        call explode_missile(m)
        return
      end if
    else if (iand(mo(m)%flags, MF_NO_GRAVITY) == 0) then
      if (mo(m)%momz == 0) then
        mo(m)%momz = -GRAVITY*2
      else
        mo(m)%momz = mo(m)%momz - GRAVITY
      end if
    end if
    if (mo(m)%z + mo(m)%height > mo(m)%ceilingz) then
      if (mo(m)%momz > 0) mo(m)%momz = 0
      mo(m)%z = mo(m)%ceilingz - mo(m)%height
      if (iand(mo(m)%flags, MF_CHARGING) /= 0) mo(m)%momz = -mo(m)%momz
      if (iand(mo(m)%flags, MF_MISSILE) /= 0 .and. iand(mo(m)%flags, MF_NO_CLIPPING) == 0) then
        call explode_missile(m)
        return
      end if
    end if
  end subroutine

  subroutine nightmare_respawn(m)
    integer, intent(in) :: m
    integer(int32) :: x, y, z
    integer :: f, n, ss
    x = shiftl(mo(m)%spawnpoint%x, 16)
    y = shiftl(mo(m)%spawnpoint%y, 16)
    if (.not. check_position(m, x, y)) return
    f = spawn_mobj(mo(m)%x, mo(m)%y, sectors(mobj_sector(m))%floorheight, MT_TELEPORT_FOG)
    call s_start_sound(f, SFX_TELEPT)
    ss = point_in_subsector(x, y)
    f = spawn_mobj(x, y, sectors(subsectors(ss)%sector)%floorheight, MT_TELEPORT_FOG)
    call s_start_sound(f, SFX_TELEPT)
    if (iand(mi_flags(mo(m)%type), MF_HANGS_FROM_CEILING) /= 0) then
      z = ONCEILINGZ
    else
      z = ONFLOORZ
    end if
    n = spawn_mobj(x, y, z, mo(m)%type)
    mo(n)%spawnpoint = mo(m)%spawnpoint
    mo(n)%angle = ANG45 * (mo(m)%spawnpoint%angle / 45)
    if (iand(mo(m)%spawnpoint%options, 8) /= 0) mo(n)%flags = ior(mo(n)%flags, MF_AMBUSH)
    mo(n)%reactiontime = 18
    call remove_mobj(m)
  end subroutine

  subroutine respawn_specials()
    integer(int32) :: x, y, z
    integer :: ss, f, i, n, ty
    if (deathmatch /= 2) return
    if (iquehead == iquetail) return
    if (leveltime - itemrespawntime(iquetail) < 30*35) return
    x = shiftl(itemrespawnmt(iquetail)%x, 16)
    y = shiftl(itemrespawnmt(iquetail)%y, 16)
    ss = point_in_subsector(x, y)
    f = spawn_mobj(x, y, sectors(subsectors(ss)%sector)%floorheight, MT_ITEM_FOG)
    call s_start_sound(f, SFX_ITMBK)
    ty = -1
    do i = 0, NUMMOBJTYPES - 1
      if (itemrespawnmt(iquetail)%type == mi_doomednum(i)) then
        ty = i; exit
      end if
    end do
    if (ty < 0) call fatal('P_RespawnSpecials: Failed to find mobj type')
    if (iand(mi_flags(ty), MF_HANGS_FROM_CEILING) /= 0) then
      z = ONCEILINGZ
    else
      z = ONFLOORZ
    end if
    n = spawn_mobj(x, y, z, ty)
    mo(n)%spawnpoint = itemrespawnmt(iquetail)
    mo(n)%angle = ANG45 * (itemrespawnmt(iquetail)%angle / 45)
    iquetail = iand(iquetail + 1, 127)
  end subroutine

  subroutine explode_missile(m)
    integer, intent(in) :: m
    logical :: dummy
    mo(m)%momx = 0; mo(m)%momy = 0; mo(m)%momz = 0
    dummy = set_mobj_state(m, mi_deathstate(mo(m)%type))
    mo(m)%tics = mo(m)%tics - iand(p_random(), 3)
    if (mo(m)%tics < 1) mo(m)%tics = 1
    mo(m)%flags = iand(mo(m)%flags, not(MF_MISSILE))
    if (mi_deathsound(mo(m)%type) /= 0) call s_start_sound(m, mi_deathsound(mo(m)%type))
  end subroutine

  subroutine spawn_puff(x, y, z0)
    integer(int32), intent(in) :: x, y, z0
    integer(int32) :: z
    integer :: th
    z = z0 + p_spread(10)
    th = spawn_mobj(x, y, z, MT_BULLET_PUFF)
    mo(th)%momz = FRACUNIT
    mo(th)%tics = mo(th)%tics - iand(p_random(), 3)
    if (mo(th)%tics < 1) mo(th)%tics = 1
    if (attackrange == MELEERANGE) call set_mobj_state_s(th, S_BULLET_PUFF_3)
  end subroutine

  subroutine spawn_blood(x, y, z0, damage)
    integer(int32), intent(in) :: x, y, z0
    integer, intent(in) :: damage
    integer(int32) :: z
    integer :: th
    z = z0 + p_spread(10)
    th = spawn_mobj(x, y, z, MT_BLOOD)
    mo(th)%momz = FRACUNIT * 2
    mo(th)%tics = mo(th)%tics - iand(p_random(), 3)
    if (mo(th)%tics < 1) mo(th)%tics = 1
    if (damage <= 12 .and. damage >= 9) then
      call set_mobj_state_s(th, S_BLOOD_2)
    else if (damage < 9) then
      call set_mobj_state_s(th, S_BLOOD_3)
    end if
  end subroutine

  subroutine check_missile_spawn(th)
    integer, intent(in) :: th
    mo(th)%tics = mo(th)%tics - iand(p_random(), 3)
    if (mo(th)%tics < 1) mo(th)%tics = 1
    mo(th)%x = mo(th)%x + shifta(mo(th)%momx, 1)
    mo(th)%y = mo(th)%y + shifta(mo(th)%momy, 1)
    mo(th)%z = mo(th)%z + shifta(mo(th)%momz, 1)
    if (.not. try_move(th, mo(th)%x, mo(th)%y)) call explode_missile(th)
  end subroutine

  integer function spawn_missile(source, dest, type)
    integer, intent(in) :: source, dest, type
    integer :: th
    integer(int32) :: an, dist, dx, dy, dz
    logical :: shadow
    th = spawn_mobj(mo(source)%x, mo(source)%y, mo(source)%z + 32*FRACUNIT, type)
    if (mi_seesound(type) /= 0) call s_start_sound(th, mi_seesound(type))
    mo(th)%target = source
    if (dest /= 0) then
      dx = mo(dest)%x; dy = mo(dest)%y; dz = mo(dest)%z
      shadow = iand(mo(dest)%flags, MF_SHADOWED) /= 0
    else
      dx = 0; dy = 0; dz = 0; shadow = .false.
    end if
    an = point_to_angle2(mo(source)%x, mo(source)%y, dx, dy)
    if (shadow) an = an + p_spread(20)
    mo(th)%angle = an
    mo(th)%momx = fmul(mi_speed(type), finecosine(fineidx(an)))
    mo(th)%momy = fmul(mi_speed(type), finesine(fineidx(an)))
    dist = approx_distance(dx - mo(source)%x, dy - mo(source)%y)
    dist = dist / mi_speed(type)
    if (dist < 1) dist = 1
    mo(th)%momz = (dz - mo(source)%z) / dist
    call check_missile_spawn(th)
    spawn_missile = th
  end function

  subroutine spawn_player_missile(source, type)
    integer, intent(in) :: source, type
    integer(int32) :: an, slope
    integer :: th
    an = mo(source)%angle
    slope = aim_line_attack(source, an, 16*64*FRACUNIT)
    if (linetarget == 0) then
      an = an + shiftl(1, 26)
      slope = aim_line_attack(source, an, 16*64*FRACUNIT)
      if (linetarget == 0) then
        an = an - shiftl(2, 26)
        slope = aim_line_attack(source, an, 16*64*FRACUNIT)
      end if
      if (linetarget == 0) then
        an = mo(source)%angle
        slope = 0
      end if
    end if
    th = spawn_mobj(mo(source)%x, mo(source)%y, mo(source)%z + 32*FRACUNIT, type)
    if (mi_seesound(type) /= 0) call s_start_sound(th, mi_seesound(type))
    mo(th)%target = source
    mo(th)%angle = an
    mo(th)%momx = fmul(mi_speed(type), finecosine(fineidx(an)))
    mo(th)%momy = fmul(mi_speed(type), finesine(fineidx(an)))
    mo(th)%momz = fmul(mi_speed(type), slope)
    call check_missile_spawn(th)
  end subroutine

  ! ---------------------------------------------------------------- placing things (section 5)
  subroutine spawn_map_thing(mt)
    type(mapthing_t), intent(in) :: mt
    integer :: bit, i, ty, m
    integer(int32) :: x, y, z
    if (mt%type == 11) then
      if (numdeathmatchstarts < 10) then
        deathmatchstarts(numdeathmatchstarts) = mt
        numdeathmatchstarts = numdeathmatchstarts + 1
      end if
      return
    end if
    if (mt%type <= 0) return
    if (mt%type <= 4) then
      playerstarts(mt%type - 1) = mt
      playerstart_set(mt%type - 1) = .true.
      if (deathmatch == 0) call spawn_player(mt)
      return
    end if
    if (.not. netgame .and. iand(mt%options, 16) /= 0) return
    if (gameskill == 0) then
      bit = 1
    else if (gameskill == 4) then
      bit = 4
    else
      bit = shiftl(1, iand(gameskill - 1, 31))
    end if
    if (iand(mt%options, bit) == 0) return
    ty = -1
    do i = 0, NUMMOBJTYPES - 1
      if (mt%type == mi_doomednum(i)) then
        ty = i; exit
      end if
    end do
    if (ty < 0) then
      call fatal('P_SpawnMapThing: Unknown type ' // itoa(mt%type) // ' at (' // itoa(mt%x) // ', ' // itoa(mt%y) // ')')
    end if
    if (deathmatch /= 0 .and. iand(mi_flags(ty), MF_NOT_IN_DEATHMATCH) /= 0) return
    if (nomonsters .and. (ty == MT_LOST_SOUL .or. iand(mi_flags(ty), MF_COUNTS_AS_KILL) /= 0)) return
    x = shiftl(mt%x, 16); y = shiftl(mt%y, 16)
    if (iand(mi_flags(ty), MF_HANGS_FROM_CEILING) /= 0) then
      z = ONCEILINGZ
    else
      z = ONFLOORZ
    end if
    m = spawn_mobj(x, y, z, ty)
    mo(m)%spawnpoint = mt
    if (mo(m)%tics > 0) mo(m)%tics = 1 + mod(p_random(), mo(m)%tics)
    if (iand(mo(m)%flags, MF_COUNTS_AS_KILL) /= 0) totalkills = totalkills + 1
    if (iand(mo(m)%flags, MF_COUNTS_AS_ITEM) /= 0) totalitems = totalitems + 1
    mo(m)%angle = ANG45 * (mt%angle / 45)
    if (iand(mt%options, 8) /= 0) mo(m)%flags = ior(mo(m)%flags, MF_AMBUSH)
  end subroutine

  subroutine player_reborn(p)
    integer, intent(in) :: p
    integer :: frags(0:3), kc, ic, sc
    frags = players(p)%frags
    kc = players(p)%killcount; ic = players(p)%itemcount; sc = players(p)%secretcount
    players(p) = player_t()
    players(p)%frags = frags
    players(p)%killcount = kc; players(p)%itemcount = ic; players(p)%secretcount = sc
    players(p)%usedown = .true.; players(p)%attackdown = .true.
    players(p)%playerstate = PST_LIVE
    players(p)%health = deh_initial_health
    players(p)%readyweapon = WP_PISTOL; players(p)%pendingweapon = WP_PISTOL
    players(p)%weaponowned(WP_FIST) = .true.
    players(p)%weaponowned(WP_PISTOL) = .true.
    players(p)%ammo(AM_CLIP) = deh_initial_bullets
    players(p)%maxammo = [200, 50, 300, 50]
  end subroutine

  subroutine spawn_player(mt)
    type(mapthing_t), intent(in) :: mt
    integer :: pn, m, i
    pn = mt%type - 1
    if (pn < 0 .or. pn > 3) return
    if (.not. playeringame(pn)) return
    if (players(pn)%playerstate == PST_REBORN) call player_reborn(pn)
    m = spawn_mobj(shiftl(mt%x, 16), shiftl(mt%y, 16), ONFLOORZ, MT_PLAYER)
    if (mt%type > 1) mo(m)%flags = ior(mo(m)%flags, shiftl(mt%type - 1, 26))
    mo(m)%angle = ANG45 * (mt%angle / 45)
    mo(m)%player = pn
    mo(m)%health = players(pn)%health
    players(pn)%mo = m
    players(pn)%playerstate = PST_LIVE
    players(pn)%refire = 0
    players(pn)%hasmessage = .false.
    players(pn)%damagecount = 0
    players(pn)%bonuscount = 0
    players(pn)%extralight = 0
    players(pn)%fixedcolormap = 0
    players(pn)%viewheight = VIEWHEIGHT
    call setup_psprites(pn)
    if (deathmatch /= 0) then
      do i = 1, 6
        players(pn)%cards(i) = .true.
      end do
    end if
    if (pn == consoleplayer) call local_body_created()
  end subroutine

  logical function check_spot(pn, mt)
    integer, intent(in) :: pn
    type(mapthing_t), intent(in) :: mt
    integer :: i, ss, f, k
    integer(int32) :: x, y, xs, ys
    integer(int32), parameter :: SHX(0:7) = [1310700, 926460, -500, -927160, 500, 1311720, 500, 927160]
    integer(int32), parameter :: SHY(0:7) = [500, 927160, 1310700, 926460, 876761216, -1309700, 500, 1311720]
    x = shiftl(mt%x, 16); y = shiftl(mt%y, 16)
    if (players(pn)%mo == 0) then
      do i = 0, pn - 1
        if (.not. playeringame(i)) cycle
        if (players(i)%mo == 0) cycle
        if (mo(players(i)%mo)%x == x .and. mo(players(i)%mo)%y == y) then
          check_spot = .false.
          return
        end if
      end do
      check_spot = .true.
      return
    end if
    if (.not. check_position(players(pn)%mo, x, y)) then
      check_spot = .false.
      return
    end if
    if (bodyqueslot >= 32) call remove_mobj(bodyque(mod(bodyqueslot, 32)))
    bodyque(mod(bodyqueslot, 32)) = players(pn)%mo
    bodyqueslot = bodyqueslot + 1
    ss = point_in_subsector(x, y)
    k = int(mod(u32(int(mt%angle, int32)) / 45_int64, 8_int64))
    xs = SHX(k); ys = SHY(k)
    f = spawn_mobj(x + xs, y + ys, sectors(subsectors(ss)%sector)%floorheight, MT_TELEPORT_FOG)
    if (players(consoleplayer)%viewz /= 1) call s_start_sound(f, SFX_TELEPT)
    check_spot = .true.
  end function

  subroutine deathmatch_spawn_player(pn, loading)
    integer, intent(in) :: pn
    logical, intent(in) :: loading
    integer :: j, i, sel
    sel = numdeathmatchstarts
    if (sel < 4) call fatal('Only ' // itoa(sel) // ' deathmatch spots, 4 required')
    do j = 1, 20
      i = mod(p_random(), sel)
      if (check_spot(pn, deathmatchstarts(i))) then
        deathmatchstarts(i)%type = pn + 1
        call spawn_player(deathmatchstarts(i))
        return
      end if
    end do
    if (playerstart_set(pn)) then
      call spawn_player(playerstarts(pn))
    else if (loading) then
      call fatal('No player start for player ' // itoa(pn + 1))
    end if
  end subroutine

  ! network rebirth (chapter 04 section 7.2)
  subroutine do_reborn_net(pn)
    integer, intent(in) :: pn
    integer :: i
    if (players(pn)%mo /= 0) mo(players(pn)%mo)%player = -1
    if (deathmatch /= 0) then
      call deathmatch_spawn_player(pn, .false.)
      return
    end if
    if (check_spot(pn, playerstarts(pn))) then
      call spawn_player(playerstarts(pn))
      return
    end if
    do i = 0, 3
      if (check_spot(pn, playerstarts(i))) then
        playerstarts(i)%type = pn + 1
        call spawn_player(playerstarts(i))
        playerstarts(i)%type = i + 1
        return
      end if
    end do
    call spawn_player(playerstarts(pn))
  end subroutine

  function itoa(i) result(s)
    integer, intent(in) :: i
    character(len=:), allocatable :: s
    character(len=16) :: b
    write(b, '(i0)') i
    s = trim(b)
  end function
