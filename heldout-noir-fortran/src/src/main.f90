! Noir DOOM: the program. Runs the game with a window, or without one for checks (chapters 01 and 14)
program doom
  use game
  use state
  use util
  use wad
  use statehash
  use sound
  use video
  use menu
  use display
  use window
  use, intrinsic :: iso_fortran_env, only: int16, output_unit, error_unit
  implicit none

  type shot_t
    integer :: tic = 0
    character(len=:), allocatable :: what, arg
  end type
  type(shot_t), allocatable :: script(:)
  integer :: scriptpos = 1
  integer :: videounit = -1, audiounit = -1, dumptic = -1, pictures = 0, maxtics = huge(0)
  character(len=:), allocatable :: dumpname
  logical :: windowed
  integer :: p, dt

  on_fatal => win_close
  call read_args()
  call start_up()
  dt = -1
  p = check_parm1('-statedump')
  if (p > 0) dt = atoi(argv(p+1)%s)
  p = check_parm1('-statehash')
  if (p > 0) then
    call hash_open(argv(p+1)%s, dt)
  else if (dt >= 0) then
    call hash_open('', dt)
  end if
  p = check_parm1('-maxtics')
  if (p > 0) maxtics = atoi(argv(p+1)%s)
  p = check_parm1('-framedump')
  if (p > 0) then
    if (p + 2 > argc - 1) call fatal('-framedump needs a tic and a file')
    dumptic = atoi(argv(p+1)%s)
    dumpname = argv(p+2)%s
  end if
  p = check_parm1('-videoout')
  if (p > 0) call open_binary(videounit, argv(p+1)%s)
  p = check_parm1('-audioout')
  if (p > 0) then
    call open_binary(audiounit, argv(p+1)%s)
    call wav_head(0)
  end if
  allocate (script(0))
  p = check_parm1('-script')
  if (p > 0) call read_script(argv(p+1)%s)

  windowed = .not. headless .and. .not. has_parm('-nowindow')
  if (windowed) then
    if (.not. win_open()) then
      write (error_unit, '(a)') 'No window can be opened. Runs without a window: -playdemo with -statehash, -videoout or -framedump'
      stop 1
    end if
    sound_on = win_audio_waiting() >= 0
  else
    sound_on = .not. nodraw .and. (audiounit /= -1 .or. .not. headless)
  end if
  call choose_beginning()
  setsizeneeded = .true.
  if (windowed .and. .not. timingdemo) then
    call run_with_clock()
  else
    call run_without_clock()
  end if
  call end_recording()
  call hash_close()
  if (audiounit /= -1) then
    call wav_head(pictures*315)
    close (audiounit)
  end if
  if (videounit /= -1) close (videounit)
  if (windowed) call win_close()
  call write_settings()
  if (windowed .and. quit_wanted) call show_endoom()
  if (len(demo_message) > 0) write (*, '(a)') demo_message

