  ! ---------------------------------------------------------------- sectors and specials (chapter 08)
  integer function line_of_sector(sec, i)
    integer, intent(in) :: sec, i
    integer :: k
    k = sectors(sec)%lines + i
    if (k < 0 .or. k >= totallinebuffer) then
      line_of_sector = -1
    else
      line_of_sector = linebuffer(k)
    end if
  end function

  integer function next_sector(ld, sec)
    integer, intent(in) :: ld, sec
    if (iand(lines(ld)%flags, 4) == 0) then
      next_sector = -1
      return
    end if
    if (lines(ld)%frontsector == sec) then
      next_sector = lines(ld)%backsector
    else
      next_sector = lines(ld)%frontsector
    end if
  end function

  integer(int32) function find_lowest_floor_surrounding(sec)
    integer, intent(in) :: sec
    integer :: i, o
    find_lowest_floor_surrounding = sectors(sec)%floorheight
    do i = 0, sectors(sec)%linecount - 1
      o = next_sector(line_of_sector(sec, i), sec)
      if (o < 0) cycle
      if (sectors(o)%floorheight < find_lowest_floor_surrounding) find_lowest_floor_surrounding = sectors(o)%floorheight
    end do
  end function

  integer(int32) function find_highest_floor_surrounding(sec)
    integer, intent(in) :: sec
    integer :: i, o
    find_highest_floor_surrounding = -500*FRACUNIT
    do i = 0, sectors(sec)%linecount - 1
      o = next_sector(line_of_sector(sec, i), sec)
      if (o < 0) cycle
      if (sectors(o)%floorheight > find_highest_floor_surrounding) find_highest_floor_surrounding = sectors(o)%floorheight
    end do
  end function

  integer(int32) function find_next_highest_floor(sec, currentheight)
    integer, intent(in) :: sec
    integer(int32), intent(in) :: currentheight
    integer :: i, o, h
    integer(int32) :: height, heightlist(0:22), mn
    height = currentheight
    h = 0
    do i = 0, sectors(sec)%linecount - 1
      o = next_sector(line_of_sector(sec, i), sec)
      if (o < 0) cycle
      if (sectors(o)%floorheight > height) then
        if (h == 21) then
          height = sectors(o)%floorheight
        else if (h == 22) then
          call fatal('Sector with more than 22 adjoining sectors. Vanilla will crash here')
        end if
        heightlist(h) = sectors(o)%floorheight
        h = h + 1
      end if
    end do
    if (h == 0) then
      find_next_highest_floor = currentheight
      if (gameversion == GV_12) find_next_highest_floor = 0
      return
    end if
    mn = heightlist(0)
    do i = 1, h - 1
      if (heightlist(i) < mn) mn = heightlist(i)
    end do
    find_next_highest_floor = mn
  end function

  integer(int32) function find_lowest_ceiling_surrounding(sec)
    integer, intent(in) :: sec
    integer :: i, o
    find_lowest_ceiling_surrounding = MAXINT
    do i = 0, sectors(sec)%linecount - 1
      o = next_sector(line_of_sector(sec, i), sec)
      if (o < 0) cycle
      if (sectors(o)%ceilingheight < find_lowest_ceiling_surrounding) &
        find_lowest_ceiling_surrounding = sectors(o)%ceilingheight
    end do
  end function

  integer(int32) function find_highest_ceiling_surrounding(sec)
    integer, intent(in) :: sec
    integer :: i, o
    find_highest_ceiling_surrounding = 0
    do i = 0, sectors(sec)%linecount - 1
      o = next_sector(line_of_sector(sec, i), sec)
      if (o < 0) cycle
      if (sectors(o)%ceilingheight > find_highest_ceiling_surrounding) &
        find_highest_ceiling_surrounding = sectors(o)%ceilingheight
    end do
  end function

  integer function find_min_surrounding_light(sec, mx)
    integer, intent(in) :: sec, mx
    integer :: i, o
    find_min_surrounding_light = mx
    do i = 0, sectors(sec)%linecount - 1
      o = next_sector(line_of_sector(sec, i), sec)
      if (o < 0) cycle
      if (sectors(o)%lightlevel < find_min_surrounding_light) find_min_surrounding_light = sectors(o)%lightlevel
    end do
  end function

  integer function find_sector_from_tag(tag, start)
    integer, intent(in) :: tag, start
    integer :: i
    do i = start + 1, numsectors - 1
      if (sectors(i)%tag == tag) then
        find_sector_from_tag = i
        return
      end if
    end do
    find_sector_from_tag = -1
  end function

  integer function sec_origin(sec)
    integer, intent(in) :: sec
    sec_origin = -1 - sec
  end function

  ! ---- moving planes
  integer function move_plane(sec, speed, dest, crush, floorOrCeiling, direction)
    integer, intent(in) :: sec, crush, floorOrCeiling, direction
    integer(int32), intent(in) :: speed, dest
    integer(int32) :: lastpos
    logical :: flag, cr, dummy
    cr = crush /= 0
    move_plane = RES_OK
    if (floorOrCeiling == 0) then
      if (direction == -1) then
        if (sectors(sec)%floorheight - speed < dest) then
          lastpos = sectors(sec)%floorheight
          sectors(sec)%floorheight = dest
          flag = change_sector(sec, cr)
          if (flag) then
            sectors(sec)%floorheight = lastpos
            dummy = change_sector(sec, cr)
          end if
          move_plane = RES_PASTDEST
        else
          lastpos = sectors(sec)%floorheight
          sectors(sec)%floorheight = sectors(sec)%floorheight - speed
          flag = change_sector(sec, cr)
          if (flag) then
            sectors(sec)%floorheight = lastpos
            dummy = change_sector(sec, cr)
            move_plane = RES_CRUSHED
          end if
        end if
      else if (direction == 1) then
        if (sectors(sec)%floorheight + speed > dest) then
          lastpos = sectors(sec)%floorheight
          sectors(sec)%floorheight = dest
          flag = change_sector(sec, cr)
          if (flag) then
            sectors(sec)%floorheight = lastpos
            dummy = change_sector(sec, cr)
          end if
          move_plane = RES_PASTDEST
        else
          lastpos = sectors(sec)%floorheight
          sectors(sec)%floorheight = sectors(sec)%floorheight + speed
          flag = change_sector(sec, cr)
          if (flag) then
            if (crush == 1) then
              move_plane = RES_CRUSHED
              return
            end if
            sectors(sec)%floorheight = lastpos
            dummy = change_sector(sec, cr)
            move_plane = RES_CRUSHED
          end if
        end if
      end if
    else
      if (direction == -1) then
        if (sectors(sec)%ceilingheight - speed < dest) then
          lastpos = sectors(sec)%ceilingheight
          sectors(sec)%ceilingheight = dest
          flag = change_sector(sec, cr)
          if (flag) then
            sectors(sec)%ceilingheight = lastpos
            dummy = change_sector(sec, cr)
          end if
          move_plane = RES_PASTDEST
        else
          lastpos = sectors(sec)%ceilingheight
          sectors(sec)%ceilingheight = sectors(sec)%ceilingheight - speed
          flag = change_sector(sec, cr)
          if (flag) then
            if (crush == 1) then
              move_plane = RES_CRUSHED
              return
            end if
            sectors(sec)%ceilingheight = lastpos
            dummy = change_sector(sec, cr)
            move_plane = RES_CRUSHED
          end if
        end if
      else if (direction == 1) then
        if (sectors(sec)%ceilingheight + speed > dest) then
          lastpos = sectors(sec)%ceilingheight
          sectors(sec)%ceilingheight = dest
          flag = change_sector(sec, cr)
          if (flag) then
            sectors(sec)%ceilingheight = lastpos
            dummy = change_sector(sec, cr)
          end if
          move_plane = RES_PASTDEST
        else
          lastpos = sectors(sec)%ceilingheight
          sectors(sec)%ceilingheight = sectors(sec)%ceilingheight + speed
          flag = change_sector(sec, cr)
        end if
      end if
    end if
  end function

  ! ---- doors
  subroutine t_vertical_door(d)
    integer, intent(in) :: d
    integer :: res, sec
    sec = mv(d)%sector
    select case (mv(d)%direction)
    case (0)
      mv(d)%topcountdown = mv(d)%topcountdown - 1
      if (mv(d)%topcountdown == 0) then
        select case (mv(d)%type)
        case (DR_BLAZERAISE)
          mv(d)%direction = -1
          call s_start_sound(sec_origin(sec), SFX_BDCLS)
        case (DR_NORMAL)
          mv(d)%direction = -1
          call s_start_sound(sec_origin(sec), SFX_DORCLS)
        case (DR_CLOSE30THENOPEN)
          mv(d)%direction = 1
          call s_start_sound(sec_origin(sec), SFX_DOROPN)
        end select
      end if
    case (2)
      mv(d)%topcountdown = mv(d)%topcountdown - 1
      if (mv(d)%topcountdown == 0) then
        if (mv(d)%type == DR_RAISEIN5MINS) then
          mv(d)%direction = 1
          mv(d)%type = DR_NORMAL
          call s_start_sound(sec_origin(sec), SFX_DOROPN)
        end if
      end if
    case (-1)
      res = move_plane(sec, mv(d)%speed, sectors(sec)%floorheight, 0, 1, mv(d)%direction)
      if (res == RES_PASTDEST) then
        select case (mv(d)%type)
        case (DR_BLAZERAISE, DR_BLAZECLOSE)
          sectors(sec)%specialdata = 0
          call remove_mover(d)
          call s_start_sound(sec_origin(sec), SFX_BDCLS)
        case (DR_NORMAL, DR_CLOSE)
          sectors(sec)%specialdata = 0
          call remove_mover(d)
        case (DR_CLOSE30THENOPEN)
          mv(d)%direction = 0
          mv(d)%topcountdown = 35 * 30
        end select
      else if (res == RES_CRUSHED) then
        select case (mv(d)%type)
        case (DR_BLAZECLOSE, DR_CLOSE)
        case default
          mv(d)%direction = 1
          call s_start_sound(sec_origin(sec), SFX_DOROPN)
        end select
      end if
    case (1)
      res = move_plane(sec, mv(d)%speed, mv(d)%topheight, 0, 1, mv(d)%direction)
      if (res == RES_PASTDEST) then
        select case (mv(d)%type)
        case (DR_BLAZERAISE, DR_NORMAL)
          mv(d)%direction = 0
          mv(d)%topcountdown = mv(d)%topwait
        case (DR_CLOSE30THENOPEN, DR_BLAZEOPEN, DR_OPEN)
          sectors(sec)%specialdata = 0
          call remove_mover(d)
        end select
      end if
    end select
  end subroutine

  logical function ev_do_door(tag, ld, type)
    integer, intent(in) :: tag, ld, type
    integer :: secnum, d
    ev_do_door = .false.
    secnum = -1
    do
      secnum = find_sector_from_tag(tag, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      ev_do_door = .true.
      d = new_mover(TK_DOOR)
      sectors(secnum)%specialdata = d
      mv(d)%sector = secnum
      mv(d)%type = type
      mv(d)%topwait = 150
      mv(d)%speed = 2*FRACUNIT
      select case (type)
      case (DR_BLAZECLOSE)
        mv(d)%topheight = find_lowest_ceiling_surrounding(secnum) - 4*FRACUNIT
        mv(d)%direction = -1
        mv(d)%speed = 8*FRACUNIT
        call s_start_sound(sec_origin(secnum), SFX_BDCLS)
      case (DR_CLOSE)
        mv(d)%topheight = find_lowest_ceiling_surrounding(secnum) - 4*FRACUNIT
        mv(d)%direction = -1
        call s_start_sound(sec_origin(secnum), SFX_DORCLS)
      case (DR_CLOSE30THENOPEN)
        mv(d)%topheight = sectors(secnum)%ceilingheight
        mv(d)%direction = -1
        call s_start_sound(sec_origin(secnum), SFX_DORCLS)
      case (DR_BLAZERAISE, DR_BLAZEOPEN)
        mv(d)%direction = 1
        mv(d)%topheight = find_lowest_ceiling_surrounding(secnum) - 4*FRACUNIT
        mv(d)%speed = 8*FRACUNIT
        if (mv(d)%topheight /= sectors(secnum)%ceilingheight) call s_start_sound(sec_origin(secnum), SFX_BDOPN)
      case (DR_NORMAL, DR_OPEN)
        mv(d)%direction = 1
        mv(d)%topheight = find_lowest_ceiling_surrounding(secnum) - 4*FRACUNIT
        if (mv(d)%topheight /= sectors(secnum)%ceilingheight) call s_start_sound(sec_origin(secnum), SFX_DOROPN)
      end select
    end do
  end function

  logical function has_key(p, card, skull)
    integer, intent(in) :: p, card, skull
    has_key = players(p)%cards(card) .or. players(p)%cards(skull)
  end function

  logical function ev_do_locked_door(ld, type, thing)
    integer, intent(in) :: ld, type, thing
    integer :: p
    ev_do_locked_door = .false.
    p = mo(thing)%player
    if (p < 0) return
    select case (lines(ld)%special)
    case (99, 133)
      if (.not. has_key(p, 1, 4)) then
        call set_message(p, 'need blue key for switch'); call s_start_sound(0, SFX_OOF); return
      end if
    case (134, 135)
      if (.not. has_key(p, 3, 6)) then
        call set_message(p, 'need red key for switch'); call s_start_sound(0, SFX_OOF); return
      end if
    case (136, 137)
      if (.not. has_key(p, 2, 5)) then
        call set_message(p, 'need yellow key for switch'); call s_start_sound(0, SFX_OOF); return
      end if
    end select
    ev_do_locked_door = ev_do_door(lines(ld)%tag, ld, type)
  end function

  subroutine ev_vertical_door(ld, thing)
    integer, intent(in) :: ld, thing
    integer :: p, sec, d
    p = mo(thing)%player
    select case (lines(ld)%special)
    case (26, 32)
      if (p < 0) return
      if (.not. has_key(p, 1, 4)) then
        call set_message(p, 'need blue key for door'); call s_start_sound(0, SFX_OOF); return
      end if
    case (27, 34)
      if (p < 0) return
      if (.not. has_key(p, 2, 5)) then
        call set_message(p, 'need yellow key for door'); call s_start_sound(0, SFX_OOF); return
      end if
    case (28, 33)
      if (p < 0) return
      if (.not. has_key(p, 3, 6)) then
        call set_message(p, 'need red key for door'); call s_start_sound(0, SFX_OOF); return
      end if
    end select
    if (lines(ld)%sidenum(2) == -1) call fatal('EV_VerticalDoor: DR special type on 1-sided linedef')
    sec = sides(lines(ld)%sidenum(2))%sector
    if (sectors(sec)%specialdata /= 0) then
      d = sectors(sec)%specialdata
      select case (lines(ld)%special)
      case (1, 26, 27, 28, 117)
        select case (mv(d)%kind)
        case (TK_DOOR)
          call flip(mv(d)%direction)
        case (TK_PLAT)
          call flip(mv(d)%wait)
        case (TK_CEILING)
          call flip(mv(d)%speed)
        case (TK_FLOOR)
          call flip(mv(d)%newspecial)
        end select
        return
      end select
    end if
    select case (lines(ld)%special)
    case (117, 118)
      call s_start_sound(sec_origin(sec), SFX_BDOPN)
    case default
      call s_start_sound(sec_origin(sec), SFX_DOROPN)
    end select
    d = new_mover(TK_DOOR)
    sectors(sec)%specialdata = d
    mv(d)%sector = sec
    mv(d)%direction = 1
    mv(d)%speed = 2*FRACUNIT
    mv(d)%topwait = 150
    select case (lines(ld)%special)
    case (1, 26, 27, 28)
      mv(d)%type = DR_NORMAL
    case (31, 32, 33, 34)
      mv(d)%type = DR_OPEN
      lines(ld)%special = 0
    case (117)
      mv(d)%type = DR_BLAZERAISE
      mv(d)%speed = 8*FRACUNIT
    case (118)
      mv(d)%type = DR_BLAZEOPEN
      lines(ld)%special = 0
      mv(d)%speed = 8*FRACUNIT
    end select
    mv(d)%topheight = find_lowest_ceiling_surrounding(sec) - 4*FRACUNIT
  contains
    subroutine flip(v)
      integer, intent(inout) :: v
      if (v == -1) then
        v = 1
      else if (p >= 0) then
        v = -1
      end if
    end subroutine
  end subroutine

  subroutine spawn_door_close_in_30(sec)
    integer, intent(in) :: sec
    integer :: d
    d = new_mover(TK_DOOR)
    sectors(sec)%specialdata = d
    sectors(sec)%special = 0
    mv(d)%sector = sec
    mv(d)%direction = 0
    mv(d)%type = DR_NORMAL
    mv(d)%speed = 2*FRACUNIT
    mv(d)%topcountdown = 30 * 35
  end subroutine

  subroutine spawn_door_raise_in_5_mins(sec)
    integer, intent(in) :: sec
    integer :: d
    d = new_mover(TK_DOOR)
    sectors(sec)%specialdata = d
    sectors(sec)%special = 0
    mv(d)%sector = sec
    mv(d)%direction = 2
    mv(d)%type = DR_RAISEIN5MINS
    mv(d)%speed = 2*FRACUNIT
    mv(d)%topheight = find_lowest_ceiling_surrounding(sec) - 4*FRACUNIT
    mv(d)%topwait = 150
    mv(d)%topcountdown = 5 * 60 * 35
  end subroutine

  ! ---- floors
  subroutine t_move_floor(f)
    integer, intent(in) :: f
    integer :: res, sec
    sec = mv(f)%sector
    res = move_plane(sec, mv(f)%speed, mv(f)%floordestheight, mv(f)%crush, 0, mv(f)%direction)
    if (iand(leveltime, 7) == 0) call s_start_sound(sec_origin(sec), SFX_STNMOV)
    if (res == RES_PASTDEST) then
      sectors(sec)%specialdata = 0
      if (mv(f)%direction == 1) then
        if (mv(f)%type == FT_DONUTRAISE) then
          sectors(sec)%special = mv(f)%newspecial
          sectors(sec)%floorpic = mv(f)%texture
        end if
      else if (mv(f)%direction == -1) then
        if (mv(f)%type == FT_LOWERANDCHANGE) then
          sectors(sec)%special = mv(f)%newspecial
          sectors(sec)%floorpic = mv(f)%texture
        end if
      end if
      call remove_mover(f)
      if (gameversion /= GV_12) call s_start_sound(sec_origin(sec), SFX_PSTOP)
    end if
  end subroutine

  logical function ev_do_floor(tag, ld, type)
    integer, intent(in) :: tag, ld, type
    integer :: secnum, f, sec, i, l, s, minsize, sd
    ev_do_floor = .false.
    secnum = -1
    do
      secnum = find_sector_from_tag(tag, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      ev_do_floor = .true.
      f = new_mover(TK_FLOOR)
      sectors(secnum)%specialdata = f
      mv(f)%type = type
      mv(f)%crush = 0
      mv(f)%sector = secnum
      select case (type)
      case (FT_LOWERFLOOR)
        mv(f)%direction = -1; mv(f)%speed = FRACUNIT
        mv(f)%floordestheight = find_highest_floor_surrounding(secnum)
      case (FT_LOWERTOLOWEST)
        mv(f)%direction = -1; mv(f)%speed = FRACUNIT
        mv(f)%floordestheight = find_lowest_floor_surrounding(secnum)
      case (FT_TURBOLOWER)
        mv(f)%direction = -1; mv(f)%speed = 4*FRACUNIT
        mv(f)%floordestheight = find_highest_floor_surrounding(secnum)
        if (gameversion == GV_12 .or. mv(f)%floordestheight /= sectors(secnum)%floorheight) &
          mv(f)%floordestheight = mv(f)%floordestheight + 8*FRACUNIT
      case (FT_RAISEFLOOR, FT_RAISEFLOORCRUSH)
        if (type == FT_RAISEFLOORCRUSH) mv(f)%crush = 1
        mv(f)%direction = 1; mv(f)%speed = FRACUNIT
        mv(f)%floordestheight = find_lowest_ceiling_surrounding(secnum)
        if (mv(f)%floordestheight > sectors(secnum)%ceilingheight) mv(f)%floordestheight = sectors(secnum)%ceilingheight
        if (type == FT_RAISEFLOORCRUSH) mv(f)%floordestheight = mv(f)%floordestheight - 8*FRACUNIT
      case (FT_RAISEFLOORTURBO)
        mv(f)%direction = 1; mv(f)%speed = 4*FRACUNIT
        mv(f)%floordestheight = find_next_highest_floor(secnum, sectors(secnum)%floorheight)
      case (FT_RAISEFLOORTONEAREST)
        mv(f)%direction = 1; mv(f)%speed = FRACUNIT
        mv(f)%floordestheight = find_next_highest_floor(secnum, sectors(secnum)%floorheight)
      case (FT_RAISEFLOOR24)
        mv(f)%direction = 1; mv(f)%speed = FRACUNIT
        mv(f)%floordestheight = sectors(secnum)%floorheight + 24*FRACUNIT
      case (FT_RAISEFLOOR512)
        mv(f)%direction = 1; mv(f)%speed = FRACUNIT
        mv(f)%floordestheight = sectors(secnum)%floorheight + 512*FRACUNIT
      case (FT_RAISEFLOOR24ANDCHANGE)
        mv(f)%direction = 1; mv(f)%speed = FRACUNIT
        mv(f)%floordestheight = sectors(secnum)%floorheight + 24*FRACUNIT
        sectors(secnum)%floorpic = sectors(lines(ld)%frontsector)%floorpic
        sectors(secnum)%special = sectors(lines(ld)%frontsector)%special
      case (FT_RAISETOTEXTURE)
        minsize = MAXINT
        mv(f)%direction = 1; mv(f)%speed = FRACUNIT
        do i = 0, sectors(secnum)%linecount - 1
          l = line_of_sector(secnum, i)
          if (iand(lines(l)%flags, 4) /= 0) then
            do s = 1, 2
              sd = lines(l)%sidenum(s)
              if (sd < 0) cycle
              if (texheight(sides(sd)%bottomtexture) * FRACUNIT < minsize) &
                minsize = texheight(sides(sd)%bottomtexture) * FRACUNIT
            end do
          end if
        end do
        mv(f)%floordestheight = sectors(secnum)%floorheight + minsize
      case (FT_LOWERANDCHANGE)
        mv(f)%direction = -1; mv(f)%speed = FRACUNIT
        mv(f)%floordestheight = find_lowest_floor_surrounding(secnum)
        mv(f)%texture = sectors(secnum)%floorpic
        sec = secnum
        i = 0
        do while (i < sectors(sec)%linecount)
          l = line_of_sector(secnum, i)
          if (l < 0) exit
          if (iand(lines(l)%flags, 4) /= 0) then
            if (sides(lines(l)%sidenum(1))%sector == secnum) then
              if (lines(l)%sidenum(2) < 0) then
                i = i + 1; cycle
              end if
              sec = sides(lines(l)%sidenum(2))%sector
            else
              sec = sides(lines(l)%sidenum(1))%sector
            end if
            if (gameversion == GV_12 .or. sectors(sec)%floorheight == mv(f)%floordestheight) then
              mv(f)%texture = sectors(sec)%floorpic
              mv(f)%newspecial = sectors(sec)%special
              exit
            end if
          end if
          i = i + 1
        end do
      end select
    end do
  end function

  logical function ev_build_stairs(tag, type)
    integer, intent(in) :: tag, type
    integer :: secnum, sec, f, texture, i, l, tsec, newsecnum
    integer(int32) :: speed, stairsize, height
    logical :: ok
    ev_build_stairs = .false.
    secnum = -1
    do
      secnum = find_sector_from_tag(tag, secnum)
      if (secnum < 0) exit
      sec = secnum
      if (sectors(sec)%specialdata /= 0) cycle
      ev_build_stairs = .true.
      f = new_mover(TK_FLOOR)
      sectors(sec)%specialdata = f
      mv(f)%direction = 1
      mv(f)%sector = sec
      if (type == 0) then
        speed = FRACUNIT / 4; stairsize = 8*FRACUNIT
      else
        speed = FRACUNIT * 4; stairsize = 16*FRACUNIT
      end if
      mv(f)%speed = speed
      height = sectors(sec)%floorheight + stairsize
      mv(f)%floordestheight = height
      mv(f)%type = FT_LOWERFLOOR
      mv(f)%crush = 10
      texture = sectors(sec)%floorpic
      do
        ok = .false.
        do i = 0, sectors(sec)%linecount - 1
          l = line_of_sector(sec, i)
          if (iand(lines(l)%flags, 4) == 0) cycle
          tsec = lines(l)%frontsector
          newsecnum = tsec
          if (secnum /= newsecnum) cycle
          tsec = lines(l)%backsector
          if (tsec < 0) cycle
          newsecnum = tsec
          if (sectors(tsec)%floorpic /= texture) cycle
          height = height + stairsize
          if (sectors(tsec)%specialdata /= 0) cycle
          sec = tsec
          secnum = newsecnum
          f = new_mover(TK_FLOOR)
          sectors(sec)%specialdata = f
          mv(f)%direction = 1
          mv(f)%sector = sec
          mv(f)%speed = speed
          mv(f)%floordestheight = height
          mv(f)%type = FT_LOWERFLOOR
          mv(f)%crush = 10
          ok = .true.
          exit
        end do
        if (.not. ok) exit
      end do
    end do
  end function

  logical function ev_do_donut(tag)
    integer, intent(in) :: tag
    integer :: secnum, s1, s2, s3, i, l, f, pic
    integer(int32) :: h
    ev_do_donut = .false.
    secnum = -1
    do
      secnum = find_sector_from_tag(tag, secnum)
      if (secnum < 0) exit
      s1 = secnum
      if (sectors(s1)%specialdata /= 0) cycle
      ev_do_donut = .true.
      s2 = next_sector(line_of_sector(s1, 0), s1)
      if (s2 < 0) exit
      do i = 0, sectors(s2)%linecount - 1
        l = line_of_sector(s2, i)
        s3 = lines(l)%backsector
        if (s3 == s1) cycle
        if (s3 < 0) then
          h = 0; pic = 22
        else
          h = sectors(s3)%floorheight; pic = sectors(s3)%floorpic
        end if
        f = new_mover(TK_FLOOR)
        sectors(s2)%specialdata = f
        mv(f)%type = FT_DONUTRAISE
        mv(f)%crush = 0
        mv(f)%direction = 1
        mv(f)%sector = s2
        mv(f)%speed = FRACUNIT / 2
        mv(f)%texture = pic
        mv(f)%newspecial = 0
        mv(f)%floordestheight = h
        f = new_mover(TK_FLOOR)
        sectors(s1)%specialdata = f
        mv(f)%type = FT_LOWERFLOOR
        mv(f)%crush = 0
        mv(f)%direction = -1
        mv(f)%sector = s1
        mv(f)%speed = FRACUNIT / 2
        mv(f)%floordestheight = h
        exit
      end do
    end do
  end function

  ! ---- ceilings
  subroutine t_move_ceiling(c)
    integer, intent(in) :: c
    integer :: res, sec
    sec = mv(c)%sector
    select case (mv(c)%direction)
    case (1)
      res = move_plane(sec, mv(c)%speed, mv(c)%topheight, 0, 1, mv(c)%direction)
      if (iand(leveltime, 7) == 0 .and. mv(c)%type /= CT_SILENTCRUSHANDRAISE) &
        call s_start_sound(sec_origin(sec), SFX_STNMOV)
      if (res == RES_PASTDEST) then
        select case (mv(c)%type)
        case (CT_RAISETOHIGHEST)
          call remove_active_ceiling(c)
        case (CT_SILENTCRUSHANDRAISE)
          call s_start_sound(sec_origin(sec), SFX_PSTOP)
          mv(c)%direction = -1
        case (CT_FASTCRUSHANDRAISE, CT_CRUSHANDRAISE)
          mv(c)%direction = -1
        end select
      end if
    case (-1)
      res = move_plane(sec, mv(c)%speed, mv(c)%bottomheight, mv(c)%crush, 1, mv(c)%direction)
      if (iand(leveltime, 7) == 0 .and. mv(c)%type /= CT_SILENTCRUSHANDRAISE) &
        call s_start_sound(sec_origin(sec), SFX_STNMOV)
      if (res == RES_PASTDEST) then
        select case (mv(c)%type)
        case (CT_SILENTCRUSHANDRAISE)
          call s_start_sound(sec_origin(sec), SFX_PSTOP)
          mv(c)%speed = FRACUNIT
          mv(c)%direction = 1
        case (CT_CRUSHANDRAISE)
          mv(c)%speed = FRACUNIT
          mv(c)%direction = 1
        case (CT_FASTCRUSHANDRAISE)
          mv(c)%direction = 1
        case (CT_LOWERANDCRUSH, CT_LOWERTOFLOOR)
          call remove_active_ceiling(c)
        end select
      else if (res == RES_CRUSHED) then
        select case (mv(c)%type)
        case (CT_SILENTCRUSHANDRAISE, CT_CRUSHANDRAISE, CT_LOWERANDCRUSH)
          mv(c)%speed = FRACUNIT / 8
        end select
      end if
    end select
  end subroutine

  subroutine remove_active_ceiling(c)
    integer, intent(in) :: c
    integer :: i
    do i = 1, 30
      if (activeceilings(i) == c) then
        sectors(mv(c)%sector)%specialdata = 0
        call remove_mover(c)
        activeceilings(i) = 0
        exit
      end if
    end do
  end subroutine

  subroutine activate_in_stasis_ceiling(tag)
    integer, intent(in) :: tag
    integer :: i, c
    do i = 1, 30
      c = activeceilings(i)
      if (c /= 0) then
        if (mv(c)%tag == tag .and. mv(c)%direction == 0) then
          mv(c)%direction = mv(c)%olddirection
          mv(c)%active = .true.
        end if
      end if
    end do
  end subroutine

  logical function ev_ceiling_crush_stop(tag)
    integer, intent(in) :: tag
    integer :: i, c
    ev_ceiling_crush_stop = .false.
    do i = 1, 30
      c = activeceilings(i)
      if (c /= 0) then
        if (mv(c)%tag == tag .and. mv(c)%direction /= 0) then
          mv(c)%olddirection = mv(c)%direction
          mv(c)%active = .false.
          mv(c)%direction = 0
          ev_ceiling_crush_stop = .true.
        end if
      end if
    end do
  end function

  logical function ev_do_ceiling(tag, type)
    integer, intent(in) :: tag, type
    integer :: secnum, c, i
    ev_do_ceiling = .false.
    if (type == CT_FASTCRUSHANDRAISE .or. type == CT_SILENTCRUSHANDRAISE .or. type == CT_CRUSHANDRAISE) &
      call activate_in_stasis_ceiling(tag)
    secnum = -1
    do
      secnum = find_sector_from_tag(tag, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      ev_do_ceiling = .true.
      c = new_mover(TK_CEILING)
      sectors(secnum)%specialdata = c
      mv(c)%sector = secnum
      mv(c)%crush = 0
      select case (type)
      case (CT_FASTCRUSHANDRAISE)
        mv(c)%crush = 1
        mv(c)%topheight = sectors(secnum)%ceilingheight
        mv(c)%bottomheight = sectors(secnum)%floorheight + 8*FRACUNIT
        mv(c)%direction = -1
        mv(c)%speed = 2*FRACUNIT
      case (CT_SILENTCRUSHANDRAISE, CT_CRUSHANDRAISE, CT_LOWERANDCRUSH, CT_LOWERTOFLOOR)
        if (type == CT_SILENTCRUSHANDRAISE .or. type == CT_CRUSHANDRAISE) then
          mv(c)%crush = 1
          mv(c)%topheight = sectors(secnum)%ceilingheight
        end if
        mv(c)%bottomheight = sectors(secnum)%floorheight
        if (type /= CT_LOWERTOFLOOR) mv(c)%bottomheight = mv(c)%bottomheight + 8*FRACUNIT
        mv(c)%direction = -1
        mv(c)%speed = FRACUNIT
      case (CT_RAISETOHIGHEST)
        mv(c)%topheight = find_highest_ceiling_surrounding(secnum)
        mv(c)%direction = 1
        mv(c)%speed = FRACUNIT
      end select
      mv(c)%tag = sectors(secnum)%tag
      mv(c)%type = type
      do i = 1, 30
        if (activeceilings(i) == 0) then
          activeceilings(i) = c
          exit
        end if
      end do
    end do
  end function

  ! ---- lifts
  subroutine t_plat_raise(p)
    integer, intent(in) :: p
    integer :: res, sec
    sec = mv(p)%sector
    select case (mv(p)%status)
    case (0)
      res = move_plane(sec, mv(p)%speed, mv(p)%high, mv(p)%crush, 0, 1)
      if (mv(p)%type == PT_RAISEANDCHANGE .or. mv(p)%type == PT_RAISETONEARESTANDCHANGE) then
        if (iand(leveltime, 7) == 0) call s_start_sound(sec_origin(sec), SFX_STNMOV)
      end if
      if (res == RES_CRUSHED .and. mv(p)%crush == 0) then
        mv(p)%count = mv(p)%wait
        mv(p)%status = 1
        call s_start_sound(sec_origin(sec), SFX_PSTART)
      else if (res == RES_PASTDEST) then
        mv(p)%count = mv(p)%wait
        mv(p)%status = 2
        call s_start_sound(sec_origin(sec), SFX_PSTOP)
        select case (mv(p)%type)
        case (PT_BLAZEDWUS, PT_DOWNWAITUPSTAY, PT_RAISEANDCHANGE)
          call remove_active_plat(p)
        case (PT_RAISETONEARESTANDCHANGE)
          if (gameversion /= GV_12) call remove_active_plat(p)
        end select
      end if
    case (1)
      res = move_plane(sec, mv(p)%speed, mv(p)%low, 0, 0, -1)
      if (res == RES_PASTDEST) then
        mv(p)%count = mv(p)%wait
        mv(p)%status = 2
        call s_start_sound(sec_origin(sec), SFX_PSTOP)
      end if
    case (2)
      mv(p)%count = mv(p)%count - 1
      if (mv(p)%count == 0) then
        if (sectors(sec)%floorheight == mv(p)%low) then
          mv(p)%status = 0
        else
          mv(p)%status = 1
        end if
        call s_start_sound(sec_origin(sec), SFX_PSTART)
      end if
    end select
  end subroutine

  subroutine remove_active_plat(p)
    integer, intent(in) :: p
    integer :: i
    do i = 1, 30
      if (activeplats(i) == p) then
        sectors(mv(p)%sector)%specialdata = 0
        call remove_mover(p)
        activeplats(i) = 0
        return
      end if
    end do
    call fatal("P_RemoveActivePlat: can't find plat!")
  end subroutine

  subroutine activate_in_stasis(tag)
    integer, intent(in) :: tag
    integer :: i, p
    do i = 1, 30
      p = activeplats(i)
      if (p /= 0) then
        if (mv(p)%tag == tag .and. mv(p)%status == 3) then
          mv(p)%status = mv(p)%oldstatus
          mv(p)%active = .true.
        end if
      end if
    end do
  end subroutine

  subroutine ev_stop_plat(tag)
    integer, intent(in) :: tag
    integer :: i, p
    do i = 1, 30
      p = activeplats(i)
      if (p /= 0) then
        if (mv(p)%status /= 3 .and. mv(p)%tag == tag) then
          mv(p)%oldstatus = mv(p)%status
          mv(p)%status = 3
          mv(p)%active = .false.
        end if
      end if
    end do
  end subroutine

  logical function ev_do_plat(ld, type, amount)
    integer, intent(in) :: ld, type, amount
    integer :: secnum, p, i, tag
    ev_do_plat = .false.
    tag = lines(ld)%tag
    if (type == PT_PERPETUALRAISE) call activate_in_stasis(tag)
    secnum = -1
    do
      secnum = find_sector_from_tag(tag, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      ev_do_plat = .true.
      p = new_mover(TK_PLAT)
      mv(p)%type = type
      mv(p)%sector = secnum
      sectors(secnum)%specialdata = p
      mv(p)%crush = 0
      mv(p)%tag = tag
      select case (type)
      case (PT_RAISETONEARESTANDCHANGE)
        mv(p)%speed = FRACUNIT / 2
        sectors(secnum)%floorpic = sectors(sides(lines(ld)%sidenum(1))%sector)%floorpic
        mv(p)%high = find_next_highest_floor(secnum, sectors(secnum)%floorheight)
        mv(p)%wait = 0
        mv(p)%status = 0
        sectors(secnum)%special = 0
        call s_start_sound(sec_origin(secnum), SFX_STNMOV)
      case (PT_RAISEANDCHANGE)
        mv(p)%speed = FRACUNIT / 2
        sectors(secnum)%floorpic = sectors(sides(lines(ld)%sidenum(1))%sector)%floorpic
        mv(p)%high = sectors(secnum)%floorheight + amount * FRACUNIT
        mv(p)%wait = 0
        mv(p)%status = 0
        call s_start_sound(sec_origin(secnum), SFX_STNMOV)
      case (PT_DOWNWAITUPSTAY, PT_BLAZEDWUS)
        if (type == PT_BLAZEDWUS) then
          mv(p)%speed = 8*FRACUNIT
        else
          mv(p)%speed = 4*FRACUNIT
        end if
        mv(p)%low = find_lowest_floor_surrounding(secnum)
        if (mv(p)%low > sectors(secnum)%floorheight) mv(p)%low = sectors(secnum)%floorheight
        mv(p)%high = sectors(secnum)%floorheight
        mv(p)%wait = 105
        mv(p)%status = 1
        call s_start_sound(sec_origin(secnum), SFX_PSTART)
      case (PT_PERPETUALRAISE)
        mv(p)%speed = FRACUNIT
        mv(p)%low = find_lowest_floor_surrounding(secnum)
        if (mv(p)%low > sectors(secnum)%floorheight) mv(p)%low = sectors(secnum)%floorheight
        mv(p)%high = find_highest_floor_surrounding(secnum)
        if (mv(p)%high < sectors(secnum)%floorheight) mv(p)%high = sectors(secnum)%floorheight
        mv(p)%wait = 105
        mv(p)%status = iand(p_random(), 1)
        call s_start_sound(sec_origin(secnum), SFX_PSTART)
      end select
      do i = 1, 31
        if (i == 31) call fatal('P_AddActivePlat: no more plats!')
        if (activeplats(i) == 0) then
          activeplats(i) = p
          exit
        end if
      end do
    end do
  end function

  ! ---- lights
  subroutine t_fire_flicker(f)
    integer, intent(in) :: f
    integer :: amount, sec
    mv(f)%count = mv(f)%count - 1
    if (mv(f)%count /= 0) return
    sec = mv(f)%sector
    amount = iand(p_random(), 3) * 16
    if (sectors(sec)%lightlevel - amount < mv(f)%minlight) then
      sectors(sec)%lightlevel = mv(f)%minlight
    else
      sectors(sec)%lightlevel = mv(f)%maxlight - amount
    end if
    mv(f)%count = 4
  end subroutine

  subroutine spawn_fire_flicker(sec)
    integer, intent(in) :: sec
    integer :: f
    sectors(sec)%special = 0
    f = new_mover(TK_FIRE)
    mv(f)%sector = sec
    mv(f)%maxlight = sectors(sec)%lightlevel
    mv(f)%minlight = find_min_surrounding_light(sec, sectors(sec)%lightlevel) + 16
    mv(f)%count = 4
  end subroutine

  subroutine t_light_flash(f)
    integer, intent(in) :: f
    integer :: sec
    mv(f)%count = mv(f)%count - 1
    if (mv(f)%count /= 0) return
    sec = mv(f)%sector
    if (sectors(sec)%lightlevel == mv(f)%maxlight) then
      sectors(sec)%lightlevel = mv(f)%minlight
      mv(f)%count = iand(p_random(), mv(f)%mintime) + 1
    else
      sectors(sec)%lightlevel = mv(f)%maxlight
      mv(f)%count = iand(p_random(), mv(f)%maxtime) + 1
    end if
  end subroutine

  subroutine spawn_light_flash(sec)
    integer, intent(in) :: sec
    integer :: f
    sectors(sec)%special = 0
    f = new_mover(TK_FLASH)
    mv(f)%sector = sec
    mv(f)%maxlight = sectors(sec)%lightlevel
    mv(f)%minlight = find_min_surrounding_light(sec, sectors(sec)%lightlevel)
    mv(f)%maxtime = 64
    mv(f)%mintime = 7
    mv(f)%count = iand(p_random(), mv(f)%maxtime) + 1
  end subroutine

  subroutine t_strobe_flash(f)
    integer, intent(in) :: f
    integer :: sec
    mv(f)%count = mv(f)%count - 1
    if (mv(f)%count /= 0) return
    sec = mv(f)%sector
    if (sectors(sec)%lightlevel == mv(f)%minlight) then
      sectors(sec)%lightlevel = mv(f)%maxlight
      mv(f)%count = mv(f)%brighttime
    else
      sectors(sec)%lightlevel = mv(f)%minlight
      mv(f)%count = mv(f)%darktime
    end if
  end subroutine

  subroutine spawn_strobe_flash(sec, fastorslow, insync)
    integer, intent(in) :: sec, fastorslow
    logical, intent(in) :: insync
    integer :: f
    f = new_mover(TK_STROBE)
    mv(f)%sector = sec
    mv(f)%darktime = fastorslow
    mv(f)%brighttime = 5
    mv(f)%maxlight = sectors(sec)%lightlevel
    mv(f)%minlight = find_min_surrounding_light(sec, sectors(sec)%lightlevel)
    if (mv(f)%minlight == mv(f)%maxlight) mv(f)%minlight = 0
    sectors(sec)%special = 0
    if (.not. insync) then
      mv(f)%count = iand(p_random(), 7) + 1
    else
      mv(f)%count = 1
    end if
  end subroutine

  subroutine t_glow(g)
    integer, intent(in) :: g
    integer :: sec
    sec = mv(g)%sector
    select case (mv(g)%direction)
    case (-1)
      sectors(sec)%lightlevel = sectors(sec)%lightlevel - 8
      if (sectors(sec)%lightlevel <= mv(g)%minlight) then
        sectors(sec)%lightlevel = sectors(sec)%lightlevel + 8
        mv(g)%direction = 1
      end if
    case (1)
      sectors(sec)%lightlevel = sectors(sec)%lightlevel + 8
      if (sectors(sec)%lightlevel >= mv(g)%maxlight) then
        sectors(sec)%lightlevel = sectors(sec)%lightlevel - 8
        mv(g)%direction = -1
      end if
    end select
  end subroutine

  subroutine spawn_glowing_light(sec)
    integer, intent(in) :: sec
    integer :: g
    g = new_mover(TK_GLOW)
    mv(g)%sector = sec
    mv(g)%minlight = find_min_surrounding_light(sec, sectors(sec)%lightlevel)
    mv(g)%maxlight = sectors(sec)%lightlevel
    mv(g)%direction = -1
    sectors(sec)%special = 0
  end subroutine

  subroutine ev_start_light_strobing(tag)
    integer, intent(in) :: tag
    integer :: secnum
    secnum = -1
    do
      secnum = find_sector_from_tag(tag, secnum)
      if (secnum < 0) exit
      if (sectors(secnum)%specialdata /= 0) cycle
      call spawn_strobe_flash(secnum, 35, .false.)
    end do
  end subroutine

  subroutine ev_turn_tag_lights_off(tag)
    integer, intent(in) :: tag
    integer :: j, i, mn, t
    do j = 0, numsectors - 1
      if (sectors(j)%tag == tag) then
        mn = sectors(j)%lightlevel
        do i = 0, sectors(j)%linecount - 1
          t = next_sector(line_of_sector(j, i), j)
          if (t < 0) cycle
          if (sectors(t)%lightlevel < mn) mn = sectors(t)%lightlevel
        end do
        sectors(j)%lightlevel = mn
      end if
    end do
  end subroutine

  subroutine ev_light_turn_on(tag, bright0)
    integer, intent(in) :: tag, bright0
    integer :: i, j, t, bright
    bright = bright0
    do i = 0, numsectors - 1
      if (sectors(i)%tag == tag) then
        if (bright == 0) then
          do j = 0, sectors(i)%linecount - 1
            t = next_sector(line_of_sector(i, j), i)
            if (t < 0) cycle
            if (sectors(t)%lightlevel > bright) bright = sectors(t)%lightlevel
          end do
        end if
        sectors(i)%lightlevel = bright
      end if
    end do
  end subroutine

  ! ---- teleport
  logical function ev_teleport(ld, side, thing)
    integer, intent(in) :: ld, side, thing
    integer :: i, n, m, tag, fog, an, p
    integer(int32) :: oldx, oldy, oldz
    ev_teleport = .false.
    if (iand(mo(thing)%flags, MF_MISSILE) /= 0) return
    if (side == 1) return
    tag = lines(ld)%tag
    do i = 0, numsectors - 1
      if (sectors(i)%tag /= tag) cycle
      n = th_head
      do while (n /= 0)
        if (.not. th_removed(n) .and. th_kind(n) == TK_MOBJ) then
          m = th_ref(n)
          if (mo(m)%type == MT_TELEPORT_DESTINATION) then
            if (mobj_sector(m) == i) then
              oldx = mo(thing)%x; oldy = mo(thing)%y; oldz = mo(thing)%z
              if (.not. teleport_move(thing, mo(m)%x, mo(m)%y)) return
              if (gameversion /= GV_FINAL) mo(thing)%z = mo(thing)%floorz
              p = mo(thing)%player
              if (p >= 0) players(p)%viewz = mo(thing)%z + players(p)%viewheight
              fog = spawn_mobj(oldx, oldy, oldz, MT_TELEPORT_FOG)
              call s_start_sound(fog, SFX_TELEPT)
              an = fineidx(mo(m)%angle)
              fog = spawn_mobj(mo(m)%x + 20 * finecosine(an), mo(m)%y + 20 * finesine(an), mo(thing)%z, MT_TELEPORT_FOG)
              call s_start_sound(fog, SFX_TELEPT)
              if (p >= 0) mo(thing)%reactiontime = 18
              mo(thing)%angle = mo(m)%angle
              mo(thing)%momx = 0; mo(thing)%momy = 0; mo(thing)%momz = 0
              ev_teleport = .true.
              return
            end if
          end if
        end if
        n = th_next(n)
      end do
    end do
  end function

  ! ---- switches
  subroutine start_button(ld, w, texture, time)
    integer, intent(in) :: ld, w, texture, time
    integer :: i
    do i = 1, MAXBUTTONS
      if (btn_timer(i) /= 0 .and. btn_line(i) == ld) return
    end do
    do i = 1, MAXBUTTONS
      if (btn_timer(i) == 0) then
        btn_line(i) = ld
        btn_where(i) = w
        btn_texture(i) = texture
        btn_timer(i) = time
        btn_sector(i) = lines(ld)%frontsector
        return
      end if
    end do
    call fatal('P_StartButton: no button slots left!')
  end subroutine

  subroutine change_switch_texture(ld, useagain)
    integer, intent(in) :: ld
    logical, intent(in) :: useagain
    integer :: textop, texmid, texbot, i, sd, org, other
    if (.not. useagain) lines(ld)%special = 0
    sd = lines(ld)%sidenum(1)
    textop = sides(sd)%toptexture
    texmid = sides(sd)%midtexture
    texbot = sides(sd)%bottomtexture
    org = 0
    if (btn_sector(1) >= 0) org = sec_origin(btn_sector(1))
    do i = 0, numswitchlist - 1
      other = switchlist(ieor(i, 1))
      if (switchlist(i) == textop) then
        call s_start_sound(org, SFX_SWTCHN)
        sides(sd)%toptexture = other
        if (useagain) call start_button(ld, 0, switchlist(i), 35)
        return
      else if (switchlist(i) == texmid) then
        call s_start_sound(org, SFX_SWTCHN)
        sides(sd)%midtexture = other
        if (useagain) call start_button(ld, 1, switchlist(i), 35)
        return
      else if (switchlist(i) == texbot) then
        call s_start_sound(org, SFX_SWTCHN)
        sides(sd)%bottomtexture = other
        if (useagain) call start_button(ld, 2, switchlist(i), 35)
        return
      end if
    end do
  end subroutine

  ! ---- line triggers
  subroutine cross_special_line(ld, side, thing)
    integer, intent(in) :: ld, side, thing
    logical :: ok, d
    integer :: tag
    if (gameversion == GV_12) then
      if (lines(ld)%special > 98 .and. lines(ld)%special /= 104) return
    else
      if (mo(thing)%player < 0) then
        select case (mo(thing)%type)
        case (MT_ROCKET, MT_PLASMA_SHOT, MT_BFG_SHOT, MT_IMP_SHOT, MT_CACODEMON_SHOT, MT_BARON_SHOT)
          return
        end select
      end if
    end if
    if (mo(thing)%player < 0) then
      select case (lines(ld)%special)
      case (39, 97, 125, 126, 4, 10, 88)
        ok = .true.
      case default
        ok = .false.
      end select
      if (.not. ok) return
    end if
    tag = lines(ld)%tag
    select case (lines(ld)%special)
    case (2); d = ev_do_door(tag, ld, DR_OPEN); lines(ld)%special = 0
    case (3); d = ev_do_door(tag, ld, DR_CLOSE); lines(ld)%special = 0
    case (4); d = ev_do_door(tag, ld, DR_NORMAL); lines(ld)%special = 0
    case (5); d = ev_do_floor(tag, ld, FT_RAISEFLOOR); lines(ld)%special = 0
    case (6); d = ev_do_ceiling(tag, CT_FASTCRUSHANDRAISE); lines(ld)%special = 0
    case (8); d = ev_build_stairs(tag, 0); lines(ld)%special = 0
    case (10); d = ev_do_plat(ld, PT_DOWNWAITUPSTAY, 0); lines(ld)%special = 0
    case (12); call ev_light_turn_on(tag, 0); lines(ld)%special = 0
    case (13); call ev_light_turn_on(tag, 255); lines(ld)%special = 0
    case (16); d = ev_do_door(tag, ld, DR_CLOSE30THENOPEN); lines(ld)%special = 0
    case (17); call ev_start_light_strobing(tag); lines(ld)%special = 0
    case (19); d = ev_do_floor(tag, ld, FT_LOWERFLOOR); lines(ld)%special = 0
    case (22); d = ev_do_plat(ld, PT_RAISETONEARESTANDCHANGE, 0); lines(ld)%special = 0
    case (25); d = ev_do_ceiling(tag, CT_CRUSHANDRAISE); lines(ld)%special = 0
    case (30); d = ev_do_floor(tag, ld, FT_RAISETOTEXTURE); lines(ld)%special = 0
    case (35); call ev_light_turn_on(tag, 35); lines(ld)%special = 0
    case (36); d = ev_do_floor(tag, ld, FT_TURBOLOWER); lines(ld)%special = 0
    case (37); d = ev_do_floor(tag, ld, FT_LOWERANDCHANGE); lines(ld)%special = 0
    case (38); d = ev_do_floor(tag, ld, FT_LOWERTOLOWEST); lines(ld)%special = 0
    case (39); d = ev_teleport(ld, side, thing); lines(ld)%special = 0
    case (40)
      d = ev_do_ceiling(tag, CT_RAISETOHIGHEST)
      d = ev_do_floor(tag, ld, FT_LOWERTOLOWEST)
      lines(ld)%special = 0
    case (44); d = ev_do_ceiling(tag, CT_LOWERANDCRUSH); lines(ld)%special = 0
    case (52); call exit_level()
    case (53); d = ev_do_plat(ld, PT_PERPETUALRAISE, 0); lines(ld)%special = 0
    case (54); call ev_stop_plat(tag); lines(ld)%special = 0
    case (56); d = ev_do_floor(tag, ld, FT_RAISEFLOORCRUSH); lines(ld)%special = 0
    case (57); d = ev_ceiling_crush_stop(tag); lines(ld)%special = 0
    case (58); d = ev_do_floor(tag, ld, FT_RAISEFLOOR24); lines(ld)%special = 0
    case (59); d = ev_do_floor(tag, ld, FT_RAISEFLOOR24ANDCHANGE); lines(ld)%special = 0
    case (104); call ev_turn_tag_lights_off(tag); lines(ld)%special = 0
    case (108); d = ev_do_door(tag, ld, DR_BLAZERAISE); lines(ld)%special = 0
    case (109); d = ev_do_door(tag, ld, DR_BLAZEOPEN); lines(ld)%special = 0
    case (100); d = ev_build_stairs(tag, 1); lines(ld)%special = 0
    case (110); d = ev_do_door(tag, ld, DR_BLAZECLOSE); lines(ld)%special = 0
    case (119); d = ev_do_floor(tag, ld, FT_RAISEFLOORTONEAREST); lines(ld)%special = 0
    case (121); d = ev_do_plat(ld, PT_BLAZEDWUS, 0); lines(ld)%special = 0
    case (124); call secret_exit_level()
    case (125)
      if (mo(thing)%player < 0) then
        d = ev_teleport(ld, side, thing); lines(ld)%special = 0
      end if
    case (130); d = ev_do_floor(tag, ld, FT_RAISEFLOORTURBO); lines(ld)%special = 0
    case (141); d = ev_do_ceiling(tag, CT_SILENTCRUSHANDRAISE); lines(ld)%special = 0
    case (72); d = ev_do_ceiling(tag, CT_LOWERANDCRUSH)
    case (73); d = ev_do_ceiling(tag, CT_CRUSHANDRAISE)
    case (74); d = ev_ceiling_crush_stop(tag)
    case (75); d = ev_do_door(tag, ld, DR_CLOSE)
    case (76); d = ev_do_door(tag, ld, DR_CLOSE30THENOPEN)
    case (77); d = ev_do_ceiling(tag, CT_FASTCRUSHANDRAISE)
    case (79); call ev_light_turn_on(tag, 35)
    case (80); call ev_light_turn_on(tag, 0)
    case (81); call ev_light_turn_on(tag, 255)
    case (82); d = ev_do_floor(tag, ld, FT_LOWERTOLOWEST)
    case (83); d = ev_do_floor(tag, ld, FT_LOWERFLOOR)
    case (84); d = ev_do_floor(tag, ld, FT_LOWERANDCHANGE)
    case (86); d = ev_do_door(tag, ld, DR_OPEN)
    case (87); d = ev_do_plat(ld, PT_PERPETUALRAISE, 0)
    case (88); d = ev_do_plat(ld, PT_DOWNWAITUPSTAY, 0)
    case (89); call ev_stop_plat(tag)
    case (90); d = ev_do_door(tag, ld, DR_NORMAL)
    case (91); d = ev_do_floor(tag, ld, FT_RAISEFLOOR)
    case (92); d = ev_do_floor(tag, ld, FT_RAISEFLOOR24)
    case (93); d = ev_do_floor(tag, ld, FT_RAISEFLOOR24ANDCHANGE)
    case (94); d = ev_do_floor(tag, ld, FT_RAISEFLOORCRUSH)
    case (95); d = ev_do_plat(ld, PT_RAISETONEARESTANDCHANGE, 0)
    case (96); d = ev_do_floor(tag, ld, FT_RAISETOTEXTURE)
    case (97); d = ev_teleport(ld, side, thing)
    case (98); d = ev_do_floor(tag, ld, FT_TURBOLOWER)
    case (105); d = ev_do_door(tag, ld, DR_BLAZERAISE)
    case (106); d = ev_do_door(tag, ld, DR_BLAZEOPEN)
    case (107); d = ev_do_door(tag, ld, DR_BLAZECLOSE)
    case (120); d = ev_do_plat(ld, PT_BLAZEDWUS, 0)
    case (126)
      if (mo(thing)%player < 0) d = ev_teleport(ld, side, thing)
    case (128); d = ev_do_floor(tag, ld, FT_RAISEFLOORTONEAREST)
    case (129); d = ev_do_floor(tag, ld, FT_RAISEFLOORTURBO)
    end select
  end subroutine

  subroutine shoot_special_line(thing, ld)
    integer, intent(in) :: thing, ld
    logical :: d
    if (mo(thing)%player < 0) then
      if (lines(ld)%special /= 46) return
    end if
    select case (lines(ld)%special)
    case (24)
      d = ev_do_floor(lines(ld)%tag, ld, FT_RAISEFLOOR)
      call change_switch_texture(ld, .false.)
    case (46)
      d = ev_do_door(lines(ld)%tag, ld, DR_OPEN)
      call change_switch_texture(ld, .true.)
    case (47)
      d = ev_do_plat(ld, PT_RAISETONEARESTANDCHANGE, 0)
      call change_switch_texture(ld, .false.)
    end select
  end subroutine

  logical function use_special_line(thing, ld, side)
    integer, intent(in) :: thing, ld, side
    integer :: tag
    use_special_line = .false.
    if (side /= 0) then
      if (lines(ld)%special /= 124) return
    end if
    if (mo(thing)%player < 0) then
      if (iand(lines(ld)%flags, 32) /= 0) return
      select case (lines(ld)%special)
      case (1, 32, 33, 34)
      case default
        return
      end select
    end if
    use_special_line = .true.
    tag = lines(ld)%tag
    select case (lines(ld)%special)
    case (1, 26, 27, 28, 31, 32, 33, 34, 117, 118)
      call ev_vertical_door(ld, thing)
    case (7); if (ev_build_stairs(tag, 0)) call change_switch_texture(ld, .false.)
    case (9); if (ev_do_donut(tag)) call change_switch_texture(ld, .false.)
    case (11)
      call change_switch_texture(ld, .false.)
      call exit_level()
    case (14); if (ev_do_plat(ld, PT_RAISEANDCHANGE, 32)) call change_switch_texture(ld, .false.)
    case (15); if (ev_do_plat(ld, PT_RAISEANDCHANGE, 24)) call change_switch_texture(ld, .false.)
    case (18); if (ev_do_floor(tag, ld, FT_RAISEFLOORTONEAREST)) call change_switch_texture(ld, .false.)
    case (20); if (ev_do_plat(ld, PT_RAISETONEARESTANDCHANGE, 0)) call change_switch_texture(ld, .false.)
    case (21); if (ev_do_plat(ld, PT_DOWNWAITUPSTAY, 0)) call change_switch_texture(ld, .false.)
    case (23); if (ev_do_floor(tag, ld, FT_LOWERTOLOWEST)) call change_switch_texture(ld, .false.)
    case (29); if (ev_do_door(tag, ld, DR_NORMAL)) call change_switch_texture(ld, .false.)
    case (41); if (ev_do_ceiling(tag, CT_LOWERTOFLOOR)) call change_switch_texture(ld, .false.)
    case (71); if (ev_do_floor(tag, ld, FT_TURBOLOWER)) call change_switch_texture(ld, .false.)
    case (49); if (ev_do_ceiling(tag, CT_CRUSHANDRAISE)) call change_switch_texture(ld, .false.)
    case (50); if (ev_do_door(tag, ld, DR_CLOSE)) call change_switch_texture(ld, .false.)
    case (51)
      call change_switch_texture(ld, .false.)
      call secret_exit_level()
    case (55); if (ev_do_floor(tag, ld, FT_RAISEFLOORCRUSH)) call change_switch_texture(ld, .false.)
    case (101); if (ev_do_floor(tag, ld, FT_RAISEFLOOR)) call change_switch_texture(ld, .false.)
    case (102); if (ev_do_floor(tag, ld, FT_LOWERFLOOR)) call change_switch_texture(ld, .false.)
    case (103); if (ev_do_door(tag, ld, DR_OPEN)) call change_switch_texture(ld, .false.)
    case (111); if (ev_do_door(tag, ld, DR_BLAZERAISE)) call change_switch_texture(ld, .false.)
    case (112); if (ev_do_door(tag, ld, DR_BLAZEOPEN)) call change_switch_texture(ld, .false.)
    case (113); if (ev_do_door(tag, ld, DR_BLAZECLOSE)) call change_switch_texture(ld, .false.)
    case (122); if (ev_do_plat(ld, PT_BLAZEDWUS, 0)) call change_switch_texture(ld, .false.)
    case (127); if (ev_build_stairs(tag, 1)) call change_switch_texture(ld, .false.)
    case (131); if (ev_do_floor(tag, ld, FT_RAISEFLOORTURBO)) call change_switch_texture(ld, .false.)
    case (133, 135, 137); if (ev_do_locked_door(ld, DR_BLAZEOPEN, thing)) call change_switch_texture(ld, .false.)
    case (140); if (ev_do_floor(tag, ld, FT_RAISEFLOOR512)) call change_switch_texture(ld, .false.)
    case (42); if (ev_do_door(tag, ld, DR_CLOSE)) call change_switch_texture(ld, .true.)
    case (43); if (ev_do_ceiling(tag, CT_LOWERTOFLOOR)) call change_switch_texture(ld, .true.)
    case (45); if (ev_do_floor(tag, ld, FT_LOWERFLOOR)) call change_switch_texture(ld, .true.)
    case (60); if (ev_do_floor(tag, ld, FT_LOWERTOLOWEST)) call change_switch_texture(ld, .true.)
    case (61); if (ev_do_door(tag, ld, DR_OPEN)) call change_switch_texture(ld, .true.)
    case (62); if (ev_do_plat(ld, PT_DOWNWAITUPSTAY, 1)) call change_switch_texture(ld, .true.)
    case (63); if (ev_do_door(tag, ld, DR_NORMAL)) call change_switch_texture(ld, .true.)
    case (64); if (ev_do_floor(tag, ld, FT_RAISEFLOOR)) call change_switch_texture(ld, .true.)
    case (66); if (ev_do_plat(ld, PT_RAISEANDCHANGE, 24)) call change_switch_texture(ld, .true.)
    case (67); if (ev_do_plat(ld, PT_RAISEANDCHANGE, 32)) call change_switch_texture(ld, .true.)
    case (65); if (ev_do_floor(tag, ld, FT_RAISEFLOORCRUSH)) call change_switch_texture(ld, .true.)
    case (68); if (ev_do_plat(ld, PT_RAISETONEARESTANDCHANGE, 0)) call change_switch_texture(ld, .true.)
    case (69); if (ev_do_floor(tag, ld, FT_RAISEFLOORTONEAREST)) call change_switch_texture(ld, .true.)
    case (70); if (ev_do_floor(tag, ld, FT_TURBOLOWER)) call change_switch_texture(ld, .true.)
    case (114); if (ev_do_door(tag, ld, DR_BLAZERAISE)) call change_switch_texture(ld, .true.)
    case (115); if (ev_do_door(tag, ld, DR_BLAZEOPEN)) call change_switch_texture(ld, .true.)
    case (116); if (ev_do_door(tag, ld, DR_BLAZECLOSE)) call change_switch_texture(ld, .true.)
    case (123); if (ev_do_plat(ld, PT_BLAZEDWUS, 0)) call change_switch_texture(ld, .true.)
    case (132); if (ev_do_floor(tag, ld, FT_RAISEFLOORTURBO)) call change_switch_texture(ld, .true.)
    case (99, 134, 136); if (ev_do_locked_door(ld, DR_BLAZEOPEN, thing)) call change_switch_texture(ld, .true.)
    case (138)
      call ev_light_turn_on(tag, 255)
      call change_switch_texture(ld, .true.)
    case (139)
      call ev_light_turn_on(tag, 35)
      call change_switch_texture(ld, .true.)
    end select
  end function

  ! ---- per tic
  subroutine update_specials()
    integer :: a, i, pic, sd, ld
    if (levelTimer) then
      levelTimeCount = levelTimeCount - 1
      if (levelTimeCount == 0) call exit_level()
    end if
    do a = 1, numanims
      do i = anim_basepic(a), anim_basepic(a) + anim_numpics(a) - 1
        pic = anim_basepic(a) + mod(leveltime / anim_speed(a) + i, anim_numpics(a))
        if (anim_istexture(a)) then
          texturetranslation(i) = pic
        else
          if (i >= 0 .and. i < size(flattranslation)) flattranslation(i) = pic
        end if
      end do
    end do
    do i = 1, numlinespecials
      ld = linespeciallist(i)
      if (lines(ld)%special == 48) then
        sd = lines(ld)%sidenum(1)
        sides(sd)%textureoffset = sides(sd)%textureoffset + FRACUNIT
      end if
    end do
    do i = 1, MAXBUTTONS
      if (btn_timer(i) /= 0) then
        btn_timer(i) = btn_timer(i) - 1
        if (btn_timer(i) == 0) then
          sd = lines(btn_line(i))%sidenum(1)
          select case (btn_where(i))
          case (0); sides(sd)%toptexture = btn_texture(i)
          case (1); sides(sd)%midtexture = btn_texture(i)
          case (2); sides(sd)%bottomtexture = btn_texture(i)
          end select
          call s_start_sound(SO_SWITCHBASE - (i - 1), SFX_SWTCHN)
          btn_line(i) = -1; btn_where(i) = 0; btn_texture(i) = 0; btn_sector(i) = -1
        end if
      end if
    end do
  end subroutine

  subroutine spawn_specials()
    integer :: i
    levelTimer = .false.
    if (deathmatch /= 0 .and. timelimit > 0) then
      levelTimer = .true.
      levelTimeCount = timelimit * 60 * 35
    end if
    do i = 0, numsectors - 1
      if (sectors(i)%special == 0) cycle
      select case (sectors(i)%special)
      case (1); call spawn_light_flash(i)
      case (2); call spawn_strobe_flash(i, 15, .false.)
      case (3); call spawn_strobe_flash(i, 35, .false.)
      case (4)
        call spawn_strobe_flash(i, 15, .false.)
        sectors(i)%special = 4
      case (8); call spawn_glowing_light(i)
      case (9); totalsecret = totalsecret + 1
      case (10); call spawn_door_close_in_30(i)
      case (12); call spawn_strobe_flash(i, 35, .true.)
      case (13); call spawn_strobe_flash(i, 15, .true.)
      case (14); call spawn_door_raise_in_5_mins(i)
      case (17)
        if (gameversion /= GV_12) call spawn_fire_flicker(i)
      end select
    end do
    numlinespecials = 0
    do i = 0, numlines - 1
      if (lines(i)%special == 48) then
        if (numlinespecials >= merge(66, 64, gameversion == GV_12)) call fatal('Too many scrolling wall linedefs! (Vanilla limit is 64)')
        numlinespecials = numlinespecials + 1
        linespeciallist(numlinespecials) = i
      end if
    end do
    activeceilings = 0
    activeplats = 0
    btn_line = -1; btn_where = 0; btn_texture = 0; btn_timer = 0; btn_sector = -1
  end subroutine
