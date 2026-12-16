! The window, keyboard, mouse and sound device, through the SDL2 library of the system
module window
  use state
  use util
  use, intrinsic :: iso_c_binding
  use, intrinsic :: iso_fortran_env, only: int16, error_unit
  implicit none
  private
  public :: win_open, win_close, win_poll, win_show, win_grab, win_ms, win_sleep, win_audio_waiting, win_audio

  interface
    integer(c_int) function sdl_init(flags) bind(c, name='SDL_Init')
      import; integer(c_int32_t), value :: flags
    end function
    integer(c_int) function sdl_initsub(flags) bind(c, name='SDL_InitSubSystem')
      import; integer(c_int32_t), value :: flags
    end function
    subroutine sdl_quit() bind(c, name='SDL_Quit')
    end subroutine
    type(c_ptr) function sdl_geterror() bind(c, name='SDL_GetError')
      import
    end function
    integer(c_int) function sdl_sethint(n, v) bind(c, name='SDL_SetHint')
      import; character(kind=c_char), intent(in) :: n(*), v(*)
    end function
    type(c_ptr) function sdl_createwindow(title, x, y, w, h, flags) bind(c, name='SDL_CreateWindow')
      import; character(kind=c_char), intent(in) :: title(*); integer(c_int), value :: x, y, w, h; integer(c_int32_t), value :: flags
    end function
    type(c_ptr) function sdl_createrenderer(win, idx, flags) bind(c, name='SDL_CreateRenderer')
      import; type(c_ptr), value :: win; integer(c_int), value :: idx; integer(c_int32_t), value :: flags
    end function
    type(c_ptr) function sdl_createtexture(r, fmt, acc, w, h) bind(c, name='SDL_CreateTexture')
      import; type(c_ptr), value :: r; integer(c_int32_t), value :: fmt; integer(c_int), value :: acc, w, h
    end function
    integer(c_int) function sdl_setlogical(r, w, h) bind(c, name='SDL_RenderSetLogicalSize')
      import; type(c_ptr), value :: r; integer(c_int), value :: w, h
    end function
    integer(c_int) function sdl_updatetexture(t, rect, px, pitch) bind(c, name='SDL_UpdateTexture')
      import; type(c_ptr), value :: t, rect; integer(c_int32_t), intent(in) :: px(*); integer(c_int), value :: pitch
    end function
    integer(c_int) function sdl_renderclear(r) bind(c, name='SDL_RenderClear')
      import; type(c_ptr), value :: r
    end function
    integer(c_int) function sdl_rendercopy(r, t, a, b) bind(c, name='SDL_RenderCopy')
      import; type(c_ptr), value :: r, t, a, b
    end function
    subroutine sdl_renderpresent(r) bind(c, name='SDL_RenderPresent')
      import; type(c_ptr), value :: r
    end subroutine
    integer(c_int) function sdl_pollevent(e) bind(c, name='SDL_PollEvent')
      import; integer(c_int32_t), intent(inout) :: e(*)
    end function
    integer(c_int) function sdl_relmouse(on) bind(c, name='SDL_SetRelativeMouseMode')
      import; integer(c_int), value :: on
    end function
    integer(c_int32_t) function sdl_getticks() bind(c, name='SDL_GetTicks')
      import
    end function
    subroutine sdl_delay(ms) bind(c, name='SDL_Delay')
      import; integer(c_int32_t), value :: ms
    end subroutine
    integer(c_int32_t) function sdl_openaudio(dev, capture, want, have, change) bind(c, name='SDL_OpenAudioDevice')
      import; type(c_ptr), value :: dev, have; integer(c_int), value :: capture, change; integer(c_int8_t), intent(in) :: want(*)
    end function
    subroutine sdl_pauseaudio(dev, on) bind(c, name='SDL_PauseAudioDevice')
      import; integer(c_int32_t), value :: dev; integer(c_int), value :: on
    end subroutine
    integer(c_int) function sdl_queueaudio(dev, buf, n) bind(c, name='SDL_QueueAudio')
      import; integer(c_int32_t), value :: dev, n; integer(c_int16_t), intent(in) :: buf(*)
    end function
    integer(c_int32_t) function sdl_queued(dev) bind(c, name='SDL_GetQueuedAudioSize')
      import; integer(c_int32_t), value :: dev
    end function
    integer(c_int) function sdl_setfullscreen(w, flags) bind(c, name='SDL_SetWindowFullscreen')
      import; type(c_ptr), value :: w; integer(c_int32_t), value :: flags
    end function
  end interface

  type(c_ptr), save :: win = c_null_ptr, ren = c_null_ptr, tex = c_null_ptr
  integer(c_int32_t), save :: dev = 0
  integer, save :: buttons = 0
  logical, save :: grabbed = .false., full = .false.
  integer(c_int32_t), parameter :: full_desktop = int(z'1001')

