  ! ===================================================== the player's tic (chapter 04 section 9)

  subroutine thrust(p, ang, move)
    integer, intent(in) :: p, ang, move
    players(p)%mo%momx = players(p)%mo%momx + fmul(move, acos32(ang))
    players(p)%mo%momy = players(p)%mo%momy + fmul(move, asin32(ang))
  end subroutine

  subroutine calc_height(p)
    integer, intent(in) :: p
    integer :: bob
    associate (pl => players(p), mo => players(p)%mo)
      pl%bob = fmul(mo%momx, mo%momx) + fmul(mo%momy, mo%momy)
      pl%bob = min(shifta(pl%bob, 2), 16*fracunit)
      if (iand(pl%cheats, cf_nomomentum) /= 0 .or. .not. onground) then
        pl%viewz = mo%z + pl%viewheight
        return
      end if
      bob = fmul(pl%bob/2, finesine(iand(409*leveltime, 8191)))
      if (pl%life == 0) then
        pl%viewheight = pl%viewheight + pl%deltaviewheight
        if (pl%viewheight > viewheight0) then
          pl%viewheight = viewheight0
          pl%deltaviewheight = 0
        end if
        if (pl%viewheight < viewheight0/2) then
          pl%viewheight = viewheight0/2
          if (pl%deltaviewheight <= 0) pl%deltaviewheight = 1
        end if
        if (pl%deltaviewheight /= 0) then
          pl%deltaviewheight = pl%deltaviewheight + fracunit/4
          if (pl%deltaviewheight == 0) pl%deltaviewheight = 1
        end if
      end if
      pl%viewz = mo%z + pl%viewheight + bob
      if (pl%viewz > mo%ceilingz - 4*fracunit) pl%viewz = mo%ceilingz - 4*fracunit
    end associate
  end subroutine

  recursive subroutine move_player(p)
    integer, intent(in) :: p
    associate (pl => players(p), mo => players(p)%mo)
      mo%angle = mo%angle + shiftl(pl%cmd%turn, 16)
      onground = mo%z <= mo%floorz
      if (pl%cmd%forward /= 0 .and. onground) call thrust(p, mo%angle, pl%cmd%forward*2048)
      if (pl%cmd%side /= 0 .and. onground) call thrust(p, mo%angle - ang90, pl%cmd%side*2048)
      if ((pl%cmd%forward /= 0 .or. pl%cmd%side /= 0) .and. mo%state == s_play) call set_state(pl%mo, s_play_run1)
    end associate
  end subroutine

  recursive subroutine death_think(p)
    integer, intent(in) :: p
    integer :: ang, delta
    logical :: look
    integer, parameter :: ang5 = int(z'038E38E3')
    call move_psprites(p)
    associate (pl => players(p))
      if (pl%viewheight > 6*fracunit) pl%viewheight = pl%viewheight - fracunit
      if (pl%viewheight < 6*fracunit) pl%viewheight = 6*fracunit
      pl%deltaviewheight = 0
      onground = pl%mo%z <= pl%mo%floorz
      call calc_height(p)
      look = associated(pl%attacker)
      if (look) look = .not. associated(pl%attacker, pl%mo)
      if (look) then
        ang = point_to_angle2(pl%mo%x, pl%mo%y, pl%attacker%x, pl%attacker%y)
        delta = ang - pl%mo%angle
        if (blt(delta, ang5) .or. bgt(delta, -ang5)) then
          pl%mo%angle = ang
          if (pl%damagecount /= 0) pl%damagecount = pl%damagecount - 1
        else if (blt(delta, ang180)) then
          pl%mo%angle = pl%mo%angle + ang5
        else
          pl%mo%angle = pl%mo%angle - ang5
        end if
      else if (pl%damagecount /= 0) then
        pl%damagecount = pl%damagecount - 1
      end if
      if (iand(pl%cmd%buttons, 2) /= 0) pl%life = 2
    end associate
  end subroutine

  recursive subroutine player_think(p)
    integer, intent(in) :: p
    integer :: w
    associate (pl => players(p))
      if (iand(pl%cheats, cf_noclip) /= 0) then
        pl%mo%flags = ior(pl%mo%flags, mf_no_clipping)
      else
        pl%mo%flags = iand(pl%mo%flags, not(mf_no_clipping))
      end if
      if (iand(pl%mo%flags, mf_just_attacked) /= 0) then
        pl%cmd%turn = 0
        pl%cmd%forward = 100
        pl%cmd%side = 0
        pl%mo%flags = iand(pl%mo%flags, not(mf_just_attacked))
      end if
      if (pl%life == 1) then
        call death_think(p)
        return
      end if
      if (pl%mo%reactiontime /= 0) then
        pl%mo%reactiontime = pl%mo%reactiontime - 1
      else
        call move_player(p)
      end if
      call calc_height(p)
      if (sectors(pl%mo%sec)%special /= 0) call player_in_special_sector(p)
      if (iand(pl%cmd%buttons, 128) /= 0) pl%cmd%buttons = 0
      if (iand(pl%cmd%buttons, 4) /= 0) then
        w = iand(shiftr(pl%cmd%buttons, 3), 7)
        if (w == wp_fist .and. pl%owned(wp_chainsaw) .and. &
            .not. (pl%ready == wp_chainsaw .and. pl%powers(pw_strength) /= 0)) w = wp_chainsaw
        if (isdoom2() .and. w == wp_shotgun .and. pl%owned(wp_supershotgun) .and. pl%ready /= wp_supershotgun) w = wp_supershotgun
        if (pl%owned(w) .and. w /= pl%ready) then
          if ((w /= wp_plasma .and. w /= wp_bfg) .or. edition /= ed_shareware) pl%pending = w
        end if
      end if
      if (iand(pl%cmd%buttons, 2) /= 0) then
        if (.not. pl%usedown) then
          call use_lines(p)
          pl%usedown = .true.
        end if
      else
        pl%usedown = .false.
      end if
      call move_psprites(p)
      if (pl%powers(pw_strength) /= 0) pl%powers(pw_strength) = pl%powers(pw_strength) + 1
      if (pl%powers(pw_invuln) /= 0) pl%powers(pw_invuln) = pl%powers(pw_invuln) - 1
      if (pl%powers(pw_invis) /= 0) then
        pl%powers(pw_invis) = pl%powers(pw_invis) - 1
        if (pl%powers(pw_invis) == 0) pl%mo%flags = iand(pl%mo%flags, not(mf_shadowed))
      end if
      if (pl%powers(pw_infrared) /= 0) pl%powers(pw_infrared) = pl%powers(pw_infrared) - 1
      if (pl%powers(pw_ironfeet) /= 0) pl%powers(pw_ironfeet) = pl%powers(pw_ironfeet) - 1
      if (pl%damagecount /= 0) pl%damagecount = pl%damagecount - 1
      if (pl%bonuscount /= 0) pl%bonuscount = pl%bonuscount - 1
      if (pl%powers(pw_invuln) /= 0) then
        pl%fixedcolormap = merge(32, 0, showing(pl%powers(pw_invuln)))
      else if (pl%powers(pw_infrared) /= 0) then
        pl%fixedcolormap = merge(1, 0, showing(pl%powers(pw_infrared)))
      else
        pl%fixedcolormap = 0
      end if
    end associate
  end subroutine

  ! A power near its end blinks
  pure logical function showing(n)
    integer, intent(in) :: n
    showing = n > 4*32 .or. iand(n, 8) /= 0
  end function
