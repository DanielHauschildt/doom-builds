! Chapter 08 sec. 5.1 (moving a floor or ceiling) and sec. 6 (floors 6.1/6.2, stairs 6.3, donut 6.4).
! Decisions 23, 25, 26, 32; 16.5.13.
submodule (m_play) p_floor
  use m_sound
  use m_data, only: textures
  implicit none
  integer(int32), parameter :: FLOORSPEED = 65536
contains

  ! ---------------------------------------------------------------- 08 sec. 5.1
  module procedure t_moveplane
    integer(int32) :: lastpos
    logical :: flag, crunch
    crunch = crush /= 0
    res = RES_OK
    if (floororceiling == 0) then
      ! ---- floor
      if (direction == -1) then
        if (sectors(sector)%floorheight - speed < dest) then
          lastpos = sectors(sector)%floorheight
          sectors(sector)%floorheight = dest
          flag = p_changesector(sector, crunch)
          if (flag) then
            sectors(sector)%floorheight = lastpos
            flag = p_changesector(sector, crunch)
          end if
          res = RES_PASTDEST
        else
          lastpos = sectors(sector)%floorheight
          sectors(sector)%floorheight = sectors(sector)%floorheight - speed
          flag = p_changesector(sector, crunch)
          if (flag) then
            sectors(sector)%floorheight = lastpos
            flag = p_changesector(sector, crunch)
            res = RES_CRUSHED
          end if
        end if
      else if (direction == 1) then
        if (sectors(sector)%floorheight + speed > dest) then
          lastpos = sectors(sector)%floorheight
          sectors(sector)%floorheight = dest
          flag = p_changesector(sector, crunch)
          if (flag) then
            sectors(sector)%floorheight = lastpos
            flag = p_changesector(sector, crunch)
          end if
          res = RES_PASTDEST
        else
          lastpos = sectors(sector)%floorheight
          sectors(sector)%floorheight = sectors(sector)%floorheight + speed
          flag = p_changesector(sector, crunch)
          if (flag) then
            if (crush == 1) then
              res = RES_CRUSHED
              return
            end if
            sectors(sector)%floorheight = lastpos
            flag = p_changesector(sector, crunch)
            res = RES_CRUSHED
          end if
        end if
      end if
    else
      ! ---- ceiling
      if (direction == -1) then
        if (sectors(sector)%ceilingheight - speed < dest) then
          lastpos = sectors(sector)%ceilingheight
          sectors(sector)%ceilingheight = dest
          flag = p_changesector(sector, crunch)
          if (flag) then
            sectors(sector)%ceilingheight = lastpos
            flag = p_changesector(sector, crunch)
          end if
          res = RES_PASTDEST
        else
          lastpos = sectors(sector)%ceilingheight
          sectors(sector)%ceilingheight = sectors(sector)%ceilingheight - speed
          flag = p_changesector(sector, crunch)
          if (flag) then
            if (crush == 1) then
              res = RES_CRUSHED
              return
            end if
            sectors(sector)%ceilingheight = lastpos
            flag = p_changesector(sector, crunch)
            res = RES_CRUSHED
          end if
        end if
      else if (direction == 1) then
        if (sectors(sector)%ceilingheight + speed > dest) then
          lastpos = sectors(sector)%ceilingheight
          sectors(sector)%ceilingheight = dest
          flag = p_changesector(sector, crunch)
          if (flag) then
            sectors(sector)%ceilingheight = lastpos
            flag = p_changesector(sector, crunch)
          end if
          res = RES_PASTDEST
        else
          sectors(sector)%ceilingheight = sectors(sector)%ceilingheight + speed
          flag = p_changesector(sector, crunch)       ! the result is not used
        end if
      end if
    end if
  end procedure t_moveplane

  ! ---------------------------------------------------------------- 08 sec. 6.1
  module procedure t_movefloor
    integer(int32) :: res, sec
    sec = floors(fl)%sector
    res = t_moveplane(sec, floors(fl)%speed, floors(fl)%floordestheight, floors(fl)%crush, 0, floors(fl)%direction)
    if (iand(leveltime, 7) == 0) call s_startsound_sector(sec, SFX_STNMOV)
    if (res == RES_PASTDEST) then
      sectors(sec)%specialdata = 0
      if (floors(fl)%direction == 1) then
        if (floors(fl)%type == FL_DONUTRAISE) then
          sectors(sec)%special = floors(fl)%newspecial
          sectors(sec)%floorpic = floors(fl)%texture
        end if
      else if (floors(fl)%direction == -1) then
        if (floors(fl)%type == FL_LOWERANDCHANGE) then
          sectors(sec)%special = floors(fl)%newspecial
          sectors(sec)%floorpic = floors(fl)%texture
        end if
      end if
      call th_remove(floors(fl)%thinker)
      call s_startsound_sector(sec, SFX_PSTOP)
    end if
  end procedure t_movefloor

  ! ---------------------------------------------------------------- 08 sec. 6.2
  module procedure ev_dofloor
    integer(int32) :: secnum, fl, i, minsize, sd, t, cur, idx, lx, other, fs
    secnum = -1
    rtn = 0
    do
      secnum = p_findsectorfromlinetag(ld, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      rtn = 1
      fl = new_floor()
      sectors(secnum)%specialdata = floors(fl)%thinker
      floors(fl)%type = type
      floors(fl)%crush = 0
      floors(fl)%sector = secnum
      select case (type)
      case (FL_LOWERFLOOR)
        floors(fl)%direction = -1
        floors(fl)%speed = FLOORSPEED
        floors(fl)%floordestheight = p_findhighestfloorsurrounding(secnum)
      case (FL_LOWERFLOORTOLOWEST)
        floors(fl)%direction = -1
        floors(fl)%speed = FLOORSPEED
        floors(fl)%floordestheight = p_findlowestfloorsurrounding(secnum)
      case (FL_TURBOLOWER)
        floors(fl)%direction = -1
        floors(fl)%speed = FLOORSPEED * 4
        floors(fl)%floordestheight = p_findhighestfloorsurrounding(secnum)
        if (gameversion < GV_1_5 .or. floors(fl)%floordestheight /= sectors(secnum)%floorheight) &
          floors(fl)%floordestheight = floors(fl)%floordestheight + 8 * FRACUNIT
      case (FL_RAISEFLOORCRUSH, FL_RAISEFLOOR)
        if (type == FL_RAISEFLOORCRUSH) floors(fl)%crush = 1
        floors(fl)%direction = 1
        floors(fl)%speed = FLOORSPEED
        floors(fl)%floordestheight = p_findlowestceilingsurrounding(secnum)
        if (floors(fl)%floordestheight > sectors(secnum)%ceilingheight) &
          floors(fl)%floordestheight = sectors(secnum)%ceilingheight
        if (type == FL_RAISEFLOORCRUSH) floors(fl)%floordestheight = floors(fl)%floordestheight - 8 * FRACUNIT
      case (FL_RAISEFLOORTURBO)
        floors(fl)%direction = 1
        floors(fl)%speed = FLOORSPEED * 4
        floors(fl)%floordestheight = p_findnexthighestfloor(secnum, sectors(secnum)%floorheight)
      case (FL_RAISEFLOORTONEAREST)
        floors(fl)%direction = 1
        floors(fl)%speed = FLOORSPEED
        floors(fl)%floordestheight = p_findnexthighestfloor(secnum, sectors(secnum)%floorheight)
      case (FL_RAISEFLOOR24)
        floors(fl)%direction = 1
        floors(fl)%speed = FLOORSPEED
        floors(fl)%floordestheight = sectors(secnum)%floorheight + 24 * FRACUNIT
      case (FL_RAISEFLOOR512)
        floors(fl)%direction = 1
        floors(fl)%speed = FLOORSPEED
        floors(fl)%floordestheight = sectors(secnum)%floorheight + 512 * FRACUNIT
      case (FL_RAISEFLOOR24ANDCHANGE)
        floors(fl)%direction = 1
        floors(fl)%speed = FLOORSPEED
        floors(fl)%floordestheight = sectors(secnum)%floorheight + 24 * FRACUNIT
        fs = lines(ld)%frontsector
        sectors(secnum)%floorpic = sectors(fs)%floorpic
        sectors(secnum)%special = sectors(fs)%special
      case (FL_RAISETOTEXTURE)
        minsize = MAXINT
        floors(fl)%direction = 1
        floors(fl)%speed = FLOORSPEED
        do i = 0, sectors(secnum)%linecount - 1
          if (twosided(secnum, i)) then
            sd = getside(secnum, i, 0)
            t = sides(sd)%bottomtexture
            if (t >= 0) then
              if (shiftl(textures(t)%height, FRACBITS) < minsize) minsize = shiftl(textures(t)%height, FRACBITS)
            end if
            sd = getside(secnum, i, 1)
            if (sd >= 0) then        ! a flagged line without a back side: not readable in the original
              t = sides(sd)%bottomtexture
              if (t >= 0) then
                if (shiftl(textures(t)%height, FRACBITS) < minsize) minsize = shiftl(textures(t)%height, FRACBITS)
              end if
            end if
          end if
        end do
        floors(fl)%floordestheight = sectors(secnum)%floorheight + minsize
      case (FL_LOWERANDCHANGE)
        floors(fl)%direction = -1
        floors(fl)%speed = FLOORSPEED
        floors(fl)%floordestheight = p_findlowestfloorsurrounding(secnum)
        floors(fl)%texture = sectors(secnum)%floorpic
        ! 08 sec. 6.2 / decision 32: the loop bound is the line count of the sector last looked at, and the index
        ! runs on into the following sectors' lists
        cur = secnum
        i = 0
        do while (i < sectors(cur)%linecount)
          idx = sectors(secnum)%firstline + i
          if (idx >= totallinebuffer) exit
          lx = linebuffer(idx)
          if (iand(lines(lx)%flags, ML_TWOSIDED) /= 0) then
            if (sides(lines(lx)%sidenum(0))%sector == secnum) then
              if (lines(lx)%sidenum(1) < 0) then
                i = i + 1
                cycle
              end if
              other = sides(lines(lx)%sidenum(1))%sector
            else
              other = sides(lines(lx)%sidenum(0))%sector
            end if
            cur = other
            if (sectors(other)%floorheight == floors(fl)%floordestheight .or. gameversion < GV_1_5) then
              floors(fl)%texture = sectors(other)%floorpic
              floors(fl)%newspecial = sectors(other)%special
              exit
            end if
          end if
          i = i + 1
        end do
      end select
    end do
  end procedure ev_dofloor

  ! ---------------------------------------------------------------- 08 sec. 6.3
  module procedure ev_buildstairs
    integer(int32) :: secnum, sec, fl, speed, stairsize, height, texture, i, l, tsec
    logical :: ok
    secnum = -1
    rtn = 0
    do
      secnum = p_findsectorfromlinetag(ld, secnum)
      if (secnum < 0) exit
      sec = secnum
      if (sectors(sec)%specialdata /= 0) cycle
      rtn = 1
      if (type == STAIRS_TURBO16) then
        speed = FLOORSPEED * 4
        stairsize = 16 * FRACUNIT
      else
        speed = FLOORSPEED / 4
        stairsize = 8 * FRACUNIT
      end if
      height = sectors(sec)%floorheight + stairsize
      call new_step(sec, height)
      texture = sectors(sec)%floorpic
      do
        ok = .false.
        do i = 0, sectors(sec)%linecount - 1
          l = linebuffer(sectors(sec)%firstline + i)
          if (iand(lines(l)%flags, ML_TWOSIDED) == 0) cycle
          if (lines(l)%frontsector /= secnum) cycle
          tsec = lines(l)%backsector
          if (tsec < 0) cycle                 ! flagged line without a back side (unreadable in the original)
          if (sectors(tsec)%floorpic /= texture) cycle
          height = height + stairsize
          if (sectors(tsec)%specialdata /= 0) cycle
          sec = tsec
          secnum = tsec                       ! the tag search goes on from here (08 sec. 6.3)
          call new_step(sec, height)
          ok = .true.
          exit
        end do
        if (.not. ok) exit
      end do
    end do
  contains
    subroutine new_step(s, h)
      integer(int32), intent(in) :: s, h
      fl = new_floor()
      sectors(s)%specialdata = floors(fl)%thinker
      floors(fl)%type = 0
      floors(fl)%crush = 10                   ! decision 26
      floors(fl)%direction = 1
      floors(fl)%sector = s
      floors(fl)%speed = speed
      floors(fl)%floordestheight = h
    end subroutine new_step
  end procedure ev_buildstairs

  ! ---------------------------------------------------------------- 08 sec. 6.4, decision 23
  module procedure ev_donut
    integer(int32) :: secnum, s1, s2, i, l, s3h, s3pic, fl
    secnum = -1
    rtn = 0
    do
      secnum = p_findsectorfromlinetag(ld, secnum)
      if (secnum < 0) exit
      s1 = secnum
      if (sectors(s1)%specialdata /= 0) cycle
      rtn = 1
      s2 = getnextsector(linebuffer(sectors(s1)%firstline), s1)
      if (s2 < 0) exit
      do i = 0, sectors(s2)%linecount - 1
        l = linebuffer(sectors(s2)%firstline + i)
        if (lines(l)%backsector == s1) cycle
        if (lines(l)%backsector < 0) then
          s3h = 0
          s3pic = 22
        else
          s3h = sectors(lines(l)%backsector)%floorheight
          s3pic = sectors(lines(l)%backsector)%floorpic
        end if
        ! rising ring
        fl = new_floor()
        sectors(s2)%specialdata = floors(fl)%thinker
        floors(fl)%type = FL_DONUTRAISE
        floors(fl)%crush = 0
        floors(fl)%direction = 1
        floors(fl)%sector = s2
        floors(fl)%speed = FLOORSPEED / 2
        floors(fl)%texture = s3pic
        floors(fl)%newspecial = 0
        floors(fl)%floordestheight = s3h
        ! lowering hole
        fl = new_floor()
        sectors(s1)%specialdata = floors(fl)%thinker
        floors(fl)%type = FL_LOWERFLOOR
        floors(fl)%crush = 0
        floors(fl)%direction = -1
        floors(fl)%sector = s1
        floors(fl)%speed = FLOORSPEED / 2
        floors(fl)%floordestheight = s3h
        exit
      end do
    end do
  end procedure ev_donut

end submodule p_floor
