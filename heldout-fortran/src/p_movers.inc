  ! ===== doors, floors, ceilings, platforms, lights (chapter 08 §3, §7-§11) =====
  subroutine remove_thinker(s)
    type(special_t), target :: s
    s%th%func = TH_REMOVED
  end subroutine

  integer function T_MovePlane(sec, speed, dest, crush, ceil, dir) result(r)
    integer, intent(in) :: sec, speed, dest, crush, dir
    logical, intent(in) :: ceil
    integer :: lastpos
    logical :: f
    r = mpOk
    if (.not. ceil) then
      lastpos = sectors(sec)%floorheight
      if (dir == -1) then
        if (lastpos - speed < dest) then
          sectors(sec)%floorheight = dest
          if (P_ChangeSector(sec, crush)) then
            sectors(sec)%floorheight = lastpos; f = P_ChangeSector(sec, crush)
          end if
          r = mpPastdest
        else
          sectors(sec)%floorheight = lastpos - speed
          if (P_ChangeSector(sec, crush)) then
            sectors(sec)%floorheight = lastpos; f = P_ChangeSector(sec, crush)
            r = mpCrushed
          end if
        end if
      else if (dir == 1) then
        if (lastpos + speed > dest) then
          sectors(sec)%floorheight = dest
          if (P_ChangeSector(sec, crush)) then
            sectors(sec)%floorheight = lastpos; f = P_ChangeSector(sec, crush)
          end if
          r = mpPastdest
        else
          sectors(sec)%floorheight = lastpos + speed
          if (P_ChangeSector(sec, crush)) then
            r = mpCrushed
            if (crush == 1) return
            sectors(sec)%floorheight = lastpos; f = P_ChangeSector(sec, crush)
          end if
        end if
      end if
    else
      lastpos = sectors(sec)%ceilingheight
      if (dir == -1) then
        if (lastpos - speed < dest) then
          sectors(sec)%ceilingheight = dest
          if (P_ChangeSector(sec, crush)) then
            sectors(sec)%ceilingheight = lastpos; f = P_ChangeSector(sec, crush)
          end if
          r = mpPastdest
        else
          sectors(sec)%ceilingheight = lastpos - speed
          if (P_ChangeSector(sec, crush)) then
            r = mpCrushed
            if (crush == 1) return
            sectors(sec)%ceilingheight = lastpos; f = P_ChangeSector(sec, crush)
          end if
        end if
      else if (dir == 1) then
        if (lastpos + speed > dest) then
          sectors(sec)%ceilingheight = dest
          if (P_ChangeSector(sec, crush)) then
            sectors(sec)%ceilingheight = lastpos; f = P_ChangeSector(sec, crush)
          end if
          r = mpPastdest
        else
          sectors(sec)%ceilingheight = lastpos + speed
          f = P_ChangeSector(sec, crush)
        end if
      end if
    end if
  end function

  ! ---- doors ----
  subroutine T_VerticalDoor(d)
    type(special_t), target :: d
    integer :: res
    select case (d%direction)
    case (0)
      d%topcountdown = d%topcountdown - 1
      if (d%topcountdown /= 0) return
      select case (d%type)
      case (dBlazeRaise); d%direction = -1; call S_StartSectorSound(d%sector, sfx_bdcls)
      case (dNormal); d%direction = -1; call S_StartSectorSound(d%sector, sfx_dorcls)
      case (dClose30ThenOpen); d%direction = 1; call S_StartSectorSound(d%sector, sfx_doropn)
      end select
    case (2)
      d%topcountdown = d%topcountdown - 1
      if (d%topcountdown /= 0) return
      if (d%type == dRaiseIn5) then
        d%direction = 1; d%type = dNormal
        call S_StartSectorSound(d%sector, sfx_doropn)
      end if
    case (-1)
      res = T_MovePlane(d%sector, d%speed, sectors(d%sector)%floorheight, 0, .true., -1)
      if (res == mpPastdest) then
        select case (d%type)
        case (dBlazeRaise, dBlazeClose)
          sectors(d%sector)%specialdata => null(); call remove_thinker(d)
          call S_StartSectorSound(d%sector, sfx_bdcls)
        case (dNormal, dClose)
          sectors(d%sector)%specialdata => null(); call remove_thinker(d)
        case (dClose30ThenOpen)
          d%direction = 0; d%topcountdown = 35*30
        end select
      else if (res == mpCrushed) then
        if (d%type /= dBlazeClose .and. d%type /= dClose) then
          d%direction = 1
          call S_StartSectorSound(d%sector, sfx_doropn)
        end if
      end if
    case (1)
      res = T_MovePlane(d%sector, d%speed, d%topheight, 0, .true., 1)
      if (res == mpPastdest) then
        select case (d%type)
        case (dBlazeRaise, dNormal); d%direction = 0; d%topcountdown = d%topwait
        case (dClose30ThenOpen, dBlazeOpen, dOpen)
          sectors(d%sector)%specialdata => null(); call remove_thinker(d)
        end select
      end if
    end select
  end subroutine

  logical function EV_DoDoor(li, t) result(r)
    integer, intent(in) :: li, t
    type(special_t), pointer :: d
    integer :: s
    r = .false.
    s = -1
    do
      s = P_FindSectorFromLineTag(li, s)
      if (s < 0) exit
      if (associated(sectors(s)%specialdata)) cycle
      r = .true.
      d => new_special(TH_DOOR, s)
      sectors(s)%specialdata => d
      d%type = t
      d%topwait = 150
      d%speed = 2*FRACUNIT
      select case (t)
      case (dBlazeClose)
        d%topheight = P_FindLowestCeilingSurrounding(s) - 4*FRACUNIT
        d%direction = -1; d%speed = 8*FRACUNIT
        call S_StartSectorSound(s, sfx_bdcls)
      case (dClose)
        d%topheight = P_FindLowestCeilingSurrounding(s) - 4*FRACUNIT
        d%direction = -1
        call S_StartSectorSound(s, sfx_dorcls)
      case (dClose30ThenOpen)
        d%topheight = sectors(s)%ceilingheight
        d%direction = -1
        call S_StartSectorSound(s, sfx_dorcls)
      case (dBlazeRaise, dBlazeOpen)
        d%direction = 1
        d%topheight = P_FindLowestCeilingSurrounding(s) - 4*FRACUNIT
        d%speed = 8*FRACUNIT
        if (d%topheight /= sectors(s)%ceilingheight) call S_StartSectorSound(s, sfx_bdopn)
      case (dNormal, dOpen)
        d%direction = 1
        d%topheight = P_FindLowestCeilingSurrounding(s) - 4*FRACUNIT
        if (d%topheight /= sectors(s)%ceilingheight) call S_StartSectorSound(s, sfx_doropn)
      end select
    end do
  end function

  subroutine EV_VerticalDoor(li, thing)
    integer, intent(in) :: li
    type(mobj_t), target :: thing
    type(special_t), pointer :: d
    integer :: s, sp, k
    sp = lines(li)%special
    k = -1
    select case (sp)
    case (26, 32); k = it_bluecard
    case (27, 34); k = it_yellowcard
    case (28, 33); k = it_redcard
    end select
    if (k >= 0) then
      if (thing%player < 0) return
      if (.not. (players(thing%player)%cards(k) .or. players(thing%player)%cards(k+3))) then
        select case (k)
        case (it_bluecard); call set_message(thing%player, strtab(str_PD_BLUEK))
        case (it_yellowcard); call set_message(thing%player, strtab(str_PD_YELLOWK))
        case (it_redcard); call set_message(thing%player, strtab(str_PD_REDK))
        end select
        call S_StartGlobal(sfx_oof)
        return
      end if
    end if
    if (lines(li)%sidenum(1) < 0) call I_Error('EV_VerticalDoor: DR special type on 1-sided linedef')
    s = sides(lines(li)%sidenum(1))%sector
    d => sectors(s)%specialdata
    if (associated(d)) then
      select case (sp)
      case (1, 26, 27, 28, 117)
        ! the original reads any mover as a door: 'direction' aliases other fields
        select case (d%kind)
        case (TH_DOOR); call reuse(d%direction)
        case (TH_FLOOR); call reuse(d%newspecial)
        case (TH_CEILING); call reuse(d%speed)
        case (TH_PLAT); call reuse(d%wait)
        end select
        return
      end select
    end if
    if (sp == 117 .or. sp == 118) then
      call S_StartSectorSound(s, sfx_bdopn)
    else
      call S_StartSectorSound(s, sfx_doropn)
    end if
    d => new_special(TH_DOOR, s)
    sectors(s)%specialdata => d
    d%direction = 1; d%speed = 2*FRACUNIT; d%topwait = 150
    select case (sp)
    case (1, 26:28); d%type = dNormal
    case (31:34); d%type = dOpen; lines(li)%special = 0
    case (117); d%type = dBlazeRaise; d%speed = 8*FRACUNIT
    case (118); d%type = dBlazeOpen; d%speed = 8*FRACUNIT; lines(li)%special = 0
    end select
    d%topheight = P_FindLowestCeilingSurrounding(s) - 4*FRACUNIT
  contains
    subroutine reuse(dir)
      integer, intent(inout) :: dir
      if (dir == -1) then
        dir = 1
      else
        if (thing%player < 0) return
        dir = -1
      end if
    end subroutine
  end subroutine

  logical function EV_DoLockedDoor(li, t, thing) result(r)
    integer, intent(in) :: li, t
    type(mobj_t), target :: thing
    integer :: k, m
    r = .false.
    if (thing%player < 0) return
    k = -1; m = 0
    select case (lines(li)%special)
    case (99, 133); k = it_bluecard; m = str_PD_BLUEO
    case (134, 135); k = it_redcard; m = str_PD_REDO
    case (136, 137); k = it_yellowcard; m = str_PD_YELLOWO
    end select
    if (k >= 0) then
      if (.not. (players(thing%player)%cards(k) .or. players(thing%player)%cards(k+3))) then
        call set_message(thing%player, strtab(m))
        call S_StartGlobal(sfx_oof)
        return
      end if
    end if
    r = EV_DoDoor(li, t)
  end function

  subroutine P_SpawnDoorCloseIn30(s)
    integer, intent(in) :: s
    type(special_t), pointer :: d
    d => new_special(TH_DOOR, s)
    sectors(s)%specialdata => d
    sectors(s)%special = 0
    d%direction = 0; d%type = dNormal; d%speed = 2*FRACUNIT; d%topcountdown = 30*35
  end subroutine
  subroutine P_SpawnDoorRaiseIn5Mins(s)
    integer, intent(in) :: s
    type(special_t), pointer :: d
    d => new_special(TH_DOOR, s)
    sectors(s)%specialdata => d
    sectors(s)%special = 0
    d%direction = 2; d%type = dRaiseIn5; d%speed = 2*FRACUNIT
    d%topheight = P_FindLowestCeilingSurrounding(s) - 4*FRACUNIT
    d%topwait = 150; d%topcountdown = 5*60*35
  end subroutine

  ! ---- floors ----
  subroutine T_MoveFloor(f)
    type(special_t), target :: f
    integer :: res, s
    s = f%sector
    res = T_MovePlane(s, f%speed, f%floordestheight, f%crush, .false., f%direction)
    if (iand(leveltime, 7) == 0) call S_StartSectorSound(s, sfx_stnmov)
    if (res == mpPastdest) then
      sectors(s)%specialdata => null()
      if ((f%direction == 1 .and. f%type == donutRaise) .or. (f%direction == -1 .and. f%type == lowerAndChange)) then
        sectors(s)%special = f%newspecial
        sectors(s)%floorpic = f%texture
      end if
      call remove_thinker(f)
      if (gameversion > exe_doom_1_2) call S_StartSectorSound(s, sfx_pstop)
    end if
  end subroutine

  logical function EV_DoFloor(li, t) result(r)
    integer, intent(in) :: li, t
    type(special_t), pointer :: f
    integer :: s, i, l, k, sd, sec, minsize
    r = .false.
    s = -1
    do
      s = P_FindSectorFromLineTag(li, s)
      if (s < 0) exit
      if (associated(sectors(s)%specialdata)) cycle
      r = .true.
      f => new_special(TH_FLOOR, s)
      sectors(s)%specialdata => f
      f%type = t; f%crush = 0
      f%direction = 1; f%speed = FRACUNIT
      select case (t)
      case (lowerFloor)
        f%direction = -1
        f%floordestheight = P_FindHighestFloorSurrounding(s)
      case (lowerFloorToLowest)
        f%direction = -1
        f%floordestheight = P_FindLowestFloorSurrounding(s)
      case (turboLower)
        f%direction = -1; f%speed = 4*FRACUNIT
        f%floordestheight = P_FindHighestFloorSurrounding(s)
        if (gameversion <= exe_doom_1_2 .or. f%floordestheight /= sectors(s)%floorheight) &
          f%floordestheight = f%floordestheight + 8*FRACUNIT
      case (raiseFloor, raiseFloorCrush)
        f%floordestheight = min(P_FindLowestCeilingSurrounding(s), sectors(s)%ceilingheight)
        if (t == raiseFloorCrush) then
          f%crush = 1
          f%floordestheight = f%floordestheight - 8*FRACUNIT
        end if
      case (raiseFloorTurbo)
        f%speed = 4*FRACUNIT
        f%floordestheight = P_FindNextHighestFloor(s, sectors(s)%floorheight)
      case (raiseFloorToNearest)
        f%floordestheight = P_FindNextHighestFloor(s, sectors(s)%floorheight)
      case (raiseFloor24); f%floordestheight = sectors(s)%floorheight + 24*FRACUNIT
      case (raiseFloor512); f%floordestheight = sectors(s)%floorheight + 512*FRACUNIT
      case (raiseFloor24AndChange)
        f%floordestheight = sectors(s)%floorheight + 24*FRACUNIT
        sectors(s)%floorpic = sectors(lines(li)%front)%floorpic
        sectors(s)%special = sectors(lines(li)%front)%special
      case (raiseToTexture)
        minsize = MAXINT
        do i = 0, sectors(s)%linecount-1
          l = sec_line(s, i)
          if (iand(lines(l)%flags, ML_TWOSIDED) == 0) cycle
          do k = 0, 1
            sd = lines(l)%sidenum(k)
            if (sd < 0) cycle
            if (sides(sd)%bottomtexture >= 0) minsize = min(minsize, textureheight(sides(sd)%bottomtexture))
          end do
        end do
        f%floordestheight = sectors(s)%floorheight + minsize
      case (lowerAndChange)
        f%direction = -1
        f%floordestheight = P_FindLowestFloorSurrounding(s)
        f%texture = sectors(s)%floorpic
        sec = s
        i = 0
        do while (i < sectors(sec)%linecount)
          if (sectors(s)%firstline + i >= totallines) exit
          l = sec_line(s, i)
          if (iand(lines(l)%flags, ML_TWOSIDED) /= 0 .and. lines(l)%sidenum(1) >= 0) then
            if (sides(lines(l)%sidenum(0))%sector == s) then
              sec = sides(lines(l)%sidenum(1))%sector
            else
              sec = sides(lines(l)%sidenum(0))%sector
            end if
            if (gameversion < exe_doom_1_5 .or. sectors(sec)%floorheight == f%floordestheight) then
              f%texture = sectors(sec)%floorpic
              f%newspecial = sectors(sec)%special
              exit
            end if
          end if
          i = i + 1
        end do
      end select
    end do
  end function

  logical function EV_BuildStairs(li, turbo) result(r)
    integer, intent(in) :: li
    logical, intent(in) :: turbo
    type(special_t), pointer :: f
    integer :: s, speed, stairsize, height, texture, i, l, t
    logical :: ok
    r = .false.
    speed = merge(4*FRACUNIT, FRACUNIT/4, turbo)
    stairsize = merge(16*FRACUNIT, 8*FRACUNIT, turbo)
    s = -1
    do
      s = P_FindSectorFromLineTag(li, s)
      if (s < 0) exit
      if (associated(sectors(s)%specialdata)) cycle
      r = .true.
      height = sectors(s)%floorheight + stairsize
      texture = sectors(s)%floorpic
      call mk(s)
      do
        ok = .false.
        do i = 0, sectors(s)%linecount-1
          l = sec_line(s, i)
          if (iand(lines(l)%flags, ML_TWOSIDED) == 0) cycle
          if (lines(l)%front /= s) cycle
          t = lines(l)%back
          if (t < 0) cycle
          if (sectors(t)%floorpic /= texture) cycle
          height = height + stairsize
          if (associated(sectors(t)%specialdata)) cycle
          s = t
          call mk(s)
          ok = .true.
          exit
        end do
        if (.not. ok) exit
      end do
    end do
  contains
    subroutine mk(q)
      integer, intent(in) :: q
      f => new_special(TH_FLOOR, q)
      sectors(q)%specialdata => f
      f%direction = 1; f%speed = speed; f%floordestheight = height
      f%type = lowerFloor; f%crush = 10
    end subroutine
  end function

  logical function EV_DoDonut(li) result(r)
    integer, intent(in) :: li
    type(special_t), pointer :: f
    integer :: s1, s2, s3, i, s3h, s3p
    r = .false.
    s1 = -1
    do
      s1 = P_FindSectorFromLineTag(li, s1)
      if (s1 < 0) exit
      if (associated(sectors(s1)%specialdata)) cycle
      r = .true.
      s2 = getNextSector(sec_line(s1, 0), s1)
      if (s2 < 0) exit                                   ! reference warns and stops
      do i = 0, sectors(s2)%linecount-1
        s3 = lines(sec_line(s2, i))%back
        if (s3 == s1) cycle
        if (s3 < 0) exit                                 ! one-sided ring line: no donut (ch13 #23)
        s3h = sectors(s3)%floorheight; s3p = sectors(s3)%floorpic
        f => new_special(TH_FLOOR, s2)
        sectors(s2)%specialdata => f
        f%type = donutRaise; f%direction = 1; f%speed = FRACUNIT/2
        f%texture = s3p; f%floordestheight = s3h
        f => new_special(TH_FLOOR, s1)
        sectors(s1)%specialdata => f
        f%type = lowerFloor; f%direction = -1; f%speed = FRACUNIT/2
        f%floordestheight = s3h
        exit
      end do
    end do
  end function

  ! ---- ceilings ----
  subroutine T_MoveCeiling(c)
    type(special_t), target :: c
    integer :: res, s
    s = c%sector
    if (c%direction == 1) then
      res = T_MovePlane(s, c%speed, c%topheight, 0, .true., 1)
      if (iand(leveltime, 7) == 0 .and. c%type /= silentCrushAndRaise) call S_StartSectorSound(s, sfx_stnmov)
      if (res == mpPastdest) then
        select case (c%type)
        case (raiseToHighest); call P_RemoveActiveCeiling(c)
        case (silentCrushAndRaise); call S_StartSectorSound(s, sfx_pstop); c%direction = -1
        case (fastCrushAndRaise, crushAndRaise); c%direction = -1
        end select
      end if
    else if (c%direction == -1) then
      res = T_MovePlane(s, c%speed, c%bottomheight, c%crush, .true., -1)
      if (iand(leveltime, 7) == 0 .and. c%type /= silentCrushAndRaise) call S_StartSectorSound(s, sfx_stnmov)
      if (res == mpPastdest) then
        select case (c%type)
        case (silentCrushAndRaise); call S_StartSectorSound(s, sfx_pstop); c%speed = FRACUNIT; c%direction = 1
        case (crushAndRaise); c%speed = FRACUNIT; c%direction = 1
        case (fastCrushAndRaise); c%direction = 1
        case (lowerAndCrush, lowerToFloor); call P_RemoveActiveCeiling(c)
        end select
      else if (res == mpCrushed) then
        if (c%type == silentCrushAndRaise .or. c%type == crushAndRaise .or. c%type == lowerAndCrush) c%speed = FRACUNIT/8
      end if
    end if
  end subroutine

  logical function EV_DoCeiling(li, t) result(r)
    integer, intent(in) :: li, t
    type(special_t), pointer :: c
    integer :: s, i
    r = .false.
    if (t == fastCrushAndRaise .or. t == silentCrushAndRaise .or. t == crushAndRaise) then
      do i = 0, MAXCEILINGS-1
        c => activeceilings(i)%p
        if (.not. associated(c)) cycle
        if (c%tag == lines(li)%tag .and. c%direction == 0) then
          c%direction = c%olddirection
          c%th%func = TH_CEILING
        end if
      end do
    end if
    s = -1
    do
      s = P_FindSectorFromLineTag(li, s)
      if (s < 0) exit
      if (associated(sectors(s)%specialdata)) cycle
      r = .true.
      c => new_special(TH_CEILING, s)
      sectors(s)%specialdata => c
      c%direction = -1; c%speed = FRACUNIT
      select case (t)
      case (fastCrushAndRaise, silentCrushAndRaise, crushAndRaise)
        c%crush = 1
        c%topheight = sectors(s)%ceilingheight
        c%bottomheight = sectors(s)%floorheight + 8*FRACUNIT
        if (t == fastCrushAndRaise) c%speed = 2*FRACUNIT
      case (lowerAndCrush); c%bottomheight = sectors(s)%floorheight + 8*FRACUNIT
      case (lowerToFloor); c%bottomheight = sectors(s)%floorheight
      case (raiseToHighest)
        c%topheight = P_FindHighestCeilingSurrounding(s)
        c%direction = 1
      end select
      c%tag = sectors(s)%tag
      c%type = t
      do i = 0, MAXCEILINGS-1
        if (.not. associated(activeceilings(i)%p)) then
          activeceilings(i)%p => c
          exit
        end if
      end do
    end do
  end function

  subroutine P_RemoveActiveCeiling(c)
    type(special_t), target :: c
    integer :: i
    do i = 0, MAXCEILINGS-1
      if (associated(activeceilings(i)%p, c)) then
        sectors(c%sector)%specialdata => null()
        call remove_thinker(c)
        activeceilings(i)%p => null()
        return
      end if
    end do
  end subroutine

  logical function EV_CeilingCrushStop(li) result(r)
    integer, intent(in) :: li
    type(special_t), pointer :: c
    integer :: i
    r = .false.
    do i = 0, MAXCEILINGS-1
      c => activeceilings(i)%p
      if (.not. associated(c)) cycle
      if (c%tag == lines(li)%tag .and. c%direction /= 0) then
        c%olddirection = c%direction
        c%th%func = TH_NULL
        c%direction = 0
        r = .true.
      end if
    end do
  end function

  ! ---- platforms ----
  subroutine T_PlatRaise(p)
    type(special_t), target :: p
    integer :: res, s
    s = p%sector
    select case (p%status)
    case (plUp)
      res = T_MovePlane(s, p%speed, p%high, p%crush, .false., 1)
      if ((p%type == raiseAndChange .or. p%type == raiseToNearestAndChange) .and. iand(leveltime, 7) == 0) &
        call S_StartSectorSound(s, sfx_stnmov)
      if (res == mpCrushed .and. p%crush == 0) then
        p%count = p%wait; p%status = plDown
        call S_StartSectorSound(s, sfx_pstart)
      else if (res == mpPastdest) then
        p%count = p%wait; p%status = plWaiting
        call S_StartSectorSound(s, sfx_pstop)
        select case (p%type)
        case (blazeDWUS, downWaitUpStay, raiseAndChange); call P_RemoveActivePlat(p)
        case (raiseToNearestAndChange); if (gameversion > exe_doom_1_2) call P_RemoveActivePlat(p)
        end select
      end if
    case (plDown)
      res = T_MovePlane(s, p%speed, p%low, 0, .false., -1)
      if (res == mpPastdest) then
        p%count = p%wait; p%status = plWaiting
        call S_StartSectorSound(s, sfx_pstop)
      end if
    case (plWaiting)
      p%count = p%count - 1
      if (p%count == 0) then
        p%status = merge(plUp, plDown, sectors(s)%floorheight == p%low)
        call S_StartSectorSound(s, sfx_pstart)
      end if
    end select
  end subroutine

  logical function EV_DoPlat(li, t, amount) result(r)
    integer, intent(in) :: li, t, amount
    type(special_t), pointer :: p
    integer :: s, i
    r = .false.
    if (t == perpetualRaise) then
      do i = 0, MAXPLATS-1
        p => activeplats(i)%p
        if (.not. associated(p)) cycle
        if (p%tag == lines(li)%tag .and. p%status == plStasis) then
          p%status = p%oldstatus
          p%th%func = TH_PLAT
        end if
      end do
    end if
    s = -1
    do
      s = P_FindSectorFromLineTag(li, s)
      if (s < 0) exit
      if (associated(sectors(s)%specialdata)) cycle
      r = .true.
      p => new_special(TH_PLAT, s)
      p%type = t
      sectors(s)%specialdata => p
      p%tag = lines(li)%tag
      select case (t)
      case (raiseToNearestAndChange)
        p%speed = FRACUNIT/2
        sectors(s)%floorpic = sectors(sides(lines(li)%sidenum(0))%sector)%floorpic
        p%high = P_FindNextHighestFloor(s, sectors(s)%floorheight)
        p%status = plUp
        sectors(s)%special = 0
        call S_StartSectorSound(s, sfx_stnmov)
      case (raiseAndChange)
        p%speed = FRACUNIT/2
        sectors(s)%floorpic = sectors(sides(lines(li)%sidenum(0))%sector)%floorpic
        p%high = sectors(s)%floorheight + amount*FRACUNIT
        p%status = plUp
        call S_StartSectorSound(s, sfx_stnmov)
      case (downWaitUpStay, blazeDWUS)
        p%speed = merge(4, 8, t == downWaitUpStay)*FRACUNIT
        p%low = min(P_FindLowestFloorSurrounding(s), sectors(s)%floorheight)
        p%high = sectors(s)%floorheight
        p%wait = 105; p%status = plDown
        call S_StartSectorSound(s, sfx_pstart)
      case (perpetualRaise)
        p%speed = FRACUNIT
        p%low = min(P_FindLowestFloorSurrounding(s), sectors(s)%floorheight)
        p%high = max(P_FindHighestFloorSurrounding(s), sectors(s)%floorheight)
        p%wait = 105
        p%status = iand(P_Random(), 1)
        call S_StartSectorSound(s, sfx_pstart)
      end select
      do i = 0, MAXPLATS
        if (i == MAXPLATS) call I_Error('P_AddActivePlat: no more plats!')
        if (.not. associated(activeplats(i)%p)) exit
      end do
      activeplats(i)%p => p
    end do
  end function

  subroutine P_RemoveActivePlat(p)
    type(special_t), target :: p
    integer :: i
    do i = 0, MAXPLATS-1
      if (associated(activeplats(i)%p, p)) then
        sectors(p%sector)%specialdata => null()
        call remove_thinker(p)
        activeplats(i)%p => null()
        return
      end if
    end do
    call I_Error('P_RemoveActivePlat: can''t find plat!')
  end subroutine

  subroutine EV_StopPlat(li)
    integer, intent(in) :: li
    type(special_t), pointer :: p
    integer :: i
    do i = 0, MAXPLATS-1
      p => activeplats(i)%p
      if (.not. associated(p)) cycle
      if (p%status /= plStasis .and. p%tag == lines(li)%tag) then
        p%oldstatus = p%status
        p%status = plStasis
        p%th%func = TH_NULL
      end if
    end do
  end subroutine

  ! ---- lights ----
  subroutine P_SpawnFireFlicker(s)
    integer, intent(in) :: s
    type(special_t), pointer :: f
    sectors(s)%special = 0
    f => new_special(TH_FLICKER, s)
    f%maxlight = sectors(s)%lightlevel
    f%minlight = P_FindMinSurroundingLight(s, sectors(s)%lightlevel) + 16
    f%count = 4
  end subroutine
  subroutine T_FireFlicker(f)
    type(special_t), target :: f
    integer :: amount
    f%count = f%count - 1
    if (f%count /= 0) return
    amount = iand(P_Random(), 3)*16
    if (sectors(f%sector)%lightlevel - amount < f%minlight) then
      sectors(f%sector)%lightlevel = f%minlight
    else
      sectors(f%sector)%lightlevel = f%maxlight - amount
    end if
    f%count = 4
  end subroutine

  subroutine P_SpawnLightFlash(s)
    integer, intent(in) :: s
    type(special_t), pointer :: f
    sectors(s)%special = 0
    f => new_special(TH_LIGHTFLASH, s)
    f%maxlight = sectors(s)%lightlevel
    f%minlight = P_FindMinSurroundingLight(s, sectors(s)%lightlevel)
    f%maxtime = 64; f%mintime = 7
    f%count = iand(P_Random(), f%maxtime) + 1
  end subroutine
  subroutine T_LightFlash(f)
    type(special_t), target :: f
    f%count = f%count - 1
    if (f%count /= 0) return
    if (sectors(f%sector)%lightlevel == f%maxlight) then
      sectors(f%sector)%lightlevel = f%minlight
      f%count = iand(P_Random(), f%mintime) + 1
    else
      sectors(f%sector)%lightlevel = f%maxlight
      f%count = iand(P_Random(), f%maxtime) + 1
    end if
  end subroutine

  subroutine P_SpawnStrobeFlash(s, dark, insync)
    integer, intent(in) :: s, dark
    logical, intent(in) :: insync
    type(special_t), pointer :: f
    f => new_special(TH_STROBE, s)
    f%darktime = dark; f%brighttime = 5
    f%maxlight = sectors(s)%lightlevel
    f%minlight = P_FindMinSurroundingLight(s, sectors(s)%lightlevel)
    if (f%minlight == f%maxlight) f%minlight = 0
    sectors(s)%special = 0
    if (insync) then
      f%count = 1
    else
      f%count = iand(P_Random(), 7) + 1
    end if
  end subroutine
  subroutine T_StrobeFlash(f)
    type(special_t), target :: f
    f%count = f%count - 1
    if (f%count /= 0) return
    if (sectors(f%sector)%lightlevel == f%minlight) then
      sectors(f%sector)%lightlevel = f%maxlight
      f%count = f%brighttime
    else
      sectors(f%sector)%lightlevel = f%minlight
      f%count = f%darktime
    end if
  end subroutine

  subroutine P_SpawnGlowingLight(s)
    integer, intent(in) :: s
    type(special_t), pointer :: f
    f => new_special(TH_GLOW, s)
    f%minlight = P_FindMinSurroundingLight(s, sectors(s)%lightlevel)
    f%maxlight = sectors(s)%lightlevel
    f%direction = -1
    sectors(s)%special = 0
  end subroutine
  subroutine T_Glow(f)
    type(special_t), target :: f
    integer :: l
    l = sectors(f%sector)%lightlevel
    if (f%direction == -1) then
      l = l - 8
      if (l <= f%minlight) then
        l = l + 8; f%direction = 1
      end if
    else if (f%direction == 1) then
      l = l + 8
      if (l >= f%maxlight) then
        l = l - 8; f%direction = -1
      end if
    end if
    sectors(f%sector)%lightlevel = l
  end subroutine

  subroutine EV_StartLightStrobing(li)
    integer, intent(in) :: li
    integer :: s
    s = -1
    do
      s = P_FindSectorFromLineTag(li, s)
      if (s < 0) exit
      if (associated(sectors(s)%specialdata)) cycle
      call P_SpawnStrobeFlash(s, 35, .false.)
    end do
  end subroutine

  subroutine EV_LightTurnOn(li, b)
    integer, intent(in) :: li, b
    integer :: s, i, o, bright
    bright = b
    do s = 0, numsectors-1
      if (sectors(s)%tag /= lines(li)%tag) cycle
      if (bright == 0) then
        do i = 0, sectors(s)%linecount-1
          o = getNextSector(sec_line(s, i), s)
          if (o >= 0) bright = max(bright, sectors(o)%lightlevel)
        end do
      end if
      sectors(s)%lightlevel = bright
    end do
  end subroutine

  subroutine EV_TurnTagLightsOff(li)
    integer, intent(in) :: li
    integer :: s
    do s = 0, numsectors-1
      if (sectors(s)%tag == lines(li)%tag) sectors(s)%lightlevel = P_FindMinSurroundingLight(s, sectors(s)%lightlevel)
    end do
  end subroutine
