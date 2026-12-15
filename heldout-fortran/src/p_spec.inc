  ! ===== p_spec: line/sector specials, switches, animation, teleport (chapter 08) =====
  integer function sec_line(sec, i)
    integer, intent(in) :: sec, i
    sec_line = linebuffer(sectors(sec)%firstline + i)
  end function

  integer function getNextSector(li, sec) result(r)      ! -1 = none
    integer, intent(in) :: li, sec
    r = -1
    if (iand(lines(li)%flags, ML_TWOSIDED) == 0) return
    if (lines(li)%front == sec) then
      r = lines(li)%back
    else
      r = lines(li)%front
    end if
  end function

  integer function P_FindLowestFloorSurrounding(sec) result(r)
    integer, intent(in) :: sec
    integer :: i, o
    r = sectors(sec)%floorheight
    do i = 0, sectors(sec)%linecount-1
      o = getNextSector(sec_line(sec, i), sec)
      if (o >= 0) r = min(r, sectors(o)%floorheight)
    end do
  end function
  integer function P_FindHighestFloorSurrounding(sec) result(r)
    integer, intent(in) :: sec
    integer :: i, o
    r = -500*FRACUNIT
    do i = 0, sectors(sec)%linecount-1
      o = getNextSector(sec_line(sec, i), sec)
      if (o >= 0) r = max(r, sectors(o)%floorheight)
    end do
  end function
  integer function P_FindNextHighestFloor(sec, currentheight) result(r)
    integer, intent(in) :: sec, currentheight
    integer :: i, o, height, h, best
    height = currentheight; h = 0; best = MAXINT
    do i = 0, sectors(sec)%linecount-1
      o = getNextSector(sec_line(sec, i), sec)
      if (o < 0) cycle
      if (sectors(o)%floorheight > height) then
        if (h == 21) then
          height = sectors(o)%floorheight
        else if (h == 22) then
          call I_Error('Sector with more than 22 adjoining sectors. Vanilla will crash here')
        end if
        best = min(best, sectors(o)%floorheight)
        h = h + 1
      end if
    end do
    if (h == 0) then
      r = merge(0, currentheight, gameversion < exe_doom_1_5)
    else
      r = best
    end if
  end function
  integer function P_FindLowestCeilingSurrounding(sec) result(r)
    integer, intent(in) :: sec
    integer :: i, o
    r = MAXINT
    do i = 0, sectors(sec)%linecount-1
      o = getNextSector(sec_line(sec, i), sec)
      if (o >= 0) r = min(r, sectors(o)%ceilingheight)
    end do
  end function
  integer function P_FindHighestCeilingSurrounding(sec) result(r)
    integer, intent(in) :: sec
    integer :: i, o
    r = 0
    do i = 0, sectors(sec)%linecount-1
      o = getNextSector(sec_line(sec, i), sec)
      if (o >= 0) r = max(r, sectors(o)%ceilingheight)
    end do
  end function
  integer function P_FindSectorFromLineTag(li, start) result(r)
    integer, intent(in) :: li, start
    integer :: i
    r = -1
    do i = start+1, numsectors-1
      if (sectors(i)%tag == lines(li)%tag) then
        r = i
        return
      end if
    end do
  end function
  integer function P_FindMinSurroundingLight(sec, mx) result(r)
    integer, intent(in) :: sec, mx
    integer :: i, o
    r = mx
    do i = 0, sectors(sec)%linecount-1
      o = getNextSector(sec_line(sec, i), sec)
      if (o >= 0) r = min(r, sectors(o)%lightlevel)
    end do
  end function

  function new_special(kind, sec) result(s)
    integer, intent(in) :: kind, sec
    type(special_t), pointer :: s
    type(mobj_t), pointer :: th
    th => new_node()
    allocate(s)
    s%kind = kind; s%sector = sec; s%th => th
    th%sp => s
    th%func = kind
    call P_AddThinker(th)
  end function

  subroutine P_CrossSpecialLine(li, side, thing)
    integer, intent(in) :: li, side
    type(mobj_t), target :: thing
    logical :: ok
    integer :: sp
    sp = lines(li)%special
    if (gameversion <= exe_doom_1_2) then
      if (sp > 98 .and. sp /= 104) return
    else if (thing%player < 0) then
      if (thing%type == MT_ROCKET .or. thing%type == MT_PLASMA .or. thing%type == MT_BFG .or. &
          thing%type == MT_TROOPSHOT .or. thing%type == MT_HEADSHOT .or. thing%type == MT_BRUISERSHOT) return
    end if
    if (thing%player < 0) then
      if (.not. any(sp == [39,97,125,126,4,10,88])) return
    end if
    select case (sp)
    ! one-shot
    case (2); ok = EV_DoDoor(li, dOpen); call clr()
    case (3); ok = EV_DoDoor(li, dClose); call clr()
    case (4); ok = EV_DoDoor(li, dNormal); call clr()
    case (5); ok = EV_DoFloor(li, raiseFloor); call clr()
    case (6); ok = EV_DoCeiling(li, fastCrushAndRaise); call clr()
    case (8); ok = EV_BuildStairs(li, .false.); call clr()
    case (10); ok = EV_DoPlat(li, downWaitUpStay, 0); call clr()
    case (12); call EV_LightTurnOn(li, 0); call clr()
    case (13); call EV_LightTurnOn(li, 255); call clr()
    case (16); ok = EV_DoDoor(li, dClose30ThenOpen); call clr()
    case (17); call EV_StartLightStrobing(li); call clr()
    case (19); ok = EV_DoFloor(li, lowerFloor); call clr()
    case (22); ok = EV_DoPlat(li, raiseToNearestAndChange, 0); call clr()
    case (25); ok = EV_DoCeiling(li, crushAndRaise); call clr()
    case (30); ok = EV_DoFloor(li, raiseToTexture); call clr()
    case (35); call EV_LightTurnOn(li, 35); call clr()
    case (36); ok = EV_DoFloor(li, turboLower); call clr()
    case (37); ok = EV_DoFloor(li, lowerAndChange); call clr()
    case (38); ok = EV_DoFloor(li, lowerFloorToLowest); call clr()
    case (39); ok = EV_Teleport(li, side, thing); call clr()
    case (40)
      ok = EV_DoCeiling(li, raiseToHighest)
      ok = EV_DoFloor(li, lowerFloorToLowest)
      call clr()
    case (44); ok = EV_DoCeiling(li, lowerAndCrush); call clr()
    case (52); call G_ExitLevel()
    case (53); ok = EV_DoPlat(li, perpetualRaise, 0); call clr()
    case (54); call EV_StopPlat(li); call clr()
    case (56); ok = EV_DoFloor(li, raiseFloorCrush); call clr()
    case (57); ok = EV_CeilingCrushStop(li); call clr()
    case (58); ok = EV_DoFloor(li, raiseFloor24); call clr()
    case (59); ok = EV_DoFloor(li, raiseFloor24AndChange); call clr()
    case (100); ok = EV_BuildStairs(li, .true.); call clr()
    case (104); call EV_TurnTagLightsOff(li); call clr()
    case (108); ok = EV_DoDoor(li, dBlazeRaise); call clr()
    case (109); ok = EV_DoDoor(li, dBlazeOpen); call clr()
    case (110); ok = EV_DoDoor(li, dBlazeClose); call clr()
    case (119); ok = EV_DoFloor(li, raiseFloorToNearest); call clr()
    case (121); ok = EV_DoPlat(li, blazeDWUS, 0); call clr()
    case (124); call G_SecretExitLevel()
    case (125)
      if (thing%player < 0) then
        ok = EV_Teleport(li, side, thing); call clr()
      end if
    case (130); ok = EV_DoFloor(li, raiseFloorTurbo); call clr()
    case (141); ok = EV_DoCeiling(li, silentCrushAndRaise); call clr()
    ! repeatable
    case (72); ok = EV_DoCeiling(li, lowerAndCrush)
    case (73); ok = EV_DoCeiling(li, crushAndRaise)
    case (74); ok = EV_CeilingCrushStop(li)
    case (75); ok = EV_DoDoor(li, dClose)
    case (76); ok = EV_DoDoor(li, dClose30ThenOpen)
    case (77); ok = EV_DoCeiling(li, fastCrushAndRaise)
    case (79); call EV_LightTurnOn(li, 35)
    case (80); call EV_LightTurnOn(li, 0)
    case (81); call EV_LightTurnOn(li, 255)
    case (82); ok = EV_DoFloor(li, lowerFloorToLowest)
    case (83); ok = EV_DoFloor(li, lowerFloor)
    case (84); ok = EV_DoFloor(li, lowerAndChange)
    case (86); ok = EV_DoDoor(li, dOpen)
    case (87); ok = EV_DoPlat(li, perpetualRaise, 0)
    case (88); ok = EV_DoPlat(li, downWaitUpStay, 0)
    case (89); call EV_StopPlat(li)
    case (90); ok = EV_DoDoor(li, dNormal)
    case (91); ok = EV_DoFloor(li, raiseFloor)
    case (92); ok = EV_DoFloor(li, raiseFloor24)
    case (93); ok = EV_DoFloor(li, raiseFloor24AndChange)
    case (94); ok = EV_DoFloor(li, raiseFloorCrush)
    case (95); ok = EV_DoPlat(li, raiseToNearestAndChange, 0)
    case (96); ok = EV_DoFloor(li, raiseToTexture)
    case (97); ok = EV_Teleport(li, side, thing)
    case (98); ok = EV_DoFloor(li, turboLower)
    case (105); ok = EV_DoDoor(li, dBlazeRaise)
    case (106); ok = EV_DoDoor(li, dBlazeOpen)
    case (107); ok = EV_DoDoor(li, dBlazeClose)
    case (120); ok = EV_DoPlat(li, blazeDWUS, 0)
    case (126); if (thing%player < 0) ok = EV_Teleport(li, side, thing)
    case (128); ok = EV_DoFloor(li, raiseFloorToNearest)
    case (129); ok = EV_DoFloor(li, raiseFloorTurbo)
    end select
  contains
    subroutine clr()
      lines(li)%special = 0
    end subroutine
  end subroutine

  subroutine P_ShootSpecialLine(thing, li)
    type(mobj_t), target :: thing
    integer, intent(in) :: li
    logical :: ok
    if (thing%player < 0 .and. lines(li)%special /= 46) return
    select case (lines(li)%special)
    case (24); ok = EV_DoFloor(li, raiseFloor); call P_ChangeSwitchTexture(li, .false.)
    case (46); ok = EV_DoDoor(li, dOpen); call P_ChangeSwitchTexture(li, .true.)
    case (47); ok = EV_DoPlat(li, raiseToNearestAndChange, 0); call P_ChangeSwitchTexture(li, .false.)
    end select
  end subroutine

  logical function P_UseSpecialLine(thing, li, side) result(r)
    type(mobj_t), target :: thing
    integer, intent(in) :: li, side
    integer :: sp
    r = .false.
    sp = lines(li)%special
    if (side /= 0 .and. sp /= 124) return
    if (thing%player < 0) then
      if (iand(lines(li)%flags, ML_SECRET) /= 0) return
      if (.not. any(sp == [1,32,33,34])) return
    end if
    r = .true.
    select case (sp)
    case (1, 26:28, 31:34, 117, 118); call EV_VerticalDoor(li, thing)
    ! switches, once
    case (7); call sw(EV_BuildStairs(li, .false.), .false.)
    case (9); call sw(EV_DoDonut(li), .false.)
    case (11); call P_ChangeSwitchTexture(li, .false.); call G_ExitLevel()
    case (14); call sw(EV_DoPlat(li, raiseAndChange, 32), .false.)
    case (15); call sw(EV_DoPlat(li, raiseAndChange, 24), .false.)
    case (18); call sw(EV_DoFloor(li, raiseFloorToNearest), .false.)
    case (20); call sw(EV_DoPlat(li, raiseToNearestAndChange, 0), .false.)
    case (21); call sw(EV_DoPlat(li, downWaitUpStay, 0), .false.)
    case (23); call sw(EV_DoFloor(li, lowerFloorToLowest), .false.)
    case (29); call sw(EV_DoDoor(li, dNormal), .false.)
    case (41); call sw(EV_DoCeiling(li, lowerToFloor), .false.)
    case (49); call sw(EV_DoCeiling(li, crushAndRaise), .false.)
    case (50); call sw(EV_DoDoor(li, dClose), .false.)
    case (51); call P_ChangeSwitchTexture(li, .false.); call G_SecretExitLevel()
    case (55); call sw(EV_DoFloor(li, raiseFloorCrush), .false.)
    case (71); call sw(EV_DoFloor(li, turboLower), .false.)
    case (101); call sw(EV_DoFloor(li, raiseFloor), .false.)
    case (102); call sw(EV_DoFloor(li, lowerFloor), .false.)
    case (103); call sw(EV_DoDoor(li, dOpen), .false.)
    case (111); call sw(EV_DoDoor(li, dBlazeRaise), .false.)
    case (112); call sw(EV_DoDoor(li, dBlazeOpen), .false.)
    case (113); call sw(EV_DoDoor(li, dBlazeClose), .false.)
    case (122); call sw(EV_DoPlat(li, blazeDWUS, 0), .false.)
    case (127); call sw(EV_BuildStairs(li, .true.), .false.)
    case (131); call sw(EV_DoFloor(li, raiseFloorTurbo), .false.)
    case (133, 135, 137); call sw(EV_DoLockedDoor(li, dBlazeOpen, thing), .false.)
    case (140); call sw(EV_DoFloor(li, raiseFloor512), .false.)
    ! buttons, repeatable
    case (42); call sw(EV_DoDoor(li, dClose), .true.)
    case (43); call sw(EV_DoCeiling(li, lowerToFloor), .true.)
    case (45); call sw(EV_DoFloor(li, lowerFloor), .true.)
    case (60); call sw(EV_DoFloor(li, lowerFloorToLowest), .true.)
    case (61); call sw(EV_DoDoor(li, dOpen), .true.)
    case (62); call sw(EV_DoPlat(li, downWaitUpStay, 1), .true.)
    case (63); call sw(EV_DoDoor(li, dNormal), .true.)
    case (64); call sw(EV_DoFloor(li, raiseFloor), .true.)
    case (65); call sw(EV_DoFloor(li, raiseFloorCrush), .true.)
    case (66); call sw(EV_DoPlat(li, raiseAndChange, 24), .true.)
    case (67); call sw(EV_DoPlat(li, raiseAndChange, 32), .true.)
    case (68); call sw(EV_DoPlat(li, raiseToNearestAndChange, 0), .true.)
    case (69); call sw(EV_DoFloor(li, raiseFloorToNearest), .true.)
    case (70); call sw(EV_DoFloor(li, turboLower), .true.)
    case (114); call sw(EV_DoDoor(li, dBlazeRaise), .true.)
    case (115); call sw(EV_DoDoor(li, dBlazeOpen), .true.)
    case (116); call sw(EV_DoDoor(li, dBlazeClose), .true.)
    case (123); call sw(EV_DoPlat(li, blazeDWUS, 0), .true.)
    case (132); call sw(EV_DoFloor(li, raiseFloorTurbo), .true.)
    case (99, 134, 136); call sw(EV_DoLockedDoor(li, dBlazeOpen, thing), .true.)
    case (138); call EV_LightTurnOn(li, 255); call P_ChangeSwitchTexture(li, .true.)
    case (139); call EV_LightTurnOn(li, 35); call P_ChangeSwitchTexture(li, .true.)
    end select
  contains
    subroutine sw(done, again)
      logical, intent(in) :: done, again
      if (done) call P_ChangeSwitchTexture(li, again)
    end subroutine
  end function

  subroutine P_PlayerInSpecialSector(pn)
    integer, intent(in) :: pn
    type(player_t), pointer :: p
    type(mobj_t), pointer :: mo
    integer :: s
    logical :: hurt
    p => players(pn); mo => p%mo
    s = mo_sector(mo)
    if (mo%z /= sectors(s)%floorheight) return
    select case (sectors(s)%special)
    case (5)
      if (p%powers(pw_ironfeet) == 0 .and. iand(leveltime, 31) == 0) call P_DamageMobj(mo, damage=10)
    case (7)
      if (p%powers(pw_ironfeet) == 0 .and. iand(leveltime, 31) == 0) call P_DamageMobj(mo, damage=5)
    case (4, 16)
      hurt = p%powers(pw_ironfeet) == 0
      if (.not. hurt) hurt = P_Random() < 5
      if (hurt .and. iand(leveltime, 31) == 0) call P_DamageMobj(mo, damage=20)
    case (9)
      p%secretcount = p%secretcount + 1
      sectors(s)%special = 0
    case (11)
      p%cheats = iand(p%cheats, not(CF_GODMODE))
      if (iand(leveltime, 31) == 0) call P_DamageMobj(mo, damage=20)
      if (p%health <= 10) call G_ExitLevel()
    case default
      call I_Error('P_PlayerInSpecialSector: unknown special '//itoa(sectors(s)%special))
    end select
  end subroutine

  subroutine P_InitSwitchList()
    integer :: i, episode
    episode = 1
    if (gamemode == registered .or. gamemode == retail) episode = 2
    if (gamemode == commercial) episode = 3
    numswitches = 0
    do i = 0, NUMSWDEFS-1
      if (sw_episode(i) <= 0) exit
      if (sw_episode(i) > episode) cycle
      switchlist(2*numswitches) = R_TextureNumForName(sw_name1(i))
      switchlist(2*numswitches+1) = R_TextureNumForName(sw_name2(i))
      numswitches = numswitches + 1
    end do
  end subroutine

  subroutine P_ChangeSwitchTexture(li, again)
    integer, intent(in) :: li
    logical, intent(in) :: again
    integer :: i, s, sound, w
    if (.not. again) lines(li)%special = 0
    s = lines(li)%sidenum(0)
    sound = sfx_swtchn
    if (lines(li)%special == 11) sound = sfx_swtchx
    do i = 0, 2*numswitches-1
      w = -1
      if (switchlist(i) == sides(s)%toptexture) then
        w = 0
      else if (switchlist(i) == sides(s)%midtexture) then
        w = 1
      else if (switchlist(i) == sides(s)%bottomtexture) then
        w = 2
      end if
      if (w < 0) cycle
      if (buttonlist(0)%soundorg >= 0) then
        call S_StartSectorSound(buttonlist(0)%soundorg, sound)
      else
        call S_StartGlobal(sound)
      end if
      select case (w)
      case (0); sides(s)%toptexture = switchlist(ieor(i, 1))
      case (1); sides(s)%midtexture = switchlist(ieor(i, 1))
      case (2); sides(s)%bottomtexture = switchlist(ieor(i, 1))
      end select
      if (again) call P_StartButton(li, w, switchlist(i), 35)
      return
    end do
  end subroutine

  subroutine P_StartButton(li, w, texture, time)
    integer, intent(in) :: li, w, texture, time
    integer :: i
    do i = 0, MAXBUTTONS-1
      if (buttonlist(i)%btimer /= 0 .and. buttonlist(i)%line == li) return
    end do
    do i = 0, MAXBUTTONS-1
      if (buttonlist(i)%btimer == 0) then
        buttonlist(i) = button_t(li, w, texture, time, lines(li)%front)
        call sync_button_x()
        return
      end if
    end do
    call I_Error('P_StartButton: no button slots left!')
  end subroutine

  subroutine sync_button_x()
    integer :: i
    do i = 0, MAXBUTTONS-2
      button_x(i) = buttonlist(i+1)%btimer
    end do
    button_x(MAXBUTTONS-1) = 0
  end subroutine

  subroutine P_InitPicAnims()
    integer :: i, a, b
    numanims = 0
    do i = 0, NUMANIMDEFS-1
      if (an_istex(i) /= 0) then
        if (R_CheckTextureNumForName(an_start(i)) == -1) cycle
        a = R_TextureNumForName(an_end(i)); b = R_TextureNumForName(an_start(i))
      else
        if (W_CheckNumForName(an_start(i)) == -1) cycle
        a = R_FlatNumForName(an_end(i)); b = R_FlatNumForName(an_start(i))
      end if
      if (a - b + 1 < 2) call I_Error('P_InitPicAnims: bad cycle from '//trim(an_start(i))//' to '//trim(an_end(i)))
      anims(numanims) = anim_t(an_istex(i) /= 0, a, b, a - b + 1, an_speed(i))
      numanims = numanims + 1
    end do
  end subroutine

  subroutine P_UpdateSpecials()
    integer :: i, j, pic, s
    if (levelTimer) then
      levelTimeCount = levelTimeCount - 1
      if (levelTimeCount == 0) call G_ExitLevel()
    end if
    do j = 0, numanims-1
      do i = anims(j)%basepic, anims(j)%basepic + anims(j)%numpics - 1
        pic = anims(j)%basepic + mod(leveltime/anims(j)%speed + i, anims(j)%numpics)
        if (anims(j)%istexture) then
          texturetranslation(i) = pic
        else
          flattranslation(i) = pic
        end if
      end do
    end do
    do i = 0, numlinespecials-1
      if (lines(linespeciallist(i))%special == 48) then
        s = lines(linespeciallist(i))%sidenum(0)
        sides(s)%textureoffset = sides(s)%textureoffset + FRACUNIT
      end if
    end do
    do i = 0, MAXBUTTONS-1
      if (buttonlist(i)%btimer == 0) cycle
      buttonlist(i)%btimer = buttonlist(i)%btimer - 1
      call sync_button_x()
      if (buttonlist(i)%btimer == 0) then
        s = lines(buttonlist(i)%line)%sidenum(0)
        select case (buttonlist(i)%where)
        case (0); sides(s)%toptexture = buttonlist(i)%btexture
        case (1); sides(s)%midtexture = buttonlist(i)%btexture
        case (2); sides(s)%bottomtexture = buttonlist(i)%btexture
        end select
        call S_StartButtonSound(i, sfx_swtchn)
        buttonlist(i) = button_t()
        call sync_button_x()
      end if
    end do
  end subroutine

  subroutine P_SpawnSpecials()
    integer :: i
    levelTimer = .false.
    if (deathmatch /= 0) then
      if (opt_avg) then
        levelTimer = .true.; levelTimeCount = 20*60*35
      end if
      if (opt_timer >= 0) then
        levelTimer = .true.; levelTimeCount = opt_timer*60*35
      end if
    end if
    do i = 0, numsectors-1
      select case (sectors(i)%special)
      case (1); call P_SpawnLightFlash(i)
      case (2); call P_SpawnStrobeFlash(i, 15, .false.)
      case (3); call P_SpawnStrobeFlash(i, 35, .false.)
      case (4)
        call P_SpawnStrobeFlash(i, 15, .false.)
        sectors(i)%special = 4
      case (8); call P_SpawnGlowingLight(i)
      case (9); totalsecret = totalsecret + 1
      case (10); call P_SpawnDoorCloseIn30(i)
      case (12); call P_SpawnStrobeFlash(i, 35, .true.)
      case (13); call P_SpawnStrobeFlash(i, 15, .true.)
      case (14); call P_SpawnDoorRaiseIn5Mins(i)
      case (17); if (gameversion > exe_doom_1_2) call P_SpawnFireFlicker(i)
      end select
    end do
    numlinespecials = 0
    do i = 0, numlines-1
      if (lines(i)%special == 48) then
        if (numlinespecials >= merge(66, 64, gameversion <= exe_doom_1_2)) call I_Error('Too many scrolling wall linedefs! (Vanilla limit is 64)')
        linespeciallist(numlinespecials) = i
        numlinespecials = numlinespecials + 1
      end if
    end do
    do i = 0, MAXCEILINGS-1
      activeceilings(i)%p => null()
    end do
    do i = 0, MAXPLATS-1
      activeplats(i)%p => null()
    end do
    buttonlist = button_t()
    call sync_button_x()
  end subroutine

  logical function EV_Teleport(li, side, thing) result(r)
    integer, intent(in) :: li, side
    type(mobj_t), target :: thing
    type(mobj_t), pointer :: m, fog
    integer :: i, oldx, oldy, oldz, an
    r = .false.
    if (iand(thing%flags, MF_MISSILE) /= 0) return
    if (side == 1) return
    do i = 0, numsectors-1
      if (sectors(i)%tag /= lines(li)%tag) cycle
      m => thinkercap%next
      do while (.not. associated(m, thinkercap))
        if (m%func == TH_MOBJ .and. m%type == MT_TELEPORTMAN) then
          if (mo_sector(m) == i) then
            oldx = thing%x; oldy = thing%y; oldz = thing%z
            if (.not. P_TeleportMove(thing, m%x, m%y)) return
            if (gameversion /= exe_final) thing%z = thing%floorz
            if (thing%player >= 0) players(thing%player)%viewz = thing%z + players(thing%player)%viewheight
            fog => P_SpawnMobj(oldx, oldy, oldz, MT_TFOG)
            call S_StartSound(fog, sfx_telept)
            an = shiftr(m%angle, 19)
            fog => P_SpawnMobj(m%x + 20*finecos(an), m%y + 20*finesine(an), thing%z, MT_TFOG)
            call S_StartSound(fog, sfx_telept)
            if (thing%player >= 0) thing%reactiontime = 18
            thing%angle = m%angle
            thing%momx = 0; thing%momy = 0; thing%momz = 0
            r = .true.
            return
          end if
        end if
        m => m%next
      end do
    end do
  end function
