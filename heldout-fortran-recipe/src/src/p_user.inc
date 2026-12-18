  ! ---------------------------------------------------------------- the player (chapter 04 section 9)
  subroutine thrust(p, angle, move)
    integer, intent(in) :: p
    integer(int32), intent(in) :: angle, move
    integer :: an, m
    an = fineidx(angle)
    m = players(p)%mo
    mo(m)%momx = mo(m)%momx + fmul(move, finecosine(an))
    mo(m)%momy = mo(m)%momy + fmul(move, finesine(an))
  end subroutine

  subroutine calc_height(p)
    integer, intent(in) :: p
    integer :: m, angle
    integer(int32) :: bob
    m = players(p)%mo
    players(p)%bob = fmul(mo(m)%momx, mo(m)%momx) + fmul(mo(m)%momy, mo(m)%momy)
    players(p)%bob = shifta(players(p)%bob, 2)
    if (players(p)%bob > 16*FRACUNIT) players(p)%bob = 16*FRACUNIT
    if (iand(players(p)%cheats, CF_NOMOMENTUM) /= 0 .or. .not. onground) then
      players(p)%viewz = mo(m)%z + players(p)%viewheight
      return
    end if
    angle = iand(409 * leveltime, FINEMASK)
    bob = fmul(players(p)%bob / 2, finesine(angle))
    if (players(p)%playerstate == PST_LIVE) then
      players(p)%viewheight = players(p)%viewheight + players(p)%deltaviewheight
      if (players(p)%viewheight > VIEWHEIGHT) then
        players(p)%viewheight = VIEWHEIGHT
        players(p)%deltaviewheight = 0
      end if
      if (players(p)%viewheight < VIEWHEIGHT / 2) then
        players(p)%viewheight = VIEWHEIGHT / 2
        if (players(p)%deltaviewheight <= 0) players(p)%deltaviewheight = 1
      end if
      if (players(p)%deltaviewheight /= 0) then
        players(p)%deltaviewheight = players(p)%deltaviewheight + FRACUNIT / 4
        if (players(p)%deltaviewheight == 0) players(p)%deltaviewheight = 1
      end if
    end if
    players(p)%viewz = mo(m)%z + players(p)%viewheight + bob
    if (players(p)%viewz > mo(m)%ceilingz - 4*FRACUNIT) players(p)%viewz = mo(m)%ceilingz - 4*FRACUNIT
  end subroutine

  subroutine move_player(p)
    integer, intent(in) :: p
    integer :: m
    m = players(p)%mo
    mo(m)%angle = mo(m)%angle + shiftl(players(p)%cmd%angleturn, 16)
    onground = (mo(m)%z <= mo(m)%floorz)
    if (players(p)%cmd%forwardmove /= 0 .and. onground) &
      call thrust(p, mo(m)%angle, players(p)%cmd%forwardmove * 2048)
    if (players(p)%cmd%sidemove /= 0 .and. onground) &
      call thrust(p, mo(m)%angle - ANG90, players(p)%cmd%sidemove * 2048)
    if ((players(p)%cmd%forwardmove /= 0 .or. players(p)%cmd%sidemove /= 0) .and. mo(m)%state == S_PLAYER) &
      call set_mobj_state_s(m, S_PLAYER_CHASE_1)
  end subroutine

  subroutine death_think(p)
    integer, intent(in) :: p
    integer :: m, at
    integer(int32) :: angle, delta
    integer(int32), parameter :: ANG5 = int(z'038E38E3', int32)
    call move_psprites(p)
    if (players(p)%viewheight > 6*FRACUNIT) players(p)%viewheight = players(p)%viewheight - FRACUNIT
    if (players(p)%viewheight < 6*FRACUNIT) players(p)%viewheight = 6*FRACUNIT
    players(p)%deltaviewheight = 0
    m = players(p)%mo
    onground = (mo(m)%z <= mo(m)%floorz)
    call calc_height(p)
    at = players(p)%attacker
    if (at /= 0 .and. at /= m) then
      angle = point_to_angle2(mo(m)%x, mo(m)%y, mo(at)%x, mo(at)%y)
      delta = angle - mo(m)%angle
      if (ult(delta, ANG5) .or. ugt(delta, -ANG5)) then
        mo(m)%angle = angle
        if (players(p)%damagecount /= 0) players(p)%damagecount = players(p)%damagecount - 1
      else if (ult(delta, ANG180)) then
        mo(m)%angle = mo(m)%angle + ANG5
      else
        mo(m)%angle = mo(m)%angle - ANG5
      end if
    else if (players(p)%damagecount /= 0) then
      players(p)%damagecount = players(p)%damagecount - 1
    end if
    if (iand(players(p)%cmd%buttons, BT_USE) /= 0) players(p)%playerstate = PST_REBORN
  end subroutine

  subroutine player_in_special_sector(p)
    integer, intent(in) :: p
    integer :: sec, m
    m = players(p)%mo
    sec = mobj_sector(m)
    if (mo(m)%z /= sectors(sec)%floorheight) return
    select case (sectors(sec)%special)
    case (5)
      if (players(p)%powers(PW_IRONFEET) == 0) then
        if (iand(leveltime, 31) == 0) call damage_mobj(m, 0, 0, 10)
      end if
    case (7)
      if (players(p)%powers(PW_IRONFEET) == 0) then
        if (iand(leveltime, 31) == 0) call damage_mobj(m, 0, 0, 5)
      end if
    case (16, 4)
      if (players(p)%powers(PW_IRONFEET) == 0) then
        if (iand(leveltime, 31) == 0) call damage_mobj(m, 0, 0, 20)
      else if (p_random() < 5) then
        if (iand(leveltime, 31) == 0) call damage_mobj(m, 0, 0, 20)
      end if
    case (9)
      players(p)%secretcount = players(p)%secretcount + 1
      sectors(sec)%special = 0
    case (11)
      players(p)%cheats = iand(players(p)%cheats, not(CF_GODMODE))
      if (iand(leveltime, 31) == 0) call damage_mobj(m, 0, 0, 20)
      if (players(p)%health <= 10) call exit_level()
    case default
      call fatal('P_PlayerInSpecialSector: unknown special ' // itoa(sectors(sec)%special))
    end select
  end subroutine

  subroutine player_think(p)
    integer, intent(in) :: p
    integer :: m, newweapon
    m = players(p)%mo
    if (iand(players(p)%cheats, CF_NOCLIP) /= 0) then
      mo(m)%flags = ior(mo(m)%flags, MF_NO_CLIPPING)
    else
      mo(m)%flags = iand(mo(m)%flags, not(MF_NO_CLIPPING))
    end if
    if (iand(mo(m)%flags, MF_JUST_ATTACKED) /= 0) then
      players(p)%cmd%angleturn = 0
      players(p)%cmd%forwardmove = 100
      players(p)%cmd%sidemove = 0
      mo(m)%flags = iand(mo(m)%flags, not(MF_JUST_ATTACKED))
    end if
    if (players(p)%playerstate == PST_DEAD) then
      call death_think(p)
      return
    end if
    if (mo(m)%reactiontime /= 0) then
      mo(m)%reactiontime = mo(m)%reactiontime - 1
    else
      call move_player(p)
    end if
    call calc_height(p)
    if (sectors(mobj_sector(m))%special /= 0) call player_in_special_sector(p)
    if (iand(players(p)%cmd%buttons, BT_SPECIAL) /= 0) players(p)%cmd%buttons = 0
    if (iand(players(p)%cmd%buttons, BT_CHANGE) /= 0) then
      newweapon = shiftr(iand(players(p)%cmd%buttons, BT_WEAPONMASK), BT_WEAPONSHIFT)
      if (newweapon == WP_FIST .and. players(p)%weaponowned(WP_CHAINSAW) .and. &
          .not. (players(p)%readyweapon == WP_CHAINSAW .and. players(p)%powers(PW_STRENGTH) /= 0)) &
        newweapon = WP_CHAINSAW
      if (gamemode == ED_COMMERCIAL .and. newweapon == WP_SHOTGUN .and. players(p)%weaponowned(WP_SUPERSHOTGUN) &
          .and. players(p)%readyweapon /= WP_SUPERSHOTGUN) newweapon = WP_SUPERSHOTGUN
      if (players(p)%weaponowned(newweapon) .and. newweapon /= players(p)%readyweapon) then
        if ((newweapon /= WP_PLASMA .and. newweapon /= WP_BFG) .or. gamemode /= ED_SHAREWARE) &
          players(p)%pendingweapon = newweapon
      end if
    end if
    if (iand(players(p)%cmd%buttons, BT_USE) /= 0) then
      if (.not. players(p)%usedown) then
        call use_lines(p)
        players(p)%usedown = .true.
      end if
    else
      players(p)%usedown = .false.
    end if
    call move_psprites(p)
    if (players(p)%powers(PW_STRENGTH) /= 0) players(p)%powers(PW_STRENGTH) = players(p)%powers(PW_STRENGTH) + 1
    if (players(p)%powers(PW_INVULN) /= 0) players(p)%powers(PW_INVULN) = players(p)%powers(PW_INVULN) - 1
    if (players(p)%powers(PW_INVIS) /= 0) then
      players(p)%powers(PW_INVIS) = players(p)%powers(PW_INVIS) - 1
      if (players(p)%powers(PW_INVIS) == 0) mo(m)%flags = iand(mo(m)%flags, not(MF_SHADOWED))
    end if
    if (players(p)%powers(PW_INFRARED) /= 0) players(p)%powers(PW_INFRARED) = players(p)%powers(PW_INFRARED) - 1
    if (players(p)%powers(PW_IRONFEET) /= 0) players(p)%powers(PW_IRONFEET) = players(p)%powers(PW_IRONFEET) - 1
    if (players(p)%damagecount /= 0) players(p)%damagecount = players(p)%damagecount - 1
    if (players(p)%bonuscount /= 0) players(p)%bonuscount = players(p)%bonuscount - 1
    if (players(p)%powers(PW_INVULN) /= 0) then
      if (players(p)%powers(PW_INVULN) > 128 .or. iand(players(p)%powers(PW_INVULN), 8) /= 0) then
        players(p)%fixedcolormap = 32
      else
        players(p)%fixedcolormap = 0
      end if
    else if (players(p)%powers(PW_INFRARED) /= 0) then
      if (players(p)%powers(PW_INFRARED) > 128 .or. iand(players(p)%powers(PW_INFRARED), 8) /= 0) then
        players(p)%fixedcolormap = 1
      else
        players(p)%fixedcolormap = 0
      end if
    else
      players(p)%fixedcolormap = 0
    end if
  end subroutine
