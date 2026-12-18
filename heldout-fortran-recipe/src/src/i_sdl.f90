! Platform layer on SDL2: window, keyboard, sound output. Only SDL2 functions are called through iso_c_binding.
module i_sdl_api
  use iso_c_binding
  implicit none
  integer(c_int32_t), parameter :: SDL_INIT_AUDIO = int(z'10'), SDL_INIT_VIDEO = int(z'20')
  integer(c_int), parameter :: SDL_WINDOWPOS_CENTERED = int(z'2FFF0000')
  integer(c_int32_t), parameter :: SDL_WINDOW_RESIZABLE = int(z'20')
  integer(c_int32_t), parameter :: SDL_PIXELFORMAT_RGB888 = int(z'16161804')
  integer(c_int), parameter :: SDL_TEXTUREACCESS_STREAMING = 1
  integer, parameter :: SDL_QUIT = int(z'100'), SDL_KEYDOWN = int(z'300'), SDL_KEYUP = int(z'301')
  integer, parameter :: SDL_MOUSEMOTION = int(z'400'), SDL_MOUSEBUTTONDOWN = int(z'401'), SDL_MOUSEBUTTONUP = int(z'402')
  integer(c_int16_t), parameter :: AUDIO_S16LSB = int(z'8010', c_int16_t)
  type, bind(c) :: sdl_audiospec
    integer(c_int) :: freq
    integer(c_int16_t) :: format
    integer(c_int8_t) :: channels, silence
    integer(c_int16_t) :: samples, padding
    integer(c_int32_t) :: size
    type(c_ptr) :: callback, userdata
  end type
  interface
    integer(c_int) function sdl_init(flags) bind(c, name='SDL_Init')
      import; integer(c_int32_t), value :: flags
    end function
    subroutine sdl_quit_f() bind(c, name='SDL_Quit')
    end subroutine
    type(c_ptr) function sdl_createwindow(title, x, y, w, h, flags) bind(c, name='SDL_CreateWindow')
      import; character(kind=c_char) :: title(*); integer(c_int), value :: x, y, w, h; integer(c_int32_t), value :: flags
    end function
    type(c_ptr) function sdl_createrenderer(win, idx, flags) bind(c, name='SDL_CreateRenderer')
      import; type(c_ptr), value :: win; integer(c_int), value :: idx; integer(c_int32_t), value :: flags
    end function
    integer(c_int) function sdl_rendersetlogicalsize(r, w, h) bind(c, name='SDL_RenderSetLogicalSize')
      import; type(c_ptr), value :: r; integer(c_int), value :: w, h
    end function
    type(c_ptr) function sdl_createtexture(r, fmt, acc, w, h) bind(c, name='SDL_CreateTexture')
      import; type(c_ptr), value :: r; integer(c_int32_t), value :: fmt; integer(c_int), value :: acc, w, h
    end function
    integer(c_int) function sdl_updatetexture(t, rect, pixels, pitch) bind(c, name='SDL_UpdateTexture')
      import; type(c_ptr), value :: t, rect; integer(c_int32_t) :: pixels(*); integer(c_int), value :: pitch
    end function
    integer(c_int) function sdl_renderclear(r) bind(c, name='SDL_RenderClear')
      import; type(c_ptr), value :: r
    end function
    integer(c_int) function sdl_rendercopy(r, t, src, dst) bind(c, name='SDL_RenderCopy')
      import; type(c_ptr), value :: r, t, src, dst
    end function
    subroutine sdl_renderpresent(r) bind(c, name='SDL_RenderPresent')
      import; type(c_ptr), value :: r
    end subroutine
    integer(c_int) function sdl_pollevent(ev) bind(c, name='SDL_PollEvent')
      import; integer(c_int8_t) :: ev(*)
    end function
    subroutine sdl_delay(ms) bind(c, name='SDL_Delay')
      import; integer(c_int32_t), value :: ms
    end subroutine
    integer(c_int32_t) function sdl_openaudiodevice(dev, iscapture, desired, obtained, allowed) &
        bind(c, name='SDL_OpenAudioDevice')
      import; type(c_ptr), value :: dev; integer(c_int), value :: iscapture, allowed
      type(sdl_audiospec) :: desired, obtained
    end function
    subroutine sdl_pauseaudiodevice(dev, pause_on) bind(c, name='SDL_PauseAudioDevice')
      import; integer(c_int32_t), value :: dev; integer(c_int), value :: pause_on
    end subroutine
    integer(c_int) function sdl_queueaudio(dev, data, length) bind(c, name='SDL_QueueAudio')
      import; integer(c_int32_t), value :: dev; integer(c_int16_t) :: data(*); integer(c_int32_t), value :: length
    end function
    integer(c_int32_t) function sdl_getqueuedaudiosize(dev) bind(c, name='SDL_GetQueuedAudioSize')
      import; integer(c_int32_t), value :: dev
    end function
    integer(c_int) function sdl_showcursor(toggle) bind(c, name='SDL_ShowCursor')
      import; integer(c_int), value :: toggle
    end function
  end interface
