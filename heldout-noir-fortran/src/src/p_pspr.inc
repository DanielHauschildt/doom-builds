  ! ===================================================== weapon pictures (chapter 07)

  recursive subroutine set_psprite(p, pos, st0)
    integer, intent(in) :: p, pos, st0
    integer :: st, guard
    st = st0
    guard = 0
    associate (pl => players(p))
      do
        if (st == 0) then
          pl%psp_state(pos) = 0
          return
        end if
        pl%psp_state(pos) = st
        pl%psp_tics(pos) = st_tics(st)
        if (st_misc1(st) /= 0) then
          pl%psp_x(pos) = shiftl(st_misc1(st), 16)
          pl%psp_y(pos) = shiftl(st_misc2(st), 16)
        end if
        if (st_action(st) /= 0) then
          call psp_action(p, pos, st_action(st))
          if (pl%psp_state(pos) == 0) return
        end if
        st = st_next(pl%psp_state(pos))
        if (pl%psp_tics(pos) /= 0) return
        guard = guard + 1
        if (guard > 1000000) call fatal('endless chain of weapon states without duration')
      end do
    end associate
  end subroutine

  recursive subroutine bring_up_weapon(p)
    integer, intent(in) :: p
    integer :: w
    associate (pl => players(p))
      if (pl%pending == wp_nochange) pl%pending = pl%ready
      if (pl%pending == wp_chainsaw) call s_start_mobj(pl%mo, sfx_sawup)
      w = pl%pending
      pl%pending = wp_nochange
      pl%psp_y(0) = 128*fracunit
      call set_psprite(p, 0, wi_up(w))
    end associate
  end subroutine

  recursive logical function check_ammo(p) result(ok)
    integer, intent(in) :: p
    integer :: need, am
    associate (pl => players(p))
      am = wi_ammo(pl%ready)
      need = 1
      if (pl%ready == wp_bfg) need = 40
      if (pl%ready == wp_supershotgun) need = 2
      ok = .true.
      if (am < 0 .or. am > 3) return
      if (pl%ammo(am) >= need) return
      ok = .false.
      if (pl%owned(wp_plasma) .and. pl%ammo(am_cell) > 0 .and. edition /= ed_shareware) then
        pl%pending = wp_plasma
      else if (pl%owned(wp_supershotgun) .and. pl%ammo(am_shell) > 2 .and. isdoom2()) then
        pl%pending = wp_supershotgun
      else if (pl%owned(wp_chaingun) .and. pl%ammo(am_clip) > 0) then
        pl%pending = wp_chaingun
      else if (pl%owned(wp_shotgun) .and. pl%ammo(am_shell) > 0) then
        pl%pending = wp_shotgun
      else if (pl%ammo(am_clip) > 0) then
        pl%pending = wp_pistol
      else if (pl%owned(wp_chainsaw)) then
        pl%pending = wp_chainsaw
      else if (pl%owned(wp_missile) .and. pl%ammo(am_misl) > 0) then
        pl%pending = wp_missile
      else if (pl%owned(wp_bfg) .and. pl%ammo(am_cell) > 40 .and. edition /= ed_shareware) then
        pl%pending = wp_bfg
      else
        pl%pending = wp_fist
      end if
      call set_psprite(p, 0, wi_down(pl%ready))
    end associate
  end function

  recursive subroutine fire_weapon(p)
    integer, intent(in) :: p
    if (.not. check_ammo(p)) return
    call set_state(players(p)%mo, s_play_atk1)
    call set_psprite(p, 0, wi_atk(players(p)%ready))
    call noise_alert(players(p)%mo, players(p)%mo)
  end subroutine

  recursive subroutine weapon_ready(p)
    integer, intent(in) :: p
    integer :: ang
    associate (pl => players(p))
      if (pl%mo%state == s_play_atk1 .or. pl%mo%state == s_play_atk2) call set_state(pl%mo, s_play)
      if (pl%ready == wp_chainsaw .and. pl%psp_state(0) == s_saw) call s_start_mobj(pl%mo, sfx_sawidl)
      if (pl%pending /= wp_nochange .or. pl%health == 0) then
        call set_psprite(p, 0, wi_down(pl%ready))
        return
      end if
      if (iand(pl%cmd%buttons, 1) /= 0) then
        if (.not. pl%attackdown .or. (pl%ready /= wp_missile .and. pl%ready /= wp_bfg)) then
          pl%attackdown = .true.
          call fire_weapon(p)
          return
        end if
      else
        pl%attackdown = .false.
      end if
      ang = iand(128*leveltime, 8191)
      pl%psp_x(0) = fracunit + fmul(pl%bob, finecos(ang))
      ang = iand(ang, 4095)
      pl%psp_y(0) = 32*fracunit + fmul(pl%bob, finesine(ang))
    end associate
  end subroutine

  recursive subroutine refire(p)
    integer, intent(in) :: p
    logical :: dummy
    associate (pl => players(p))
      if (iand(pl%cmd%buttons, 1) /= 0 .and. pl%pending == wp_nochange .and. pl%health /= 0) then
        pl%refire = pl%refire + 1
        call fire_weapon(p)
      else
        pl%refire = 0
        dummy = check_ammo(p)
      end if
    end associate
  end subroutine

  subroutine use_ammo(p, n)
    integer, intent(in) :: p, n
    integer :: am
    am = wi_ammo(players(p)%ready)
    if (am >= 0 .and. am <= 3) players(p)%ammo(am) = players(p)%ammo(am) - n
  end subroutine

  subroutine aim_bullets(mo)
    type(mobj), pointer, intent(in) :: mo
    integer :: an
    an = mo%angle
    bulletslope = aim_line_attack(mo, an, 16*64*fracunit)
    if (associated(linetarget)) return
    an = an + shiftl(1, 26)
    bulletslope = aim_line_attack(mo, an, 16*64*fracunit)
    if (associated(linetarget)) return
    an = an - shiftl(2, 26)
    bulletslope = aim_line_attack(mo, an, 16*64*fracunit)
  end subroutine

  recursive subroutine gun_shot(mo, accurate)
    type(mobj), pointer, intent(in) :: mo
    logical, intent(in) :: accurate
    integer :: damage, ang
    damage = 5*(mod(p_random(), 3) + 1)
    ang = mo%angle
    if (.not. accurate) ang = ang + shiftl(p_subrandom(), 18)
    call line_attack(mo, ang, missilerange, bulletslope, damage)
  end subroutine

  recursive subroutine psp_action(p, pos, a)
    integer, intent(in) :: p, pos, a
    type(mobj), pointer :: mo
    integer :: damage, ang, slope, i, d
    logical :: dummy
    mo => players(p)%mo
    associate (pl => players(p))
      select case (a)
      case (a_light_off); pl%extralight = 0
      case (a_light_1); pl%extralight = 1
      case (a_light_2); pl%extralight = 2
      case (a_weapon_ready); call weapon_ready(p)
      case (a_lower_weapon)
        pl%psp_y(pos) = pl%psp_y(pos) + 6*fracunit
        if (pl%psp_y(pos) < 128*fracunit) return
        if (pl%life == 1) then
          pl%psp_y(pos) = 128*fracunit
          return
        end if
        if (pl%health == 0) then
          call set_psprite(p, 0, 0)
          return
        end if
        pl%ready = pl%pending
        call bring_up_weapon(p)
      case (a_raise_weapon)
        pl%psp_y(pos) = pl%psp_y(pos) - 6*fracunit
        if (pl%psp_y(pos) > 32*fracunit) return
        pl%psp_y(pos) = 32*fracunit
        call set_psprite(p, 0, wi_ready(pl%ready))
      case (a_refire); call refire(p)
      case (a_check_reload); dummy = check_ammo(p)
      case (a_open_super_shotgun); call s_start_mobj(mo, sfx_dbopn)
      case (a_load_super_shotgun); call s_start_mobj(mo, sfx_dbload)
      case (a_close_super_shotgun)
        call s_start_mobj(mo, sfx_dbcls)
        call refire(p)
      case (a_gun_flash)
        call set_state(mo, s_play_atk2)
        call set_psprite(p, 1, wi_flash(pl%ready))
      case (a_punch)
        damage = (mod(p_random(), 10) + 1)*2
        if (pl%powers(pw_strength) /= 0) damage = damage*10
        ang = mo%angle + shiftl(p_subrandom(), 18)
        slope = aim_line_attack(mo, ang, meleerange)
        call line_attack(mo, ang, meleerange, slope, damage)
        if (associated(linetarget)) then
          call s_start_mobj(mo, sfx_punch)
          mo%angle = point_to_angle2(mo%x, mo%y, linetarget%x, linetarget%y)
        end if
      case (a_saw)
        damage = (mod(p_random(), 10) + 1)*2
        ang = mo%angle + shiftl(p_subrandom(), 18)
        slope = aim_line_attack(mo, ang, meleerange + 1)
        call line_attack(mo, ang, meleerange + 1, slope, damage)
        if (.not. associated(linetarget)) then
          call s_start_mobj(mo, sfx_sawful)
          return
        end if
        call s_start_mobj(mo, sfx_sawhit)
        ang = point_to_angle2(mo%x, mo%y, linetarget%x, linetarget%y)
        d = ang - mo%angle
        if (bgt(d, ang180)) then
          if (blt(d, -(ang90/20))) then
            mo%angle = ang + ang90/21
          else
            mo%angle = mo%angle - ang90/20
          end if
        else
          if (bgt(d, ang90/20)) then
            mo%angle = ang - ang90/21
          else
            mo%angle = mo%angle + ang90/20
          end if
        end if
        mo%flags = ior(mo%flags, mf_just_attacked)
      case (a_fire_pistol)
        call s_start_mobj(mo, sfx_pistol)
        call set_state(mo, s_play_atk2)
        call use_ammo(p, 1)
        call set_psprite(p, 1, wi_flash(pl%ready))
        call aim_bullets(mo)
        call gun_shot(mo, pl%refire == 0)
      case (a_fire_shotgun)
        call s_start_mobj(mo, sfx_shotgn)
        call set_state(mo, s_play_atk2)
        call use_ammo(p, 1)
        call set_psprite(p, 1, wi_flash(pl%ready))
        call aim_bullets(mo)
        do i = 1, 7
          call gun_shot(mo, .false.)
        end do
      case (a_fire_super_shotgun)
        call s_start_mobj(mo, sfx_dshtgn)
        call set_state(mo, s_play_atk2)
        call use_ammo(p, 2)
        call set_psprite(p, 1, wi_flash(pl%ready))
        call aim_bullets(mo)
        do i = 1, 20
          damage = 5*(mod(p_random(), 3) + 1)
          ang = mo%angle + shiftl(p_subrandom(), 19)
          slope = bulletslope + shiftl(p_subrandom(), 5)
          call line_attack(mo, ang, missilerange, slope, damage)
        end do
      case (a_fire_chaingun)
        call s_start_mobj(mo, sfx_pistol)
        if (wi_ammo(pl%ready) <= 3) then
          if (pl%ammo(wi_ammo(pl%ready)) == 0) return
        end if
        call set_state(mo, s_play_atk2)
        call use_ammo(p, 1)
        call set_psprite(p, 1, wi_flash(pl%ready) + pl%psp_state(pos) - s_chain1)
        call aim_bullets(mo)
        call gun_shot(mo, pl%refire == 0)
      case (a_fire_rocket)
        call use_ammo(p, 1)
        call spawn_player_missile(mo, mt_rocket)
      case (a_fire_plasma)
        call use_ammo(p, 1)
        call set_psprite(p, 1, wi_flash(pl%ready) + iand(p_random(), 1))
        call spawn_player_missile(mo, mt_plasma_shot)
      case (a_bfg_charge_sound); call s_start_mobj(mo, sfx_bfg)
      case (a_fire_bfg)
        call use_ammo(p, 40)
        call spawn_player_missile(mo, mt_bfg_shot)
      end select
    end associate
  end subroutine

  subroutine setup_psprites(p)
    integer, intent(in) :: p
    players(p)%psp_state = 0
    players(p)%pending = players(p)%ready
    call bring_up_weapon(p)
  end subroutine

  recursive subroutine move_psprites(p)
    integer, intent(in) :: p
    integer :: i
    associate (pl => players(p))
      do i = 0, 1
        if (pl%psp_state(i) /= 0) then
          if (pl%psp_tics(i) /= -1) then
            pl%psp_tics(i) = pl%psp_tics(i) - 1
            if (pl%psp_tics(i) == 0) call set_psprite(p, i, st_next(pl%psp_state(i)))
          end if
        end if
      end do
      pl%psp_x(1) = pl%psp_x(0)
      pl%psp_y(1) = pl%psp_y(0)
    end associate
  end subroutine
