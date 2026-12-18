! Main program: command line, startup order (chapter 01 §1), the main loop with its clock (§3.5, §3.6),
! picture output and the test options.
!
! Test options (not in the spec):
!   -nowindow            no window and no sound; tics run without a clock (as with -timedemo)
!   -no_sound             window without sound
!   -script FILE         scripted input: lines "tic type key [dx dy]"; type down|up|press|mouse;
!                        key: a character, a name (up down left right ctrl alt shift space esc enter tab
!                        backspace pause f1..f12 minus equals) or #number. The events are posted before
!                        command number "tic" is made. For mouse: key = buttons bit mask.
!   -gametics N          quit after N tics (writes a recording that is being made)
!   -shotdir DIR         folder for pictures (default .)
!   -shottics a,b,c      write the screen as DIR/shot_<tic>.ppm after these game tics
!   -statehash           print a hash of the game state at the end
!   -hashtics a,b,c      print the hash after these game tics
!   -savetic N:S         at game tic N ask for saving into slot S (as the menu does)
!   -savehash            print a hash of the saved values when saving and right after loading
!   -exittics a,b,c      at these game tics the level is completed (normal exit), to test the game flow
!   -resave S            after -loadgame, write the loaded game at once into slot S (round trip test)
module d_main_mod
  use iso_fortran_env, only: int8, int64
  use doomdata
  use gen_tables
  use wad
  use rdata
  use sound
  use render
  use ui
  use play
  use g_game
  use i_sdl
  implicit none

  character(len=512), allocatable :: myargv(:)
  integer :: myargc = 0
  character(len=512) :: iwadfile = ' ', progdir = ' ', shotdir = '.'
  logical :: headless = .false., no_sound = .false., use_window = .false.
  integer :: maxgametics = -1
  integer, allocatable :: shottics(:), hashtics(:)
  integer :: nextshot = 1, nexthash = 1
  integer :: savetic = -1, savetic_slot = 0
  integer, allocatable :: exittics(:)
  ! script
  integer, allocatable :: sc_tic(:), sc_type(:), sc_d1(:), sc_d2(:), sc_d3(:)
  integer :: sc_n = 0
  integer :: gametime = 0

