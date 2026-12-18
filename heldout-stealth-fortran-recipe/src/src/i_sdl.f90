! Platform layer on top of the system SDL2 library: window, picture output, input reports, time,
! and sound effect mixing (chapter 01 §2.1, chapter 11 §6). Music is not synthesized.
module i_sdl
  use iso_c_binding
  use iso_fortran_env, only: int8, int16, int32, int64
  use doomdata
  use wad
  use rdata
  use sound
  implicit none
  private
  public :: sdl_available, i_quit_requested, sound_available, mouse_scale, mouse_accel, mouse_threshold
  public :: I_InitGraphics, I_FinishUpdate, I_StartTic, I_GetTime, I_Sleep, I_ShutdownGraphics
  public :: I_InitSound, I_UpdateSound, I_ShutdownSound
  public :: sdl_window, sdl_renderer, sdl_texture, snd_rate

  logical :: sdl_available = .false.          ! window open
  logical :: i_quit_requested = .false.       ! window closed / SDL_QUIT seen
  logical :: sound_available = .false.        ! audio device open
  ! mouse: movement x mouse_scale; beyond mouse_threshold the excess is multiplied by mouse_accel
  integer :: mouse_scale = 1, mouse_threshold = 10
  real :: mouse_accel = 2.0

  ! ---- SDL constants (SDL 2.x) ----
  integer(c_int32_t), parameter :: SDL_INIT_TIMER = int(z'00000001', c_int32_t), &
       SDL_INIT_AUDIO = int(z'00000010', c_int32_t), SDL_INIT_VIDEO = int(z'00000020', c_int32_t)
  integer(c_int), parameter :: SDL_WINDOWPOS_CENTERED = int(z'2FFF0000', c_int)
  integer(c_int32_t), parameter :: SDL_WINDOW_SHOWN = 4, SDL_WINDOW_RESIZABLE = 32
  integer(c_int32_t), parameter :: SDL_PIXELFORMAT_ARGB8888 = int(z'16362004', c_int32_t)
  integer(c_int), parameter :: SDL_TEXTUREACCESS_STREAMING = 1
  integer, parameter :: SDL_QUIT_EV = int(z'100'), SDL_WINDOWEVENT = int(z'200'), &
       SDL_KEYDOWN = int(z'300'), SDL_KEYUP = int(z'301'), SDL_MOUSEMOTION = int(z'400'), &
       SDL_MOUSEBUTTONDOWN = int(z'401'), SDL_MOUSEBUTTONUP = int(z'402')
  integer, parameter :: SDL_WINDOWEVENT_FOCUS_GAINED = 12, SDL_WINDOWEVENT_FOCUS_LOST = 13
  integer(c_int16_t), parameter :: AUDIO_S16LSB = int(-32752, c_int16_t)   ! 0x8010

  type(c_ptr) :: sdl_window = c_null_ptr, sdl_renderer = c_null_ptr, sdl_texture = c_null_ptr
  logical :: video_inited = .false., has_focus = .true., grabbed = .false.
  integer(c_int32_t) :: pixels(0:SCREENWIDTH*SCREENHEIGHT-1)
  integer(c_int32_t) :: lut(0:255)
  integer :: lut_pal = -1, lut_gamma = -1
  integer :: mouse_buttons = 0

  ! time
  logical :: time_started = .false.
  integer(int64) :: time_base = 0, time_freq = 1

  ! sound
  integer(c_int32_t) :: audio_dev = 0
  integer :: snd_rate = 44100
  integer :: snd_target = 0                   ! frames to keep queued
  integer(int64) :: snd_last_ms = -1          ! for advancing channels without a device
  logical :: snd_inited = .false.

  type, bind(C) :: sdl_audiospec
    integer(c_int) :: freq
    integer(c_int16_t) :: format
    integer(c_int8_t) :: channels, silence
    integer(c_int16_t) :: samples, padding
    integer(c_int32_t) :: size
    type(c_funptr) :: callback
    type(c_ptr) :: userdata
  end type

  interface
    integer(c_int) function SDL_Init(flags) bind(C, name='SDL_Init')
      import :: c_int, c_int32_t
      integer(c_int32_t), value :: flags
    end function
    integer(c_int) function SDL_InitSubSystem(flags) bind(C, name='SDL_InitSubSystem')
      import :: c_int, c_int32_t
      integer(c_int32_t), value :: flags
    end function
    subroutine SDL_QuitSubSystem(flags) bind(C, name='SDL_QuitSubSystem')
      import :: c_int32_t
      integer(c_int32_t), value :: flags
    end subroutine
    type(c_ptr) function SDL_GetError() bind(C, name='SDL_GetError')
      import :: c_ptr
    end function
    type(c_ptr) function SDL_CreateWindow(title, x, y, w, h, flags) bind(C, name='SDL_CreateWindow')
      import :: c_ptr, c_char, c_int, c_int32_t
      character(kind=c_char), dimension(*) :: title
      integer(c_int), value :: x, y, w, h
      integer(c_int32_t), value :: flags
    end function
    subroutine SDL_DestroyWindow(win) bind(C, name='SDL_DestroyWindow')
      import :: c_ptr
      type(c_ptr), value :: win
    end subroutine
    subroutine SDL_SetWindowMinimumSize(win, w, h) bind(C, name='SDL_SetWindowMinimumSize')
      import :: c_ptr, c_int
      type(c_ptr), value :: win
      integer(c_int), value :: w, h
    end subroutine
    type(c_ptr) function SDL_CreateRenderer(win, index, flags) bind(C, name='SDL_CreateRenderer')
      import :: c_ptr, c_int, c_int32_t
      type(c_ptr), value :: win
      integer(c_int), value :: index
      integer(c_int32_t), value :: flags
    end function
    subroutine SDL_DestroyRenderer(ren) bind(C, name='SDL_DestroyRenderer')
      import :: c_ptr
      type(c_ptr), value :: ren
    end subroutine
    integer(c_int) function SDL_RenderSetLogicalSize(ren, w, h) bind(C, name='SDL_RenderSetLogicalSize')
      import :: c_ptr, c_int
      type(c_ptr), value :: ren
      integer(c_int), value :: w, h
    end function
    type(c_ptr) function SDL_CreateTexture(ren, fmt, access, w, h) bind(C, name='SDL_CreateTexture')
      import :: c_ptr, c_int, c_int32_t
      type(c_ptr), value :: ren
      integer(c_int32_t), value :: fmt
      integer(c_int), value :: access, w, h
    end function
    subroutine SDL_DestroyTexture(tex) bind(C, name='SDL_DestroyTexture')
      import :: c_ptr
      type(c_ptr), value :: tex
    end subroutine
    integer(c_int) function SDL_UpdateTexture(tex, rect, pix, pitch) bind(C, name='SDL_UpdateTexture')
      import :: c_ptr, c_int, c_int32_t
      type(c_ptr), value :: tex, rect
      integer(c_int32_t), dimension(*) :: pix
      integer(c_int), value :: pitch
    end function
    integer(c_int) function SDL_SetRenderDrawColor(ren, r, g, b, a) bind(C, name='SDL_SetRenderDrawColor')
      import :: c_ptr, c_int, c_int8_t
      type(c_ptr), value :: ren
      integer(c_int8_t), value :: r, g, b, a
    end function
    integer(c_int) function SDL_RenderClear(ren) bind(C, name='SDL_RenderClear')
      import :: c_ptr, c_int
      type(c_ptr), value :: ren
    end function
    integer(c_int) function SDL_RenderCopy(ren, tex, src, dst) bind(C, name='SDL_RenderCopy')
      import :: c_ptr, c_int
      type(c_ptr), value :: ren, tex, src, dst
    end function
    subroutine SDL_RenderPresent(ren) bind(C, name='SDL_RenderPresent')
      import :: c_ptr
      type(c_ptr), value :: ren
    end subroutine
    integer(c_int) function SDL_PollEvent(ev) bind(C, name='SDL_PollEvent')
      import :: c_int, c_int64_t
      integer(c_int64_t), dimension(7) :: ev     ! SDL_Event: 56 bytes, 8-byte aligned
    end function
    integer(c_int) function SDL_SetRelativeMouseMode(on) bind(C, name='SDL_SetRelativeMouseMode')
      import :: c_int
      integer(c_int), value :: on
    end function
    subroutine SDL_StopTextInput() bind(C, name='SDL_StopTextInput')
    end subroutine
    integer(c_int64_t) function SDL_GetPerformanceCounter() bind(C, name='SDL_GetPerformanceCounter')
      import :: c_int64_t
    end function
    integer(c_int64_t) function SDL_GetPerformanceFrequency() bind(C, name='SDL_GetPerformanceFrequency')
      import :: c_int64_t
    end function
    subroutine SDL_Delay(ms) bind(C, name='SDL_Delay')
      import :: c_int32_t
      integer(c_int32_t), value :: ms
    end subroutine
    integer(c_int32_t) function SDL_OpenAudioDevice(device, iscapture, desired, obtained, allowed) &
         bind(C, name='SDL_OpenAudioDevice')
      import :: c_ptr, c_int, c_int32_t, sdl_audiospec
      type(c_ptr), value :: device
      integer(c_int), value :: iscapture, allowed
      type(sdl_audiospec) :: desired, obtained
    end function
    subroutine SDL_PauseAudioDevice(dev, pause_on) bind(C, name='SDL_PauseAudioDevice')
      import :: c_int, c_int32_t
      integer(c_int32_t), value :: dev
      integer(c_int), value :: pause_on
    end subroutine
    subroutine SDL_CloseAudioDevice(dev) bind(C, name='SDL_CloseAudioDevice')
      import :: c_int32_t
      integer(c_int32_t), value :: dev
    end subroutine
    integer(c_int) function SDL_QueueAudio(dev, data, length) bind(C, name='SDL_QueueAudio')
      import :: c_int, c_int32_t, c_int16_t
      integer(c_int32_t), value :: dev
      integer(c_int16_t), dimension(*) :: data
      integer(c_int32_t), value :: length
    end function
    integer(c_int32_t) function SDL_GetQueuedAudioSize(dev) bind(C, name='SDL_GetQueuedAudioSize')
      import :: c_int32_t
      integer(c_int32_t), value :: dev
    end function
    subroutine SDL_ClearQueuedAudio(dev) bind(C, name='SDL_ClearQueuedAudio')
      import :: c_int32_t
      integer(c_int32_t), value :: dev
    end subroutine
    integer(c_size_t) function c_strlen(s) bind(C, name='strlen')
      import :: c_ptr, c_size_t
      type(c_ptr), value :: s
    end function
  end interface

