! DOOM engine: start-up, command line and main loop
program doom_fortran
  use m_args
  use m_deh
  use m_play
  use m_hash
  use m_display
  use m_window
  use m_render, only: R_SelfTest
  implicit none
  character(len=512) :: iwad, s, playdemo, recname
  integer :: i, n, maxtics, dumptic, frametic, startskill, startep, startmap, u
  logical :: allframes, nodraw, autostart, haveiwad, framedone, window
  character(len=512) :: framefile

  call get_arg('-iwad', iwad, haveiwad)
  if (.not. haveiwad) then
    write(*, '(a)') 'usage: doom-fortran -iwad <file> [-playdemo <lump-or-file>] [-nodraw] [-statehash <file>]'
    write(*, '(a)') '  [-statedump <tic>] [-maxtics <n>] [-framedump <tic> <file>] [-videoout <file>] [-audioout <file.wav>]'
    write(*, '(a)') '  [-screenblocks 3..11] [-detail 0|1] [-skill n] [-warp m | -warp e m] [-file <pwad>...] [-record <name>]'
    write(*, '(a)') '  [-nomonsters] [-fast] [-respawn] [-gameversion <v>] [-nodeh] [-scale n]'
    stop 1, quiet=.true.
  end if
  call W_AddFile(trim(iwad))
  call identify_version(trim(iwad))
  call strings_init()
  if (.not. has_arg('-nodeh')) call deh_apply()
  n = arg_index('-file')
  if (n > 0) then
    modifiedgame = .true.
    do i = n+1, command_argument_count()
      call get_command_argument(i, s)
      if (s(1:1) == '-') exit
      call W_AddFile(trim(s))
    end do
  end if
  nomonsters = has_arg('-nomonsters'); respawnparm = has_arg('-respawn'); fastparm = has_arg('-fast')
  if (has_arg('-altdeath')) then
    deathmatch = merge(1, 2, gameversion <= exe_doom_1_2)
  else if (has_arg('-deathmatch')) then
    deathmatch = 1
  end if
  opt_avg = has_arg('-avg')
  opt_timer = int_arg('-timer', -1)
  startskill = int_arg('-skill', 3) - 1
  startep = int_arg('-episode', 1); startmap = 1
  autostart = has_arg('-skill') .or. has_arg('-episode')
  n = arg_index('-warp')
  if (n > 0) then
    autostart = .true.
    call get_command_argument(n+1, s); read(s, *, iostat=i) startmap
    if (gamemode /= commercial) then
      startep = startmap
      call get_command_argument(n+2, s); read(s, *, iostat=i) startmap
      if (i /= 0) startmap = 1
    end if
  end if
  nodraw = has_arg('-nodraw')
  maxtics = int_arg('-maxtics', huge(0))
  dumptic = int_arg('-statedump', -1)

  turbo = max(10, min(400, int_arg('-turbo', 100)))

  call R_InitData()
  call P_InitSwitchList()
  call P_InitPicAnims()
  playeringame(0) = .true.
  call ST_Init()

  call get_arg('-statehash', hashname, framedone)
  if (framedone) then
    open(newunit=hunit, file=trim(hashname), access='stream', form='formatted', status='replace', iostat=i)
    if (i /= 0) call I_Error("couldn't write "//trim(hashname))
  else
    hashname = 'statehash'
  end if
  frametic = -1
  n = arg_index('-framedump')
  if (n > 0) then
    frametic = int_arg('-framedump', -1)
    call get_command_argument(n+2, framefile)
  end if
  call D_InitDisplay(int_arg('-screenblocks', 9), int_arg('-detail', 0))
  if (has_arg('-selftest')) then
    call R_SelfTest()
    stop
  end if
  call M_Init()
  call get_arg('-keyscript', s, framedone)
  if (framedone) call script_open(trim(s))
  allframes = has_arg('-allframes')
  call get_arg('-videoout', s, framedone)
  if (framedone) call video_open(trim(s))
  call get_arg('-audioout', s, framedone)
  if (framedone) call wav_open(trim(s))

  call get_arg('-playdemo', playdemo, singledemo)
  if (singledemo) then
    defdemoname = playdemo
    gameaction = ga_playdemo
  end if
  window = .not. nodraw .and. .not. (singledemo .and. (videounit /= -1 .or. frametic >= 0 .or. wavunit /= -1 .or. hunit /= -1 &
    .or. dumptic >= 0)) .and. .not. has_arg('-nowindow')

  if (.not. singledemo) then
    call get_arg('-record', recname, framedone)
    if (framedone) autostart = .true.
    if (autostart) then
      call G_InitNew(startskill, startep, startmap)
      if (framedone) then
        defdemoname = recname
        call G_BeginRecording()
      end if
    else
      call D_StartTitle()
    end if
  end if

  if (window) window = window_run(max(1, int_arg('-scale', 3)), maxtics, has_arg('-fullscreen'))
  if (.not. window .and. .not. singledemo .and. maxtics == huge(0)) then
    write(*, '(a)') 'No window available; use -playdemo or -maxtics for a headless run.'
  else if (.not. window) then
    do n = 1, maxtics
      call run_tic()
      if (demo_finished .or. quit_requested) exit
      if (gamestate == GS_LEVEL) then
        if (hunit /= -1 .or. gametic == dumptic) call hash_tic(gametic == dumptic)
      end if
      if (.not. nodraw) then
        ! nothing is displayed before the second tic
        if (gametic > 0) then
          call S_UpdateSounds()
          call D_Display()
          if (gamestate == GS_LEVEL .or. allframes) then
            if (gametic == frametic) call frame_dump(trim(framefile))
            call video_frame()
          end if
        end if
        if (gametic > 0) call wav_frame(gamestate == GS_LEVEL)   ! sounds of the undisplayed first tic start with the first frame
      end if
      gametic = gametic + 1
      if (frametic >= 0 .and. gametic > frametic .and. hunit == -1 .and. videounit == -1 .and. wavunit == -1) exit
    end do
  end if
  if (demorecording) call G_CheckDemoStatus()
  if (hunit /= -1) close(hunit)
  call video_close()
  call wav_close()
contains
  subroutine identify_version(name)
    character(len=*), intent(in) :: name
    character(len=:), allocatable :: b
    character(len=32) :: gv
    logical :: given
    integer :: k, l, v
    character(len=8), parameter :: vn(0:10) = [character(len=8) :: '1.2', '1.5', '1.666', '1.7', '1.8', '1.9', 'hacx', 'ultimate', &
      'final', 'final2', 'chex']
    b = name(scan(name, '/\', back=.true.)+1:)
    select case (trim(lower(b)))
    case ('doom2.wad', 'doom2f.wad', 'freedoom2.wad', 'freedm.wad'); gamemission = gm_doom2
    case ('plutonia.wad'); gamemission = pack_plut
    case ('tnt.wad'); gamemission = pack_tnt
    case ('doom.wad', 'doom1.wad', 'freedoom1.wad'); gamemission = gm_doom
    case ('chex.wad'); gamemission = pack_chex
    case ('hacx.wad'); gamemission = pack_hacx
    case default
      gamemission = gm_none                    ! whichever map name comes first decides
      do k = 0, numlumps-1
        if (lumpname(k) == 'MAP01') gamemission = gm_doom2
        if (lumpname(k) == 'E1M1') gamemission = gm_doom
        if (gamemission /= gm_none) exit
      end do
      if (gamemission == gm_none) call I_Error('Unknown or invalid IWAD file.')
    end select
    if (gamemission == gm_doom .or. gamemission == pack_chex) then
      if (W_CheckNumForName('E4M1') > 0) then
        gamemode = retail
      else if (W_CheckNumForName('E3M1') > 0) then
        gamemode = registered
      else
        gamemode = shareware
      end if
    else
      gamemode = commercial
      call get_arg('-pack', gv, given)
      if (given) then
        select case (gv)
        case ('doom2'); gamemission = gm_doom2
        case ('tnt'); gamemission = pack_tnt
        case ('plutonia'); gamemission = pack_plut
        case default; call I_Error('Unknown mission pack name: '//trim(gv))
        end select
      end if
    end if
    call get_arg('-gameversion', gv, given)
    if (given) then
      do k = 0, 10
        if (vn(k) == gv) exit
      end do
      if (k > 10) call I_Error("Unknown game version '"//trim(gv)//"'")
      gameversion = k
    else if (gamemission == pack_chex) then
      gameversion = exe_chex
    else if (gamemission == pack_hacx) then
      gameversion = exe_hacx
    else if (gamemode == shareware .or. gamemode == registered .or. gamemission == gm_doom2) then
      gameversion = exe_doom_1_9
      do k = 1, 3
        l = W_CheckNumForName('DEMO'//achar(48+k))
        if (l <= 0) cycle
        if (lumpsize(l) < 1) cycle
        v = u8(lumppos(l))
        select case (v)
        case (0:4); gameversion = exe_doom_1_2; exit
        case (106); gameversion = exe_doom_1_666; exit
        case (107); gameversion = exe_doom_1_7; exit
        case (108); gameversion = exe_doom_1_8; exit
        case (109); gameversion = exe_doom_1_9; exit
        end select
      end do
    else if (gamemode == retail) then
      gameversion = exe_ultimate
    else
      gameversion = exe_final
    end if
    if (gameversion < exe_ultimate .and. gamemode == retail) gamemode = registered
    if (gameversion < exe_final .and. (gamemission == pack_tnt .or. gamemission == pack_plut)) gamemission = gm_doom2
  end subroutine

  function lower(a) result(r)
    character(len=*), intent(in) :: a
    character(len=len(a)) :: r
    integer :: k
    r = a
    do k = 1, len(a)
      if (a(k:k) >= 'A' .and. a(k:k) <= 'Z') r(k:k) = achar(iachar(a(k:k)) + 32)
    end do
  end function
end program
