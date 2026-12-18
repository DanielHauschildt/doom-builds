!> System layer: SDL2 window, input, timing and audio output (the only place that calls SDL, via iso_c_binding).
!> API and calling rules: docs/ARCH.md section "System (m_sys)".
module m_sys
  use iso_c_binding
  use iso_fortran_env, only: int8, int16, int32, int64
  use m_defs
  use m_video
  use m_ui, only: event_t, EV_KEYDOWN, EV_KEYUP, EV_MOUSE, KEY_RIGHTARROW, KEY_LEFTARROW, KEY_UPARROW, KEY_DOWNARROW, &
      KEY_ESCAPE, KEY_ENTER, KEY_TAB, KEY_BACKSPACE, KEY_PAUSE, KEY_RSHIFT, KEY_RCTRL, KEY_RALT, KEY_F1, KEY_F11, KEY_F12
  implicit none
  private
  public :: i_init_graphics, i_shutdown_graphics, i_finish_update, i_set_palette, i_start_tic, i_get_events, i_pop_event, &
      i_get_time_ms, i_get_time_tics, i_sleep_ms, i_quit, i_quit_requested, i_request_quit, i_set_headless, i_is_headless, &
      i_load_script, i_set_script_tic, i_script_active, i_grab_mouse, i_push_event, i_set_window_title, i_script_done, &
      i_audio_open, i_audio_close, i_audio_queue, i_audio_queued_bytes, i_audio_is_open, i_set_fullscreen, i_init_sdl_audio

  ! ---------------------------------------------------------------- SDL constants
  integer(c_int32_t), parameter :: SDL_INIT_AUDIO = 16_c_int32_t, SDL_INIT_VIDEO = 32_c_int32_t
  integer(c_int32_t), parameter :: SDL_WINDOWPOS_UNDEFINED = int(z'1FFF0000', c_int32_t)
  integer(c_int32_t), parameter :: SDL_WINDOW_SHOWN = 4, SDL_WINDOW_RESIZABLE = 32, SDL_WINDOW_FULLSCREEN_DESKTOP = int(z'1001', c_int32_t)
  integer(c_int32_t), parameter :: SDL_PIXELFORMAT_RGB24 = int(z'17101803', c_int32_t)
  integer(c_int), parameter :: SDL_TEXTUREACCESS_STREAMING = 1
  integer(c_int32_t), parameter :: SDLEV_QUIT = int(z'100', c_int32_t), SDL_WINDOWEVENT = int(z'200', c_int32_t), &
      SDL_KEYDOWN = int(z'300', c_int32_t), SDL_KEYUP = int(z'301', c_int32_t), SDL_MOUSEMOTION = int(z'400', c_int32_t), &
      SDL_MOUSEBUTTONDOWN = int(z'401', c_int32_t), SDL_MOUSEBUTTONUP = int(z'402', c_int32_t)
  integer(c_int16_t), parameter :: AUDIO_S16SYS = int(z'8010', c_int16_t)

  type, bind(C) :: sdl_audiospec_t
    integer(c_int) :: freq
    integer(c_int16_t) :: format
    integer(c_int8_t) :: channels, silence
    integer(c_int16_t) :: samples, padding
    integer(c_int32_t) :: size
    type(c_funptr) :: callback
    type(c_ptr) :: userdata
  end type

  interface
    function SDL_Init(flags) bind(C, name='SDL_Init')
      import :: c_int, c_int32_t
      integer(c_int32_t), value :: flags
      integer(c_int) :: SDL_Init
    end function
    function SDL_InitSubSystem(flags) bind(C, name='SDL_InitSubSystem')
      import :: c_int, c_int32_t
      integer(c_int32_t), value :: flags
      integer(c_int) :: SDL_InitSubSystem
    end function
    subroutine SDL_Quit() bind(C, name='SDL_Quit')
    end subroutine
    function SDL_SetHint(name, value) bind(C, name='SDL_SetHint')
      import :: c_char, c_int
      character(kind=c_char), intent(in) :: name(*), value(*)
      integer(c_int) :: SDL_SetHint
    end function
    function SDL_CreateWindow(title, x, y, w, h, flags) bind(C, name='SDL_CreateWindow')
      import :: c_char, c_int, c_int32_t, c_ptr
      character(kind=c_char), intent(in) :: title(*)
      integer(c_int), value :: x, y, w, h
      integer(c_int32_t), value :: flags
      type(c_ptr) :: SDL_CreateWindow
    end function
    subroutine SDL_SetWindowTitle(win, title) bind(C, name='SDL_SetWindowTitle')
      import :: c_char, c_ptr
      type(c_ptr), value :: win
      character(kind=c_char), intent(in) :: title(*)
    end subroutine
    function SDL_SetWindowFullscreen(win, flags) bind(C, name='SDL_SetWindowFullscreen')
      import :: c_int, c_int32_t, c_ptr
      type(c_ptr), value :: win
      integer(c_int32_t), value :: flags
      integer(c_int) :: SDL_SetWindowFullscreen
    end function
    function SDL_CreateRenderer(win, index, flags) bind(C, name='SDL_CreateRenderer')
      import :: c_int, c_int32_t, c_ptr
      type(c_ptr), value :: win
      integer(c_int), value :: index
      integer(c_int32_t), value :: flags
      type(c_ptr) :: SDL_CreateRenderer
    end function
    function SDL_RenderSetLogicalSize(ren, w, h) bind(C, name='SDL_RenderSetLogicalSize')
      import :: c_int, c_ptr
      type(c_ptr), value :: ren
      integer(c_int), value :: w, h
      integer(c_int) :: SDL_RenderSetLogicalSize
    end function
    function SDL_CreateTexture(ren, fmt, access, w, h) bind(C, name='SDL_CreateTexture')
      import :: c_int, c_int32_t, c_ptr
      type(c_ptr), value :: ren
      integer(c_int32_t), value :: fmt
      integer(c_int), value :: access, w, h
      type(c_ptr) :: SDL_CreateTexture
    end function
    function SDL_UpdateTexture(tex, rect, pixels, pitch) bind(C, name='SDL_UpdateTexture')
      import :: c_int, c_ptr
      type(c_ptr), value :: tex, rect, pixels
      integer(c_int), value :: pitch
      integer(c_int) :: SDL_UpdateTexture
    end function
    function SDL_RenderClear(ren) bind(C, name='SDL_RenderClear')
      import :: c_int, c_ptr
      type(c_ptr), value :: ren
      integer(c_int) :: SDL_RenderClear
    end function
    function SDL_RenderCopy(ren, tex, src, dst) bind(C, name='SDL_RenderCopy')
      import :: c_int, c_ptr
      type(c_ptr), value :: ren, tex, src, dst
      integer(c_int) :: SDL_RenderCopy
    end function
    subroutine SDL_RenderPresent(ren) bind(C, name='SDL_RenderPresent')
      import :: c_ptr
      type(c_ptr), value :: ren
    end subroutine
    function SDL_PollEvent(ev) bind(C, name='SDL_PollEvent')
      import :: c_int, c_int8_t
      integer(c_int8_t), intent(out) :: ev(*)
      integer(c_int) :: SDL_PollEvent
    end function
    function SDL_SetRelativeMouseMode(enabled) bind(C, name='SDL_SetRelativeMouseMode')
      import :: c_int
      integer(c_int), value :: enabled
      integer(c_int) :: SDL_SetRelativeMouseMode
    end function
    subroutine SDL_Delay(ms) bind(C, name='SDL_Delay')
      import :: c_int32_t
      integer(c_int32_t), value :: ms
    end subroutine
    function SDL_OpenAudioDevice(name, iscapture, desired, obtained, allowed) bind(C, name='SDL_OpenAudioDevice')
      import :: c_ptr, c_int, c_int32_t, sdl_audiospec_t
      type(c_ptr), value :: name
      integer(c_int), value :: iscapture, allowed
      type(sdl_audiospec_t), intent(in) :: desired
      type(sdl_audiospec_t), intent(out) :: obtained
      integer(c_int32_t) :: SDL_OpenAudioDevice
    end function
    subroutine SDL_PauseAudioDevice(dev, on) bind(C, name='SDL_PauseAudioDevice')
      import :: c_int, c_int32_t
      integer(c_int32_t), value :: dev
      integer(c_int), value :: on
    end subroutine
    function SDL_QueueAudio(dev, data, len) bind(C, name='SDL_QueueAudio')
      import :: c_int, c_int32_t, c_ptr
      integer(c_int32_t), value :: dev
      type(c_ptr), value :: data
      integer(c_int32_t), value :: len
      integer(c_int) :: SDL_QueueAudio
    end function
    function SDL_GetQueuedAudioSize(dev) bind(C, name='SDL_GetQueuedAudioSize')
      import :: c_int32_t
      integer(c_int32_t), value :: dev
      integer(c_int32_t) :: SDL_GetQueuedAudioSize
    end function
    subroutine SDL_CloseAudioDevice(dev) bind(C, name='SDL_CloseAudioDevice')
      import :: c_int32_t
      integer(c_int32_t), value :: dev
    end subroutine
  end interface

  ! ---------------------------------------------------------------- state
  logical :: headless = .false., headless_checked = .false., sdl_up = .false., video_up = .false., audio_up = .false.
  logical :: quit_flag = .false., fullscreen = .false., mouse_grab = .false.
  type(c_ptr) :: window = c_null_ptr, renderer = c_null_ptr, texture = c_null_ptr
  integer(c_int32_t) :: audio_dev = 0
  integer(int8), allocatable, target :: rgbbuf(:,:,:)
  integer(int32) :: mouse_buttons = 0

  integer, parameter :: QSIZE = 512
  type(event_t) :: evq(0:QSIZE-1)
  integer :: qhead = 0, qtail = 0

  ! scripted input
  type :: script_ev_t
    integer(int32) :: tic = 0, kind = 0, a = 0, b = 0
  end type
  type(script_ev_t), allocatable :: script(:)
  integer :: nscript = 0, scriptpos = 1
  integer(int32) :: script_tic = 0

  integer(int64) :: clock_base = -1

