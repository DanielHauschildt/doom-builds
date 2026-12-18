! Chapter 08 sec. 5.2-5.5: doors (types, a door's turn, direct doors, doors that start with the level).
submodule (m_play) p_doors
  use m_sound
  implicit none
  integer(int32), parameter :: VDOORSPEED = 2 * 65536, VDOORWAIT = 150
contains

  ! ---------------------------------------------------------------- 08 sec. 5.3
  module procedure t_verticaldoor
    integer(int32) :: res, sec
    sec = doors(door)%sector
    select case (doors(door)%direction)
    case (0)
      doors(door)%topcountdown = doors(door)%topcountdown - 1
      if (doors(door)%topcountdown == 0) then
        select case (doors(door)%type)
        case (DR_BLAZERAISE)
          doors(door)%direction = -1
          call s_startsound_sector(sec, SFX_BDCLS)
        case (DR_NORMAL)
          doors(door)%direction = -1
          call s_startsound_sector(sec, SFX_DORCLS)
        case (DR_CLOSE30THENOPEN)
          doors(door)%direction = 1
          call s_startsound_sector(sec, SFX_DOROPN)
        end select
      end if
    case (2)
      doors(door)%topcountdown = doors(door)%topcountdown - 1
      if (doors(door)%topcountdown == 0) then
        if (doors(door)%type == DR_RAISEIN5MINS) then
          doors(door)%direction = 1
          doors(door)%type = DR_NORMAL
          call s_startsound_sector(sec, SFX_DOROPN)
        end if
      end if
    case (-1)
      res = t_moveplane(sec, doors(door)%speed, sectors(sec)%floorheight, 0, 1, doors(door)%direction)
      if (res == RES_PASTDEST) then
        select case (doors(door)%type)
        case (DR_BLAZERAISE, DR_BLAZECLOSE)
          sectors(sec)%specialdata = 0
          call th_remove(doors(door)%thinker)
          call s_startsound_sector(sec, SFX_BDCLS)
        case (DR_NORMAL, DR_CLOSE)
          sectors(sec)%specialdata = 0
          call th_remove(doors(door)%thinker)
        case (DR_CLOSE30THENOPEN)
          doors(door)%direction = 0
          doors(door)%topcountdown = 35 * 30
        end select
      else if (res == RES_CRUSHED) then
        select case (doors(door)%type)
        case (DR_BLAZECLOSE, DR_CLOSE)
        case default
          doors(door)%direction = 1
          call s_startsound_sector(sec, SFX_DOROPN)
        end select
      end if
    case (1)
      res = t_moveplane(sec, doors(door)%speed, doors(door)%topheight, 0, 1, doors(door)%direction)
      if (res == RES_PASTDEST) then
        select case (doors(door)%type)
        case (DR_BLAZERAISE, DR_NORMAL)
          doors(door)%direction = 0
          doors(door)%topcountdown = doors(door)%topwait
        case (DR_CLOSE30THENOPEN, DR_BLAZEOPEN, DR_OPEN)
          sectors(sec)%specialdata = 0
          call th_remove(doors(door)%thinker)
        end select
      end if
    end select
  end procedure t_verticaldoor

  ! ---------------------------------------------------------------- 08 sec. 5.2 keys
  module procedure ev_dolockeddoor
    integer(int32) :: pn
    rtn = 0
    if (mobjs(thing)%player == 0) return
    pn = mobjs(thing)%player - 1
    select case (lines(ld)%special)
    case (99, 133)
      if (.not. players(pn)%cards(IT_BLUECARD) .and. .not. players(pn)%cards(IT_BLUESKULL)) then
        players(pn)%message = get_text(TXT_NEED_BLUE_KEY_FOR_SWITCH)
        call s_startsound(0, SFX_OOF)
        return
      end if
    case (134, 135)
      if (.not. players(pn)%cards(IT_REDCARD) .and. .not. players(pn)%cards(IT_REDSKULL)) then
        players(pn)%message = get_text(TXT_NEED_RED_KEY_FOR_SWITCH)
        call s_startsound(0, SFX_OOF)
        return
      end if
    case (136, 137)
      if (.not. players(pn)%cards(IT_YELLOWCARD) .and. .not. players(pn)%cards(IT_YELLOWSKULL)) then
        players(pn)%message = get_text(TXT_NEED_YELLOW_KEY_FOR_SWITCH)
        call s_startsound(0, SFX_OOF)
        return
      end if
    end select
    rtn = ev_dodoor(ld, type)
  end procedure ev_dolockeddoor

  ! ---------------------------------------------------------------- 08 sec. 5.2
  module procedure ev_dodoor
    integer(int32) :: secnum, d
    secnum = -1
    rtn = 0
    do
      secnum = p_findsectorfromlinetag(ld, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      rtn = 1
      d = new_door()
      sectors(secnum)%specialdata = doors(d)%thinker
      doors(d)%sector = secnum
      doors(d)%type = type
      doors(d)%topwait = VDOORWAIT
      doors(d)%speed = VDOORSPEED
      select case (type)
      case (DR_BLAZECLOSE)
        doors(d)%topheight = p_findlowestceilingsurrounding(secnum) - 4 * FRACUNIT
        doors(d)%direction = -1
        doors(d)%speed = VDOORSPEED * 4
        call s_startsound_sector(secnum, SFX_BDCLS)
      case (DR_CLOSE)
        doors(d)%topheight = p_findlowestceilingsurrounding(secnum) - 4 * FRACUNIT
        doors(d)%direction = -1
        call s_startsound_sector(secnum, SFX_DORCLS)
      case (DR_CLOSE30THENOPEN)
        doors(d)%topheight = sectors(secnum)%ceilingheight
        doors(d)%direction = -1
        call s_startsound_sector(secnum, SFX_DORCLS)
      case (DR_BLAZERAISE, DR_BLAZEOPEN)
        doors(d)%direction = 1
        doors(d)%topheight = p_findlowestceilingsurrounding(secnum) - 4 * FRACUNIT
        doors(d)%speed = VDOORSPEED * 4
        if (doors(d)%topheight /= sectors(secnum)%ceilingheight) call s_startsound_sector(secnum, SFX_BDOPN)
      case (DR_NORMAL, DR_OPEN)
        doors(d)%direction = 1
        doors(d)%topheight = p_findlowestceilingsurrounding(secnum) - 4 * FRACUNIT
        if (doors(d)%topheight /= sectors(secnum)%ceilingheight) call s_startsound_sector(secnum, SFX_DOROPN)
      end select
    end do
  end procedure ev_dodoor

  ! ---------------------------------------------------------------- 08 sec. 5.4
  module procedure ev_verticaldoor
    integer(int32) :: pn, sec, d, t, k, r, v
    logical :: isplayer
    isplayer = mobjs(thing)%player /= 0
    pn = mobjs(thing)%player - 1
    select case (lines(ld)%special)
    case (26, 32)
      if (.not. isplayer) return
      if (.not. players(pn)%cards(IT_BLUECARD) .and. .not. players(pn)%cards(IT_BLUESKULL)) then
        players(pn)%message = get_text(TXT_NEED_BLUE_KEY_FOR_DOOR)
        call s_startsound(0, SFX_OOF)
        return
      end if
    case (27, 34)
      if (.not. isplayer) return
      if (.not. players(pn)%cards(IT_YELLOWCARD) .and. .not. players(pn)%cards(IT_YELLOWSKULL)) then
        players(pn)%message = get_text(TXT_NEED_YELLOW_KEY_FOR_DOOR)
        call s_startsound(0, SFX_OOF)
        return
      end if
    case (28, 33)
      if (.not. isplayer) return
      if (.not. players(pn)%cards(IT_REDCARD) .and. .not. players(pn)%cards(IT_REDSKULL)) then
        players(pn)%message = get_text(TXT_NEED_RED_KEY_FOR_DOOR)
        call s_startsound(0, SFX_OOF)
        return
      end if
    end select

    if (lines(ld)%sidenum(1) == -1) call i_error('EV_VerticalDoor: DR special type on 1-sided linedef')
    sec = sides(lines(ld)%sidenum(1))%sector

    if (sectors(sec)%specialdata /= 0) then
      select case (lines(ld)%special)
      case (1, 26, 27, 28, 117)
        ! the attached mover is treated as a door: its "direction" is the value at that place of its record
        t = sectors(sec)%specialdata
        k = th_kind(t)
        r = th_ref(t)
        select case (k)
        case (TH_DOOR);    v = doors(r)%direction
        case (TH_PLAT);    v = plats(r)%wait
        case (TH_CEILING); v = ceilings(r)%speed
        case (TH_FLOOR);   v = floors(r)%newspecial
        case default;      return
        end select
        if (v == -1) then
          v = 1
        else
          if (.not. isplayer) return
          v = -1
        end if
        select case (k)
        case (TH_DOOR);    doors(r)%direction = v
        case (TH_PLAT);    plats(r)%wait = v
        case (TH_CEILING); ceilings(r)%speed = v
        case (TH_FLOOR);   floors(r)%newspecial = v
        end select
        return
      end select
    end if

    select case (lines(ld)%special)
    case (117, 118)
      call s_startsound_sector(sec, SFX_BDOPN)
    case default
      call s_startsound_sector(sec, SFX_DOROPN)
    end select

    d = new_door()
    sectors(sec)%specialdata = doors(d)%thinker
    doors(d)%sector = sec
    doors(d)%direction = 1
    doors(d)%speed = VDOORSPEED
    doors(d)%topwait = VDOORWAIT
    select case (lines(ld)%special)
    case (1, 26, 27, 28)
      doors(d)%type = DR_NORMAL
    case (31, 32, 33, 34)
      doors(d)%type = DR_OPEN
      lines(ld)%special = 0
    case (117)
      doors(d)%type = DR_BLAZERAISE
      doors(d)%speed = VDOORSPEED * 4
    case (118)
      doors(d)%type = DR_BLAZEOPEN
      lines(ld)%special = 0
      doors(d)%speed = VDOORSPEED * 4
    end select
    doors(d)%topheight = p_findlowestceilingsurrounding(sec) - 4 * FRACUNIT
  end procedure ev_verticaldoor

  ! ---------------------------------------------------------------- 08 sec. 5.5
  module procedure p_spawndoorclosein30
    integer(int32) :: d
    d = new_door()
    sectors(sec)%specialdata = doors(d)%thinker
    sectors(sec)%special = 0
    doors(d)%sector = sec
    doors(d)%direction = 0
    doors(d)%type = DR_NORMAL
    doors(d)%speed = VDOORSPEED
    doors(d)%topcountdown = 30 * 35
  end procedure p_spawndoorclosein30

  module procedure p_spawndoorraisein5mins
    integer(int32) :: d
    d = new_door()
    sectors(sec)%specialdata = doors(d)%thinker
    sectors(sec)%special = 0
    doors(d)%sector = sec
    doors(d)%direction = 2
    doors(d)%type = DR_RAISEIN5MINS
    doors(d)%speed = VDOORSPEED
    doors(d)%topheight = p_findlowestceilingsurrounding(sec) - 4 * FRACUNIT
    doors(d)%topwait = VDOORWAIT
    doors(d)%topcountdown = 5 * 60 * 35
  end procedure p_spawndoorraisein5mins

end submodule p_doors
