! Chapter 08 test: loads MAP01 of freedoom2 and E1M1 of freedoom1 (each in its own process: the program re-runs itself
! with the IWAD path as argument), spawns the specials and drives doors, floors, lifts, ceilings, stairs, switches and lights
! through the ev_* entry points, running only the mover thinkers. Skips an IWAD that is missing.
program test_specials
  use iso_fortran_env, only: int32
  use m_defs
  use m_fixed
  use m_wad
  use m_data
  use m_deh
  use m_play
  implicit none
  character(len=512) :: path, home, self
  integer :: st, nfail, nerr = 0
  logical :: ex

  if (command_argument_count() == 0) then
    call get_command_argument(0, self)
    call get_environment_variable('HOME', home)
    nfail = 0
    call run_child(trim(home) // '/spec/iwads/freedoom2.wad')
    call run_child(trim(home) // '/spec/iwads/freedoom1.wad')
    if (nfail /= 0) error stop 1
    stop
  end if

  call get_command_argument(1, path)
  call init_texts()
  if (.not. w_addfile(trim(path))) error stop 1
  call d_identify(trim(path), '', '')
  call d_apply_version_patches(trim(path))
  call d_init_data()
  call run_tests()

contains

  subroutine run_child(p)
    character(len=*), intent(in) :: p
    inquire (file=p, exist=ex)
    if (.not. ex) then
      write (*, '(a)') 'skipped (no ' // p // ')'
      return
    end if
    write (*, '(a)') '-- ' // p
    call execute_command_line(trim(self) // ' ' // p, exitstat=st)
    if (st /= 0) nfail = nfail + 1
  end subroutine run_child

  !> one tic of the movers only (objects are left alone), then the end-of-tic specials
  subroutine tic()
    integer(int32) :: t
    call pools_reserve(64)
    t = th_next(0)
    do while (t /= 0)
      select case (th_kind(t))
      case (TH_REMOVED); call th_unlink(t)
      case (TH_DOOR); call t_verticaldoor(th_ref(t))
      case (TH_FLOOR); call t_movefloor(th_ref(t))
      case (TH_CEILING); call t_moveceiling(th_ref(t))
      case (TH_PLAT); call t_platraise(th_ref(t))
      case (TH_LIGHTFLASH); call t_lightflash(th_ref(t))
      case (TH_STROBE); call t_strobeflash(th_ref(t))
      case (TH_GLOW); call t_glow(th_ref(t))
      case (TH_FIREFLICKER); call t_fireflicker(th_ref(t))
      end select
      t = th_next(t)
    end do
    call p_updatespecials()
    leveltime = leveltime + 1
  end subroutine tic

  !> run tics until the sector has no attached mover (max n); returns the tics used
  integer function run_until_free(sec, n) result(k)
    integer(int32), intent(in) :: sec, n
    k = 0
    do while (sectors(sec)%specialdata /= 0 .and. k < n)
      call tic()
      k = k + 1
    end do
  end function run_until_free

  subroutine check(cond, what)
    logical, intent(in) :: cond
    character(len=*), intent(in) :: what
    if (cond) then
      write (*, '(a)') '  ok   ' // what
    else
      write (*, '(a)') '  FAIL ' // what
      nerr = nerr + 1
    end if
  end subroutine check

  !> a sector with a two-sided line, no objects, no attached mover, and at least `room` units between floor and ceiling
  integer(int32) function pick_sector(room, skip) result(s)
    integer(int32), intent(in) :: room, skip
    integer(int32) :: i, j, n
    n = 0
    s = -1
    do i = 0, numsectors - 1
      if (sectors(i)%specialdata /= 0 .or. sectors(i)%thinglist /= 0) cycle
      if (sectors(i)%ceilingheight - sectors(i)%floorheight < room * FRACUNIT) cycle
      do j = 0, sectors(i)%linecount - 1
        if (getnextsector(linebuffer(sectors(i)%firstline + j), i) >= 0) then
          n = n + 1
          if (n > skip) then
            s = i
            return
          end if
          exit
        end if
      end do
    end do
  end function pick_sector

  !> tag sector s and a spare line with a fresh tag; returns the line
  integer(int32) function tag_line(s) result(ld)
    integer(int32), intent(in) :: s
    integer(int32), save :: nexttag = 30000
    nexttag = nexttag + 1
    sectors(s)%tag = nexttag
    ld = 0
    lines(ld)%tag = nexttag
  end function tag_line

  subroutine run_tests()
    integer(int32) :: s, ld, k, h0, c0, goal, i, nl, rtn, dummy, tex, sd, mo
    character(len=16) :: mapname

    playeringame = .false.
    playeringame(0) = .true.
    deathmatch = 0
    gameskill = SK_MEDIUM
    if (gamemode == GM_COMMERCIAL) then
      call p_setuplevel(1, 1)
      mapname = 'MAP01'
    else
      call p_setuplevel(1, 1)
      mapname = 'E1M1'
    end if
    nerr = 0
    nl = 0
    do i = 1, numthinkers
      if (th_kind(i) >= TH_LIGHTFLASH) nl = nl + 1
    end do
    write (*, '(a,i0,a,i0,a,i0)') trim(mapname) // ': sectors ', numsectors, ' lines ', numlines, ' light movers ', nl
    write (*, '(a,i0,a,i0)') '  secrets ', totalsecret, ' scrolling lines ', numlinespecials

    ! ---- raise floor by 24: 24 moves + 1 tic to arrive (08 sec. 13 item 1)
    s = pick_sector(200, 0)
    call check(s >= 0, 'found a free sector')
    if (s < 0) return
    ld = tag_line(s)
    h0 = sectors(s)%floorheight
    rtn = ev_dofloor(ld, FL_RAISEFLOOR24)
    call check(rtn == 1 .and. sectors(s)%specialdata /= 0, 'raise 24 started')
    rtn = ev_dofloor(ld, FL_RAISEFLOOR24)
    call check(rtn == 0, 'second start refused (attached mover)')
    k = run_until_free(s, 1000)
    call check(sectors(s)%floorheight == h0 + 24 * FRACUNIT, 'raise 24 at goal')
    call check(k == 25, 'raise 24 took 25 tics (got ' // itoa(k) // ')')

    ! ---- lower to lowest
    goal = p_findlowestfloorsurrounding(s)
    rtn = ev_dofloor(ld, FL_LOWERFLOORTOLOWEST)
    k = run_until_free(s, 5000)
    call check(sectors(s)%floorheight == goal, 'lower to lowest at goal')

    ! ---- tagged door: open, wait 150, close
    c0 = sectors(s)%ceilingheight
    goal = p_findlowestceilingsurrounding(s) - 4 * FRACUNIT
    rtn = ev_dodoor(ld, DR_CLOSE)
    k = run_until_free(s, 5000)
    call check(sectors(s)%ceilingheight == sectors(s)%floorheight, 'door close: ceiling on floor')
    rtn = ev_dodoor(ld, DR_NORMAL)
    k = 0
    do while (doors(th_ref(sectors(s)%specialdata))%direction /= 0 .and. k < 5000)
      call tic(); k = k + 1
    end do
    call check(sectors(s)%ceilingheight == goal, 'door open: top = lowest neighbor ceiling - 4')
    k = run_until_free(s, 10000)
    call check(sectors(s)%ceilingheight == sectors(s)%floorheight, 'door closed again and ended')
    call check(k > 150, 'door waited (' // itoa(k) // ' tics)')

    ! ---- ceiling raise to highest
    goal = p_findhighestceilingsurrounding(s)
    rtn = ev_doceiling(ld, CL_RAISETOHIGHEST)
    call check(count(activeceilings /= 0) == 1, 'ceiling listed')
    k = run_until_free(s, 20000)
    call check(sectors(s)%ceilingheight == goal, 'ceiling at highest neighbor ceiling')
    call check(count(activeceilings /= 0) == 0, 'ceiling left the list')

    ! ---- lift down, wait, up
    h0 = sectors(s)%floorheight
    goal = p_findlowestfloorsurrounding(s)
    rtn = ev_doplat(ld, PL_DOWNWAITUPSTAY, 0)
    call check(count(activeplats /= 0) == 1, 'lift listed')
    k = 0
    do while (plats(th_ref(sectors(s)%specialdata))%status /= PLAT_WAITING .and. k < 5000)
      call tic(); k = k + 1
    end do
    call check(sectors(s)%floorheight == goal, 'lift down at lowest floor')
    k = run_until_free(s, 5000)
    call check(sectors(s)%floorheight == h0, 'lift back up at its own floor')
    call check(count(activeplats /= 0) == 0, 'lift left the list')

    ! ---- crusher: pause, resume
    rtn = ev_doceiling(ld, CL_CRUSHANDRAISE)
    do k = 1, 10
      call tic()
    end do
    rtn = ev_ceilingcrushstop(ld)
    c0 = sectors(s)%ceilingheight
    call tic()
    call check(rtn == 1 .and. sectors(s)%ceilingheight == c0, 'crusher paused')
    rtn = ev_doceiling(ld, CL_CRUSHANDRAISE)
    call check(rtn == 0, 'crusher: no new one while attached')
    call tic()
    call check(sectors(s)%ceilingheight == c0 - FRACUNIT, 'crusher resumed')

    ! ---- direct door on the map (special 1), used by a dummy monster
    mo = mobj_alloc()
    mobjs(mo)%type = MT_ZOMBIEMAN
    do i = 0, numlines - 1
      if (lines(i)%special == 1 .and. lines(i)%sidenum(1) >= 0) then
        s = sides(lines(i)%sidenum(1))%sector
        if (sectors(s)%specialdata /= 0) cycle
        goal = p_findlowestceilingsurrounding(s) - 4 * FRACUNIT
        call check(p_usespecialline(mo, i, 0), 'monster used door line ' // itoa(i))
        k = 0
        do while (doors(th_ref(sectors(s)%specialdata))%direction /= 0 .and. k < 5000)
          call tic(); k = k + 1
        end do
        call check(sectors(s)%ceilingheight == goal, 'direct door opened')
        k = run_until_free(s, 10000)
        call check(sectors(s)%ceilingheight == sectors(s)%floorheight, 'direct door closed')
        exit
      end if
    end do

    ! ---- switch texture and its return after 35 tics
    do i = 0, numlines - 1
      sd = lines(i)%sidenum(0)
      tex = sides(sd)%midtexture
      if (any(switchlist(1:2*numswitches:2) == tex) .and. tex /= 0) then
        call p_changeswitchtexture(i, .true.)
        call check(sides(sd)%midtexture /= tex, 'switch changed on line ' // itoa(i))
        do k = 1, 34
          call tic()
        end do
        call check(sides(sd)%midtexture /= tex, 'switch still on after 34 tics')
        call tic()
        call check(sides(sd)%midtexture == tex, 'switch back after 35 tics')
        exit
      end if
    end do

    ! ---- stairs on a free sector: first step goes up 8
    s = pick_sector(200, 3)
    if (s >= 0) then
      ld = tag_line(s)
      h0 = sectors(s)%floorheight
      rtn = ev_buildstairs(ld, STAIRS_BUILD8)
      k = run_until_free(s, 5000)
      call check(sectors(s)%floorheight == h0 + 8 * FRACUNIT .and. k == 33, &
                 'stair step +8 in 33 tics (got ' // itoa(k) // ')')
    end if

    ! ---- light 35 / brightest neighbor
    s = pick_sector(0, 5)
    ld = tag_line(s)
    call ev_lightturnon(ld, 35)
    call check(sectors(s)%lightlevel == 35, 'light 35')

    ! ---- remaining sector movers of the level run for a while without errors
    do k = 1, 2000
      call tic()
    end do
    dummy = 0
    if (nerr /= 0) then
      write (*, '(a,i0,a)') '  ', nerr, ' failures'
      error stop 1
    end if
  end subroutine run_tests

end program test_specials
