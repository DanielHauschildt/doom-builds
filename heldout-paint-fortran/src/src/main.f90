! DOOM, variant Paint. The program: in a window, or with pictures and sounds written to files (chapter 14 §5).
program doom
  use m_start
  use m_pic
  use m_sdl
  use m_cfg
  implicit none
  integer :: i, maxtics, dumptic, vu, au, nfd, fdtic(64), rgb(3, 0:255), audioframes = 0
  character(len=512) :: fdfile(64)
  character(len=:), allocatable :: hfile, dfile, cfgfile
  integer(int8), allocatable :: frame(:)
  logical :: headless
  type event_t                                             ! input from a file, for tests
    integer :: tic, what, a, b, c
  end type event_t
  type(event_t), allocatable :: script(:)
  integer :: nscript = 0, spos = 1
  call startup()
  maxtics = -1; i = parmv('-maxtics', 1); if (i > 0) maxtics = atoi(trim(args(i+1)))
  hfile = ''; i = parmv('-statehash', 1)
  if (i > 0) then; hfile = trim(args(i+1)); open (newunit=hunit, file=hfile, status='replace', action='write'); end if
  dumptic = -1; i = parmv('-statedump', 1); if (i > 0) dumptic = atoi(trim(args(i+1)))
  if (hfile == '') hfile = 'state'
  nfd = 0
  do i = 1, nargs - 2
    if (args(i) == '-framedump' .and. nfd < 64) then; nfd = nfd + 1; fdtic(nfd) = atoi(trim(args(i+1))); fdfile(nfd) = args(i+2); end if
  end do
  vu = 0; i = parmv('-videoout', 1)
  if (i > 0) open (newunit=vu, file=trim(args(i+1)), access='stream', form='unformatted', status='replace', action='write')
  au = 0; i = parmv('-audioout', 1)
  if (i > 0) then; open (newunit=au, file=trim(args(i+1)), access='stream', form='unformatted', status='replace', action='write'); call wav_head(); mixing = .true.; end if
  i = parmv('-inputscript', 1); if (i > 0) call read_script(trim(args(i+1)))
  headless = nodraw .or. hunit /= 0 .or. nfd > 0 .or. vu /= 0 .or. au /= 0 .or. dumptic >= 0 .or. parm('-headless') > 0
  if (headless) then; call run_headless(); else; call run_window(); end if
  if (hunit /= 0) close (hunit)
  if (vu /= 0) close (vu)
  if (au /= 0) then; call wav_head(); close (au); end if
