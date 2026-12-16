! The flow of the game: start, tics, commands, levels, recordings, title loop (chapters 01, 12, 16).
module game
  use playsim
  use dehacked
  use statehash
  use intermission
  use finale
  use statusbar
  use hud
  use automap
  use cheat
  use menu
  use saveg
  use video, only: force_melt, init_video
  implicit none
  private
  public :: start_up, choose_beginning, run_tic, responder, make_command, pending_cmds, finished, pagename, write_settings, &
    end_recording, start_title, find_iwad, singledemo, demo_message, next_weapon, screenshot_wanted, headless, &
    released, cfg_usemouse

  logical, save :: finished = .false.            ! the program is to end after this
  logical, save :: headless = .false.            ! started for a check: no window, default settings
  logical, save :: screenshot_wanted = .false.
  character(len=:), allocatable, save :: demo_message
  type(ticcmd), save :: localcmd, waiting(0:3)   ! commands that wait for their tic
  integer, save :: pending_cmds = 0

  ! recordings
  character(len=:), allocatable, save :: demoname, recordname
  integer(b1), allocatable, save :: demobuf(:)
  integer, save :: demopos = 0, demosize = 0
  integer, save :: turncarry = 0
  logical, save :: lowrecord = .false.
  integer(i8), save :: timedemo_start = 0

  ! title loop
  integer, save :: demosequence = -1, pagetic = 0
  character(len=8), save :: pagename = 'TITLEPIC'

  ! controls
  logical, save :: keyheld(0:255) = .false., mouseheld(0:15) = .false.
  integer, save :: mousex = 0, mousey = 0, turnheld = 0, next_weapon = 0
  integer, save :: dcstate(2) = 0, dctime(2) = 0, dcclicks(2) = 0
  integer, save :: forwardmove(0:1) = [25, 50], sidemove(0:1) = [24, 40]
  logical, save :: turbomark(0:3) = .false.

  ! settings that are keys or buttons
  integer, parameter :: nkeys = 24
  character(len=20), parameter :: keynames(nkeys) = [character(len=20) :: 'key_right', 'key_left', 'key_up', 'key_down', &
    'key_strafeleft', 'key_straferight', 'key_fire', 'key_use', 'key_strafe', 'key_speed', 'key_weapon1', 'key_weapon2', &
    'key_weapon3', 'key_weapon4', 'key_weapon5', 'key_weapon6', 'key_weapon7', 'key_weapon8', 'key_prevweapon', &
    'key_nextweapon', 'key_pause', 'key_spy', 'key_demo_quit', 'key_unused']
  integer, parameter :: kb_right = 1, kb_left = 2, kb_up = 3, kb_down = 4, kb_sleft = 5, kb_sright = 6, kb_fire = 7, &
    kb_use = 8, kb_strafe = 9, kb_speed = 10, kb_weapon = 10, kb_prev = 19, kb_next = 20, kb_pause = 21, kb_spy = 22, &
    kb_quit = 23
  integer, save :: bind(nkeys) = [key_right, key_left, key_up, key_down, 44, 46, key_ctrl, 32, key_alt, key_shift, &
    49, 50, 51, 52, 53, 54, 55, 56, 0, 0, key_pause, key_f12, 113, 0]
  integer, parameter :: nbuttons = 13
  character(len=20), parameter :: buttonnames(nbuttons) = [character(len=20) :: 'mouseb_fire', 'mouseb_strafe', &
    'mouseb_forward', 'mouseb_speed', 'mouseb_strafeleft', 'mouseb_straferight', 'mouseb_backward', 'mouseb_use', &
    'mouseb_turnleft', 'mouseb_turnright', 'mouseb_prevweapon', 'mouseb_nextweapon', 'mouseb_unused']
  integer, save :: button(nbuttons) = [0, 1, 2, 3, -1, -1, -1, -1, -1, -1, -1, -1, -1]
  logical, save :: alwaysrun = .false.           ! joyb_speed 20 or more
  integer, save :: cfg_usemouse = 1, cfg_dclick = 1
  character(len=:), allocatable, save :: cfgfile
  type otherline
    character(len=:), allocatable :: s
  end type
  type(otherline), save :: unknown(200)          ! settings of other devices are kept as they are
  integer, save :: nunknown = 0

