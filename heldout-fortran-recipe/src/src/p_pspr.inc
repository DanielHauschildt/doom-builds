  ! ---------------------------------------------------------------- weapons (chapter 07 sections 1-3)
  subroutine set_psprite(p, pos, stnum0)
    integer, intent(in) :: p, pos, stnum0
    integer :: stnum, guard
    stnum = stnum0
    guard = 0
    do
      if (stnum == 0) then
        players(p)%psprites(pos)%state = 0
        exit
      end if
      players(p)%psprites(pos)%state = stnum
      players(p)%psprites(pos)%tics = st_tics(stnum)
      if (st_misc1(stnum) /= 0) then
        players(p)%psprites(pos)%sx = shiftl(st_misc1(stnum), 16)
        players(p)%psprites(pos)%sy = shiftl(st_misc2(stnum), 16)
      end if
      if (st_action(stnum) /= 0) then
        call psprite_action(st_action(stnum), p, pos)
        if (players(p)%psprites(pos)%state == 0) exit
      end if
      stnum = st_next(players(p)%psprites(pos)%state)
      if (players(p)%psprites(pos)%tics /= 0) exit
      guard = guard + 1
      if (guard > 100000) call fatal('P_SetPsprite: Infinite state cycle detected!')
    end do
  end subroutine

  subroutine psprite_action(code, p, pos)
    integer, intent(in) :: code, p, pos
    select case (code)
    case (AC_WEAPON_READY); call a_weapon_ready(p, pos)
    case (AC_RAISE_WEAPON); call a_raise(p, pos)
    case (AC_LOWER_WEAPON); call a_lower(p, pos)
    case (AC_REFIRE); call a_refire(p)
    case (AC_CHECK_RELOAD); if (check_ammo(p)) players(p)%refire = players(p)%refire
    case (AC_GUN_FLASH)
      call set_mobj_state_s(players(p)%mo, S_PLAYER_ATTACK_2)
      call set_psprite(p, PS_FLASH, wi_flashstate(players(p)%readyweapon))
    case (AC_LIGHT_OFF); players(p)%extralight = 0
    case (AC_LIGHT_1); players(p)%extralight = 1
    case (AC_LIGHT_2); players(p)%extralight = 2
    case (AC_PUNCH); call a_punch(p)
    case (AC_SAW); call a_saw(p)
    case (AC_FIRE_PISTOL); call a_fire_pistol(p)
    case (AC_FIRE_SHOTGUN); call a_fire_shotgun(p)
    case (AC_FIRE_SUPER_SHOTGUN); call a_fire_shotgun2(p)
    case (AC_FIRE_CHAINGUN); call a_fire_cgun(p, pos)
    case (AC_OPEN_SUPER_SHOTGUN); call s_start_sound(players(p)%mo, SFX_DBOPN)
    case (AC_LOAD_SUPER_SHOTGUN); call s_start_sound(players(p)%mo, SFX_DBLOAD)
    case (AC_CLOSE_SUPER_SHOTGUN)
      call s_start_sound(players(p)%mo, SFX_DBCLS)
      call a_refire(p)
    case (AC_FIRE_ROCKET)
      call use_ammo(p, 1)
      call spawn_player_missile(players(p)%mo, MT_ROCKET)
    case (AC_FIRE_PLASMA)
      call use_ammo(p, 1)
      call set_psprite(p, PS_FLASH, wi_flashstate(players(p)%readyweapon) + iand(p_random(), 1))
      call spawn_player_missile(players(p)%mo, MT_PLASMA_SHOT)
    case (AC_BFG_CHARGE_SOUND); call s_start_sound(players(p)%mo, SFX_BFG)
    case (AC_FIRE_BFG)
      call use_ammo(p, 40)
      call spawn_player_missile(players(p)%mo, MT_BFG_SHOT)
    case default
      ! object actions do nothing on a weapon picture
    end select
  end subroutine

  subroutine use_ammo(p, n)
    integer, intent(in) :: p, n
    integer :: am
    am = wi_ammo(players(p)%readyweapon)
    if (am >= 0 .and. am <= 3) players(p)%ammo(am) = players(p)%ammo(am) - n
  end subroutine

  integer function ammo_of(p, am)
    integer, intent(in) :: p, am
    if (am >= 0 .and. am <= 3) then
      ammo_of = players(p)%ammo(am)
    else
      ammo_of = 0
    end if
  end function

  subroutine bring_up_weapon(p)
    integer, intent(in) :: p
    integer :: newstate
    if (players(p)%pendingweapon == WP_NOCHANGE) players(p)%pendingweapon = players(p)%readyweapon
    if (players(p)%pendingweapon == WP_CHAINSAW) call s_start_sound(players(p)%mo, SFX_SAWUP)
    newstate = wi_upstate(players(p)%pendingweapon)
    players(p)%pendingweapon = WP_NOCHANGE
    players(p)%psprites(PS_WEAPON)%sy = 128*FRACUNIT
    call set_psprite(p, PS_WEAPON, newstate)
  end subroutine

  logical function check_ammo(p)
    integer, intent(in) :: p
    integer :: am, cnt
    am = wi_ammo(players(p)%readyweapon)
    if (players(p)%readyweapon == WP_BFG) then
      cnt = 40
    else if (players(p)%readyweapon == WP_SUPERSHOTGUN) then
      cnt = 2
    else
      cnt = 1
    end if
    if (am == AM_NOAMMO) then
      check_ammo = .true.; return
    end if
    if (ammo_of(p, am) >= cnt) then
      check_ammo = .true.; return
    end if
    associate (pl => players(p))
      if (pl%weaponowned(WP_PLASMA) .and. pl%ammo(AM_CELL) /= 0 .and. gamemode /= ED_SHAREWARE) then
        pl%pendingweapon = WP_PLASMA
      else if (pl%weaponowned(WP_SUPERSHOTGUN) .and. pl%ammo(AM_SHELL) > 2 .and. gamemode == ED_COMMERCIAL) then
        pl%pendingweapon = WP_SUPERSHOTGUN
      else if (pl%weaponowned(WP_CHAINGUN) .and. pl%ammo(AM_CLIP) /= 0) then
        pl%pendingweapon = WP_CHAINGUN
      else if (pl%weaponowned(WP_SHOTGUN) .and. pl%ammo(AM_SHELL) /= 0) then
        pl%pendingweapon = WP_SHOTGUN
      else if (pl%ammo(AM_CLIP) /= 0) then
        pl%pendingweapon = WP_PISTOL
      else if (pl%weaponowned(WP_CHAINSAW)) then
        pl%pendingweapon = WP_CHAINSAW
      else if (pl%weaponowned(WP_MISSILE) .and. pl%ammo(AM_MISL) /= 0) then
        pl%pendingweapon = WP_MISSILE
      else if (pl%weaponowned(WP_BFG) .and. pl%ammo(AM_CELL) > 40 .and. gamemode /= ED_SHAREWARE) then
        pl%pendingweapon = WP_BFG
      else
        pl%pendingweapon = WP_FIST
      end if
    end associate
    call set_psprite(p, PS_WEAPON, wi_downstate(players(p)%readyweapon))
    check_ammo = .false.
  end function

  subroutine fire_weapon(p)
    integer, intent(in) :: p
    if (.not. check_ammo(p)) return
    call set_mobj_state_s(players(p)%mo, S_PLAYER_ATTACK_1)
    call set_psprite(p, PS_WEAPON, wi_atkstate(players(p)%readyweapon))
    call noise_alert(players(p)%mo, players(p)%mo)
  end subroutine

  subroutine a_weapon_ready(p, pos)
    integer, intent(in) :: p, pos
    integer :: angle, pm
    pm = players(p)%mo
    if (mo(pm)%state == S_PLAYER_ATTACK_1 .or. mo(pm)%state == S_PLAYER_ATTACK_2) &
      call set_mobj_state_s(pm, S_PLAYER)
    if (players(p)%readyweapon == WP_CHAINSAW .and. players(p)%psprites(pos)%state == S_CHAINSAW_READY) &
      call s_start_sound(pm, SFX_SAWIDL)
    if (players(p)%pendingweapon /= WP_NOCHANGE .or. players(p)%health == 0) then
      call set_psprite(p, PS_WEAPON, wi_downstate(players(p)%readyweapon))
      return
    end if
    if (iand(players(p)%cmd%buttons, BT_ATTACK) /= 0) then
      if (.not. players(p)%attackdown .or. &
          (players(p)%readyweapon /= WP_MISSILE .and. players(p)%readyweapon /= WP_BFG)) then
        players(p)%attackdown = .true.
        call fire_weapon(p)
        return
      end if
    else
      players(p)%attackdown = .false.
    end if
    angle = iand(128 * leveltime, FINEMASK)
    players(p)%psprites(pos)%sx = FRACUNIT + fmul(players(p)%bob, finecosine(angle))
    angle = iand(angle, 4095)
    players(p)%psprites(pos)%sy = 32*FRACUNIT + fmul(players(p)%bob, finesine(angle))
  end subroutine

  subroutine a_refire(p)
    integer, intent(in) :: p
    logical :: dummy
    if (iand(players(p)%cmd%buttons, BT_ATTACK) /= 0 .and. players(p)%pendingweapon == WP_NOCHANGE &
        .and. players(p)%health /= 0) then
      players(p)%refire = players(p)%refire + 1
      call fire_weapon(p)
    else
      players(p)%refire = 0
      dummy = check_ammo(p)
    end if
  end subroutine

  subroutine a_lower(p, pos)
    integer, intent(in) :: p, pos
    players(p)%psprites(pos)%sy = players(p)%psprites(pos)%sy + 6*FRACUNIT
    if (players(p)%psprites(pos)%sy < 128*FRACUNIT) return
    if (players(p)%playerstate == PST_DEAD) then
      players(p)%psprites(pos)%sy = 128*FRACUNIT
      return
    end if
    if (players(p)%health == 0) then
      call set_psprite(p, PS_WEAPON, 0)
      return
    end if
    players(p)%readyweapon = players(p)%pendingweapon
    call bring_up_weapon(p)
  end subroutine

  subroutine a_raise(p, pos)
    integer, intent(in) :: p, pos
    players(p)%psprites(pos)%sy = players(p)%psprites(pos)%sy - 6*FRACUNIT
    if (players(p)%psprites(pos)%sy > 32*FRACUNIT) return
    players(p)%psprites(pos)%sy = 32*FRACUNIT
    call set_psprite(p, PS_WEAPON, wi_readystate(players(p)%readyweapon))
  end subroutine

  subroutine a_punch(p)
    integer, intent(in) :: p
    integer :: damage, pm
    integer(int32) :: angle, slope
    pm = players(p)%mo
    damage = shiftl(mod(p_random(), 10) + 1, 1)
    if (players(p)%powers(PW_STRENGTH) /= 0) damage = damage * 10
    angle = mo(pm)%angle + p_spread(18)
    slope = aim_line_attack(pm, angle, MELEERANGE)
    call line_attack(pm, angle, MELEERANGE, slope, damage)
    if (linetarget /= 0) then
      call s_start_sound(pm, SFX_PUNCH)
      mo(pm)%angle = point_to_angle2(mo(pm)%x, mo(pm)%y, mo(linetarget)%x, mo(linetarget)%y)
    end if
  end subroutine

  subroutine a_saw(p)
    integer, intent(in) :: p
    integer :: damage, pm
    integer(int32) :: angle, slope, d
    integer(int32), parameter :: A20 = int(z'03333333', int32), A21 = int(z'030C30C3', int32)
    pm = players(p)%mo
    damage = 2 * (mod(p_random(), 10) + 1)
    angle = mo(pm)%angle + p_spread(18)
    slope = aim_line_attack(pm, angle, MELEERANGE + 1)
    call line_attack(pm, angle, MELEERANGE + 1, slope, damage)
    if (linetarget == 0) then
      call s_start_sound(pm, SFX_SAWFUL)
      return
    end if
    call s_start_sound(pm, SFX_SAWHIT)
    angle = point_to_angle2(mo(pm)%x, mo(pm)%y, mo(linetarget)%x, mo(linetarget)%y)
    d = angle - mo(pm)%angle
    if (ugt(d, ANG180)) then
      if (d < -A20) then
        mo(pm)%angle = angle + A21
      else
        mo(pm)%angle = mo(pm)%angle - A20
      end if
    else
      if (ugt(d, A20)) then
        mo(pm)%angle = angle - A21
      else
        mo(pm)%angle = mo(pm)%angle + A20
      end if
    end if
    mo(pm)%flags = ior(mo(pm)%flags, MF_JUST_ATTACKED)
  end subroutine

  subroutine bullet_slope(m)
    integer, intent(in) :: m
    integer(int32) :: an
    an = mo(m)%angle
    bulletslope = aim_line_attack(m, an, 16*64*FRACUNIT)
    if (linetarget == 0) then
      an = an + shiftl(1, 26)
      bulletslope = aim_line_attack(m, an, 16*64*FRACUNIT)
      if (linetarget == 0) then
        an = an - shiftl(2, 26)
        bulletslope = aim_line_attack(m, an, 16*64*FRACUNIT)
      end if
    end if
  end subroutine

  subroutine gun_shot(m, accurate)
    integer, intent(in) :: m
    logical, intent(in) :: accurate
    integer :: damage
    integer(int32) :: angle
    damage = 5 * (mod(p_random(), 3) + 1)
    angle = mo(m)%angle
    if (.not. accurate) angle = angle + p_spread(18)
    call line_attack(m, angle, MISSILERANGE, bulletslope, damage)
  end subroutine

  subroutine a_fire_pistol(p)
    integer, intent(in) :: p
    call s_start_sound(players(p)%mo, SFX_PISTOL)
    call set_mobj_state_s(players(p)%mo, S_PLAYER_ATTACK_2)
    call use_ammo(p, 1)
    call set_psprite(p, PS_FLASH, wi_flashstate(players(p)%readyweapon))
    call bullet_slope(players(p)%mo)
    call gun_shot(players(p)%mo, players(p)%refire == 0)
  end subroutine

  subroutine a_fire_shotgun(p)
    integer, intent(in) :: p
    integer :: i
    call s_start_sound(players(p)%mo, SFX_SHOTGN)
    call set_mobj_state_s(players(p)%mo, S_PLAYER_ATTACK_2)
    call use_ammo(p, 1)
    call set_psprite(p, PS_FLASH, wi_flashstate(players(p)%readyweapon))
    call bullet_slope(players(p)%mo)
    do i = 1, 7
      call gun_shot(players(p)%mo, .false.)
    end do
  end subroutine

  subroutine a_fire_shotgun2(p)
    integer, intent(in) :: p
    integer :: i, damage, pm
    integer(int32) :: angle, sl
    pm = players(p)%mo
    call s_start_sound(pm, SFX_DSHTGN)
    call set_mobj_state_s(pm, S_PLAYER_ATTACK_2)
    call use_ammo(p, 2)
    call set_psprite(p, PS_FLASH, wi_flashstate(players(p)%readyweapon))
    call bullet_slope(pm)
    do i = 1, 20
      damage = 5 * (mod(p_random(), 3) + 1)
      angle = mo(pm)%angle + p_spread(19)
      sl = bulletslope + p_spread(5)
      call line_attack(pm, angle, MISSILERANGE, sl, damage)
    end do
  end subroutine

  subroutine a_fire_cgun(p, pos)
    integer, intent(in) :: p, pos
    integer :: pm
    pm = players(p)%mo
    call s_start_sound(pm, SFX_PISTOL)
    if (ammo_of(p, wi_ammo(players(p)%readyweapon)) == 0) return
    call set_mobj_state_s(pm, S_PLAYER_ATTACK_2)
    call use_ammo(p, 1)
    call set_psprite(p, PS_FLASH, wi_flashstate(players(p)%readyweapon) + players(p)%psprites(pos)%state - S_CHAINGUN_FIRE_1)
    call bullet_slope(pm)
    call gun_shot(pm, players(p)%refire == 0)
  end subroutine

  subroutine setup_psprites(p)
    integer, intent(in) :: p
    players(p)%psprites(1)%state = 0
    players(p)%psprites(2)%state = 0
    players(p)%pendingweapon = players(p)%readyweapon
    call bring_up_weapon(p)
  end subroutine

  subroutine move_psprites(p)
    integer, intent(in) :: p
    integer :: i
    do i = 1, 2
      if (players(p)%psprites(i)%state /= 0) then
        if (players(p)%psprites(i)%tics /= -1) then
          players(p)%psprites(i)%tics = players(p)%psprites(i)%tics - 1
          if (players(p)%psprites(i)%tics == 0) call set_psprite(p, i, st_next(players(p)%psprites(i)%state))
        end if
      end if
    end do
    players(p)%psprites(PS_FLASH)%sx = players(p)%psprites(PS_WEAPON)%sx
    players(p)%psprites(PS_FLASH)%sy = players(p)%psprites(PS_WEAPON)%sy
  end subroutine
