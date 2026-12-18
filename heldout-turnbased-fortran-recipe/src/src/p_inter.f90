! Chapter 07 sec. 4-7: getting things (ammo, weapons, health, armor, keys, powers), items (5), dealing damage (6),
! death (7). Version rules: 16.5.6 (revenge on oneself), 16.5.7 (Chex drops), 07 sec. 5.2 (1.2 item sound).
submodule (m_play) p_inter
  use m_sound
  use m_ui, only: am_stop
  implicit none

  integer(int32), parameter :: BONUSADD = 6
  integer(int32), parameter :: BASETHRESHOLD = 100

contains

  subroutine setstate(mo, st)
    integer(int32), intent(in) :: mo, st
    logical :: alive
    alive = p_setmobjstate(mo, st)
  end subroutine setstate

  ! ---------------------------------------------------------------- 07 sec. 4.1
  module procedure p_giveammo
    integer(int32) :: n, oldammo
    ok = .false.
    if (ammo == AM_NOAMMO) return
    if (ammo < 0 .or. ammo >= NUMAMMO) call i_error('P_GiveAmmo: bad type ' // itoa(ammo))
    associate (p => players(pn))
      if (p%ammo(ammo) == p%maxammo(ammo)) return
      if (num /= 0) then
        n = num * clipammo(ammo)
      else
        n = clipammo(ammo) / 2
      end if
      if (gameskill == SK_BABY .or. gameskill == SK_NIGHTMARE) n = shiftl(n, 1)
      oldammo = p%ammo(ammo)
      p%ammo(ammo) = p%ammo(ammo) + n
      if (p%ammo(ammo) > p%maxammo(ammo)) p%ammo(ammo) = p%maxammo(ammo)
      ok = .true.
      if (oldammo /= 0) return
      select case (ammo)
      case (AM_CLIP)
        if (p%readyweapon == WP_FIST) then
          if (p%weaponowned(WP_CHAINGUN)) then
            p%pendingweapon = WP_CHAINGUN
          else
            p%pendingweapon = WP_PISTOL
          end if
        end if
      case (AM_SHELL)
        if (p%readyweapon == WP_FIST .or. p%readyweapon == WP_PISTOL) then
          if (p%weaponowned(WP_SHOTGUN)) p%pendingweapon = WP_SHOTGUN
        end if
      case (AM_CELL)
        if (p%readyweapon == WP_FIST .or. p%readyweapon == WP_PISTOL) then
          if (p%weaponowned(WP_PLASMA_RIFLE)) p%pendingweapon = WP_PLASMA_RIFLE
        end if
      case (AM_MISL)
        if (p%readyweapon == WP_FIST) then
          if (p%weaponowned(WP_ROCKET_LAUNCHER)) p%pendingweapon = WP_ROCKET_LAUNCHER
        end if
      end select
    end associate
  end procedure p_giveammo

  ! ---------------------------------------------------------------- 07 sec. 4.2
  module procedure p_giveweapon
    logical :: gaveammo, gaveweapon, r
    integer(int32) :: am
    ok = .false.
    am = weaponinfo(weapon)%ammo
    if (netgame .and. deathmatch /= 2 .and. .not. dropped) then
      if (players(pn)%weaponowned(weapon)) return
      players(pn)%bonuscount = players(pn)%bonuscount + BONUSADD
      players(pn)%weaponowned(weapon) = .true.
      if (deathmatch /= 0) then
        r = p_giveammo(pn, am, 5)
      else
        r = p_giveammo(pn, am, 2)
      end if
      players(pn)%pendingweapon = weapon
      if (pn == consoleplayer) call s_startsound(0, SFX_WPNUP)
      return
    end if
    if (am /= AM_NOAMMO) then
      if (dropped) then
        gaveammo = p_giveammo(pn, am, 1)
      else
        gaveammo = p_giveammo(pn, am, 2)
      end if
    else
      gaveammo = .false.
    end if
    if (players(pn)%weaponowned(weapon)) then
      gaveweapon = .false.
    else
      gaveweapon = .true.
      players(pn)%weaponowned(weapon) = .true.
      players(pn)%pendingweapon = weapon
    end if
    ok = gaveweapon .or. gaveammo
  end procedure p_giveweapon

  ! ---------------------------------------------------------------- 07 sec. 4.3
  module procedure p_givebody
    ok = .false.
    if (players(pn)%health >= MAXHEALTH) return
    players(pn)%health = players(pn)%health + num
    if (players(pn)%health > MAXHEALTH) players(pn)%health = MAXHEALTH
    mobjs(players(pn)%mo)%health = players(pn)%health
    ok = .true.
  end procedure p_givebody

  module procedure p_givearmor
    integer(int32) :: hits
    ok = .false.
    hits = armortype * 100
    if (players(pn)%armorpoints >= hits) return
    players(pn)%armortype = armortype
    players(pn)%armorpoints = hits
    ok = .true.
  end procedure p_givearmor

  module procedure p_givecard
    if (players(pn)%cards(card)) return
    players(pn)%bonuscount = BONUSADD
    players(pn)%cards(card) = .true.
  end procedure p_givecard

  module procedure p_givepower
    logical :: r
    ok = .true.
    associate (p => players(pn))
      select case (power)
      case (PW_INVULNERABILITY)
        p%powers(power) = INVULNTICS
      case (PW_INVISIBILITY)
        p%powers(power) = INVISTICS
        mobjs(p%mo)%flags = ior(mobjs(p%mo)%flags, MF_SHADOWED)
      case (PW_INFRARED)
        p%powers(power) = INFRATICS
      case (PW_IRONFEET)
        p%powers(power) = IRONTICS
      case (PW_STRENGTH)
        r = p_givebody(pn, 100)
        p%powers(power) = 1
      case default
        if (p%powers(power) /= 0) then
          ok = .false.
          return
        end if
        p%powers(power) = 1
      end select
    end associate
  end procedure p_givepower

  ! ---------------------------------------------------------------- 07 sec. 5
  module procedure p_touchspecialthing
    integer(int32) :: delta, sound, pn, msg, i
    logical :: r
    delta = mobjs(special)%z - mobjs(toucher)%z
    if (delta > mobjs(toucher)%height .or. delta < -8 * FRACUNIT) return
    sound = SFX_ITEMUP
    pn = mobjs(toucher)%player - 1
    if (pn < 0) return
    if (mobjs(toucher)%health <= 0) return
    msg = 0
    associate (p => players(pn))
      select case (mobjs(special)%sprite)
      ! armor
      case (SPR_ARM1)
        if (.not. p_givearmor(pn, 1)) return
        msg = TXT_PICKUP_GREEN_ARMOR
      case (SPR_ARM2)
        if (.not. p_givearmor(pn, 2)) return
        msg = TXT_PICKUP_BLUE_ARMOR
      ! bonus items
      case (SPR_BON1)
        p%health = p%health + 1
        if (p%health > 200) p%health = 200
        mobjs(p%mo)%health = p%health
        msg = TXT_PICKUP_HEALTH_BONUS
      case (SPR_BON2)
        p%armorpoints = p%armorpoints + 1
        if (p%armorpoints > 200) p%armorpoints = 200
        if (p%armortype == 0) p%armortype = 1
        msg = TXT_PICKUP_ARMOR_BONUS
      case (SPR_SOUL)
        p%health = p%health + 100
        if (p%health > 200) p%health = 200
        mobjs(p%mo)%health = p%health
        msg = TXT_PICKUP_SOULSPHERE
        sound = SFX_GETPOW
      case (SPR_MEGA)
        if (gamemode /= GM_COMMERCIAL) return
        p%health = 200
        mobjs(p%mo)%health = p%health
        r = p_givearmor(pn, 2)
        msg = TXT_PICKUP_MEGASPHERE
        sound = SFX_GETPOW
      ! keys
      case (SPR_BKEY)
        if (key(IT_BLUECARD, TXT_PICKUP_BLUE_KEYCARD)) return
      case (SPR_YKEY)
        if (key(IT_YELLOWCARD, TXT_PICKUP_YELLOW_KEYCARD)) return
      case (SPR_RKEY)
        if (key(IT_REDCARD, TXT_PICKUP_RED_KEYCARD)) return
      case (SPR_BSKU)
        if (key(IT_BLUESKULL, TXT_PICKUP_BLUE_SKULL_KEY)) return
      case (SPR_YSKU)
        if (key(IT_YELLOWSKULL, TXT_PICKUP_YELLOW_SKULL_KEY)) return
      case (SPR_RSKU)
        if (key(IT_REDSKULL, TXT_PICKUP_RED_SKULL_KEY)) return
      ! medikits, heals
      case (SPR_STIM)
        if (.not. p_givebody(pn, 10)) return
        msg = TXT_PICKUP_STIMPACK
      case (SPR_MEDI)
        if (.not. p_givebody(pn, 25)) return
        if (p%health < 25) then
          msg = TXT_PICKUP_MEDIKIT_WHEN_BADLY_HURT
        else
          msg = TXT_PICKUP_MEDIKIT
        end if
      ! power ups
      case (SPR_PINV)
        if (.not. p_givepower(pn, PW_INVULNERABILITY)) return
        msg = TXT_PICKUP_INVULNERABILITY
        sound = SFX_GETPOW
      case (SPR_PSTR)
        if (.not. p_givepower(pn, PW_STRENGTH)) return
        msg = TXT_PICKUP_BERSERK_PACK
        if (p%readyweapon /= WP_FIST) p%pendingweapon = WP_FIST
        sound = SFX_GETPOW
      case (SPR_PINS)
        if (.not. p_givepower(pn, PW_INVISIBILITY)) return
        msg = TXT_PICKUP_PARTIAL_INVISIBILITY
        sound = SFX_GETPOW
      case (SPR_SUIT)
        if (.not. p_givepower(pn, PW_IRONFEET)) return
        msg = TXT_PICKUP_RADIATION_SUIT
        sound = SFX_GETPOW
      case (SPR_PMAP)
        if (.not. p_givepower(pn, PW_ALLMAP)) return
        msg = TXT_PICKUP_COMPUTER_MAP
        sound = SFX_GETPOW
      case (SPR_PVIS)
        if (.not. p_givepower(pn, PW_INFRARED)) return
        msg = TXT_PICKUP_LIGHT_VISOR
        sound = SFX_GETPOW
      ! ammo
      case (SPR_CLIP)
        if (iand(mobjs(special)%flags, MF_DROPPED) /= 0) then
          if (.not. p_giveammo(pn, AM_CLIP, 0)) return
        else
          if (.not. p_giveammo(pn, AM_CLIP, 1)) return
        end if
        msg = TXT_PICKUP_CLIP
      case (SPR_AMMO)
        if (.not. p_giveammo(pn, AM_CLIP, 5)) return
        msg = TXT_PICKUP_BOX_OF_BULLETS
      case (SPR_ROCK)
        if (.not. p_giveammo(pn, AM_MISL, 1)) return
        msg = TXT_PICKUP_ROCKET
      case (SPR_BROK)
        if (.not. p_giveammo(pn, AM_MISL, 5)) return
        msg = TXT_PICKUP_BOX_OF_ROCKETS
      case (SPR_CELL)
        if (.not. p_giveammo(pn, AM_CELL, 1)) return
        msg = TXT_PICKUP_ENERGY_CELL
      case (SPR_CELP)
        if (.not. p_giveammo(pn, AM_CELL, 5)) return
        msg = TXT_PICKUP_CELL_PACK
      case (SPR_SHEL)
        if (.not. p_giveammo(pn, AM_SHELL, 1)) return
        msg = TXT_PICKUP_SHELLS
      case (SPR_SBOX)
        if (.not. p_giveammo(pn, AM_SHELL, 5)) return
        msg = TXT_PICKUP_BOX_OF_SHELLS
      case (SPR_BPAK)
        if (.not. p%backpack) then
          do i = 0, NUMAMMO - 1
            p%maxammo(i) = p%maxammo(i) * 2
          end do
          p%backpack = .true.
        end if
        do i = 0, NUMAMMO - 1
          r = p_giveammo(pn, i, 1)
        end do
        msg = TXT_PICKUP_BACKPACK
      ! weapons
      case (SPR_BFUG)
        if (.not. p_giveweapon(pn, WP_BFG, .false.)) return
        msg = TXT_PICKUP_BFG
        sound = SFX_WPNUP
      case (SPR_MGUN)
        if (.not. p_giveweapon(pn, WP_CHAINGUN, iand(mobjs(special)%flags, MF_DROPPED) /= 0)) return
        msg = TXT_PICKUP_CHAINGUN
        sound = SFX_WPNUP
      case (SPR_CSAW)
        if (.not. p_giveweapon(pn, WP_CHAINSAW, .false.)) return
        msg = TXT_PICKUP_CHAINSAW
        sound = SFX_WPNUP
      case (SPR_LAUN)
        if (.not. p_giveweapon(pn, WP_ROCKET_LAUNCHER, .false.)) return
        msg = TXT_PICKUP_ROCKET_LAUNCHER
        sound = SFX_WPNUP
      case (SPR_PLAS)
        if (.not. p_giveweapon(pn, WP_PLASMA_RIFLE, .false.)) return
        msg = TXT_PICKUP_PLASMA_RIFLE
        sound = SFX_WPNUP
      case (SPR_SHOT)
        if (.not. p_giveweapon(pn, WP_SHOTGUN, iand(mobjs(special)%flags, MF_DROPPED) /= 0)) return
        msg = TXT_PICKUP_SHOTGUN
        sound = SFX_WPNUP
      case (SPR_SGN2)
        if (.not. p_giveweapon(pn, WP_SUPER_SHOTGUN, iand(mobjs(special)%flags, MF_DROPPED) /= 0)) return
        msg = TXT_PICKUP_SUPER_SHOTGUN
        sound = SFX_WPNUP
      case default
        call i_error('P_SpecialThing: Unknown gettable thing')
      end select
      if (msg /= 0) p%message = get_text(msg)
      if (iand(mobjs(special)%flags, MF_COUNTS_AS_ITEM) /= 0) p%itemcount = p%itemcount + 1
      call p_removemobj(special)
      p%bonuscount = p%bonuscount + BONUSADD
    end associate
    ! version 1.2 plays itemup instead of getpow
    if (sound == SFX_GETPOW .and. gameversion <= GV_1_2) sound = SFX_ITEMUP
    if (pn == consoleplayer) call s_startsound(0, sound)
  contains
    !> keys: message only if new; in a network game the key stays (returns .true. = stop here)
    logical function key(card, txt) result(stop_)
      integer(int32), intent(in) :: card, txt
      if (.not. players(pn)%cards(card)) players(pn)%message = get_text(txt)
      call p_givecard(pn, card)
      stop_ = netgame
    end function key
  end procedure p_touchspecialthing

  ! ---------------------------------------------------------------- 07 sec. 7
  module procedure p_killmobj
    integer(int32) :: item, mo, tp, sp
    associate (t => mobjs(target))
      t%flags = iand(t%flags, not(ior(ior(MF_SHOOTABLE, MF_FLOATS), MF_CHARGING)))
      if (t%type /= MT_LOST_SOUL) t%flags = iand(t%flags, not(MF_NO_GRAVITY))
      t%flags = ior(t%flags, ior(MF_CORPSE, MF_CROSSES_LEDGES))
      t%height = sar(t%height, 2)
    end associate
    tp = mobjs(target)%player
    sp = 0
    if (source /= 0) sp = mobjs(source)%player
    if (sp /= 0) then
      if (iand(mobjs(target)%flags, MF_COUNTS_AS_KILL) /= 0) players(sp - 1)%killcount = players(sp - 1)%killcount + 1
      if (tp /= 0) players(sp - 1)%frags(tp - 1) = players(sp - 1)%frags(tp - 1) + 1
    else if (.not. netgame .and. iand(mobjs(target)%flags, MF_COUNTS_AS_KILL) /= 0) then
      players(0)%killcount = players(0)%killcount + 1
    end if
    if (tp /= 0) then
      if (source == 0) players(tp - 1)%frags(tp - 1) = players(tp - 1)%frags(tp - 1) + 1
      mobjs(target)%flags = iand(mobjs(target)%flags, not(MF_SOLID))
      players(tp - 1)%playerstate = PST_DEAD
      call p_dropweapon(tp - 1)
      if (tp - 1 == consoleplayer .and. automapactive) call am_stop()
    end if
    if (mobjs(target)%health < -mobjinfo(mobjs(target)%type)%spawnhealth .and. &
        mobjinfo(mobjs(target)%type)%xdeathstate /= 0) then
      call setstate(target, mobjinfo(mobjs(target)%type)%xdeathstate)
    else
      call setstate(target, mobjinfo(mobjs(target)%type)%deathstate)
    end if
    mobjs(target)%tics = mobjs(target)%tics - iand(p_random(), 3)
    if (mobjs(target)%tics < 1) mobjs(target)%tics = 1
    if (gameversion == GV_CHEX .or. gamemission == GAME_CHEX) return   ! 16.5.7
    select case (mobjs(target)%type)
    case (MT_SS_SOLDIER, MT_ZOMBIEMAN)
      item = MT_CLIP
    case (MT_SHOTGUN_GUY)
      item = MT_SHOTGUN_PICKUP
    case (MT_CHAINGUNNER)
      item = MT_CHAINGUN_PICKUP
    case default
      return
    end select
    mo = p_spawnmobj(mobjs(target)%x, mobjs(target)%y, ONFLOORZ, item)
    mobjs(mo)%flags = ior(mobjs(mo)%flags, MF_DROPPED)
  end procedure p_killmobj

  ! ---------------------------------------------------------------- 07 sec. 6
  module procedure p_damagemobj
    integer(int32) :: dmg, ang, thrust, pn, saved, sp, r
    logical :: push
    dmg = damage
    if (iand(mobjs(target)%flags, MF_SHOOTABLE) == 0) return
    if (mobjs(target)%health <= 0) return
    if (iand(mobjs(target)%flags, MF_CHARGING) /= 0) then
      mobjs(target)%momx = 0
      mobjs(target)%momy = 0
      mobjs(target)%momz = 0
    end if
    pn = mobjs(target)%player - 1
    if (pn >= 0 .and. gameskill == SK_BABY) dmg = sar(dmg, 1)
    ! 6.1 push
    push = inflictor /= 0 .and. iand(mobjs(target)%flags, MF_NO_CLIPPING) == 0
    if (push .and. source /= 0) then
      sp = mobjs(source)%player
      if (sp /= 0) then
        if (players(sp - 1)%readyweapon == WP_CHAINSAW) push = .false.
      end if
    end if
    if (push) then
      ang = point_to_angle(mobjs(inflictor)%x, mobjs(inflictor)%y, mobjs(target)%x, mobjs(target)%y)
      thrust = wrap32(int(dmg, int64) * int(FRACUNIT / 8, int64) * 100_int64) / mobjinfo(mobjs(target)%type)%mass
      if (dmg < 40 .and. dmg > mobjs(target)%health .and. &
          mobjs(target)%z - mobjs(inflictor)%z > 64 * FRACUNIT) then
        if (iand(p_random(), 1) /= 0) then
          ang = ang + ANG180
          thrust = wrap32(int(thrust, int64) * 4_int64)
        end if
      end if
      mobjs(target)%momx = mobjs(target)%momx + fixedmul(thrust, fcos(ang))
      mobjs(target)%momy = mobjs(target)%momy + fixedmul(thrust, fsin(ang))
    end if
    ! 6.2 player's part
    if (pn >= 0) then
      associate (p => players(pn))
        if (sectors(subsectors(mobjs(target)%subsector)%sector)%special == 11 .and. dmg >= mobjs(target)%health) &
          dmg = mobjs(target)%health - 1
        if (dmg < 1000 .and. (iand(p%cheats, CF_GODMODE) /= 0 .or. p%powers(PW_INVULNERABILITY) /= 0)) return
        if (p%armortype /= 0) then
          if (p%armortype == 1) then
            saved = dmg / 3
          else
            saved = dmg / 2
          end if
          if (p%armorpoints <= saved) then
            saved = p%armorpoints
            p%armortype = 0
          end if
          p%armorpoints = p%armorpoints - saved
          dmg = dmg - saved
        end if
        p%health = p%health - dmg
        if (p%health < 0) p%health = 0
        p%attacker = source
        p%damagecount = p%damagecount + dmg
        if (p%damagecount > 100) p%damagecount = 100
      end associate
    end if
    mobjs(target)%health = mobjs(target)%health - dmg
    if (mobjs(target)%health <= 0) then
      call p_killmobj(source, target)
      return
    end if
    ! pain: the draw is always made
    r = p_random()   ! own statement: Fortran may skip an operand of .and.
    if (r < mobjinfo(mobjs(target)%type)%painchance .and. iand(mobjs(target)%flags, MF_CHARGING) == 0) then
      mobjs(target)%flags = ior(mobjs(target)%flags, MF_JUST_HURT)
      call setstate(target, mobjinfo(mobjs(target)%type)%painstate)
    end if
    mobjs(target)%reactiontime = 0
    ! revenge
    if ((mobjs(target)%threshold == 0 .or. mobjs(target)%type == MT_ARCH_VILE) .and. source /= 0) then
      if ((source /= target .or. gameversion < GV_1_5) .and. mobjs(source)%type /= MT_ARCH_VILE) then
        mobjs(target)%target = source
        mobjs(target)%threshold = BASETHRESHOLD
        if (mobjs(target)%state == mobjinfo(mobjs(target)%type)%spawnstate .and. &
            mobjinfo(mobjs(target)%type)%seestate /= 0) &
          call setstate(target, mobjinfo(mobjs(target)%type)%seestate)
      end if
    end if
  end procedure p_damagemobj

end submodule p_inter
