! Chapter 07 sec. 1-3 (weapon pictures, handling, attacks) and sec. 10 (weapon actions, called by p_callaction
! with (pn, psp)); a_bfg_rays is an object action (sec. 3.7).
submodule (m_play) p_weapon
  use m_sound
  implicit none

  integer(int32), parameter :: WEAPONBOTTOM = 128 * FRACUNIT, WEAPONTOP = 32 * FRACUNIT
  integer(int32), parameter :: LOWERSPEED = 6 * FRACUNIT, RAISESPEED = 6 * FRACUNIT
  integer(int32), parameter :: BFGCELLS = 40


contains

  subroutine setstate(mo, st)
    integer(int32), intent(in) :: mo, st
    logical :: alive
    alive = p_setmobjstate(mo, st)
  end subroutine setstate

  ! ---------------------------------------------------------------- 07 sec. 1
  module procedure p_setpsprite
    integer(int32) :: stnum
    stnum = state
    associate (psp => players(pn)%psprites(position))
      do
        if (stnum == 0) then
          psp%state = 0
          exit
        end if
        psp%state = stnum
        psp%tics = states(stnum)%tics
        if (states(stnum)%misc1 /= 0) then
          psp%sx = shiftl(states(stnum)%misc1, FRACBITS)
          psp%sy = shiftl(states(stnum)%misc2, FRACBITS)
        end if
        if (states(stnum)%action /= 0) then
          call p_callaction(states(stnum)%action, players(pn)%mo, pn, position)
          if (psp%state == 0) exit
        end if
        stnum = states(psp%state)%nextstate
        if (psp%tics /= 0) exit
      end do
    end associate
  end procedure p_setpsprite

  module procedure p_setuppsprites
    integer(int32) :: i
    do i = 0, NUMPSPRITES - 1
      players(pn)%psprites(i)%state = 0
    end do
    players(pn)%pendingweapon = players(pn)%readyweapon
    call p_bringupweapon(pn)
  end procedure p_setuppsprites

  module procedure p_movepsprites
    integer(int32) :: i
    do i = 0, NUMPSPRITES - 1
      associate (psp => players(pn)%psprites(i))
        if (psp%state /= 0) then
          if (psp%tics /= -1) then
            psp%tics = psp%tics - 1
            if (psp%tics == 0) call p_setpsprite(pn, i, states(psp%state)%nextstate)
          end if
        end if
      end associate
    end do
    players(pn)%psprites(PS_FLASH)%sx = players(pn)%psprites(PS_WEAPON)%sx
    players(pn)%psprites(PS_FLASH)%sy = players(pn)%psprites(PS_WEAPON)%sy
  end procedure p_movepsprites

  ! ---------------------------------------------------------------- 07 sec. 2
  module procedure p_dropweapon
    call p_setpsprite(pn, PS_WEAPON, weaponinfo(players(pn)%readyweapon)%downstate)
  end procedure p_dropweapon

  module procedure p_bringupweapon
    integer(int32) :: newstate
    associate (p => players(pn))
      if (p%pendingweapon == WP_NOCHANGE) p%pendingweapon = p%readyweapon
      if (p%pendingweapon == WP_CHAINSAW) call s_startsound(p%mo, SFX_SAWUP)
      newstate = weaponinfo(p%pendingweapon)%upstate
      p%pendingweapon = WP_NOCHANGE
      p%psprites(PS_WEAPON)%sy = WEAPONBOTTOM
    end associate
    call p_setpsprite(pn, PS_WEAPON, newstate)
  end procedure p_bringupweapon

  module procedure p_checkammo
    integer(int32) :: ammo, count
    associate (p => players(pn))
      ammo = weaponinfo(p%readyweapon)%ammo
      if (p%readyweapon == WP_BFG) then
        count = BFGCELLS
      else if (p%readyweapon == WP_SUPER_SHOTGUN) then
        count = 2
      else
        count = 1
      end if
      ok = .true.
      if (ammo == AM_NOAMMO) return
      if (p%ammo(ammo) >= count) return
      ok = .false.
      if (p%weaponowned(WP_PLASMA_RIFLE) .and. p%ammo(AM_CELL) /= 0 .and. gamemode /= GM_SHAREWARE) then
        p%pendingweapon = WP_PLASMA_RIFLE
      else if (p%weaponowned(WP_SUPER_SHOTGUN) .and. p%ammo(AM_SHELL) > 2 .and. gamemode == GM_COMMERCIAL) then
        p%pendingweapon = WP_SUPER_SHOTGUN
      else if (p%weaponowned(WP_CHAINGUN) .and. p%ammo(AM_CLIP) /= 0) then
        p%pendingweapon = WP_CHAINGUN
      else if (p%weaponowned(WP_SHOTGUN) .and. p%ammo(AM_SHELL) /= 0) then
        p%pendingweapon = WP_SHOTGUN
      else if (p%ammo(AM_CLIP) /= 0) then
        p%pendingweapon = WP_PISTOL
      else if (p%weaponowned(WP_CHAINSAW)) then
        p%pendingweapon = WP_CHAINSAW
      else if (p%weaponowned(WP_ROCKET_LAUNCHER) .and. p%ammo(AM_MISL) /= 0) then
        p%pendingweapon = WP_ROCKET_LAUNCHER
      else if (p%weaponowned(WP_BFG) .and. p%ammo(AM_CELL) > 40 .and. gamemode /= GM_SHAREWARE) then
        p%pendingweapon = WP_BFG
      else
        p%pendingweapon = WP_FIST
      end if
    end associate
    call p_setpsprite(pn, PS_WEAPON, weaponinfo(players(pn)%readyweapon)%downstate)
  end procedure p_checkammo

  module procedure p_fireweapon
    if (.not. p_checkammo(pn)) return
    call setstate(players(pn)%mo, S_PLAYER_ATTACK_1)
    call p_setpsprite(pn, PS_WEAPON, weaponinfo(players(pn)%readyweapon)%atkstate)
    call p_noisealert(players(pn)%mo, players(pn)%mo)
  end procedure p_fireweapon

  module procedure a_weapon_ready
    integer(int32) :: angle, pmo
    pmo = players(pn)%mo
    if (mobjs(pmo)%state == S_PLAYER_ATTACK_1 .or. mobjs(pmo)%state == S_PLAYER_ATTACK_2) call setstate(pmo, S_PLAYER)
    if (players(pn)%readyweapon == WP_CHAINSAW .and. players(pn)%psprites(psp)%state == S_CHAINSAW_READY) &
      call s_startsound(pmo, SFX_SAWIDL)
    if (players(pn)%pendingweapon /= WP_NOCHANGE .or. players(pn)%health == 0) then
      call p_setpsprite(pn, PS_WEAPON, weaponinfo(players(pn)%readyweapon)%downstate)
      return
    end if
    if (iand(players(pn)%cmd%buttons, BT_ATTACK) /= 0) then
      if (.not. players(pn)%attackdown .or. (players(pn)%readyweapon /= WP_ROCKET_LAUNCHER .and. &
                                              players(pn)%readyweapon /= WP_BFG)) then
        players(pn)%attackdown = .true.
        call p_fireweapon(pn)
        return
      end if
    else
      players(pn)%attackdown = .false.
    end if
    angle = iand(128 * leveltime, FINEMASK)
    players(pn)%psprites(psp)%sx = FRACUNIT + fixedmul(players(pn)%bob, finecosine(angle))
    angle = iand(angle, FINEANGLES / 2 - 1)
    players(pn)%psprites(psp)%sy = WEAPONTOP + fixedmul(players(pn)%bob, finesine(angle))
  end procedure a_weapon_ready

  module procedure a_refire
    logical :: ok
    if (iand(players(pn)%cmd%buttons, BT_ATTACK) /= 0 .and. players(pn)%pendingweapon == WP_NOCHANGE .and. &
        players(pn)%health /= 0) then
      players(pn)%refire = players(pn)%refire + 1
      call p_fireweapon(pn)
    else
      players(pn)%refire = 0
      ok = p_checkammo(pn)
    end if
  end procedure a_refire

  module procedure a_check_reload
    logical :: ok
    ok = p_checkammo(pn)
  end procedure a_check_reload

  module procedure a_lower_weapon
    associate (p => players(pn))
      p%psprites(psp)%sy = p%psprites(psp)%sy + LOWERSPEED
      if (p%psprites(psp)%sy < WEAPONBOTTOM) return
      if (p%playerstate == PST_DEAD) then
        p%psprites(psp)%sy = WEAPONBOTTOM
        return
      end if
      if (p%health == 0) then
        call p_setpsprite(pn, PS_WEAPON, 0)
        return
      end if
      p%readyweapon = p%pendingweapon
    end associate
    call p_bringupweapon(pn)
  end procedure a_lower_weapon

  module procedure a_raise_weapon
    associate (p => players(pn))
      p%psprites(psp)%sy = p%psprites(psp)%sy - RAISESPEED
      if (p%psprites(psp)%sy > WEAPONTOP) return
      p%psprites(psp)%sy = WEAPONTOP
    end associate
    call p_setpsprite(pn, PS_WEAPON, weaponinfo(players(pn)%readyweapon)%readystate)
  end procedure a_raise_weapon

  module procedure a_gun_flash
    call setstate(players(pn)%mo, S_PLAYER_ATTACK_2)
    call p_setpsprite(pn, PS_FLASH, weaponinfo(players(pn)%readyweapon)%flashstate)
  end procedure a_gun_flash

  module procedure a_light_off
    players(pn)%extralight = 0
  end procedure a_light_off

  module procedure a_light_1
    players(pn)%extralight = 1
  end procedure a_light_1

  module procedure a_light_2
    players(pn)%extralight = 2
  end procedure a_light_2

  ! ---------------------------------------------------------------- 07 sec. 3
  module procedure a_punch
    integer(int32) :: damage, angle, slope, pmo, lt
    pmo = players(pn)%mo
    damage = shiftl(mod(p_random(), 10) + 1, 1)
    if (players(pn)%powers(PW_STRENGTH) /= 0) damage = damage * 10
    angle = mobjs(pmo)%angle
    angle = angle + shiftl(p_subrandom(), 18)
    slope = p_aimlineattack(pmo, angle, MELEERANGE)
    lt = linetarget
    call p_lineattack(pmo, angle, MELEERANGE, slope, damage)
    if (lt /= 0) then
      call s_startsound(pmo, SFX_PUNCH)
      mobjs(pmo)%angle = point_to_angle(mobjs(pmo)%x, mobjs(pmo)%y, mobjs(lt)%x, mobjs(lt)%y)
    end if
  end procedure a_punch

  module procedure a_saw
    integer(int32), parameter :: A20 = ANG90 / 20, A21 = ANG90 / 21
    integer(int32) :: damage, angle, slope, pmo, lt
    pmo = players(pn)%mo
    damage = 2 * (mod(p_random(), 10) + 1)
    angle = mobjs(pmo)%angle
    angle = angle + shiftl(p_subrandom(), 18)
    slope = p_aimlineattack(pmo, angle, MELEERANGE + 1)
    lt = linetarget
    call p_lineattack(pmo, angle, MELEERANGE + 1, slope, damage)
    if (lt == 0) then
      call s_startsound(pmo, SFX_SAWFUL)
      return
    end if
    call s_startsound(pmo, SFX_SAWHIT)
    angle = point_to_angle(mobjs(pmo)%x, mobjs(pmo)%y, mobjs(lt)%x, mobjs(lt)%y)
    associate (a => mobjs(pmo)%angle)
      if (ugt(angle - a, ANG180)) then
        if (ult(angle - a, -A20)) then
          a = angle + A21
        else
          a = a - A20
        end if
      else
        if (ugt(angle - a, A20)) then
          a = angle - A21
        else
          a = a + A20
        end if
      end if
    end associate
    mobjs(pmo)%flags = ior(mobjs(pmo)%flags, MF_JUST_ATTACKED)
  end procedure a_saw

  !> 07 sec. 3.1
  subroutine bullet_slope(mo)
    integer(int32), intent(in) :: mo
    integer(int32) :: an
    an = mobjs(mo)%angle
    bulletslope = p_aimlineattack(mo, an, 16 * 64 * FRACUNIT)
    if (linetarget == 0) then
      an = an + shiftl(1, 26)
      bulletslope = p_aimlineattack(mo, an, 16 * 64 * FRACUNIT)
      if (linetarget == 0) then
        an = an - shiftl(2, 26)
        bulletslope = p_aimlineattack(mo, an, 16 * 64 * FRACUNIT)
      end if
    end if
  end subroutine bullet_slope

  !> 07 sec. 3.2: damage first, then spread
  subroutine gun_shot(mo, accurate)
    integer(int32), intent(in) :: mo
    logical, intent(in) :: accurate
    integer(int32) :: damage, angle
    damage = 5 * (mod(p_random(), 3) + 1)
    angle = mobjs(mo)%angle
    if (.not. accurate) angle = angle + shiftl(p_subrandom(), 18)
    call p_lineattack(mo, angle, MISSILERANGE, bulletslope, damage)
  end subroutine gun_shot

  subroutine use_ammo(pn, n)
    integer(int32), intent(in) :: pn, n
    integer(int32) :: am
    am = weaponinfo(players(pn)%readyweapon)%ammo
    if (am >= 0 .and. am < NUMAMMO) players(pn)%ammo(am) = players(pn)%ammo(am) - n
  end subroutine use_ammo

  module procedure a_fire_pistol
    integer(int32) :: pmo
    pmo = players(pn)%mo
    call s_startsound(pmo, SFX_PISTOL)
    call setstate(pmo, S_PLAYER_ATTACK_2)
    call use_ammo(pn, 1)
    call p_setpsprite(pn, PS_FLASH, weaponinfo(players(pn)%readyweapon)%flashstate)
    call bullet_slope(pmo)
    call gun_shot(pmo, players(pn)%refire == 0)
  end procedure a_fire_pistol

  module procedure a_fire_shotgun
    integer(int32) :: pmo, i
    pmo = players(pn)%mo
    call s_startsound(pmo, SFX_SHOTGN)
    call setstate(pmo, S_PLAYER_ATTACK_2)
    call use_ammo(pn, 1)
    call p_setpsprite(pn, PS_FLASH, weaponinfo(players(pn)%readyweapon)%flashstate)
    call bullet_slope(pmo)
    do i = 1, 7
      call gun_shot(pmo, .false.)
    end do
  end procedure a_fire_shotgun

  module procedure a_fire_super_shotgun
    integer(int32) :: pmo, i, damage, angle, sl
    pmo = players(pn)%mo
    call s_startsound(pmo, SFX_DSHTGN)
    call setstate(pmo, S_PLAYER_ATTACK_2)
    call use_ammo(pn, 2)
    call p_setpsprite(pn, PS_FLASH, weaponinfo(players(pn)%readyweapon)%flashstate)
    call bullet_slope(pmo)
    do i = 1, 20
      damage = 5 * (mod(p_random(), 3) + 1)
      angle = mobjs(pmo)%angle
      angle = angle + shiftl(p_subrandom(), 19)
      sl = bulletslope + shiftl(p_subrandom(), 5)
      call p_lineattack(pmo, angle, MISSILERANGE, sl, damage)
    end do
  end procedure a_fire_super_shotgun

  module procedure a_fire_chaingun
    integer(int32) :: pmo, am
    pmo = players(pn)%mo
    call s_startsound(pmo, SFX_PISTOL)
    am = weaponinfo(players(pn)%readyweapon)%ammo
    if (am >= 0 .and. am < NUMAMMO) then
      if (players(pn)%ammo(am) == 0) return
    end if
    call setstate(pmo, S_PLAYER_ATTACK_2)
    call use_ammo(pn, 1)
    call p_setpsprite(pn, PS_FLASH, weaponinfo(players(pn)%readyweapon)%flashstate + &
                                    players(pn)%psprites(psp)%state - S_CHAINGUN_FIRE_1)
    call bullet_slope(pmo)
    call gun_shot(pmo, players(pn)%refire == 0)
  end procedure a_fire_chaingun

  module procedure a_open_super_shotgun
    call s_startsound(players(pn)%mo, SFX_DBOPN)
  end procedure a_open_super_shotgun

  module procedure a_load_super_shotgun
    call s_startsound(players(pn)%mo, SFX_DBLOAD)
  end procedure a_load_super_shotgun

  module procedure a_close_super_shotgun
    call s_startsound(players(pn)%mo, SFX_DBCLS)
    call a_refire(pn, psp)
  end procedure a_close_super_shotgun

  module procedure a_fire_rocket
    call use_ammo(pn, 1)
    call p_spawnplayermissile(players(pn)%mo, MT_ROCKET)
  end procedure a_fire_rocket

  module procedure a_fire_plasma
    call use_ammo(pn, 1)
    call p_setpsprite(pn, PS_FLASH, weaponinfo(players(pn)%readyweapon)%flashstate + iand(p_random(), 1))
    call p_spawnplayermissile(players(pn)%mo, MT_PLASMA_SHOT)
  end procedure a_fire_plasma

  module procedure a_bfg_charge_sound
    call s_startsound(players(pn)%mo, SFX_BFG)
  end procedure a_bfg_charge_sound

  module procedure a_fire_bfg
    call use_ammo(pn, BFGCELLS)
    call p_spawnplayermissile(players(pn)%mo, MT_BFG_SHOT)
  end procedure a_fire_bfg

  ! ---------------------------------------------------------------- 07 sec. 3.7 (object action of the BFG shot)
  module procedure a_bfg_rays
    integer(int32) :: i, j, an, damage, src, lt, th, slope
    src = mobjs(mo)%target
    if (src == 0) then
      ! no shooter (after loading a saved game): rays from an object at 0,0,0 of height 0, no cause or attacker
      src = mobj_alloc()
      mobjs(src)%removed = .true.
    end if
    do i = 0, 39
      an = mobjs(mo)%angle - ANG90 / 2 + (ANG90 / 40) * i
      slope = p_aimlineattack(src, an, 16 * 64 * FRACUNIT)
      lt = linetarget
      if (lt == 0) cycle
      th = p_spawnmobj(mobjs(lt)%x, mobjs(lt)%y, mobjs(lt)%z + sar(mobjs(lt)%height, 2), MT_BFG_HIT)
      damage = 0
      do j = 1, 15
        damage = damage + iand(p_random(), 7) + 1
      end do
      call p_damagemobj(lt, mobjs(mo)%target, mobjs(mo)%target, damage)
    end do
  end procedure a_bfg_rays

end submodule p_weapon
