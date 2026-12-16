! Weapons (chapter 07 §1-§3, VARIANT §3).
  pure integer function perdraw(w)                         ! paint per shot
    integer, intent(in) :: w
    integer, parameter :: t(0:8) = [0, 2, 12, 2, 20, 2, 0, 1, 24]
    perdraw = t(w)
  end function perdraw
  logical function hasweapon(p, w)                         ! can be chosen
    integer, intent(in) :: p, w
    hasweapon = pl(p)%own(w)
    if (w == 6 .and. pl(p)%meter < 100) hasweapon = .false.
  end function hasweapon
  logical function enough(p)
    integer, intent(in) :: p
    if (pl(p)%ready == 6) then
      enough = pl(p)%meter >= 100
    else
      enough = pl(p)%ammo(0) >= perdraw(pl(p)%ready)
    end if
  end function enough
  integer function afterstorm(p)                           ! VARIANT §3.3
    integer, intent(in) :: p
    associate (q => pl(p))
      if (q%own(5) .and. edition /= ED_SHAREWARE) then; afterstorm = 5
      else if (q%own(8) .and. edition == ED_DOOM2) then; afterstorm = 8
      else if (q%own(3)) then; afterstorm = 3
      else if (q%own(2)) then; afterstorm = 2
      else if (q%own(1)) then; afterstorm = 1
      else if (q%own(7)) then; afterstorm = 7
      else if (q%own(4)) then; afterstorm = 4
      else; afterstorm = 0
      end if
    end associate
  end function afterstorm
  recursive subroutine setpsprite(p, i, s0)
    integer, intent(in) :: p, i, s0
    integer :: s, n
    s = s0; n = 0
    associate (w => pl(p)%ps(i))
      do
        if (s == 0) then; w%state = 0; return; end if
        w%state = s; w%tics = st_tics(s)
        if (st_m1(s) /= 0) then; w%sx = shiftl(st_m1(s), 16); w%sy = shiftl(st_m2(s), 16); end if
        if (st_action(s) /= 0) then
          call weaponaction(st_action(s), p, i)
          if (w%state == 0) return
        end if
        if (w%tics /= 0) return
        s = st_next(w%state); n = n + 1
        if (n > 1000000) call fatal('P_SetPsprite: endless chain of states')
      end do
    end associate
  end subroutine setpsprite
  recursive subroutine bringup(p)
    integer, intent(in) :: p
    integer :: s
    associate (q => pl(p))
      if (q%pend == 10) q%pend = q%ready
      if (q%pend == 7) call snd_mo(q%mo, SFX_sawup)
      s = wp_up(q%pend); q%pend = 10; q%ps(0)%sy = 128*FU
      call setpsprite(p, 0, s)
    end associate
  end subroutine bringup
  recursive subroutine movepsprites(p)
    integer, intent(in) :: p
    integer :: i
    associate (q => pl(p))
      do i = 0, 1
        if (q%ps(i)%state /= 0 .and. q%ps(i)%tics /= -1) then
          q%ps(i)%tics = q%ps(i)%tics - 1
          if (q%ps(i)%tics == 0) call setpsprite(p, i, st_next(q%ps(i)%state))
        end if
      end do
      q%ps(1)%sx = q%ps(0)%sx; q%ps(1)%sy = q%ps(0)%sy
    end associate
  end subroutine movepsprites
  recursive subroutine fireweapon(p)
    integer, intent(in) :: p
    if (.not. enough(p)) return
    call setstate(pl(p)%mo, S_player_attack_1)
    call setpsprite(p, 0, wp_atk(pl(p)%ready))
    call noisealert(pl(p)%mo)
  end subroutine fireweapon
  recursive subroutine weaponready(p, i)
    integer, intent(in) :: p, i
    integer :: a
    associate (q => pl(p), w => pl(p)%ps(i))
      if (mo(q%mo)%state == S_player_attack_1 .or. mo(q%mo)%state == S_player_attack_1 + 1) call setstate(q%mo, S_player)
      if (q%ready == 7 .and. w%state == S_chainsaw_ready) call snd_mo(q%mo, SFX_sawidl)
      if (q%ready == 6 .and. q%meter < 100 .and. q%pend == 10) q%pend = afterstorm(p)
      if (q%pend /= 10 .or. q%health == 0) then
        call setpsprite(p, 0, wp_down(q%ready)); return
      end if
      if (iand(q%cmd%btn, 1) /= 0) then
        if (q%attdown == 0 .or. (q%ready /= 4 .and. q%ready /= 6)) then
          if (enough(p)) then
            q%attdown = 1; call fireweapon(p); return
          end if
          if (q%attdown == 0) then; q%attdown = 1; call snd_mo(q%mo, SFX_noway); end if
        end if
      else
        q%attdown = 0
      end if
      a = iand(128*leveltime, 8191)
      w%sx = FU + fmul(q%bob, sintab(a + 2048))
      a = iand(a, 4095); w%sy = 32*FU + fmul(q%bob, sintab(a))
    end associate
  end subroutine weaponready
  recursive subroutine weaponrefire(p)
    integer, intent(in) :: p
    associate (q => pl(p))
      if (iand(q%cmd%btn, 1) /= 0 .and. q%pend == 10 .and. q%health /= 0 .and. enough(p)) then
        q%refire = q%refire + 1; call fireweapon(p)
      else
        q%refire = 0
      end if
    end associate
  end subroutine weaponrefire
  subroutine usepaint(p)
    integer, intent(in) :: p
    pl(p)%ammo(0) = max(0, pl(p)%ammo(0) - perdraw(pl(p)%ready))
  end subroutine usepaint
  recursive subroutine aimbullet(m)
    integer, intent(in) :: m
    integer :: a
    a = mo(m)%angle; bulletslope = aim(m, a, 1024*FU)
    if (linetarget == 0) then
      a = a + int(z'04000000'); bulletslope = aim(m, a, 1024*FU)
      if (linetarget == 0) then; a = a - int(z'08000000'); bulletslope = aim(m, a, 1024*FU); end if
    end if
  end subroutine aimbullet
  recursive subroutine gunshot(m, accurate, kind)
    integer, intent(in) :: m, kind
    logical, intent(in) :: accurate
    integer :: d, a
    d = 5*(mod(p_rnd(), 3) + 1); a = mo(m)%angle
    if (.not. accurate) a = a + spread(18)
    call lineattack(m, a, 2048*FU, bulletslope, d, kind)
  end subroutine gunshot
  recursive subroutine weaponaction(a, p, i)
    integer, intent(in) :: a, p, i
    integer :: m, d, an, sl, k, e
    associate (q => pl(p), w => pl(p)%ps(i))
      m = q%mo
      select case (a)
      case (A_weapon_ready); call weaponready(p, i)
      case (A_raise_weapon)
        w%sy = w%sy - 6*FU; if (w%sy > 32*FU) return
        w%sy = 32*FU; call setpsprite(p, 0, wp_ready(q%ready))
      case (A_lower_weapon)
        w%sy = w%sy + 6*FU; if (w%sy < 128*FU) return
        if (q%life == 1) then; w%sy = 128*FU; return; end if
        if (q%health == 0) then; call setpsprite(p, 0, 0); return; end if
        q%ready = merge(q%pend, q%ready, q%pend /= 10); call bringup(p)
      case (A_refire); call weaponrefire(p)
      case (A_check_reload)                                ! nothing happens (VARIANT §3.2)
      case (A_gun_flash); call setstate(m, S_player_attack_1 + 1); call setpsprite(p, 1, wp_flash(q%ready))
      case (A_light_off); q%extralight = 0
      case (A_light_1); q%extralight = 1
      case (A_light_2); q%extralight = 2
      case (A_punch)
        d = shiftl(mod(p_rnd(), 10) + 1, 1); if (q%power(1) /= 0) d = d*10
        an = mo(m)%angle + spread(18); sl = aim(m, an, 64*FU)
        call blowsplat(p, 24)
        call lineattack(m, an, 64*FU, sl, d, 0)
        if (linetarget /= 0) then
          call snd_mo(m, SFX_punch); mo(m)%angle = pt2ang(mo(m)%x, mo(m)%y, mo(linetarget)%x, mo(linetarget)%y)
        end if
      case (A_saw)
        if (.not. enough(p)) return
        call usepaint(p)
        d = 2*(mod(p_rnd(), 10) + 1)
        an = mo(m)%angle + spread(18); sl = aim(m, an, 64*FU + 1)
        call blowsplat(p, 48)
        call lineattack(m, an, 64*FU + 1, sl, d, 0)
        if (linetarget == 0) then; call snd_mo(m, SFX_sawful); return; end if
        call snd_mo(m, SFX_sawhit)
        an = pt2ang(mo(m)%x, mo(m)%y, mo(linetarget)%x, mo(linetarget)%y)
        d = an - mo(m)%angle
        if (ugt(d, ANG180)) then
          if (ult(d, int(z'FCCCCCCD'))) then; mo(m)%angle = an + int(z'030C30C3'); else; mo(m)%angle = mo(m)%angle - int(z'03333333'); end if
        else
          if (ugt(d, int(z'03333333'))) then; mo(m)%angle = an - int(z'030C30C3'); else; mo(m)%angle = mo(m)%angle + int(z'03333333'); end if
        end if
        mo(m)%flags = ior(mo(m)%flags, MF_just_attacked)
      case (A_fire_pistol)
        call snd_mo(m, SFX_pistol); call setstate(m, S_player_attack_1 + 1); call usepaint(p)
        call setpsprite(p, 1, wp_flash(q%ready)); call aimbullet(m); call gunshot(m, q%refire == 0, 1)
      case (A_fire_shotgun)
        call snd_mo(m, SFX_shotgn); call setstate(m, S_player_attack_1 + 1); call usepaint(p)
        call setpsprite(p, 1, wp_flash(q%ready)); call aimbullet(m)
        do k = 1, 7; call gunshot(m, .false., 2); end do
      case (A_fire_super_shotgun)
        call snd_mo(m, SFX_dshtgn); call setstate(m, S_player_attack_1 + 1); call usepaint(p)
        call setpsprite(p, 1, wp_flash(q%ready)); call aimbullet(m)
        do k = 1, 20
          d = 5*(mod(p_rnd(), 3) + 1); an = mo(m)%angle + spread(19); sl = bulletslope + spread(5)
          call lineattack(m, an, 2048*FU, sl, d, 2)
        end do
      case (A_fire_chaingun)
        if (.not. enough(p)) return                        ! VARIANT §3.1: no draw, no sound, no splat
        call snd_mo(m, SFX_pistol); call setstate(m, S_player_attack_1 + 1); call usepaint(p)
        e = w%state - S_chaingun_fire_1
        call setpsprite(p, 1, wp_flash(q%ready) + e); call aimbullet(m); call gunshot(m, q%refire == 0, 1)
      case (A_open_super_shotgun); call snd_mo(m, SFX_dbopn)
      case (A_load_super_shotgun); call snd_mo(m, SFX_dbload)
      case (A_close_super_shotgun); call snd_mo(m, SFX_dbcls); call weaponrefire(p)
      case (A_fire_rocket); call usepaint(p); call playermissile(m, MT_rocket)
      case (A_fire_plasma)
        call usepaint(p); call setpsprite(p, 1, wp_flash(q%ready) + iand(p_rnd(), 1)); call playermissile(m, MT_plasma_shot)
      case (A_BFG_charge_sound); call snd_mo(m, SFX_bfg)
      case (A_fire_BFG)
        q%meter = 0; q%points = 0
        call playermissile(m, MT_BFG_shot); q%pend = afterstorm(p)
      end select
    end associate
  end subroutine weaponaction
  recursive subroutine bfgrays(m)
    integer, intent(in) :: m
    integer :: i, an, src, r, n, d, j, t
    src = mo(m)%target
    do i = 0, 39
      an = mo(m)%angle - ANG90/2 + ANG90/40*i
      r = aim(src, an, 1024*FU)
      if (linetarget == 0) cycle
      t = linetarget
      n = spawnmobj(mo(t)%x, mo(t)%y, mo(t)%z + shifta(mo(t)%height, 2), MT_BFG_hit); mo(n)%pcol = 1
      d = 0
      do j = 1, 15; d = d + iand(p_rnd(), 7) + 1; end do
      call splat(mo(t)%x, mo(t)%y, 96, 1, -1)
      stormdmg = .true.
      call damage(t, src, src, d)
      stormdmg = .false.
    end do
  end subroutine bfgrays