end module

module i_sdl_state
  use iso_c_binding
  implicit none
  type(c_ptr) :: win = c_null_ptr, ren = c_null_ptr, tex = c_null_ptr
  integer(c_int32_t) :: audiodev = 0
  integer :: audiorate = 44100
  logical :: video = .false., audio = .false.
  character(len=:), allocatable :: shotdir
  integer :: shotevery = 35, framecount = 0
  logical :: shots = .false.
end module

subroutine platform_init(nodraw)
  use iso_c_binding
  use i_sdl_api
  use i_sdl_state
  use d_args
  use m_sound, only: sound_on
  use ui, only: realtime_melt
  implicit none
  logical, intent(in) :: nodraw
  type(sdl_audiospec) :: want, have
  character(len=:), allocatable :: v
  integer :: n, scale
  if (has_value('-shotdir')) then
    shotdir = parm_value('-shotdir')
    shots = .true.
    if (has_value('-shotevery')) then
      v = parm_value('-shotevery'); read(v, *) n
      shotevery = n
    end if
  end if
  if (nodraw) return
  if (check_parm('-nowindow') == 0) then
    if (sdl_init(SDL_INIT_VIDEO) /= 0) then
      write(0, '(a)') 'SDL video could not start; going on without a window'
    else
      scale = 3
      win = sdl_createwindow('Fortrage' // c_null_char, SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED, &
        320 * scale, 240 * scale, SDL_WINDOW_RESIZABLE)
      if (c_associated(win)) ren = sdl_createrenderer(win, -1, 0)
      if (c_associated(ren)) then
        n = sdl_rendersetlogicalsize(ren, 320, 240)
        tex = sdl_createtexture(ren, SDL_PIXELFORMAT_RGB888, SDL_TEXTUREACCESS_STREAMING, 320, 200)
        video = c_associated(tex)
        n = sdl_showcursor(0)
      end if
      realtime_melt = video
    end if
  end if
  if (check_parm('-nosound') == 0 .and. check_parm('-nosfx') == 0) then
    if (sdl_init(SDL_INIT_AUDIO) == 0) then
      want%freq = audiorate; want%format = AUDIO_S16LSB; want%channels = 2_c_int8_t; want%silence = 0_c_int8_t
      want%samples = 512_c_int16_t; want%padding = 0_c_int16_t; want%size = 0
      want%callback = c_null_ptr; want%userdata = c_null_ptr
      audiodev = sdl_openaudiodevice(c_null_ptr, 0, want, have, 0)
      if (audiodev > 0) then
        audio = .true.
        call sdl_pauseaudiodevice(audiodev, 0)
      end if
    end if
  else
    sound_on = .false.
  end if
end subroutine

! translate an SDL key code to the key numbers of the game
integer function sdl_to_key(sym)
  use iso_c_binding
  implicit none
  integer(c_int32_t), intent(in) :: sym
  integer :: s
  s = int(sym)
  sdl_to_key = 0
  if (s == 8) then
    sdl_to_key = 127
  else if (s == 127) then
    sdl_to_key = 211
  else if (s >= 0 .and. s < 127) then
    sdl_to_key = s
    if (s >= 65 .and. s <= 90) sdl_to_key = s + 32
  else
    select case (s - int(z'40000000'))
    case (int(z'4F')); sdl_to_key = 174
    case (int(z'50')); sdl_to_key = 172
    case (int(z'51')); sdl_to_key = 175
    case (int(z'52')); sdl_to_key = 173
    case (int(z'3A'):int(z'43')); sdl_to_key = 187 + (s - int(z'4000003A'))
    case (int(z'44')); sdl_to_key = 215
    case (int(z'45')); sdl_to_key = 216
    case (int(z'E1'), int(z'E5')); sdl_to_key = 182
    case (int(z'E0'), int(z'E4')); sdl_to_key = 157
    case (int(z'E2'), int(z'E6')); sdl_to_key = 184
    case (int(z'48')); sdl_to_key = 255
    case (int(z'4A')); sdl_to_key = 199
    case (int(z'4D')); sdl_to_key = 207
    case (int(z'4B')); sdl_to_key = 201
    case (int(z'4E')); sdl_to_key = 209
    case (int(z'49')); sdl_to_key = 210
    case (int(z'58')); sdl_to_key = 13
    end select
  end if
end function

