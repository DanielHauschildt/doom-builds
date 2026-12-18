! ---- chapter 07 §4-§7: getting things, items, damage, death (with VARIANT §5) ----

  subroutine give_message(p, k)
    integer, intent(in) :: p, k
    players(p)%message = txt(k)%s
    players(p)%hasmessage = .true.
  end subroutine

  logical function P_GiveAmmo(p, a, num0)
    integer, intent(in) :: p, a, num0
    integer :: num, oldammo
    integer, parameter :: clipammo(0:3) = [10, 4, 20, 1]
    P_GiveAmmo = .false.
    if (a < 0 .or. a > 3) return
    if (players(p)%ammo(a) == players(p)%maxammo(a)) return
    if (num0 /= 0) then
      num = num0 * clipammo(a)
    else
      num = clipammo(a) / 2
    end if
    if (gameskill == 0 .or. gameskill == 4) num = num * 2
    oldammo = players(p)%ammo(a)
    players(p)%ammo(a) = players(p)%ammo(a) + num
    if (players(p)%ammo(a) > players(p)%maxammo(a)) players(p)%ammo(a) = players(p)%maxammo(a)
    P_GiveAmmo = .true.
    if (oldammo /= 0) return
    associate (pl => players(p))
      select case (a)
      case (AM_CLIP)
        if (pl%readyweapon == WP_FIST) then
          if (pl%weaponowned(WP_CHAINGUN)) then
            pl%pendingweapon = WP_CHAINGUN
          else
            pl%pendingweapon = WP_PISTOL
          end if
        end if
      case (AM_SHELL)
        if (pl%readyweapon == WP_FIST .or. pl%readyweapon == WP_PISTOL) then
          if (pl%weaponowned(WP_SHOTGUN)) pl%pendingweapon = WP_SHOTGUN
        end if
      case (AM_CELL)
        if (pl%readyweapon == WP_FIST .or. pl%readyweapon == WP_PISTOL) then
          if (pl%weaponowned(WP_PLASMA)) pl%pendingweapon = WP_PLASMA
        end if
      case (AM_MISL)
        if (pl%readyweapon == WP_FIST) then
          if (pl%weaponowned(WP_MISSILE)) pl%pendingweapon = WP_MISSILE
        end if
      end select
    end associate
  end function

  logical function P_GiveWeapon(p, w, dropped)
    integer, intent(in) :: p, w
    logical, intent(in) :: dropped
    logical :: gaveammo, gaveweapon, r
    if (netgame .and. deathmatch /= 2 .and. .not. dropped) then
      P_GiveWeapon = .false.
      if (players(p)%weaponowned(w)) return
      players(p)%bonuscount = players(p)%bonuscount + 6
      players(p)%weaponowned(w) = .true.
      if (deathmatch /= 0) then
        r = P_GiveAmmo(p, wp_ammo(w), 5)
      else
        r = P_GiveAmmo(p, wp_ammo(w), 2)
      end if
      players(p)%pendingweapon = w
      if (p == consoleplayer) call S_StartSound(0, sfx_wpnup)
      return
    end if
    gaveammo = .false.
    if (wp_ammo(w) /= AM_NOAMMO) then
      if (dropped) then
        gaveammo = P_GiveAmmo(p, wp_ammo(w), 1)
      else
        gaveammo = P_GiveAmmo(p, wp_ammo(w), 2)
      end if
    end if
    if (players(p)%weaponowned(w)) then
      gaveweapon = .false.
    else
      gaveweapon = .true.
      players(p)%weaponowned(w) = .true.
      players(p)%pendingweapon = w
    end if
    P_GiveWeapon = gaveweapon .or. gaveammo
  end function

  logical function P_GiveBody(p, num)
    integer, intent(in) :: p, num
    P_GiveBody = .false.
    if (players(p)%health >= 100) return
    players(p)%health = min(100, players(p)%health + num)
    mobjs(players(p)%mo)%health = players(p)%health
    P_GiveBody = .true.
  end function

  logical function P_GiveArmor(p, at)
    integer, intent(in) :: p, at
    P_GiveArmor = .false.
    if (players(p)%armorpoints >= at * 100) return
    players(p)%armortype = at
    players(p)%armorpoints = at * 100
    P_GiveArmor = .true.
  end function

  subroutine P_GiveCard(p, c)
    integer, intent(in) :: p, c
    if (players(p)%cards(c)) return
    players(p)%bonuscount = 6
    players(p)%cards(c) = .true.
  end subroutine

  logical function P_GivePower(p, pw)
    integer, intent(in) :: p, pw
    logical :: r
    P_GivePower = .true.
    select case (pw)
    case (PW_INVULNERABILITY)
      players(p)%powers(pw) = 1050
    case (PW_INVISIBILITY)
      players(p)%powers(pw) = 2100
      mobjs(players(p)%mo)%flags = ior(mobjs(players(p)%mo)%flags, MF_SHADOWED)
    case (PW_INFRARED)
      players(p)%powers(pw) = 4200
    case (PW_IRONFEET)
      players(p)%powers(pw) = 2100
    case (PW_STRENGTH)
      r = P_GiveBody(p, 100)
      players(p)%powers(pw) = 1
    case default
      if (players(p)%powers(pw) /= 0) then
        P_GivePower = .false.
        return
      end if
      players(p)%powers(pw) = 1
    end select
  end function

  ! the item type that owns a sprite in the unpatched data (chapter 07 §5.2)
  integer function item_for_sprite(spr)
    integer, intent(in) :: spr
    integer :: t
    item_for_sprite = -1
    do t = MT_GREEN_ARMOR, MT_SUPER_SHOTGUN_PICKUP
      if (orig_item_sprite(t) == spr) then
        item_for_sprite = t
        return
      end if
    end do
  end function

  subroutine P_TouchSpecialThing(special, toucher)
    integer, intent(in) :: special, toucher
    integer :: delta, snd, p, it, i
    logical :: dropped, r
    delta = mobjs(special)%z - mobjs(toucher)%z
    if (delta > mobjs(toucher)%height .or. delta < -8 * FRACUNIT) return
    snd = sfx_itemup
    p = mobjs(toucher)%player - 1
    if (mobjs(toucher)%health <= 0) return
    if (p < 0) return
    dropped = iand(mobjs(special)%flags, MF_DROPPED) /= 0
    it = item_for_sprite(mobjs(special)%sprite)
    associate (pl => players(p))
      select case (it)
      case (MT_GREEN_ARMOR)
        if (.not. P_GiveArmor(p, 1)) return
        call give_message(p, TXT_PICKUP_GREEN_ARMOR)
      case (MT_BLUE_ARMOR)
        if (.not. P_GiveArmor(p, 2)) return
        call give_message(p, TXT_PICKUP_BLUE_ARMOR)
      case (MT_HEALTH_BONUS)
        pl%health = min(200, pl%health + 1)
        mobjs(pl%mo)%health = pl%health
        call give_message(p, TXT_PICKUP_HEALTH_BONUS)
      case (MT_ARMOR_BONUS)
        pl%armorpoints = min(200, pl%armorpoints + 1)
        if (pl%armortype == 0) pl%armortype = 1
        call give_message(p, TXT_PICKUP_ARMOR_BONUS)
      case (MT_SOULSPHERE)
        pl%health = min(200, pl%health + 100)
        mobjs(pl%mo)%health = pl%health
        call give_message(p, TXT_PICKUP_SOULSPHERE)
        snd = sfx_getpow
      case (MT_MEGASPHERE)
        if (gamemode /= GM_COMMERCIAL) return
        pl%health = 200
        mobjs(pl%mo)%health = pl%health
        r = P_GiveArmor(p, 2)
        call give_message(p, TXT_PICKUP_MEGASPHERE)
        snd = sfx_getpow
      case (MT_BLUE_KEYCARD, MT_YELLOW_KEYCARD, MT_RED_KEYCARD, MT_BLUE_SKULL_KEY, MT_YELLOW_SKULL_KEY, MT_RED_SKULL_KEY)
        select case (it)
        case (MT_BLUE_KEYCARD)
          i = IT_BLUECARD
          if (.not. pl%cards(i)) call give_message(p, TXT_PICKUP_BLUE_KEYCARD)
        case (MT_YELLOW_KEYCARD)
          i = IT_YELLOWCARD
          if (.not. pl%cards(i)) call give_message(p, TXT_PICKUP_YELLOW_KEYCARD)
        case (MT_RED_KEYCARD)
          i = IT_REDCARD
          if (.not. pl%cards(i)) call give_message(p, TXT_PICKUP_RED_KEYCARD)
        case (MT_BLUE_SKULL_KEY)
          i = IT_BLUESKULL
          if (.not. pl%cards(i)) call give_message(p, TXT_PICKUP_BLUE_SKULL_KEY)
        case (MT_YELLOW_SKULL_KEY)
          i = IT_YELLOWSKULL
          if (.not. pl%cards(i)) call give_message(p, TXT_PICKUP_YELLOW_SKULL_KEY)
        case default
          i = IT_REDSKULL
          if (.not. pl%cards(i)) call give_message(p, TXT_PICKUP_RED_SKULL_KEY)
        end select
        call P_GiveCard(p, i)
        if (netgame) return
      case (MT_STIMPACK)
        if (.not. P_GiveBody(p, 10)) return
        call give_message(p, TXT_PICKUP_STIMPACK)
      case (MT_MEDIKIT)
        if (.not. P_GiveBody(p, 25)) return
        if (pl%health < 25) then
          call give_message(p, TXT_PICKUP_MEDIKIT_WHEN_BADLY_HURT)
        else
          call give_message(p, TXT_PICKUP_MEDIKIT)
        end if
      case (MT_INVULNERABILITY)
        if (.not. P_GivePower(p, PW_INVULNERABILITY)) return
        call give_message(p, TXT_PICKUP_INVULNERABILITY)
        snd = sfx_getpow
      case (MT_BERSERK_PACK)
        if (.not. P_GivePower(p, PW_STRENGTH)) return
        call give_message(p, TXT_PICKUP_BERSERK_PACK)
        if (pl%readyweapon /= WP_FIST) pl%pendingweapon = WP_FIST
        snd = sfx_getpow
      case (MT_PARTIAL_INVISIBILITY)
        if (.not. P_GivePower(p, PW_INVISIBILITY)) return
        call give_message(p, TXT_PICKUP_PARTIAL_INVISIBILITY)
        snd = sfx_getpow
      case (MT_RADIATION_SUIT)
        if (.not. P_GivePower(p, PW_IRONFEET)) return
        call give_message(p, TXT_PICKUP_RADIATION_SUIT)
        snd = sfx_getpow
      case (MT_COMPUTER_MAP)
        if (.not. P_GivePower(p, PW_ALLMAP)) return
        call give_message(p, TXT_PICKUP_COMPUTER_MAP)
        snd = sfx_getpow
      case (MT_LIGHT_VISOR)
        if (.not. P_GivePower(p, PW_INFRARED)) return
        call give_message(p, TXT_PICKUP_LIGHT_VISOR)
        snd = sfx_getpow
      case (MT_CLIP)
        if (dropped) then
          if (.not. P_GiveAmmo(p, AM_CLIP, 0)) return
        else
          if (.not. P_GiveAmmo(p, AM_CLIP, 1)) return
        end if
        call give_message(p, TXT_PICKUP_CLIP)
      case (MT_BOX_OF_BULLETS)
        if (.not. P_GiveAmmo(p, AM_CLIP, 5)) return
        call give_message(p, TXT_PICKUP_BOX_OF_BULLETS)
      case (MT_ROCKET_PICKUP)
        if (.not. P_GiveAmmo(p, AM_MISL, 1)) return
        call give_message(p, TXT_PICKUP_ROCKET)
      case (MT_BOX_OF_ROCKETS)
        if (.not. P_GiveAmmo(p, AM_MISL, 5)) return
        call give_message(p, TXT_PICKUP_BOX_OF_ROCKETS)
      case (MT_ENERGY_CELL)
        if (.not. P_GiveAmmo(p, AM_CELL, 1)) return
        call give_message(p, TXT_PICKUP_ENERGY_CELL)
      case (MT_CELL_PACK)
        if (.not. P_GiveAmmo(p, AM_CELL, 5)) return
        call give_message(p, TXT_PICKUP_CELL_PACK)
      case (MT_SHELLS)
        if (.not. P_GiveAmmo(p, AM_SHELL, 1)) return
        call give_message(p, TXT_PICKUP_SHELLS)
      case (MT_BOX_OF_SHELLS)
        if (.not. P_GiveAmmo(p, AM_SHELL, 5)) return
        call give_message(p, TXT_PICKUP_BOX_OF_SHELLS)
      case (MT_BACKPACK)
        if (.not. pl%backpack) then
          pl%maxammo = pl%maxammo * 2
          pl%backpack = .true.
        end if
        do i = 0, 3
          r = P_GiveAmmo(p, i, 1)
        end do
        call give_message(p, TXT_PICKUP_BACKPACK)
      case (MT_BFG_PICKUP)
        if (.not. P_GiveWeapon(p, WP_BFG, .false.)) return
        call give_message(p, TXT_PICKUP_BFG)
        snd = sfx_wpnup
      case (MT_CHAINGUN_PICKUP)
        if (.not. P_GiveWeapon(p, WP_CHAINGUN, dropped)) return
        call give_message(p, TXT_PICKUP_CHAINGUN)
        snd = sfx_wpnup
      case (MT_CHAINSAW_PICKUP)
        if (.not. P_GiveWeapon(p, WP_CHAINSAW, .false.)) return
        call give_message(p, TXT_PICKUP_CHAINSAW)
        snd = sfx_wpnup
      case (MT_ROCKET_LAUNCHER_PICKUP)
        if (.not. P_GiveWeapon(p, WP_MISSILE, .false.)) return
        call give_message(p, TXT_PICKUP_ROCKET_LAUNCHER)
        snd = sfx_wpnup
      case (MT_PLASMA_RIFLE_PICKUP)
        if (.not. P_GiveWeapon(p, WP_PLASMA, .false.)) return
        call give_message(p, TXT_PICKUP_PLASMA_RIFLE)
        snd = sfx_wpnup
      case (MT_SHOTGUN_PICKUP)
        if (.not. P_GiveWeapon(p, WP_SHOTGUN, dropped)) return
        call give_message(p, TXT_PICKUP_SHOTGUN)
        snd = sfx_wpnup
      case (MT_SUPER_SHOTGUN_PICKUP)
        if (.not. P_GiveWeapon(p, WP_SUPERSHOTGUN, dropped)) return
        call give_message(p, TXT_PICKUP_SUPER_SHOTGUN)
        snd = sfx_wpnup
      case default
        call I_Error('P_SpecialThing: Unknown gettable thing')
      end select
      if (iand(mobjs(special)%flags, MF_COUNTS_AS_ITEM) /= 0) pl%itemcount = pl%itemcount + 1
      call P_RemoveMobj(special)
      pl%bonuscount = pl%bonuscount + 6
      if (p == consoleplayer) call S_StartSound(0, snd)
    end associate
  end subroutine

  subroutine P_KillMobj(source, target)
    integer, intent(in) :: source, target
    integer :: p, sp, item, mo
    mobjs(target)%flags = iand(mobjs(target)%flags, not(MF_SHOOTABLE + MF_FLOATS + MF_CHARGING))
    if (mobjs(target)%type /= MT_LOST_SOUL) mobjs(target)%flags = iand(mobjs(target)%flags, not(MF_NO_GRAVITY))
    mobjs(target)%flags = ior(mobjs(target)%flags, MF_CORPSE + MF_CROSSES_LEDGES)
    mobjs(target)%height = shifta(mobjs(target)%height, 2)
    p = mobjs(target)%player - 1
    sp = 0
    if (source /= 0) sp = mobjs(source)%player
    if (sp /= 0) then
      if (iand(mobjs(target)%flags, MF_COUNTS_AS_KILL) /= 0) players(sp-1)%killcount = players(sp-1)%killcount + 1
      if (p >= 0) players(sp-1)%frags(p) = players(sp-1)%frags(p) + 1
    else if (.not. netgame .and. iand(mobjs(target)%flags, MF_COUNTS_AS_KILL) /= 0) then
      players(0)%killcount = players(0)%killcount + 1
    end if
    if (p >= 0) then
      if (source == 0) players(p)%frags(p) = players(p)%frags(p) + 1
      mobjs(target)%flags = iand(mobjs(target)%flags, not(MF_SOLID))
      players(p)%playerstate = PST_DEAD
      call P_DropWeapon(p)
      if (p == consoleplayer .and. automapactive) call AM_Stop()
    end if
    if (mobjs(target)%health < -mi_spawnhealth(mobjs(target)%type) .and. mi_xdeathstate(mobjs(target)%type) /= 0) then
      call set_state_void(target, mi_xdeathstate(mobjs(target)%type))
    else
      call set_state_void(target, mi_deathstate(mobjs(target)%type))
    end if
    mobjs(target)%tics = mobjs(target)%tics - iand(P_Random(), 3)
    if (mobjs(target)%tics < 1) mobjs(target)%tics = 1
    select case (mobjs(target)%type)
    case (MT_ZOMBIEMAN, MT_SS_SOLDIER)
      item = MT_CLIP
    case (MT_SHOTGUN_GUY)
      item = MT_SHOTGUN_PICKUP
    case (MT_CHAINGUNNER)
      item = MT_CHAINGUN_PICKUP
    case default
      return
    end select
    mo = P_SpawnMobj(mobjs(target)%x, mobjs(target)%y, ONFLOORZ, item)
    mobjs(mo)%flags = ior(mobjs(mo)%flags, MF_DROPPED)
  end subroutine

  subroutine P_DamageMobj(target, inflictor, source, damage0)
    integer, intent(in) :: target, inflictor, source, damage0
    integer :: damage, p, ang, thrust, saved, t, r
    logical :: push
    damage = damage0
    if (iand(mobjs(target)%flags, MF_SHOOTABLE) == 0) return
    if (mobjs(target)%health <= 0) return
    ! VARIANT §5: a blow from behind on an unaware monster
    if (source /= 0 .and. inflictor /= 0) then
      if (mobjs(source)%player /= 0 .and. mobjs(target)%player == 0 .and. &
           st_action(mobjs(target)%state) == A_look_for_a_target .and. mobjs(target)%target == 0) then
        ang = R_PointToAngle2(mobjs(target)%x, mobjs(target)%y, mobjs(inflictor)%x, mobjs(inflictor)%y) - mobjs(target)%angle
        if (ugt(ang, ANG90) .and. ult(ang, ANG270)) then
          damage = damage * 3
          if (stealth_log) write(0,'(a,i0,a,i0,a,i0)') 'STEALTH tic ', leveltime, ' backstab mobj ', target, ' damage ', damage
        else if (stealth_log) then
          write(0,'(a,i0,a,i0)') 'STEALTH tic ', leveltime, ' unaware-front mobj ', target
        end if
      end if
    end if
    if (iand(mobjs(target)%flags, MF_CHARGING) /= 0) then
      mobjs(target)%momx = 0; mobjs(target)%momy = 0; mobjs(target)%momz = 0
    end if
    p = mobjs(target)%player - 1
    if (p >= 0 .and. gameskill == 0) damage = shifta(damage, 1)
    t = mobjs(target)%type
    push = inflictor /= 0 .and. iand(mobjs(target)%flags, MF_NO_CLIPPING) == 0
    if (push .and. source /= 0) then
      if (mobjs(source)%player /= 0) then
        if (players(mobjs(source)%player - 1)%readyweapon == WP_CHAINSAW) push = .false.
      end if
    end if
    if (push) then
      ang = R_PointToAngle2(mobjs(inflictor)%x, mobjs(inflictor)%y, mobjs(target)%x, mobjs(target)%y)
      thrust = damage * 8192 * 100 / mi_mass(t)
      if (damage < 40 .and. damage > mobjs(target)%health .and. mobjs(target)%z - mobjs(inflictor)%z > 64 * FRACUNIT) then
        if (iand(P_Random(), 1) /= 0) then
          ang = ang + ANG180
          thrust = thrust * 4
        end if
      end if
      ang = ishft(ang, -ANGLETOFINESHIFT)
      mobjs(target)%momx = mobjs(target)%momx + fixmul(thrust, finecosine(ang))
      mobjs(target)%momy = mobjs(target)%momy + fixmul(thrust, finesine(ang))
    end if
    if (p >= 0) then
      if (sectors(mobjs(target)%sector)%special == 11 .and. damage >= mobjs(target)%health) &
           damage = mobjs(target)%health - 1
      if (damage < 1000 .and. (iand(players(p)%cheats, CF_GODMODE) /= 0 .or. &
           players(p)%powers(PW_INVULNERABILITY) /= 0)) return
      if (players(p)%armortype /= 0) then
        if (players(p)%armortype == 1) then
          saved = damage / 3
        else
          saved = damage / 2
        end if
        if (players(p)%armorpoints <= saved) then
          saved = players(p)%armorpoints
          players(p)%armortype = 0
        end if
        players(p)%armorpoints = players(p)%armorpoints - saved
        damage = damage - saved
      end if
      players(p)%health = players(p)%health - damage
      if (players(p)%health < 0) players(p)%health = 0
      players(p)%attacker = source
      players(p)%damagecount = players(p)%damagecount + damage
      if (players(p)%damagecount > 100) players(p)%damagecount = 100
    end if
    mobjs(target)%health = mobjs(target)%health - damage
    if (mobjs(target)%health <= 0) then
      call P_KillMobj(source, target)
      return
    end if
    r = P_Random()
    if (r < mi_painchance(t) .and. iand(mobjs(target)%flags, MF_CHARGING) == 0) then
      mobjs(target)%flags = ior(mobjs(target)%flags, MF_JUST_HURT)
      call set_state_void(target, mi_painstate(t))
    end if
    mobjs(target)%reactiontime = 0
    if ((mobjs(target)%threshold == 0 .or. t == MT_ARCH_VILE) .and. source /= 0) then
      if (source /= target .and. mobjs(source)%type /= MT_ARCH_VILE) then
        call set_target(target, source)
        mobjs(target)%threshold = 100
        if (mobjs(target)%state == mi_spawnstate(t) .and. mi_seestate(t) /= 0) &
             call set_state_void(target, mi_seestate(t))
      end if
    end if
  end subroutine
