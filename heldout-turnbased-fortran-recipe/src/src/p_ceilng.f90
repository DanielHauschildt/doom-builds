! Chapter 08 sec. 7: ceilings (types 7.1, a ceiling's turn 7.2, pausing and the list 7.3).
submodule (m_play) p_ceilng
  use m_sound
  implicit none
  integer(int32), parameter :: CEILSPEED = 65536
contains

  ! ---------------------------------------------------------------- 08 sec. 7.2
  module procedure t_moveceiling
    integer(int32) :: res, sec
    sec = ceilings(c)%sector
    select case (ceilings(c)%direction)
    case (0)
    case (1)
      res = t_moveplane(sec, ceilings(c)%speed, ceilings(c)%topheight, 0, 1, ceilings(c)%direction)
      if (iand(leveltime, 7) == 0) then
        if (ceilings(c)%type /= CL_SILENTCRUSHANDRAISE) call s_startsound_sector(sec, SFX_STNMOV)
      end if
      if (res == RES_PASTDEST) then
        select case (ceilings(c)%type)
        case (CL_RAISETOHIGHEST)
          call p_removeactiveceiling(c)
        case (CL_SILENTCRUSHANDRAISE)
          call s_startsound_sector(sec, SFX_PSTOP)
          ceilings(c)%direction = -1
        case (CL_FASTCRUSHANDRAISE, CL_CRUSHANDRAISE)
          ceilings(c)%direction = -1
        end select
      end if
    case (-1)
      res = t_moveplane(sec, ceilings(c)%speed, ceilings(c)%bottomheight, ceilings(c)%crush, 1, ceilings(c)%direction)
      if (iand(leveltime, 7) == 0) then
        if (ceilings(c)%type /= CL_SILENTCRUSHANDRAISE) call s_startsound_sector(sec, SFX_STNMOV)
      end if
      if (res == RES_PASTDEST) then
        select case (ceilings(c)%type)
        case (CL_SILENTCRUSHANDRAISE)
          call s_startsound_sector(sec, SFX_PSTOP)
          ceilings(c)%speed = CEILSPEED
          ceilings(c)%direction = 1
        case (CL_CRUSHANDRAISE)
          ceilings(c)%speed = CEILSPEED
          ceilings(c)%direction = 1
        case (CL_FASTCRUSHANDRAISE)
          ceilings(c)%direction = 1
        case (CL_LOWERANDCRUSH, CL_LOWERTOFLOOR)
          call p_removeactiveceiling(c)
        end select
      else if (res == RES_CRUSHED) then
        select case (ceilings(c)%type)
        case (CL_SILENTCRUSHANDRAISE, CL_CRUSHANDRAISE, CL_LOWERANDCRUSH)
          ceilings(c)%speed = CEILSPEED / 8
        end select
      end if
    end select
  end procedure t_moveceiling

  ! ---------------------------------------------------------------- 08 sec. 7.1
  module procedure ev_doceiling
    integer(int32) :: secnum, c
    secnum = -1
    rtn = 0
    select case (type)
    case (CL_FASTCRUSHANDRAISE, CL_SILENTCRUSHANDRAISE, CL_CRUSHANDRAISE)
      call p_activateinstasisceiling(ld)
    end select
    do
      secnum = p_findsectorfromlinetag(ld, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      rtn = 1
      c = new_ceiling()
      sectors(secnum)%specialdata = ceilings(c)%thinker
      ceilings(c)%sector = secnum
      ceilings(c)%crush = 0
      select case (type)
      case (CL_FASTCRUSHANDRAISE)
        ceilings(c)%crush = 1
        ceilings(c)%topheight = sectors(secnum)%ceilingheight
        ceilings(c)%bottomheight = sectors(secnum)%floorheight + 8 * FRACUNIT
        ceilings(c)%direction = -1
        ceilings(c)%speed = CEILSPEED * 2
      case (CL_SILENTCRUSHANDRAISE, CL_CRUSHANDRAISE, CL_LOWERANDCRUSH, CL_LOWERTOFLOOR)
        if (type == CL_SILENTCRUSHANDRAISE .or. type == CL_CRUSHANDRAISE) then
          ceilings(c)%crush = 1
          ceilings(c)%topheight = sectors(secnum)%ceilingheight
        end if
        ceilings(c)%bottomheight = sectors(secnum)%floorheight
        if (type /= CL_LOWERTOFLOOR) ceilings(c)%bottomheight = ceilings(c)%bottomheight + 8 * FRACUNIT
        ceilings(c)%direction = -1
        ceilings(c)%speed = CEILSPEED
      case (CL_RAISETOHIGHEST)
        ceilings(c)%topheight = p_findhighestceilingsurrounding(secnum)
        ceilings(c)%direction = 1
        ceilings(c)%speed = CEILSPEED
      end select
      ceilings(c)%tag = sectors(secnum)%tag
      ceilings(c)%type = type
      call p_addactiveceiling(c)
    end do
  end procedure ev_doceiling

  ! ---------------------------------------------------------------- 08 sec. 7.3
  module procedure p_addactiveceiling
    integer(int32) :: i
    do i = 1, MAXCEILINGS
      if (activeceilings(i) == 0) then
        activeceilings(i) = c
        return
      end if
    end do
  end procedure p_addactiveceiling

  module procedure p_removeactiveceiling
    integer(int32) :: i
    do i = 1, MAXCEILINGS
      if (activeceilings(i) == c) then
        sectors(ceilings(c)%sector)%specialdata = 0
        call th_remove(ceilings(c)%thinker)
        activeceilings(i) = 0
        return
      end if
    end do
  end procedure p_removeactiveceiling

  module procedure p_activateinstasisceiling
    integer(int32) :: i, c
    do i = 1, MAXCEILINGS
      c = activeceilings(i)
      if (c /= 0) then
        if (ceilings(c)%tag == lines(ld)%tag .and. ceilings(c)%direction == 0) &
          ceilings(c)%direction = ceilings(c)%olddirection
      end if
    end do
  end procedure p_activateinstasisceiling

  module procedure ev_ceilingcrushstop
    integer(int32) :: i, c
    rtn = 0
    do i = 1, MAXCEILINGS
      c = activeceilings(i)
      if (c /= 0) then
        if (ceilings(c)%tag == lines(ld)%tag .and. ceilings(c)%direction /= 0) then
          ceilings(c)%olddirection = ceilings(c)%direction
          ceilings(c)%direction = 0
          rtn = 1
        end if
      end if
    end do
  end procedure ev_ceilingcrushstop

end submodule p_ceilng