subroutine platform_poll()
  use iso_c_binding
  use i_sdl_api
  use i_sdl_state
  implicit none
  integer(c_int8_t) :: ev(0:63)
  integer :: t, k
  integer(c_int32_t) :: sym
  integer, external :: sdl_to_key
  external :: d_post_event, game_quit_request
  if (.not. video) return
  do while (sdl_pollevent(ev) /= 0)
    t = transfer(ev(0:3), t)
    select case (t)
    case (SDL_QUIT)
      call game_quit_request()
    case (SDL_KEYDOWN, SDL_KEYUP)
      if (t == SDL_KEYDOWN .and. ev(13) /= 0) cycle      ! key repeat
      sym = transfer(ev(20:23), sym)
      k = sdl_to_key(sym)
      if (k /= 0) then
        if (t == SDL_KEYDOWN) then
          call d_post_event(0, k)
        else
          call d_post_event(1, k)
        end if
      end if
    end select
  end do
end subroutine

subroutine platform_wait()
  use i_sdl_api
  use i_sdl_state
  implicit none
  call sdl_delay(1)
end subroutine

subroutine platform_shutdown()
  use i_sdl_api
  use i_sdl_state
  implicit none
  if (video .or. audio) call sdl_quit_f()
  video = .false.; audio = .false.
end subroutine

! mix the sound channels into the output queue (chapter 11 section 6.2)
subroutine platform_audio_update()
  use iso_c_binding
  use i_sdl_api
  use i_sdl_state
  use m_sound
  implicit none
  integer, parameter :: AHEAD = 2048
  integer(c_int16_t) :: out(0:2 * AHEAD - 1)
  integer :: mixl(0:AHEAD - 1), mixr(0:AHEAD - 1)
  integer :: queued, nframes, i, c, s, left, right, step, id, n, smp, r
  if (.not. audio) return
  queued = int(sdl_getqueuedaudiosize(audiodev)) / 4
  nframes = AHEAD - queued
  if (nframes <= 0) return
  mixl(0:nframes - 1) = 0; mixr(0:nframes - 1) = 0
  do c = 0, min(numchannels, MAXCHANNELS) - 1
    if (channels(c)%sfx == 0) cycle
    id = sfx_lumpid(channels(c)%sfx)
    if (.not. sfxcache(id)%valid) cycle
    n = size(sfxcache(id)%samples)
    left = ((254 - channels(c)%sep) * channels(c)%vol) / 127
    right = (channels(c)%sep * channels(c)%vol) / 127
    step = int((int(sfxcache(id)%rate, c_int64_t) * 65536_c_int64_t) / audiorate)
    do i = 0, nframes - 1
      if (channels(c)%pos >= n) exit
      smp = iand(int(sfxcache(id)%samples(channels(c)%pos + 1)), 255) - 128
      mixl(i) = mixl(i) + smp * left
      mixr(i) = mixr(i) + smp * right
      channels(c)%frac = channels(c)%frac + step
      channels(c)%pos = channels(c)%pos + shiftr(channels(c)%frac, 16)
      channels(c)%frac = iand(channels(c)%frac, 65535)
    end do
  end do
  do i = 0, nframes - 1
    s = mixl(i)
    s = max(-32768, min(32767, s))
    out(2 * i) = int(s, c_int16_t)
    s = mixr(i)
    s = max(-32768, min(32767, s))
    out(2 * i + 1) = int(s, c_int16_t)
  end do
  r = sdl_queueaudio(audiodev, out, int(nframes * 4, c_int32_t))
end subroutine

subroutine platform_present()
  use iso_c_binding
  use iso_fortran_env, only: int8, int32
  use i_sdl_api
  use i_sdl_state
  use ui
  implicit none
  integer(c_int32_t) :: rgb(0:63999)
  integer(int8) :: b(0:3*64000-1)
  integer :: i, u, r
  character(len=512) :: fn
  character(len=32) :: hdr
  framecount = framecount + 1
  if (.not. video .and. .not. shots) return
  call screen_to_rgb(rgb)
  if (video) then
    r = sdl_updatetexture(tex, c_null_ptr, rgb, 320 * 4)
    r = sdl_renderclear(ren)
    r = sdl_rendercopy(ren, tex, c_null_ptr, c_null_ptr)
    call sdl_renderpresent(ren)
  end if
  if (.not. shots) return
  if (mod(framecount, shotevery) /= 0) return
  do i = 0, 63999
    b(3*i) = int(iand(shiftr(rgb(i), 16), 255), int8)
    b(3*i+1) = int(iand(shiftr(rgb(i), 8), 255), int8)
    b(3*i+2) = int(iand(rgb(i), 255), int8)
  end do
  write(fn, '(a,a,i6.6,a)') shotdir, '/f', framecount, '.ppm'
  hdr = 'P6' // achar(10) // '320 200' // achar(10) // '255' // achar(10)
  open(newunit=u, file=trim(fn), access='stream', form='unformatted', status='replace')
  write(u) trim(hdr), b
  close(u)
end subroutine
