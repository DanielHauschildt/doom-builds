  ! ======================================================================================
  ! Chapter 08: sectors and specials (doors, floors, stairs, donut, ceilings, lifts,
  ! lights, switches, teleports, animated and scrolling walls, level timer).
  ! Module-level state lives in p_spec_vars.inc.
  ! Mover field use (all in mover_t):
  !   door    : type, sector, topheight, speed, direction, topwait, topcountdown
  !   floor   : type, crush, sector, direction, newspecial, texture, floordestheight, speed
  !   ceiling : type, sector, bottomheight, topheight, speed, crush, direction, tag, olddirection
  !   lift    : sector, speed, low, high, wait, count, status, oldstatus, crush, tag, type
  !   lights  : sector, count, minlight, maxlight, maxtime, mintime, darktime, brighttime, direction
  ! Versions (gameversion = number of chapter 16 §16.1): 1 = Doom 1.2, 9 = Final Doom first release.
  ! ======================================================================================

  ! ---------------- small helpers ----------------
  integer function sp_secorg(s)
    integer, intent(in) :: s
    sp_secorg = -1 - s
  end function

  subroutine sp_ExitLevel(secret)
    logical, intent(in) :: secret
    secretexit = secret
    gameaction = GA_COMPLETED
  end subroutine

  ! line k (0-based) of sector s's list
  integer function sp_secline(s, k)
    integer, intent(in) :: s, k
    sp_secline = linebuffer(sectors(s)%firstline + k)
  end function

  ! neighbor across line ld of sector s (§0.1); -1 none
  integer function sp_getNextSector(ld, s)
    integer, intent(in) :: ld, s
    if (iand(lines(ld)%flags, ML_TWOSIDED) == 0) then
      sp_getNextSector = -1
    else if (lines(ld)%frontsector == s) then
      sp_getNextSector = lines(ld)%backsector
    else
      sp_getNextSector = lines(ld)%frontsector
    end if
  end function

  ! next sector (after start) whose tag equals the line's tag; -1 none
  integer function P_FindSectorFromLineTag(ld, start)
    integer, intent(in) :: ld, start
    P_FindSectorFromLineTag = sp_FindSectorFromTag(lines(ld)%tag, start)
  end function

  integer function sp_FindSectorFromTag(tag, start)
    integer, intent(in) :: tag, start
    integer :: i
    do i = start + 1, numsectors - 1
      if (sectors(i)%tag == tag) then
        sp_FindSectorFromTag = i
        return
      end if
    end do
    sp_FindSectorFromTag = -1
  end function

  ! ---------------- heights taken from the neighbors (§0.2) ----------------
  integer function P_FindLowestFloorSurrounding(s)
    integer, intent(in) :: s
    integer :: k, o, h
    h = sectors(s)%floorheight
    do k = 0, sectors(s)%linecount - 1
      o = sp_getNextSector(sp_secline(s, k), s)
      if (o < 0) cycle
      if (sectors(o)%floorheight < h) h = sectors(o)%floorheight
    end do
    P_FindLowestFloorSurrounding = h
  end function

  integer function P_FindHighestFloorSurrounding(s)
    integer, intent(in) :: s
    integer :: k, o, h
    h = -500 * FRACUNIT
    do k = 0, sectors(s)%linecount - 1
      o = sp_getNextSector(sp_secline(s, k), s)
      if (o < 0) cycle
      if (sectors(o)%floorheight > h) h = sectors(o)%floorheight
    end do
    P_FindHighestFloorSurrounding = h
  end function

  ! next floor with the overflow behaviour of §0.2
  integer function P_FindNextHighestFloor(s, currentheight)
    integer, intent(in) :: s, currentheight
    integer :: k, o, h, n, height, mn
    integer :: heightlist(0:21)
    height = currentheight
    n = 0
    do k = 0, sectors(s)%linecount - 1
      o = sp_getNextSector(sp_secline(s, k), s)
      if (o < 0) cycle
      if (sectors(o)%floorheight > height) then
        if (n == 21) then
          height = sectors(o)%floorheight
        else if (n == 22) then
          call I_Error('Sector with more than 22 adjoining sectors')
        end if
        heightlist(n) = sectors(o)%floorheight
        n = n + 1
      end if
    end do
    if (n == 0) then
      if (gameversion == 1) then
        P_FindNextHighestFloor = 0           ! chapter 16 §16.5.10
      else
        P_FindNextHighestFloor = currentheight
      end if
      return
    end if
    mn = heightlist(0)
    do h = 1, n - 1
      if (heightlist(h) < mn) mn = heightlist(h)
    end do
    P_FindNextHighestFloor = mn
  end function

  integer function P_FindLowestCeilingSurrounding(s)
    integer, intent(in) :: s
    integer :: k, o, h
    h = MAXINT
    do k = 0, sectors(s)%linecount - 1
      o = sp_getNextSector(sp_secline(s, k), s)
      if (o < 0) cycle
      if (sectors(o)%ceilingheight < h) h = sectors(o)%ceilingheight
    end do
    P_FindLowestCeilingSurrounding = h
  end function

  integer function P_FindHighestCeilingSurrounding(s)
    integer, intent(in) :: s
    integer :: k, o, h
    h = 0
    do k = 0, sectors(s)%linecount - 1
      o = sp_getNextSector(sp_secline(s, k), s)
      if (o < 0) cycle
      if (sectors(o)%ceilingheight > h) h = sectors(o)%ceilingheight
    end do
    P_FindHighestCeilingSurrounding = h
  end function

  integer function P_FindMinSurroundingLight(s, maxl)
    integer, intent(in) :: s, maxl
    integer :: k, o, mn
    mn = maxl
    do k = 0, sectors(s)%linecount - 1
      o = sp_getNextSector(sp_secline(s, k), s)
      if (o < 0) cycle
      if (sectors(o)%lightlevel < mn) mn = sectors(o)%lightlevel
    end do
    P_FindMinSurroundingLight = mn
  end function

  ! ---------------- moving a floor or ceiling (§5.1) ----------------
  ! floorOrCeiling: 0 floor, 1 ceiling. Returns PL_MOVED, PL_BLOCKED or PL_ARRIVED.
  recursive integer function T_MovePlane(s, speed, dest, crush, floorOrCeiling, direction) result(res)
    integer, intent(in) :: s, speed, dest, crush, floorOrCeiling, direction
    integer :: lastpos, h
    logical :: flag, crunch, dummy
    res = PL_MOVED
    crunch = crush /= 0
    if (floorOrCeiling == 0) then
      lastpos = sectors(s)%floorheight
      if (direction == -1) then
        h = lastpos - speed
        if (h < dest) then
          sectors(s)%floorheight = dest
          flag = P_ChangeSector(s, crunch)
          if (flag) then
            sectors(s)%floorheight = lastpos
            dummy = P_ChangeSector(s, crunch)
          end if
          res = PL_ARRIVED
        else
          sectors(s)%floorheight = h
          flag = P_ChangeSector(s, crunch)
          if (flag) then
            sectors(s)%floorheight = lastpos
            dummy = P_ChangeSector(s, crunch)
            res = PL_BLOCKED
          end if
        end if
      else if (direction == 1) then
        h = lastpos + speed
        if (h > dest) then
          sectors(s)%floorheight = dest
          flag = P_ChangeSector(s, crunch)
          if (flag) then
            sectors(s)%floorheight = lastpos
            dummy = P_ChangeSector(s, crunch)
          end if
          res = PL_ARRIVED
        else
          sectors(s)%floorheight = h
          flag = P_ChangeSector(s, crunch)
          if (flag) then
            if (crush == 1) then
              res = PL_BLOCKED
              return
            end if
            sectors(s)%floorheight = lastpos
            dummy = P_ChangeSector(s, crunch)
            res = PL_BLOCKED
          end if
        end if
      end if
    else
      lastpos = sectors(s)%ceilingheight
      if (direction == -1) then
        h = lastpos - speed
        if (h < dest) then
          sectors(s)%ceilingheight = dest
          flag = P_ChangeSector(s, crunch)
          if (flag) then
            sectors(s)%ceilingheight = lastpos
            dummy = P_ChangeSector(s, crunch)
          end if
          res = PL_ARRIVED
        else
          sectors(s)%ceilingheight = h
          flag = P_ChangeSector(s, crunch)
          if (flag) then
            if (crush == 1) then
              res = PL_BLOCKED
              return
            end if
            sectors(s)%ceilingheight = lastpos
            dummy = P_ChangeSector(s, crunch)
            res = PL_BLOCKED
          end if
        end if
      else if (direction == 1) then
        h = lastpos + speed
        if (h > dest) then
          sectors(s)%ceilingheight = dest
          flag = P_ChangeSector(s, crunch)
          if (flag) then
            sectors(s)%ceilingheight = lastpos
            dummy = P_ChangeSector(s, crunch)
          end if
          res = PL_ARRIVED
        else
          sectors(s)%ceilingheight = h
          dummy = P_ChangeSector(s, crunch)       ! the new height stays: moved
        end if
      end if
    end if
  end function

  ! ---------------- one turn of a mover ----------------
  recursive subroutine T_MoverThinker(m)
    integer, intent(in) :: m
    select case (movers(m)%kind)
    case (TK_DOOR)
      call T_VerticalDoor(m)
    case (TK_FLOOR)
      call T_MoveFloor(m)
    case (TK_CEILING)
      call T_MoveCeiling(m)
    case (TK_PLAT)
      call T_PlatRaise(m)
    case (TK_FIREFLICKER)
      call T_FireFlicker(m)
    case (TK_LIGHTFLASH)
      call T_LightFlash(m)
    case (TK_STROBE)
      call T_StrobeFlash(m)
    case (TK_GLOW)
      call T_Glow(m)
    end select
  end subroutine

  ! ======================= doors (§5) =======================
  ! types: 0 normal, 1 close30ThenOpen, 2 close, 3 open, 4 raiseIn5Mins, 5 blazeRaise, 6 blazeOpen, 7 blazeClose
  recursive subroutine T_VerticalDoor(m)
    integer, intent(in) :: m
    integer :: s, res
    s = movers(m)%sector
    select case (movers(m)%direction)
    case (0)          ! waiting
      movers(m)%topcountdown = movers(m)%topcountdown - 1
      if (movers(m)%topcountdown == 0) then
        select case (movers(m)%type)
        case (5)
          movers(m)%direction = -1
          call S_StartSound(sp_secorg(s), sfx_bdcls)
        case (0)
          movers(m)%direction = -1
          call S_StartSound(sp_secorg(s), sfx_dorcls)
        case (1)
          movers(m)%direction = 1
          call S_StartSound(sp_secorg(s), sfx_doropn)
        end select
      end if
    case (2)          ! first wait
      movers(m)%topcountdown = movers(m)%topcountdown - 1
      if (movers(m)%topcountdown == 0) then
        if (movers(m)%type == 4) then
          movers(m)%direction = 1
          movers(m)%type = 0
          call S_StartSound(sp_secorg(s), sfx_doropn)
        end if
      end if
    case (-1)         ! closing
      res = T_MovePlane(s, movers(m)%speed, sectors(s)%floorheight, 0, 1, -1)
      if (res == PL_ARRIVED) then
        select case (movers(m)%type)
        case (5, 7)
          sectors(s)%specialdata = 0
          call P_RemoveMover(m)
          call S_StartSound(sp_secorg(s), sfx_bdcls)
        case (0, 2)
          sectors(s)%specialdata = 0
          call P_RemoveMover(m)
        case (1)
          movers(m)%direction = 0
          movers(m)%topcountdown = 35 * 30
        end select
      else if (res == PL_BLOCKED) then
        select case (movers(m)%type)
        case (2, 7)
          ! do not go back up
        case default
          movers(m)%direction = 1
          call S_StartSound(sp_secorg(s), sfx_doropn)
        end select
      end if
    case (1)          ! opening
      res = T_MovePlane(s, movers(m)%speed, movers(m)%topheight, 0, 1, 1)
      if (res == PL_ARRIVED) then
        select case (movers(m)%type)
        case (0, 5)
          movers(m)%direction = 0
          movers(m)%topcountdown = movers(m)%topwait
        case (1, 3, 6)
          sectors(s)%specialdata = 0
          call P_RemoveMover(m)
        end select
      end if
    end select
  end subroutine

  ! tagged doors (§5.2)
  recursive logical function EV_DoDoor(ld, dtype) result(rtn)
    integer, intent(in) :: ld, dtype
    rtn = sp_DoDoorTag(lines(ld)%tag, dtype)
  end function

  recursive logical function sp_DoDoorTag(tag, dtype) result(rtn)
    integer, intent(in) :: tag, dtype
    integer :: secnum, m
    rtn = .false.
    secnum = -1
    do
      secnum = sp_FindSectorFromTag(tag, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      rtn = .true.
      m = P_NewMover(TK_DOOR)
      sectors(secnum)%specialdata = m
      movers(m)%sector = secnum
      movers(m)%type = dtype
      movers(m)%topwait = 150
      movers(m)%speed = 2 * FRACUNIT
      select case (dtype)
      case (7)
        movers(m)%topheight = P_FindLowestCeilingSurrounding(secnum) - 4 * FRACUNIT
        movers(m)%direction = -1
        movers(m)%speed = 8 * FRACUNIT
        call S_StartSound(sp_secorg(secnum), sfx_bdcls)
      case (2)
        movers(m)%topheight = P_FindLowestCeilingSurrounding(secnum) - 4 * FRACUNIT
        movers(m)%direction = -1
        call S_StartSound(sp_secorg(secnum), sfx_dorcls)
      case (1)
        movers(m)%topheight = sectors(secnum)%ceilingheight
        movers(m)%direction = -1
        call S_StartSound(sp_secorg(secnum), sfx_dorcls)
      case (5, 6)
        movers(m)%direction = 1
        movers(m)%topheight = P_FindLowestCeilingSurrounding(secnum) - 4 * FRACUNIT
        movers(m)%speed = 8 * FRACUNIT
        if (movers(m)%topheight /= sectors(secnum)%ceilingheight) &
             call S_StartSound(sp_secorg(secnum), sfx_bdopn)
      case (0, 3)
        movers(m)%direction = 1
        movers(m)%topheight = P_FindLowestCeilingSurrounding(secnum) - 4 * FRACUNIT
        if (movers(m)%topheight /= sectors(secnum)%ceilingheight) &
             call S_StartSound(sp_secorg(secnum), sfx_doropn)
      end select
    end do
  end function

  ! does player pnum have the card or skull of a color (0 blue, 1 yellow, 2 red)
  logical function sp_haskey(pnum, color)
    integer, intent(in) :: pnum, color
    select case (color)
    case (0)
      sp_haskey = players(pnum)%cards(IT_BLUECARD) .or. players(pnum)%cards(IT_BLUESKULL)
    case (1)
      sp_haskey = players(pnum)%cards(IT_YELLOWCARD) .or. players(pnum)%cards(IT_YELLOWSKULL)
    case default
      sp_haskey = players(pnum)%cards(IT_REDCARD) .or. players(pnum)%cards(IT_REDSKULL)
    end select
  end function

  subroutine sp_message(pnum, t)
    integer, intent(in) :: pnum, t
    players(pnum)%message = txt(t)%s
    players(pnum)%hasmessage = .true.
  end subroutine

  ! keyed tagged doors 99, 133..137 (§5.2)
  recursive logical function EV_DoLockedDoor(ld, dtype, thing) result(rtn)
    integer, intent(in) :: ld, dtype, thing
    integer :: p, color, t
    rtn = .false.
    if (mobjs(thing)%player == 0) return
    p = mobjs(thing)%player - 1
    select case (lines(ld)%special)
    case (99, 133)
      color = 0; t = TXT_NEED_BLUE_KEY_FOR_SWITCH
    case (134, 135)
      color = 2; t = TXT_NEED_RED_KEY_FOR_SWITCH
    case (136, 137)
      color = 1; t = TXT_NEED_YELLOW_KEY_FOR_SWITCH
    case default
      color = -1; t = 0
    end select
    if (color >= 0) then
      if (.not. sp_haskey(p, color)) then
        call sp_message(p, t)
        call S_StartSound(0, sfx_oof)
        return
      end if
    end if
    rtn = EV_DoDoor(ld, dtype)
  end function

  ! the value of an attached mover that sits where a door keeps its direction (§5.4)
  integer function sp_get_doordir(d)
    integer, intent(in) :: d
    select case (movers(d)%kind)
    case (TK_DOOR)
      sp_get_doordir = movers(d)%direction
    case (TK_PLAT)
      sp_get_doordir = movers(d)%wait
    case (TK_CEILING)
      sp_get_doordir = movers(d)%speed
    case (TK_FLOOR)
      sp_get_doordir = movers(d)%newspecial
    case default
      sp_get_doordir = movers(d)%direction
    end select
  end function

  subroutine sp_set_doordir(d, v)
    integer, intent(in) :: d, v
    select case (movers(d)%kind)
    case (TK_DOOR)
      movers(d)%direction = v
    case (TK_PLAT)
      movers(d)%wait = v
    case (TK_CEILING)
      movers(d)%speed = v
    case (TK_FLOOR)
      movers(d)%newspecial = v
    case default
      movers(d)%direction = v
    end select
  end subroutine

  ! direct doors (§5.4)
  recursive subroutine EV_VerticalDoor(ld, thing)
    integer, intent(in) :: ld, thing
    integer :: p, sec, d, m
    p = mobjs(thing)%player - 1
    select case (lines(ld)%special)
    case (26, 32)
      if (p < 0) return
      if (.not. sp_haskey(p, 0)) then
        call sp_message(p, TXT_NEED_BLUE_KEY_FOR_DOOR)
        call S_StartSound(0, sfx_oof)
        return
      end if
    case (27, 34)
      if (p < 0) return
      if (.not. sp_haskey(p, 1)) then
        call sp_message(p, TXT_NEED_YELLOW_KEY_FOR_DOOR)
        call S_StartSound(0, sfx_oof)
        return
      end if
    case (28, 33)
      if (p < 0) return
      if (.not. sp_haskey(p, 2)) then
        call sp_message(p, TXT_NEED_RED_KEY_FOR_DOOR)
        call S_StartSound(0, sfx_oof)
        return
      end if
    end select

    if (lines(ld)%sidenum(1) < 0) call I_Error('EV_VerticalDoor: DR special type on 1-sided linedef')
    sec = sides(lines(ld)%sidenum(1))%sector

    if (sectors(sec)%specialdata /= 0) then
      d = sectors(sec)%specialdata
      select case (lines(ld)%special)
      case (1, 26, 27, 28, 117)
        if (sp_get_doordir(d) == -1) then
          call sp_set_doordir(d, 1)          ! go back up
        else
          if (p < 0) return                  ! monsters never close doors
          call sp_set_doordir(d, -1)         ! start going down at once
        end if
        return
      end select
    end if

    select case (lines(ld)%special)
    case (117, 118)
      call S_StartSound(sp_secorg(sec), sfx_bdopn)
    case default
      call S_StartSound(sp_secorg(sec), sfx_doropn)
    end select

    m = P_NewMover(TK_DOOR)
    sectors(sec)%specialdata = m
    movers(m)%sector = sec
    movers(m)%direction = 1
    movers(m)%speed = 2 * FRACUNIT
    movers(m)%topwait = 150
    select case (lines(ld)%special)
    case (1, 26, 27, 28)
      movers(m)%type = 0
    case (31, 32, 33, 34)
      movers(m)%type = 3
      lines(ld)%special = 0
    case (117)
      movers(m)%type = 5
      movers(m)%speed = 8 * FRACUNIT
    case (118)
      movers(m)%type = 6
      lines(ld)%special = 0
      movers(m)%speed = 8 * FRACUNIT
    end select
    movers(m)%topheight = P_FindLowestCeilingSurrounding(sec) - 4 * FRACUNIT
  end subroutine

  ! sector special 10 (§5.5)
  subroutine P_SpawnDoorCloseIn30(s)
    integer, intent(in) :: s
    integer :: m
    m = P_NewMover(TK_DOOR)
    sectors(s)%specialdata = m
    sectors(s)%special = 0
    movers(m)%sector = s
    movers(m)%direction = 0
    movers(m)%type = 0
    movers(m)%speed = 2 * FRACUNIT
    movers(m)%topcountdown = 30 * 35
  end subroutine

  ! sector special 14 (§5.5)
  subroutine P_SpawnDoorRaiseIn5Mins(s)
    integer, intent(in) :: s
    integer :: m
    m = P_NewMover(TK_DOOR)
    sectors(s)%specialdata = m
    sectors(s)%special = 0
    movers(m)%sector = s
    movers(m)%direction = 2
    movers(m)%type = 4
    movers(m)%speed = 2 * FRACUNIT
    movers(m)%topheight = P_FindLowestCeilingSurrounding(s) - 4 * FRACUNIT
    movers(m)%topwait = 150
    movers(m)%topcountdown = 5 * 60 * 35
  end subroutine

  ! ======================= floors (§6) =======================
  ! types: 0 lowerFloor, 1 lowerFloorToLowest, 2 turboLower, 3 raiseFloor, 4 raiseFloorToNearest,
  ! 5 raiseToTexture, 6 lowerAndChange, 7 raiseFloor24, 8 raiseFloor24AndChange, 9 raiseFloorCrush,
  ! 10 raiseFloorTurbo, 11 donutRaise, 12 raiseFloor512
  recursive subroutine T_MoveFloor(m)
    integer, intent(in) :: m
    integer :: s, res
    s = movers(m)%sector
    res = T_MovePlane(s, movers(m)%speed, movers(m)%floordestheight, movers(m)%crush, 0, movers(m)%direction)
    if (iand(leveltime, 7) == 0) call S_StartSound(sp_secorg(s), sfx_stnmov)
    if (res == PL_ARRIVED) then
      sectors(s)%specialdata = 0
      if (movers(m)%direction == 1) then
        if (movers(m)%type == 11) then
          sectors(s)%special = movers(m)%newspecial
          sectors(s)%floorpic = movers(m)%texture
        end if
      else if (movers(m)%direction == -1) then
        if (movers(m)%type == 6) then
          sectors(s)%special = movers(m)%newspecial
          sectors(s)%floorpic = movers(m)%texture
        end if
      end if
      call P_RemoveMover(m)
      if (gameversion /= 1) call S_StartSound(sp_secorg(s), sfx_pstop)   ! chapter 16 §16.6
    end if
  end subroutine

  recursive logical function EV_DoFloor(ld, ftype) result(rtn)
    integer, intent(in) :: ld, ftype
    rtn = sp_DoFloorTag(lines(ld)%tag, ld, ftype)
  end function

  ! ld is only read by type 8 (the sector in front of the line); -1 allowed for other types
  recursive logical function sp_DoFloorTag(tag, ld, ftype) result(rtn)
    integer, intent(in) :: tag, ld, ftype
    integer :: secnum, m, i, li, minsize, sd, other, lim, idx
    rtn = .false.
    secnum = -1
    do
      secnum = sp_FindSectorFromTag(tag, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      rtn = .true.
      m = P_NewMover(TK_FLOOR)
      sectors(secnum)%specialdata = m
      movers(m)%type = ftype
      movers(m)%crush = 0
      movers(m)%sector = secnum
      select case (ftype)
      case (0)
        movers(m)%direction = -1
        movers(m)%speed = FRACUNIT
        movers(m)%floordestheight = P_FindHighestFloorSurrounding(secnum)
      case (1)
        movers(m)%direction = -1
        movers(m)%speed = FRACUNIT
        movers(m)%floordestheight = P_FindLowestFloorSurrounding(secnum)
      case (2)
        movers(m)%direction = -1
        movers(m)%speed = 4 * FRACUNIT
        movers(m)%floordestheight = P_FindHighestFloorSurrounding(secnum)
        if (gameversion == 1) then             ! chapter 16 §16.5.13
          movers(m)%floordestheight = movers(m)%floordestheight + 8 * FRACUNIT
        else if (movers(m)%floordestheight /= sectors(secnum)%floorheight) then
          movers(m)%floordestheight = movers(m)%floordestheight + 8 * FRACUNIT
        end if
      case (3, 9)
        if (ftype == 9) movers(m)%crush = 1
        movers(m)%direction = 1
        movers(m)%speed = FRACUNIT
        movers(m)%floordestheight = P_FindLowestCeilingSurrounding(secnum)
        if (movers(m)%floordestheight > sectors(secnum)%ceilingheight) &
             movers(m)%floordestheight = sectors(secnum)%ceilingheight
        if (ftype == 9) movers(m)%floordestheight = movers(m)%floordestheight - 8 * FRACUNIT
      case (10)
        movers(m)%direction = 1
        movers(m)%speed = 4 * FRACUNIT
        movers(m)%floordestheight = P_FindNextHighestFloor(secnum, sectors(secnum)%floorheight)
      case (4)
        movers(m)%direction = 1
        movers(m)%speed = FRACUNIT
        movers(m)%floordestheight = P_FindNextHighestFloor(secnum, sectors(secnum)%floorheight)
      case (7)
        movers(m)%direction = 1
        movers(m)%speed = FRACUNIT
        movers(m)%floordestheight = sectors(secnum)%floorheight + 24 * FRACUNIT
      case (12)
        movers(m)%direction = 1
        movers(m)%speed = FRACUNIT
        movers(m)%floordestheight = sectors(secnum)%floorheight + 512 * FRACUNIT
      case (8)
        movers(m)%direction = 1
        movers(m)%speed = FRACUNIT
        movers(m)%floordestheight = sectors(secnum)%floorheight + 24 * FRACUNIT
        sectors(secnum)%floorpic = sectors(lines(ld)%frontsector)%floorpic
        sectors(secnum)%special = sectors(lines(ld)%frontsector)%special
      case (5)
        movers(m)%direction = 1
        movers(m)%speed = FRACUNIT
        minsize = MAXINT
        do i = 0, sectors(secnum)%linecount - 1
          li = sp_secline(secnum, i)
          if (iand(lines(li)%flags, ML_TWOSIDED) == 0) cycle
          sd = lines(li)%sidenum(0)
          if (sd >= 0) then
            if (sides(sd)%bottomtexture >= 0) then
              if (textureheight(sides(sd)%bottomtexture) * FRACUNIT < minsize) &
                   minsize = textureheight(sides(sd)%bottomtexture) * FRACUNIT
            end if
          end if
          sd = lines(li)%sidenum(1)
          if (sd >= 0) then
            if (sides(sd)%bottomtexture >= 0) then
              if (textureheight(sides(sd)%bottomtexture) * FRACUNIT < minsize) &
                   minsize = textureheight(sides(sd)%bottomtexture) * FRACUNIT
            end if
          end if
        end do
        movers(m)%floordestheight = sectors(secnum)%floorheight + minsize
      case (6)
        movers(m)%direction = -1
        movers(m)%speed = FRACUNIT
        movers(m)%floordestheight = P_FindLowestFloorSurrounding(secnum)
        movers(m)%texture = sectors(secnum)%floorpic
        movers(m)%newspecial = 0
        ! the line count to go through becomes that of the sector last looked at (§6.2)
        lim = sectors(secnum)%linecount
        i = 0
        do while (i < lim)
          idx = sectors(secnum)%firstline + i
          if (idx >= linebuffersize) exit
          li = linebuffer(idx)
          if (iand(lines(li)%flags, ML_TWOSIDED) /= 0) then
            if (lines(li)%frontsector == secnum) then
              other = lines(li)%backsector
            else
              other = lines(li)%frontsector
            end if
            if (other >= 0) then
              lim = sectors(other)%linecount
              if (gameversion == 1) then        ! chapter 16 §16.5.13
                movers(m)%texture = sectors(other)%floorpic
                movers(m)%newspecial = sectors(other)%special
                exit
              end if
              if (sectors(other)%floorheight == movers(m)%floordestheight) then
                movers(m)%texture = sectors(other)%floorpic
                movers(m)%newspecial = sectors(other)%special
                exit
              end if
            end if
          end if
          i = i + 1
        end do
      end select
    end do
  end function

  ! stairs (§6.3); stype 0 slow (build8), 1 fast (turbo16)
  recursive logical function EV_BuildStairs(ld, stype) result(rtn)
    integer, intent(in) :: ld, stype
    integer :: secnum, s, m, speed, stairsize, height, stairflat, i, li, tsec
    logical :: ok
    rtn = .false.
    if (stype == 0) then
      speed = FRACUNIT / 4
      stairsize = 8 * FRACUNIT
    else
      speed = 4 * FRACUNIT
      stairsize = 16 * FRACUNIT
    end if
    secnum = -1
    do
      secnum = P_FindSectorFromLineTag(ld, secnum)
      if (secnum < 0) exit
      s = secnum
      if (sectors(s)%specialdata /= 0) cycle
      rtn = .true.
      m = P_NewMover(TK_FLOOR)
      sectors(s)%specialdata = m
      movers(m)%type = 0
      movers(m)%crush = 10
      movers(m)%direction = 1
      movers(m)%sector = s
      movers(m)%speed = speed
      height = sectors(s)%floorheight + stairsize
      movers(m)%floordestheight = height
      stairflat = sectors(s)%floorpic
      do
        ok = .false.
        do i = 0, sectors(s)%linecount - 1
          li = sp_secline(s, i)
          if (iand(lines(li)%flags, ML_TWOSIDED) == 0) cycle
          if (lines(li)%frontsector /= secnum) cycle
          tsec = lines(li)%backsector
          if (tsec < 0) cycle
          if (sectors(tsec)%floorpic /= stairflat) cycle
          height = height + stairsize
          if (sectors(tsec)%specialdata /= 0) cycle
          s = tsec
          secnum = tsec
          m = P_NewMover(TK_FLOOR)
          sectors(s)%specialdata = m
          movers(m)%type = 0
          movers(m)%crush = 10
          movers(m)%direction = 1
          movers(m)%sector = s
          movers(m)%speed = speed
          movers(m)%floordestheight = height
          ok = .true.
          exit
        end do
        if (.not. ok) exit
      end do
    end do
  end function

  ! donut (§6.4)
  recursive logical function EV_DoDonut(ld) result(rtn)
    integer, intent(in) :: ld
    integer :: secnum, s1, s2, s3, i, li, m, h, pic
    rtn = .false.
    secnum = -1
    do
      secnum = P_FindSectorFromLineTag(ld, secnum)
      if (secnum < 0) exit
      s1 = secnum
      if (sectors(s1)%specialdata /= 0) cycle
      rtn = .true.
      if (sectors(s1)%linecount < 1) exit
      s2 = sp_getNextSector(sp_secline(s1, 0), s1)
      if (s2 < 0) exit
      do i = 0, sectors(s2)%linecount - 1
        li = sp_secline(s2, i)
        s3 = lines(li)%backsector
        if (s3 == s1) cycle
        if (s3 < 0) then
          h = 0
          pic = 22
        else
          h = sectors(s3)%floorheight
          pic = sectors(s3)%floorpic
        end if
        ! rising ring
        m = P_NewMover(TK_FLOOR)
        sectors(s2)%specialdata = m
        movers(m)%type = 11
        movers(m)%crush = 0
        movers(m)%direction = 1
        movers(m)%sector = s2
        movers(m)%speed = FRACUNIT / 2
        movers(m)%texture = pic
        movers(m)%newspecial = 0
        movers(m)%floordestheight = h
        ! lowering hole
        m = P_NewMover(TK_FLOOR)
        sectors(s1)%specialdata = m
        movers(m)%type = 0
        movers(m)%crush = 0
        movers(m)%direction = -1
        movers(m)%sector = s1
        movers(m)%speed = FRACUNIT / 2
        movers(m)%floordestheight = h
        exit
      end do
    end do
  end function

  ! last boss / Commander Keen (chapter 06 §7.1), called from p_enemy.inc:
  ! kind 1 floors lower to lowest, 2 floors raise by shortest texture, 3 doors fast open and stay,
  ! 4 doors open and stay; all on sectors with the given tag
  recursive subroutine P_BossSpecial(kind, tag)
    integer, intent(in) :: kind, tag
    logical :: r
    select case (kind)
    case (1)
      r = sp_DoFloorTag(tag, -1, 1)
    case (2)
      r = sp_DoFloorTag(tag, -1, 5)
    case (3)
      r = sp_DoDoorTag(tag, 6)
    case (4)
      r = sp_DoDoorTag(tag, 3)
    end select
  end subroutine

  ! ======================= ceilings (§7) =======================
  ! types: 0 lowerToFloor, 1 raiseToHighest, 2 lowerAndCrush, 3 crushAndRaise, 4 fastCrushAndRaise, 5 silentCrushAndRaise
  subroutine P_AddActiveCeiling(m)
    integer, intent(in) :: m
    integer :: i
    do i = 0, MAXCEILINGS - 1
      if (activeceilings(i) == 0) then
        activeceilings(i) = m
        return
      end if
    end do
    ! list full: the ceiling moves but isn't listed (§7.3)
  end subroutine

  subroutine P_RemoveActiveCeiling(m)
    integer, intent(in) :: m
    integer :: i
    do i = 0, MAXCEILINGS - 1
      if (activeceilings(i) == m) then
        sectors(movers(m)%sector)%specialdata = 0
        call P_RemoveMover(m)
        activeceilings(i) = 0
        return
      end if
    end do
  end subroutine

  subroutine P_ActivateInStasisCeiling(ld)
    integer, intent(in) :: ld
    integer :: i, m
    do i = 0, MAXCEILINGS - 1
      m = activeceilings(i)
      if (m == 0) cycle
      if (movers(m)%tag == lines(ld)%tag .and. movers(m)%direction == 0) then
        movers(m)%direction = movers(m)%olddirection
        movers(m)%inactive = .false.
      end if
    end do
  end subroutine

  logical function EV_CeilingCrushStop(ld) result(rtn)
    integer, intent(in) :: ld
    integer :: i, m
    rtn = .false.
    do i = 0, MAXCEILINGS - 1
      m = activeceilings(i)
      if (m == 0) cycle
      if (movers(m)%tag == lines(ld)%tag .and. movers(m)%direction /= 0) then
        movers(m)%olddirection = movers(m)%direction
        movers(m)%inactive = .true.
        movers(m)%direction = 0
        rtn = .true.
      end if
    end do
  end function

  recursive logical function EV_DoCeiling(ld, ctype) result(rtn)
    integer, intent(in) :: ld, ctype
    integer :: secnum, m
    rtn = .false.
    if (ctype == 3 .or. ctype == 4 .or. ctype == 5) call P_ActivateInStasisCeiling(ld)
    secnum = -1
    do
      secnum = P_FindSectorFromLineTag(ld, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      rtn = .true.
      m = P_NewMover(TK_CEILING)
      sectors(secnum)%specialdata = m
      movers(m)%sector = secnum
      movers(m)%crush = 0
      select case (ctype)
      case (4)
        movers(m)%crush = 1
        movers(m)%topheight = sectors(secnum)%ceilingheight
        movers(m)%bottomheight = sectors(secnum)%floorheight + 8 * FRACUNIT
        movers(m)%direction = -1
        movers(m)%speed = 2 * FRACUNIT
      case (3, 5, 2, 0)
        if (ctype == 3 .or. ctype == 5) then
          movers(m)%crush = 1
          movers(m)%topheight = sectors(secnum)%ceilingheight
        end if
        movers(m)%bottomheight = sectors(secnum)%floorheight
        if (ctype /= 0) movers(m)%bottomheight = movers(m)%bottomheight + 8 * FRACUNIT
        movers(m)%direction = -1
        movers(m)%speed = FRACUNIT
      case (1)
        movers(m)%topheight = P_FindHighestCeilingSurrounding(secnum)
        movers(m)%direction = 1
        movers(m)%speed = FRACUNIT
      end select
      movers(m)%tag = sectors(secnum)%tag
      movers(m)%type = ctype
      call P_AddActiveCeiling(m)
    end do
  end function

  recursive subroutine T_MoveCeiling(m)
    integer, intent(in) :: m
    integer :: s, res
    s = movers(m)%sector
    select case (movers(m)%direction)
    case (0)
      ! paused
    case (1)
      res = T_MovePlane(s, movers(m)%speed, movers(m)%topheight, 0, 1, 1)
      if (iand(leveltime, 7) == 0) then
        if (movers(m)%type /= 5) call S_StartSound(sp_secorg(s), sfx_stnmov)
      end if
      if (res == PL_ARRIVED) then
        select case (movers(m)%type)
        case (1)
          call P_RemoveActiveCeiling(m)
        case (5)
          call S_StartSound(sp_secorg(s), sfx_pstop)
          movers(m)%direction = -1
        case (3, 4)
          movers(m)%direction = -1
        end select
      end if
    case (-1)
      res = T_MovePlane(s, movers(m)%speed, movers(m)%bottomheight, movers(m)%crush, 1, -1)
      if (iand(leveltime, 7) == 0) then
        if (movers(m)%type /= 5) call S_StartSound(sp_secorg(s), sfx_stnmov)
      end if
      if (res == PL_ARRIVED) then
        select case (movers(m)%type)
        case (5)
          call S_StartSound(sp_secorg(s), sfx_pstop)
          movers(m)%speed = FRACUNIT
          movers(m)%direction = 1
        case (3)
          movers(m)%speed = FRACUNIT
          movers(m)%direction = 1
        case (4)
          movers(m)%direction = 1
        case (0, 2)
          call P_RemoveActiveCeiling(m)
        end select
      else if (res == PL_BLOCKED) then
        select case (movers(m)%type)
        case (5, 3, 2)
          movers(m)%speed = FRACUNIT / 8
        end select
      end if
    end select
  end subroutine

  ! ======================= lifts (§8) =======================
  ! types: 0 perpetualRaise, 1 downWaitUpStay, 2 raiseAndChange, 3 raiseToNearestAndChange, 4 blazeDWUS
  ! status: 0 up, 1 down, 2 waiting, 3 in stasis
  subroutine P_AddActivePlat(m)
    integer, intent(in) :: m
    integer :: i
    do i = 0, MAXPLATS - 1
      if (activeplats(i) == 0) then
        activeplats(i) = m
        return
      end if
    end do
    call I_Error('P_AddActivePlat: no more plats!')
  end subroutine

  subroutine P_RemoveActivePlat(m)
    integer, intent(in) :: m
    integer :: i
    do i = 0, MAXPLATS - 1
      if (activeplats(i) == m) then
        sectors(movers(m)%sector)%specialdata = 0
        call P_RemoveMover(m)
        activeplats(i) = 0
        return
      end if
    end do
    call I_Error("P_RemoveActivePlat: can't find plat!")
  end subroutine

  subroutine P_ActivateInStasis(tag)
    integer, intent(in) :: tag
    integer :: i, m
    do i = 0, MAXPLATS - 1
      m = activeplats(i)
      if (m == 0) cycle
      if (movers(m)%tag == tag .and. movers(m)%status == 3) then
        movers(m)%status = movers(m)%oldstatus
        movers(m)%inactive = .false.
      end if
    end do
  end subroutine

  subroutine EV_StopPlat(ld)
    integer, intent(in) :: ld
    integer :: i, m
    do i = 0, MAXPLATS - 1
      m = activeplats(i)
      if (m == 0) cycle
      if (movers(m)%status /= 3 .and. movers(m)%tag == lines(ld)%tag) then
        movers(m)%oldstatus = movers(m)%status
        movers(m)%status = 3
        movers(m)%inactive = .true.
      end if
    end do
  end subroutine

  recursive logical function EV_DoPlat(ld, ptype, amount) result(rtn)
    integer, intent(in) :: ld, ptype, amount
    integer :: secnum, m, r
    rtn = .false.
    if (ptype == 0) call P_ActivateInStasis(lines(ld)%tag)
    secnum = -1
    do
      secnum = P_FindSectorFromLineTag(ld, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      rtn = .true.
      m = P_NewMover(TK_PLAT)
      movers(m)%type = ptype
      movers(m)%sector = secnum
      sectors(secnum)%specialdata = m
      movers(m)%crush = 0
      movers(m)%tag = lines(ld)%tag
      select case (ptype)
      case (3)
        movers(m)%speed = FRACUNIT / 2
        sectors(secnum)%floorpic = sectors(lines(ld)%frontsector)%floorpic
        movers(m)%high = P_FindNextHighestFloor(secnum, sectors(secnum)%floorheight)
        movers(m)%wait = 0
        movers(m)%status = 0
        sectors(secnum)%special = 0
        call S_StartSound(sp_secorg(secnum), sfx_stnmov)
      case (2)
        movers(m)%speed = FRACUNIT / 2
        sectors(secnum)%floorpic = sectors(lines(ld)%frontsector)%floorpic
        movers(m)%high = sectors(secnum)%floorheight + amount * FRACUNIT
        movers(m)%wait = 0
        movers(m)%status = 0
        call S_StartSound(sp_secorg(secnum), sfx_stnmov)
      case (1, 4)
        if (ptype == 1) then
          movers(m)%speed = 4 * FRACUNIT
        else
          movers(m)%speed = 8 * FRACUNIT
        end if
        movers(m)%low = P_FindLowestFloorSurrounding(secnum)
        if (movers(m)%low > sectors(secnum)%floorheight) movers(m)%low = sectors(secnum)%floorheight
        movers(m)%high = sectors(secnum)%floorheight
        movers(m)%wait = 35 * 3
        movers(m)%status = 1
        call S_StartSound(sp_secorg(secnum), sfx_pstart)
      case (0)
        movers(m)%speed = FRACUNIT
        movers(m)%low = P_FindLowestFloorSurrounding(secnum)
        if (movers(m)%low > sectors(secnum)%floorheight) movers(m)%low = sectors(secnum)%floorheight
        movers(m)%high = P_FindHighestFloorSurrounding(secnum)
        if (movers(m)%high < sectors(secnum)%floorheight) movers(m)%high = sectors(secnum)%floorheight
        movers(m)%wait = 35 * 3
        r = P_Random()
        movers(m)%status = iand(r, 1)
        call S_StartSound(sp_secorg(secnum), sfx_pstart)
      end select
      call P_AddActivePlat(m)
    end do
  end function

  recursive subroutine T_PlatRaise(m)
    integer, intent(in) :: m
    integer :: s, res
    s = movers(m)%sector
    select case (movers(m)%status)
    case (0)
      res = T_MovePlane(s, movers(m)%speed, movers(m)%high, movers(m)%crush, 0, 1)
      if (movers(m)%type == 2 .or. movers(m)%type == 3) then
        if (iand(leveltime, 7) == 0) call S_StartSound(sp_secorg(s), sfx_stnmov)
      end if
      if (res == PL_BLOCKED .and. movers(m)%crush == 0) then
        movers(m)%count = movers(m)%wait
        movers(m)%status = 1
        call S_StartSound(sp_secorg(s), sfx_pstart)
      else if (res == PL_ARRIVED) then
        movers(m)%count = movers(m)%wait
        movers(m)%status = 2
        call S_StartSound(sp_secorg(s), sfx_pstop)
        select case (movers(m)%type)
        case (1, 4, 2)
          call P_RemoveActivePlat(m)
        case (3)
          if (gameversion /= 1) call P_RemoveActivePlat(m)    ! chapter 16 §16.5.14
        end select
      end if
    case (1)
      res = T_MovePlane(s, movers(m)%speed, movers(m)%low, 0, 0, -1)
      if (res == PL_ARRIVED) then
        movers(m)%count = movers(m)%wait
        movers(m)%status = 2
        call S_StartSound(sp_secorg(s), sfx_pstop)
      end if
    case (2)
      movers(m)%count = movers(m)%count - 1
      if (movers(m)%count == 0) then
        if (sectors(s)%floorheight == movers(m)%low) then
          movers(m)%status = 0
        else
          movers(m)%status = 1
        end if
        call S_StartSound(sp_secorg(s), sfx_pstart)
      end if
    case default
      ! paused
    end select
  end subroutine

  ! ======================= lights (§4) =======================
  subroutine P_SpawnLightFlash(s)
    integer, intent(in) :: s
    integer :: m, r
    sectors(s)%special = 0
    m = P_NewMover(TK_LIGHTFLASH)
    movers(m)%sector = s
    movers(m)%maxlight = sectors(s)%lightlevel
    movers(m)%minlight = P_FindMinSurroundingLight(s, sectors(s)%lightlevel)
    movers(m)%maxtime = 64
    movers(m)%mintime = 7
    r = P_Random()
    movers(m)%count = iand(r, movers(m)%maxtime) + 1
  end subroutine

  subroutine T_LightFlash(m)
    integer, intent(in) :: m
    integer :: s, r
    movers(m)%count = movers(m)%count - 1
    if (movers(m)%count /= 0) return
    s = movers(m)%sector
    if (sectors(s)%lightlevel == movers(m)%maxlight) then
      sectors(s)%lightlevel = movers(m)%minlight
      r = P_Random()
      movers(m)%count = iand(r, movers(m)%mintime) + 1
    else
      sectors(s)%lightlevel = movers(m)%maxlight
      r = P_Random()
      movers(m)%count = iand(r, movers(m)%maxtime) + 1
    end if
  end subroutine

  subroutine P_SpawnStrobeFlash(s, darktime, insync)
    integer, intent(in) :: s, darktime
    logical, intent(in) :: insync
    integer :: m, r
    m = P_NewMover(TK_STROBE)
    movers(m)%sector = s
    movers(m)%darktime = darktime
    movers(m)%brighttime = 5
    movers(m)%maxlight = sectors(s)%lightlevel
    movers(m)%minlight = P_FindMinSurroundingLight(s, sectors(s)%lightlevel)
    if (movers(m)%minlight == movers(m)%maxlight) movers(m)%minlight = 0
    sectors(s)%special = 0
    if (.not. insync) then
      r = P_Random()
      movers(m)%count = iand(r, 7) + 1
    else
      movers(m)%count = 1
    end if
  end subroutine

  subroutine T_StrobeFlash(m)
    integer, intent(in) :: m
    integer :: s
    movers(m)%count = movers(m)%count - 1
    if (movers(m)%count /= 0) return
    s = movers(m)%sector
    if (sectors(s)%lightlevel == movers(m)%minlight) then
      sectors(s)%lightlevel = movers(m)%maxlight
      movers(m)%count = movers(m)%brighttime
    else
      sectors(s)%lightlevel = movers(m)%minlight
      movers(m)%count = movers(m)%darktime
    end if
  end subroutine

  subroutine P_SpawnFireFlicker(s)
    integer, intent(in) :: s
    integer :: m
    sectors(s)%special = 0
    m = P_NewMover(TK_FIREFLICKER)
    movers(m)%sector = s
    movers(m)%maxlight = sectors(s)%lightlevel
    movers(m)%minlight = P_FindMinSurroundingLight(s, sectors(s)%lightlevel) + 16
    movers(m)%count = 4
  end subroutine

  subroutine T_FireFlicker(m)
    integer, intent(in) :: m
    integer :: s, amount, r
    movers(m)%count = movers(m)%count - 1
    if (movers(m)%count /= 0) return
    s = movers(m)%sector
    r = P_Random()
    amount = iand(r, 3) * 16
    if (sectors(s)%lightlevel - amount < movers(m)%minlight) then
      sectors(s)%lightlevel = movers(m)%minlight
    else
      sectors(s)%lightlevel = movers(m)%maxlight - amount
    end if
    movers(m)%count = 4
  end subroutine

  subroutine P_SpawnGlowingLight(s)
    integer, intent(in) :: s
    integer :: m
    m = P_NewMover(TK_GLOW)
    movers(m)%sector = s
    movers(m)%minlight = P_FindMinSurroundingLight(s, sectors(s)%lightlevel)
    movers(m)%maxlight = sectors(s)%lightlevel
    movers(m)%direction = -1
    sectors(s)%special = 0
  end subroutine

  subroutine T_Glow(m)
    integer, intent(in) :: m
    integer :: s
    s = movers(m)%sector
    select case (movers(m)%direction)
    case (-1)
      sectors(s)%lightlevel = sectors(s)%lightlevel - 8
      if (sectors(s)%lightlevel <= movers(m)%minlight) then
        sectors(s)%lightlevel = sectors(s)%lightlevel + 8
        movers(m)%direction = 1
      end if
    case (1)
      sectors(s)%lightlevel = sectors(s)%lightlevel + 8
      if (sectors(s)%lightlevel >= movers(m)%maxlight) then
        sectors(s)%lightlevel = sectors(s)%lightlevel - 8
        movers(m)%direction = -1
      end if
    end select
  end subroutine

  ! fixed light (bright > 0) or like the brightest neighbor (bright = 0), §4.5
  subroutine EV_LightTurnOn(ld, bright0)
    integer, intent(in) :: ld, bright0
    integer :: i, j, o, bright
    bright = bright0
    do i = 0, numsectors - 1
      if (sectors(i)%tag /= lines(ld)%tag) cycle
      if (bright == 0) then
        do j = 0, sectors(i)%linecount - 1
          o = sp_getNextSector(sp_secline(i, j), i)
          if (o < 0) cycle
          if (sectors(o)%lightlevel > bright) bright = sectors(o)%lightlevel
        end do
      end if
      sectors(i)%lightlevel = wrap16(bright)
    end do
  end subroutine

  subroutine EV_TurnTagLightsOff(ld)
    integer, intent(in) :: ld
    integer :: i, j, o, mn
    do i = 0, numsectors - 1
      if (sectors(i)%tag /= lines(ld)%tag) cycle
      mn = sectors(i)%lightlevel
      do j = 0, sectors(i)%linecount - 1
        o = sp_getNextSector(sp_secline(i, j), i)
        if (o < 0) cycle
        if (sectors(o)%lightlevel < mn) mn = sectors(o)%lightlevel
      end do
      sectors(i)%lightlevel = mn
    end do
  end subroutine

  subroutine EV_StartLightStrobing(ld)
    integer, intent(in) :: ld
    integer :: secnum
    secnum = -1
    do
      secnum = P_FindSectorFromLineTag(ld, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      call P_SpawnStrobeFlash(secnum, 35, .false.)
    end do
  end subroutine

  ! ======================= teleport (§9) =======================
  recursive logical function EV_Teleport(ld, side, thing) result(rtn)
    integer, intent(in) :: ld, side, thing
    integer :: i, n, d, oldx, oldy, oldz, fog, an, p
    rtn = .false.
    if (iand(mobjs(thing)%flags, MF_MISSILE) /= 0) return
    if (side == 1) return
    do i = 0, numsectors - 1
      if (sectors(i)%tag /= lines(ld)%tag) cycle
      n = th_next(0)
      do while (n /= 0)
        if (.not. th_dead(n) .and. th_kind(n) == TK_MOBJ) then
          d = th_idx(n)
          if (.not. mobjs(d)%removed .and. mobjs(d)%type == MT_TELEPORT_DESTINATION &
               .and. mobjs(d)%sector == i) then
            oldx = mobjs(thing)%x
            oldy = mobjs(thing)%y
            oldz = mobjs(thing)%z
            if (.not. P_TeleportMove(thing, mobjs(d)%x, mobjs(d)%y)) return
            if (gameversion /= 9) mobjs(thing)%z = mobjs(thing)%floorz   ! chapter 16 §16.5.15
            if (mobjs(thing)%player /= 0) then
              p = mobjs(thing)%player - 1
              players(p)%viewz = mobjs(thing)%z + players(p)%viewheight
            end if
            fog = P_SpawnMobj(oldx, oldy, oldz, MT_TELEPORT_FOG)
            call S_StartSound(fog, sfx_telept)
            an = ishft(mobjs(d)%angle, -ANGLETOFINESHIFT)
            fog = P_SpawnMobj(mobjs(d)%x + 20 * finecosine(an), mobjs(d)%y + 20 * finesine(an), &
                 mobjs(thing)%z, MT_TELEPORT_FOG)
            call S_StartSound(fog, sfx_telept)
            if (mobjs(thing)%player /= 0) mobjs(thing)%reactiontime = 18
            mobjs(thing)%angle = mobjs(d)%angle
            mobjs(thing)%momx = 0
            mobjs(thing)%momy = 0
            mobjs(thing)%momz = 0
            rtn = .true.
            return
          end if
        end if
        n = th_next(n)
      end do
    end do
  end function

  ! ======================= switches (§10) =======================
  subroutine P_InitSwitchList()
    integer :: ep, i, n
    if (gamemode == GM_SHAREWARE) then
      ep = 1
    else if (gamemode == GM_COMMERCIAL) then
      ep = 3
    else
      ep = 2
    end if
    n = 0
    do i = 1, NUMSWITCHES
      if (sw_game(i) <= ep) then
        sp_switchlist(2 * n) = R_TextureNumForName(trim(sw_off(i)))
        sp_switchlist(2 * n + 1) = R_TextureNumForName(trim(sw_on(i)))
        n = n + 1
      end if
    end do
    sp_numswitches = n
  end subroutine

  ! where: 0 top, 1 middle, 2 bottom
  subroutine P_StartButton(ld, where, texture, time)
    integer, intent(in) :: ld, where, texture, time
    integer :: i
    do i = 0, MAXBUTTONS - 1
      if (buttonlist_btimer(i) /= 0 .and. buttonlist_line(i) == ld) return
    end do
    do i = 0, MAXBUTTONS - 1
      if (buttonlist_btimer(i) == 0) then
        buttonlist_line(i) = ld
        buttonlist_where(i) = where
        buttonlist_btexture(i) = texture
        buttonlist_btimer(i) = time
        buttonlist_sector(i) = lines(ld)%frontsector
        return
      end if
    end do
    call I_Error('P_StartButton: no button slots left!')
  end subroutine

  subroutine P_ChangeSwitchTexture(ld, useagain)
    integer, intent(in) :: ld
    logical, intent(in) :: useagain
    integer :: sd, textop, texmid, texbot, i, org
    if (.not. useagain) lines(ld)%special = 0
    sd = lines(ld)%sidenum(0)
    textop = sides(sd)%toptexture
    texmid = sides(sd)%midtexture
    texbot = sides(sd)%bottomtexture
    ! the sound comes from the sector of the first place (§10)
    org = 0
    if (buttonlist_btimer(0) /= 0 .and. buttonlist_sector(0) >= 0) org = sp_secorg(buttonlist_sector(0))
    do i = 0, 2 * sp_numswitches - 1
      if (sp_switchlist(i) == textop) then
        call S_StartSound(org, sfx_swtchn)
        sides(sd)%toptexture = sp_switchlist(ieor(i, 1))
        if (useagain) call P_StartButton(ld, 0, sp_switchlist(i), 35)
        return
      else if (sp_switchlist(i) == texmid) then
        call S_StartSound(org, sfx_swtchn)
        sides(sd)%midtexture = sp_switchlist(ieor(i, 1))
        if (useagain) call P_StartButton(ld, 1, sp_switchlist(i), 35)
        return
      else if (sp_switchlist(i) == texbot) then
        call S_StartSound(org, sfx_swtchn)
        sides(sd)%bottomtexture = sp_switchlist(ieor(i, 1))
        if (useagain) call P_StartButton(ld, 2, sp_switchlist(i), 35)
        return
      end if
    end do
  end subroutine

  ! ======================= animations (§11.1), called once after the WAD is loaded =======================
  subroutine P_InitPicAnims()
    integer :: k, basepic, picnum
    sp_numanims = 0
    do k = 1, NUMANIMDEFS
      if (an_istexture(k)) then
        if (R_CheckTextureNumForName(trim(an_first(k))) == -1) cycle
        picnum = R_TextureNumForName(trim(an_last(k)))
        basepic = R_TextureNumForName(trim(an_first(k)))
      else
        if (W_CheckNumForName(trim(an_first(k))) == -1) cycle
        picnum = R_FlatNumForName(trim(an_last(k)))
        basepic = R_FlatNumForName(trim(an_first(k)))
      end if
      if (picnum - basepic + 1 < 2) &
           call I_Error('P_InitPicAnims: bad cycle from ' // trim(an_first(k)) // ' to ' // trim(an_last(k)))
      sp_numanims = sp_numanims + 1
      sp_anim_istexture(sp_numanims) = an_istexture(k)
      sp_anim_basepic(sp_numanims) = basepic
      sp_anim_picnum(sp_numanims) = picnum
      sp_anim_numpics(sp_numanims) = picnum - basepic + 1
      sp_anim_speed(sp_numanims) = max(1, an_speed(k))
    end do
    call P_InitSwitchList()
  end subroutine

  ! ======================= tic step 3 (§1, §10, §11, §12) =======================
  recursive subroutine P_UpdateSpecials()
    integer :: a, i, pic, ld, sd
    ! level timer
    if (levelTimer) then
      levelTimeCount = levelTimeCount - 1
      if (levelTimeCount == 0) call sp_ExitLevel(.false.)
    end if
    ! animated textures and flats
    do a = 1, sp_numanims
      do i = sp_anim_basepic(a), sp_anim_basepic(a) + sp_anim_numpics(a) - 1
        pic = sp_anim_basepic(a) + mod(leveltime / sp_anim_speed(a) + i, sp_anim_numpics(a))
        if (sp_anim_istexture(a)) then
          texturetranslation(i) = pic
        else
          flattranslation(i) = pic
        end if
      end do
    end do
    ! scrolling walls
    do i = 0, numlinespecials - 1
      ld = linespeciallist(i)
      if (lines(ld)%special == 48) then
        sd = lines(ld)%sidenum(0)
        sides(sd)%textureoffset = sides(sd)%textureoffset + FRACUNIT
      end if
    end do
    ! switches that return
    do i = 0, MAXBUTTONS - 1
      if (buttonlist_btimer(i) /= 0) then
        buttonlist_btimer(i) = buttonlist_btimer(i) - 1
        if (buttonlist_btimer(i) == 0) then
          sd = lines(buttonlist_line(i))%sidenum(0)
          select case (buttonlist_where(i))
          case (0)
            sides(sd)%toptexture = buttonlist_btexture(i)
          case (1)
            sides(sd)%midtexture = buttonlist_btexture(i)
          case (2)
            sides(sd)%bottomtexture = buttonlist_btexture(i)
          end select
          call S_StartSound(-2000000 - i, sfx_swtchn)
          buttonlist_line(i) = -1
          buttonlist_where(i) = 0
          buttonlist_btexture(i) = 0
          buttonlist_btimer(i) = 0
          buttonlist_sector(i) = -1
        end if
      end if
    end do
  end subroutine

  ! ======================= start of a level (§12) =======================
  subroutine P_SpawnSpecials()
    integer :: i, limit
    ! level timer
    if (timelimit > 0 .and. deathmatch /= 0) then
      levelTimer = .true.
      levelTimeCount = timelimit * 60 * TICRATE
    else
      levelTimer = .false.
    end if
    ! sectors
    do i = 0, numsectors - 1
      if (sectors(i)%special == 0) cycle
      select case (sectors(i)%special)
      case (1)
        call P_SpawnLightFlash(i)
      case (2)
        call P_SpawnStrobeFlash(i, 15, .false.)
      case (3)
        call P_SpawnStrobeFlash(i, 35, .false.)
      case (4)
        call P_SpawnStrobeFlash(i, 15, .false.)
        sectors(i)%special = 4
      case (8)
        call P_SpawnGlowingLight(i)
      case (9)
        totalsecret = totalsecret + 1
      case (10)
        call P_SpawnDoorCloseIn30(i)
      case (12)
        call P_SpawnStrobeFlash(i, 35, .true.)
      case (13)
        call P_SpawnStrobeFlash(i, 15, .true.)
      case (14)
        call P_SpawnDoorRaiseIn5Mins(i)
      case (17)
        if (gameversion /= 1) call P_SpawnFireFlicker(i)     ! chapter 16 §16.5.12
      end select
    end do
    ! scrolling walls
    limit = 64
    if (gameversion == 1) limit = 66
    numlinespecials = 0
    do i = 0, numlines - 1
      if (lines(i)%special == 48) then
        if (numlinespecials >= limit) call I_Error('Too many scrolling wall linedefs')
        linespeciallist(numlinespecials) = i
        numlinespecials = numlinespecials + 1
      end if
    end do
    ! lists and returning switches
    activeceilings = 0
    activeplats = 0
    buttonlist_line = -1
    buttonlist_where = 0
    buttonlist_btexture = 0
    buttonlist_btimer = 0
    buttonlist_sector = -1
  end subroutine

  ! ======================= standing in a special sector (§3.2) =======================
  recursive subroutine P_PlayerInSpecialSector(pnum)
    integer, intent(in) :: pnum
    integer :: mo, s, r
    logical :: hurt
    mo = players(pnum)%mo
    if (mo <= 0) return
    s = mobjs(mo)%sector
    if (mobjs(mo)%z /= sectors(s)%floorheight) return
    select case (sectors(s)%special)
    case (0)
      ! nothing (the caller normally checks this)
    case (5)
      if (players(pnum)%powers(PW_IRONFEET) == 0) then
        if (iand(leveltime, 31) == 0) call P_DamageMobj(mo, 0, 0, 10)
      end if
    case (7)
      if (players(pnum)%powers(PW_IRONFEET) == 0) then
        if (iand(leveltime, 31) == 0) call P_DamageMobj(mo, 0, 0, 5)
      end if
    case (16, 4)
      if (players(pnum)%powers(PW_IRONFEET) == 0) then
        hurt = .true.
      else
        r = P_Random()
        hurt = r < 5
      end if
      if (hurt) then
        if (iand(leveltime, 31) == 0) call P_DamageMobj(mo, 0, 0, 20)
      end if
    case (9)
      players(pnum)%secretcount = players(pnum)%secretcount + 1
      sectors(s)%special = 0
    case (11)
      players(pnum)%cheats = iand(players(pnum)%cheats, not(CF_GODMODE))
      if (iand(leveltime, 31) == 0) call P_DamageMobj(mo, 0, 0, 20)
      if (players(pnum)%health <= 10) call sp_ExitLevel(.false.)
    case default
      call I_Error('P_PlayerInSpecialSector: unknown special ' // itoa(sectors(s)%special))
    end select
  end subroutine

  ! ======================= crossing a line (§1.1) =======================
  recursive subroutine P_CrossSpecialLine(ld, side, thing)
    integer, intent(in) :: ld, side, thing
    logical :: ok, r
    integer :: sp
    sp = lines(ld)%special
    if (gameversion == 1) then                   ! chapter 16 §16.5.11
      if (sp > 98 .and. sp /= 104) return
    end if
    if (mobjs(thing)%player == 0) then
      if (gameversion /= 1) then
        select case (mobjs(thing)%type)
        case (MT_ROCKET, MT_PLASMA_SHOT, MT_BFG_SHOT, MT_IMP_SHOT, MT_CACODEMON_SHOT, MT_BARON_SHOT)
          return
        end select
      end if
      ok = .false.
      select case (sp)
      case (39, 97, 125, 126, 4, 10, 88)
        ok = .true.
      end select
      if (.not. ok) return
    end if

    select case (sp)
    ! ---- once ----
    case (2)
      r = EV_DoDoor(ld, 3); lines(ld)%special = 0
    case (3)
      r = EV_DoDoor(ld, 2); lines(ld)%special = 0
    case (4)
      r = EV_DoDoor(ld, 0); lines(ld)%special = 0
    case (5)
      r = EV_DoFloor(ld, 3); lines(ld)%special = 0
    case (6)
      r = EV_DoCeiling(ld, 4); lines(ld)%special = 0
    case (8)
      r = EV_BuildStairs(ld, 0); lines(ld)%special = 0
    case (10)
      r = EV_DoPlat(ld, 1, 0); lines(ld)%special = 0
    case (12)
      call EV_LightTurnOn(ld, 0); lines(ld)%special = 0
    case (13)
      call EV_LightTurnOn(ld, 255); lines(ld)%special = 0
    case (16)
      r = EV_DoDoor(ld, 1); lines(ld)%special = 0
    case (17)
      call EV_StartLightStrobing(ld); lines(ld)%special = 0
    case (19)
      r = EV_DoFloor(ld, 0); lines(ld)%special = 0
    case (22)
      r = EV_DoPlat(ld, 3, 0); lines(ld)%special = 0
    case (25)
      r = EV_DoCeiling(ld, 3); lines(ld)%special = 0
    case (30)
      r = EV_DoFloor(ld, 5); lines(ld)%special = 0
    case (35)
      call EV_LightTurnOn(ld, 35); lines(ld)%special = 0
    case (36)
      r = EV_DoFloor(ld, 2); lines(ld)%special = 0
    case (37)
      r = EV_DoFloor(ld, 6); lines(ld)%special = 0
    case (38)
      r = EV_DoFloor(ld, 1); lines(ld)%special = 0
    case (39)
      r = EV_Teleport(ld, side, thing); lines(ld)%special = 0
    case (40)
      r = EV_DoCeiling(ld, 1)
      r = EV_DoFloor(ld, 1)
      lines(ld)%special = 0
    case (44)
      r = EV_DoCeiling(ld, 2); lines(ld)%special = 0
    case (52)
      call sp_ExitLevel(.false.)
    case (53)
      r = EV_DoPlat(ld, 0, 0); lines(ld)%special = 0
    case (54)
      call EV_StopPlat(ld); lines(ld)%special = 0
    case (56)
      r = EV_DoFloor(ld, 9); lines(ld)%special = 0
    case (57)
      r = EV_CeilingCrushStop(ld); lines(ld)%special = 0
    case (58)
      r = EV_DoFloor(ld, 7); lines(ld)%special = 0
    case (59)
      r = EV_DoFloor(ld, 8); lines(ld)%special = 0
    case (104)
      call EV_TurnTagLightsOff(ld); lines(ld)%special = 0
    case (108)
      r = EV_DoDoor(ld, 5); lines(ld)%special = 0
    case (109)
      r = EV_DoDoor(ld, 6); lines(ld)%special = 0
    case (100)
      r = EV_BuildStairs(ld, 1); lines(ld)%special = 0
    case (110)
      r = EV_DoDoor(ld, 7); lines(ld)%special = 0
    case (119)
      r = EV_DoFloor(ld, 4); lines(ld)%special = 0
    case (121)
      r = EV_DoPlat(ld, 4, 0); lines(ld)%special = 0
    case (124)
      call sp_ExitLevel(.true.)
    case (125)
      if (mobjs(thing)%player == 0) then
        r = EV_Teleport(ld, side, thing); lines(ld)%special = 0
      end if
    case (130)
      r = EV_DoFloor(ld, 10); lines(ld)%special = 0
    case (141)
      r = EV_DoCeiling(ld, 5); lines(ld)%special = 0
    ! ---- again ----
    case (72)
      r = EV_DoCeiling(ld, 2)
    case (73)
      r = EV_DoCeiling(ld, 3)
    case (74)
      r = EV_CeilingCrushStop(ld)
    case (75)
      r = EV_DoDoor(ld, 2)
    case (76)
      r = EV_DoDoor(ld, 1)
    case (77)
      r = EV_DoCeiling(ld, 4)
    case (79)
      call EV_LightTurnOn(ld, 35)
    case (80)
      call EV_LightTurnOn(ld, 0)
    case (81)
      call EV_LightTurnOn(ld, 255)
    case (82)
      r = EV_DoFloor(ld, 1)
    case (83)
      r = EV_DoFloor(ld, 0)
    case (84)
      r = EV_DoFloor(ld, 6)
    case (86)
      r = EV_DoDoor(ld, 3)
    case (87)
      r = EV_DoPlat(ld, 0, 0)
    case (88)
      r = EV_DoPlat(ld, 1, 0)
    case (89)
      call EV_StopPlat(ld)
    case (90)
      r = EV_DoDoor(ld, 0)
    case (91)
      r = EV_DoFloor(ld, 3)
    case (92)
      r = EV_DoFloor(ld, 7)
    case (93)
      r = EV_DoFloor(ld, 8)
    case (94)
      r = EV_DoFloor(ld, 9)
    case (95)
      r = EV_DoPlat(ld, 3, 0)
    case (96)
      r = EV_DoFloor(ld, 5)
    case (97)
      r = EV_Teleport(ld, side, thing)
    case (98)
      r = EV_DoFloor(ld, 2)
    case (105)
      r = EV_DoDoor(ld, 5)
    case (106)
      r = EV_DoDoor(ld, 6)
    case (107)
      r = EV_DoDoor(ld, 7)
    case (120)
      r = EV_DoPlat(ld, 4, 0)
    case (126)
      if (mobjs(thing)%player == 0) r = EV_Teleport(ld, side, thing)
    case (128)
      r = EV_DoFloor(ld, 4)
    case (129)
      r = EV_DoFloor(ld, 10)
    end select
  end subroutine

  ! ======================= shooting a line (§1.3) =======================
  recursive subroutine P_ShootSpecialLine(thing, ld)
    integer, intent(in) :: thing, ld
    logical :: r
    if (mobjs(thing)%player == 0) then
      if (lines(ld)%special /= 46) return
    end if
    select case (lines(ld)%special)
    case (24)
      r = EV_DoFloor(ld, 3)
      call P_ChangeSwitchTexture(ld, .false.)
    case (46)
      r = EV_DoDoor(ld, 3)
      call P_ChangeSwitchTexture(ld, .true.)
    case (47)
      r = EV_DoPlat(ld, 3, 0)
      call P_ChangeSwitchTexture(ld, .false.)
    end select
  end subroutine

  ! ======================= using a line (§1.2) =======================
  recursive logical function P_UseSpecialLine(thing, ld, side) result(res)
    integer, intent(in) :: thing, ld, side
    res = .false.
    if (side /= 0) then
      if (lines(ld)%special /= 124) return
    end if
    if (mobjs(thing)%player == 0) then
      if (iand(lines(ld)%flags, ML_SECRET) /= 0) return
      select case (lines(ld)%special)
      case (1, 32, 33, 34)
      case default
        return
      end select
    end if
    res = .true.

    select case (lines(ld)%special)
    ! ---- direct doors ----
    case (1, 26, 27, 28, 31, 32, 33, 34, 117, 118)
      call EV_VerticalDoor(ld, thing)
    ! ---- switches, once ----
    case (7)
      if (EV_BuildStairs(ld, 0)) call P_ChangeSwitchTexture(ld, .false.)
    case (9)
      if (EV_DoDonut(ld)) call P_ChangeSwitchTexture(ld, .false.)
    case (11)
      call P_ChangeSwitchTexture(ld, .false.)
      call sp_ExitLevel(.false.)
    case (14)
      if (EV_DoPlat(ld, 2, 32)) call P_ChangeSwitchTexture(ld, .false.)
    case (15)
      if (EV_DoPlat(ld, 2, 24)) call P_ChangeSwitchTexture(ld, .false.)
    case (18)
      if (EV_DoFloor(ld, 4)) call P_ChangeSwitchTexture(ld, .false.)
    case (20)
      if (EV_DoPlat(ld, 3, 0)) call P_ChangeSwitchTexture(ld, .false.)
    case (21)
      if (EV_DoPlat(ld, 1, 0)) call P_ChangeSwitchTexture(ld, .false.)
    case (23)
      if (EV_DoFloor(ld, 1)) call P_ChangeSwitchTexture(ld, .false.)
    case (29)
      if (EV_DoDoor(ld, 0)) call P_ChangeSwitchTexture(ld, .false.)
    case (41)
      if (EV_DoCeiling(ld, 0)) call P_ChangeSwitchTexture(ld, .false.)
    case (71)
      if (EV_DoFloor(ld, 2)) call P_ChangeSwitchTexture(ld, .false.)
    case (49)
      if (EV_DoCeiling(ld, 3)) call P_ChangeSwitchTexture(ld, .false.)
    case (50)
      if (EV_DoDoor(ld, 2)) call P_ChangeSwitchTexture(ld, .false.)
    case (51)
      call P_ChangeSwitchTexture(ld, .false.)
      call sp_ExitLevel(.true.)
    case (55)
      if (EV_DoFloor(ld, 9)) call P_ChangeSwitchTexture(ld, .false.)
    case (101)
      if (EV_DoFloor(ld, 3)) call P_ChangeSwitchTexture(ld, .false.)
    case (102)
      if (EV_DoFloor(ld, 0)) call P_ChangeSwitchTexture(ld, .false.)
    case (103)
      if (EV_DoDoor(ld, 3)) call P_ChangeSwitchTexture(ld, .false.)
    case (111)
      if (EV_DoDoor(ld, 5)) call P_ChangeSwitchTexture(ld, .false.)
    case (112)
      if (EV_DoDoor(ld, 6)) call P_ChangeSwitchTexture(ld, .false.)
    case (113)
      if (EV_DoDoor(ld, 7)) call P_ChangeSwitchTexture(ld, .false.)
    case (122)
      if (EV_DoPlat(ld, 4, 0)) call P_ChangeSwitchTexture(ld, .false.)
    case (127)
      if (EV_BuildStairs(ld, 1)) call P_ChangeSwitchTexture(ld, .false.)
    case (131)
      if (EV_DoFloor(ld, 10)) call P_ChangeSwitchTexture(ld, .false.)
    case (133, 135, 137)
      if (EV_DoLockedDoor(ld, 6, thing)) call P_ChangeSwitchTexture(ld, .false.)
    case (140)
      if (EV_DoFloor(ld, 12)) call P_ChangeSwitchTexture(ld, .false.)
    ! ---- buttons, again ----
    case (42)
      if (EV_DoDoor(ld, 2)) call P_ChangeSwitchTexture(ld, .true.)
    case (43)
      if (EV_DoCeiling(ld, 0)) call P_ChangeSwitchTexture(ld, .true.)
    case (45)
      if (EV_DoFloor(ld, 0)) call P_ChangeSwitchTexture(ld, .true.)
    case (60)
      if (EV_DoFloor(ld, 1)) call P_ChangeSwitchTexture(ld, .true.)
    case (61)
      if (EV_DoDoor(ld, 3)) call P_ChangeSwitchTexture(ld, .true.)
    case (62)
      if (EV_DoPlat(ld, 1, 1)) call P_ChangeSwitchTexture(ld, .true.)
    case (63)
      if (EV_DoDoor(ld, 0)) call P_ChangeSwitchTexture(ld, .true.)
    case (64)
      if (EV_DoFloor(ld, 3)) call P_ChangeSwitchTexture(ld, .true.)
    case (66)
      if (EV_DoPlat(ld, 2, 24)) call P_ChangeSwitchTexture(ld, .true.)
    case (67)
      if (EV_DoPlat(ld, 2, 32)) call P_ChangeSwitchTexture(ld, .true.)
    case (65)
      if (EV_DoFloor(ld, 9)) call P_ChangeSwitchTexture(ld, .true.)
    case (68)
      if (EV_DoPlat(ld, 3, 0)) call P_ChangeSwitchTexture(ld, .true.)
    case (69)
      if (EV_DoFloor(ld, 4)) call P_ChangeSwitchTexture(ld, .true.)
    case (70)
      if (EV_DoFloor(ld, 2)) call P_ChangeSwitchTexture(ld, .true.)
    case (99, 134, 136)
      if (EV_DoLockedDoor(ld, 6, thing)) call P_ChangeSwitchTexture(ld, .true.)
    case (114)
      if (EV_DoDoor(ld, 5)) call P_ChangeSwitchTexture(ld, .true.)
    case (115)
      if (EV_DoDoor(ld, 6)) call P_ChangeSwitchTexture(ld, .true.)
    case (116)
      if (EV_DoDoor(ld, 7)) call P_ChangeSwitchTexture(ld, .true.)
    case (123)
      if (EV_DoPlat(ld, 4, 0)) call P_ChangeSwitchTexture(ld, .true.)
    case (132)
      if (EV_DoFloor(ld, 10)) call P_ChangeSwitchTexture(ld, .true.)
    case (138)
      call EV_LightTurnOn(ld, 255)
      call P_ChangeSwitchTexture(ld, .true.)
    case (139)
      call EV_LightTurnOn(ld, 35)
      call P_ChangeSwitchTexture(ld, .true.)
    end select
  end function