contains

  ! ================================================================ mode
  subroutine check_headless()
    character(len=16) :: v
    integer :: n
    if (headless_checked) return
    headless_checked = .true.
    call get_environment_variable('FORTDOOM_HEADLESS', v, length=n)
    if (n > 0) headless = .true.
  end subroutine

  subroutine i_set_headless(on)
    logical, intent(in) :: on
    headless_checked = .true.
    headless = on
  end subroutine

  logical function i_is_headless()
    call check_headless()
    i_is_headless = headless
  end function

  function cstr(s) result(r)
    character(len=*), intent(in) :: s
    character(kind=c_char, len=len(s)+1) :: r
    r = s // c_null_char
  end function

  ! ================================================================ video
  !> open the window: scale = window width / 320 (default 3 -> 960x720; 4:3 aspect correction, resizable)
  subroutine i_init_graphics(scale, full)
    integer(int32), intent(in), optional :: scale
    logical, intent(in), optional :: full
    integer :: sc, rc
    integer(c_int32_t) :: flags
    call check_headless()
    sc = 3
    if (present(scale)) sc = max(1, scale)
    fullscreen = .false.
    if (present(full)) fullscreen = full
    if (headless) return
    if (video_up) return
    rc = SDL_Init(SDL_INIT_VIDEO)
    if (rc /= 0) then
      write (*, '(a)') 'SDL video init failed: running without a window'
      headless = .true.
      return
    end if
    sdl_up = .true.
    rc = SDL_SetHint(cstr('SDL_RENDER_SCALE_QUALITY'), cstr('0'))
    flags = ior(SDL_WINDOW_SHOWN, SDL_WINDOW_RESIZABLE)
    if (fullscreen) flags = ior(flags, SDL_WINDOW_FULLSCREEN_DESKTOP)
    window = SDL_CreateWindow(cstr('Fortdoom'), SDL_WINDOWPOS_UNDEFINED, SDL_WINDOWPOS_UNDEFINED, &
        320 * sc, 240 * sc, flags)
    if (.not. c_associated(window)) then
      write (*, '(a)') 'SDL window failed: running without a window'
      headless = .true.
      return
    end if
    renderer = SDL_CreateRenderer(window, -1, 0_c_int32_t)
    if (.not. c_associated(renderer)) then
      headless = .true.
      return
    end if
    rc = SDL_RenderSetLogicalSize(renderer, 320, 240)
    texture = SDL_CreateTexture(renderer, SDL_PIXELFORMAT_RGB24, SDL_TEXTUREACCESS_STREAMING, 320, 200)
    if (.not. c_associated(texture)) then
      headless = .true.
      return
    end if
    if (.not. allocated(rgbbuf)) allocate(rgbbuf(0:2, 0:319, 0:199))
    video_up = .true.
    call i_set_window_title('Fortdoom')
    call get_environment_variable('FORTDOOM_NOGRAB', length=rc)
    if (rc == 0) call i_grab_mouse(.true.)
  end subroutine

  subroutine i_set_window_title(t)
    character(len=*), intent(in) :: t
    if (video_up) call SDL_SetWindowTitle(window, cstr(t))
  end subroutine

  subroutine i_set_fullscreen(on)
    logical, intent(in) :: on
    integer :: rc
    fullscreen = on
    if (.not. video_up) return
    rc = SDL_SetWindowFullscreen(window, merge(SDL_WINDOW_FULLSCREEN_DESKTOP, 0_c_int32_t, on))
  end subroutine

  subroutine i_grab_mouse(on)
    logical, intent(in) :: on
    integer :: rc
    mouse_grab = on
    if (video_up) rc = SDL_SetRelativeMouseMode(merge(1_c_int, 0_c_int, on))
  end subroutine

  !> show screen 0 (through the current palette and gamma)
  subroutine i_finish_update()
    integer :: rc
    if (.not. video_up) return
    call v_screen_rgb(rgbbuf)
    rc = SDL_UpdateTexture(texture, c_null_ptr, c_loc(rgbbuf), 960_c_int)
    rc = SDL_RenderClear(renderer)
    rc = SDL_RenderCopy(renderer, texture, c_null_ptr, c_null_ptr)
    call SDL_RenderPresent(renderer)
  end subroutine

  !> choose PLAYPAL palette n (0..13) used by i_finish_update
  subroutine i_set_palette(n)
    integer(int32), intent(in) :: n
    cur_palette = max(0, min(13, n))
  end subroutine

  subroutine i_shutdown_graphics()
    if (audio_up) call i_audio_close()
    if (sdl_up) call SDL_Quit()
    sdl_up = .false.; video_up = .false.; audio_up = .false.
  end subroutine

  subroutine i_quit()
    call i_shutdown_graphics()
  end subroutine

  logical function i_quit_requested()
    i_quit_requested = quit_flag
  end function

  subroutine i_request_quit()
    quit_flag = .true.
  end subroutine

  ! ================================================================ time
  integer(int64) function i_get_time_ms() result(ms)
    integer(int64) :: c, r
    call system_clock(c, r)
    if (clock_base < 0) clock_base = c
    ms = (c - clock_base) * 1000_int64 / max(r, 1_int64)
  end function

  !> time in tics (1/35 s) since the first call
  integer(int32) function i_get_time_tics() result(t)
    t = int(i_get_time_ms() * 35_int64 / 1000_int64, int32)
  end function

  subroutine i_sleep_ms(ms)
    integer(int32), intent(in) :: ms
    if (ms > 0) call SDL_Delay(int(ms, c_int32_t))
  end subroutine

  ! ================================================================ events
  subroutine i_push_event(ev)
    type(event_t), intent(in) :: ev
    integer :: nt
    nt = mod(qtail + 1, QSIZE)
    if (nt == qhead) return          ! full: drop
    evq(qtail) = ev
    qtail = nt
  end subroutine

  logical function i_pop_event(ev) result(got)
    type(event_t), intent(out) :: ev
    got = qhead /= qtail
    if (got) then
      ev = evq(qhead)
      qhead = mod(qhead + 1, QSIZE)
    end if
  end function

  !> call at the start of each tic/frame: collect OS events (same as i_get_events)
  subroutine i_start_tic()
    call i_get_events()
  end subroutine

  integer(int32) function rd32(b, off)
    integer(c_int8_t), intent(in) :: b(0:)
    integer, intent(in) :: off
    rd32 = transfer(b(off:off+3), 0_int32)
  end function

  integer(int32) function map_key(sym) result(k)
    integer(int32), intent(in) :: sym
    k = 0
    select case (sym)
    case (8, 127); k = KEY_BACKSPACE
    case (13); k = KEY_ENTER
    case (27); k = KEY_ESCAPE
    case (9); k = KEY_TAB
    case (32:126); k = sym
    case (int(z'4000004F', int32)); k = KEY_RIGHTARROW
    case (int(z'40000050', int32)); k = KEY_LEFTARROW
    case (int(z'40000051', int32)); k = KEY_DOWNARROW
    case (int(z'40000052', int32)); k = KEY_UPARROW
    case (int(z'40000048', int32)); k = KEY_PAUSE
    case (int(z'4000003A', int32):int(z'40000043', int32)); k = KEY_F1 + (sym - int(z'4000003A', int32))
    case (int(z'40000044', int32)); k = KEY_F11
    case (int(z'40000045', int32)); k = KEY_F12
    case (int(z'40000046', int32)); k = 217
    case (int(z'400000E1', int32), int(z'400000E5', int32)); k = KEY_RSHIFT
    case (int(z'400000E0', int32), int(z'400000E4', int32)); k = KEY_RCTRL
    case (int(z'400000E2', int32), int(z'400000E6', int32)); k = KEY_RALT
    case (int(z'40000056', int32)); k = 45     ! keypad -
    case (int(z'40000057', int32)); k = 61     ! keypad +
    case (int(z'40000058', int32)); k = KEY_ENTER
    end select
  end function

  !> poll SDL (when a window exists), then inject scripted events of the current script tic; all go to the queue
  subroutine i_get_events()
    integer(c_int8_t) :: b(0:63)
    type(event_t) :: ev
    integer(int32) :: t, k, mdx, mdy, bit, btn
    logical :: moved
    mdx = 0; mdy = 0; moved = .false.
    if (sdl_up .and. video_up) then
      do while (SDL_PollEvent(b) /= 0)
        t = rd32(b, 0)
        select case (t)
        case (SDLEV_QUIT)
          quit_flag = .true.
        case (SDL_KEYDOWN, SDL_KEYUP)
          if (t == SDL_KEYDOWN .and. b(13) /= 0) cycle      ! auto repeat
          k = map_key(rd32(b, 20))
          if (k /= 0) then
            ev%type = merge(EV_KEYDOWN, EV_KEYUP, t == SDL_KEYDOWN)
            ev%data1 = k; ev%data2 = 0; ev%data3 = 0
            call i_push_event(ev)
          end if
        case (SDL_MOUSEMOTION)
          mdx = mdx + rd32(b, 28); mdy = mdy - rd32(b, 32); moved = .true.
        case (SDL_MOUSEBUTTONDOWN, SDL_MOUSEBUTTONUP)
          btn = int(b(16))
          select case (btn)
          case (1); bit = 1
          case (3); bit = 2
          case (2); bit = 4
          case default; bit = 0
          end select
          if (bit /= 0) then
            if (t == SDL_MOUSEBUTTONDOWN) then
              mouse_buttons = ior(mouse_buttons, bit)
            else
              mouse_buttons = iand(mouse_buttons, not(bit))
            end if
            moved = .true.
          end if
        end select
      end do
      if (moved) then
        ev%type = EV_MOUSE; ev%data1 = mouse_buttons; ev%data2 = mdx; ev%data3 = mdy
        call i_push_event(ev)
      end if
    end if
    call inject_script()
  end subroutine

  ! ================================================================ scripted input
  logical function i_script_active()
    i_script_active = scriptpos <= nscript
  end function

  logical function i_script_done()
    i_script_done = nscript > 0 .and. scriptpos > nscript
  end function

  !> game loop: tell the current game tic before i_get_events so scripted events are injected at their tic
  subroutine i_set_script_tic(tic)
    integer(int32), intent(in) :: tic
    script_tic = tic
  end subroutine

  !> read a script: lines "tic keydown code", "tic keyup code", "tic mousemove dx dy", "tic mousedown b", "tic mouseup b",
  !> "tic quit"; '#' comments. Lines must be in tic order.
  subroutine i_load_script(fname, ok)
    character(len=*), intent(in) :: fname
    logical, intent(out), optional :: ok
    integer :: u, ios, n
    character(len=256) :: line, w1
    integer(int32) :: tic, a, b
    type(script_ev_t), allocatable :: tmp(:)
    allocate(script(256)); nscript = 0; scriptpos = 1
    if (present(ok)) ok = .false.
    open(newunit=u, file=fname, status='old', action='read', iostat=ios)
    if (ios /= 0) return
    do
      read (u, '(a)', iostat=ios) line
      if (ios /= 0) exit
      n = index(line, '#'); if (n > 0) line = line(:n-1)
      if (len_trim(line) == 0) cycle
      a = 0; b = 0
      read (line, *, iostat=ios) tic, w1
      if (ios /= 0) cycle
      select case (trim(w1))
      case ('keydown'); read (line, *, iostat=ios) tic, w1, a; n = 1
      case ('keyup'); read (line, *, iostat=ios) tic, w1, a; n = 2
      case ('mousemove'); read (line, *, iostat=ios) tic, w1, a, b; n = 3
      case ('mousedown'); read (line, *, iostat=ios) tic, w1, a; n = 4
      case ('mouseup'); read (line, *, iostat=ios) tic, w1, a; n = 5
      case ('quit'); n = 6
      case default; cycle
      end select
      if (ios /= 0) cycle
      if (nscript == size(script)) then
        allocate(tmp(2 * nscript)); tmp(1:nscript) = script(1:nscript); call move_alloc(tmp, script)
      end if
      nscript = nscript + 1
      script(nscript) = script_ev_t(tic, n, a, b)
    end do
    close (u)
    if (present(ok)) ok = .true.
  end subroutine

  subroutine inject_script()
    type(event_t) :: ev
    integer :: bit
    do while (scriptpos <= nscript)
      if (script(scriptpos)%tic > script_tic) exit
      ev = event_t(EV_KEYDOWN, 0, 0, 0)
      select case (script(scriptpos)%kind)
      case (1); ev%type = EV_KEYDOWN; ev%data1 = script(scriptpos)%a; call i_push_event(ev)
      case (2); ev%type = EV_KEYUP; ev%data1 = script(scriptpos)%a; call i_push_event(ev)
      case (3)
        ev%type = EV_MOUSE; ev%data1 = mouse_buttons; ev%data2 = script(scriptpos)%a; ev%data3 = script(scriptpos)%b
        call i_push_event(ev)
      case (4, 5)
        bit = ishft(1, max(0, script(scriptpos)%a))
        if (script(scriptpos)%kind == 4) then
          mouse_buttons = ior(mouse_buttons, bit)
        else
          mouse_buttons = iand(mouse_buttons, not(bit))
        end if
        ev%type = EV_MOUSE; ev%data1 = mouse_buttons; call i_push_event(ev)
      case (6); quit_flag = .true.
      end select
      scriptpos = scriptpos + 1
    end do
  end subroutine

  ! ================================================================ audio
  !> open the audio device: 16 bit stereo at freq Hz. False if there is no device (then sound is only mixed, not heard).
  logical function i_audio_open(freq) result(ok)
    integer(int32), intent(in) :: freq
    type(sdl_audiospec_t) :: want, have
    integer :: rc
    ok = .false.
    call check_headless()
    if (headless) return
    if (audio_up) then
      ok = .true.; return
    end if
    rc = SDL_InitSubSystem(SDL_INIT_AUDIO)
    if (rc /= 0) return
    sdl_up = .true.
    want%freq = freq; want%format = AUDIO_S16SYS; want%channels = 2_c_int8_t; want%silence = 0_c_int8_t
    want%samples = 1024_c_int16_t; want%padding = 0_c_int16_t; want%size = 0
    want%callback = c_null_funptr; want%userdata = c_null_ptr
    audio_dev = SDL_OpenAudioDevice(c_null_ptr, 0, want, have, 0)
    if (audio_dev == 0) return
    if (have%freq /= freq .or. have%format /= AUDIO_S16SYS .or. have%channels /= 2) then
      call SDL_CloseAudioDevice(audio_dev); audio_dev = 0; return
    end if
    call SDL_PauseAudioDevice(audio_dev, 0)
    audio_up = .true.
    ok = .true.
  end function

  subroutine i_init_sdl_audio()
    logical :: ok
    ok = i_audio_open(44100)
  end subroutine

  logical function i_audio_is_open()
    i_audio_is_open = audio_up
  end function

  subroutine i_audio_close()
    if (audio_up) call SDL_CloseAudioDevice(audio_dev)
    audio_up = .false.; audio_dev = 0
  end subroutine

  !> queue nframes interleaved stereo frames (buf(1:2*nframes))
  subroutine i_audio_queue(buf, nframes)
    integer(int16), intent(in), target :: buf(:)
    integer(int32), intent(in) :: nframes
    integer :: rc
    if (.not. audio_up .or. nframes <= 0) return
    rc = SDL_QueueAudio(audio_dev, c_loc(buf), int(nframes * 4, c_int32_t))
  end subroutine

  integer(int32) function i_audio_queued_bytes() result(n)
    n = 0
    if (audio_up) n = SDL_GetQueuedAudioSize(audio_dev)
  end function

end module m_sys
