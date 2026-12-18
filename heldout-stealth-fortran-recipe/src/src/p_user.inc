! ---- chapter 04 §9: the player ----

  subroutine P_Thrust(p, angle, move)
    integer, intent(in) :: p, angle, move
    integer :: a, mo
    mo = players(p)%mo
    a = ishft(angle, -ANGLETOFINESHIFT)
    mobjs(mo)%momx = mobjs(mo)%momx + fixmul(move, finecosine(a))
    mobjs(mo)%momy = mobjs(mo)%momy + fixmul(move, finesine(a))
  end subroutine

  subroutine P_CalcHeight(p)
    integer, intent(in) :: p
    integer :: mo, angle, bob
    mo = players(p)%mo
    players(p)%bob = fixmul(mobjs(mo)%momx, mobjs(mo)%momx) + fixmul(mobjs(mo)%momy, mobjs(mo)%momy)
    players(p)%bob = shifta(players(p)%bob, 2)
    if (players(p)%bob > 16 * FRACUNIT) players(p)%bob = 16 * FRACUNIT
    if (iand(players(p)%cheats, CF_NOMOMENTUM) /= 0 .or. .not. onground) then
      players(p)%viewz = mobjs(mo)%z + players(p)%viewheight
      return
    end if
    angle = iand(409 * leveltime, 8191)
    bob = fixmul(players(p)%bob / 2, finesine(angle))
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
    players(p)%viewz = mobjs(mo)%z + players(p)%viewheight + bob
    if (players(p)%viewz > mobjs(mo)%ceilingz - 4 * FRACUNIT) players(p)%viewz = mobjs(mo)%ceilingz - 4 * FRACUNIT
  end subroutine

  subroutine P_MovePlayer(p)
    integer, intent(in) :: p
    integer :: mo
    mo = players(p)%mo
    mobjs(mo)%angle = mobjs(mo)%angle + ishft(players(p)%cmd%angleturn, 16)
    onground = mobjs(mo)%z <= mobjs(mo)%floorz
    if (players(p)%cmd%forwardmove /= 0 .and. onground) &
         call P_Thrust(p, mobjs(mo)%angle, players(p)%cmd%forwardmove * 2048)
    if (players(p)%cmd%sidemove /= 0 .and. onground) &
         call P_Thrust(p, mobjs(mo)%angle - ANG90, players(p)%cmd%sidemove * 2048)
    if ((players(p)%cmd%forwardmove /= 0 .or. players(p)%cmd%sidemove /= 0) .and. mobjs(mo)%state == S_PLAYER) &
         call set_state_void(mo, S_PLAYER_CHASE_1)
  end subroutine

  subroutine P_DeathThink(p)
    integer, intent(in) :: p
    integer :: mo, angle, delta, att
    integer, parameter :: ANG5 = 59652323
    call P_MovePsprites(p)
    mo = players(p)%mo
    if (players(p)%viewheight > 6 * FRACUNIT) players(p)%viewheight = players(p)%viewheight - FRACUNIT
    if (players(p)%viewheight < 6 * FRACUNIT) players(p)%viewheight = 6 * FRACUNIT
    players(p)%deltaviewheight = 0
    onground = mobjs(mo)%z <= mobjs(mo)%floorz
    call P_CalcHeight(p)
    att = players(p)%attacker
    if (att /= 0 .and. att /= mo) then
      angle = R_PointToAngle2(mobjs(mo)%x, mobjs(mo)%y, mobjs(att)%x, mobjs(att)%y)
      delta = angle - mobjs(mo)%angle
      if (ult(delta, ANG5) .or. ugt(delta, -ANG5)) then
        mobjs(mo)%angle = angle
        if (players(p)%damagecount /= 0) players(p)%damagecount = players(p)%damagecount - 1
      else if (ult(delta, ANG180)) then
        mobjs(mo)%angle = mobjs(mo)%angle + ANG5
      else
        mobjs(mo)%angle = mobjs(mo)%angle - ANG5
      end if
    else if (players(p)%damagecount /= 0) then
      players(p)%damagecount = players(p)%damagecount - 1
    end if
    if (iand(players(p)%cmd%buttons, 2) /= 0) players(p)%playerstate = PST_REBORN
  end subroutine

  subroutine P_PlayerThink(p)
    integer, intent(in) :: p
    integer :: mo, nw
    mo = players(p)%mo
    if (iand(players(p)%cheats, CF_NOCLIP) /= 0) then
      mobjs(mo)%flags = ior(mobjs(mo)%flags, MF_NO_CLIPPING)
    else
      mobjs(mo)%flags = iand(mobjs(mo)%flags, not(MF_NO_CLIPPING))
    end if
    if (iand(mobjs(mo)%flags, MF_JUST_ATTACKED) /= 0) then
      players(p)%cmd%angleturn = 0
      players(p)%cmd%forwardmove = 100
      players(p)%cmd%sidemove = 0
      mobjs(mo)%flags = iand(mobjs(mo)%flags, not(MF_JUST_ATTACKED))
    end if
    if (players(p)%playerstate == PST_DEAD) then
      call P_DeathThink(p)
      return
    end if
    if (mobjs(mo)%reactiontime /= 0) then
      mobjs(mo)%reactiontime = mobjs(mo)%reactiontime - 1
    else
      call P_MovePlayer(p)
    end if
    call P_CalcHeight(p)
    if (sectors(mobjs(mo)%sector)%special /= 0) call P_PlayerInSpecialSector(p)
    if (iand(players(p)%cmd%buttons, 128) /= 0) players(p)%cmd%buttons = 0
    if (iand(players(p)%cmd%buttons, 4) /= 0) then
      nw = ishft(iand(players(p)%cmd%buttons, 56), -3)
      associate (pl => players(p))
        if (nw == WP_FIST .and. pl%weaponowned(WP_CHAINSAW) .and. &
             .not. (pl%readyweapon == WP_CHAINSAW .and. pl%powers(PW_STRENGTH) /= 0)) nw = WP_CHAINSAW
        if (gamemode == GM_COMMERCIAL .and. nw == WP_SHOTGUN .and. pl%weaponowned(WP_SUPERSHOTGUN) .and. &
             pl%readyweapon /= WP_SUPERSHOTGUN) nw = WP_SUPERSHOTGUN
        if (pl%weaponowned(nw) .and. nw /= pl%readyweapon) then
          if ((nw /= WP_PLASMA .and. nw /= WP_BFG) .or. gamemode /= GM_SHAREWARE) pl%pendingweapon = nw
        end if
      end associate
    end if
    if (iand(players(p)%cmd%buttons, 2) /= 0) then
      if (.not. players(p)%usedown) then
        call P_UseLines(p)
        players(p)%usedown = .true.
      end if
    else
      players(p)%usedown = .false.
    end if
    call P_MovePsprites(p)
    associate (pl => players(p))
      if (pl%powers(PW_STRENGTH) /= 0) pl%powers(PW_STRENGTH) = pl%powers(PW_STRENGTH) + 1
      if (pl%powers(PW_INVULNERABILITY) /= 0) pl%powers(PW_INVULNERABILITY) = pl%powers(PW_INVULNERABILITY) - 1
      if (pl%powers(PW_INVISIBILITY) /= 0) then
        pl%powers(PW_INVISIBILITY) = pl%powers(PW_INVISIBILITY) - 1
        if (pl%powers(PW_INVISIBILITY) == 0) mobjs(pl%mo)%flags = iand(mobjs(pl%mo)%flags, not(MF_SHADOWED))
      end if
      if (pl%powers(PW_INFRARED) /= 0) pl%powers(PW_INFRARED) = pl%powers(PW_INFRARED) - 1
      if (pl%powers(PW_IRONFEET) /= 0) pl%powers(PW_IRONFEET) = pl%powers(PW_IRONFEET) - 1
      if (pl%damagecount /= 0) pl%damagecount = pl%damagecount - 1
      if (pl%bonuscount /= 0) pl%bonuscount = pl%bonuscount - 1
      if (pl%powers(PW_INVULNERABILITY) /= 0) then
        if (pl%powers(PW_INVULNERABILITY) > 128 .or. iand(pl%powers(PW_INVULNERABILITY), 8) /= 0) then
          pl%fixedcolormap = 32
        else
          pl%fixedcolormap = 0
        end if
      else if (pl%powers(PW_INFRARED) /= 0) then
        if (pl%powers(PW_INFRARED) > 128 .or. iand(pl%powers(PW_INFRARED), 8) /= 0) then
          pl%fixedcolormap = 1
        else
          pl%fixedcolormap = 0
        end if
      else
        pl%fixedcolormap = 0
      end if
    end associate
  end subroutine

  ! ---- chapter 04 §1.1: one tic of a level ----
  subroutine P_Ticker()
    integer :: i
    if (paused) return
    if (.not. netgame .and. menuactive .and. .not. demoplayback .and. players(consoleplayer)%viewz /= 1) return
    do i = 0, 3
      if (playeringame(i)) call P_PlayerThink(i)
    end do
    call P_RunThinkers()
    call P_UpdateSpecials()
    call P_RespawnSpecials()
    leveltime = leveltime + 1
  end subroutine
