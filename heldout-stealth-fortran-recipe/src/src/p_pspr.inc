! ---- chapter 07 §1-§3: weapon pictures and attacks ----

  subroutine P_SetPsprite(p, pos, stnum0)
    integer, intent(in) :: p, pos, stnum0
    integer :: stnum, cnt
    stnum = stnum0
    cnt = 0
    do
      if (stnum == 0) then
        players(p)%psp_state(pos) = 0
        return
      end if
      players(p)%psp_state(pos) = stnum
      players(p)%psp_tics(pos) = st_tics(stnum)
      if (st_misc1(stnum) /= 0) then
        players(p)%psp_sx(pos) = st_misc1(stnum) * FRACUNIT
        players(p)%psp_sy(pos) = st_misc2(stnum) * FRACUNIT
      end if
      if (st_action(stnum) /= 0) then
        call psp_action(p, pos, st_action(stnum))
        if (players(p)%psp_state(pos) == 0) return
      end if
      stnum = st_next(players(p)%psp_state(pos))
      if (players(p)%psp_tics(pos) /= 0) exit
      cnt = cnt + 1
      if (cnt > 100000) call I_Error('P_SetPsprite: endless chain of states')
    end do
  end subroutine

  subroutine P_BringUpWeapon(p)
    integer, intent(in) :: p
    integer :: newstate
    if (players(p)%pendingweapon == WP_NOCHANGE) players(p)%pendingweapon = players(p)%readyweapon
    if (players(p)%pendingweapon == WP_CHAINSAW) call S_StartSound(players(p)%mo, sfx_sawup)
    newstate = wp_upstate(players(p)%pendingweapon)
    players(p)%pendingweapon = WP_NOCHANGE
    players(p)%psp_sy(PS_WEAPON) = WEAPONBOTTOM
    call P_SetPsprite(p, PS_WEAPON, newstate)
  end subroutine

  subroutine P_SetupPsprites(p)
    integer, intent(in) :: p
    players(p)%psp_state(0) = 0
    players(p)%psp_state(1) = 0
    players(p)%pendingweapon = players(p)%readyweapon
    call P_BringUpWeapon(p)
  end subroutine

  logical function P_CheckAmmo(p)
    integer, intent(in) :: p
    integer :: a, cnt, w
    w = players(p)%readyweapon
    a = wp_ammo(w)
    if (w == WP_BFG) then
      cnt = 40
    else if (w == WP_SUPERSHOTGUN) then
      cnt = 2
    else
      cnt = 1
    end if
    P_CheckAmmo = .true.
    if (a == AM_NOAMMO) return
    if (players(p)%ammo(a) >= cnt) return
    P_CheckAmmo = .false.
    associate (pl => players(p))
      if (pl%weaponowned(WP_PLASMA) .and. pl%ammo(AM_CELL) > 0 .and. gamemode /= GM_SHAREWARE) then
        pl%pendingweapon = WP_PLASMA
      else if (pl%weaponowned(WP_SUPERSHOTGUN) .and. pl%ammo(AM_SHELL) > 2 .and. gamemode == GM_COMMERCIAL) then
        pl%pendingweapon = WP_SUPERSHOTGUN
      else if (pl%weaponowned(WP_CHAINGUN) .and. pl%ammo(AM_CLIP) > 0) then
        pl%pendingweapon = WP_CHAINGUN
      else if (pl%weaponowned(WP_SHOTGUN) .and. pl%ammo(AM_SHELL) > 0) then
        pl%pendingweapon = WP_SHOTGUN
      else if (pl%ammo(AM_CLIP) > 0) then
        pl%pendingweapon = WP_PISTOL
      else if (pl%weaponowned(WP_CHAINSAW)) then
        pl%pendingweapon = WP_CHAINSAW
      else if (pl%weaponowned(WP_MISSILE) .and. pl%ammo(AM_MISL) > 0) then
        pl%pendingweapon = WP_MISSILE
      else if (pl%weaponowned(WP_BFG) .and. pl%ammo(AM_CELL) > 40 .and. gamemode /= GM_SHAREWARE) then
        pl%pendingweapon = WP_BFG
      else
        pl%pendingweapon = WP_FIST
      end if
    end associate
    call P_SetPsprite(p, PS_WEAPON, wp_downstate(players(p)%readyweapon))
  end function

  subroutine P_FireWeapon(p)
    integer, intent(in) :: p
    if (.not. P_CheckAmmo(p)) return
    call set_state_void(players(p)%mo, S_PLAYER_ATTACK_1)
    call P_SetPsprite(p, PS_WEAPON, wp_atkstate(players(p)%readyweapon))
    call P_NoiseAlert(players(p)%mo, players(p)%mo)
  end subroutine

  subroutine P_DropWeapon(p)
    integer, intent(in) :: p
    call P_SetPsprite(p, PS_WEAPON, wp_downstate(players(p)%readyweapon))
  end subroutine

  subroutine A_WeaponReady(p, pos)
    integer, intent(in) :: p, pos
    integer :: mo, angle, w
    mo = players(p)%mo
    if (mobjs(mo)%state == S_PLAYER_ATTACK_1 .or. mobjs(mo)%state == S_PLAYER_ATTACK_2) &
         call set_state_void(mo, S_PLAYER)
    w = players(p)%readyweapon
    if (w == WP_CHAINSAW .and. players(p)%psp_state(pos) == S_CHAINSAW_READY) call S_StartSound(mo, sfx_sawidl)
    if (players(p)%pendingweapon /= WP_NOCHANGE .or. players(p)%health == 0) then
      call P_SetPsprite(p, PS_WEAPON, wp_downstate(w))
      return
    end if
    if (iand(players(p)%cmd%buttons, 1) /= 0) then
      if (.not. players(p)%attackdown .or. (w /= WP_MISSILE .and. w /= WP_BFG)) then
        players(p)%attackdown = .true.
        call P_FireWeapon(p)
        return
      end if
    else
      players(p)%attackdown = .false.
    end if
    angle = iand(128 * leveltime, 8191)
    players(p)%psp_sx(pos) = FRACUNIT + fixmul(players(p)%bob, finecosine(angle))
    angle = iand(angle, 4095)
    players(p)%psp_sy(pos) = WEAPONTOP + fixmul(players(p)%bob, finesine(angle))
  end subroutine

  subroutine Psp_ReFire(p)
    integer, intent(in) :: p
    logical :: r
    if (iand(players(p)%cmd%buttons, 1) /= 0 .and. players(p)%pendingweapon == WP_NOCHANGE .and. players(p)%health /= 0) then
      players(p)%refire = players(p)%refire + 1
      call P_FireWeapon(p)
    else
      players(p)%refire = 0
      r = P_CheckAmmo(p)
    end if
  end subroutine

  subroutine A_Lower(p, pos)
    integer, intent(in) :: p, pos
    players(p)%psp_sy(pos) = players(p)%psp_sy(pos) + LOWERSPEED
    if (players(p)%psp_sy(pos) < WEAPONBOTTOM) return
    if (players(p)%playerstate == PST_DEAD) then
      players(p)%psp_sy(pos) = WEAPONBOTTOM
      return
    end if
    if (players(p)%health == 0) then
      call P_SetPsprite(p, PS_WEAPON, 0)
      return
    end if
    players(p)%readyweapon = players(p)%pendingweapon
    call P_BringUpWeapon(p)
  end subroutine

  subroutine A_Raise(p, pos)
    integer, intent(in) :: p, pos
    players(p)%psp_sy(pos) = players(p)%psp_sy(pos) - RAISESPEED
    if (players(p)%psp_sy(pos) > WEAPONTOP) return
    players(p)%psp_sy(pos) = WEAPONTOP
    call P_SetPsprite(p, PS_WEAPON, wp_readystate(players(p)%readyweapon))
  end subroutine

  subroutine P_BulletSlope(mo)
    integer, intent(in) :: mo
    integer :: an
    an = mobjs(mo)%angle
    bulletslope = P_AimLineAttack(mo, an, 16 * 64 * FRACUNIT)
    if (linetarget == 0) then
      an = an + 67108864
      bulletslope = P_AimLineAttack(mo, an, 16 * 64 * FRACUNIT)
      if (linetarget == 0) then
        an = an - 134217728
        bulletslope = P_AimLineAttack(mo, an, 16 * 64 * FRACUNIT)
      end if
    end if
  end subroutine

  subroutine P_GunShot(mo, accurate)
    integer, intent(in) :: mo
    logical, intent(in) :: accurate
    integer :: damage, angle
    damage = 5 * (mod(P_Random(), 3) + 1)
    angle = mobjs(mo)%angle
    if (.not. accurate) angle = angle + pspread() * 262144
    call P_LineAttack(mo, angle, MISSILERANGE, bulletslope, damage)
  end subroutine

  subroutine use_ammo(p, n)
    integer, intent(in) :: p, n
    integer :: a
    a = wp_ammo(players(p)%readyweapon)
    if (a >= 0 .and. a <= 3) players(p)%ammo(a) = players(p)%ammo(a) - n
  end subroutine

  subroutine A_BFGSpray(mo)
    integer, intent(in) :: mo
    integer :: i, j, an, damage, lt, src, th, s
    src = mobjs(mo)%target
    do i = 0, 39
      an = mobjs(mo)%angle - ANG90 / 2 + (ANG90 / 40) * i
      s = P_AimLineAttack(src, an, 16 * 64 * FRACUNIT)
      if (linetarget == 0) cycle
      lt = linetarget
      th = P_SpawnMobj(mobjs(lt)%x, mobjs(lt)%y, mobjs(lt)%z + shifta(mobjs(lt)%height, 2), MT_BFG_HIT)
      damage = 0
      do j = 0, 14
        damage = damage + iand(P_Random(), 7) + 1
      end do
      call P_DamageMobj(lt, src, src, damage)
    end do
  end subroutine

  subroutine psp_action(p, pos, a)
    integer, intent(in) :: p, pos, a
    integer :: mo, damage, angle, slope, i, s1, d, t
    mo = players(p)%mo
    select case (a)
    case (A_weapon_ready)
      call A_WeaponReady(p, pos)
    case (A_raise_weapon)
      call A_Raise(p, pos)
    case (A_lower_weapon)
      call A_Lower(p, pos)
    case (A_refire)
      call Psp_ReFire(p)
    case (A_check_reload)
      if (P_CheckAmmo(p)) continue
    case (A_gun_flash)
      call set_state_void(mo, S_PLAYER_ATTACK_2)
      call P_SetPsprite(p, PS_FLASH, wp_flashstate(players(p)%readyweapon))
    case (A_light_off)
      players(p)%extralight = 0
    case (A_light_1)
      players(p)%extralight = 1
    case (A_light_2)
      players(p)%extralight = 2
    case (A_punch)
      damage = (mod(P_Random(), 10) + 1) * 2
      if (players(p)%powers(PW_STRENGTH) /= 0) damage = damage * 10
      angle = mobjs(mo)%angle + pspread() * 262144
      slope = P_AimLineAttack(mo, angle, MELEERANGE)
      t = linetarget
      call P_LineAttack(mo, angle, MELEERANGE, slope, damage)
      if (t /= 0) then
        call S_StartSound(mo, sfx_punch)
        mobjs(mo)%angle = R_PointToAngle2(mobjs(mo)%x, mobjs(mo)%y, mobjs(t)%x, mobjs(t)%y)
      end if
    case (A_saw)
      damage = 2 * (mod(P_Random(), 10) + 1)
      angle = mobjs(mo)%angle + pspread() * 262144
      slope = P_AimLineAttack(mo, angle, MELEERANGE + 1)
      t = linetarget
      call P_LineAttack(mo, angle, MELEERANGE + 1, slope, damage)
      if (t == 0) then
        call S_StartSound(mo, sfx_sawful)
        return
      end if
      call S_StartSound(mo, sfx_sawhit)
      angle = R_PointToAngle2(mobjs(mo)%x, mobjs(mo)%y, mobjs(t)%x, mobjs(t)%y)
      d = angle - mobjs(mo)%angle
      if (ugt(d, ANG180)) then
        if (ult(d, -53687091)) then
          mobjs(mo)%angle = angle + 51130563
        else
          mobjs(mo)%angle = mobjs(mo)%angle - 53687091
        end if
      else
        if (ugt(d, 53687091)) then
          mobjs(mo)%angle = angle - 51130563
        else
          mobjs(mo)%angle = mobjs(mo)%angle + 53687091
        end if
      end if
      mobjs(mo)%flags = ior(mobjs(mo)%flags, MF_JUST_ATTACKED)
    case (A_fire_pistol)
      call S_StartSound(mo, sfx_pistol)
      call set_state_void(mo, S_PLAYER_ATTACK_2)
      call use_ammo(p, 1)
      call P_SetPsprite(p, PS_FLASH, wp_flashstate(players(p)%readyweapon))
      call P_BulletSlope(mo)
      call P_GunShot(mo, players(p)%refire == 0)
    case (A_fire_shotgun)
      call S_StartSound(mo, sfx_shotgn)
      call set_state_void(mo, S_PLAYER_ATTACK_2)
      call use_ammo(p, 1)
      call P_SetPsprite(p, PS_FLASH, wp_flashstate(players(p)%readyweapon))
      call P_BulletSlope(mo)
      do i = 1, 7
        call P_GunShot(mo, .false.)
      end do
    case (A_fire_super_shotgun)
      call S_StartSound(mo, sfx_dshtgn)
      call set_state_void(mo, S_PLAYER_ATTACK_2)
      call use_ammo(p, 2)
      call P_SetPsprite(p, PS_FLASH, wp_flashstate(players(p)%readyweapon))
      call P_BulletSlope(mo)
      do i = 1, 20
        damage = 5 * (mod(P_Random(), 3) + 1)
        angle = mobjs(mo)%angle + pspread() * 524288
        s1 = bulletslope + pspread() * 32
        call P_LineAttack(mo, angle, MISSILERANGE, s1, damage)
      end do
    case (A_fire_chaingun)
      call S_StartSound(mo, sfx_pistol)
      if (players(p)%ammo(wp_ammo(players(p)%readyweapon)) == 0) return
      call set_state_void(mo, S_PLAYER_ATTACK_2)
      call use_ammo(p, 1)
      call P_SetPsprite(p, PS_FLASH, wp_flashstate(players(p)%readyweapon) + players(p)%psp_state(PS_WEAPON) - &
           S_CHAINGUN_FIRE_1)
      call P_BulletSlope(mo)
      call P_GunShot(mo, players(p)%refire == 0)
    case (A_fire_rocket)
      call use_ammo(p, 1)
      call P_SpawnPlayerMissile(mo, MT_ROCKET)
    case (A_fire_plasma)
      call use_ammo(p, 1)
      call P_SetPsprite(p, PS_FLASH, wp_flashstate(players(p)%readyweapon) + iand(P_Random(), 1))
      call P_SpawnPlayerMissile(mo, MT_PLASMA_SHOT)
    case (A_bfg_charge_sound)
      call S_StartSound(mo, sfx_bfg)
    case (A_fire_bfg)
      call use_ammo(p, 40)
      call P_SpawnPlayerMissile(mo, MT_BFG_SHOT)
    case (A_open_super_shotgun)
      call S_StartSound(mo, sfx_dbopn)
    case (A_load_super_shotgun)
      call S_StartSound(mo, sfx_dbload)
    case (A_close_super_shotgun)
      call S_StartSound(mo, sfx_dbcls)
      call Psp_ReFire(p)
    case default
    end select
  end subroutine

  subroutine P_MovePsprites(p)
    integer, intent(in) :: p
    integer :: i
    do i = 0, 1
      if (players(p)%psp_state(i) /= 0) then
        if (players(p)%psp_tics(i) /= -1) then
          players(p)%psp_tics(i) = players(p)%psp_tics(i) - 1
          if (players(p)%psp_tics(i) == 0) call P_SetPsprite(p, i, st_next(players(p)%psp_state(i)))
        end if
      end if
    end do
    players(p)%psp_sx(PS_FLASH) = players(p)%psp_sx(PS_WEAPON)
    players(p)%psp_sy(PS_FLASH) = players(p)%psp_sy(PS_WEAPON)
  end subroutine
