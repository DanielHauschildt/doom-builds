! Chapter 08 sec. 0 (neighbors, attached movers), 1 (when specials work: crossing 1.1, using 1.2, shooting 1.3),
! 2 (all line specials -> dispatch), 3 (sector specials), 11 (animations, scrolling walls), 12 (start of a level).
! Decision 9 / 16.5.10 (next higher floor), 16.5.11 (crossing in 1.2), 16.5.12 (special 17 in 1.2).
submodule (m_play) p_spec
  use m_wad, only: w_checknumforname
  use m_sound
  implicit none
contains

  ! ---------------------------------------------------------------- level end (01 sec. 6.1)
  !> normal exit: the level is completed at the start of the next tic
  subroutine exit_level()
    secretexit = .false.
    gameaction = GA_COMPLETED
  end subroutine exit_level

  !> secret exit: counts as normal in a Doom II file without MAP31
  subroutine secret_exit_level()
    if (gamemode == GM_COMMERCIAL .and. w_checknumforname('MAP31') < 0) then
      secretexit = .false.
    else
      secretexit = .true.
    end if
    gameaction = GA_COMPLETED
  end subroutine secret_exit_level

  ! ---------------------------------------------------------------- 08 sec. 0
  module procedure getside
    sd = lines(linebuffer(sectors(currentsector)%firstline + line))%sidenum(side)
  end procedure getside

  module procedure getsector
    sec = sides(lines(linebuffer(sectors(currentsector)%firstline + line))%sidenum(side))%sector
  end procedure getsector

  module procedure twosided
    yes = iand(lines(linebuffer(sectors(sector)%firstline + line))%flags, ML_TWOSIDED) /= 0
  end procedure twosided

  module procedure getnextsector
    if (iand(lines(ld)%flags, ML_TWOSIDED) == 0) then
      other = -1
    else if (lines(ld)%frontsector == sec) then
      other = lines(ld)%backsector
    else
      other = lines(ld)%frontsector
    end if
  end procedure getnextsector

  module procedure p_findlowestfloorsurrounding
    integer(int32) :: i, o
    h = sectors(sec)%floorheight
    do i = 0, sectors(sec)%linecount - 1
      o = getnextsector(linebuffer(sectors(sec)%firstline + i), sec)
      if (o < 0) cycle
      if (sectors(o)%floorheight < h) h = sectors(o)%floorheight
    end do
  end procedure p_findlowestfloorsurrounding

  module procedure p_findhighestfloorsurrounding
    integer(int32) :: i, o
    h = -500 * FRACUNIT
    do i = 0, sectors(sec)%linecount - 1
      o = getnextsector(linebuffer(sectors(sec)%firstline + i), sec)
      if (o < 0) cycle
      if (sectors(o)%floorheight > h) h = sectors(o)%floorheight
    end do
  end procedure p_findhighestfloorsurrounding

  !> decision 9 / 08 sec. 0.2 "next floor with many neighbors"; 16.5.10 (1.2: 0 without one)
  module procedure p_findnexthighestfloor
    integer(int32) :: i, o, n, limit, f
    n = 0
    limit = currentheight
    h = 0
    do i = 0, sectors(sec)%linecount - 1
      o = getnextsector(linebuffer(sectors(sec)%firstline + i), sec)
      if (o < 0) cycle
      f = sectors(o)%floorheight
      if (f > limit) then
        n = n + 1
        if (n == 23) call i_error('Sector with more than 22 adjoining sectors')
        if (n == 22) limit = f
        if (n == 1) then
          h = f
        else if (f < h) then
          h = f
        end if
      end if
    end do
    if (n == 0) then
      if (gameversion < GV_1_5) then
        h = 0
      else
        h = currentheight
      end if
    end if
  end procedure p_findnexthighestfloor

  module procedure p_findlowestceilingsurrounding
    integer(int32) :: i, o
    h = MAXINT
    do i = 0, sectors(sec)%linecount - 1
      o = getnextsector(linebuffer(sectors(sec)%firstline + i), sec)
      if (o < 0) cycle
      if (sectors(o)%ceilingheight < h) h = sectors(o)%ceilingheight
    end do
  end procedure p_findlowestceilingsurrounding

  module procedure p_findhighestceilingsurrounding
    integer(int32) :: i, o
    h = 0
    do i = 0, sectors(sec)%linecount - 1
      o = getnextsector(linebuffer(sectors(sec)%firstline + i), sec)
      if (o < 0) cycle
      if (sectors(o)%ceilingheight > h) h = sectors(o)%ceilingheight
    end do
  end procedure p_findhighestceilingsurrounding

  module procedure p_findminsurroundinglight
    integer(int32) :: i, o
    l = maxlight
    do i = 0, sectors(sec)%linecount - 1
      o = getnextsector(linebuffer(sectors(sec)%firstline + i), sec)
      if (o < 0) cycle
      if (sectors(o)%lightlevel < l) l = sectors(o)%lightlevel
    end do
  end procedure p_findminsurroundinglight

  module procedure p_findsectorfromlinetag
    integer(int32) :: i
    sec = -1
    do i = start + 1, numsectors - 1
      if (sectors(i)%tag == lines(ld)%tag) then
        sec = i
        return
      end if
    end do
  end procedure p_findsectorfromlinetag

  ! ---------------------------------------------------------------- 08 sec. 1.1 crossing
  module procedure p_crossspecialline
    integer(int32) :: sp, dummy
    logical :: isplayer
    sp = lines(linenum)%special
    isplayer = mobjs(thing)%player /= 0
    if (gameversion < GV_1_5) then
      if (sp > 98 .and. sp /= 104) return            ! 16.5.11
    else if (.not. isplayer) then
      select case (mobjs(thing)%type)
      case (MT_ROCKET, MT_PLASMA_SHOT, MT_BFG_SHOT, MT_IMP_SHOT, MT_CACODEMON_SHOT, MT_BARON_SHOT)
        return
      end select
    end if
    if (.not. isplayer) then
      select case (sp)
      case (39, 97, 125, 126, 4, 10, 88)
      case default
        return
      end select
    end if

    select case (sp)
    ! ---- once
    case (2);   dummy = ev_dodoor(linenum, DR_OPEN);  lines(linenum)%special = 0
    case (3);   dummy = ev_dodoor(linenum, DR_CLOSE);  lines(linenum)%special = 0
    case (4);   dummy = ev_dodoor(linenum, DR_NORMAL);  lines(linenum)%special = 0
    case (5);   dummy = ev_dofloor(linenum, FL_RAISEFLOOR);  lines(linenum)%special = 0
    case (6);   dummy = ev_doceiling(linenum, CL_FASTCRUSHANDRAISE);  lines(linenum)%special = 0
    case (8);   dummy = ev_buildstairs(linenum, STAIRS_BUILD8);  lines(linenum)%special = 0
    case (10);  dummy = ev_doplat(linenum, PL_DOWNWAITUPSTAY, 0);  lines(linenum)%special = 0
    case (12);  call ev_lightturnon(linenum, 0);  lines(linenum)%special = 0
    case (13);  call ev_lightturnon(linenum, 255);  lines(linenum)%special = 0
    case (16);  dummy = ev_dodoor(linenum, DR_CLOSE30THENOPEN);  lines(linenum)%special = 0
    case (17);  call ev_startlightstrobing(linenum);  lines(linenum)%special = 0
    case (19);  dummy = ev_dofloor(linenum, FL_LOWERFLOOR);  lines(linenum)%special = 0
    case (22);  dummy = ev_doplat(linenum, PL_RAISETONEARESTANDCHANGE, 0);  lines(linenum)%special = 0
    case (25);  dummy = ev_doceiling(linenum, CL_CRUSHANDRAISE);  lines(linenum)%special = 0
    case (30);  dummy = ev_dofloor(linenum, FL_RAISETOTEXTURE);  lines(linenum)%special = 0
    case (35);  call ev_lightturnon(linenum, 35);  lines(linenum)%special = 0
    case (36);  dummy = ev_dofloor(linenum, FL_TURBOLOWER);  lines(linenum)%special = 0
    case (37);  dummy = ev_dofloor(linenum, FL_LOWERANDCHANGE);  lines(linenum)%special = 0
    case (38);  dummy = ev_dofloor(linenum, FL_LOWERFLOORTOLOWEST);  lines(linenum)%special = 0
    case (39);  dummy = ev_teleport(linenum, side, thing);  lines(linenum)%special = 0
    case (40)
      dummy = ev_doceiling(linenum, CL_RAISETOHIGHEST)
      dummy = ev_dofloor(linenum, FL_LOWERFLOORTOLOWEST)     ! never starts anything (08 sec. 2.3)
      lines(linenum)%special = 0
    case (44);  dummy = ev_doceiling(linenum, CL_LOWERANDCRUSH);  lines(linenum)%special = 0
    case (52);  call exit_level()
    case (53);  dummy = ev_doplat(linenum, PL_PERPETUALRAISE, 0);  lines(linenum)%special = 0
    case (54);  call ev_stopplat(linenum);  lines(linenum)%special = 0
    case (56);  dummy = ev_dofloor(linenum, FL_RAISEFLOORCRUSH);  lines(linenum)%special = 0
    case (57);  dummy = ev_ceilingcrushstop(linenum);  lines(linenum)%special = 0
    case (58);  dummy = ev_dofloor(linenum, FL_RAISEFLOOR24);  lines(linenum)%special = 0
    case (59);  dummy = ev_dofloor(linenum, FL_RAISEFLOOR24ANDCHANGE);  lines(linenum)%special = 0
    case (104); call ev_turntaglightsoff(linenum);  lines(linenum)%special = 0
    case (108); dummy = ev_dodoor(linenum, DR_BLAZERAISE);  lines(linenum)%special = 0
    case (109); dummy = ev_dodoor(linenum, DR_BLAZEOPEN);  lines(linenum)%special = 0
    case (100); dummy = ev_buildstairs(linenum, STAIRS_TURBO16);  lines(linenum)%special = 0
    case (110); dummy = ev_dodoor(linenum, DR_BLAZECLOSE);  lines(linenum)%special = 0
    case (119); dummy = ev_dofloor(linenum, FL_RAISEFLOORTONEAREST);  lines(linenum)%special = 0
    case (121); dummy = ev_doplat(linenum, PL_BLAZEDWUS, 0);  lines(linenum)%special = 0
    case (124); call secret_exit_level()
    case (125)
      if (.not. isplayer) then
        dummy = ev_teleport(linenum, side, thing)
        lines(linenum)%special = 0
      end if
    case (130); dummy = ev_dofloor(linenum, FL_RAISEFLOORTURBO);  lines(linenum)%special = 0
    case (141); dummy = ev_doceiling(linenum, CL_SILENTCRUSHANDRAISE);  lines(linenum)%special = 0
    ! ---- again
    case (72);  dummy = ev_doceiling(linenum, CL_LOWERANDCRUSH)
    case (73);  dummy = ev_doceiling(linenum, CL_CRUSHANDRAISE)
    case (74);  dummy = ev_ceilingcrushstop(linenum)
    case (75);  dummy = ev_dodoor(linenum, DR_CLOSE)
    case (76);  dummy = ev_dodoor(linenum, DR_CLOSE30THENOPEN)
    case (77);  dummy = ev_doceiling(linenum, CL_FASTCRUSHANDRAISE)
    case (79);  call ev_lightturnon(linenum, 35)
    case (80);  call ev_lightturnon(linenum, 0)
    case (81);  call ev_lightturnon(linenum, 255)
    case (82);  dummy = ev_dofloor(linenum, FL_LOWERFLOORTOLOWEST)
    case (83);  dummy = ev_dofloor(linenum, FL_LOWERFLOOR)
    case (84);  dummy = ev_dofloor(linenum, FL_LOWERANDCHANGE)
    case (86);  dummy = ev_dodoor(linenum, DR_OPEN)
    case (87);  dummy = ev_doplat(linenum, PL_PERPETUALRAISE, 0)
    case (88);  dummy = ev_doplat(linenum, PL_DOWNWAITUPSTAY, 0)
    case (89);  call ev_stopplat(linenum)
    case (90);  dummy = ev_dodoor(linenum, DR_NORMAL)
    case (91);  dummy = ev_dofloor(linenum, FL_RAISEFLOOR)
    case (92);  dummy = ev_dofloor(linenum, FL_RAISEFLOOR24)
    case (93);  dummy = ev_dofloor(linenum, FL_RAISEFLOOR24ANDCHANGE)
    case (94);  dummy = ev_dofloor(linenum, FL_RAISEFLOORCRUSH)
    case (95);  dummy = ev_doplat(linenum, PL_RAISETONEARESTANDCHANGE, 0)
    case (96);  dummy = ev_dofloor(linenum, FL_RAISETOTEXTURE)
    case (97);  dummy = ev_teleport(linenum, side, thing)
    case (98);  dummy = ev_dofloor(linenum, FL_TURBOLOWER)
    case (105); dummy = ev_dodoor(linenum, DR_BLAZERAISE)
    case (106); dummy = ev_dodoor(linenum, DR_BLAZEOPEN)
    case (107); dummy = ev_dodoor(linenum, DR_BLAZECLOSE)
    case (120); dummy = ev_doplat(linenum, PL_BLAZEDWUS, 0)
    case (126)
      if (.not. isplayer) dummy = ev_teleport(linenum, side, thing)
    case (128); dummy = ev_dofloor(linenum, FL_RAISEFLOORTONEAREST)
    case (129); dummy = ev_dofloor(linenum, FL_RAISEFLOORTURBO)
    end select
  end procedure p_crossspecialline

  ! ---------------------------------------------------------------- 08 sec. 1.3 shooting
  module procedure p_shootspecialline
    integer(int32) :: dummy
    if (mobjs(thing)%player == 0) then
      if (lines(ld)%special /= 46) return
    end if
    select case (lines(ld)%special)
    case (24)
      dummy = ev_dofloor(ld, FL_RAISEFLOOR)
      call p_changeswitchtexture(ld, .false.)
    case (46)
      dummy = ev_dodoor(ld, DR_OPEN)
      call p_changeswitchtexture(ld, .true.)
    case (47)
      dummy = ev_doplat(ld, PL_RAISETONEARESTANDCHANGE, 0)
      call p_changeswitchtexture(ld, .false.)
    end select
  end procedure p_shootspecialline

  ! ---------------------------------------------------------------- 08 sec. 1.2 using
  module procedure p_usespecialline
    integer(int32) :: sp
    sp = lines(ld)%special
    used = .false.
    if (side /= 0) then
      if (sp /= 124) return
    end if
    if (mobjs(thing)%player == 0) then
      if (iand(lines(ld)%flags, ML_SECRET) /= 0) return
      select case (sp)
      case (1, 32, 33, 34)
      case default
        return
      end select
    end if
    used = .true.

    select case (sp)
    ! ---- direct doors
    case (1, 26, 27, 28, 31, 32, 33, 34, 117, 118)
      call ev_verticaldoor(ld, thing)
    ! ---- switches (once)
    case (7);   call sw(ev_buildstairs(ld, STAIRS_BUILD8), .false.)
    case (9);   call sw(ev_donut(ld), .false.)
    case (11)
      call p_changeswitchtexture(ld, .false.)
      call exit_level()
    case (14);  call sw(ev_doplat(ld, PL_RAISEANDCHANGE, 32), .false.)
    case (15);  call sw(ev_doplat(ld, PL_RAISEANDCHANGE, 24), .false.)
    case (18);  call sw(ev_dofloor(ld, FL_RAISEFLOORTONEAREST), .false.)
    case (20);  call sw(ev_doplat(ld, PL_RAISETONEARESTANDCHANGE, 0), .false.)
    case (21);  call sw(ev_doplat(ld, PL_DOWNWAITUPSTAY, 0), .false.)
    case (23);  call sw(ev_dofloor(ld, FL_LOWERFLOORTOLOWEST), .false.)
    case (29);  call sw(ev_dodoor(ld, DR_NORMAL), .false.)
    case (41);  call sw(ev_doceiling(ld, CL_LOWERTOFLOOR), .false.)
    case (71);  call sw(ev_dofloor(ld, FL_TURBOLOWER), .false.)
    case (49);  call sw(ev_doceiling(ld, CL_CRUSHANDRAISE), .false.)
    case (50);  call sw(ev_dodoor(ld, DR_CLOSE), .false.)
    case (51)
      call p_changeswitchtexture(ld, .false.)
      call secret_exit_level()
    case (55);  call sw(ev_dofloor(ld, FL_RAISEFLOORCRUSH), .false.)
    case (101); call sw(ev_dofloor(ld, FL_RAISEFLOOR), .false.)
    case (102); call sw(ev_dofloor(ld, FL_LOWERFLOOR), .false.)
    case (103); call sw(ev_dodoor(ld, DR_OPEN), .false.)
    case (111); call sw(ev_dodoor(ld, DR_BLAZERAISE), .false.)
    case (112); call sw(ev_dodoor(ld, DR_BLAZEOPEN), .false.)
    case (113); call sw(ev_dodoor(ld, DR_BLAZECLOSE), .false.)
    case (122); call sw(ev_doplat(ld, PL_BLAZEDWUS, 0), .false.)
    case (127); call sw(ev_buildstairs(ld, STAIRS_TURBO16), .false.)
    case (131); call sw(ev_dofloor(ld, FL_RAISEFLOORTURBO), .false.)
    case (133, 135, 137); call sw(ev_dolockeddoor(ld, DR_BLAZEOPEN, thing), .false.)
    case (140); call sw(ev_dofloor(ld, FL_RAISEFLOOR512), .false.)
    ! ---- buttons (again)
    case (42);  call sw(ev_dodoor(ld, DR_CLOSE), .true.)
    case (43);  call sw(ev_doceiling(ld, CL_LOWERTOFLOOR), .true.)
    case (45);  call sw(ev_dofloor(ld, FL_LOWERFLOOR), .true.)
    case (60);  call sw(ev_dofloor(ld, FL_LOWERFLOORTOLOWEST), .true.)
    case (61);  call sw(ev_dodoor(ld, DR_OPEN), .true.)
    case (62);  call sw(ev_doplat(ld, PL_DOWNWAITUPSTAY, 1), .true.)
    case (63);  call sw(ev_dodoor(ld, DR_NORMAL), .true.)
    case (64);  call sw(ev_dofloor(ld, FL_RAISEFLOOR), .true.)
    case (66);  call sw(ev_doplat(ld, PL_RAISEANDCHANGE, 24), .true.)
    case (67);  call sw(ev_doplat(ld, PL_RAISEANDCHANGE, 32), .true.)
    case (65);  call sw(ev_dofloor(ld, FL_RAISEFLOORCRUSH), .true.)
    case (68);  call sw(ev_doplat(ld, PL_RAISETONEARESTANDCHANGE, 0), .true.)
    case (69);  call sw(ev_dofloor(ld, FL_RAISEFLOORTONEAREST), .true.)
    case (70);  call sw(ev_dofloor(ld, FL_TURBOLOWER), .true.)
    case (114); call sw(ev_dodoor(ld, DR_BLAZERAISE), .true.)
    case (115); call sw(ev_dodoor(ld, DR_BLAZEOPEN), .true.)
    case (116); call sw(ev_dodoor(ld, DR_BLAZECLOSE), .true.)
    case (123); call sw(ev_doplat(ld, PL_BLAZEDWUS, 0), .true.)
    case (132); call sw(ev_dofloor(ld, FL_RAISEFLOORTURBO), .true.)
    case (99, 134, 136); call sw(ev_dolockeddoor(ld, DR_BLAZEOPEN, thing), .true.)
    case (138)
      call ev_lightturnon(ld, 255)
      call p_changeswitchtexture(ld, .true.)
    case (139)
      call ev_lightturnon(ld, 35)
      call p_changeswitchtexture(ld, .true.)
    end select
  contains
    subroutine sw(rtn, useagain)
      integer(int32), intent(in) :: rtn
      logical, intent(in) :: useagain
      if (rtn /= 0) call p_changeswitchtexture(ld, useagain)
    end subroutine sw
  end procedure p_usespecialline

  ! ---------------------------------------------------------------- 08 sec. 3.2
  module procedure p_playerinspecialsector
    integer(int32) :: mo, sec, r
    mo = players(pn)%mo
    sec = subsectors(mobjs(mo)%subsector)%sector
    if (mobjs(mo)%z /= sectors(sec)%floorheight) return
    select case (sectors(sec)%special)
    case (0)
    case (5)
      if (players(pn)%powers(PW_IRONFEET) == 0) then
        if (iand(leveltime, 31) == 0) call p_damagemobj(mo, 0, 0, 10)
      end if
    case (7)
      if (players(pn)%powers(PW_IRONFEET) == 0) then
        if (iand(leveltime, 31) == 0) call p_damagemobj(mo, 0, 0, 5)
      end if
    case (16, 4)
      r = 0
      if (players(pn)%powers(PW_IRONFEET) /= 0) r = p_random()
      if (players(pn)%powers(PW_IRONFEET) == 0 .or. r < 5) then
        if (iand(leveltime, 31) == 0) call p_damagemobj(mo, 0, 0, 20)
      end if
    case (9)
      players(pn)%secretcount = players(pn)%secretcount + 1
      sectors(sec)%special = 0
    case (11)
      players(pn)%cheats = iand(players(pn)%cheats, not(CF_GODMODE))
      if (iand(leveltime, 31) == 0) call p_damagemobj(mo, 0, 0, 20)
      if (players(pn)%health <= 10) call exit_level()
    case default
      call i_error('P_PlayerInSpecialSector: unknown special ' // itoa(sectors(sec)%special))
    end select
  end procedure p_playerinspecialsector

  ! ---------------------------------------------------------------- 08 sec. 1 step 3, 10, 11
  module procedure p_updatespecials
    integer(int32) :: a, i, pic, ld, sd, x
    ! level timer
    if (levelTimer) then
      levelTimeCount = levelTimeCount - 1
      if (levelTimeCount == 0) call exit_level()
    end if
    ! animated textures and flats
    do a = 1, numanims
      do i = anims(a)%basepic, anims(a)%basepic + anims(a)%numpics - 1
        pic = anims(a)%basepic + mod(leveltime / anims(a)%speed + i, anims(a)%numpics)
        if (anims(a)%istexture) then
          texturetranslation(i) = pic
        else
          flattranslation(i) = pic
        end if
      end do
    end do
    ! scrolling walls
    do i = 1, numlinespecials
      ld = linespeciallist(i)
      if (lines(ld)%special == 48) then
        sd = lines(ld)%sidenum(0)
        sides(sd)%textureoffset = sides(sd)%textureoffset + FRACUNIT
      end if
    end do
    ! returning switches
    do i = 1, MAXBUTTONS
      if (buttonlist(i)%btimer /= 0) then
        buttonlist(i)%btimer = buttonlist(i)%btimer - 1
        if (buttonlist(i)%btimer == 0) then
          sd = lines(buttonlist(i)%line)%sidenum(0)
          select case (buttonlist(i)%where)
          case (SW_TOP)
            sides(sd)%toptexture = buttonlist(i)%btexture
          case (SW_MIDDLE)
            sides(sd)%midtexture = buttonlist(i)%btexture
          case (SW_BOTTOM)
            sides(sd)%bottomtexture = buttonlist(i)%btexture
          end select
          ! decision 29: the origin is a point near (0,0): x = raw timer of the next place, y = 0
          x = 0
          if (i < MAXBUTTONS) x = buttonlist(i + 1)%btimer
          call s_startsound_xy(x, 0, SFX_SWTCHN)
          buttonlist(i) = button_t()
          buttonlist(i)%line = -1
          buttonlist(i)%soundsector = -1
        end if
      end if
    end do
  end procedure p_updatespecials

  ! ---------------------------------------------------------------- 08 sec. 12
  module procedure p_spawnspecials
    integer(int32) :: i
    ! 1. level timer
    levelTimer = .false.
    levelTimeCount = 0
    if (deathmatch /= 0 .and. timelimit > 0) then
      levelTimer = .true.
      levelTimeCount = timelimit * 60 * 35
    end if
    ! 2. sectors
    do i = 0, numsectors - 1
      if (sectors(i)%special == 0) cycle
      select case (sectors(i)%special)
      case (1)
        call p_spawnlightflash(i)
      case (2)
        call p_spawnstrobeflash(i, 15, .false.)
      case (3)
        call p_spawnstrobeflash(i, 35, .false.)
      case (4)
        call p_spawnstrobeflash(i, 15, .false.)
        sectors(i)%special = 4
      case (8)
        call p_spawnglowinglight(i)
      case (9)
        totalsecret = totalsecret + 1
      case (10)
        call p_spawndoorclosein30(i)
      case (12)
        call p_spawnstrobeflash(i, 35, .true.)
      case (13)
        call p_spawnstrobeflash(i, 15, .true.)
      case (14)
        call p_spawndoorraisein5mins(i, i)
      case (17)
        if (gameversion >= GV_1_5) call p_spawnfireflicker(i)    ! 16.5.12
      end select
    end do
    ! 3. scrolling lines
    numlinespecials = 0
    do i = 0, numlines - 1
      if (lines(i)%special == 48) then
        if (numlinespecials >= MAXLINEANIMS) call i_error('Too many scrolling wall linedefs')
        numlinespecials = numlinespecials + 1
        linespeciallist(numlinespecials) = i
      end if
    end do
    ! 4. lists
    activeceilings = 0
    activeplats = 0
    do i = 1, MAXBUTTONS
      buttonlist(i) = button_t()
      buttonlist(i)%line = -1
      buttonlist(i)%soundsector = -1
    end do
  end procedure p_spawnspecials

end submodule p_spec