contains

  ! ---------------------------------------------------------- every tic, as fast as possible

  subroutine run_without_clock()
    integer :: n
    logical :: melt, quit
    do n = 1, maxtics
      call run_script()
      if (windowed) then
        call handle_window(quit)
      end if
      call m_ticker()
      call make_command()
      call run_tic()
      if (finished .or. quit_wanted) exit
      if (n == 1 .or. nodraw) cycle
      call s_update()
      melt = draw_picture()
      if (windowed) then
        call show()
      end if
      if (screenshot_wanted) call screenshot()
      if (gamestate == gs_level) call write_outputs()
      call run_shots()
    end do
  end subroutine

  subroutine write_outputs()
    integer :: rgb(0:2, 0:255), i, u, ios
    character(len=1) :: buf(0:191999), pal(0:767), pix(0:63999)
    character(len=1) :: ch(0:2, 0:255)
    integer(int16) :: snd(630)
    if (videounit /= -1) then
      call shown_palette(0, rgb)
      ch = achar(rgb)
      do i = 0, 63999
        buf(3*i:3*i+2) = ch(:, scr(i))
      end do
      write (videounit, iostat=ios) buf
      if (ios /= 0) call fatal('cannot write the video')
    end if
    if (audiounit /= -1) then
      call s_mix(snd, 315, 11025)
      write (audiounit) snd
    end if
    pictures = pictures + 1
    if (dumptic >= 0 .and. gametic - 1 == dumptic) then
      call shown_palette(0, rgb)
      pal = reshape(achar(rgb), [768])
      pix = achar(scr)
      call open_binary(u, dumpname)
      write (u) pix, pal
      close (u)
    end if
  end subroutine

  subroutine open_binary(u, name)
    integer, intent(out) :: u
    character(len=*), intent(in) :: name
    integer :: ios
    open (newunit=u, file=name, access='stream', form='unformatted', status='unknown', action='write', iostat=ios)
    if (ios == 0) then
      if (is_plain(name)) then
        close (u)
        open (newunit=u, file=name, access='stream', form='unformatted', status='replace', action='write', iostat=ios)
      end if
    end if
    if (ios /= 0) call fatal('cannot write ' // name)
  end subroutine

  logical function is_plain(name)
    character(len=*), intent(in) :: name
    is_plain = .true.
    if (len(name) >= 5) is_plain = name(1:5) /= '/dev/'
  end function

  subroutine wav_head(frames)
    integer, intent(in) :: frames
    write (audiounit, pos=1) 'RIFF', 36 + 4*frames, 'WAVEfmt ', 16, 1_int16, 2_int16, 11025, 44100, 4_int16, 16_int16, 'data', 4*frames
  end subroutine

  ! ---------------------------------------------------------- 35 tics per second

  integer function steps()
    steps = int(int(win_ms(), i8)*35/1000)
  end function

  subroutine run_with_clock()
    integer :: laststep, n, i, tics, lastshown
    logical :: melt, quit, first
    laststep = steps()
    first = .true.
    lastshown = laststep
    tics = 0
    main: do
      do
        call new_steps(laststep, quit)
        if (quit) exit main
        if (pending_cmds > 0) exit
        call feed_sound()
        call win_sleep(1)
      end do
      n = pending_cmds
      do i = 1, n
        call run_tic()
        tics = tics + 1
        if (finished .or. quit_wanted .or. tics >= maxtics) exit main
      end do
      if (first) then
        first = .false.
        cycle
      end if
      call s_update()
      melt = draw_picture()
      if (melt) call play_melt()
      if (devparm) then
        i = min(20, steps() - lastshown)
        lastshown = steps()
        scr(199*320:199*320+76:4) = 0
        if (i > 0) scr(199*320:199*320+4*i-4:4) = 255
      end if
      call show()
      call feed_sound()
      if (screenshot_wanted) call screenshot()
      call run_shots()
      call win_grab(cfg_usemouse /= 0 .and. gamestate == gs_level .and. .not. menuactive .and. .not. demoplayback .and. .not. paused)
      call new_steps(laststep, quit)
      if (quit) exit main
    end do main
    if (quit_wanted .and. quit_sound /= 0) then
      do i = 1, 150
        call feed_sound()
        call win_sleep(10)
      end do
    end if
  end subroutine

  subroutine new_steps(last, quit)
    integer, intent(inout) :: last
    logical, intent(out) :: quit
    integer :: s
    quit = .false.
    s = steps()
    do while (last < s)
      last = last + 1
      call run_script()
      call handle_window(quit)
      if (quit .or. quit_wanted) then
        quit = .true.
        return
      end if
      call m_ticker()
      if (pending_cmds <= 2) call make_command()
    end do
  end subroutine

  subroutine handle_window(quit)
    logical, intent(out) :: quit
    type(event_t) :: ev
    logical :: close_it, lost
    integer :: wheel
    quit = .false.
    do while (win_poll(ev, close_it, lost, wheel))
      if (close_it) then
        call m_quit_request()
      else if (lost) then
        call released()
      else if (wheel /= 0) then
        next_weapon = merge(1, -1, wheel < 0)
      else if (ev%kind /= ev_mouse .or. cfg_usemouse /= 0) then
        call responder(ev)
      end if
    end do
    quit = quit_wanted
  end subroutine

  subroutine play_melt()
    integer :: s, last, i
    logical :: moved
    last = steps() - 1
    do
      do
        s = steps()
        if (s > last) exit
        call feed_sound()
        call win_sleep(1)
      end do
      moved = .false.
      do i = 1, s - last
        if (melt_step()) moved = .true.
      end do
      last = s
      call melt_draw()
      call m_drawer()
      call show()
      if (.not. moved) exit
    end do
  end subroutine

  subroutine show()
    integer :: rgb(0:2, 0:255)
    call shown_palette(cfg_gamma, rgb)
    call win_show(scr, rgb)
  end subroutine

  subroutine feed_sound()
    integer(int16) :: snd(256)
    integer :: n
    do
      n = win_audio_waiting()
      if (n < 0 .or. n >= 900) return
      call s_mix(snd, 128, 11025)
      call win_audio(snd)
    end do
  end subroutine

  ! ---------------------------------------------------------- pictures of the screen

  subroutine screenshot()
    integer :: rgb(0:2, 0:255), i, n, u, x, y, c, k
    character(len=12) :: name
    logical :: there
    character(len=:), allocatable :: d
    screenshot_wanted = .false.
    do i = 0, 99
      write (name, '(a,i2.2,a)') 'DOOM', i, '.pcx'
      inquire (file=name, exist=there)
      if (.not. there) exit
    end do
    if (there) call fatal('too many screenshots')
    call shown_palette(cfg_gamma, rgb)
    allocate (character(len=128000) :: d)
    n = 0
    do y = 0, 199
      x = 0
      do while (x < 320)
        c = scr(y*320 + x)
        k = 1
        do while (k < 63 .and. x + k < 320)
          if (scr(y*320 + x + k) /= c) exit
          k = k + 1
        end do
        if (k > 1 .or. c >= 192) then
          n = n + 1; d(n:n) = achar(192 + k)
        end if
        n = n + 1; d(n:n) = achar(c)
        x = x + k
      end do
    end do
    call open_binary(u, trim(name))
    write (u) achar(10), achar(5), achar(1), achar(8), 0_int16, 0_int16, 319_int16, 199_int16, 320_int16, 200_int16, &
      repeat(achar(0), 48), achar(0), achar(1), 320_int16, 1_int16, repeat(achar(0), 58), d(1:n), achar(12), achar(rgb)
    close (u)
  end subroutine

  subroutine write_ppm(name)
    character(len=*), intent(in) :: name
    integer :: rgb(0:2, 0:255), i, u
    character(len=1) :: buf(0:191999)
    call shown_palette(cfg_gamma, rgb)
    do i = 0, 63999
      buf(3*i:3*i+2) = achar(rgb(:, scr(i)))
    end do
    call open_binary(u, name)
    write (u) 'P6 320 200 255' // achar(10), buf
    close (u)
  end subroutine

  ! ---------------------------------------------------------- scripted input, for tests
  ! Each line: game clock, then one of
  !   key <name>    down <name>    up <name>    type <text>    mouse <buttons> <right> <forward>    shot <file.ppm>    quit

  subroutine read_script(name)
    character(len=*), intent(in) :: name
    integer :: u, ios, k
    character(len=256) :: line
    type(shot_t) :: s
    open (newunit=u, file=name, status='old', action='read', iostat=ios)
    if (ios /= 0) call fatal('cannot read ' // name)
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      line = adjustl(line)
      if (len_trim(line) == 0 .or. line(1:1) == '#') cycle
      k = index(line, ' ')
      s%tic = atoi(line(1:k-1))
      line = adjustl(line(k:))
      k = index(line, ' ')
      s%what = line(1:k-1)
      s%arg = trim(adjustl(line(k:)))
      script = [script, s]
    end do
    close (u)
  end subroutine

  subroutine run_script()
    integer :: i, ios, b(3)
    logical, save :: held(0:255) = .false.
    do i = 0, 255
      if (held(i)) call responder(event_t(ev_up, i, 0, 0))
    end do
    held = .false.
    do while (scriptpos <= size(script))
      associate (s => script(scriptpos))
        if (s%tic > gametic) return
        select case (s%what)
        case ('key')
          call responder(event_t(ev_down, key_named(s%arg), 0, 0))
          held(key_named(s%arg)) = .true.
        case ('down'); call responder(event_t(ev_down, key_named(s%arg), 0, 0))
        case ('up'); call responder(event_t(ev_up, key_named(s%arg), 0, 0))
        case ('type')
          do i = 1, len(s%arg)
            call responder(event_t(ev_down, iachar(s%arg(i:i)), 0, 0))
            call responder(event_t(ev_up, iachar(s%arg(i:i)), 0, 0))
          end do
        case ('mouse')
          read (s%arg, *, iostat=ios) b
          if (ios == 0) call responder(event_t(ev_mouse, b(1), b(2), b(3)))
        case ('quit'); quit_wanted = .true.
        case ('shot'); return                       ! after the picture
        case default; call fatal('script: ' // s%what)
        end select
      end associate
      scriptpos = scriptpos + 1
    end do
  end subroutine

  subroutine run_shots()
    do while (scriptpos <= size(script))
      if (script(scriptpos)%tic > gametic .or. script(scriptpos)%what /= 'shot') return
      call write_ppm(script(scriptpos)%arg)
      scriptpos = scriptpos + 1
    end do
  end subroutine

  integer function key_named(s) result(k)
    character(len=*), intent(in) :: s
    select case (s)
    case ('right'); k = key_right
    case ('left'); k = key_left
    case ('up'); k = key_up
    case ('down'); k = key_down
    case ('esc'); k = key_escape
    case ('enter'); k = key_enter
    case ('tab'); k = key_tab
    case ('backspace'); k = key_backspace
    case ('pause'); k = key_pause
    case ('ctrl'); k = key_ctrl
    case ('shift'); k = key_shift
    case ('alt'); k = key_alt
    case ('space'); k = 32
    case ('f11'); k = key_f11
    case ('f12'); k = key_f12
    case default
      k = iachar(s(1:1))
      if (len(s) > 1 .and. s(1:1) == 'f') k = key_f1 + atoi(s(2:)) - 1
    end select
  end function

  ! ---------------------------------------------------------- the text screen at the end

  subroutine show_endoom()
    integer, parameter :: ansi(0:7) = [0, 4, 2, 6, 1, 5, 3, 7]
    integer, parameter :: cp(128:255) = [ &
      199, 252, 233, 226, 228, 224, 229, 231, 234, 235, 232, 239, 238, 236, 196, 197, 201, 230, 198, 244, 246, 242, 251, 249, &
      255, 214, 220, 162, 163, 165, 8359, 402, 225, 237, 243, 250, 241, 209, 170, 186, 191, 8976, 172, 189, 188, 161, 171, 187, &
      9617, 9618, 9619, 9474, 9508, 9569, 9570, 9558, 9557, 9571, 9553, 9559, 9565, 9564, 9563, 9488, 9492, 9524, 9516, 9500, &
      9472, 9532, 9566, 9567, 9562, 9556, 9577, 9574, 9568, 9552, 9580, 9575, 9576, 9572, 9573, 9561, 9560, 9554, 9555, 9579, &
      9578, 9496, 9484, 9608, 9604, 9612, 9616, 9600, 945, 223, 915, 960, 931, 963, 181, 964, 934, 920, 937, 948, 8734, 966, &
      949, 8745, 8801, 177, 8805, 8804, 8992, 8993, 247, 8776, 176, 8729, 183, 8730, 8319, 178, 9632, 160]
    integer :: l, r, c, ch, a, u, last
    integer(b1), pointer, contiguous :: d(:)
    character(len=:), allocatable :: s
    l = find_lump('ENDOOM')
    if (l < 0 .or. .not. isatty(output_unit)) return
    d => lump_data(l)
    if (size(d) < 4000) return
    do r = 0, 24
      s = ''
      last = -1
      do c = 0, 79
        ch = u8(d, 160*r + 2*c + 1); a = u8(d, 160*r + 2*c + 2)
        if (a /= last) s = s // achar(27) // '[0' // trim(merge(';1', '  ', iand(a, 8) /= 0)) // ';3' // &
          itoa(ansi(iand(a, 7))) // ';4' // itoa(ansi(iand(shiftr(a, 4), 7))) // 'm'
        last = a
        u = ch
        if (ch < 32) u = 32
        if (ch >= 128) u = cp(ch)
        if (u < 128) then
          s = s // achar(u)
        else if (u < 2048) then
          s = s // achar(192 + shiftr(u, 6)) // achar(128 + iand(u, 63))
        else
          s = s // achar(224 + shiftr(u, 12)) // achar(128 + iand(shiftr(u, 6), 63)) // achar(128 + iand(u, 63))
        end if
      end do
      write (*, '(a)') s // achar(27) // '[0m'
    end do
  end subroutine
end program doom
