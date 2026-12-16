! SDL2 window, keyboard and sound device (the only place that calls a C library)
module m_window
  use iso_c_binding
  use m_menu
  implicit none
  logical, parameter :: have_window = .true.
  type, bind(c) :: audiospec_t
    integer(c_int) :: freq
    integer(c_int16_t) :: format
    integer(c_int8_t) :: channels, silence
    integer(c_int16_t) :: samples, padding
    integer(c_int32_t) :: size
    type(c_ptr) :: callback, userdata
  end type
  interface
    integer(c_int) function SDL_Init(flags) bind(c, name='SDL_Init')
      import; integer(c_int), value :: flags
    end function
    subroutine SDL_Quit() bind(c, name='SDL_Quit')
    end subroutine
    type(c_ptr) function SDL_CreateWindow(title, x, y, w, h, flags) bind(c, name='SDL_CreateWindow')
      import; character(kind=c_char), intent(in) :: title(*); integer(c_int), value :: x, y, w, h, flags
    end function
    type(c_ptr) function SDL_CreateRenderer(win, idx, flags) bind(c, name='SDL_CreateRenderer')
      import; type(c_ptr), value :: win; integer(c_int), value :: idx, flags
    end function
    type(c_ptr) function SDL_CreateTexture(ren, fmt, access, w, h) bind(c, name='SDL_CreateTexture')
      import; type(c_ptr), value :: ren; integer(c_int), value :: fmt, access, w, h
    end function
    integer(c_int) function SDL_RenderSetLogicalSize(ren, w, h) bind(c, name='SDL_RenderSetLogicalSize')
      import; type(c_ptr), value :: ren; integer(c_int), value :: w, h
    end function
    integer(c_int) function SDL_UpdateTexture(tex, rect, pixels, pitch) bind(c, name='SDL_UpdateTexture')
      import; type(c_ptr), value :: tex, rect; integer(c_int32_t), intent(in) :: pixels(*); integer(c_int), value :: pitch
    end function
    integer(c_int) function SDL_RenderClear(ren) bind(c, name='SDL_RenderClear')
      import; type(c_ptr), value :: ren
    end function
    integer(c_int) function SDL_RenderCopy(ren, tex, src, dst) bind(c, name='SDL_RenderCopy')
      import; type(c_ptr), value :: ren, tex, src, dst
    end function
    subroutine SDL_RenderPresent(ren) bind(c, name='SDL_RenderPresent')
      import; type(c_ptr), value :: ren
    end subroutine
    integer(c_int) function SDL_PollEvent(ev) bind(c, name='SDL_PollEvent')
      import; integer(c_int32_t), intent(out) :: ev(*)
    end function
    integer(c_int32_t) function SDL_GetTicks() bind(c, name='SDL_GetTicks')
      import
    end function
    subroutine SDL_Delay(ms) bind(c, name='SDL_Delay')
      import; integer(c_int32_t), value :: ms
    end subroutine
    integer(c_int) function SDL_OpenAudioDevice(dev, cap, want, have, allowed) bind(c, name='SDL_OpenAudioDevice')
      import; type(c_ptr), value :: dev, have; integer(c_int), value :: cap, allowed; type(audiospec_t), intent(in) :: want
    end function
    subroutine SDL_PauseAudioDevice(dev, p) bind(c, name='SDL_PauseAudioDevice')
      import; integer(c_int), value :: dev, p
    end subroutine
    integer(c_int) function SDL_QueueAudio(dev, buf, len) bind(c, name='SDL_QueueAudio')
      import; integer(c_int), value :: dev, len; integer(c_int16_t), intent(in) :: buf(*)
    end function
    integer(c_int) function SDL_GetQueuedAudioSize(dev) bind(c, name='SDL_GetQueuedAudioSize')
      import; integer(c_int), value :: dev
    end function
  end interface
  type(c_ptr), save :: ren=c_null_ptr, tex=c_null_ptr
  integer, save :: adev=0
