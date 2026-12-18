  ! ---------------------------------------------------------------- items, damage, death (chapter 07 sections 4-7)
  logical function give_ammo(p, am, num0)
    integer, intent(in) :: p, am, num0
    integer :: num, oldammo
    integer, parameter :: CLIPAMMO(0:3) = [10, 4, 20, 1]
    give_ammo = .false.
    if (am == AM_NOAMMO) return
    if (am < 0 .or. am > 3) call fatal('P_GiveAmmo: bad type')
    if (players(p)%ammo(am) == players(p)%maxammo(am)) return
    if (num0 /= 0) then
      num = num0 * CLIPAMMO(am)
    else
      num = CLIPAMMO(am) / 2
    end if
    if (gameskill == 0 .or. gameskill == 4) num = shiftl(num, 1)
    oldammo = players(p)%ammo(am)
    players(p)%ammo(am) = players(p)%ammo(am) + num
    if (players(p)%ammo(am) > players(p)%maxammo(am)) players(p)%ammo(am) = players(p)%maxammo(am)
    give_ammo = .true.
    if (oldammo /= 0) return
    select case (am)
    case (AM_CLIP)
      if (players(p)%readyweapon == WP_FIST) then
        if (players(p)%weaponowned(WP_CHAINGUN)) then
          players(p)%pendingweapon = WP_CHAINGUN
        else
          players(p)%pendingweapon = WP_PISTOL
        end if
      end if
    case (AM_SHELL)
      if (players(p)%readyweapon == WP_FIST .or. players(p)%readyweapon == WP_PISTOL) then
        if (players(p)%weaponowned(WP_SHOTGUN)) players(p)%pendingweapon = WP_SHOTGUN
      end if
    case (AM_CELL)
      if (players(p)%readyweapon == WP_FIST .or. players(p)%readyweapon == WP_PISTOL) then
        if (players(p)%weaponowned(WP_PLASMA)) players(p)%pendingweapon = WP_PLASMA
      end if
    case (AM_MISL)
      if (players(p)%readyweapon == WP_FIST) then
        if (players(p)%weaponowned(WP_MISSILE)) players(p)%pendingweapon = WP_MISSILE
      end if
    end select
  end function

  logical function give_weapon(p, weapon, dropped)
    integer, intent(in) :: p, weapon
    logical, intent(in) :: dropped
    logical :: gaveammo, gaveweapon, dummy
    if (netgame .and. deathmatch /= 2 .and. .not. dropped) then
      give_weapon = .false.
      if (players(p)%weaponowned(weapon)) return
      players(p)%bonuscount = players(p)%bonuscount + 6
      players(p)%weaponowned(weapon) = .true.
      if (deathmatch /= 0) then
        dummy = give_ammo(p, wi_ammo(weapon), 5)
      else
        dummy = give_ammo(p, wi_ammo(weapon), 2)
      end if
      players(p)%pendingweapon = weapon
      if (p == consoleplayer) call s_start_sound(0, SFX_WPNUP)
      return
    end if
    if (wi_ammo(weapon) /= AM_NOAMMO) then
      if (dropped) then
        gaveammo = give_ammo(p, wi_ammo(weapon), 1)
      else
        gaveammo = give_ammo(p, wi_ammo(weapon), 2)
      end if
    else
      gaveammo = .false.
    end if
    if (players(p)%weaponowned(weapon)) then
      gaveweapon = .false.
    else
      gaveweapon = .true.
      players(p)%weaponowned(weapon) = .true.
      players(p)%pendingweapon = weapon
    end if
    give_weapon = gaveweapon .or. gaveammo
  end function

  logical function give_body(p, num)
    integer, intent(in) :: p, num
    give_body = .false.
    if (players(p)%health >= 100) return
    players(p)%health = players(p)%health + num
    if (players(p)%health > 100) players(p)%health = 100
    mo(players(p)%mo)%health = players(p)%health
    give_body = .true.
  end function

  logical function give_armor(p, armortype)
    integer, intent(in) :: p, armortype
    integer :: hits
    hits = armortype * 100
    give_armor = .false.
    if (players(p)%armorpoints >= hits) return
    players(p)%armortype = armortype
    players(p)%armorpoints = hits
    give_armor = .true.
  end function

  subroutine give_card(p, card)
    integer, intent(in) :: p, card
    if (players(p)%cards(card)) return
    players(p)%bonuscount = 6
    players(p)%cards(card) = .true.
  end subroutine

  logical function give_power(p, power)
    integer, intent(in) :: p, power
    logical :: dummy
    give_power = .true.
    select case (power)
    case (PW_INVULN)
      players(p)%powers(power) = INVULNTICS
    case (PW_INVIS)
      players(p)%powers(power) = INVISTICS
      mo(players(p)%mo)%flags = ior(mo(players(p)%mo)%flags, MF_SHADOWED)
    case (PW_INFRARED)
      players(p)%powers(power) = INFRATICS
    case (PW_IRONFEET)
      players(p)%powers(power) = IRONTICS
    case (PW_STRENGTH)
      dummy = give_body(p, 100)
      players(p)%powers(power) = 1
    case default
      if (players(p)%powers(power) /= 0) then
        give_power = .false.
        return
      end if
      players(p)%powers(power) = 1
    end select
  end function

  subroutine set_message(p, key)
    integer, intent(in) :: p
    character(len=*), intent(in) :: key
    players(p)%message = txt(key)
    players(p)%hasmessage = .true.
  end subroutine

  subroutine touch_special_thing(special, toucher)
    integer, intent(in) :: special, toucher
    integer :: p, snd, i
    integer(int32) :: delta
    logical :: dropped, dummy
    character(len=4) :: spr
    delta = mo(special)%z - mo(toucher)%z
    if (delta > mo(toucher)%height .or. delta < -8*FRACUNIT) return
    snd = SFX_ITEMUP
    p = mo(toucher)%player
    if (mo(toucher)%health <= 0) return
    if (p < 0) return
    dropped = iand(mo(special)%flags, MF_DROPPED) /= 0
    if (mo(special)%sprite < 0 .or. mo(special)%sprite >= NUMSPRITES) call fatal('P_SpecialThing: Unknown gettable thing')
    spr = SPRNAMES(mo(special)%sprite)
    select case (spr)
    case ('ARM1')
      if (.not. give_armor(p, 1)) return
      call set_message(p, 'pickup green armor')
    case ('ARM2')
      if (.not. give_armor(p, 2)) return
      call set_message(p, 'pickup blue armor')
    case ('BON1')
      players(p)%health = players(p)%health + 1
      if (players(p)%health > 200) players(p)%health = 200
      mo(players(p)%mo)%health = players(p)%health
      call set_message(p, 'pickup health bonus')
    case ('BON2')
      players(p)%armorpoints = players(p)%armorpoints + 1
      if (players(p)%armorpoints > 200) players(p)%armorpoints = 200
      if (players(p)%armortype == 0) players(p)%armortype = 1
      call set_message(p, 'pickup armor bonus')
    case ('SOUL')
      players(p)%health = players(p)%health + 100
      if (players(p)%health > 200) players(p)%health = 200
      mo(players(p)%mo)%health = players(p)%health
      call set_message(p, 'pickup soulsphere')
      snd = SFX_GETPOW
    case ('MEGA')
      if (gamemode /= ED_COMMERCIAL) return
      players(p)%health = 200
      mo(players(p)%mo)%health = players(p)%health
      dummy = give_armor(p, 2)
      call set_message(p, 'pickup megasphere')
      snd = SFX_GETPOW
    case ('BKEY', 'YKEY', 'RKEY', 'BSKU', 'YSKU', 'RSKU')
      select case (spr)
      case ('BKEY'); i = 1
      case ('YKEY'); i = 2
      case ('RKEY'); i = 3
      case ('BSKU'); i = 4
      case ('YSKU'); i = 5
      case default; i = 6
      end select
      if (.not. players(p)%cards(i)) then
        select case (i)
        case (1); call set_message(p, 'pickup blue keycard')
        case (2); call set_message(p, 'pickup yellow keycard')
        case (3); call set_message(p, 'pickup red keycard')
        case (4); call set_message(p, 'pickup blue skull key')
        case (5); call set_message(p, 'pickup yellow skull key')
        case (6); call set_message(p, 'pickup red skull key')
        end select
      end if
      call give_card(p, i)
      if (netgame) return
    case ('STIM')
      if (.not. give_body(p, 10)) return
      call set_message(p, 'pickup stimpack')
    case ('MEDI')
      if (.not. give_body(p, 25)) return
      if (players(p)%health < 25) then
        call set_message(p, 'pickup medikit when badly hurt')
      else
        call set_message(p, 'pickup medikit')
      end if
    case ('PINV')
      if (.not. give_power(p, PW_INVULN)) return
      call set_message(p, 'pickup invulnerability'); snd = SFX_GETPOW
    case ('PSTR')
      if (.not. give_power(p, PW_STRENGTH)) return
      call set_message(p, 'pickup berserk pack')
      if (players(p)%readyweapon /= WP_FIST) players(p)%pendingweapon = WP_FIST
      snd = SFX_GETPOW
    case ('PINS')
      if (.not. give_power(p, PW_INVIS)) return
      call set_message(p, 'pickup partial invisibility'); snd = SFX_GETPOW
    case ('SUIT')
      if (.not. give_power(p, PW_IRONFEET)) return
      call set_message(p, 'pickup radiation suit'); snd = SFX_GETPOW
    case ('PMAP')
      if (.not. give_power(p, PW_ALLMAP)) return
      call set_message(p, 'pickup computer map'); snd = SFX_GETPOW
    case ('PVIS')
      if (.not. give_power(p, PW_INFRARED)) return
      call set_message(p, 'pickup light visor'); snd = SFX_GETPOW
    case ('CLIP')
      if (dropped) then
        if (.not. give_ammo(p, AM_CLIP, 0)) return
      else
        if (.not. give_ammo(p, AM_CLIP, 1)) return
      end if
      call set_message(p, 'pickup clip')
    case ('AMMO')
      if (.not. give_ammo(p, AM_CLIP, 5)) return
      call set_message(p, 'pickup box of bullets')
    case ('ROCK')
      if (.not. give_ammo(p, AM_MISL, 1)) return
      call set_message(p, 'pickup rocket')
    case ('BROK')
      if (.not. give_ammo(p, AM_MISL, 5)) return
      call set_message(p, 'pickup box of rockets')
    case ('CELL')
      if (.not. give_ammo(p, AM_CELL, 1)) return
      call set_message(p, 'pickup energy cell')
    case ('CELP')
      if (.not. give_ammo(p, AM_CELL, 5)) return
      call set_message(p, 'pickup cell pack')
    case ('SHEL')
      if (.not. give_ammo(p, AM_SHELL, 1)) return
      call set_message(p, 'pickup shells')
    case ('SBOX')
      if (.not. give_ammo(p, AM_SHELL, 5)) return
      call set_message(p, 'pickup box of shells')
    case ('BPAK')
      if (.not. players(p)%backpack) then
        do i = 0, 3
          players(p)%maxammo(i) = players(p)%maxammo(i) * 2
        end do
        players(p)%backpack = .true.
      end if
      do i = 0, 3
        dummy = give_ammo(p, i, 1)
      end do
      call set_message(p, 'pickup backpack')
    case ('BFUG')
      if (.not. give_weapon(p, WP_BFG, .false.)) return
      call set_message(p, 'pickup BFG'); snd = SFX_WPNUP
    case ('MGUN')
      if (.not. give_weapon(p, WP_CHAINGUN, dropped)) return
      call set_message(p, 'pickup chaingun'); snd = SFX_WPNUP
    case ('CSAW')
      if (.not. give_weapon(p, WP_CHAINSAW, .false.)) return
      call set_message(p, 'pickup chainsaw'); snd = SFX_WPNUP
    case ('LAUN')
      if (.not. give_weapon(p, WP_MISSILE, .false.)) return
      call set_message(p, 'pickup rocket launcher'); snd = SFX_WPNUP
    case ('PLAS')
      if (.not. give_weapon(p, WP_PLASMA, .false.)) return
      call set_message(p, 'pickup plasma rifle'); snd = SFX_WPNUP
    case ('SHOT')
      if (.not. give_weapon(p, WP_SHOTGUN, dropped)) return
      call set_message(p, 'pickup shotgun'); snd = SFX_WPNUP
    case ('SGN2')
      if (.not. give_weapon(p, WP_SUPERSHOTGUN, dropped)) return
      call set_message(p, 'pickup super shotgun'); snd = SFX_WPNUP
    case default
      call fatal('P_SpecialThing: Unknown gettable thing')
    end select
    if (iand(mo(special)%flags, MF_COUNTS_AS_ITEM) /= 0) players(p)%itemcount = players(p)%itemcount + 1
    call remove_mobj(special)
    players(p)%bonuscount = players(p)%bonuscount + 6
    if (p == consoleplayer) call s_start_sound(0, snd)
  end subroutine

  subroutine kill_mobj(source, target)
    integer, intent(in) :: source, target
    integer :: item, m, tp
    logical :: dummy
    mo(target)%flags = iand(mo(target)%flags, not(MF_SHOOTABLE + MF_FLOATS + MF_CHARGING))
    if (mo(target)%type /= MT_LOST_SOUL) mo(target)%flags = iand(mo(target)%flags, not(MF_NO_GRAVITY))
    mo(target)%flags = ior(mo(target)%flags, MF_CORPSE + MF_CROSSES_LEDGES)
    mo(target)%height = shifta(mo(target)%height, 2)
    tp = mo(target)%player
    if (source /= 0 .and. mo(max(source,1))%player >= 0) then
      if (iand(mo(target)%flags, MF_COUNTS_AS_KILL) /= 0) &
        players(mo(source)%player)%killcount = players(mo(source)%player)%killcount + 1
      if (tp >= 0) players(mo(source)%player)%frags(tp) = players(mo(source)%player)%frags(tp) + 1
    else if (.not. netgame .and. iand(mo(target)%flags, MF_COUNTS_AS_KILL) /= 0) then
      players(0)%killcount = players(0)%killcount + 1
    end if
    if (tp >= 0) then
      if (source == 0) players(tp)%frags(tp) = players(tp)%frags(tp) + 1
      mo(target)%flags = iand(mo(target)%flags, not(MF_SOLID))
      players(tp)%playerstate = PST_DEAD
      call set_psprite(tp, PS_WEAPON, wi_downstate(players(tp)%readyweapon))
      if (tp == consoleplayer .and. automapactive) automapactive = .false.
    end if
    if (mo(target)%health < -mi_spawnhealth(mo(target)%type) .and. mi_xdeathstate(mo(target)%type) /= 0) then
      dummy = set_mobj_state(target, mi_xdeathstate(mo(target)%type))
    else
      dummy = set_mobj_state(target, mi_deathstate(mo(target)%type))
    end if
    mo(target)%tics = mo(target)%tics - iand(p_random(), 3)
    if (mo(target)%tics < 1) mo(target)%tics = 1
    if (gameversion == GV_CHEX) return
    select case (mo(target)%type)
    case (MT_SS_SOLDIER, MT_ZOMBIEMAN)
      item = MT_CLIP
    case (MT_SHOTGUN_GUY)
      item = MT_SHOTGUN_PICKUP
    case (MT_CHAINGUNNER)
      item = MT_CHAINGUN_PICKUP
    case default
      return
    end select
    m = spawn_mobj(mo(target)%x, mo(target)%y, ONFLOORZ, item)
    mo(m)%flags = ior(mo(m)%flags, MF_DROPPED)
  end subroutine

  subroutine damage_mobj(target, inflictor, source, damage0)
    integer, intent(in) :: target, inflictor, source, damage0
    integer :: p, damage, saved, an
    integer(int32) :: ang, thrust
    logical :: push
    damage = damage0
    if (iand(mo(target)%flags, MF_SHOOTABLE) == 0) return
    if (mo(target)%health <= 0) return
    if (iand(mo(target)%flags, MF_CHARGING) /= 0) then
      mo(target)%momx = 0; mo(target)%momy = 0; mo(target)%momz = 0
    end if
    p = mo(target)%player
    if (p >= 0 .and. gameskill == 0) damage = shifta(damage, 1)
    push = inflictor /= 0 .and. iand(mo(target)%flags, MF_NO_CLIPPING) == 0
    if (push .and. source /= 0) then
      if (mo(source)%player >= 0) then
        if (players(mo(source)%player)%readyweapon == WP_CHAINSAW) push = .false.
      end if
    end if
    if (push) then
      ang = point_to_angle2(mo(inflictor)%x, mo(inflictor)%y, mo(target)%x, mo(target)%y)
      thrust = damage * 8192 * 100 / mi_mass(mo(target)%type)
      if (damage < 40 .and. damage > mo(target)%health .and. mo(target)%z - mo(inflictor)%z > 64*FRACUNIT) then
        if (iand(p_random(), 1) /= 0) then
          ang = ang + ANG180
          thrust = thrust * 4
        end if
      end if
      an = fineidx(ang)
      mo(target)%momx = mo(target)%momx + fmul(thrust, finecosine(an))
      mo(target)%momy = mo(target)%momy + fmul(thrust, finesine(an))
    end if
    if (p >= 0) then
      if (sectors(mobj_sector(target))%special == 11 .and. damage >= mo(target)%health) damage = mo(target)%health - 1
      if (damage < 1000 .and. (iand(players(p)%cheats, CF_GODMODE) /= 0 .or. players(p)%powers(PW_INVULN) /= 0)) return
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
    mo(target)%health = mo(target)%health - damage
    if (mo(target)%health <= 0) then
      call kill_mobj(source, target)
      return
    end if
    if (p_random() < mi_painchance(mo(target)%type) .and. iand(mo(target)%flags, MF_CHARGING) == 0) then
      mo(target)%flags = ior(mo(target)%flags, MF_JUST_HURT)
      call set_mobj_state_s(target, mi_painstate(mo(target)%type))
    end if
    mo(target)%reactiontime = 0
    if ((mo(target)%threshold == 0 .or. mo(target)%type == MT_ARCH_VILE) .and. source /= 0) then
      if ((source /= target .or. gameversion == GV_12) .and. mo(max(source,1))%type /= MT_ARCH_VILE) then
        mo(target)%target = source
        mo(target)%threshold = 100
        if (mo(target)%state == mi_spawnstate(mo(target)%type) .and. mi_seestate(mo(target)%type) /= 0) &
          call set_mobj_state_s(target, mi_seestate(mo(target)%type))
      end if
    end if
  end subroutine