contains

  ! ------------------------------------------------------------ start

  function find_iwad() result(name)
    character(len=:), allocatable :: name, dir, dirs, want
    character(len=13), parameter :: names(11) = [character(len=13) :: 'doom2.wad', 'plutonia.wad', 'tnt.wad', 'doom.wad', &
      'doom1.wad', 'doom2f.wad', 'chex.wad', 'hacx.wad', 'freedoom2.wad', 'freedoom1.wad', 'freedm.wad']
    integer :: p, i, k
    want = ''
    p = check_parm1('-iwad')
    if (p > 0) then
      want = argv(p+1)%s
      name = want
      if (is_file(want)) return
    end if
    dir = argv(0)%s
    k = index(dir, '/', back=.true.)
    dir = dir(1:k)
    dirs = '.:' // dir // ':' // env('DOOMWADDIR') // ':' // env('DOOMWADPATH') // ':' // env('HOME') // &
      '/.local/share/games/doom:/usr/local/share/games/doom:/usr/share/games/doom:/usr/share/doom:/usr/local/share/doom:'
    do while (len(dirs) > 0)
      k = index(dirs, ':')
      dir = dirs(1:k-1)
      dirs = dirs(k+1:)
      if (len(dir) == 0) cycle
      if (len(want) > 0) then
        name = dir // '/' // want
        if (is_file(name)) return
        cycle
      end if
      do i = 1, size(names)
        name = dir // '/' // trim(names(i))
        if (is_file(name)) return
      end do
    end do
    if (len(want) > 0) call fatal('Game file ' // want // ' not found')
    call fatal('No game file found. Name one with -iwad <file>')
  end function

  logical function is_file(name)
    character(len=*), intent(in) :: name
    integer :: u, ios
    integer(b1) :: b
    is_file = .false.
    if (len_trim(name) == 0) return
    open (newunit=u, file=name, access='stream', form='unformatted', status='old', action='read', iostat=ios)
    if (ios /= 0) return
    read (u, iostat=ios) b
    close (u)
    is_file = ios == 0
  end function

  function env(name) result(s)
    character(len=*), intent(in) :: name
    character(len=:), allocatable :: s
    integer :: n
    call get_environment_variable(name, length=n)
    allocate (character(len=n) :: s)
    if (n > 0) call get_environment_variable(name, s)
  end function

  subroutine start_up()
    character(len=:), allocatable :: iwad, home
    integer :: p, i, n
    headless = has_parm('-nodraw') .or. has_parm('-statehash') .or. has_parm('-framedump') .or. has_parm('-videoout') .or. &
      has_parm('-audioout') .or. has_parm('-statedump')
    nodraw = has_parm('-nodraw')
    demo_message = ''
    home = env('XDG_CONFIG_HOME')
    if (len(home) == 0) home = env('HOME') // '/.config'
    home = home // '/doom-fortran/'
    cfgfile = home // 'default.cfg'
    savedir = home
    p = check_parm1('-config')
    if (p > 0) cfgfile = argv(p+1)%s
    p = check_parm1('-savedir')
    if (p > 0) savedir = argv(p+1)%s // '/'
    if (.not. headless) then
      if (check_parm1('-config') == 0 .or. check_parm1('-savedir') == 0) &
        call execute_command_line("mkdir -p '" // home // "'")
      call read_settings()
    end if
    p = check_parm1('-screenblocks')
    if (p > 0) cfg_blocks = max(3, min(11, atoi(argv(p+1)%s)))
    p = check_parm1('-detail')
    if (p > 0) cfg_detail = merge(1, 0, atoi(argv(p+1)%s) /= 0)
    devparm = has_parm('-devparm')
    if (devparm) write (*, '(a)', advance='no') txt('startup developer mode')

    iwad = find_iwad()
    if (.not. add_file(iwad)) call fatal('cannot read ' // iwad)
    iwadlumps = numlumps
    call identify_version(iwad)
    call apply_dehacked()
    call add_files(find_lump('FREEDOOM') >= 0)
    p = max(check_parm1('-playdemo'), check_parm1('-timedemo'))
    if (p > 0) call add_demo_file(argv(p+1)%s)

    nomonsters = has_parm('-nomonsters')
    respawnparm = has_parm('-respawn')
    fastparm = has_parm('-fast')
    deathmatch = 0
    if (has_parm('-deathmatch')) deathmatch = 1
    if (has_parm('-altdeath')) deathmatch = merge(1, 2, version == v_12)
    p = check_parm1('-timer')
    if (p > 0) timelimit = atoi(argv(p+1)%s)
    if (has_parm('-avg')) timelimit = 20
    if (check_parm1('-dup') > 0) then
      if (atoi(argv(check_parm1('-dup')+1)%s) < 1) call fatal('-dup must be at least 1')
    end if
    netgame = has_parm('-solo-net')
    playeringame(0) = .true.
    p = check_parm('-turbo')
    if (p > 0) then
      n = 200
      if (p < argc - 1) n = atoi(argv(p+1)%s)
      n = max(10, min(400, n))
      forwardmove = forwardmove*n/100
      sidemove = sidemove*n/100
    end if

    call s_init()
    call init_texdata()
    call init_switches()
    call init_pic_anims()
    call init_thinkers()
    on_player_spawned => player_spawned
    on_close_automap => am_stop_if_open
    call init_video()
    if (.not. nodraw) then
      call st_init()
    end if
    do i = 0, 3
      nullify (players(i)%mo)
    end do
  end subroutine

  subroutine player_spawned(p)
    integer, intent(in) :: p
    if (p /= consoleplayer) return
    call st_start()
    call hu_start()
  end subroutine

  subroutine am_stop_if_open()
    if (automapactive) call am_stop()
  end subroutine

  subroutine identify_version(iwad)
    character(len=*), intent(in) :: iwad
    integer :: i, l, p
    integer(b1), pointer, contiguous :: b(:)
    character(len=:), allocatable :: n
    character(len=8), parameter :: vn(11) = [character(len=8) :: '1.2', '1.5', '1.666', '1.7', '1.8', '1.9', 'hacx', &
      'ultimate', 'final', 'final2', 'chex']
    n = lower(basename(iwad))
    select case (n)
    case ('doom2.wad', 'doom2f.wad', 'freedoom2.wad', 'freedm.wad'); mission = gm_doom2
    case ('plutonia.wad'); mission = gm_plutonia
    case ('tnt.wad'); mission = gm_tnt
    case ('doom.wad', 'doom1.wad', 'freedoom1.wad'); mission = gm_doom
    case ('chex.wad'); mission = gm_chex
    case ('hacx.wad'); mission = gm_hacx
    case default
      mission = -1
      do i = 0, numlumps - 1
        if (lumps(i)%name == 'MAP01') then
          mission = gm_doom2
          exit
        else if (lumps(i)%name == 'E1M1') then
          mission = gm_doom
          exit
        end if
      end do
      if (mission == -1) call fatal('Unknown or invalid IWAD file.')
    end select
    if (mission == gm_doom .or. mission == gm_chex) then
      if (find_lump('E4M1') > 0) then
        edition = ed_retail
      else if (find_lump('E3M1') > 0) then
        edition = ed_registered
      else
        edition = ed_shareware
      end if
    else
      edition = ed_doom2
      p = check_parm1('-pack')
      if (p > 0) then
        select case (lower(argv(p+1)%s))
        case ('doom2'); mission = gm_doom2
        case ('tnt'); mission = gm_tnt
        case ('plutonia'); mission = gm_plutonia
        case default; call fatal('Unknown mission pack name: ' // argv(p+1)%s)
        end select
      end if
    end if
    p = check_parm1('-gameversion')
    if (p > 0) then
      version = 0
      do i = 1, 11
        if (argv(p+1)%s == trim(vn(i))) version = i
      end do
      if (version == 0) then
        write (*, '(a)') 'Supported game versions:'
        do i = 1, 11
          write (*, '(4x,a)') trim(vn(i))
        end do
        call fatal("Unknown game version '" // argv(p+1)%s // "'")
      end if
    else if (mission == gm_chex) then
      version = v_chex
    else if (mission == gm_hacx) then
      version = v_hacx
    else if (mission == gm_tnt .or. mission == gm_plutonia) then
      version = v_final
    else if (mission == gm_doom .and. edition == ed_retail) then
      version = v_ultimate
    else
      version = v_19
      do i = 1, 3
        l = find_lump('DEMO' // itoa(i))
        if (l <= 0) cycle
        b => lump_data(l)
        if (size(b) < 1) cycle
        select case (u8(b, 1))
        case (0:4); version = v_12
        case (106); version = v_1666
        case (107); version = v_17
        case (108); version = v_18
        case (109); version = v_19
        case default; cycle
        end select
        exit
      end do
    end if
    if (version < v_ultimate .and. edition == ed_retail) edition = ed_registered
    if (version < v_final .and. (mission == gm_tnt .or. mission == gm_plutonia)) mission = gm_doom2
    if (version == v_12 .or. version == v_hacx .or. version == v_chex) &
      call fatal('This game version needs a patch that is not supported: ' // trim(vn(version)))
  end subroutine

  subroutine add_files(freedoom)
    logical, intent(in) :: freedoom
    character(len=8), parameter :: need(23) = [character(len=8) :: 'E2M1', 'E2M2', 'E2M3', 'E2M4', 'E2M5', 'E2M6', 'E2M7', &
      'E2M8', 'E2M9', 'E3M1', 'E3M3', 'E3M4', 'E3M5', 'E3M6', 'E3M7', 'E3M8', 'E3M9', 'DPHOOF', 'BFGGA0', 'HEADA1', 'CYBRA1', &
      'SPIDA1D1', 'E2M1']
    integer :: p, i
    p = check_parm('-file')
    if (p == 0) return
    do i = p + 1, argc - 1
      if (argv(i)%s(1:min(1, len(argv(i)%s))) == '-') exit
      if (add_file(argv(i)%s)) filesadded = .true.      ! one that can't be read is left out, with a message
    end do
    if (.not. filesadded .or. freedoom) return
    if (edition == ed_shareware) call fatal('You cannot -file with the shareware version. Register!')
    if (edition == ed_registered) then
      do i = 1, size(need)
        if (find_lump(need(i)) < 0) call fatal('This is not the registered version.')
      end do
    end if
  end subroutine

  subroutine add_demo_file(name)
    character(len=*), intent(in) :: name
    character(len=:), allocatable :: f
    f = name
    if (len(f) < 4) then
      f = f // '.lmp'
    else if (lower(f(len(f)-3:)) /= '.lmp') then
      f = f // '.lmp'
    end if
    demoname = name
    if (is_file(f)) then
      if (.not. add_file(f)) call fatal("couldn't open " // f)
      demoname = trim(lumps(numlumps-1)%name)
    end if
  end subroutine

  subroutine choose_beginning()
    integer :: p, skill, episode, map
    logical :: autostart
    character(len=:), allocatable :: w
    skill = 2; episode = 1; map = 1
    autostart = .false.
    p = check_parm1('-skill')
    if (p > 0) then
      skill = iachar(argv(p+1)%s(1:1)) - 49
      autostart = .true.
    end if
    p = check_parm1('-episode')
    if (p > 0) then
      episode = iachar(argv(p+1)%s(1:1)) - 48
      map = 1
      autostart = .true.
    end if
    p = check_parm1('-warp')
    if (p > 0) then
      if (isdoom2()) then
        map = atoi(argv(p+1)%s)
      else
        w = argv(p+1)%s
        episode = iachar(w(1:1)) - 48
        map = 1
        if (p + 2 < argc) map = iachar(argv(p+2)%s(1:1)) - 48
      end if
      autostart = .true.
    end if
    p = check_parm1('-playdemo')
    if (p > 0) then
      singledemo = .true.
      gameaction = ga_playdemo
      return
    end if
    p = check_parm1('-timedemo')
    if (p > 0) then
      timingdemo = .true.
      gameaction = ga_playdemo
      return
    end if
    p = check_parm1('-loadgame')
    if (p > 0) then
      loadslot = atoi(argv(p+1)%s)
      gameaction = ga_loadgame
    end if
    p = check_parm1('-record')
    if (p > 0) then
      recordname = argv(p+1)%s // '.lmp'
      demosize = 131072
      if (check_parm1('-maxdemo') > 0) demosize = atoi(argv(check_parm1('-maxdemo')+1)%s)*1024
      allocate (demobuf(max(16, demosize)))
      lowrecord = .true.
      autostart = .true.
    end if
    if (has_parm('-shorttics')) lowrecord = .true.
    if (gameaction == ga_loadgame) then
      if (allocated(recordname)) call begin_recording(0, 0, 0)
    else if (autostart .or. netgame) then
      call init_new(skill, episode, map)
      if (allocated(recordname)) call begin_recording(gameskill, gameepisode, gamemap)
    else
      call start_title()
    end if
  end subroutine

  ! ------------------------------------------------------------ games and levels

  subroutine init_new(skill0, episode0, map0)
    integer, intent(in) :: skill0, episode0, map0
    integer :: skill, episode, map
    paused = .false.
    skill = min(4, skill0)
    episode = episode0
    if (version >= v_ultimate) then
      if (episode == 0) episode = 4
    else
      episode = max(1, min(3, episode))
    end if
    if (edition == ed_shareware) episode = min(1, episode)
    map = max(1, map0)
    if (.not. isdoom2()) map = min(9, map)
    playindex = 0; showindex = 0
    respawnmonsters = skill == 4 .or. respawnparm
    if (fastparm .or. (skill == 4 .and. gameskill /= 4)) then
      st_tics(477:489) = shifta(st_tics(477:489), 1)
      mi_speed([mt_baron_shot, mt_cacodemon_shot, mt_imp_shot]) = 20*fracunit
    else if (skill /= 4 .and. gameskill == 4) then
      st_tics(477:489) = shiftl(st_tics(477:489), 1)
      mi_speed(mt_baron_shot) = 15*fracunit
      mi_speed(mt_cacodemon_shot) = 10*fracunit
      mi_speed(mt_imp_shot) = 10*fracunit
    end if
    players(:)%life = 2
    usergame = .true.
    paused = .false.
    demoplayback = .false.
    automapactive = .false.
    viewactive = .true.
    gameepisode = episode
    gamemap = map
    gameskill = skill
    call choose_sky()
    call load_level()
  end subroutine

  subroutine choose_sky()
    integer :: n
    if (isdoom2()) then
      n = 3
      if (gamemap < 12) then
        n = 1
      else if (gamemap < 21) then
        n = 2
      end if
    else
      n = gameepisode
      if (n < 1 .or. n > 4) n = 1
    end if
    skytexture = texture_num('SKY' // itoa(n))
  end subroutine

  subroutine load_level()
    integer :: i
    if (isdoom2() .and. version == v_final2) call choose_sky()
    force_melt = .true.
    gamestate = gs_level
    turbomark = .false.
    do i = 0, 3
      if (playeringame(i) .and. players(i)%life == 1) players(i)%life = 2
      players(i)%frags = 0
    end do
    call setup_level(gameepisode, gamemap)
    displayplayer = consoleplayer
    gameaction = ga_nothing
    call released()
    sendpause = .false.
    sendsave = .false.
    paused = .false.
    call system_clock(timedemo_start)
  end subroutine

  ! All keys and buttons count as released
  subroutine released()
    keyheld = .false.
    mouseheld = .false.
    mousex = 0; mousey = 0
  end subroutine

  subroutine new_game()
    demoplayback = .false.
    netgame = .false.
    deathmatch = 0
    playeringame(1:3) = .false.
    respawnparm = .false.; fastparm = .false.; nomonsters = .false.
    consoleplayer = 0
    call init_new(d_skill, d_episode, d_map)
    gameaction = ga_nothing
  end subroutine

  subroutine level_completed()
    integer, parameter :: pars1(9, 3) = reshape([30, 75, 120, 90, 165, 180, 180, 30, 165, 90, 90, 90, 120, 90, 360, 240, 30, 170, &
      90, 45, 90, 150, 90, 90, 165, 30, 135], [9, 3])
    integer, parameter :: pars2(32) = [30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, &
      210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30]
    integer :: i
    gameaction = ga_nothing
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      associate (p => players(i))
        p%powers = 0
        p%cards = .false.
        if (associated(p%mo)) p%mo%flags = iand(p%mo%flags, not(mf_shadowed))
        p%extralight = 0; p%fixedcolormap = 0; p%damagecount = 0; p%bonuscount = 0
      end associate
    end do
    if (automapactive) call am_stop()
    call st_stop()
    if (.not. isdoom2()) then
      if (gamemap == 8) then
        gameaction = ga_victory
        return
      end if
      if (gamemap == 9) players(:)%didsecret = .true.
    end if
    wbs%didsecret = players(consoleplayer)%didsecret
    wbs%epsd = gameepisode - 1
    wbs%last = gamemap - 1
    if (isdoom2()) then
      if (secretexit) then
        if (gamemap == 15) wbs%next = 30
        if (gamemap == 31) wbs%next = 31
      else
        select case (gamemap)
        case (31, 32); wbs%next = 15
        case default; wbs%next = gamemap
        end select
      end if
    else if (secretexit) then
      wbs%next = 8
    else if (gamemap == 9) then
      select case (gameepisode)
      case (1); wbs%next = 3
      case (2); wbs%next = 5
      case (3); wbs%next = 6
      case (4); wbs%next = 2
      end select
    else
      wbs%next = gamemap
    end if
    wbs%maxkills = totalkills; wbs%maxitems = totalitems; wbs%maxsecret = totalsecret
    wbs%partime = 0
    if (isdoom2()) then
      if (gamemap <= 32) wbs%partime = 35*pars2(gamemap)
      if (gamemap == 33) wbs%partime = -168538955
    else if (gameepisode <= 3) then
      wbs%partime = 35*pars1(gamemap, max(1, gameepisode))
    else if (gameepisode == 4) then
      wbs%partime = 35*pars2(gamemap + 1)
    end if
    wbs%pnum = consoleplayer
    do i = 0, 3
      wbs%plyr(i)%in = playeringame(i)
      wbs%plyr(i)%kills = players(i)%kills
      wbs%plyr(i)%items = players(i)%items
      wbs%plyr(i)%secrets = players(i)%secrets
      wbs%plyr(i)%time = leveltime
      wbs%plyr(i)%frags = players(i)%frags
    end do
    gamestate = gs_intermission
    viewactive = .false.
    call wi_start()
  end subroutine

  ! The intermission has ended
  subroutine world_done()
    gameaction = ga_worlddone
    if (secretexit) players(consoleplayer)%didsecret = .true.
    if (isdoom2()) then
      select case (gamemap)
      case (15, 31); if (secretexit) call f_start()
      case (6, 11, 20, 30); call f_start()
      end select
    end if
  end subroutine

  subroutine next_level()
    gamestate = gs_level
    gamemap = wbs%next + 1
    call load_level()
    gameaction = ga_nothing
    viewactive = .true.
  end subroutine

  subroutine load_game()
    integer :: skill, episode, map, clock
    logical :: ingame(0:3)
    gameaction = ga_nothing
    if (.not. read_header(loadslot, skill, episode, map, ingame, clock)) return
    gameskill = skill; gameepisode = episode; gamemap = map
    playeringame = ingame
    call init_new(gameskill, gameepisode, gamemap)
    leveltime = clock
    call read_savegame()
  end subroutine

  subroutine save_game()
    gameaction = ga_nothing
    if (.not. write_savegame(saveslot, savedescription)) &
      write (error_unit, '(a)') 'cannot write ' // save_name(saveslot)
    savedescription = ' '
    call set_message(consoleplayer, txt('game saved'))
  end subroutine

  ! ------------------------------------------------------------ recordings

  subroutine play_demo()
    integer(b1), pointer, contiguous :: b(:)
    integer :: v, i, skill, episode, map
    gameaction = ga_nothing
    b => lump_data(get_lump(demoname))
    if (allocated(demobuf)) deallocate (demobuf)
    demosize = size(b)
    allocate (demobuf(demosize))
    demobuf = b
    if (demosize < 13) call fatal('recording ' // demoname // ' is too short')
    v = u8(demobuf, 1)
    if (v /= version_number()) call fatal('Demo is from a different game version! (read ' // itoa(v) // ', should be ' // &
      itoa(version_number()) // ')')
    skill = u8(demobuf, 2); episode = u8(demobuf, 3); map = u8(demobuf, 4)
    deathmatch = u8(demobuf, 5)
    respawnparm = demobuf(6) /= 0; fastparm = demobuf(7) /= 0; nomonsters = demobuf(8) /= 0
    consoleplayer = iand(u8(demobuf, 9), 3)
    do i = 0, 3
      playeringame(i) = demobuf(10 + i) /= 0
    end do
    demopos = 14
    if (playeringame(1) .or. has_parm('-solo-net') .or. has_parm('-netdemo')) netgame = .true.
    call init_new(skill, episode, map)
    usergame = .false.
    demoplayback = .true.
  end subroutine

  subroutine read_demo_command(p)
    integer, intent(in) :: p
    if (demopos + 3 > demosize) then
      call demo_ended()
      return
    end if
    if (u8(demobuf, demopos) == 128) then
      call demo_ended()
      return
    end if
    associate (c => players(p)%cmd)
      c%forward = s8(demobuf, demopos)
      c%side = s8(demobuf, demopos + 1)
      c%turn = sext16(shiftl(u8(demobuf, demopos + 2), 8))
      c%buttons = u8(demobuf, demopos + 3)
    end associate
    demopos = demopos + 4
  end subroutine

  subroutine demo_ended()
    integer(i8) :: now, rate
    if (timingdemo) then
      call system_clock(now, rate)
      demo_message = 'timed ' // itoa(gametic) // ' gametics in ' // itoa(int((now - timedemo_start)*35/rate)) // ' realtics'
      finished = .true.
      return
    end if
    if (singledemo) then
      finished = .true.
      return
    end if
    demoplayback = .false.
    netgame = .false.
    deathmatch = 0
    playeringame(1:3) = .false.
    respawnparm = .false.; fastparm = .false.; nomonsters = .false.
    consoleplayer = 0
    advancedemo = .true.
  end subroutine

  subroutine begin_recording(skill, episode, map)
    integer, intent(in) :: skill, episode, map
    integer :: i
    demopos = 1
    call put(version_number())
    call put(skill); call put(episode); call put(map)
    call put(deathmatch)
    call put(merge(1, 0, respawnparm)); call put(merge(1, 0, fastparm)); call put(merge(1, 0, nomonsters))
    call put(consoleplayer)
    do i = 0, 3
      call put(merge(1, 0, playeringame(i)))
    end do
    demorecording = .true.
    on_fatal => end_recording
  end subroutine

  subroutine put(v)
    integer, intent(in) :: v
    demobuf(demopos) = int(sext8(v), b1)
    demopos = demopos + 1
  end subroutine

  subroutine write_demo_command(p)
    integer, intent(in) :: p
    if (keyheld(bind(kb_quit)) .or. demopos - 1 > demosize - 16 .or. players(p)%cmd%forward == -128) then
      call end_recording()
      finished = .true.
      return
    end if
    associate (c => players(p)%cmd)
      call put(c%forward)
      call put(c%side)
      c%turn = iand(c%turn + 128, -256)
      c%turn = sext16(c%turn)
      call put(shiftr(iand(c%turn, 65535), 8))
      call put(c%buttons)
    end associate
  end subroutine

  subroutine end_recording()
    if (.not. demorecording) return
    demorecording = .false.
    call put(128)
    if (.not. save_file(recordname, demobuf, demopos - 1)) write (error_unit, '(a)') 'cannot write ' // recordname
    demo_message = 'Demo ' // recordname // ' recorded'
  end subroutine

  ! ------------------------------------------------------------ title loop

  subroutine start_title()
    gameaction = ga_nothing
    demosequence = -1
    advancedemo = .true.
  end subroutine

  subroutine advance_title()
    players(consoleplayer)%life = 0
    advancedemo = .false.
    usergame = .false.
    paused = .false.
    gameaction = ga_nothing
    demosequence = modulo(demosequence + 1, merge(7, 6, version == v_ultimate .or. version == v_final))
    select case (demosequence)
    case (0); call title_page()
    case (2)
      pagetic = 200
      gamestate = gs_demoscreen
      pagename = 'CREDIT'
    case (4)
      if (isdoom2()) then
        call title_page()
      else
        pagetic = 200
        gamestate = gs_demoscreen
        pagename = merge('CREDIT  ', 'HELP2   ', version >= v_ultimate)
      end if
    case default
      demoname = 'DEMO' // itoa(demosequence/2 + 1)
      if (demosequence == 6) demoname = 'DEMO4'
      gameaction = ga_playdemo
    end select
  contains
    subroutine title_page()
      pagetic = merge(385, 170, isdoom2())
      gamestate = gs_demoscreen
      pagename = 'TITLEPIC'
      call s_change_music(merge(mus_dm2ttl, mus_intro, isdoom2()), .false.)
    end subroutine
  end subroutine

  ! ------------------------------------------------------------ one tic

  subroutine run_tic()
    integer :: i
    character(len=6), parameter :: colors(0:3) = ['Green ', 'Indigo', 'Brown ', 'Red   ']
    character(len=:), allocatable :: s
    if (want_title) then
      want_title = .false.
      call start_title()
    end if
    if (advancedemo) call advance_title()
    do i = 0, 3
      if (playeringame(i) .and. players(i)%life == 2) then
        if (netgame) then
          call reborn_in_net_game(i)
        else
          gameaction = ga_loadlevel
        end if
      end if
    end do
    do while (gameaction /= ga_nothing)
      select case (gameaction)
      case (ga_loadlevel); call load_level()
      case (ga_newgame); call new_game()
      case (ga_loadgame); call load_game()
      case (ga_savegame); call save_game()
      case (ga_playdemo); call play_demo()
      case (ga_completed); call level_completed()
      case (ga_victory); call f_start()
      case (ga_worlddone); call next_level()
      case (ga_screenshot)
        gameaction = ga_nothing
        screenshot_wanted = .true.
        call set_message(consoleplayer, txt('screenshot'))
      end select
    end do
    ! commands
    localcmd = ticcmd()
    if (pending_cmds > 0) then
      localcmd = waiting(0)
      waiting(0:2) = waiting(1:3)
      pending_cmds = pending_cmds - 1
    end if
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      if (i == consoleplayer) then
        players(i)%cmd = localcmd
      else
        players(i)%cmd = ticcmd()
      end if
      if (demoplayback) call read_demo_command(i)
      if (finished) return
      if (demorecording) call write_demo_command(i)
      if (finished) return
      if (players(i)%cmd%forward > 50) turbomark(i) = .true.
      if (iand(gametic, 31) == 0 .and. iand(shiftr(gametic, 5), 3) == i .and. turbomark(i)) then
        s = txt('turbo')
        if (index(s, '%s') > 0) s = s(1:index(s, '%s')-1) // trim(colors(i)) // ': ' // s(index(s, '%s')+2:)
        call set_message(consoleplayer, s)
        turbomark(i) = .false.
      end if
    end do
    do i = 0, 3
      if (.not. playeringame(i)) cycle
      if (iand(players(i)%cmd%buttons, 128) == 0) cycle
      select case (iand(players(i)%cmd%buttons, 3))
      case (1); paused = .not. paused
      case (2)
        if (len_trim(savedescription) == 0) savedescription = txt('save name in network game')
        saveslot = iand(shiftr(players(i)%cmd%buttons, 2), 7)
        gameaction = ga_savegame
      end select
    end do
    select case (gamestate)
    case (gs_level)
      call level_tic()
      if (.not. nodraw) call st_ticker()
      call am_ticker()
      call hu_ticker()
    case (gs_intermission)
      call wi_ticker()
      if (wi_finished) then
        wi_finished = .false.
        call world_done()
      end if
    case (gs_finale); call f_ticker()
    case (gs_demoscreen)
      pagetic = pagetic - 1
      if (pagetic < 0) advancedemo = .true.
    end select
    gametic = gametic + 1
    if (hashing .and. gamestate == gs_level) call hash_tic(gametic - 1)
  end subroutine

  subroutine level_tic()
    integer :: i
    if (paused) return
    if (.not. netgame .and. menuactive .and. .not. demoplayback .and. players(consoleplayer)%viewz /= 1) return
    do i = 0, 3
      if (playeringame(i)) call player_think(i)
    end do
    call run_thinkers()
    call update_specials()
    call respawn_specials()
    leveltime = leveltime + 1
  end subroutine

  ! ------------------------------------------------------------ input

  subroutine responder(ev)
    type(event_t), intent(in) :: ev
    logical :: held(0:15)
    integer :: i
    if (isdoom2()) then
      if (find_lump('MAP01') < 0) return
    end if
    if (m_responder(ev)) return
    if (gamestate == gs_level .and. ev%kind == ev_down) then
      if (ev%a == bind(kb_spy) .and. (singledemo .or. deathmatch == 0)) then
        do
          displayplayer = iand(displayplayer + 1, 3)
          if (playeringame(displayplayer) .or. displayplayer == consoleplayer) exit
        end do
        return
      end if
    end if
    if (gameaction == ga_nothing .and. .not. singledemo .and. (demoplayback .or. gamestate == gs_demoscreen)) then
      if (ev%kind == ev_down .or. (ev%kind == ev_mouse .and. ev%a /= 0)) call m_open()
      return
    end if
    if (gamestate == gs_level) then
      if (hu_responder(ev)) return
      if (ev%kind == ev_down) call cheat_key(ev%a)
      if (am_responder(ev)) return
    end if
    if (gamestate == gs_finale .and. ev%kind == ev_down) then
      if (f_responder()) return
    end if
    select case (ev%kind)
    case (ev_down)
      if (ev%a == bind(kb_pause)) then
        sendpause = .true.
      else if (ev%a >= 0 .and. ev%a <= 255) then
        keyheld(ev%a) = .true.
        if (bind(kb_prev) /= 0 .and. ev%a == bind(kb_prev)) next_weapon = -1
        if (bind(kb_next) /= 0 .and. ev%a == bind(kb_next)) next_weapon = 1
      end if
    case (ev_up)
      if (ev%a >= 0 .and. ev%a <= 255) keyheld(ev%a) = .false.
    case (ev_mouse)
      held = mouseheld
      mouseheld(0) = iand(ev%a, 1) /= 0
      mouseheld(1) = iand(ev%a, 2) /= 0
      mouseheld(2) = iand(ev%a, 4) /= 0
      mouseheld(3) = iand(ev%a, 8) /= 0
      mouseheld(4) = iand(ev%a, 16) /= 0
      do i = 0, 4
        if (mouseheld(i) .and. .not. held(i)) then
          if (button(11) == i) next_weapon = -1
          if (button(12) == i) next_weapon = 1
        end if
      end do
      mousex = ev%x*(cfg_mouse + 5)/10
      mousey = ev%y*(cfg_mouse + 5)/10
    end select
  end subroutine

  logical function mb(i)
    integer, intent(in) :: i
    mb = .false.
    if (button(i) >= 0 .and. button(i) <= 15) mb = mouseheld(button(i))
  end function
  logical function kb(i)
    integer, intent(in) :: i
    kb = .false.
    if (bind(i) > 0 .and. bind(i) <= 255) kb = keyheld(bind(i))
  end function

  subroutine make_command()
    logical :: strafe
    integer :: run, fwd, sd, turn, tv, i, full
    type(ticcmd) :: c
    strafe = kb(kb_strafe) .or. mb(2)
    run = merge(1, 0, kb(kb_speed) .or. mb(4) .or. alwaysrun)
    if (kb(kb_right) .or. kb(kb_left) .or. mb(9) .or. mb(10)) then
      turnheld = turnheld + 1
    else
      turnheld = 0
    end if
    if (turnheld < 6) then
      tv = 320
    else
      tv = merge(1280, 640, run == 1)
    end if
    fwd = 0; sd = 0; turn = 0
    if (strafe) then
      if (kb(kb_right) .or. mb(10)) sd = sd + sidemove(run)
      if (kb(kb_left) .or. mb(9)) sd = sd - sidemove(run)
    else
      if (kb(kb_right) .or. mb(10)) turn = turn - tv
      if (kb(kb_left) .or. mb(9)) turn = turn + tv
    end if
    if (kb(kb_up)) fwd = fwd + forwardmove(run)
    if (kb(kb_down)) fwd = fwd - forwardmove(run)
    if (kb(kb_sleft) .or. mb(5)) sd = sd - sidemove(run)
    if (kb(kb_sright) .or. mb(6)) sd = sd + sidemove(run)
    c%chat = hu_dequeue()
    if (kb(kb_fire) .or. mb(1)) c%buttons = ior(c%buttons, 1)
    if (kb(kb_use) .or. mb(8)) then
      c%buttons = ior(c%buttons, 2)
      dcclicks(1) = 0
    end if
    if (next_weapon /= 0 .and. gamestate == gs_level) then
      c%buttons = ior(c%buttons, 4 + 8*step_weapon(next_weapon))
    else
      do i = 1, 8
        if (kb(kb_weapon + i)) then
          c%buttons = ior(c%buttons, 4 + 8*(i - 1))
          exit
        end if
      end do
    end if
    next_weapon = 0
    if (mb(3)) fwd = fwd + forwardmove(run)
    if (mb(7)) fwd = fwd - forwardmove(run)
    if (cfg_dclick /= 0) then
      if (double_click(1, mb(3))) c%buttons = ior(c%buttons, 2)
      if (double_click(2, mb(2))) c%buttons = ior(c%buttons, 2)
    end if
    fwd = fwd + mousey
    if (strafe) then
      sd = sd + mousex*2
    else
      turn = turn - mousex*8
    end if
    mousex = 0; mousey = 0
    full = forwardmove(1)
    c%forward = sext8(max(-full, min(full, fwd)))
    c%side = sext8(max(-full, min(full, sd)))
    if (sendpause) then
      sendpause = .false.
      c%buttons = 129
    end if
    if (sendsave) then
      sendsave = .false.
      c%buttons = 130 + saveslot*4
    end if
    c%turn = sext16(turn)
    if (lowrecord) then
      i = sext16(c%turn + turncarry)
      c%turn = sext16(iand(i + 128, -256))
      turncarry = sext16(i - c%turn)
    end if
    if (pending_cmds <= 3) then
      waiting(pending_cmds) = c
      pending_cmds = pending_cmds + 1
    end if
  end subroutine

  logical function double_click(n, down)
    integer, intent(in) :: n
    logical, intent(in) :: down
    integer :: s
    double_click = .false.
    s = merge(1, 0, down)
    if (s /= dcstate(n) .and. dctime(n) > 1) then
      dcstate(n) = s
      if (s == 1) dcclicks(n) = dcclicks(n) + 1
      if (dcclicks(n) == 2) then
        double_click = .true.
        dcclicks(n) = 0
      else
        dctime(n) = 0
      end if
    else
      dctime(n) = dctime(n) + 1
      if (dctime(n) > 20) then
        dcclicks(n) = 0
        dcstate(n) = 0
      end if
    end if
  end function

  ! The number for the command of the next weapon in a direction
  integer function step_weapon(dir) result(r)
    integer, intent(in) :: dir
    integer, parameter :: order(0:8) = [wp_fist, wp_chainsaw, wp_pistol, wp_shotgun, wp_supershotgun, wp_chaingun, wp_missile, &
      wp_plasma, wp_bfg]
    integer, parameter :: num(0:8) = [0, 1, 2, 3, 4, 5, 6, 0, 2]
    integer :: i, k, start
    logical :: ok
    associate (p => players(consoleplayer))
      k = p%pending
      if (k == wp_nochange) k = p%ready
      start = 0
      do i = 0, 8
        if (order(i) == k) start = i
      end do
      i = start
      do
        i = modulo(i + dir, 9)
        if (i == start) exit
        k = order(i)
        ok = p%owned(k)
        if (k == wp_supershotgun .and. .not. isdoom2()) ok = .false.
        if ((k == wp_plasma .or. k == wp_bfg) .and. edition == ed_shareware) ok = .false.
        if (k == wp_fist .and. p%owned(wp_chainsaw) .and. p%powers(pw_strength) == 0) ok = .false.
        if (ok) exit
      end do
      r = num(order(i))
    end associate
  end function

  ! ------------------------------------------------------------ settings (chapter 01 section 8)

  ! Keyboard numbers of the settings file, and the keys of this program
  integer function scan_to_key(s) result(k)
    integer, intent(in) :: s
    character(len=*), parameter :: r1 = '1234567890-=', r2 = 'qwertyuiop[]', r3 = "asdfghjkl;'`", r4 = 'zxcvbnm,./'
    k = 0
    select case (s)
    case (1); k = key_escape
    case (2:13); k = iachar(r1(s-1:s-1))
    case (14); k = key_backspace
    case (15); k = key_tab
    case (16:27); k = iachar(r2(s-15:s-15))
    case (28); k = key_enter
    case (29); k = key_ctrl
    case (30:41); k = iachar(r3(s-29:s-29))
    case (42, 54); k = key_shift
    case (43); k = iachar('\')
    case (44:53); k = iachar(r4(s-43:s-43))
    case (55); k = iachar('*')
    case (56); k = key_alt
    case (57); k = 32
    case (58); k = 186
    case (59:68); k = 128 + s
    case (69); k = key_pause
    case (70); k = 198
    case (71); k = 199
    case (72); k = key_up
    case (73); k = 201
    case (74); k = iachar('-')
    case (75); k = key_left
    case (76); k = iachar('5')
    case (77); k = key_right
    case (78); k = iachar('+')
    case (79); k = 207
    case (80); k = key_down
    case (81); k = 209
    case (82); k = 210
    case (83); k = 211
    case (87); k = key_f11
    case (88); k = key_f12
    case (126); k = 217
    end select
  end function

  integer function key_to_scan(k) result(s)
    integer, intent(in) :: k
    if (k == 0) then
      s = 0
      return
    end if
    if (k == key_shift) then
      s = 54
      return
    end if
    do s = 1, 126
      if (scan_to_key(s) == k) return
    end do
    s = 0
  end function

  integer function number(s) result(n)
    character(len=*), intent(in) :: s
    integer :: ios
    n = 0
    if (len(s) >= 3 .and. lower(s(1:min(2, len(s)))) == '0x') then
      read (s(3:), '(z8)', iostat=ios) n
    else if (len(s) >= 2 .and. s(1:1) == '0') then
      read (s(2:), '(o11)', iostat=ios) n
    else
      n = atoi(s)
    end if
  end function

  subroutine read_settings()
    integer :: u, ios, k, i, n
    character(len=512) :: line
    character(len=:), allocatable :: name, v
    open (newunit=u, file=cfgfile, status='old', action='read', iostat=ios)
    if (ios /= 0) return
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      do i = 1, len(line)
        if (line(i:i) == achar(9) .or. line(i:i) == achar(13)) line(i:i) = ' '
      end do
      line = adjustl(line)
      k = index(line, ' ')
      if (k <= 1) cycle
      name = line(1:k-1)
      v = trim(adjustl(line(k:)))
      if (len(v) == 0) cycle
      n = number(v)
      select case (name)
      case ('mouse_sensitivity'); cfg_mouse = n
      case ('sfx_volume'); cfg_sfxvol = max(0, min(15, n))
      case ('music_volume'); cfg_musvol = max(0, min(15, n))
      case ('show_messages'); cfg_messages = merge(1, 0, n /= 0)
      case ('use_mouse'); cfg_usemouse = n
      case ('screenblocks'); cfg_blocks = max(3, min(11, n))
      case ('detaillevel'); cfg_detail = merge(1, 0, n /= 0)
      case ('snd_pitchshift'); cfg_pitch = merge(1, 0, n /= 0)
      case ('snd_channels'); cfg_channels = max(1, n)
      case ('usegamma'); cfg_gamma = max(0, min(4, n))
      case ('joyb_speed')
        alwaysrun = n >= 20
        if (nunknown < size(unknown)) then
          nunknown = nunknown + 1
          unknown(nunknown)%s = trim(line)
        end if
      case ('dclick_use'); cfg_dclick = n
      case default
        do i = 1, nkeys
          if (name == keynames(i)) exit
        end do
        if (i <= nkeys) then
          bind(i) = scan_to_key(n)
          cycle
        end if
        do i = 1, nbuttons
          if (name == buttonnames(i)) exit
        end do
        if (i <= nbuttons) then
          button(i) = n
          cycle
        end if
        if (name(1:min(9, len(name))) == 'chatmacro' .and. len(name) == 10) then
          i = iachar(name(10:10)) - 48
          if (i >= 0 .and. i <= 9) then
            if (v(1:1) == '"') v = v(2:)
            if (len(v) > 0) then
              if (v(len(v):len(v)) == '"') v = v(1:len(v)-1)
            end if
            chatmacros(i) = v
          end if
        else if (nunknown < size(unknown) .and. (name(1:3) == 'joy' .or. name == 'use_joystick')) then
          nunknown = nunknown + 1
          unknown(nunknown)%s = trim(line)
        end if
      end select
    end do
    close (u)
  end subroutine

  subroutine write_settings()
    integer :: u, ios, i
    if (headless) return
    open (newunit=u, file=cfgfile, status='replace', action='write', iostat=ios)
    if (ios /= 0) return
    call w('mouse_sensitivity', itoa(cfg_mouse))
    call w('sfx_volume', itoa(cfg_sfxvol))
    call w('music_volume', itoa(cfg_musvol))
    call w('show_messages', itoa(cfg_messages))
    do i = 1, nkeys - 1
      call w(keynames(i), itoa(key_to_scan(bind(i))))
    end do
    call w('use_mouse', itoa(cfg_usemouse))
    do i = 1, nbuttons - 1
      call w(buttonnames(i), itoa(button(i)))
    end do
    call w('dclick_use', itoa(cfg_dclick))
    call w('screenblocks', itoa(cfg_blocks))
    call w('detaillevel', itoa(cfg_detail))
    call w('snd_pitchshift', itoa(cfg_pitch))
    call w('snd_channels', itoa(cfg_channels))
    call w('usegamma', itoa(cfg_gamma))
    do i = 0, 9
      call w('chatmacro' // itoa(i), '"' // trim(chatmacros(i)) // '"')
    end do
    do i = 1, nunknown
      write (u, '(a)') unknown(i)%s
    end do
    close (u)
  contains
    subroutine w(name, v)
      character(len=*), intent(in) :: name, v
      write (u, '(a)') trim(name) // repeat(' ', max(1, 30 - len_trim(name))) // v
    end subroutine
  end subroutine
end module game
