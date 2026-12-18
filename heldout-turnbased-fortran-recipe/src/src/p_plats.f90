! Chapter 08 sec. 8: lifts (types 8.1, a lift's turn 8.2, pausing and the list 8.3); 16.5.14.
submodule (m_play) p_plats
  use m_sound
  implicit none
  integer(int32), parameter :: PLATSPEED = 65536, PLATWAIT = 3
contains

  ! ---------------------------------------------------------------- 08 sec. 8.2
  module procedure t_platraise
    integer(int32) :: res, sec
    sec = plats(p)%sector
    select case (plats(p)%status)
    case (PLAT_UP)
      res = t_moveplane(sec, plats(p)%speed, plats(p)%high, plats(p)%crush, 0, 1)
      if (plats(p)%type == PL_RAISEANDCHANGE .or. plats(p)%type == PL_RAISETONEARESTANDCHANGE) then
        if (iand(leveltime, 7) == 0) call s_startsound_sector(sec, SFX_STNMOV)
      end if
      if (res == RES_CRUSHED .and. plats(p)%crush == 0) then
        plats(p)%count = plats(p)%wait
        plats(p)%status = PLAT_DOWN
        call s_startsound_sector(sec, SFX_PSTART)
      else if (res == RES_PASTDEST) then
        plats(p)%count = plats(p)%wait
        plats(p)%status = PLAT_WAITING
        call s_startsound_sector(sec, SFX_PSTOP)
        select case (plats(p)%type)
        case (PL_BLAZEDWUS, PL_DOWNWAITUPSTAY, PL_RAISEANDCHANGE)
          call p_removeactiveplat(p)
        case (PL_RAISETONEARESTANDCHANGE)
          if (gameversion >= GV_1_5) call p_removeactiveplat(p)     ! 16.5.14
        end select
      end if
    case (PLAT_DOWN)
      res = t_moveplane(sec, plats(p)%speed, plats(p)%low, 0, 0, -1)
      if (res == RES_PASTDEST) then
        plats(p)%count = plats(p)%wait
        plats(p)%status = PLAT_WAITING
        call s_startsound_sector(sec, SFX_PSTOP)
      end if
    case (PLAT_WAITING)
      plats(p)%count = plats(p)%count - 1
      if (plats(p)%count == 0) then
        if (sectors(sec)%floorheight == plats(p)%low) then
          plats(p)%status = PLAT_UP
        else
          plats(p)%status = PLAT_DOWN
        end if
        call s_startsound_sector(sec, SFX_PSTART)
      end if
    case (PLAT_INSTASIS)
    end select
  end procedure t_platraise

  ! ---------------------------------------------------------------- 08 sec. 8.1
  module procedure ev_doplat
    integer(int32) :: secnum, p, fs
    secnum = -1
    rtn = 0
    if (type == PL_PERPETUALRAISE) call p_activateinstasis(lines(ld)%tag)
    do
      secnum = p_findsectorfromlinetag(ld, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      rtn = 1
      p = new_plat()
      plats(p)%type = type
      plats(p)%sector = secnum
      sectors(secnum)%specialdata = plats(p)%thinker
      plats(p)%crush = 0
      plats(p)%tag = lines(ld)%tag
      fs = sides(lines(ld)%sidenum(0))%sector
      select case (type)
      case (PL_RAISETONEARESTANDCHANGE)
        plats(p)%speed = PLATSPEED / 2
        sectors(secnum)%floorpic = sectors(fs)%floorpic
        plats(p)%high = p_findnexthighestfloor(secnum, sectors(secnum)%floorheight)
        plats(p)%wait = 0
        plats(p)%status = PLAT_UP
        sectors(secnum)%special = 0
        call s_startsound_sector(secnum, SFX_STNMOV)
      case (PL_RAISEANDCHANGE)
        plats(p)%speed = PLATSPEED / 2
        sectors(secnum)%floorpic = sectors(fs)%floorpic
        plats(p)%high = sectors(secnum)%floorheight + amount * FRACUNIT
        plats(p)%wait = 0
        plats(p)%status = PLAT_UP
        call s_startsound_sector(secnum, SFX_STNMOV)
      case (PL_DOWNWAITUPSTAY, PL_BLAZEDWUS)
        if (type == PL_BLAZEDWUS) then
          plats(p)%speed = PLATSPEED * 8
        else
          plats(p)%speed = PLATSPEED * 4
        end if
        plats(p)%low = p_findlowestfloorsurrounding(secnum)
        if (plats(p)%low > sectors(secnum)%floorheight) plats(p)%low = sectors(secnum)%floorheight
        plats(p)%high = sectors(secnum)%floorheight
        plats(p)%wait = 35 * PLATWAIT
        plats(p)%status = PLAT_DOWN
        call s_startsound_sector(secnum, SFX_PSTART)
      case (PL_PERPETUALRAISE)
        plats(p)%speed = PLATSPEED
        plats(p)%low = p_findlowestfloorsurrounding(secnum)
        if (plats(p)%low > sectors(secnum)%floorheight) plats(p)%low = sectors(secnum)%floorheight
        plats(p)%high = p_findhighestfloorsurrounding(secnum)
        if (plats(p)%high < sectors(secnum)%floorheight) plats(p)%high = sectors(secnum)%floorheight
        plats(p)%wait = 35 * PLATWAIT
        plats(p)%status = iand(p_random(), 1)
        call s_startsound_sector(secnum, SFX_PSTART)
      end select
      call p_addactiveplat(p)
    end do
  end procedure ev_doplat

  ! ---------------------------------------------------------------- 08 sec. 8.3
  module procedure p_addactiveplat
    integer(int32) :: i
    do i = 1, MAXPLATS
      if (activeplats(i) == 0) then
        activeplats(i) = p
        return
      end if
    end do
    call i_error('P_AddActivePlat: no more plats!')
  end procedure p_addactiveplat

  module procedure p_removeactiveplat
    integer(int32) :: i
    do i = 1, MAXPLATS
      if (activeplats(i) == p) then
        sectors(plats(p)%sector)%specialdata = 0
        call th_remove(plats(p)%thinker)
        activeplats(i) = 0
        return
      end if
    end do
    call i_error("P_RemoveActivePlat: can't find plat!")
  end procedure p_removeactiveplat

  module procedure p_activateinstasis
    integer(int32) :: i, p
    do i = 1, MAXPLATS
      p = activeplats(i)
      if (p /= 0) then
        if (plats(p)%tag == tag .and. plats(p)%status == PLAT_INSTASIS) plats(p)%status = plats(p)%oldstatus
      end if
    end do
  end procedure p_activateinstasis

  module procedure ev_stopplat
    integer(int32) :: j, p
    do j = 1, MAXPLATS
      p = activeplats(j)
      if (p /= 0) then
        if (plats(p)%status /= PLAT_INSTASIS .and. plats(p)%tag == lines(ld)%tag) then
          plats(p)%oldstatus = plats(p)%status
          plats(p)%status = PLAT_INSTASIS
        end if
      end if
    end do
  end procedure ev_stopplat

end submodule p_plats
