  ! ===== p_user: player movement (chapter 04) =====
  subroutine P_Thrust(mo, angle, move)
    type(mobj_t), target :: mo
    integer, intent(in) :: angle, move
    integer :: a
    a = shiftr(angle, 19)
    mo%momx = mo%momx + FixedMul(move, finecos(a))
    mo%momy = mo%momy + FixedMul(move, finesine(a))
  end subroutine

  subroutine P_CalcHeight(pn)
    integer, intent(in) :: pn
    type(player_t), pointer :: p
    type(mobj_t), pointer :: mo
    integer :: angle, bob
    p => players(pn); mo => p%mo
    p%bob = FixedMul(mo%momx, mo%momx) + FixedMul(mo%momy, mo%momy)
    p%bob = shifta(p%bob, 2)
    if (p%bob > int(z'100000')) p%bob = int(z'100000')
    if (iand(p%cheats, CF_NOMOMENTUM) /= 0 .or. .not. onground) then
      p%viewz = mo%z + p%viewheight
      return
    end if
    angle = iand(409*leveltime, 8191)
    bob = FixedMul(p%bob/2, finesine(angle))
    if (p%playerstate == PST_LIVE) then
      p%viewheight = p%viewheight + p%deltaviewheight
      if (p%viewheight > VIEWHEIGHT) then
        p%viewheight = VIEWHEIGHT; p%deltaviewheight = 0
      end if
      if (p%viewheight < VIEWHEIGHT/2) then
        p%viewheight = VIEWHEIGHT/2
        if (p%deltaviewheight <= 0) p%deltaviewheight = 1
      end if
      if (p%deltaviewheight /= 0) then
        p%deltaviewheight = p%deltaviewheight + FRACUNIT/4
        if (p%deltaviewheight == 0) p%deltaviewheight = 1
      end if
    end if
    p%viewz = mo%z + p%viewheight + bob
    if (p%viewz > mo%ceilingz - 4*FRACUNIT) p%viewz = mo%ceilingz - 4*FRACUNIT
  end subroutine

  subroutine P_MovePlayer(pn)
    integer, intent(in) :: pn
    type(player_t), pointer :: p
    p => players(pn)
    p%mo%angle = p%mo%angle + shiftl(p%cmd%angleturn, 16)
    onground = p%mo%z <= p%mo%floorz
    if (p%cmd%forwardmove /= 0 .and. onground) call P_Thrust(p%mo, p%mo%angle, p%cmd%forwardmove*2048)
    if (p%cmd%sidemove /= 0 .and. onground) call P_Thrust(p%mo, p%mo%angle - ANG90, p%cmd%sidemove*2048)
    if ((p%cmd%forwardmove /= 0 .or. p%cmd%sidemove /= 0) .and. p%mo%state == S_PLAY) call P_SetState(p%mo, S_PLAY_RUN1)
  end subroutine

  subroutine P_DeathThink(pn)
    integer, intent(in) :: pn
    integer, parameter :: ANG5 = ANG90/18
    type(player_t), pointer :: p
    type(mobj_t), pointer :: mo
    integer :: angle, delta
    logical :: turn
    p => players(pn)
    call P_MovePsprites(pn)
    if (p%viewheight > 6*FRACUNIT) p%viewheight = p%viewheight - FRACUNIT
    if (p%viewheight < 6*FRACUNIT) p%viewheight = 6*FRACUNIT
    p%deltaviewheight = 0
    mo => p%mo
    onground = mo%z <= mo%floorz
    call P_CalcHeight(pn)
    turn = .false.
    if (associated(p%attacker)) turn = .not. associated(p%attacker, mo)
    if (turn) then
      angle = PointToAngle2(mo%x, mo%y, p%attacker%x, p%attacker%y)
      delta = angle - mo%angle
      if (blt(delta, ANG5) .or. bgt(delta, -ANG5)) then
        mo%angle = angle
        if (p%damagecount /= 0) p%damagecount = p%damagecount - 1
      else if (blt(delta, ANG180)) then
        mo%angle = mo%angle + ANG5
      else
        mo%angle = mo%angle - ANG5
      end if
    else if (p%damagecount /= 0) then
      p%damagecount = p%damagecount - 1
    end if
    if (iand(p%cmd%buttons, BT_USE) /= 0) p%playerstate = PST_REBORN
  end subroutine

  subroutine P_PlayerThink(pn)
    integer, intent(in) :: pn
    type(player_t), pointer :: p
    integer :: nw
    p => players(pn)
    if (iand(p%cheats, CF_NOCLIP) /= 0) then
      p%mo%flags = ior(p%mo%flags, MF_NOCLIP)
    else
      p%mo%flags = iand(p%mo%flags, not(MF_NOCLIP))
    end if
    if (iand(p%mo%flags, MF_JUSTATTACKED) /= 0) then
      p%cmd%angleturn = 0
      p%cmd%forwardmove = 100
      p%cmd%sidemove = 0
      p%mo%flags = iand(p%mo%flags, not(MF_JUSTATTACKED))
    end if
    if (p%playerstate == PST_DEAD) then
      call P_DeathThink(pn)
      return
    end if
    if (p%mo%reactiontime /= 0) then
      p%mo%reactiontime = p%mo%reactiontime - 1
    else
      call P_MovePlayer(pn)
    end if
    call P_CalcHeight(pn)
    if (sectors(mo_sector(p%mo))%special /= 0) call P_PlayerInSpecialSector(pn)
    if (iand(p%cmd%buttons, BT_SPECIAL) /= 0) p%cmd%buttons = 0
    if (iand(p%cmd%buttons, BT_CHANGE) /= 0) then
      nw = shifta(iand(p%cmd%buttons, BT_WEAPONMASK), 3)
      if (nw == wp_fist .and. p%weaponowned(wp_chainsaw) .and. &
          .not. (p%readyweapon == wp_chainsaw .and. p%powers(pw_strength) /= 0)) nw = wp_chainsaw
      if (gamemode == commercial .and. nw == wp_shotgun .and. p%weaponowned(wp_supershotgun) .and. &
          p%readyweapon /= wp_supershotgun) nw = wp_supershotgun
      if (p%weaponowned(nw) .and. nw /= p%readyweapon) then
        if ((nw /= wp_plasma .and. nw /= wp_bfg) .or. gamemode /= shareware) p%pendingweapon = nw
      end if
    end if
    if (iand(p%cmd%buttons, BT_USE) /= 0) then
      if (.not. p%usedown) then
        call P_UseLines(pn)
        p%usedown = .true.
      end if
    else
      p%usedown = .false.
    end if
    call P_MovePsprites(pn)
    if (p%powers(pw_strength) /= 0) p%powers(pw_strength) = p%powers(pw_strength) + 1
    if (p%powers(pw_invulnerability) /= 0) p%powers(pw_invulnerability) = p%powers(pw_invulnerability) - 1
    if (p%powers(pw_invisibility) /= 0) then
      p%powers(pw_invisibility) = p%powers(pw_invisibility) - 1
      if (p%powers(pw_invisibility) == 0) p%mo%flags = iand(p%mo%flags, not(MF_SHADOW))
    end if
    if (p%powers(pw_infrared) /= 0) p%powers(pw_infrared) = p%powers(pw_infrared) - 1
    if (p%powers(pw_ironfeet) /= 0) p%powers(pw_ironfeet) = p%powers(pw_ironfeet) - 1
    if (p%damagecount /= 0) p%damagecount = p%damagecount - 1
    if (p%bonuscount /= 0) p%bonuscount = p%bonuscount - 1
    if (p%powers(pw_invulnerability) /= 0) then
      p%fixedcolormap = merge(32, 0, p%powers(pw_invulnerability) > 128 .or. iand(p%powers(pw_invulnerability), 8) /= 0)
    else if (p%powers(pw_infrared) /= 0) then
      p%fixedcolormap = merge(1, 0, p%powers(pw_infrared) > 128 .or. iand(p%powers(pw_infrared), 8) /= 0)
    else
      p%fixedcolormap = 0
    end if
  end subroutine