contains

  ! ===================== command line =====================
  subroutine read_args()
    integer :: n, i, l
    character(len=512) :: a
    n = command_argument_count()
    allocate(myargv(0:max(n, 1) + 100))
    call get_command_argument(0, myargv(0))
    myargc = 1
    i = 1
    do while (i <= n)
      call get_command_argument(i, a, l)
      if (a(1:1) == '@') then
        call add_response(a(2:))
      else if (lower(trim(a)) == '-response' .and. i < n) then
        i = i + 1
        call get_command_argument(i, a)
        call add_response(a)
      else
        call push(a)
      end if
      i = i + 1
    end do
  end subroutine

    subroutine push(w)
      character(len=*), intent(in) :: w
      character(len=512), allocatable :: t(:)
      if (myargc > ubound(myargv, 1)) then
        allocate(t(0:2 * myargc))
        t(0:myargc-1) = myargv(0:myargc-1)
        call move_alloc(t, myargv)
      end if
      myargv(myargc) = w
      myargc = myargc + 1
    end subroutine
    subroutine add_response(fname)
      character(len=*), intent(in) :: fname
      integer :: u, ios, k, cnt, l
      character(len=4096) :: line
      character(len=512) :: w
      logical :: inq
      open(newunit=u, file=trim(fname), status='old', action='read', iostat=ios)
      if (ios /= 0) call I_Error('No such response file: ' // trim(fname))
      cnt = 0
      do
        read(u, '(a)', iostat=ios) line
        if (ios /= 0) exit
        k = 1
        do while (k <= len_trim(line))
          if (line(k:k) == ' ' .or. line(k:k) == achar(9)) then
            k = k + 1
            cycle
          end if
          w = ' '
          inq = .false.
          if (line(k:k) == '"') then
            inq = .true.
            k = k + 1
          end if
          l = 0
          do while (k <= len_trim(line))
            if (inq .and. line(k:k) == '"') then
              inq = .false.
              k = k + 1
              exit
            end if
            if (.not. inq .and. (line(k:k) == ' ' .or. line(k:k) == achar(9))) exit
            l = l + 1
            w(l:l) = line(k:k)
            k = k + 1
          end do
          if (inq) call I_Error('Quotes unclosed in response file ' // trim(fname))
          call push(w)
          cnt = cnt + 1
        end do
      end do
      close(u)
      if (myargc >= 100) call I_Error('Too many arguments in response file ' // trim(fname))
    end subroutine

  integer function M_CheckParm(name)
    character(len=*), intent(in) :: name
    integer :: i
    M_CheckParm = 0
    do i = 1, myargc - 1
      if (lower(trim(myargv(i))) == lower(name)) then
        M_CheckParm = i
        return
      end if
    end do
  end function

  ! index of the option if a value follows it
  integer function M_CheckParmWithArgs(name, n)
    character(len=*), intent(in) :: name
    integer, intent(in) :: n
    M_CheckParmWithArgs = M_CheckParm(name)
    if (M_CheckParmWithArgs > 0) then
      if (M_CheckParmWithArgs + n > myargc - 1) M_CheckParmWithArgs = 0
    end if
  end function

  integer function atoi(s)
    character(len=*), intent(in) :: s
    integer :: i, sgn
    character(len=len(s)) :: t
    t = adjustl(s)
    atoi = 0
    sgn = 1
    i = 1
    if (t(1:1) == '-') then
      sgn = -1; i = 2
    else if (t(1:1) == '+') then
      i = 2
    end if
    do while (i <= len_trim(t))
      if (t(i:i) < '0' .or. t(i:i) > '9') exit
      atoi = atoi * 10 + iachar(t(i:i)) - 48
      i = i + 1
    end do
    atoi = sgn * atoi
  end function

  subroutine parse_list(s, arr)
    character(len=*), intent(in) :: s
    integer, allocatable, intent(out) :: arr(:)
    integer :: i, n, st
    n = 1
    do i = 1, len_trim(s)
      if (s(i:i) == ',') n = n + 1
    end do
    allocate(arr(n))
    st = 1
    n = 0
    do i = 1, len_trim(s) + 1
      if (i > len_trim(s) .or. s(min(i, len(s)):min(i, len(s))) == ',') then
        n = n + 1
        arr(n) = atoi(s(st:i-1))
        st = i + 1
      end if
    end do
  end subroutine

  logical function file_exists(f)
    character(len=*), intent(in) :: f
    inquire(file=trim(f), exist=file_exists)
  end function

  ! ===================== finding the game file (§1.3) =====================
  function find_iwad(given) result(path)
    character(len=*), intent(in) :: given
    character(len=512) :: path
    character(len=512) :: dirs(32), env
    integer :: nd, i, j, st, ln
    character(len=16), parameter :: names(11) = [character(len=16) :: 'doom2.wad', 'plutonia.wad', 'tnt.wad', &
         'doom.wad', 'doom1.wad', 'doom2f.wad', 'chex.wad', 'hacx.wad', 'freedoom2.wad', 'freedoom1.wad', 'freedm.wad']
    path = ' '
    if (len_trim(given) > 0) then
      if (file_exists(given)) then
        path = given
        return
      end if
    end if
    nd = 0
    nd = nd + 1; dirs(nd) = '.'
    nd = nd + 1; dirs(nd) = progdir
    call get_environment_variable('DOOMWADDIR', env, ln)
    if (ln > 0) then
      nd = nd + 1; dirs(nd) = env
    end if
    call get_environment_variable('DOOMWADPATH', env, ln)
    if (ln > 0) then
      st = 1
      do i = 1, ln + 1
        if (i > ln .or. env(min(i, 512):min(i, 512)) == ':') then
          if (i > st .and. nd < 24) then
            nd = nd + 1; dirs(nd) = env(st:i-1)
          end if
          st = i + 1
        end if
      end do
    end if
    call get_environment_variable('HOME', env, ln)
    nd = nd + 1; dirs(nd) = trim(env) // '/spec/iwads'
    nd = nd + 1; dirs(nd) = '/usr/share/games/doom'
    nd = nd + 1; dirs(nd) = '/usr/local/share/games/doom'
    nd = nd + 1; dirs(nd) = '/usr/share/doom'
    do i = 1, nd
      if (len_trim(dirs(i)) == 0) cycle
      if (len_trim(given) > 0) then
        if (file_exists(trim(dirs(i)) // '/' // trim(given))) then
          path = trim(dirs(i)) // '/' // trim(given)
          return
        end if
      else
        do j = 1, 11
          if (file_exists(trim(dirs(i)) // '/' // trim(names(j)))) then
            path = trim(dirs(i)) // '/' // trim(names(j))
            return
          end if
        end do
      end if
    end do
  end function

  ! ===================== startup (§1.1) =====================
  subroutine D_DoomMain()
    integer :: p, i, ln, l, turbo
    character(len=512) :: home, s, gv, pk, dname
    logical :: autostart_l, ex
    call read_args()
    fatal_cb => fatal_handler
    quit_hook => quit_handler
    call init_tables()
    call G_InitCheats()
    gameskill = 0; gameepisode = 0; gamemap = 0
    ! program folder (the launcher passes it)
    call get_environment_variable('DOOM_FORTRAN_DIR', progdir, ln)
    if (ln == 0) then
      i = index(myargv(0), '/', back=.true.)
      if (i > 0) progdir = myargv(0)(1:i-1)
    end if
    ! settings
    call get_environment_variable('HOME', home, ln)
    s = trim(home) // '/.config/stealth-fortran-doom'
    inquire(file=trim(s) // '/.', exist=ex)
    if (.not. ex) call execute_command_line('mkdir -p "' // trim(s) // '"', wait=.true.)
    configfile = trim(s) // '/default.cfg'
    savedir = s
    p = M_CheckParmWithArgs('-config', 1)
    if (p > 0) configfile = myargv(p + 1)
    call M_LoadDefaults()
    p = M_CheckParmWithArgs('-savedir', 1)
    if (p > 0) savedir = myargv(p + 1)
    ! options
    nomonsters = M_CheckParm('-nomonsters') > 0
    respawnparm = M_CheckParm('-respawn') > 0
    fastparm = M_CheckParm('-fast') > 0
    devparm = M_CheckParm('-devparm') > 0
    if (M_CheckParm('-deathmatch') > 0) deathmatch = 1
    if (M_CheckParm('-altdeath') > 0) deathmatch = 2
    nocheats_opt = M_CheckParm('-nocheats') > 0
    shorttics = M_CheckParm('-shorttics') > 0
    solonet = M_CheckParm('-solo-net') > 0
    netdemo = M_CheckParm('-netdemo') > 0
    headless = M_CheckParm('-nowindow') > 0
    no_sound = M_CheckParm('-no_sound') > 0
    statehash_opt = M_CheckParm('-statehash') > 0
    debug_savehash = M_CheckParm('-savehash') > 0
    if (M_CheckParm('-nodraw') > 0) then
      nodrawers = .true.
      headless = .true.
    end if
    p = M_CheckParm('-turbo')
    if (p > 0) then
      turbo = 200
      if (p < myargc - 1) turbo = atoi(myargv(p + 1))
      turbo = max(10, min(400, turbo))
      forwardmove = [25 * turbo / 100, 50 * turbo / 100]
      sidemove = [24 * turbo / 100, 40 * turbo / 100]
      write(*, '(a,i0,a)') 'turbo scale: ', turbo, '%'
    end if
    p = M_CheckParmWithArgs('-dup', 1)
    if (p > 0) then
      ticdup = atoi(myargv(p + 1))
      if (ticdup < 1) call I_Error('Invalid -dup value')
    end if
    p = M_CheckParmWithArgs('-maxdemo', 1)
    if (p > 0) maxdemo_kb = atoi(myargv(p + 1))
    ! test options
    p = M_CheckParmWithArgs('-gametics', 1)
    if (p > 0) maxgametics = atoi(myargv(p + 1))
    p = M_CheckParmWithArgs('-shotdir', 1)
    if (p > 0) shotdir = myargv(p + 1)
    p = M_CheckParmWithArgs('-shottics', 1)
    if (p > 0) call parse_list(myargv(p + 1), shottics)
    p = M_CheckParmWithArgs('-hashtics', 1)
    if (p > 0) call parse_list(myargv(p + 1), hashtics)
    p = M_CheckParmWithArgs('-savetic', 1)
    if (p > 0) then
      i = index(myargv(p + 1), ':')
      savetic = atoi(myargv(p + 1))
      if (i > 0) savetic_slot = atoi(myargv(p + 1)(i+1:))
    end if
    p = M_CheckParmWithArgs('-exittics', 1)
    if (p > 0) call parse_list(myargv(p + 1), exittics)
    p = M_CheckParmWithArgs('-resave', 1)
    if (p > 0) resave_slot = atoi(myargv(p + 1))
    p = M_CheckParmWithArgs('-script', 1)
    if (p > 0) call load_script(myargv(p + 1))
    if (allocated(shottics) .and. M_CheckParm('-nodraw') == 0) nodrawers = .false.
    if (headless .and. .not. allocated(shottics)) nodrawers = .true.

    ! 2. the game file, edition, version, patch
    p = M_CheckParmWithArgs('-iwad', 1)
    s = ' '
    if (p > 0) s = myargv(p + 1)
    iwadfile = find_iwad(s)
    if (len_trim(iwadfile) == 0) call I_Error('Game mode indeterminate.  No IWAD file was found.  Try' // &
         ' specifying one with the ''-iwad'' command line parameter.')
    call W_AddFile(trim(iwadfile))
    if (numlumps == 0) call I_Error('Could not read ' // trim(iwadfile))
    gv = ' '
    p = M_CheckParmWithArgs('-gameversion', 1)
    if (p > 0) gv = myargv(p + 1)
    pk = ' '
    p = M_CheckParmWithArgs('-pack', 1)
    if (p > 0) pk = myargv(p + 1)
    call D_IdentifyVersion(trim(iwadfile), gv, pk)
    if (M_CheckParm('-nodeh') == 0) then
      if (W_CheckNumForName('FREEDOOM') >= 0) then
        l = W_CheckNumForName('DEHACKED')
        if (l >= 0) call D_ApplyDehacked(l, nocheats_opt)
      end if
    end if
    if (M_CheckParm('-dehcheck') > 0) then
      write(*, '(a,5i7)') 'tics 47 48, frames 185 419 685:', st_tics(47), st_tics(48), st_frame(185), &
           st_frame(419), st_frame(685)
      do i = 1, NCHEATS
        if (cheat_len(i) > 0 .or. cheat_never(i)) write(*, '(a,i0,a,l1)') 'cheat ' // cheat_seq(i)(1:cheat_len(i)) // &
             ' params ', cheat_nparam(i), ' never ', cheat_never(i)
      end do
      write(*, '(a)') 'GOTARMOR: ' // txt(TXT_PICKUP_GREEN_ARMOR)%s
      write(*, '(a)') 'bg: ' // deh_bgflat(1) // ' ' // deh_bgflat(10) // ' ' // deh_bgcastcall
      write(*, '(a,i0,a,i0)') 'gamemode ', gamemode, ' gameversion ', gameversion
      stop
    end if
    ! 3. added files and the recording
    p = M_CheckParm('-file')
    if (p > 0) then
      do i = p + 1, myargc - 1
        if (myargv(i)(1:1) == '-') exit
        call W_AddFile(trim(myargv(i)))
      end do
    end if
    dname = ' '
    p = M_CheckParmWithArgs('-playdemo', 1)
    if (p > 0) then
      playdemo_opt = .true.
    else
      p = M_CheckParmWithArgs('-timedemo', 1)
      if (p > 0) timingdemo = .true.
    end if
    if (p > 0) then
      s = myargv(p + 1)
      ln = len_trim(s)
      if (ln >= 4) then
        if (lower(s(ln-3:ln)) /= '.lmp') s = trim(s) // '.lmp'
      else
        s = trim(s) // '.lmp'
      end if
      if (file_exists(s)) then
        call W_AddFile(trim(s))
        i = index(s, '/', back=.true.)
        dname = s(i+1:)
        i = index(dname, '.')
        if (i > 0) dname = dname(1:i-1)
        dname = dname(1:min(8, len_trim(dname)))
      else
        dname = myargv(p + 1)
      end if
      write(*, '(a)') 'Playing demo ' // trim(s) // '.'
    end if
    if (gamemode == GM_COMMERCIAL .and. W_CheckNumForName('MAP01') < 0) gamemap_has_map01 = .false.

    ! data and subsystems
    call R_InitTextureNames()
    call R_InitFlatsAndSprites()
    call R_Init()
    call P_InitPicAnims()
    call P_InitPlay()
    call S_Init()
    call UI_Init()
    do i = 0, 9
      chat_macros(i) = chatmacro(i)
    end do
    call R_SetViewSize(screenblocks, detaillevel)

    ! 4. network game: only a single computer
    playeringame(0) = .true.
    do i = 0, 3
      players(i)%playerstate = PST_LIVE
    end do
    consoleplayer = 0
    displayplayer = 0
    if (solonet) netgame = .true.
    p = M_CheckParmWithArgs('-timer', 1)
    if (p > 0 .and. deathmatch /= 0) timelimit = atoi(myargv(p + 1))
    if (M_CheckParm('-avg') > 0 .and. deathmatch /= 0) timelimit = 20

    ! start values
    startskill = 2; startepisode = 1; startmap = 1
    autostart_l = .false.
    p = M_CheckParmWithArgs('-skill', 1)
    if (p > 0) then
      startskill = iachar(myargv(p + 1)(1:1)) - iachar('1')
      autostart_l = .true.
    end if
    p = M_CheckParmWithArgs('-episode', 1)
    if (p > 0) then
      startepisode = iachar(myargv(p + 1)(1:1)) - iachar('0')
      startmap = 1
      autostart_l = .true.
    end if
    p = M_CheckParmWithArgs('-warp', 1)
    if (p > 0) then
      if (gamemode == GM_COMMERCIAL) then
        startmap = atoi(myargv(p + 1))
      else
        startepisode = iachar(myargv(p + 1)(1:1)) - iachar('0')
        if (p + 2 <= myargc - 1) then
          startmap = iachar(myargv(p + 2)(1:1)) - iachar('0')
        else
          startmap = 1
        end if
      end if
      autostart_l = .true.
    end if
    p = M_CheckParmWithArgs('-record', 1)
    if (p > 0) then
      call G_RecordDemo(trim(myargv(p + 1)))
      autostart_l = .true.
    end if

    ! window and sound
    use_window = .not. headless
    if (use_window) then
      call I_InitGraphics('Stealth Fortran Doom')
      if (.not. sdl_available) then
        write(*, '(a)') 'no window: running without one'
        use_window = .false.
        headless = .true.
        if (.not. allocated(shottics)) nodrawers = .true.
      end if
    end if
    if (use_window .and. .not. no_sound) call I_InitSound()

    ! 5. what to begin with
    if (playdemo_opt .or. timingdemo) then
      singledemo = .true.
      call G_DeferedPlayDemo(trim(dname))
    else
      p = M_CheckParmWithArgs('-loadgame', 1)
      if (p > 0) then
        call G_LoadGame(atoi(myargv(p + 1)))
      else if (autostart_l .or. netgame) then
        call G_InitNew(startskill, startepisode, startmap)
      else
        call D_StartTitle()
      end if
    end if
    if (demorecording) call G_BeginRecording()
    call D_DoomLoop()
  end subroutine

  ! ===================== main loop =====================
  subroutine D_DoomLoop()
    logical :: fast
    fast = timingdemo .or. headless
    gametime = clock_tics()
    ! the first group of tics runs before anything is drawn
    if (fast) then
      call single_tic()
    else
      call TryRunTics()
    end if
    do
      if (fast) then
        call single_tic()
      else
        call TryRunTics()
      end if
      call S_UpdateSounds()
      if (use_window .and. .not. no_sound) call I_UpdateSound()
      call D_Display()
    end do
  end subroutine

  integer function clock_tics()
    if (use_window) then
      clock_tics = I_GetTime() / ticdup
    else
      clock_tics = G_GetTime() / ticdup
    end if
  end function

  subroutine make_command()
    call post_script_events(maketic)
    if (use_window) call I_StartTic()
    call D_ProcessEvents()
    call M_Ticker()
    call G_BuildTiccmd(netcmds(consoleplayer, mod(maketic, BACKUPTICS)), maketic)
    maketic = maketic + 1
  end subroutine

  subroutine NetUpdate()
    integer :: nowtime, newtics, i
    nowtime = clock_tics()
    newtics = nowtime - gametime
    gametime = nowtime
    do i = 1, newtics
      if (maketic - gametic / ticdup > 2) then
        if (use_window) call I_StartTic()
        call D_ProcessEvents()
        cycle
      end if
      call make_command()
    end do
  end subroutine

  subroutine TryRunTics()
    integer :: counts, k, d
    do
      call NetUpdate()
      if (maketic > gametic / ticdup) exit
      call check_quit()
      call I_Sleep(1)
    end do
    counts = maketic - gametic / ticdup
    do k = 1, counts
      do d = 1, ticdup
        call run_tic()
      end do
      call NetUpdate()
    end do
  end subroutine

  subroutine single_tic()
    call make_command()
    call run_tic()
  end subroutine

  subroutine run_tic()
    integer :: k
    if (savetic >= 0 .and. gametic == savetic) then
      savegameslot = savetic_slot
      savedescription = 'TEST SAVE'
      ! the save button goes into the command of this tic
      netcmds(consoleplayer, mod(gametic / ticdup, BACKUPTICS))%buttons = &
           ior(BT_SPECIAL, ior(BTS_SAVEGAME, ishft(savetic_slot, BTS_SAVESHIFT)))
    end if
    if (allocated(exittics)) then
      do k = 1, size(exittics)
        if (exittics(k) == gametic .and. gamestate == GS_LEVEL) then
          secretexit = .false.
          gameaction = GA_COMPLETED
        end if
      end do
    end if
    call G_Ticker()
    gametic = gametic + 1
    if (allocated(hashtics)) then
      do k = 1, size(hashtics)
        if (hashtics(k) == gametic) write(*, '(a,i0,a,i0,a,z8.8)') 'statehash gametic ', gametic, &
             ' leveltime ', leveltime, ' hash ', G_StateHash(.true.)
      end do
    end if
    call check_quit()
  end subroutine

  subroutine check_quit()
    if (use_window) then
      if (i_quit_requested) quit_requested = .true.
    end if
    if (maxgametics >= 0 .and. gametic >= maxgametics) then
      if (statehash_opt) write(*, '(a,i0,a,i0,a,z8.8)') 'statehash gametic ', gametic, ' leveltime ', leveltime, &
           ' hash ', G_StateHash(.true.)
      quit_requested = .true.
    end if
    if (quit_requested) call D_Quit(.false.)
  end subroutine

  ! ===================== pictures =====================
  subroutine D_Display()
    logical :: dowipe, done
    integer :: wipestart, nowtime, tics
    if (nodrawers) return
    call UI_Display(dowipe)
    if (dowipe) then
      if (use_window) then
        wipestart = I_GetTime() - 1
        do
          do
            nowtime = I_GetTime()
            tics = nowtime - wipestart
            if (tics > 0) exit
            call I_Sleep(1)
          end do
          wipestart = nowtime
          call UI_MeltStep(tics, done)
          call I_FinishUpdate()
          if (done) exit
        end do
      else
        do
          call UI_MeltStep(1, done)
          if (done) exit
        end do
      end if
    else if (use_window) then
      call I_FinishUpdate()
    end if
    call take_shots()
  end subroutine

  subroutine take_shots()
    character(len=600) :: f
    if (.not. allocated(shottics)) return
    do while (nextshot <= size(shottics))
      if (gametic < shottics(nextshot)) exit
      write(f, '(a,a,i6.6,a)') trim(shotdir), '/shot_', shottics(nextshot), '.ppm'
      call I_WritePPM(trim(f))
      nextshot = nextshot + 1
    end do
  end subroutine

  ! ===================== scripted input =====================
  subroutine load_script(fname)
    character(len=*), intent(in) :: fname
    integer :: u, ios, t, k, d2, d3, n
    character(len=256) :: line, ty, ky
    open(newunit=u, file=trim(fname), status='old', action='read', iostat=ios)
    if (ios /= 0) call I_Error('cannot read script ' // trim(fname))
    allocate(sc_tic(4096), sc_type(4096), sc_d1(4096), sc_d2(4096), sc_d3(4096))
    sc_n = 0
    do
      read(u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      line = adjustl(line)
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      d2 = 0; d3 = 0
      read(line, *, iostat=ios) t, ty, ky, d2, d3
      if (ios /= 0) then
        d2 = 0; d3 = 0
        read(line, *, iostat=ios) t, ty, ky
        if (ios /= 0) cycle
      end if
      k = key_code(ky)
      n = sc_n
      select case (lower(trim(ty)))
      case ('down')
        call add(t, EV_KEYDOWN, k, 0, 0)
      case ('up')
        call add(t, EV_KEYUP, k, 0, 0)
      case ('press')
        call add(t, EV_KEYDOWN, k, 0, 0)
        call add(t + 1, EV_KEYUP, k, 0, 0)
      case ('mouse')
        call add(t, EV_MOUSE, atoi(ky), d2, d3)
      end select
    end do
    close(u)
  end subroutine

    subroutine add(t, ty, d1, d2, d3)
      integer, intent(in) :: t, ty, d1, d2, d3
      if (sc_n >= size(sc_tic)) return
      sc_n = sc_n + 1
      sc_tic(sc_n) = t; sc_type(sc_n) = ty; sc_d1(sc_n) = d1; sc_d2(sc_n) = d2; sc_d3(sc_n) = d3
    end subroutine

  integer function key_code(s)
    character(len=*), intent(in) :: s
    character(len=len(s)) :: l
    l = lower(s)
    key_code = 0
    select case (trim(l))
    case ('up'); key_code = KEY_UPARROW
    case ('down'); key_code = KEY_DOWNARROW
    case ('left'); key_code = KEY_LEFTARROW
    case ('right'); key_code = KEY_RIGHTARROW
    case ('ctrl', 'fire'); key_code = KEY_RCTRL
    case ('alt'); key_code = KEY_RALT
    case ('shift'); key_code = KEY_RSHIFT
    case ('space', 'use'); key_code = 32
    case ('esc', 'escape'); key_code = KEY_ESCAPE
    case ('enter'); key_code = KEY_ENTER
    case ('tab'); key_code = KEY_TAB
    case ('backspace'); key_code = KEY_BACKSPACE
    case ('pause'); key_code = KEY_PAUSE
    case ('minus'); key_code = KEY_MINUS
    case ('equals'); key_code = KEY_EQUALS
    case ('f1'); key_code = KEY_F1
    case ('f2'); key_code = KEY_F2
    case ('f3'); key_code = KEY_F3
    case ('f4'); key_code = KEY_F4
    case ('f5'); key_code = KEY_F5
    case ('f6'); key_code = KEY_F6
    case ('f7'); key_code = KEY_F7
    case ('f8'); key_code = KEY_F8
    case ('f9'); key_code = KEY_F9
    case ('f10'); key_code = KEY_F10
    case ('f11'); key_code = KEY_F11
    case ('f12'); key_code = KEY_F12
    case default
      if (l(1:1) == '#') then
        key_code = atoi(l(2:))
      else
        key_code = iachar(l(1:1))
      end if
    end select
  end function

  subroutine post_script_events(tic)
    integer, intent(in) :: tic
    integer :: i
    do i = 1, sc_n
      if (sc_tic(i) == tic) call D_PostEvent(event_t(sc_type(i), sc_d1(i), sc_d2(i), sc_d3(i)))
    end do
  end subroutine

  ! ===================== leaving =====================
  subroutine quit_handler()
    integer :: l, r, c, ch
    character(len=80) :: row
    if (use_window) then
      if (.not. no_sound) call I_ShutdownSound()
      call I_ShutdownGraphics()
      ! the text screen ENDOOM, as plain text
      l = W_CheckNumForName('ENDOOM')
      if (l >= 0) then
        if (lumpsize(l) >= 4000) then
          do r = 0, 24
            do c = 0, 79
              ch = rd8(lumppos(l) + (r * 80 + c) * 2)
              if (ch >= 176 .and. ch <= 223) ch = 35
              if (ch < 32 .or. ch > 126) ch = 32
              row(c+1:c+1) = achar(ch)
            end do
            write(*, '(a)') trim(row)
          end do
        end if
      end if
    end if
  end subroutine

  subroutine fatal_handler()
    call G_FatalHook()
    if (use_window) call I_ShutdownGraphics()
  end subroutine
end module d_main_mod

program d_main
  use d_main_mod
  implicit none
  call D_DoomMain()
end program d_main

