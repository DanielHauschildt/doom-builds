! Playsim smoke test (chapters 04/05): loads a map, runs p_setuplevel and many p_ticker tics with scripted player
! commands (walk, turn, strafe, fire, use), checks that nothing crashes, the player moves, stays inside the level,
! and slides along a wall. IWAD from FORTDOOM_IWAD; without it runs freedoom2 MAP01 and then itself with freedoom1
! (E1M1). Skips if the IWAD is missing.
program test_play
  use iso_fortran_env, only: int32, int64
  use m_defs
  use m_wad
  use m_data
  use m_deh
  use m_play
  implicit none
  character(len=512) :: path, home, self
  integer :: l, st, nf, tic, mo, ld, i, ntics, cnt, ss, sec
  logical :: ex, ok, second
  integer(int32) :: x0, y0, ang, dist_total, px, py, nx, ny, mx, my, along, startprnd
  integer(int64) :: d2
  real :: len

  second = .false.
  call get_environment_variable('FORTDOOM_IWAD', path, l, st)
  if (st /= 0) then
    call get_environment_variable('HOME', home)
    path = trim(home) // '/spec/iwads/freedoom2.wad'
    second = .true.
  end if
  inquire (file=trim(path), exist=ex)
  if (.not. ex) then
    write (*, '(a)') 'skipped (no IWAD)'
    stop
  end if
  call init_texts()
  if (.not. w_addfile(trim(path))) error stop 1
  call d_identify(trim(path), '', '')
  call d_apply_version_patches(trim(path))
  call d_init_data()
  nf = 0

  playeringame = .false.
  playeringame(0) = .true.
  consoleplayer = 0
  displayplayer = 0
  gameskill = SK_HARD
  deathmatch = 0
  netgame = .false.
  players(0)%playerstate = PST_REBORN
  gamestate = GS_LEVEL
  gameepisode = 1
  gamemap = 1
  startprnd = prndindex
  call p_setuplevel(1, 1)
  mo = players(0)%mo
  write (*, '(a,a,a,i0,a,i0,a,i0,a,i0)') 'map loaded from ', trim(path), ': things ', nummapthings, ' mobjs ', &
     nummobjs, ' kills ', totalkills, ' items ', totalitems
  if (mo == 0) then
    write (*, '(a)') 'FAIL: no player body'
    error stop 1
  end if
  if (players(0)%health /= 100 .or. mobjs(mo)%health /= 100 .or. mobjs(mo)%type /= MT_PLAYER) then
    write (*, '(a)') 'FAIL: player starting values'; nf = nf + 1
  end if
  if (mobjs(mo)%z /= mobjs(mo)%floorz) then
    write (*, '(a)') 'FAIL: player not on the floor'; nf = nf + 1
  end if
  write (*, '(a,i0,a,i0,a,i0)') 'player at ', mobjs(mo)%x / 65536, ',', mobjs(mo)%y / 65536, ' draws ', prndindex - startprnd

  ! ---- scripted walk
  x0 = mobjs(mo)%x; y0 = mobjs(mo)%y
  dist_total = 0
  ntics = 1200
  do tic = 0, ntics - 1
    players(0)%cmd = ticcmd_t()
    select case (tic)
    case (0:69)
      players(0)%cmd%forwardmove = 50
    case (70:99)
      players(0)%cmd%angleturn = 640
    case (100:299)
      players(0)%cmd%forwardmove = 50
      if (mod(tic, 20) < 5) players(0)%cmd%buttons = BT_ATTACK
      if (mod(tic, 50) == 0) players(0)%cmd%buttons = ior(players(0)%cmd%buttons, BT_USE)
    case (300:399)
      players(0)%cmd%sidemove = 40
      players(0)%cmd%angleturn = -300
    case default
      players(0)%cmd%forwardmove = 25 + mod(tic, 26)
      if (mod(tic / 40, 3) == 0) players(0)%cmd%angleturn = 900
      if (mod(tic, 7) == 0) players(0)%cmd%buttons = BT_ATTACK
      if (mod(tic, 31) == 0) players(0)%cmd%buttons = ior(players(0)%cmd%buttons, BT_USE)
    end select
    if (players(0)%playerstate == PST_DEAD) players(0)%cmd%buttons = 0
    px = mobjs(players(0)%mo)%x; py = mobjs(players(0)%mo)%y
    call p_ticker()
    mo = players(0)%mo
    dist_total = dist_total + approx_distance(mobjs(mo)%x - px, mobjs(mo)%y - py) / 65536
    ss = r_pointinsubsector(mobjs(mo)%x, mobjs(mo)%y)
    sec = subsectors(ss)%sector
    if (ss /= mobjs(mo)%subsector) then
      write (*, '(a,i0)') 'FAIL: subsector of the body not updated, tic ', tic; nf = nf + 1; exit
    end if
    if (mobjs(mo)%z < mobjs(mo)%floorz .or. mobjs(mo)%z + mobjs(mo)%height > mobjs(mo)%ceilingz + 1) then
      if (players(0)%playerstate == PST_LIVE) then
        write (*, '(a,i0)') 'FAIL: body outside its floor/ceiling, tic ', tic; nf = nf + 1; exit
      end if
    end if
    if (iand(mobjs(mo)%flags, MF_NO_CLIPPING) == 0 .and. players(0)%playerstate == PST_LIVE) then
      ok = p_checkposition_lines_only(mo)
      if (.not. ok) then
        write (*, '(a,i0)') 'FAIL: body stuck in a wall, tic ', tic; nf = nf + 1; exit
      end if
    end if
  end do
  cnt = 0
  i = th_next_mobj(0)
  do while (i /= 0)
    cnt = cnt + 1
    i = th_next_mobj(i)
  end do
  write (*, '(a,i0,a,i0,a,i0,a,i0,a,i0,a,i0)') 'after ', ntics, ' tics: walked ', dist_total, ' units, now at ', &
     mobjs(mo)%x / 65536, ',', mobjs(mo)%y / 65536, ' health ', players(0)%health, ' live objects ', cnt
  if (dist_total < 200) then
    write (*, '(a)') 'FAIL: player hardly moved'; nf = nf + 1
  end if
  if (leveltime /= ntics) then
    write (*, '(a)') 'FAIL: level clock'; nf = nf + 1
  end if

  ! ---- sliding along a long one-sided wall at 45 degrees
  if (players(0)%playerstate == PST_LIVE) then
    ok = .false.
    do ld = 0, numlines - 1
      if (lines(ld)%backsector >= 0) cycle
      len = sqrt(real(lines(ld)%dx, 8)**2 + real(lines(ld)%dy, 8)**2) / 65536.0
      if (len < 384.0) cycle
      ! point 40 units in front (front = right of v1->v2: normal (dy, -dx)) of the middle
      mx = vertexes(lines(ld)%v1)%x + lines(ld)%dx / 2
      my = vertexes(lines(ld)%v1)%y + lines(ld)%dy / 2
      nx = int(real(lines(ld)%dy, 8) / len * 40.0, int32)
      ny = int(-real(lines(ld)%dx, 8) / len * 40.0, int32)
      px = mx + nx; py = my + ny
      ss = r_pointinsubsector(px, py)
      sec = subsectors(ss)%sector
      if (sec /= lines(ld)%frontsector) cycle
      if (sectors(sec)%ceilingheight - sectors(sec)%floorheight < 64 * 65536) cycle
      if (.not. p_teleportmove(mo, px, py)) cycle
      mobjs(mo)%z = mobjs(mo)%floorz
      if (.not. p_checkposition(mo, px, py)) cycle
      ok = .true.
      exit
    end do
    if (ok) then
      mobjs(mo)%momx = 0; mobjs(mo)%momy = 0; mobjs(mo)%reactiontime = 0
      ! direction: into the wall (-normal) plus along the line (v1->v2), 45 degrees
      ang = point_to_angle(0, 0, int(real(lines(ld)%dx, 8) / len * 1000.0 - real(nx, 8) * 25.0, int32), &
                                 int(real(lines(ld)%dy, 8) / len * 1000.0 - real(ny, 8) * 25.0, int32))
      mobjs(mo)%angle = ang
      do tic = 1, 14
        players(0)%cmd = ticcmd_t()
        players(0)%cmd%forwardmove = 50
        call p_ticker()
      end do
      mo = players(0)%mo
      d2 = int(mobjs(mo)%x - px, int64) * lines(ld)%dx / 65536 + int(mobjs(mo)%y - py, int64) * lines(ld)%dy / 65536
      along = int(real(d2, 8) / len / 65536.0, int32)
      write (*, '(a,i0,a,f8.1,a,i0,a,i0)') 'slide test: line ', ld, ' length ', len, ' moved along the wall ', along, &
         ' units, side ', p_pointonlineside(mobjs(mo)%x, mobjs(mo)%y, ld)
      if (p_pointonlineside(mobjs(mo)%x, mobjs(mo)%y, ld) /= 0) then
        write (*, '(a)') 'FAIL: went through the wall'; nf = nf + 1
      end if
      if (along < 32) then
        write (*, '(a)') 'FAIL: did not slide along the wall'; nf = nf + 1
      end if
    else
      write (*, '(a)') 'slide test: no suitable wall found (not counted)'
    end if
  end if

  ! ---- sight and aiming sanity
  i = th_next_mobj(0)
  cnt = 0
  do while (i /= 0)
    if (iand(mobjs(th_ref(i))%flags, MF_COUNTS_AS_KILL) /= 0) then
      if (p_checksight(players(0)%mo, th_ref(i))) cnt = cnt + 1
    end if
    i = th_next_mobj(i)
  end do
  write (*, '(a,i0)') 'monsters in sight of the player: ', cnt

  if (nf > 0) then
    write (*, '(a,i0)') 'FAILURES: ', nf
    error stop 1
  end if
  write (*, '(a)') 'all ok'

  if (second) then
    call get_command_argument(0, self)
    inquire (file=trim(home) // '/spec/iwads/freedoom1.wad', exist=ex)
    if (ex) then
      call execute_command_line('FORTDOOM_IWAD=' // trim(home) // '/spec/iwads/freedoom1.wad ' // trim(self), &
                                exitstat=st)
      if (st /= 0) error stop 1
    end if
  end if

contains

  !> consistency of the body with the sector of its center: found floor/ceiling include that sector's own heights
  logical function p_checkposition_lines_only(m) result(free)
    integer, intent(in) :: m
    integer(int32) :: sc
    sc = subsectors(mobjs(m)%subsector)%sector
    free = mobjs(m)%floorz >= sectors(sc)%floorheight .and. mobjs(m)%ceilingz <= sectors(sc)%ceilingheight
  end function p_checkposition_lines_only

end program test_play
