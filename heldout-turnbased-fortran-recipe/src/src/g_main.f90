! Chapter 01 sec. 1 (startup, command line), sec. 3.5/3.6 (keeping time), sec. 7.1 (quitting); the picture (10 sec. 0.4,
! 09 sec. 13/14); the main loop with the SDL window (m_sys) and sound (m_sound).
submodule (m_game) g_main
  use m_ui
  use m_play
  use m_sound
  use m_render
  use m_wad
  use m_video
  use m_argv
  use m_sys
  implicit none

  integer(int32) :: lasttime = -1
  logical :: singletics = .false.
  character(len=:), allocatable :: framedir
  integer(int32) :: framestep = 1, framecount = 0, quittic = -1, exittic = -1

contains

  module procedure g_time_ms
    ms = i_get_time_ms()
  end procedure g_time_ms

  module procedure g_quit
    if (g_quitting) return
    g_quitting = .true.
    call g_finishrecording()
    if (.not. (demoplayback .or. timingdemo)) call g_save_settings()
    call s_shutdown()
    call i_quit()
    if (status == 0 .and. .not. (demoplayback .or. timingdemo .or. demorecording .or. nodrawers .or. i_is_headless())) &
      call print_endoom()
    if (status == 0) then
      stop
    else
      error stop 1
    end if
  end procedure g_quit

  !> 01 sec. 7.1: the text screen ENDOOM, printed to the terminal (characters only, DOS graphics as blanks)
  subroutine print_endoom()
    integer(int32) :: l, r, c, ch
    integer(int8), pointer :: p(:)
    character(len=80) :: row
    l = w_checknumforname('ENDOOM')
    if (l < 0) return
    if (w_lumplength(l) < 4000) return
    p => w_lump(l)
    do r = 0, 24
      do c = 0, 79
        ch = iand(int(p(2 * (r * 80 + c)), int32), 255)
        if (ch < 32 .or. ch > 126) ch = 32
        row(c+1:c+1) = achar(ch)
      end do
      write (*, '(a)') trim(row)
    end do
  end subroutine print_endoom

  subroutine fatal_cleanup()
    call g_finishrecording()
    call i_quit()
  end subroutine fatal_cleanup

  !> first character of an option's value as a digit
  integer(int32) function firstdigit(w)
    character(len=*), intent(in) :: w
    firstdigit = 0
    if (len(w) > 0) firstdigit = iachar(w(1:1)) - 48
  end function firstdigit

  integer(int32) function atoi(w)
    character(len=*), intent(in) :: w
    integer :: ios, i
    atoi = 0
    i = verify(w, '-0123456789')
    if (i == 1) return
    if (i == 0) i = len(w) + 1
    if (i > 1) read (w(1:i-1), *, iostat=ios) atoi
    if (ios /= 0) atoi = 0
  end function atoi

  !> -playdemo / -timedemo name: the file name.lmp as a lump if it exists, else a lump name (12 sec. 3.1)
  function demo_lumpname(name) result(lname)
    character(len=*), intent(in) :: name
    character(len=:), allocatable :: lname, fn
    integer :: k
    logical :: ex, ok
    fn = name
    if (len(fn) < 4) then
      fn = fn // '.lmp'
    else if (upper(fn(len(fn)-3:)) /= '.LMP') then
      fn = fn // '.lmp'
    end if
    inquire (file=fn, exist=ex)
    if (ex) then
      ok = w_addfile(fn)
      k = index(fn, '/', back=.true.)
      lname = fn(k+1:len(fn)-4)
    else
      lname = name
    end if
  end function demo_lumpname

  module procedure d_doommain
    integer(int32) :: p, sc
    character(len=:), allocatable :: w
    character(len=256) :: ev
    integer :: n
    logical :: ok

    fatal_hook => fatal_cleanup
    call get_environment_variable('FORTDOOM_NOVARIANT', ev, length=n)
    if (n > 0 .and. ev(1:1) /= '0') tb_enabled = .false.
    call get_environment_variable('FORTDOOM_TBDEBUG', ev, length=n)
    if (n > 0 .and. ev(1:1) /= '0') tb_debug = iachar(ev(1:1)) - 48
    call get_environment_variable('FORTDOOM_FRAMEDIR', ev, length=n)
    if (n > 0) framedir = trim(ev)
    call get_environment_variable('FORTDOOM_FRAMESTEP', ev, length=n)
    if (n > 0) framestep = max(1, atoi(trim(ev)))
    call get_environment_variable('FORTDOOM_QUITTIC', ev, length=n)
    if (n > 0) quittic = atoi(trim(ev))
    call get_environment_variable('FORTDOOM_EXITTIC', ev, length=n)
    if (n > 0) exittic = atoi(trim(ev))

    ! options (01 sec. 1.2)
    respawnparm = m_checkparm('-respawn') > 0
    fastparm = m_checkparm('-fast') > 0
    nomonsters = m_checkparm('-nomonsters') > 0
    devparm = m_checkparm('-devparm') > 0
    nodrawers = m_checkparm('-nodraw') > 0
    shorttics = m_checkparm('-shorttics') > 0
    solonet = m_checkparm('-solo-net') > 0
    if (solonet) netgame = .true.
    if (m_checkparm('-deathmatch') > 0) deathmatch = 1
    if (m_checkparm('-altdeath') > 0) deathmatch = 2
    p = m_checkparm('-turbo')
    if (p > 0) then
      sc = 200
      if (p < myargc - 1) sc = atoi(myargv(p + 1))
      sc = max(10, min(400, sc))
      turbo_scale = sc
      forwardmove = forwardmove * sc / 100
      sidemove = sidemove * sc / 100
    end if
    p = m_checkparm('-dup')
    if (p > 0 .and. p < myargc - 1) then
      ticdup = atoi(myargv(p + 1))
      if (ticdup < 1) call i_error('-dup < 1')
    end if
    p = m_checkparm('-timer')
    if (p > 0 .and. p < myargc - 1 .and. deathmatch /= 0) timelimit = atoi(myargv(p + 1))
    if (m_checkparm('-avg') > 0 .and. deathmatch /= 0) timelimit = 20
    p = m_checkparm('-skill')
    if (p > 0 .and. p < myargc - 1) then
      startskill = firstdigit(myargv(p + 1)) - 1
      autostart = .true.
    end if
    p = m_checkparm('-episode')
    if (p > 0 .and. p < myargc - 1) then
      startepisode = firstdigit(myargv(p + 1))
      startmap = 1
      autostart = .true.
    end if
    p = m_checkparm('-warp')
    if (p > 0 .and. p < myargc - 1) then
      if (gamemode == GM_COMMERCIAL) then
        startmap = atoi(myargv(p + 1))
      else
        startepisode = firstdigit(myargv(p + 1))
        startmap = 1
        if (p + 2 < myargc) startmap = firstdigit(myargv(p + 2))
      end if
      autostart = .true.
    end if
    p = m_checkparm('-maxdemo')
    if (p > 0 .and. p < myargc - 1) maxdemo_kb = atoi(myargv(p + 1))
    w = m_arg_after('-savedir')
    if (len(w) > 0) then
      if (w(len(w):len(w)) /= '/') w = w // '/'
      savedir = w
    end if
    if (m_checkparm('-left') > 0) viewangleoffset = ANG90
    if (m_checkparm('-right') > 0) viewangleoffset = ANG270
    if (gamemode == GM_COMMERCIAL .and. w_checknumforname('MAP01') < 0) input_ignored = .true.

    call r_init()
    call ui_init()
    call s_init()
    playeringame(0) = .true.
    consoleplayer = 0
    displayplayer = 0

    ! 01 sec. 1.1 step 5
    p = m_checkparm('-record')
    if (p > 0 .and. p < myargc - 1) then
      call g_recorddemo(myargv(p + 1))
      autostart = .true.
    end if
    p = m_checkparm('-playdemo')
    if (p > 0 .and. p < myargc - 1) then
      singledemo = .true.
      call g_deferedplaydemo(demo_lumpname(myargv(p + 1)))
    else
      p = m_checkparm('-timedemo')
      if (p > 0 .and. p < myargc - 1) then
        singletics = .true.
        call g_timedemo(demo_lumpname(myargv(p + 1)))
      else
        p = m_checkparm('-loadgame')
        if (p > 0 .and. p < myargc - 1) then
          loadgameslot = firstdigit(myargv(p + 1))
          gameaction = GA_LOADGAME
        else if (autostart .or. netgame) then
          call g_initnew(startskill, startepisode, startmap)
        else
          call d_starttitle()
        end if
      end if
    end if
    if (demorecording) call g_beginrecording()

    ! window and scripted input
    if (i_is_headless()) singletics = .true.
    call get_environment_variable('FORTDOOM_SCRIPT', ev, length=n)
    if (n > 0) then
      call i_load_script(trim(ev), ok)
      singletics = .true.
    end if
    call get_environment_variable('FORTDOOM_REALTIME', ev, length=n)
    if (n > 0 .and. .not. timingdemo) singletics = .false.
    if (.not. nodrawers .and. .not. i_is_headless()) call i_init_graphics()
    call i_set_window_title('Fortdoom')

    call d_doomloop()
  end procedure d_doommain

  ! ====================================================================== the loop (01 sec. 3.5/3.6)
  subroutine process_events()
    type(event_t) :: ev
    call i_set_script_tic(gametic)
    call i_start_tic()
    ui_gettime = i_get_time_tics()
    if (i_quit_requested()) then
      call i_request_quit_clear()
    end if
    do while (i_pop_event(ev))
      if (input_ignored) cycle
      if (m_responder(ev)) cycle
      if (g_responder(ev)) cycle
    end do
  end subroutine process_events

  subroutine i_request_quit_clear()
    ! closing the window acts like the quit item of the menu (10 sec. 4.5)
    logical, save :: done = .false.
    if (.not. done) call m_quitrequest()
    done = .true.
  end subroutine i_request_quit_clear

  subroutine make_one_cmd()
    call g_buildticcmd(localcmds(mod(maketic, BACKUPTICS)))
    maketic = maketic + 1
  end subroutine make_one_cmd

  !> new time steps: reports, menu animation, one command each (01 sec. 3.5)
  subroutine netupdate()
    integer(int32) :: nowtime, newtics, i
    nowtime = i_get_time_tics() / ticdup
    if (lasttime < 0) lasttime = nowtime - 1
    newtics = nowtime - lasttime
    lasttime = nowtime
    do i = 1, newtics
      call process_events()
      if (maketic - gametic / ticdup > 2) cycle
      call m_ticker()
      call make_one_cmd()
    end do
  end subroutine netupdate

  subroutine try_run_tics()
    integer(int32) :: avail, i, j
    call netupdate()
    do
      avail = maketic - gametic / ticdup
      if (avail > 0) exit
      call check_quit()
      call s_mix_and_queue()
      call i_sleep_ms(1)
      call netupdate()
    end do
    do i = 1, avail
      do j = 1, ticdup
        call g_ticker()
        call check_quit()
      end do
    end do
  end subroutine try_run_tics

  subroutine check_quit()
    if (ui_quit_requested) then
      if (ui_quit_delay_ms > 0) then
        call wait_ms(ui_quit_delay_ms)
      end if
      call g_quit(0)
    end if
  end subroutine check_quit

  subroutine wait_ms(ms)
    integer(int32), intent(in) :: ms
    integer(int64) :: t0
    t0 = i_get_time_ms()
    do while (i_get_time_ms() - t0 < ms)
      call s_mix_and_queue()
      call i_sleep_ms(5)
    end do
  end subroutine wait_ms

  subroutine d_doomloop()
    ! one group of tics runs before the repeated part, nothing is drawn after it
    call one_round()
    do
      call one_round()
      call s_updatesounds(players(consoleplayer)%mo)
      call d_display()
      call s_mix_and_queue()
    end do
  end subroutine d_doomloop

  subroutine one_round()
    if (ui_title_requested) then
      ui_title_requested = .false.
      call d_starttitle()
    end if
    if (quittic >= 0 .and. gametic >= quittic) call g_quit(0)
    if (gametic == exittic .and. gamestate == GS_LEVEL) gameaction = GA_COMPLETED   ! developer test: level exit
    if (singletics) then
      call process_events()
      if (mod(gametic, ticdup) == 0) then
        call m_ticker()
        call make_one_cmd()
      end if
      call g_ticker()
      call check_quit()
      if (i_script_done() .and. .not. demoplayback .and. .not. timingdemo) then
        ! a finished script ends the program (testing)
        call g_quit(0)
      end if
    else
      call try_run_tics()
    end if
  end subroutine one_round

  ! ====================================================================== the picture (10 sec. 0.4)
  subroutine d_display()
    logical :: wipe, redrawsbar
    integer(int32) :: y, nowtime, tics, wipestart
    logical :: done
    if (nodrawers) return
    redrawsbar = .false.
    ! 1. view size
    if (ui_setsizeneeded) then
      call r_setviewsize(screenblocks, detaillevel)
      ui_setsizeneeded = .false.
    end if
    if (setsizeneeded) then
      call r_executesetviewsize()
      g_oldgamestate = -1
      borderdrawcount = 3
    end if
    ! 2. melt?
    if (ui_wantmelt) then
      wipegamestate = -1
      ui_wantmelt = .false.
    end if
    if (gamestate /= wipegamestate) then
      wipe = .true.
      call wipe_start_screen()
    else
      wipe = .false.
    end if
    ! 3. border behind texts
    if (gamestate == GS_LEVEL .and. gametic /= 0) call hu_erase()
    ! 4. the screen
    select case (gamestate)
    case (GS_LEVEL)
      if (gametic /= 0) then
        if (automapactive) call am_drawer()
        if (wipe .or. (r_viewheight /= 200 .and. .false.)) redrawsbar = .true.
        if (inhelpscreensstate .and. .not. mn_inhelpscreens) redrawsbar = .true.
        call st_drawer(redrawsbar)
      end if
    case (GS_INTERMISSION)
      call wi_drawer()
    case (GS_FINALE)
      call f_drawer()
    case (GS_DEMOSCREEN)
      call d_pagedrawer()
    end select
    if (gamestate == GS_LEVEL .and. .not. automapactive .and. gametic /= 0) call render_view()
    if (gamestate == GS_LEVEL .and. gametic /= 0) call hu_drawer()
    ! 5. palette 0 for a new screen that isn't a level
    if (gamestate /= g_oldgamestate .and. gamestate /= GS_LEVEL) call i_set_palette(0)
    ! 6. view border
    if (gamestate == GS_LEVEL .and. g_oldgamestate /= GS_LEVEL) then
      viewactivestate = .false.
      call r_fillbackscreen()
    end if
    if (gamestate == GS_LEVEL .and. .not. automapactive .and. r_scaledviewwidth /= 320) then
      if (menuactive .or. menuactivestate .or. .not. viewactivestate .or. am_hidesview) borderdrawcount = 3
      if (borderdrawcount > 0) then
        call r_drawviewborder()
        borderdrawcount = borderdrawcount - 1
      end if
    end if
    menuactivestate = menuactive
    viewactivestate = viewactive
    inhelpscreensstate = mn_inhelpscreens
    g_oldgamestate = gamestate
    wipegamestate = gamestate
    ! 7. pause
    if (paused) call ui_drawpause()
    ! 8. menu
    call m_drawer()
    if (.not. wipe) then
      call show()
      return
    end if
    ! the melt: no tics run
    call wipe_end_screen()
    wipestart = i_get_time_tics() - 1
    do
      do
        nowtime = i_get_time_tics()
        tics = nowtime - wipestart
        if (tics > 0 .or. singletics) exit
        call s_mix_and_queue()
        call i_sleep_ms(1)
      end do
      if (singletics) tics = max(tics, 1)
      wipestart = nowtime
      done = wipe_do_melt(tics)
      call i_start_tic()
      call m_drawer()
      call show()
      call s_mix_and_queue()
      if (done) exit
    end do
    lasttime = -1
  end subroutine d_display

  !> the 3D view. VARIANT: until the first running tic of a level the eye height is still the mark of 01 sec. 4.2
  !> (raw 0/1, below the floor); for the picture only, the eye is put at the normal height above the body.
  subroutine render_view()
    integer(int32) :: keep, mo
    mo = players(displayplayer)%mo
    if (leveltime == 0 .and. mo /= 0) then
      keep = players(displayplayer)%viewz
      players(displayplayer)%viewz = mobjs(mo)%z + VIEWHEIGHT
      call r_renderplayerview(displayplayer)
      players(displayplayer)%viewz = keep
    else
      call r_renderplayerview(displayplayer)
    end if
  end subroutine render_view

  !> blit, and in tests write the picture to FORTDOOM_FRAMEDIR every FORTDOOM_FRAMESTEP pictures
  subroutine show()
    logical :: ok
    character(len=8) :: num
    call i_finish_update()
    if (allocated(framedir)) then
      framecount = framecount + 1
      if (mod(framecount, framestep) == 0) then
        write (num, '(i6.6)') framecount
        call v_write_ppm(framedir // '/f' // trim(num) // '.ppm', ok)
      end if
    end if
  end subroutine show

end submodule g_main