contains

  logical function win_open() result(ok)
    integer :: r, scale, p
    integer(c_int8_t) :: spec(64)
    ok = .false.
    if (sdl_init(int(z'20')) /= 0) then              ! video
      write (error_unit, '(a)') 'SDL2 finds no display'
      return
    end if
    r = sdl_sethint('SDL_RENDER_SCALE_QUALITY' // c_null_char, '0' // c_null_char)
    r = sdl_sethint('SDL_VIDEO_MINIMIZE_ON_FOCUS_LOSS' // c_null_char, '0' // c_null_char)
    scale = 3
    p = check_parm1('-scale')
    if (p > 0) scale = max(1, min(10, atoi(argv(p+1)%s)))
    full = has_parm('-fullscreen')
    win = sdl_createwindow('Noir DOOM' // c_null_char, int(z'2FFF0000'), int(z'2FFF0000'), 320*scale, 240*scale, &
      ior(int(z'20'), merge(full_desktop, 0, full)))
    if (.not. c_associated(win)) return
    ren = sdl_createrenderer(win, -1, 0)
    if (.not. c_associated(ren)) ren = sdl_createrenderer(win, -1, 1)
    if (.not. c_associated(ren)) return
    r = sdl_setlogical(ren, 1280, 960)
    tex = sdl_createtexture(ren, int(z'16362004'), 1, 320, 200)      ! ARGB8888, streaming
    if (.not. c_associated(tex)) return
    ok = .true.
    if (has_parm('-nosound') .or. has_parm('-nosfx')) return
    if (sdl_initsub(int(z'10')) /= 0) return         ! audio
    spec = 0_c_int8_t
    spec(1:4) = transfer(11025_c_int32_t, spec, 4)
    spec(5:6) = transfer(int(z'8010') - 65536, spec, 2)   ! signed 16 bits, lowest byte first
    spec(7) = 2_c_int8_t
    spec(9:10) = transfer(256_c_int16_t, spec, 2)
    dev = sdl_openaudio(c_null_ptr, 0, spec, c_null_ptr, 0)
    if (dev /= 0) call sdl_pauseaudio(dev, 0)
  end function

  subroutine win_close()
    if (.not. c_associated(win)) return
    if (grabbed) call win_grab(.false.)
    call sdl_quit()
    win = c_null_ptr
    dev = 0
  end subroutine

  ! The next report. False if nothing waits
  logical function win_poll(ev, quit, lost, wheel) result(got)
    type(event_t), intent(out) :: ev
    logical, intent(out) :: quit, lost
    integer, intent(out) :: wheel
    integer(c_int32_t) :: e(32)
    integer, save :: dx = 0, dy = 0
    integer :: k, b, r
    got = .false.; quit = .false.; lost = .false.; wheel = 0
    ev = event_t()
    do
      e = 0
      if (sdl_pollevent(e) == 0) exit
      select case (e(1))
      case (256)                                    ! window closed
        quit = .true.; got = .true.
        return
      case (512)                                    ! window event
        if (iand(e(4), 255) == 13) then             ! another window has the keyboard now
          lost = .true.; got = .true.; buttons = 0
          return
        end if
      case (768, 769)
        k = key_of(e(6))
        if (k == 0) cycle
        if (e(1) == 768 .and. k == key_enter .and. iand(iand(e(7), 65535), 768) /= 0) then    ! Alt+Enter
          if (iand(shiftr(e(4), 8), 255) == 0) then
            full = .not. full
            r = sdl_setfullscreen(win, merge(full_desktop, 0, full))
          end if
          cycle
        end if
        if (iand(shiftr(e(4), 8), 255) /= 0 .and. k >= 128) cycle    ! only letters and the like repeat
        ev%kind = merge(ev_down, ev_up, e(1) == 768)
        ev%a = k
        got = .true.
        return
      case (1024)
        dx = dx + e(8); dy = dy - e(9)
      case (1025, 1026)
        b = iand(e(5), 255)
        select case (b)
        case (1); b = 1
        case (2); b = 4
        case (3); b = 2
        case (4); b = 8
        case (5); b = 16
        case default; cycle
        end select
        if (e(1) == 1025) then
          buttons = ior(buttons, b)
        else
          buttons = iand(buttons, not(b))
        end if
        ev = event_t(ev_mouse, buttons, dx*4, dy*2)
        dx = 0; dy = 0
        got = .true.
        return
      case (1027)
        wheel = e(6); got = .true.
        return
      end select
    end do
    if (dx /= 0 .or. dy /= 0) then
      ev = event_t(ev_mouse, buttons, dx*4, dy*2)
      dx = 0; dy = 0
      got = .true.
    end if
  end function

  integer function key_of(s) result(k)
    integer, intent(in) :: s
    integer, parameter :: m = 1073741824
    k = 0
    if (s == 8) then
      k = key_backspace
    else if (s > 0 .and. s < 127) then
      k = s
    else if (s >= m + 58 .and. s <= m + 67) then
      k = key_f1 + s - m - 58
    else
      select case (s - m)
      case (68); k = key_f11
      case (69); k = key_f12
      case (72); k = key_pause
      case (79, 94); k = key_right
      case (80, 92); k = key_left
      case (81, 90); k = key_down
      case (82, 96); k = key_up
      case (86); k = 45
      case (87); k = 43
      case (88); k = key_enter
      case (84); k = 47
      case (85); k = 42
      case (224, 228); k = key_ctrl
      case (225, 229); k = key_shift
      case (226, 230); k = key_alt
      end select
    end if
  end function

  subroutine win_show(pic, rgb)
    integer, intent(in) :: pic(0:63999), rgb(0:2, 0:255)
    integer(c_int32_t) :: px(0:63999), c(0:255)
    integer :: i, r
    do i = 0, 255
      c(i) = ior(ior(int(z'FF000000'), shiftl(rgb(0, i), 16)), ior(shiftl(rgb(1, i), 8), rgb(2, i)))
    end do
    px = c(pic)
    r = sdl_updatetexture(tex, c_null_ptr, px, 1280)
    r = sdl_renderclear(ren)
    r = sdl_rendercopy(ren, tex, c_null_ptr, c_null_ptr)
    call sdl_renderpresent(ren)
  end subroutine

  subroutine win_grab(on)
    logical, intent(in) :: on
    integer :: r
    if (on .eqv. grabbed) return
    grabbed = on
    r = sdl_relmouse(merge(1, 0, on))
  end subroutine

  integer function win_ms()
    win_ms = sdl_getticks()
  end function
  subroutine win_sleep(ms)
    integer, intent(in) :: ms
    call sdl_delay(ms)
  end subroutine

  ! Sample frames that wait to be played, or -1 without a device
  integer function win_audio_waiting() result(n)
    n = -1
    if (dev /= 0) n = sdl_queued(dev)/4
  end function
  subroutine win_audio(buf)
    integer(int16), intent(in) :: buf(:)
    integer :: r
    r = sdl_queueaudio(dev, buf, 2*size(buf))
  end subroutine
end module window
