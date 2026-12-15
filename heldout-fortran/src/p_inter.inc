  ! ===== p_inter: pickups, damage, death (chapter 07) =====
  logical function P_GiveAmmo(pn, am, num0) result(r)
    integer, intent(in) :: pn, am, num0
    integer, parameter :: clipammo(0:3) = [10, 4, 20, 1]
    type(player_t), pointer :: p
    integer :: num, old
    r = .false.
    p => players(pn)
    if (am == am_noammo) return
    if (p%ammo(am) == p%maxammo(am)) return
    if (num0 /= 0) then
      num = num0*clipammo(am)
    else
      num = clipammo(am)/2
    end if
    if (gameskill == sk_baby .or. gameskill == sk_nightmare) num = num*2
    old = p%ammo(am)
    p%ammo(am) = min(p%maxammo(am), old + num)
    r = .true.
    if (old /= 0) return
    select case (am)
    case (am_clip)
      if (p%readyweapon == wp_fist) p%pendingweapon = merge(wp_chaingun, wp_pistol, p%weaponowned(wp_chaingun))
    case (am_shell)
      if ((p%readyweapon == wp_fist .or. p%readyweapon == wp_pistol) .and. p%weaponowned(wp_shotgun)) p%pendingweapon = wp_shotgun
    case (am_cell)
      if ((p%readyweapon == wp_fist .or. p%readyweapon == wp_pistol) .and. p%weaponowned(wp_plasma)) p%pendingweapon = wp_plasma
    case (am_misl)
      if (p%readyweapon == wp_fist .and. p%weaponowned(wp_missile)) p%pendingweapon = wp_missile
    end select
  end function

  logical function P_GiveWeapon(pn, w, dropped) result(r)
    integer, intent(in) :: pn, w
    logical, intent(in) :: dropped
    type(player_t), pointer :: p
    logical :: ga, gw
    p => players(pn)
    r = .false.
    if (netgame .and. deathmatch /= 2 .and. .not. dropped) then
      if (p%weaponowned(w)) return
      p%bonuscount = p%bonuscount + 6
      p%weaponowned(w) = .true.
      ga = P_GiveAmmo(pn, wp_i_ammo(w), merge(5, 2, deathmatch /= 0))
      p%pendingweapon = w
      if (pn == consoleplayer) call S_StartGlobal(sfx_wpnup)
      return
    end if
    ga = .false.
    if (wp_i_ammo(w) /= am_noammo) ga = P_GiveAmmo(pn, wp_i_ammo(w), merge(1, 2, dropped))
    gw = .not. p%weaponowned(w)
    if (gw) then
      p%weaponowned(w) = .true.
      p%pendingweapon = w
    end if
    r = gw .or. ga
  end function

  logical function P_GiveBody(pn, num) result(r)
    integer, intent(in) :: pn, num
    type(player_t), pointer :: p
    p => players(pn)
    r = .false.
    if (p%health >= 100) return
    p%health = min(100, p%health + num)
    p%mo%health = p%health
    r = .true.
  end function

  logical function P_GiveArmor(pn, t) result(r)
    integer, intent(in) :: pn, t
    r = .false.
    if (players(pn)%armorpoints >= t*100) return
    players(pn)%armortype = t
    players(pn)%armorpoints = t*100
    r = .true.
  end function

  subroutine P_GiveCard(pn, card)
    integer, intent(in) :: pn, card
    if (players(pn)%cards(card)) return
    players(pn)%bonuscount = 6
    players(pn)%cards(card) = .true.
  end subroutine

  logical function P_GivePower(pn, pw) result(r)
    integer, intent(in) :: pn, pw
    type(player_t), pointer :: p
    logical :: ok
    p => players(pn)
    r = .true.
    select case (pw)
    case (pw_invulnerability); p%powers(pw) = 30*35
    case (pw_invisibility)
      p%powers(pw) = 60*35
      p%mo%flags = ior(p%mo%flags, MF_SHADOW)
    case (pw_infrared); p%powers(pw) = 120*35
    case (pw_ironfeet); p%powers(pw) = 60*35
    case (pw_strength)
      ok = P_GiveBody(pn, 100)
      p%powers(pw) = 1
    case default
      if (p%powers(pw) /= 0) then
        r = .false.
      else
        p%powers(pw) = 1
      end if
    end select
  end function

  subroutine P_TouchSpecialThing(special, toucher)
    type(mobj_t), target :: special, toucher
    type(player_t), pointer :: p
    integer :: delta, sound, pn, i
    logical :: ok, dropped
    delta = special%z - toucher%z
    if (delta > toucher%height .or. delta < -8*FRACUNIT) return
    sound = sfx_itemup
    pn = toucher%player
    if (toucher%health <= 0) return
    p => players(pn)
    dropped = iand(special%flags, MF_DROPPED) /= 0
    select case (special%sprite)
    case (SPR_ARM1)
      if (.not. P_GiveArmor(pn, 1)) return
      call msg(str_GOTARMOR)
    case (SPR_ARM2)
      if (.not. P_GiveArmor(pn, 2)) return
      call msg(str_GOTMEGA)
    case (SPR_BON1)
      p%health = min(200, p%health + 1)
      p%mo%health = p%health
      call msg(str_GOTHTHBONUS)
    case (SPR_BON2)
      p%armorpoints = min(200, p%armorpoints + 1)
      if (p%armortype == 0) p%armortype = 1
      call msg(str_GOTARMBONUS)
    case (SPR_SOUL)
      p%health = min(200, p%health + 100)
      p%mo%health = p%health
      call msg(str_GOTSUPER)
      sound = sfx_getpow
    case (SPR_MEGA)
      if (gamemode /= commercial) return
      p%health = 200; p%mo%health = 200
      ok = P_GiveArmor(pn, 2)
      call msg(str_GOTMSPHERE)
      sound = sfx_getpow
    case (SPR_BKEY)
      if (.not. key(it_bluecard, str_GOTBLUECARD)) return
    case (SPR_YKEY)
      if (.not. key(it_yellowcard, str_GOTYELWCARD)) return
    case (SPR_RKEY)
      if (.not. key(it_redcard, str_GOTREDCARD)) return
    case (SPR_BSKU)
      if (.not. key(it_blueskull, str_GOTBLUESKUL)) return
    case (SPR_YSKU)
      if (.not. key(it_yellowskull, str_GOTYELWSKUL)) return
    case (SPR_RSKU)
      if (.not. key(it_redskull, str_GOTREDSKULL)) return
    case (SPR_STIM)
      if (.not. P_GiveBody(pn, 10)) return
      call msg(str_GOTSTIM)
    case (SPR_MEDI)
      if (.not. P_GiveBody(pn, 25)) return
      if (p%health < 25) then
        call msg(str_GOTMEDINEED)
      else
        call msg(str_GOTMEDIKIT)
      end if
    case (SPR_PINV)
      if (.not. P_GivePower(pn, pw_invulnerability)) return
      call msg(str_GOTINVUL); sound = sfx_getpow
    case (SPR_PSTR)
      if (.not. P_GivePower(pn, pw_strength)) return
      call msg(str_GOTBERSERK)
      if (p%readyweapon /= wp_fist) p%pendingweapon = wp_fist
      sound = sfx_getpow
    case (SPR_PINS)
      if (.not. P_GivePower(pn, pw_invisibility)) return
      call msg(str_GOTINVIS); sound = sfx_getpow
    case (SPR_SUIT)
      if (.not. P_GivePower(pn, pw_ironfeet)) return
      call msg(str_GOTSUIT); sound = sfx_getpow
    case (SPR_PMAP)
      if (.not. P_GivePower(pn, pw_allmap)) return
      call msg(str_GOTMAP); sound = sfx_getpow
    case (SPR_PVIS)
      if (.not. P_GivePower(pn, pw_infrared)) return
      call msg(str_GOTVISOR); sound = sfx_getpow
    case (SPR_CLIP)
      if (.not. P_GiveAmmo(pn, am_clip, merge(0, 1, dropped))) return
      call msg(str_GOTCLIP)
    case (SPR_AMMO)
      if (.not. P_GiveAmmo(pn, am_clip, 5)) return
      call msg(str_GOTCLIPBOX)
    case (SPR_ROCK)
      if (.not. P_GiveAmmo(pn, am_misl, 1)) return
      call msg(str_GOTROCKET)
    case (SPR_BROK)
      if (.not. P_GiveAmmo(pn, am_misl, 5)) return
      call msg(str_GOTROCKBOX)
    case (SPR_CELL)
      if (.not. P_GiveAmmo(pn, am_cell, 1)) return
      call msg(str_GOTCELL)
    case (SPR_CELP)
      if (.not. P_GiveAmmo(pn, am_cell, 5)) return
      call msg(str_GOTCELLBOX)
    case (SPR_SHEL)
      if (.not. P_GiveAmmo(pn, am_shell, 1)) return
      call msg(str_GOTSHELLS)
    case (SPR_SBOX)
      if (.not. P_GiveAmmo(pn, am_shell, 5)) return
      call msg(str_GOTSHELLBOX)
    case (SPR_BPAK)
      if (.not. p%backpack) then
        p%maxammo = p%maxammo*2
        p%backpack = .true.
      end if
      do i = 0, 3
        ok = P_GiveAmmo(pn, i, 1)
      end do
      call msg(str_GOTBACKPACK)
    case (SPR_BFUG)
      if (.not. P_GiveWeapon(pn, wp_bfg, .false.)) return
      call msg(str_GOTBFG9000); sound = sfx_wpnup
    case (SPR_MGUN)
      if (.not. P_GiveWeapon(pn, wp_chaingun, dropped)) return
      call msg(str_GOTCHAINGUN); sound = sfx_wpnup
    case (SPR_CSAW)
      if (.not. P_GiveWeapon(pn, wp_chainsaw, .false.)) return
      call msg(str_GOTCHAINSAW); sound = sfx_wpnup
    case (SPR_LAUN)
      if (.not. P_GiveWeapon(pn, wp_missile, .false.)) return
      call msg(str_GOTLAUNCHER); sound = sfx_wpnup
    case (SPR_PLAS)
      if (.not. P_GiveWeapon(pn, wp_plasma, .false.)) return
      call msg(str_GOTPLASMA); sound = sfx_wpnup
    case (SPR_SHOT)
      if (.not. P_GiveWeapon(pn, wp_shotgun, dropped)) return
      call msg(str_GOTSHOTGUN); sound = sfx_wpnup
    case (SPR_SGN2)
      if (.not. P_GiveWeapon(pn, wp_supershotgun, dropped)) return
      call msg(str_GOTSHOTGUN2); sound = sfx_wpnup
    case default
      call I_Error('P_SpecialThing: Unknown gettable thing')
    end select
    if (iand(special%flags, MF_COUNTITEM) /= 0) p%itemcount = p%itemcount + 1
    call P_RemoveMobj(special)
    p%bonuscount = p%bonuscount + 6
    if (pn == consoleplayer) call S_StartGlobal(sound)
  contains
    subroutine msg(s)
      integer, intent(in) :: s
      call set_message(pn, strtab(s))
    end subroutine
    logical function key(card, s)
      integer, intent(in) :: card, s
      if (.not. p%cards(card)) call msg(s)
      call P_GiveCard(pn, card)
      key = .not. netgame
    end function
  end subroutine

  subroutine P_KillMobj(target, source)
    type(mobj_t), target :: target
    type(mobj_t), target, optional :: source
    type(mobj_t), pointer :: mo
    integer :: item, sp
    target%flags = iand(target%flags, not(ior(MF_SHOOTABLE, ior(MF_FLOAT, MF_SKULLFLY))))
    if (target%type /= MT_SKULL) target%flags = iand(target%flags, not(MF_NOGRAVITY))
    target%flags = ior(target%flags, ior(MF_CORPSE, MF_DROPOFF))
    target%height = shifta(target%height, 2)
    sp = -1
    if (present(source)) sp = source%player
    if (sp >= 0) then
      if (iand(target%flags, MF_COUNTKILL) /= 0) players(sp)%killcount = players(sp)%killcount + 1
      if (target%player >= 0) players(sp)%frags(target%player) = players(sp)%frags(target%player) + 1
    else if (.not. netgame .and. iand(target%flags, MF_COUNTKILL) /= 0) then
      players(0)%killcount = players(0)%killcount + 1
    end if
    if (target%player >= 0) then
      if (.not. present(source)) players(target%player)%frags(target%player) = players(target%player)%frags(target%player) + 1
      target%flags = iand(target%flags, not(MF_SOLID))
      players(target%player)%playerstate = PST_DEAD
      call P_DropWeapon(target%player)
      if (target%player == consoleplayer .and. automapactive) call AM_Stop()
    end if
    if (target%health < -mi_spawnhealth(target%type) .and. mi_xdeathstate(target%type) /= S_NULL) then
      call P_SetState(target, mi_xdeathstate(target%type))
    else
      call P_SetState(target, mi_deathstate(target%type))
    end if
    target%tics = target%tics - iand(P_Random(), 3)
    if (target%tics < 1) target%tics = 1
    if (gameversion == exe_chex) return
    select case (target%type)
    case (MT_WOLFSS, MT_POSSESSED); item = MT_CLIP
    case (MT_SHOTGUY); item = MT_SHOTGUN
    case (MT_CHAINGUY); item = MT_CHAINGUN
    case default; return
    end select
    mo => P_SpawnMobj(target%x, target%y, ONFLOORZ, item)
    mo%flags = ior(mo%flags, MF_DROPPED)
  end subroutine

  subroutine P_DamageMobj(target, inflictor, source, damage)
    type(mobj_t), target :: target
    type(mobj_t), target, optional :: inflictor, source
    integer, intent(in) :: damage
    type(player_t), pointer :: p
    integer :: dmg, ang, thrust, saved, r
    logical :: dothrust, fwd
    if (iand(target%flags, MF_SHOOTABLE) == 0) return
    if (target%health <= 0) return
    if (iand(target%flags, MF_SKULLFLY) /= 0) then
      target%momx = 0; target%momy = 0; target%momz = 0
    end if
    dmg = damage
    if (target%player >= 0 .and. gameskill == sk_baby) dmg = shifta(dmg, 1)
    if (present(inflictor)) then
      dothrust = iand(target%flags, MF_NOCLIP) == 0
      if (present(source)) then
        if (source%player >= 0) then
          if (players(source%player)%readyweapon == wp_chainsaw) dothrust = .false.
        end if
      end if
      if (dothrust) then
        ang = PointToAngle2(inflictor%x, inflictor%y, target%x, target%y)
        thrust = dmg*8192
        thrust = thrust*100
        thrust = thrust/mi_mass(target%type)
        fwd = dmg < 40 .and. dmg > target%health .and. target%z - inflictor%z > 64*FRACUNIT
        if (fwd) then
          if (iand(P_Random(), 1) /= 0) then
            ang = ang + ANG180
            thrust = thrust*4
          end if
        end if
        ang = shiftr(ang, 19)
        target%momx = target%momx + FixedMul(thrust, finecos(ang))
        target%momy = target%momy + FixedMul(thrust, finesine(ang))
      end if
    end if
    if (target%player >= 0) then
      p => players(target%player)
      if (sectors(mo_sector(target))%special == 11 .and. dmg >= target%health) dmg = target%health - 1
      if (dmg < 1000 .and. (iand(p%cheats, CF_GODMODE) /= 0 .or. p%powers(pw_invulnerability) /= 0)) return
      if (p%armortype /= 0) then
        if (p%armortype == 1) then
          saved = dmg/3
        else
          saved = dmg/2
        end if
        if (p%armorpoints <= saved) then
          saved = p%armorpoints
          p%armortype = 0
        end if
        p%armorpoints = p%armorpoints - saved
        dmg = dmg - saved
      end if
      p%health = max(0, p%health - dmg)
      p%attacker => null()
      if (present(source)) p%attacker => source
      p%damagecount = min(100, p%damagecount + dmg)
    end if
    target%health = target%health - dmg
    if (target%health <= 0) then
      call P_KillMobj(target, source)
      return
    end if
    r = P_Random()
    if (r < mi_painchance(target%type) .and. iand(target%flags, MF_SKULLFLY) == 0) then
      target%flags = ior(target%flags, MF_JUSTHIT)
      call P_SetState(target, mi_painstate(target%type))
    end if
    target%reactiontime = 0
    if ((target%threshold == 0 .or. target%type == MT_VILE) .and. present(source)) then
      if ((.not. same_mo(source, target) .or. gameversion < exe_doom_1_5) .and. source%type /= MT_VILE) then
        target%target => source
        target%threshold = 100
        if (target%state == mi_spawnstate(target%type) .and. mi_seestate(target%type) /= S_NULL) &
          call P_SetState(target, mi_seestate(target%type))
      end if
    end if
  end subroutine

  logical function same_mo(a, b)
    type(mobj_t), target :: a, b
    type(mobj_t), pointer :: pa
    pa => a
    same_mo = associated(pa, b)
  end function