contains

  ! text of SDL_GetError()
  function sdl_error() result(msg)
    character(len=:), allocatable :: msg
    type(c_ptr) :: p
    character(kind=c_char), pointer :: chars(:)
    integer :: n, i
    p = SDL_GetError()
    msg = ''
    if (.not. c_associated(p)) return
    n = int(c_strlen(p))
    call c_f_pointer(p, chars, [n])
    deallocate(msg)
    allocate(character(len=n) :: msg)
    do i = 1, n
      msg(i:i) = chars(i)
    end do
  end function

  ! ================= graphics =================

  subroutine I_InitGraphics(title)
    character(len=*), intent(in) :: title
    integer(c_int) :: rc
    sdl_available = .false.
    if (.not. video_inited) then
      if (SDL_Init(ior(SDL_INIT_VIDEO, SDL_INIT_TIMER)) /= 0) then
        write(*, '(a)') 'I_InitGraphics: SDL video not available: ' // sdl_error()
        return
      end if
      video_inited = .true.
    end if
    sdl_window = SDL_CreateWindow(trim(title) // c_null_char, SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED, &
         2 * SCREENWIDTH, 2 * SCREENHEIGHT, ior(SDL_WINDOW_SHOWN, SDL_WINDOW_RESIZABLE))
    if (.not. c_associated(sdl_window)) then
      write(*, '(a)') 'I_InitGraphics: cannot create window: ' // sdl_error()
      call close_video()
      return
    end if
    call SDL_SetWindowMinimumSize(sdl_window, SCREENWIDTH, SCREENHEIGHT)
    sdl_renderer = SDL_CreateRenderer(sdl_window, -1, 0_c_int32_t)
    if (.not. c_associated(sdl_renderer)) then
      write(*, '(a)') 'I_InitGraphics: cannot create renderer: ' // sdl_error()
      call close_video()
      return
    end if
    ! keep the aspect of the 320x200 picture (letterbox when the window is resized)
    rc = SDL_RenderSetLogicalSize(sdl_renderer, 2 * SCREENWIDTH, 2 * SCREENHEIGHT)
    sdl_texture = SDL_CreateTexture(sdl_renderer, SDL_PIXELFORMAT_ARGB8888, SDL_TEXTUREACCESS_STREAMING, &
         SCREENWIDTH, SCREENHEIGHT)
    if (.not. c_associated(sdl_texture)) then
      write(*, '(a)') 'I_InitGraphics: cannot create texture: ' // sdl_error()
      call close_video()
      return
    end if
    call SDL_StopTextInput()
    has_focus = .true.
    grabbed = .false.
    lut_pal = -1
    sdl_available = .true.
    if (.not. time_started) rc = I_GetTime()
  end subroutine

  subroutine close_video()
    if (c_associated(sdl_texture)) call SDL_DestroyTexture(sdl_texture)
    if (c_associated(sdl_renderer)) call SDL_DestroyRenderer(sdl_renderer)
    if (c_associated(sdl_window)) call SDL_DestroyWindow(sdl_window)
    sdl_texture = c_null_ptr; sdl_renderer = c_null_ptr; sdl_window = c_null_ptr
    if (video_inited) call SDL_QuitSubSystem(ior(SDL_INIT_VIDEO, SDL_INIT_TIMER))
    video_inited = .false.
    sdl_available = .false.
    grabbed = .false.
  end subroutine

  subroutine I_ShutdownGraphics()
    integer(c_int) :: rc
    if (grabbed) rc = SDL_SetRelativeMouseMode(0)
    call close_video()
  end subroutine

  ! palette number cur_palette through gamma usegamma as ARGB words
  subroutine update_lut()
    integer :: c, r, g, b
    if (lut_pal == cur_palette .and. lut_gamma == usegamma) return
    lut_pal = cur_palette; lut_gamma = usegamma
    do c = 0, 255
      if (W_CheckNumForName('PLAYPAL') >= 0 .and. cur_palette >= 0 .and. cur_palette <= 13) then
        call palette_rgb(cur_palette, c, r, g, b)
      else
        r = c; g = c; b = c
      end if
      lut(c) = int(ior(ior(ishft(255, 24), ishft(r, 16)), ior(ishft(g, 8), b)), c_int32_t)
    end do
  end subroutine

  subroutine I_FinishUpdate()
    integer(c_int) :: rc
    integer :: i
    if (.not. sdl_available) return
    call update_lut()
    do i = 0, SCREENWIDTH * SCREENHEIGHT - 1
      pixels(i) = lut(iand(int(screen(i)), 255))
    end do
    rc = SDL_UpdateTexture(sdl_texture, c_null_ptr, pixels, int(SCREENWIDTH * 4, c_int))
    rc = SDL_SetRenderDrawColor(sdl_renderer, 0_c_int8_t, 0_c_int8_t, 0_c_int8_t, -1_c_int8_t)
    rc = SDL_RenderClear(sdl_renderer)
    rc = SDL_RenderCopy(sdl_renderer, sdl_texture, c_null_ptr, c_null_ptr)
    call SDL_RenderPresent(sdl_renderer)
    call update_grab()
  end subroutine

  ! relative mouse mode while playing; released in menus, pause, outside levels, without focus
  subroutine update_grab()
    logical :: want
    integer(c_int) :: rc
    want = sdl_available .and. has_focus .and. .not. menuactive .and. .not. paused .and. &
         gamestate == GS_LEVEL .and. .not. demoplayback
    if (want .eqv. grabbed) return
    if (want) then
      rc = SDL_SetRelativeMouseMode(1)
    else
      rc = SDL_SetRelativeMouseMode(0)
    end if
    grabbed = want
  end subroutine

  ! ================= input =================

  integer function ev_u8(b, off)
    integer(int8), intent(in) :: b(0:55)
    integer, intent(in) :: off
    ev_u8 = iand(int(b(off)), 255)
  end function

  integer function ev_i32(b, off)
    integer(int8), intent(in) :: b(0:55)
    integer, intent(in) :: off
    ev_i32 = ior(ior(iand(int(b(off)), 255), ishft(iand(int(b(off+1)), 255), 8)), &
         ior(ishft(iand(int(b(off+2)), 255), 16), ishft(int(b(off+3)), 24)))
  end function

  ! SDL scancode / keycode -> Doom key code (0 = ignore)
  integer function translate_key(scan, sym)
    integer, intent(in) :: scan, sym
    integer :: k
    select case (scan)
    case (40, 88); k = KEY_ENTER            ! return, keypad enter
    case (41); k = KEY_ESCAPE
    case (42); k = KEY_BACKSPACE
    case (43); k = KEY_TAB
    case (57); k = KEY_CAPSLOCK
    case (58:67); k = KEY_F1 + (scan - 58)  ! F1..F10
    case (68); k = KEY_F11
    case (69); k = KEY_F12
    case (70); k = KEY_PRTSCR
    case (71); k = KEY_SCRLCK
    case (72); k = KEY_PAUSE
    case (73, 98); k = KEY_INS
    case (74, 95); k = KEY_HOME
    case (75, 97); k = KEY_PGUP
    case (76, 99); k = KEY_DEL
    case (77, 89); k = KEY_END
    case (78, 91); k = KEY_PGDN
    case (79, 94); k = KEY_RIGHTARROW
    case (80, 92); k = KEY_LEFTARROW
    case (81, 90); k = KEY_DOWNARROW
    case (82, 96); k = KEY_UPARROW
    case (84); k = iachar('/')
    case (85); k = iachar('*')
    case (86); k = KEY_MINUS
    case (87, 103); k = KEY_EQUALS
    case (93); k = iachar('5')
    case (224, 228); k = KEY_RCTRL
    case (225, 229); k = KEY_RSHIFT
    case (226, 230); k = KEY_RALT
    case default
      k = 0
      if (sym >= 32 .and. sym <= 126) then
        k = sym
        if (k >= iachar('A') .and. k <= iachar('Z')) k = k + 32
      end if
    end select
    translate_key = k
  end function

  integer function scale_mouse(d)
    integer, intent(in) :: d
    integer :: a
    a = abs(d)
    if (a > mouse_threshold) a = mouse_threshold + nint((a - mouse_threshold) * mouse_accel)
    scale_mouse = sign(a, d) * mouse_scale
  end function

  subroutine I_StartTic()
    integer(c_int64_t) :: evbuf(7)
    integer(int8) :: b(0:55)
    integer :: etype, k, btn, bit, dx, dy
    type(event_t) :: ev
    if (.not. sdl_available) return
    dx = 0; dy = 0
    do while (SDL_PollEvent(evbuf) /= 0)
      b = transfer(evbuf, b)
      etype = ev_i32(b, 0)
      select case (etype)
      case (SDL_QUIT_EV)
        i_quit_requested = .true.
      case (SDL_WINDOWEVENT)
        select case (ev_u8(b, 12))
        case (SDL_WINDOWEVENT_FOCUS_GAINED); has_focus = .true.
        case (SDL_WINDOWEVENT_FOCUS_LOST); has_focus = .false.
        end select
      case (SDL_KEYDOWN, SDL_KEYUP)
        k = translate_key(ev_i32(b, 16), ev_i32(b, 20))
        if (k /= 0) then
          ev = event_t()
          if (etype == SDL_KEYDOWN) then
            ev%type = EV_KEYDOWN
          else
            ev%type = EV_KEYUP
          end if
          ev%data1 = k
          call D_PostEvent(ev)
        end if
      case (SDL_MOUSEBUTTONDOWN, SDL_MOUSEBUTTONUP)
        btn = ev_u8(b, 16)
        select case (btn)
        case (1); bit = 1      ! left
        case (3); bit = 2      ! right
        case (2); bit = 4      ! middle
        case default; bit = 0
        end select
        if (bit /= 0) then
          if (etype == SDL_MOUSEBUTTONDOWN) then
            mouse_buttons = ior(mouse_buttons, bit)
          else
            mouse_buttons = iand(mouse_buttons, not(bit))
          end if
          ev = event_t(EV_MOUSE, mouse_buttons, 0, 0)
          call D_PostEvent(ev)
        end if
      case (SDL_MOUSEMOTION)
        if (grabbed) then
          dx = dx + ev_i32(b, 28)
          dy = dy + ev_i32(b, 32)
        end if
      end select
    end do
    if (dx /= 0 .or. dy /= 0) then
      ! right is positive x, forward (mouse pushed away = up on screen) is positive y
      ev = event_t(EV_MOUSE, mouse_buttons, scale_mouse(dx), scale_mouse(-dy))
      call D_PostEvent(ev)
    end if
    call update_grab()
  end subroutine

  ! ================= time =================

  integer function I_GetTime()
    integer(int64) :: now
    now = SDL_GetPerformanceCounter()
    if (.not. time_started) then
      time_freq = max(1_int64, SDL_GetPerformanceFrequency())
      time_base = now
      time_started = .true.
    end if
    I_GetTime = int((now - time_base) * 35_int64 / time_freq)
  end function

  integer(int64) function now_ms()
    integer :: dummy
    if (.not. time_started) dummy = I_GetTime()
    now_ms = (SDL_GetPerformanceCounter() - time_base) * 1000_int64 / time_freq
  end function

  subroutine I_Sleep(ms)
    integer, intent(in) :: ms
    if (ms > 0) call SDL_Delay(int(ms, c_int32_t))
  end subroutine

  ! ================= sound =================

  subroutine I_InitSound()
    type(sdl_audiospec) :: want, have
    snd_inited = .true.
    sound_available = .false.
    snd_last_ms = -1
    snd_target = snd_rate * 3 / 35          ! about 3 tics buffered
    if (SDL_InitSubSystem(SDL_INIT_AUDIO) /= 0) then
      write(*, '(a)') 'I_InitSound: SDL audio not available: ' // sdl_error()
      return
    end if
    want%freq = int(snd_rate, c_int)
    want%format = AUDIO_S16LSB
    want%channels = 2_c_int8_t
    want%silence = 0_c_int8_t
    want%samples = 512_c_int16_t
    want%padding = 0_c_int16_t
    want%size = 0
    want%callback = c_null_funptr
    want%userdata = c_null_ptr
    have = want
    audio_dev = SDL_OpenAudioDevice(c_null_ptr, 0, want, have, 0)
    if (audio_dev == 0) then
      write(*, '(a)') 'I_InitSound: cannot open audio device: ' // sdl_error()
      call SDL_QuitSubSystem(SDL_INIT_AUDIO)
      return
    end if
    sound_available = .true.
    call SDL_PauseAudioDevice(audio_dev, 0)
  end subroutine

  subroutine I_ShutdownSound()
    if (sound_available) then
      call SDL_CloseAudioDevice(audio_dev)
      call SDL_QuitSubSystem(SDL_INIT_AUDIO)
    end if
    sound_available = .false.
    audio_dev = 0
    snd_inited = .false.
  end subroutine

  ! Mix the active channels (chapter 11 §6) and queue enough to keep ~3 tics buffered.
  ! Channels that reach their end get ch_done; S_UpdateSounds frees them.
  ! Without an audio device the channels still advance with real time.
  subroutine I_UpdateSound()
    integer :: frames, queued, c, f, lv, rv, sep, vol, idx, base, n
    integer(int64) :: t
    real(8) :: pos, step, fr
    real :: s0, s1, s, gl, gr
    real, allocatable :: accl(:), accr(:)
    integer(c_int16_t), allocatable :: out(:)
    integer(c_int) :: rc
    if (.not. snd_inited) call I_InitSound()
    if (sound_available) then
      queued = int(iand(int(SDL_GetQueuedAudioSize(audio_dev), int64), int(z'FFFFFFFF', int64)) / 4)
      frames = snd_target - queued
    else
      t = now_ms()
      if (snd_last_ms < 0) snd_last_ms = t
      frames = int((t - snd_last_ms) * snd_rate / 1000)
      snd_last_ms = snd_last_ms + int(frames, int64) * 1000 / snd_rate
      frames = min(frames, snd_target)
    end if
    if (frames <= 0) return
    allocate(accl(frames), accr(frames))
    accl = 0; accr = 0
    do c = 0, MAXCHANNELS - 1
      if (ch_sfx(c) == 0 .or. ch_done(c)) cycle
      n = ch_len(c)
      if (n <= 0) then
        ch_done(c) = .true.
        cycle
      end if
      vol = max(0, min(127, ch_vol(c)))
      sep = max(0, min(254, ch_sep(c)))
      lv = (254 - sep) * vol / 127
      rv = sep * vol / 127
      ! sample -128..127 at lv/255 of full scale (32768)
      gl = real(lv) * 256.0 / 255.0
      gr = real(rv) * 256.0 / 255.0
      base = ch_lumppos(c)
      step = real(ch_rate(c), 8) / real(snd_rate, 8)
      pos = ch_pos(c)
      do f = 1, frames
        idx = int(pos)
        if (idx >= n) then
          ch_done(c) = .true.
          exit
        end if
        fr = pos - idx
        s0 = real(rd8(base + idx) - 128)
        if (idx + 1 < n) then
          s1 = real(rd8(base + idx + 1) - 128)
        else
          s1 = s0
        end if
        s = s0 + (s1 - s0) * real(fr)
        accl(f) = accl(f) + s * gl
        accr(f) = accr(f) + s * gr
        pos = pos + step
      end do
      ch_pos(c) = pos
      if (int(pos) >= n) ch_done(c) = .true.
    end do
    if (sound_available) then
      allocate(out(2 * frames))
      do f = 1, frames
        out(2*f - 1) = int(max(-32768.0, min(32767.0, accl(f))), c_int16_t)
        out(2*f) = int(max(-32768.0, min(32767.0, accr(f))), c_int16_t)
      end do
      rc = SDL_QueueAudio(audio_dev, out, int(4 * frames, c_int32_t))
    end if
  end subroutine
end module i_sdl
