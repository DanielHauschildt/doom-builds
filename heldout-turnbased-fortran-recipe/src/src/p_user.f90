! Chapter 04 sec. 9: the player's tic (9.2), walking (9.3), eye height and bob (9.4), choosing a weapon (9.5),
! dead (9.6), powers and flashes (9.7), extra bodies (9.8).
! Every procedure here is declared in m_play.f90 (see the comment there for the spec section).
submodule (m_play) p_user
  implicit none

  integer(int32), parameter :: MAXBOB = 16 * FRACUNIT
  integer(int32), parameter :: ANG5 = int(z'038E38E3', int32)
  integer(int32), parameter :: INVERSECOLORMAP = 32

contains

  module procedure p_thrust
    integer(int32) :: mo
    mo = players(pn)%mo
    mobjs(mo)%momx = mobjs(mo)%momx + fixedmul(move, fcos(angle))
    mobjs(mo)%momy = mobjs(mo)%momy + fixedmul(move, fsin(angle))
  end procedure p_thrust

  !> 04 sec. 9.3
  subroutine p_moveplayer(pn)
    integer(int32), intent(in) :: pn
    integer(int32) :: mo
    logical :: ok
    mo = players(pn)%mo
    associate (cmd => players(pn)%cmd)
      mobjs(mo)%angle = mobjs(mo)%angle + shiftl(cmd%angleturn, 16)
      onground = mobjs(mo)%z <= mobjs(mo)%floorz
      if (cmd%forwardmove /= 0 .and. onground) call p_thrust(pn, mobjs(mo)%angle, cmd%forwardmove * 2048)
      if (cmd%sidemove /= 0 .and. onground) call p_thrust(pn, mobjs(mo)%angle - ANG90, cmd%sidemove * 2048)
      if ((cmd%forwardmove /= 0 .or. cmd%sidemove /= 0) .and. mobjs(mo)%state == S_PLAYER) &
        ok = p_setmobjstate(mo, S_PLAYER_CHASE_1)
    end associate
  end subroutine p_moveplayer

  module procedure p_calcheight
    integer(int32) :: mo, angle, bob
    mo = players(pn)%mo
    associate (p => players(pn), m => mobjs(players(pn)%mo))
      p%bob = fixedmul(m%momx, m%momx) + fixedmul(m%momy, m%momy)
      p%bob = shifta(p%bob, 2)
      if (p%bob > MAXBOB) p%bob = MAXBOB
      if (iand(p%cheats, CF_NOMOMENTUM) /= 0 .or. .not. onground) then
        p%viewz = m%z + p%viewheight
        return
      end if
      angle = iand(409 * leveltime, FINEMASK)
      bob = fixedmul(p%bob / 2, finesine(angle))
      if (p%playerstate == PST_LIVE) then
        p%viewheight = p%viewheight + p%deltaviewheight
        if (p%viewheight > VIEWHEIGHT) then
          p%viewheight = VIEWHEIGHT
          p%deltaviewheight = 0
        end if
        if (p%viewheight < VIEWHEIGHT / 2) then
          p%viewheight = VIEWHEIGHT / 2
          if (p%deltaviewheight <= 0) p%deltaviewheight = 1
        end if
        if (p%deltaviewheight /= 0) then
          p%deltaviewheight = p%deltaviewheight + FRACUNIT / 4
          if (p%deltaviewheight == 0) p%deltaviewheight = 1
        end if
      end if
      p%viewz = m%z + p%viewheight + bob
      if (p%viewz > m%ceilingz - 4 * FRACUNIT) p%viewz = m%ceilingz - 4 * FRACUNIT
    end associate
  end procedure p_calcheight

  module procedure p_deaththink
    integer(int32) :: mo, angle, delta, att
    call p_movepsprites(pn)
    mo = players(pn)%mo
    associate (p => players(pn))
      if (p%viewheight > 6 * FRACUNIT) p%viewheight = p%viewheight - FRACUNIT
      if (p%viewheight < 6 * FRACUNIT) p%viewheight = 6 * FRACUNIT
      p%deltaviewheight = 0
    end associate
    onground = mobjs(mo)%z <= mobjs(mo)%floorz
    call p_calcheight(pn)
    att = players(pn)%attacker
    if (att /= 0 .and. att /= mo) then
      angle = point_to_angle(mobjs(mo)%x, mobjs(mo)%y, mobjs(att)%x, mobjs(att)%y)
      delta = angle - mobjs(mo)%angle
      if (ult(delta, ANG5) .or. ugt(delta, -ANG5)) then
        mobjs(mo)%angle = angle
        if (players(pn)%damagecount /= 0) players(pn)%damagecount = players(pn)%damagecount - 1
      else if (ult(delta, ANG180)) then
        mobjs(mo)%angle = mobjs(mo)%angle + ANG5
      else
        mobjs(mo)%angle = mobjs(mo)%angle - ANG5
      end if
    else if (players(pn)%damagecount /= 0) then
      players(pn)%damagecount = players(pn)%damagecount - 1
    end if
    if (iand(players(pn)%cmd%buttons, BT_USE) /= 0) players(pn)%playerstate = PST_REBORN
  end procedure p_deaththink

  module procedure p_playerthink
    integer(int32) :: mo, newweapon, sec
    mo = players(pn)%mo
    if (mo == 0) return
    if (iand(players(pn)%cheats, CF_NOCLIP) /= 0) then
      mobjs(mo)%flags = ior(mobjs(mo)%flags, MF_NO_CLIPPING)
    else
      mobjs(mo)%flags = iand(mobjs(mo)%flags, not(MF_NO_CLIPPING))
    end if
    if (iand(mobjs(mo)%flags, MF_JUST_ATTACKED) /= 0) then
      players(pn)%cmd%angleturn = 0
      players(pn)%cmd%forwardmove = 100      ! 0xc800 / 512
      players(pn)%cmd%sidemove = 0
      mobjs(mo)%flags = iand(mobjs(mo)%flags, not(MF_JUST_ATTACKED))
    end if
    if (players(pn)%playerstate == PST_DEAD) then
      call p_deaththink(pn)
      return
    end if
    if (mobjs(mo)%reactiontime /= 0) then
      mobjs(mo)%reactiontime = mobjs(mo)%reactiontime - 1
    else
      call p_moveplayer(pn)
    end if
    call p_calcheight(pn)
    mo = players(pn)%mo
    sec = subsectors(mobjs(mo)%subsector)%sector
    if (sectors(sec)%special /= 0) call p_playerinspecialsector(pn)
    associate (p => players(pn))
      if (iand(p%cmd%buttons, BT_SPECIAL) /= 0) p%cmd%buttons = 0
      if (iand(p%cmd%buttons, BT_CHANGE) /= 0) then
        newweapon = shiftr(iand(p%cmd%buttons, BT_WEAPONMASK), BT_WEAPONSHIFT)
        if (newweapon == WP_FIST .and. p%weaponowned(WP_CHAINSAW)) then
          if (.not. (p%readyweapon == WP_CHAINSAW .and. p%powers(PW_STRENGTH) /= 0)) newweapon = WP_CHAINSAW
        end if
        if (gamemode == GM_COMMERCIAL .and. newweapon == WP_SHOTGUN .and. p%weaponowned(WP_SUPER_SHOTGUN) .and. &
            p%readyweapon /= WP_SUPER_SHOTGUN) newweapon = WP_SUPER_SHOTGUN
        if (p%weaponowned(newweapon) .and. newweapon /= p%readyweapon) then
          if ((newweapon /= WP_PLASMA_RIFLE .and. newweapon /= WP_BFG) .or. gamemode /= GM_SHAREWARE) &
            p%pendingweapon = newweapon
        end if
      end if
    end associate
    if (iand(players(pn)%cmd%buttons, BT_USE) /= 0) then
      if (.not. players(pn)%usedown) then
        call p_uselines(pn)
        players(pn)%usedown = .true.
      end if
    else
      players(pn)%usedown = .false.
    end if
    call p_movepsprites(pn)
    mo = players(pn)%mo
    associate (p => players(pn))
      if (p%powers(PW_STRENGTH) /= 0) p%powers(PW_STRENGTH) = p%powers(PW_STRENGTH) + 1
      if (p%powers(PW_INVULNERABILITY) /= 0) p%powers(PW_INVULNERABILITY) = p%powers(PW_INVULNERABILITY) - 1
      if (p%powers(PW_INVISIBILITY) /= 0) then
        p%powers(PW_INVISIBILITY) = p%powers(PW_INVISIBILITY) - 1
        if (p%powers(PW_INVISIBILITY) == 0) mobjs(mo)%flags = iand(mobjs(mo)%flags, not(MF_SHADOWED))
      end if
      if (p%powers(PW_INFRARED) /= 0) p%powers(PW_INFRARED) = p%powers(PW_INFRARED) - 1
      if (p%powers(PW_IRONFEET) /= 0) p%powers(PW_IRONFEET) = p%powers(PW_IRONFEET) - 1
      if (p%damagecount /= 0) p%damagecount = p%damagecount - 1
      if (p%bonuscount /= 0) p%bonuscount = p%bonuscount - 1
      if (p%powers(PW_INVULNERABILITY) /= 0) then
        if (p%powers(PW_INVULNERABILITY) > 4 * 32 .or. iand(p%powers(PW_INVULNERABILITY), 8) /= 0) then
          p%fixedcolormap = INVERSECOLORMAP
        else
          p%fixedcolormap = 0
        end if
      else if (p%powers(PW_INFRARED) /= 0) then
        if (p%powers(PW_INFRARED) > 4 * 32 .or. iand(p%powers(PW_INFRARED), 8) /= 0) then
          p%fixedcolormap = 1
        else
          p%fixedcolormap = 0
        end if
      else
        p%fixedcolormap = 0
      end if
    end associate
  end procedure p_playerthink

end submodule p_user