contains
  ! returns false when no window can be opened
  logical function window_run(scale, maxtics, fullscreen_) result(ok)
    integer, intent(in) :: scale, maxtics
    logical, intent(in) :: fullscreen_
    type(c_ptr) :: win
    type(audiospec_t) :: want
    integer :: r, start, now, tics, due, flags
    integer(int64) :: n64
    ok = .false.
    if (SDL_Init(32) /= 0) return                           ! SDL_INIT_VIDEO
    flags = 32                                              ! RESIZABLE
    if (fullscreen_) flags = flags + 4097                   ! FULLSCREEN_DESKTOP
    win = SDL_CreateWindow('DOOM (Fortran)'//c_null_char, int(z'2FFF0000'), int(z'2FFF0000'), 320*scale, 240*scale, flags)
    if (.not. c_associated(win)) return
    ren = SDL_CreateRenderer(win, -1, 0)
    if (.not. c_associated(ren)) return
    tex = SDL_CreateTexture(ren, int(z'16362004'), 1, 320, 200)     ! ARGB8888, streaming
    r = SDL_RenderSetLogicalSize(ren, 320*scale, 240*scale)
    ok = .true.
    if (SDL_Init(16) == 0) then                             ! SDL_INIT_AUDIO
      want = audiospec_t(11025, int(z'8010', int16), 2_int8, 0_int8, 512_int16, 0_int16, 0, c_null_ptr, c_null_ptr)
      adev = SDL_OpenAudioDevice(c_null_ptr, 0, want, c_null_ptr, 0)
      if (adev > 0) then
        audio_on = .true.
        call SDL_PauseAudioDevice(adev, 0)
      end if
    end if
    start = SDL_GetTicks(); tics = 0
    do
      call events()
      if (quit_requested) exit
      now = SDL_GetTicks()
      n64 = int(now - start, int64)*35/1000
      due = int(n64) - tics
      if (due <= 0) then
        call SDL_Delay(2)
        cycle
      end if
      if (due > 5) then                                     ! machine too slow or paused: do not race
        tics = tics + due - 5; due = 5
      end if
      do while (due > 0)
        call run_tic()
        gametic = gametic + 1
        tics = tics + 1; due = due - 1
        call sound_tic()
        if (demo_finished .or. quit_requested .or. gametic >= maxtics) exit
      end do
      if (demo_finished .or. gametic >= maxtics) exit
      call D_Display()
      if (wiped) then
        call melt()
        start = SDL_GetTicks(); tics = 0
      else
        call present(screens(:,0))
      end if
    end do
    call SDL_Quit()
  end function

  subroutine sound_tic()
    integer(int16) :: buf(2,315)
    integer :: r
    call S_UpdateSounds()
    if (adev <= 0) return
    call S_Mix(buf, 315)
    if (SDL_GetQueuedAudioSize(adev) == 0) r = SDL_QueueAudio(adev, buf*0_int16, 1260)    ! small cushion
    if (SDL_GetQueuedAudioSize(adev) < 8*1260) r = SDL_QueueAudio(adev, buf, 1260)
  end subroutine

  subroutine present(scr)
    integer, intent(in) :: scr(0:63999)
    integer :: pal(0:767), rgb(0:255), i, r
    integer(c_int32_t) :: px(0:63999)
    call get_palette(pal, usegamma)
    do i = 0, 255
      rgb(i) = ior(int(z'FF000000'), pal(3*i)*65536 + pal(3*i+1)*256 + pal(3*i+2))
    end do
    px = rgb(scr)
    r = SDL_UpdateTexture(tex, c_null_ptr, px, 1280)
    r = SDL_RenderClear(ren)
    r = SDL_RenderCopy(ren, tex, c_null_ptr, c_null_ptr)
    call SDL_RenderPresent(ren)
  end subroutine

  ! screen melt: one step per 1/35 s
  subroutine melt()
    integer :: scr(0:63999), y(0:159), i, k, dy, next
    logical :: done
    y = melt_y(0:159)
    scr = startscreen
    next = SDL_GetTicks()
    do
      done = .true.
      do i = 0, 159
        if (y(i) < 0) then
          y(i) = y(i) + 1; done = .false.
        else if (y(i) < 200) then
          dy = merge(y(i) + 1, 8, y(i) < 16)
          y(i) = min(200, y(i) + dy); done = .false.
          do k = 0, 199
            if (k < y(i)) then
              scr(k*320+2*i:k*320+2*i+1) = screens(k*320+2*i:k*320+2*i+1, 0)
            else
              scr(k*320+2*i:k*320+2*i+1) = startscreen((k-y(i))*320+2*i:(k-y(i))*320+2*i+1)
            end if
          end do
        end if
      end do
      call present(scr)
      call events()
      if (done .or. quit_requested) exit
      next = next + 28
      i = next - SDL_GetTicks()
      if (i > 0) call SDL_Delay(i)
    end do
  end subroutine

  subroutine events()
    integer(c_int32_t) :: ev(32)
    integer :: k
    do while (SDL_PollEvent(ev) /= 0)
      select case (ev(1))
      case (int(z'100')); quit_requested = .true.
      case (int(z'300'), int(z'301'))
        k = doom_key(ev(6))
        if (k == 0) cycle
        if (ev(1) == int(z'300') .and. ibits(ev(4), 8, 8) /= 0 .and. .not. menuactive) cycle     ! auto-repeat
        call post_key(ev(1) == int(z'300'), k)
      end select
    end do
  end subroutine

  integer function doom_key(sym) result(k)
    integer, intent(in) :: sym
    integer :: s
    k = 0
    if (btest(sym, 30)) then
      s = iand(sym, 1023)
      select case (s)
      case (79); k = KEY_RIGHTARROW
      case (80); k = KEY_LEFTARROW
      case (81); k = KEY_DOWNARROW
      case (82); k = KEY_UPARROW
      case (58:67); k = KEY_F1 + s - 58
      case (68); k = KEY_F11
      case (69); k = KEY_F12
      case (72); k = KEY_PAUSE
      case (224, 228); k = KEY_RCTRL
      case (225, 229); k = KEY_RSHIFT
      case (226, 230); k = KEY_RALT
      case (88); k = KEY_ENTER
      end select
    else if (sym == 8) then
      k = KEY_BACKSPACE
    else if (sym > 0 .and. sym < 127) then
      k = sym
    end if
  end function
end module m_window
