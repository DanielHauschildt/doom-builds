! Program start, command line, version detection, main loop (chapter 01 sections 1 and 3.5, chapter 16).
module d_args
  use m_wad, only: upper, lower
  implicit none
  type :: str_t
    character(len=:), allocatable :: s
  end type
  type(str_t), allocatable :: argv(:)
  integer :: argc = 0
contains
  subroutine args_init()
    integer :: n, i, l
    character(len=:), allocatable :: a
    n = command_argument_count()
    allocate(argv(0))
    do i = 1, n
      call get_command_argument(i, length=l)
      allocate(character(len=l) :: a)
      call get_command_argument(i, a)
      if (len(a) > 0) then
        if (a(1:1) == '@') then
          call add_response(a(2:))
          deallocate(a)
          cycle
        end if
      end if
      call push(a)
      deallocate(a)
    end do
    ! -response <file>
    i = check_parm('-response')
    if (i > 0 .and. i < argc) call add_response(argv(i + 1)%s)
  end subroutine

  subroutine push(a)
    character(len=*), intent(in) :: a
    type(str_t), allocatable :: t(:)
    allocate(t(argc + 1))
    if (argc > 0) t(1:argc) = argv(1:argc)
    t(argc + 1)%s = a
    call move_alloc(t, argv)
    argc = argc + 1
  end subroutine

  subroutine add_response(fname)
    character(len=*), intent(in) :: fname
    integer :: u, ios, i, n
    character(len=4096) :: line
    character(len=:), allocatable :: w
    logical :: inq
    open(newunit=u, file=fname, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      write(0, '(a)') 'No such response file: ' // fname
      error stop 1
    end if
    n = 0
    do
      read(u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      i = 1
      do while (i <= len_trim(line))
        if (line(i:i) == ' ' .or. iachar(line(i:i)) == 9) then
          i = i + 1; cycle
        end if
        w = ''
        inq = .false.
        do while (i <= len_trim(line))
          if (line(i:i) == '"') then
            inq = .not. inq
          else if (.not. inq .and. (line(i:i) == ' ' .or. iachar(line(i:i)) == 9)) then
            exit
          else
            w = w // line(i:i)
          end if
          i = i + 1
        end do
        if (inq) then
          write(0, '(a)') 'Quotes unclosed in response file'
          error stop 1
        end if
        call push(w)
        n = n + 1
      end do
    end do
    close(u)
    if (argc >= 100) then
      write(0, '(a)') 'Too many arguments in response file'
      error stop 1
    end if
  end subroutine

  integer function check_parm(name)
    character(len=*), intent(in) :: name
    integer :: i
    check_parm = 0
    do i = 1, argc
      if (lower(argv(i)%s) == lower(name)) then
        check_parm = i
        return
      end if
    end do
  end function

  ! value of an option, or '' if absent or missing
  function parm_value(name) result(v)
    character(len=*), intent(in) :: name
    character(len=:), allocatable :: v
    integer :: i
    v = ''
    i = check_parm(name)
    if (i > 0 .and. i < argc) v = argv(i + 1)%s
  end function

  logical function has_value(name)
    character(len=*), intent(in) :: name
    integer :: i
    i = check_parm(name)
    has_value = i > 0 .and. i < argc
  end function
end module d_args

program doom_fortran
  use iso_fortran_env, only: int8, int32, int64
  use m_fixed
  use m_defs
  use m_wad
  use m_info
  use m_sound
  use p_sim
  use g_game
  use d_args
  implicit none
  character(len=:), allocatable :: iwad, v, msg
  character(len=512) :: fmsg
  integer :: i, p, startskill, startepisode, startmap, n
  logical :: autostart, ok
  integer(int64) :: lasttic, nowt
  integer :: waiting
  integer :: testexit = 0
  integer :: ntestkeys = 0, tk_tic(256), tk_key(256), tk_type(256)
  external :: platform_init, platform_poll, d_display, platform_shutdown, platform_audio_update, platform_wait, video_startup, config_startup, d_process_events, d_menu_ticker

  call args_init()
  call init_tables()
  call info_init()
  gameskill = 0
  nodrawers = check_parm('-nodraw') > 0
  if (has_value('-testkeys')) call parse_testkeys(parm_value('-testkeys'))
  if (has_value('-testexit')) then
    v = parm_value('-testexit'); read(v, *) testexit
  end if
  trace = check_parm('-trace') > 0

  ! game file
  iwad = parm_value('-iwad')
  if (len(iwad) == 0) iwad = find_iwad()
  if (len(iwad) == 0) call fatal('Game mode indeterminate.  No IWAD file was found.')
  ok = add_file(iwad, fmsg)
  if (len_trim(fmsg) > 0) call fatal(trim(fmsg))
  if (.not. ok) call fatal('Game mode indeterminate.  No IWAD file was found.')
  call identify_version(iwad)
  if (check_parm('-nodeh') == 0) then
    if (check_num_for_name('FREEDOOM') >= 0) then
      p = check_num_for_name('DEHACKED')
      if (p >= 0) call apply_deh_lump(p)
    end if
  end if
  ! added files
  p = check_parm('-file')
  if (p > 0) then
    do i = p + 1, argc
      if (argv(i)%s(1:1) == '-') exit
      ok = add_file(argv(i)%s, fmsg)
      if (len_trim(fmsg) > 0) call fatal(trim(fmsg))
      if (.not. ok) write(0, '(a)') ' couldn''t open ' // argv(i)%s
    end do
  end if
  ! recording to play
  v = parm_value('-playdemo')
  if (len(v) == 0) v = parm_value('-timedemo')
  if (len(v) > 0) then
    if (len(v) >= 4) then
      if (lower(v(len(v)-3:)) == '.lmp') then
        ok = add_file(v, fmsg)
      else
        ok = add_file(v // '.lmp', fmsg)
      end if
    else
      ok = add_file(v // '.lmp', fmsg)
    end if
  end if

  ! options
  nomonsters = check_parm('-nomonsters') > 0
  respawnparm = check_parm('-respawn') > 0
  fastparm = check_parm('-fast') > 0
  solonet = check_parm('-solo-net') > 0 .or. check_parm('-netdemo') > 0
  if (check_parm('-deathmatch') > 0) deathmatch = 1
  if (check_parm('-altdeath') > 0) deathmatch = 2
  if (gameversion == GV_12 .and. deathmatch == 2) deathmatch = 1
  if (has_value('-timer')) then
    v = parm_value('-timer'); read(v, *, iostat=i) timelimit
  end if
  if (check_parm('-avg') > 0) timelimit = 20
  p = check_parm('-turbo')
  if (p > 0) then
    n = 200
    if (p < argc) then
      read(argv(p + 1)%s, *, iostat=i) n
      if (i /= 0) n = 0
    end if
    n = max(10, min(400, n))
    forwardmove = forwardmove * n / 100
    sidemove = sidemove * n / 100
  end if
  if (has_value('-dup')) then
    v = parm_value('-dup'); read(v, *, iostat=i) gametic_dup
    if (gametic_dup < 1) call fatal('-dup: bad value')
  end if
  if (has_value('-maxdemo')) then
    v = parm_value('-maxdemo'); read(v, *, iostat=i) maxdemo_kb
  end if
  if (has_value('-savedir')) savedir = parm_value('-savedir')
  if (solonet) netgame = .true.

  startskill = 2; startepisode = 1; startmap = 1
  autostart = .false.
  if (has_value('-skill')) then
    v = parm_value('-skill')
    startskill = iachar(v(1:1)) - iachar('1')
    autostart = .true.
  end if
  if (has_value('-episode')) then
    v = parm_value('-episode')
    startepisode = iachar(v(1:1)) - iachar('0')
    startmap = 1
    autostart = .true.
  end if
  p = check_parm('-warp')
  if (p > 0 .and. p < argc) then
    if (gamemode == ED_COMMERCIAL) then
      read(argv(p + 1)%s, *, iostat=i) startmap
    else
      startepisode = iachar(argv(p + 1)%s(1:1)) - iachar('0')
      startmap = 1
      if (p + 1 < argc) then
        if (argv(p + 2)%s(1:1) /= '-') startmap = iachar(argv(p + 2)%s(1:1)) - iachar('0')
      end if
    end if
    autostart = .true.
  end if

  call init_game_data()
  call f_init_cast_types()
  call config_startup()
  if (.not. nodrawers) call video_startup(check_parm('-file') > 0)
  call platform_init(nodrawers)

  playeringame(0) = .true.
  consoleplayer = 0
  startup_consoleplayer = 0

  if (has_value('-record')) then
    call g_record_demo(parm_value('-record'))
    autostart = .true.
  end if
  if (has_value('-playdemo')) then
    singledemo = .true.
    singledemo_am = .true.
    call g_defered_play_demo(demo_lump_name(parm_value('-playdemo')))
  else if (has_value('-timedemo')) then
    singledemo = .true.
    timingdemo = .true.
    call g_defered_play_demo(demo_lump_name(parm_value('-timedemo')))
  else if (has_value('-loadgame')) then
    v = parm_value('-loadgame'); read(v, *, iostat=i) p
    call g_load_game(p)
  else if (autostart .or. netgame) then
    call g_init_new(startskill, startepisode, startmap)
  else
    call d_start_title()
  end if
  if (demorecording) then
    if (has_value('-loadgame')) then
      gameskill = 0; gameepisode = 0; gamemap = 0
    end if
    call g_begin_recording()
  end if

  ! main loop
  lasttic = now_tics()
  waiting = 0
  do
    if (timingdemo) then
      call make_command()
      call run_one_tic()
      call s_update_sounds()
      if (.not. nodrawers) then
        call platform_audio_update()
        call d_display()
      end if
      cycle
    end if
    ! real time
    do
      nowt = now_tics()
      do while (lasttic < nowt)
        lasttic = lasttic + 1
        if (waiting < 3) then
          call make_command()
          waiting = waiting + 1
        end if
      end do
      if (waiting > 0) exit
      call platform_wait()
    end do
    do while (waiting > 0)
      call run_one_tic()
      waiting = waiting - 1
    end do
    call s_update_sounds()
    if (.not. nodrawers) then
      call platform_audio_update()
      call d_display()
    end if
  end do

contains

  subroutine make_command()
    integer :: q
    external :: d_post_event
    call platform_poll()
    ! test aid: -testkeys "tic:key[d|u],..." posts key reports at the given game tics
    do q = 1, ntestkeys
      if (tk_tic(q) >= 0 .and. tk_tic(q) <= gametic) then
        call d_post_event(tk_type(q), tk_key(q))
        tk_tic(q) = -1
      end if
    end do
    call d_process_events()
    call g_build_ticcmd(netcmds(consoleplayer))
  end subroutine

  subroutine parse_testkeys(s)
    character(len=*), intent(in) :: s
    integer :: a, b, c, e
    a = 1
    do while (a <= len(s))
      e = index(s(a:), ',')
      if (e == 0) then
        e = len(s) + 1
      else
        e = a + e - 1
      end if
      c = index(s(a:e-1), ':') + a - 1
      ntestkeys = ntestkeys + 1
      read(s(a:c-1), *) tk_tic(ntestkeys)
      read(s(c+1:e-2), *) b
      tk_key(ntestkeys) = b
      tk_type(ntestkeys) = merge(1, 0, s(e-1:e-1) == 'u')
      a = e + 1
    end do
  end subroutine

  subroutine run_one_tic()
    if (advancedemo) call d_do_advance_demo()
    call d_menu_ticker()
    call g_ticker()
    gametic = gametic + 1
    ! test aid: -testexit n leaves the level at game tic n (n < 0: by the secret exit)
    if (testexit /= 0) then
      if (gamestate == GS_INTERMISSION .and. mod(gametic, 100) == 0) wi_accel = .true.
      if (gametic == abs(testexit) .and. gamestate == GS_LEVEL) then
        if (gamemap == 8 .and. gamemode /= ED_COMMERCIAL) then
          call g_exit_level()
        else if (testexit > 0) then
          call g_exit_level()
        else
          call g_secret_exit_level()
        end if
      end if
    end if
  end subroutine

  function demo_lump_name(name) result(nm)
    character(len=*), intent(in) :: name
    character(len=:), allocatable :: nm
    character(len=:), allocatable :: f
    integer :: k, q
    logical :: ex
    f = name
    if (len(f) < 4) then
      f = f // '.lmp'
    else if (lower(f(len(f)-3:)) /= '.lmp') then
      f = f // '.lmp'
    end if
    inquire(file=f, exist=ex)
    if (ex) then
      k = index(f, '/', back=.true.)
      nm = f(k+1:)
      q = index(nm, '.')
      if (q > 0) nm = nm(1:q-1)
      nm = upper(nm(1:min(8, len(nm))))
    else
      nm = upper(name)
    end if
  end function

  function find_iwad() result(path)
    character(len=:), allocatable :: path
    character(len=12), parameter :: NAMES(11) = [character(len=12) :: 'doom2.wad', 'plutonia.wad', 'tnt.wad', &
         'doom.wad', 'doom1.wad', 'doom2f.wad', 'chex.wad', 'hacx.wad', 'freedoom2.wad', 'freedoom1.wad', 'freedm.wad']
    integer :: i
    logical :: ex
    character(len=1024) :: d
    integer :: st
    path = ''
    do i = 1, 11
      inquire(file=trim(NAMES(i)), exist=ex)
      if (ex) then
        path = trim(NAMES(i)); return
      end if
    end do
    call get_environment_variable('DOOMWADDIR', d, status=st)
    if (st == 0) then
      do i = 1, 11
        inquire(file=trim(d) // '/' // trim(NAMES(i)), exist=ex)
        if (ex) then
          path = trim(d) // '/' // trim(NAMES(i)); return
        end if
      end do
    end if
  end function

  subroutine apply_deh_lump(l)
    integer, intent(in) :: l
    integer(int8), allocatable :: b(:)
    call lump_data(l, b)
    call deh_apply(b)
  end subroutine

  ! chapter 16 section 2
  subroutine identify_version(path)
    character(len=*), intent(in) :: path
    character(len=:), allocatable :: base, gv, pk
    integer :: k, game, i, l, fb
    integer, parameter :: G_DOOM = 1, G_DOOM2 = 2, G_TNT = 3, G_PLUT = 4, G_CHEX = 5, G_HACX = 6
    integer(int8), allocatable :: b(:)
    k = index(path, '/', back=.true.)
    base = lower(path(k+1:))
    select case (base)
    case ('doom2.wad', 'doom2f.wad', 'freedoom2.wad', 'freedm.wad'); game = G_DOOM2
    case ('plutonia.wad'); game = G_PLUT
    case ('tnt.wad'); game = G_TNT
    case ('doom.wad', 'doom1.wad', 'freedoom1.wad'); game = G_DOOM
    case ('chex.wad'); game = G_CHEX
    case ('hacx.wad'); game = G_HACX
    case default
      game = 0
      do i = 0, numlumps - 1
        if (lumpname(i) == 'MAP01') then
          game = G_DOOM2; exit
        else if (lumpname(i) == 'E1M1') then
          game = G_DOOM; exit
        end if
      end do
      if (game == 0) call fatal('Unknown or invalid IWAD file.')
    end select
    if (game == G_DOOM .or. game == G_CHEX) then
      if (has_lump_not_first('E4M1')) then
        gamemode = ED_RETAIL
      else if (has_lump_not_first('E3M1')) then
        gamemode = ED_REGISTERED
      else
        gamemode = ED_SHAREWARE
      end if
    else
      gamemode = ED_COMMERCIAL
      pk = lower(parm_value('-pack'))
      if (len(pk) > 0) then
        select case (pk)
        case ('doom2'); game = G_DOOM2
        case ('tnt'); game = G_TNT
        case ('plutonia'); game = G_PLUT
        case default; call fatal('Invalid parameter - ' // pk)
        end select
      end if
    end if
    gv = lower(parm_value('-gameversion'))
    if (len(gv) > 0) then
      select case (gv)
      case ('1.2'); gameversion = GV_12
      case ('1.5'); gameversion = GV_15
      case ('1.666'); gameversion = GV_1666
      case ('1.7'); gameversion = GV_17
      case ('1.8'); gameversion = GV_18
      case ('1.9'); gameversion = GV_19
      case ('hacx'); gameversion = GV_HACX
      case ('ultimate'); gameversion = GV_ULTIMATE
      case ('final'); gameversion = GV_FINAL
      case ('final2'); gameversion = GV_FINAL2
      case ('chex'); gameversion = GV_CHEX
      case default
        write(0, '(a)') 'Supported game versions: 1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex'
        call fatal('Unknown game version ''' // gv // '''')
      end select
    else if (game == G_CHEX) then
      gameversion = GV_CHEX
    else if (game == G_HACX) then
      gameversion = GV_HACX
    else if (game == G_DOOM .and. gamemode == ED_RETAIL) then
      gameversion = GV_ULTIMATE
    else if (game == G_TNT .or. game == G_PLUT) then
      gameversion = GV_FINAL
    else
      gameversion = GV_19
      do i = 1, 3
        l = check_num_for_name('DEMO' // achar(48 + i))
        if (l <= 0) cycle
        call lump_data(l, b)
        if (size(b) < 1) cycle
        fb = iand(int(b(1)), 255)
        if (fb <= 4) then
          gameversion = GV_12; exit
        else if (fb == 106) then
          gameversion = GV_1666; exit
        else if (fb == 107) then
          gameversion = GV_17; exit
        else if (fb == 108) then
          gameversion = GV_18; exit
        else if (fb == 109) then
          gameversion = GV_19; exit
        end if
      end do
    end if
    if (gameversion < GV_ULTIMATE .and. gamemode == ED_RETAIL) gamemode = ED_REGISTERED
    is_doom2 = gamemode == ED_COMMERCIAL
  end subroutine

  logical function has_lump_not_first(name)
    character(len=*), intent(in) :: name
    integer :: i
    has_lump_not_first = .false.
    do i = 1, numlumps - 1
      if (lumpname(i) == name) then
        has_lump_not_first = .true.; return
      end if
    end do
  end function
end program doom_fortran

subroutine game_on_fatal()
  use g_game
  implicit none
  call g_finish_recording()
end subroutine