contains
  subroutine run_headless()
    logical :: withinput
    withinput = nscript > 0 .or. demorec
    do
      if (maxtics >= 0 .and. gametic >= maxtics) exit
      if (withinput) then; call feed_script(); call menu_tick(); call make_cmd(); if (quitting) exit; end if
      call run_tic(); if (ended) exit
      call after_tic()
      if (.not. nodraw .and. gametic > 0) then
        call updsounds(); call draw_picture()
        if (au /= 0) call audio_tic()
        if (gstate == GS_LEVEL .or. nscript > 0) then
          do i = 1, nfd; if (fdtic(i) == gametic) call dump_frame(trim(fdfile(i))); end do
          if (vu /= 0) call video_frame()
        end if
      end if
      gametic = gametic + 1
    end do
    if (demorec) call stop_record()
  end subroutine run_headless
  subroutine after_tic()
    if (gstate /= GS_LEVEL) return
    dfile = ''; if (gametic == dumptic) dfile = hfile//'.'//itoa(gametic)//'.json'
    if (hunit /= 0 .or. dfile /= '') call write_hash(dfile)
  end subroutine after_tic
  ! ------------------------------------------------------------------ the window
  subroutine run_window()
    integer :: t0, now, made, n, sc1, k, frames, tstart, wst
    logical :: sound, timed, grab, shown
    integer(int16) :: mp(0:639, 0:399)
    cfgfile = pref_path()//'default.cfg'; if (savedir == '') savedir = pref_path()
    i = parmv('-config', 1); if (i > 0) cfgfile = trim(args(i+1))
    call read_settings(cfgfile); sizechanged = .true.
    i = parmv('-screenblocks', 1); if (i > 0) screenblocks = max(3, min(11, atoi(trim(args(i+1)))))
    i = parmv('-detail', 1); if (i > 0) detail = max(0, min(1, atoi(trim(args(i+1)))))
    sc1 = 3; i = parmv('-scale', 1); if (i > 0) sc1 = max(1, min(12, atoi(trim(args(i+1)))))
    if (.not. win_open(parm('-fullscreen') > 0, sc1)) call fatal('cannot open a window (SDL2)')
    if (parm('-nomouse') > 0) usemouse = 0
    sound = .false.; if (parm('-nosound') == 0 .and. parm('-nosfx') == 0) sound = snd_open()
    mixing = sound
    timed = timingdemo; t0 = win_millis(); made = 0; frames = 0; tstart = -1; shown = .false.; wst = 0
    do
      now = int((win_millis() - t0)*35_int64/1000)
      if (melting) then                                    ! no tics, no input
        n = max(1, now - made); made = now
        grab = .false.; do k = 1, n; if (melt_step()) grab = .true.; end do
        if (grab .and. .not. timed) then
          call melt_picture(mp); call colors(usegamma, rgb); call win_show(mp, ow, oh, rgb)
          if (sound) call feed_sound(n)
          do while (int((win_millis() - t0)*35_int64/1000) == made); call win_wait(2); end do
          cycle
        end if
        melting = .false.; call colors(usegamma, rgb); call win_show(out, ow, oh, rgb); cycle
      end if
      call input(); if (quitting) exit
      if (timed) then
        call menu_tick(); call make_cmd(); n = 1
      else
        n = min(3, now - made); made = now
        if (n <= 0) then; call win_wait(2); cycle; end if
        do k = 1, n; call feed_script(); call menu_tick(); if (cmdmade - cmdused <= 2) call make_cmd(); end do
      end if
      do while (cmdused < cmdmade)
        call run_tic(); if (ended .or. quitting) exit
        call after_tic()
        if (tstart < 0 .and. gstate == GS_LEVEL) tstart = win_millis()
        gametic = gametic + 1
      end do
      if (ended .or. quitting) exit
      if (maxtics >= 0 .and. gametic >= maxtics) exit
      gametic = gametic - 1; call updsounds()              ! the picture belongs to the tic before
      call draw_picture(); gametic = gametic + 1; frames = frames + 1
      call win_grab(usemouse /= 0 .and. gstate == GS_LEVEL .and. .not. demoplay .and. .not. menu_shown() .and. .not. paused)
      if (.not. melting) then; call colors(usegamma, rgb); call win_show(out, ow, oh, rgb); end if
      if (sound) call feed_sound(n)
    end do
    now = win_millis()
    call win_close()
    if (demorec) call stop_record()
    call write_settings(cfgfile)
    if (timed) print '(a,i0,a,i0,a,f0.1,a)', 'timed ', gametic, ' gametics in ', int((now - tstart)*35_int64/1000), ' realtics (', frames*1000.0/max(1, now - tstart), ' pictures per second)'
  end subroutine run_window
    subroutine feed_sound(tics)
      integer, intent(in) :: tics
      integer :: w, k
      integer(int16) :: buf(2, 2048)
      w = snd_waiting(); k = 315*tics
      if (w < 315) k = k + 315                             ! keep a little in store
      if (w > 1600) return
      k = min(k, 2048); call mix(buf, k); call snd_queue(buf, k)
    end subroutine feed_sound
    subroutine input()
      integer :: e, a, b, c, dx, dy, bt
      logical :: moved
      dx = 0; dy = 0; moved = .false.; bt = 0
      do
        e = win_poll(a, b, c); if (e == EV_NONE) exit
        select case (e)
        case (EV_QUIT); quitting = .true.; return
        case (EV_KEYDOWN); call key_event(a, .true., b /= 0)
        case (EV_KEYUP); call key_event(a, .false., .false.)
        case (EV_MOUSE)
          if (moved .and. a /= bt) then; call mouse_event(bt, dx, dy); dx = 0; dy = 0; end if
          moved = .true.; bt = a; dx = dx + b; dy = dy + c
        case (EV_WHEEL); if (a > 0) nextweap = -1; if (a < 0) nextweap = 1
        case (EV_FOCUS); if (a == 0) call releaseall()
        end select
      end do
      if (moved) call mouse_event(bt, dx, dy)
    end subroutine input
  ! ------------------------------------------------------------------ input from a file: "<tic> key <number> <1 or 0>" or "<tic> mouse <buttons> <right> <up>"
  subroutine read_script(f)
    character(len=*), intent(in) :: f
    integer :: u, ios, t, a, b, c
    character(len=200) :: l
    character(len=10) :: w
    allocate (script(20000))
    open (newunit=u, file=f, status='old', action='read', iostat=ios); if (ios /= 0) call fatal('cannot read '//f)
    do
      read (u, '(a)', iostat=ios) l; if (ios /= 0 .or. nscript == size(script)) exit
      a = 0; b = 0; c = 0
      read (l, *, iostat=ios) t, w; if (ios /= 0) cycle
      if (w == 'key') then; read (l, *) t, w, a, b; nscript = nscript + 1; script(nscript) = event_t(t, 1, a, b, 0)
      else if (w == 'mouse') then; read (l, *) t, w, a, b, c; nscript = nscript + 1; script(nscript) = event_t(t, 2, a, b, c); end if
    end do
    close (u)
  end subroutine read_script
  subroutine feed_script()
    do while (spos <= nscript)
      associate (e => script(spos))
        if (e%tic > gametic) exit
        if (e%what == 1) then; call key_event(e%a, e%b /= 0, .false.); else; call mouse_event(e%a, e%b, e%c); end if
      end associate
      spos = spos + 1
    end do
  end subroutine feed_script
  ! ------------------------------------------------------------------ files
  subroutine dump_frame(f)
    character(len=*), intent(in) :: f
    integer :: u
    call colors(0, rgb)
    open (newunit=u, file=f, access='stream', form='unformatted', status='replace', action='write')
    write (u) int(out(0:ow-1, 0:oh-1), int8), int(rgb, int8)
    close (u)
  end subroutine dump_frame
  subroutine video_frame()
    integer :: x, y, k, c
    call colors(0, rgb)
    if (.not. allocated(frame)) allocate (frame(3*640*400))
    k = 0
    do y = 0, oh-1; do x = 0, ow-1
      c = out(x, y)
      frame(k+1) = int(rgb(1, c), int8); frame(k+2) = int(rgb(2, c), int8); frame(k+3) = int(rgb(3, c), int8); k = k + 3
    end do; end do
    write (vu) frame(1:k)
  end subroutine video_frame
  subroutine audio_tic()                                   ! 315 pairs of samples go with each picture that is written
    integer(int16) :: b(2, 315)
    call mix(b, 315)
    if (gstate == GS_LEVEL .or. nscript > 0) then; write (au) b; audioframes = audioframes + 315; end if
  end subroutine audio_tic
  subroutine wav_head()
    integer :: n
    n = audioframes*4
    write (au, pos=1) 'RIFF', n + 36, 'WAVE', 'fmt ', 16, 1_int16, 2_int16, 11025, 44100, 4_int16, 16_int16, 'data', n
  end subroutine wav_head
end program doom
