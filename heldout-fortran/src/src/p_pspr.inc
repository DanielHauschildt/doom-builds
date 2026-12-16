  ! ===== p_pspr: player weapons (chapter 07) =====
  subroutine P_SetPsprite(pn, pos, st0)
    integer, intent(in) :: pn, pos, st0
    type(pspdef_t), pointer :: psp
    integer :: st
    psp => players(pn)%psprites(pos)
    st = st0
    do
      if (st == S_NULL) then
        psp%state = S_NULL
        exit
      end if
      psp%state = st
      psp%tics = st_tics(st)
      if (st_misc1(st) /= 0) then
        psp%sx = shiftl(st_misc1(st), 16)
        psp%sy = shiftl(st_misc2(st), 16)
      end if
      if (st_action(st) /= 0) then
        call psp_action(st_action(st), pn, psp)
        if (psp%state == S_NULL) exit
      end if
      st = st_next(psp%state)
      if (psp%tics /= 0) exit
    end do
  end subroutine

  subroutine P_MovePsprites(pn)
    integer, intent(in) :: pn
    type(pspdef_t), pointer :: psp
    integer :: i
    do i = 0, 1
      psp => players(pn)%psprites(i)
      if (psp%state /= S_NULL .and. psp%tics /= -1) then
        psp%tics = psp%tics - 1
        if (psp%tics == 0) call P_SetPsprite(pn, i, st_next(psp%state))
      end if
    end do
    players(pn)%psprites(ps_flash)%sx = players(pn)%psprites(ps_weapon)%sx
    players(pn)%psprites(ps_flash)%sy = players(pn)%psprites(ps_weapon)%sy
  end subroutine

  subroutine P_SetupPsprites(pn)
    integer, intent(in) :: pn
    players(pn)%psprites(:)%state = S_NULL
    players(pn)%pendingweapon = players(pn)%readyweapon
    call P_BringUpWeapon(pn)
  end subroutine

  subroutine P_BringUpWeapon(pn)
    integer, intent(in) :: pn
    type(player_t), pointer :: p
    integer :: ns
    p => players(pn)
    if (p%pendingweapon == wp_nochange) p%pendingweapon = p%readyweapon
    if (p%pendingweapon == wp_chainsaw) call S_StartSound(p%mo, sfx_sawup)
    ns = wp_i_upstate(p%pendingweapon)
    p%pendingweapon = wp_nochange
    p%psprites(ps_weapon)%sy = 128*FRACUNIT
    call P_SetPsprite(pn, ps_weapon, ns)
  end subroutine

  logical function P_CheckAmmo(pn) result(r)
    integer, intent(in) :: pn
    type(player_t), pointer :: p
    integer :: am, cnt
    p => players(pn)
    r = .true.
    am = wp_i_ammo(p%readyweapon)
    cnt = 1
    if (p%readyweapon == wp_bfg) cnt = 40
    if (p%readyweapon == wp_supershotgun) cnt = 2
    if (am == am_noammo) return
    if (p%ammo(am) >= cnt) return
    if (p%weaponowned(wp_plasma) .and. p%ammo(am_cell) > 0 .and. gamemode /= shareware) then
      p%pendingweapon = wp_plasma
    else if (p%weaponowned(wp_supershotgun) .and. p%ammo(am_shell) > 2 .and. gamemode == commercial) then
      p%pendingweapon = wp_supershotgun
    else if (p%weaponowned(wp_chaingun) .and. p%ammo(am_clip) > 0) then
      p%pendingweapon = wp_chaingun
    else if (p%weaponowned(wp_shotgun) .and. p%ammo(am_shell) > 0) then
      p%pendingweapon = wp_shotgun
    else if (p%ammo(am_clip) > 0) then
      p%pendingweapon = wp_pistol
    else if (p%weaponowned(wp_chainsaw)) then
      p%pendingweapon = wp_chainsaw
    else if (p%weaponowned(wp_missile) .and. p%ammo(am_misl) > 0) then
      p%pendingweapon = wp_missile
    else if (p%weaponowned(wp_bfg) .and. p%ammo(am_cell) > 40 .and. gamemode /= shareware) then
      p%pendingweapon = wp_bfg
    else
      p%pendingweapon = wp_fist
    end if
    call P_SetPsprite(pn, ps_weapon, wp_i_downstate(p%readyweapon))
    r = .false.
  end function

  subroutine P_FireWeapon(pn)
    integer, intent(in) :: pn
    if (.not. P_CheckAmmo(pn)) return
    call P_SetState(players(pn)%mo, S_PLAY_ATK1)
    call P_SetPsprite(pn, ps_weapon, wp_i_atkstate(players(pn)%readyweapon))
    call P_NoiseAlert(players(pn)%mo, players(pn)%mo)
  end subroutine

  subroutine P_DropWeapon(pn)
    integer, intent(in) :: pn
    call P_SetPsprite(pn, ps_weapon, wp_i_downstate(players(pn)%readyweapon))
  end subroutine

  subroutine psp_action(ac, pn, psp)
    integer, intent(in) :: ac, pn
    type(pspdef_t), target :: psp
    type(player_t), pointer :: p
    integer :: i, damage, angle, slope, am
    logical :: ok
    p => players(pn)
    select case (ac)
    case (acA_Light0); p%extralight = 0
    case (acA_Light1); p%extralight = 1
    case (acA_Light2); p%extralight = 2
    case (acA_WeaponReady); call A_WeaponReady(pn, psp)
    case (acA_ReFire); call A_ReFire(pn)
    case (acA_CheckReload); ok = P_CheckAmmo(pn)
    case (acA_Lower)
      psp%sy = psp%sy + 6*FRACUNIT
      if (psp%sy < 128*FRACUNIT) return
      if (p%playerstate == PST_DEAD) then
        psp%sy = 128*FRACUNIT
        return
      end if
      if (p%health == 0) then
        call P_SetPsprite(pn, ps_weapon, S_NULL)
        return
      end if
      p%readyweapon = p%pendingweapon
      call P_BringUpWeapon(pn)
    case (acA_Raise)
      psp%sy = psp%sy - 6*FRACUNIT
      if (psp%sy > 32*FRACUNIT) return
      psp%sy = 32*FRACUNIT
      call P_SetPsprite(pn, ps_weapon, wp_i_readystate(p%readyweapon))
    case (acA_GunFlash)
      call P_SetState(p%mo, S_PLAY_ATK2)
      call P_SetPsprite(pn, ps_flash, wp_i_flashstate(p%readyweapon))
    case (acA_Punch)
      damage = shiftl(mod(P_Random(), 10) + 1, 1)
      if (p%powers(pw_strength) /= 0) damage = damage*10
      angle = p%mo%angle + shiftl(P_SubRandom(), 18)
      slope = P_AimLineAttack(p%mo, angle, MELEERANGE)
      call P_LineAttack(p%mo, angle, MELEERANGE, slope, damage)
      if (associated(linetarget)) then
        call S_StartSound(p%mo, sfx_punch)
        p%mo%angle = PointToAngle2(p%mo%x, p%mo%y, linetarget%x, linetarget%y)
      end if
    case (acA_Saw)
      damage = 2*(mod(P_Random(), 10) + 1)
      angle = p%mo%angle + shiftl(P_SubRandom(), 18)
      slope = P_AimLineAttack(p%mo, angle, MELEERANGE+1)
      call P_LineAttack(p%mo, angle, MELEERANGE+1, slope, damage)
      if (.not. associated(linetarget)) then
        call S_StartSound(p%mo, sfx_sawful)
        return
      end if
      call S_StartSound(p%mo, sfx_sawhit)
      angle = PointToAngle2(p%mo%x, p%mo%y, linetarget%x, linetarget%y)
      if (bgt(angle - p%mo%angle, ANG180)) then
        if (blt(angle - p%mo%angle, -(ANG90/20))) then
          p%mo%angle = angle + ANG90/21
        else
          p%mo%angle = p%mo%angle - ANG90/20
        end if
      else
        if (bgt(angle - p%mo%angle, ANG90/20)) then
          p%mo%angle = angle - ANG90/21
        else
          p%mo%angle = p%mo%angle + ANG90/20
        end if
      end if
      p%mo%flags = ior(p%mo%flags, MF_JUSTATTACKED)
    case (acA_FireMissile)
      am = wp_i_ammo(p%readyweapon)
      p%ammo(am) = p%ammo(am) - 1
      call P_SpawnPlayerMissile(p%mo, MT_ROCKET)
    case (acA_FireBFG)
      am = wp_i_ammo(p%readyweapon)
      p%ammo(am) = p%ammo(am) - 40
      call P_SpawnPlayerMissile(p%mo, MT_BFG)
    case (acA_FirePlasma)
      am = wp_i_ammo(p%readyweapon)
      p%ammo(am) = p%ammo(am) - 1
      i = iand(P_Random(), 1)
      call P_SetPsprite(pn, ps_flash, wp_i_flashstate(p%readyweapon) + i)
      call P_SpawnPlayerMissile(p%mo, MT_PLASMA)
    case (acA_FirePistol)
      call S_StartSound(p%mo, sfx_pistol)
      call P_SetState(p%mo, S_PLAY_ATK2)
      am = wp_i_ammo(p%readyweapon)
      p%ammo(am) = p%ammo(am) - 1
      call P_SetPsprite(pn, ps_flash, wp_i_flashstate(p%readyweapon))
      call P_BulletSlopeCalc(p%mo)
      call P_GunShot(p%mo, p%refire == 0)
    case (acA_FireShotgun)
      call S_StartSound(p%mo, sfx_shotgn)
      call P_SetState(p%mo, S_PLAY_ATK2)
      am = wp_i_ammo(p%readyweapon)
      p%ammo(am) = p%ammo(am) - 1
      call P_SetPsprite(pn, ps_flash, wp_i_flashstate(p%readyweapon))
      call P_BulletSlopeCalc(p%mo)
      do i = 1, 7
        call P_GunShot(p%mo, .false.)
      end do
    case (acA_FireShotgun2)
      call S_StartSound(p%mo, sfx_dshtgn)
      call P_SetState(p%mo, S_PLAY_ATK2)
      am = wp_i_ammo(p%readyweapon)
      p%ammo(am) = p%ammo(am) - 2
      call P_SetPsprite(pn, ps_flash, wp_i_flashstate(p%readyweapon))
      call P_BulletSlopeCalc(p%mo)
      do i = 1, 20
        damage = 5*(mod(P_Random(), 3) + 1)
        angle = p%mo%angle + shiftl(P_SubRandom(), 19)
        slope = bulletslope + shiftl(P_SubRandom(), 5)
        call P_LineAttack(p%mo, angle, MISSILERANGE, slope, damage)
      end do
    case (acA_FireCGun)
      call S_StartSound(p%mo, sfx_pistol)
      am = wp_i_ammo(p%readyweapon)
      if (p%ammo(am) == 0) return
      call P_SetState(p%mo, S_PLAY_ATK2)
      p%ammo(am) = p%ammo(am) - 1
      call P_SetPsprite(pn, ps_flash, wp_i_flashstate(p%readyweapon) + psp%state - S_CHAIN1)
      call P_BulletSlopeCalc(p%mo)
      call P_GunShot(p%mo, p%refire == 0)
    case (acA_BFGsound); call S_StartSound(p%mo, sfx_bfg)
    case (acA_OpenShotgun2); call S_StartSound(p%mo, sfx_dbopn)
    case (acA_LoadShotgun2); call S_StartSound(p%mo, sfx_dbload)
    case (acA_CloseShotgun2)
      call S_StartSound(p%mo, sfx_dbcls)
      call A_ReFire(pn)
    end select
  end subroutine

  subroutine A_WeaponReady(pn, psp)
    integer, intent(in) :: pn
    type(pspdef_t), target :: psp
    type(player_t), pointer :: p
    integer :: angle
    p => players(pn)
    if (p%mo%state == S_PLAY_ATK1 .or. p%mo%state == S_PLAY_ATK2) call P_SetState(p%mo, S_PLAY)
    if (p%readyweapon == wp_chainsaw .and. psp%state == S_SAW) call S_StartSound(p%mo, sfx_sawidl)
    if (p%pendingweapon /= wp_nochange .or. p%health == 0) then
      call P_SetPsprite(pn, ps_weapon, wp_i_downstate(p%readyweapon))
      return
    end if
    if (iand(p%cmd%buttons, BT_ATTACK) /= 0) then
      if (.not. p%attackdown .or. (p%readyweapon /= wp_missile .and. p%readyweapon /= wp_bfg)) then
        p%attackdown = .true.
        call P_FireWeapon(pn)
        return
      end if
    else
      p%attackdown = .false.
    end if
    angle = iand(128*leveltime, 8191)
    psp%sx = FRACUNIT + FixedMul(p%bob, finecos(angle))
    angle = iand(angle, 4095)
    psp%sy = 32*FRACUNIT + FixedMul(p%bob, finesine(angle))
  end subroutine

  subroutine A_ReFire(pn)
    integer, intent(in) :: pn
    type(player_t), pointer :: p
    logical :: ok
    p => players(pn)
    if (iand(p%cmd%buttons, BT_ATTACK) /= 0 .and. p%pendingweapon == wp_nochange .and. p%health /= 0) then
      p%refire = p%refire + 1
      call P_FireWeapon(pn)
    else
      p%refire = 0
      ok = P_CheckAmmo(pn)
    end if
  end subroutine

  subroutine P_BulletSlopeCalc(mo)
    type(mobj_t), target :: mo
    integer :: an
    an = mo%angle
    bulletslope = P_AimLineAttack(mo, an, 1024*FRACUNIT)
    if (.not. associated(linetarget)) then
      an = an + shiftl(1, 26)
      bulletslope = P_AimLineAttack(mo, an, 1024*FRACUNIT)
      if (.not. associated(linetarget)) then
        an = an - shiftl(2, 26)
        bulletslope = P_AimLineAttack(mo, an, 1024*FRACUNIT)
      end if
    end if
  end subroutine

  subroutine P_GunShot(mo, accurate)
    type(mobj_t), target :: mo
    logical, intent(in) :: accurate
    integer :: damage, angle
    damage = 5*(mod(P_Random(), 3) + 1)
    angle = mo%angle
    if (.not. accurate) angle = angle + shiftl(P_SubRandom(), 18)
    call P_LineAttack(mo, angle, MISSILERANGE, bulletslope, damage)
  end subroutine

  subroutine A_BFGSpray(mo)
    type(mobj_t), target :: mo
    type(mobj_t), pointer :: lt, x
    integer :: i, j, an, damage, slope
    do i = 0, 39
      an = mo%angle - ANG90/2 + (ANG90/40)*i
      slope = P_AimLineAttack(mo%target, an, 1024*FRACUNIT)
      if (.not. associated(linetarget)) cycle
      lt => linetarget
      x => P_SpawnMobj(lt%x, lt%y, lt%z + shifta(lt%height, 2), MT_EXTRABFG)
      damage = 0
      do j = 1, 15
        damage = damage + iand(P_Random(), 7) + 1
      end do
      call P_DamageMobj(lt, mo%target, mo%target, damage)
    end do
  end subroutine
