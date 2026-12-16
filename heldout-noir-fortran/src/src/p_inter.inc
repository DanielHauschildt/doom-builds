  ! ===================================================== items, damage, death (chapter 07)

  logical function give_ammo(p, ammo, num0) result(ok)
    integer, intent(in) :: p, ammo, num0        ! num0: loads, 0 for half a load
    integer, parameter :: clip(0:3) = [10, 4, 20, 1]
    integer :: num, old
    ok = .false.
    if (ammo == am_noammo) return
    if (ammo < 0 .or. ammo > 3) call fatal('P_GiveAmmo: bad type ' // itoa(ammo))
    associate (pl => players(p))
      if (pl%ammo(ammo) == pl%maxammo(ammo)) return
      if (num0 /= 0) then
        num = num0 * clip(ammo)
      else
        num = clip(ammo) / 2
      end if
      if (gameskill == 0 .or. gameskill == 4) num = num * 2
      old = pl%ammo(ammo)
      pl%ammo(ammo) = min(old + num, pl%maxammo(ammo))
      ok = .true.
      if (old /= 0) return
      select case (ammo)
      case (am_clip)
        if (pl%ready == wp_fist) pl%pending = merge(wp_chaingun, wp_pistol, pl%owned(wp_chaingun))
      case (am_shell)
        if ((pl%ready == wp_fist .or. pl%ready == wp_pistol) .and. pl%owned(wp_shotgun)) pl%pending = wp_shotgun
      case (am_cell)
        if ((pl%ready == wp_fist .or. pl%ready == wp_pistol) .and. pl%owned(wp_plasma)) pl%pending = wp_plasma
      case (am_misl)
        if (pl%ready == wp_fist .and. pl%owned(wp_missile)) pl%pending = wp_missile
      end select
    end associate
  end function

  logical function give_weapon(p, w, dropped) result(ok)
    integer, intent(in) :: p, w
    logical, intent(in) :: dropped
    logical :: gaveammo, gaveweapon
    associate (pl => players(p))
      if (netgame .and. deathmatch /= 2 .and. .not. dropped) then
        ok = .false.
        if (pl%owned(w)) return
        pl%bonuscount = pl%bonuscount + 6
        pl%owned(w) = .true.
        gaveammo = give_ammo(p, wi_ammo(w), merge(5, 2, deathmatch /= 0))
        pl%pending = w
        if (p == consoleplayer) call s_start_none(sfx_wpnup)
        return
      end if
      gaveammo = .false.
      if (wi_ammo(w) /= am_noammo) gaveammo = give_ammo(p, wi_ammo(w), merge(1, 2, dropped))
      gaveweapon = .not. pl%owned(w)
      if (gaveweapon) then
        pl%owned(w) = .true.
        pl%pending = w
      end if
      ok = gaveammo .or. gaveweapon
    end associate
  end function

  logical function give_body(p, num) result(ok)
    integer, intent(in) :: p, num
    ok = .false.
    if (players(p)%health >= 100) return
    players(p)%health = min(100, players(p)%health + num)
    players(p)%mo%health = players(p)%health
    ok = .true.
  end function

  logical function give_armor(p, class) result(ok)
    integer, intent(in) :: p, class
    ok = .false.
    if (players(p)%armorpoints >= class*100) return
    players(p)%armortype = class
    players(p)%armorpoints = class*100
    ok = .true.
  end function

  logical function give_power(p, power) result(ok)
    integer, intent(in) :: p, power
    logical :: dummy
    ok = .true.
    select case (power)
    case (pw_invuln); players(p)%powers(power) = 30*35
    case (pw_invis)
      players(p)%powers(power) = 60*35
      players(p)%mo%flags = ior(players(p)%mo%flags, mf_shadowed)
    case (pw_infrared); players(p)%powers(power) = 120*35
    case (pw_ironfeet); players(p)%powers(power) = 60*35
    case (pw_strength)
      dummy = give_body(p, 100)
      players(p)%powers(power) = 1
    case default
      if (players(p)%powers(power) /= 0) then
        ok = .false.
      else
        players(p)%powers(power) = 1
      end if
    end select
  end function

  recursive subroutine touch_special_thing(special, toucher)
    type(mobj), pointer, intent(in) :: special, toucher
    integer :: delta, p, snd, i
    logical :: dropped, dummy
    delta = special%z - toucher%z
    if (delta > toucher%height .or. delta < -8*fracunit) return
    if (toucher%health <= 0) return
    p = toucher%player
    if (p < 0) return
    snd = sfx_itemup
    dropped = iand(special%flags, mf_dropped) /= 0
    associate (pl => players(p))
      select case (special%sprite)
      case (spr_arm1)
        if (.not. give_armor(p, 1)) return
        call set_message(p, txt('pickup green armor'))
      case (spr_arm2)
        if (.not. give_armor(p, 2)) return
        call set_message(p, txt('pickup blue armor'))
      case (spr_bon1)
        pl%health = min(200, pl%health + 1)
        pl%mo%health = pl%health
        call set_message(p, txt('pickup health bonus'))
      case (spr_bon2)
        pl%armorpoints = min(200, pl%armorpoints + 1)
        if (pl%armortype == 0) pl%armortype = 1
        call set_message(p, txt('pickup armor bonus'))
      case (spr_soul)
        pl%health = min(200, pl%health + 100)
        pl%mo%health = pl%health
        call set_message(p, txt('pickup soulsphere'))
        snd = sfx_getpow
      case (spr_mega)
        if (.not. isdoom2()) return
        pl%health = 200
        pl%mo%health = pl%health
        dummy = give_armor(p, 2)
        call set_message(p, txt('pickup megasphere'))
        snd = sfx_getpow
      case (spr_bkey); if (.not. key(0, 'pickup blue keycard')) return
      case (spr_ykey); if (.not. key(1, 'pickup yellow keycard')) return
      case (spr_rkey); if (.not. key(2, 'pickup red keycard')) return
      case (spr_bsku); if (.not. key(3, 'pickup blue skull key')) return
      case (spr_ysku); if (.not. key(4, 'pickup yellow skull key')) return
      case (spr_rsku); if (.not. key(5, 'pickup red skull key')) return
      case (spr_stim)
        if (.not. give_body(p, 10)) return
        call set_message(p, txt('pickup stimpack'))
      case (spr_medi)
        if (.not. give_body(p, 25)) return
        if (pl%health < 25) then
          call set_message(p, txt('pickup medikit when badly hurt'))
        else
          call set_message(p, txt('pickup medikit'))
        end if
      case (spr_pinv)
        if (.not. give_power(p, pw_invuln)) return
        call set_message(p, txt('pickup invulnerability'))
        snd = sfx_getpow
      case (spr_pstr)
        if (.not. give_power(p, pw_strength)) return
        call set_message(p, txt('pickup berserk pack'))
        if (pl%ready /= wp_fist) pl%pending = wp_fist
        snd = sfx_getpow
      case (spr_pins)
        if (.not. give_power(p, pw_invis)) return
        call set_message(p, txt('pickup partial invisibility'))
        snd = sfx_getpow
      case (spr_suit)
        if (.not. give_power(p, pw_ironfeet)) return
        call set_message(p, txt('pickup radiation suit'))
        snd = sfx_getpow
      case (spr_pmap)
        if (.not. give_power(p, pw_allmap)) return
        call set_message(p, txt('pickup computer map'))
        snd = sfx_getpow
      case (spr_pvis)
        if (.not. give_power(p, pw_infrared)) return
        call set_message(p, txt('pickup light visor'))
        snd = sfx_getpow
      case (spr_clip)
        if (.not. give_ammo(p, am_clip, merge(0, 1, dropped))) return
        call set_message(p, txt('pickup clip'))
      case (spr_ammo)
        if (.not. give_ammo(p, am_clip, 5)) return
        call set_message(p, txt('pickup box of bullets'))
      case (spr_rock)
        if (.not. give_ammo(p, am_misl, 1)) return
        call set_message(p, txt('pickup rocket'))
      case (spr_brok)
        if (.not. give_ammo(p, am_misl, 5)) return
        call set_message(p, txt('pickup box of rockets'))
      case (spr_cell)
        if (.not. give_ammo(p, am_cell, 1)) return
        call set_message(p, txt('pickup energy cell'))
      case (spr_celp)
        if (.not. give_ammo(p, am_cell, 5)) return
        call set_message(p, txt('pickup cell pack'))
      case (spr_shel)
        if (.not. give_ammo(p, am_shell, 1)) return
        call set_message(p, txt('pickup shells'))
      case (spr_sbox)
        if (.not. give_ammo(p, am_shell, 5)) return
        call set_message(p, txt('pickup box of shells'))
      case (spr_bpak)
        if (.not. pl%backpack) then
          pl%maxammo = pl%maxammo * 2
          pl%backpack = .true.
        end if
        do i = 0, 3
          dummy = give_ammo(p, i, 1)
        end do
        call set_message(p, txt('pickup backpack'))
      case (spr_bfug)
        if (.not. give_weapon(p, wp_bfg, .false.)) return
        call set_message(p, txt('pickup BFG')); snd = sfx_wpnup
      case (spr_mgun)
        if (.not. give_weapon(p, wp_chaingun, dropped)) return
        call set_message(p, txt('pickup chaingun')); snd = sfx_wpnup
      case (spr_csaw)
        if (.not. give_weapon(p, wp_chainsaw, .false.)) return
        call set_message(p, txt('pickup chainsaw')); snd = sfx_wpnup
      case (spr_laun)
        if (.not. give_weapon(p, wp_missile, .false.)) return
        call set_message(p, txt('pickup rocket launcher')); snd = sfx_wpnup
      case (spr_plas)
        if (.not. give_weapon(p, wp_plasma, .false.)) return
        call set_message(p, txt('pickup plasma rifle')); snd = sfx_wpnup
      case (spr_shot)
        if (.not. give_weapon(p, wp_shotgun, dropped)) return
        call set_message(p, txt('pickup shotgun')); snd = sfx_wpnup
      case (spr_sgn2)
        if (.not. give_weapon(p, wp_supershotgun, dropped)) return
        call set_message(p, txt('pickup super shotgun')); snd = sfx_wpnup
      case default
        call fatal('P_SpecialThing: Unknown gettable thing')
      end select
      if (iand(special%flags, mf_counts_as_item) /= 0) pl%items = pl%items + 1
      call remove_mobj(special)
      pl%bonuscount = pl%bonuscount + 6
      if (p == consoleplayer) call s_start_none(snd)
    end associate
  contains
    logical function key(k, t)
      integer, intent(in) :: k
      character(len=*), intent(in) :: t
      if (.not. players(p)%cards(k)) then
        call set_message(p, txt(t))
        players(p)%bonuscount = 6
        players(p)%cards(k) = .true.
      end if
      key = .not. netgame
    end function
  end subroutine

  recursive subroutine kill_mobj(source, target)
    type(mobj), pointer, intent(in) :: source, target
    type(mobj), pointer :: m
    integer :: p, sp, item
    target%flags = iand(target%flags, not(ior(ior(mf_shootable, mf_floats), mf_charging)))
    if (target%typ /= mt_lost_soul) target%flags = iand(target%flags, not(mf_no_gravity))
    target%flags = ior(target%flags, ior(mf_corpse, mf_crosses_ledges))
    target%height = shifta(target%height, 2)
    p = target%player
    sp = -1
    if (associated(source)) sp = source%player
    if (sp >= 0) then
      if (iand(target%flags, mf_counts_as_kill) /= 0) players(sp)%kills = players(sp)%kills + 1
      if (p >= 0) players(sp)%frags(p) = players(sp)%frags(p) + 1
    else if (.not. netgame .and. iand(target%flags, mf_counts_as_kill) /= 0) then
      players(0)%kills = players(0)%kills + 1
    end if
    if (p >= 0) then
      if (.not. associated(source)) players(p)%frags(p) = players(p)%frags(p) + 1
      target%flags = iand(target%flags, not(mf_solid))
      players(p)%life = 1
      call set_psprite(p, 0, wi_down(players(p)%ready))
      if (p == consoleplayer .and. automapactive .and. associated(on_close_automap)) call on_close_automap()
    end if
    if (target%health < -mi_spawnhealth(target%typ) .and. mi_xdeathstate(target%typ) /= 0) then
      call set_state(target, mi_xdeathstate(target%typ))
    else
      call set_state(target, mi_deathstate(target%typ))
    end if
    target%tics = max(1, target%tics - iand(p_random(), 3))
    if (version == v_chex) return
    select case (target%typ)
    case (mt_zombieman, mt_ss_soldier); item = mt_clip
    case (mt_shotgun_guy); item = mt_shotgun_pickup
    case (mt_chaingunner); item = mt_chaingun_pickup
    case default; return
    end select
    m => spawn_mobj(target%x, target%y, onfloorz, item)
    m%flags = ior(m%flags, mf_dropped)
  end subroutine

  recursive subroutine damage_mobj(target, inflictor0, source0, damage0)
    type(mobj), pointer, intent(in) :: target, inflictor0, source0
    integer, intent(in) :: damage0
    type(mobj), pointer :: inflictor, source
    integer :: damage, p, ang, thrust, saved, draw
    logical :: push
    inflictor => inflictor0; source => source0
    damage = damage0
    if (iand(target%flags, mf_shootable) == 0) return
    if (target%health <= 0) return
    if (iand(target%flags, mf_charging) /= 0) then
      target%momx = 0; target%momy = 0; target%momz = 0
    end if
    p = target%player
    if (p >= 0 .and. gameskill == 0) damage = shifta(damage, 1)
    push = associated(inflictor) .and. iand(target%flags, mf_no_clipping) == 0
    if (push .and. associated(source)) then
      if (source%player >= 0) push = players(source%player)%ready /= wp_chainsaw
    end if
    if (push) then
      ang = point_to_angle2(inflictor%x, inflictor%y, target%x, target%y)
      thrust = damage*shifta(fracunit, 3)*100 / mi_mass(target%typ)
      if (damage < 40 .and. damage > target%health) then
        if (target%z - inflictor%z > 64*fracunit) then
          if (iand(p_random(), 1) /= 0) then
            ang = ang + ang180
            thrust = thrust*4
          end if
        end if
      end if
      target%momx = target%momx + fmul(thrust, acos32(ang))
      target%momy = target%momy + fmul(thrust, asin32(ang))
    end if
    if (p >= 0) then
      associate (pl => players(p))
        if (sectors(target%sec)%special == 11 .and. damage >= target%health) damage = target%health - 1
        if (damage < 1000 .and. (iand(pl%cheats, cf_godmode) /= 0 .or. pl%powers(pw_invuln) /= 0)) return
        if (pl%armortype /= 0) then
          saved = merge(damage/3, damage/2, pl%armortype == 1)
          if (pl%armorpoints <= saved) then
            saved = pl%armorpoints
            pl%armortype = 0
          end if
          pl%armorpoints = pl%armorpoints - saved
          damage = damage - saved
        end if
        pl%health = max(0, pl%health - damage)
        pl%attacker => source
        pl%damagecount = min(100, pl%damagecount + damage)
      end associate
    end if
    target%health = target%health - damage
    if (target%health <= 0) then
      call kill_mobj(source, target)
      return
    end if
    draw = p_random()
    if (draw < mi_painchance(target%typ) .and. iand(target%flags, mf_charging) == 0) then
      target%flags = ior(target%flags, mf_just_hurt)
      call set_state(target, mi_painstate(target%typ))
    end if
    target%reactiontime = 0
    if ((target%threshold == 0 .or. target%typ == mt_arch_vile) .and. associated(source)) then
      if (.not. associated(source, target) .and. source%typ /= mt_arch_vile) then
        target%target => source
        target%threshold = 100
        if (target%state == mi_spawnstate(target%typ) .and. mi_seestate(target%typ) /= 0) &
          call set_state(target, mi_seestate(target%typ))
      end if
    end if
  end subroutine
