! The window, keyboard, mouse and loudspeaker: calls of the system's SDL2 library.
module m_sdl
  use, intrinsic :: iso_c_binding
  use iso_fortran_env, only: int8, int16, int32, int64
  implicit none
  private
  public :: win_open, win_close, win_show, win_poll, win_millis, win_wait, win_grab, snd_open, snd_queue, snd_waiting, pref_path, win_title
  integer, parameter, public :: EV_NONE = 0, EV_KEYDOWN = 1, EV_KEYUP = 2, EV_QUIT = 3, EV_MOUSE = 4, EV_WHEEL = 5, EV_FOCUS = 6
  type(c_ptr) :: win = c_null_ptr, ren = c_null_ptr, tex(2) = c_null_ptr, big = c_null_ptr
  integer(c_int32_t) :: audio = 0
  integer(c_int32_t), allocatable, target :: px(:)
  integer :: texw(2) = [320, 640], texh(2) = [200, 400]
  type, bind(c) :: audiospec
    integer(c_int) :: freq
    integer(c_int16_t) :: format
    integer(c_int8_t) :: channels, silence
    integer(c_int16_t) :: samples, padding
    integer(c_int32_t) :: size
    type(c_funptr) :: callback
    type(c_ptr) :: userdata
  end type audiospec
  interface
    integer(c_int) function SDL_Init(f) bind(c, name='SDL_Init'); import; integer(c_int32_t), value :: f; end function
    subroutine SDL_Quit() bind(c, name='SDL_Quit'); end subroutine
    type(c_ptr) function SDL_CreateWindow(t, x, y, w, h, f) bind(c, name='SDL_CreateWindow'); import; character(kind=c_char) :: t(*); integer(c_int), value :: x, y, w, h; integer(c_int32_t), value :: f; end function
    subroutine SDL_SetWindowTitle(w, t) bind(c, name='SDL_SetWindowTitle'); import; type(c_ptr), value :: w; character(kind=c_char) :: t(*); end subroutine
    type(c_ptr) function SDL_CreateRenderer(w, i, f) bind(c, name='SDL_CreateRenderer'); import; type(c_ptr), value :: w; integer(c_int), value :: i; integer(c_int32_t), value :: f; end function
    type(c_ptr) function SDL_CreateTexture(r, f, a, w, h) bind(c, name='SDL_CreateTexture'); import; type(c_ptr), value :: r; integer(c_int32_t), value :: f; integer(c_int), value :: a, w, h; end function
    integer(c_int) function SDL_SetTextureScaleMode(t, m) bind(c, name='SDL_SetTextureScaleMode'); import; type(c_ptr), value :: t; integer(c_int), value :: m; end function
    integer(c_int) function SDL_UpdateTexture(t, r, p, n) bind(c, name='SDL_UpdateTexture'); import; type(c_ptr), value :: t, r, p; integer(c_int), value :: n; end function
    integer(c_int) function SDL_SetRenderTarget(r, t) bind(c, name='SDL_SetRenderTarget'); import; type(c_ptr), value :: r, t; end function
    integer(c_int) function SDL_RenderClear(r) bind(c, name='SDL_RenderClear'); import; type(c_ptr), value :: r; end function
    integer(c_int) function SDL_RenderCopy(r, t, a, b) bind(c, name='SDL_RenderCopy'); import; type(c_ptr), value :: r, t, a, b; end function
    subroutine SDL_RenderPresent(r) bind(c, name='SDL_RenderPresent'); import; type(c_ptr), value :: r; end subroutine
    integer(c_int) function SDL_RenderSetLogicalSize(r, w, h) bind(c, name='SDL_RenderSetLogicalSize'); import; type(c_ptr), value :: r; integer(c_int), value :: w, h; end function
    integer(c_int) function SDL_PollEvent(e) bind(c, name='SDL_PollEvent'); import; integer(c_int32_t) :: e(*); end function
    integer(c_int32_t) function SDL_GetTicks() bind(c, name='SDL_GetTicks'); import; end function
    subroutine SDL_Delay(ms) bind(c, name='SDL_Delay'); import; integer(c_int32_t), value :: ms; end subroutine
    integer(c_int) function SDL_SetRelativeMouseMode(e) bind(c, name='SDL_SetRelativeMouseMode'); import; integer(c_int), value :: e; end function
    integer(c_int32_t) function SDL_OpenAudioDevice(d, c, want, have, a) bind(c, name='SDL_OpenAudioDevice'); import; type(c_ptr), value :: d; integer(c_int), value :: c, a; type(audiospec) :: want, have; end function
    subroutine SDL_PauseAudioDevice(d, p) bind(c, name='SDL_PauseAudioDevice'); import; integer(c_int32_t), value :: d; integer(c_int), value :: p; end subroutine
    integer(c_int) function SDL_QueueAudio(d, p, n) bind(c, name='SDL_QueueAudio'); import; integer(c_int32_t), value :: d, n; integer(c_int16_t) :: p(*); end function
    integer(c_int32_t) function SDL_GetQueuedAudioSize(d) bind(c, name='SDL_GetQueuedAudioSize'); import; integer(c_int32_t), value :: d; end function
    type(c_ptr) function SDL_GetPrefPath(o, a) bind(c, name='SDL_GetPrefPath'); import; character(kind=c_char) :: o(*), a(*); end function
    integer(c_size_t) function SDL_strlen(s) bind(c, name='SDL_strlen'); import; type(c_ptr), value :: s; end function
  end interface
contains
  logical function win_open(full, sc)                      ! sc: window size in 320ths
    logical, intent(in) :: full
    integer, intent(in) :: sc
    integer(c_int32_t) :: f
    integer :: i
    win_open = .false.
    if (SDL_Init(int(z'31', c_int32_t)) /= 0) then; if (SDL_Init(int(z'20', c_int32_t)) /= 0) return; end if
    f = int(z'20', c_int32_t); if (full) f = ior(f, int(z'1001', c_int32_t))
    win = SDL_CreateWindow('DOOM: Paint'//c_null_char, int(z'2FFF0000', c_int), int(z'2FFF0000', c_int), int(320*sc, c_int), int(240*sc, c_int), f)
    if (.not. c_associated(win)) return
    ren = SDL_CreateRenderer(win, -1_c_int, 0_c_int32_t); if (.not. c_associated(ren)) return
    do i = 1, 2
      tex(i) = SDL_CreateTexture(ren, int(z'16362004', c_int32_t), 1_c_int, int(texw(i), c_int), int(texh(i), c_int))
      if (SDL_SetTextureScaleMode(tex(i), 0_c_int) /= 0) continue
    end do
    big = SDL_CreateTexture(ren, int(z'16362004', c_int32_t), 2_c_int, 1280_c_int, 1200_c_int)  ! enlarged sharply, then fitted smoothly
    if (c_associated(big)) then; if (SDL_SetTextureScaleMode(big, 1_c_int) /= 0) continue; end if
    if (SDL_RenderSetLogicalSize(ren, 1280_c_int, 960_c_int) /= 0) continue
    allocate (px(640*400)); win_open = .true.
  end function win_open
  subroutine win_title(t)
    character(len=*), intent(in) :: t
    call SDL_SetWindowTitle(win, trim(t)//c_null_char)
  end subroutine win_title
  subroutine win_close()
    call SDL_Quit()
  end subroutine win_close
  subroutine win_show(a, w, h, rgb)
    integer(int16), intent(in) :: a(0:639, 0:399)
    integer, intent(in) :: w, h, rgb(3, 0:255)
    integer(c_int32_t) :: c(0:255)
    integer :: x, y, k, t
    type(c_ptr) :: z
    do k = 0, 255; c(k) = ior(int(z'FF000000'), ior(shiftl(rgb(1, k), 16), ior(shiftl(rgb(2, k), 8), rgb(3, k)))); end do
    k = 0
    do y = 0, h-1; do x = 0, w-1; k = k + 1; px(k) = c(iand(int(a(x, y)), 255)); end do; end do
    t = merge(1, 2, w == 320); z = c_null_ptr
    if (SDL_UpdateTexture(tex(t), z, c_loc(px), int(4*w, c_int)) /= 0) continue
    if (c_associated(big)) then
      if (SDL_SetRenderTarget(ren, big) /= 0) continue
      if (SDL_RenderCopy(ren, tex(t), z, z) /= 0) continue
      if (SDL_SetRenderTarget(ren, z) /= 0) continue
      if (SDL_RenderClear(ren) /= 0) continue
      if (SDL_RenderCopy(ren, big, z, z) /= 0) continue
    else
      if (SDL_RenderClear(ren) /= 0) continue
      if (SDL_RenderCopy(ren, tex(t), z, z) /= 0) continue
    end if
    call SDL_RenderPresent(ren)
  end subroutine win_show
  ! the next event. a, b, c: key number and whether it repeats; or mouse buttons and movement to the right and up
  integer function win_poll(a, b, c)
    integer, intent(out) :: a, b, c
    integer(c_int32_t) :: e(0:31)
    integer, save :: buttons = 0
    integer :: n
    win_poll = EV_NONE; a = 0; b = 0; c = 0
    do while (SDL_PollEvent(e) /= 0)
      select case (e(0))
      case (int(z'100')); win_poll = EV_QUIT; return
      case (int(z'200'))
        n = iand(e(3), 255); if (n == 12 .or. n == 13) then; a = merge(1, 0, n == 12); buttons = 0; win_poll = EV_FOCUS; return; end if
      case (int(z'300'), int(z'301'))
        a = dosnum(int(e(4))); b = iand(shiftr(e(3), 8), 255); if (a == 0) cycle
        win_poll = merge(EV_KEYDOWN, EV_KEYUP, e(0) == int(z'300')); return
      case (int(z'400')); a = buttons; b = e(7); c = -e(8); win_poll = EV_MOUSE; return
      case (int(z'401'), int(z'402'))
        n = iand(e(4), 255)                                ! SDL: 1 left, 2 middle, 3 right. Here: 0 left, 1 right, 2 middle
        select case (n); case (1); n = 0; case (2); n = 2; case (3); n = 1; case default; n = min(n - 1, 7); end select
        if (e(0) == int(z'401')) then; buttons = ibset(buttons, n); else; buttons = ibclr(buttons, n); end if
        a = buttons; win_poll = EV_MOUSE; return
      case (int(z'403')); a = e(5); win_poll = EV_WHEEL; return
      end select
    end do
  end function win_poll
  pure integer function dosnum(s)                          ! SDL's number of a key -> the one of chapter 01 §8.1
    integer, intent(in) :: s
    integer, parameter :: t(4:99) = [30, 48, 46, 32, 18, 33, 34, 35, 23, 36, 37, 38, 50, 49, 24, 25, 16, 19, 31, 20, 22, 47, 17, 45, 21, 44, &
      2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 28, 1, 14, 15, 57, 12, 13, 26, 27, 43, 43, 39, 40, 41, 51, 52, 53, 58, &
      59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 87, 88, 126, 70, 69, 82, 71, 73, 83, 79, 81, 77, 75, 80, 72, 0, &
      53, 55, 74, 78, 28, 79, 80, 81, 75, 76, 77, 71, 72, 73, 82, 83]
    dosnum = 0
    if (s >= 4 .and. s <= 99) dosnum = t(s)
    select case (s)
    case (224, 228); dosnum = 29
    case (225, 229); dosnum = 54
    case (226, 230); dosnum = 56
    end select
  end function dosnum
  integer function win_millis()
    win_millis = SDL_GetTicks()
  end function win_millis
  subroutine win_wait(ms)
    integer, intent(in) :: ms
    call SDL_Delay(int(ms, c_int32_t))
  end subroutine win_wait
  subroutine win_grab(on)
    logical, intent(in) :: on
    integer, save :: last = -1
    if (merge(1, 0, on) == last) return
    last = merge(1, 0, on); if (SDL_SetRelativeMouseMode(int(last, c_int)) /= 0) continue
  end subroutine win_grab
  logical function snd_open()
    type(audiospec) :: w, h
    w%freq = 11025; w%format = int(z'8010', c_int16_t); w%channels = 2_c_int8_t; w%silence = 0_c_int8_t; w%samples = 256_c_int16_t; w%padding = 0_c_int16_t
    w%size = 0; w%callback = c_null_funptr; w%userdata = c_null_ptr; h = w
    audio = SDL_OpenAudioDevice(c_null_ptr, 0_c_int, w, h, 0_c_int)
    snd_open = audio /= 0; if (snd_open) call SDL_PauseAudioDevice(audio, 0_c_int)
  end function snd_open
  subroutine snd_queue(b, n)                               ! n pairs of samples
    integer, intent(in) :: n
    integer(int16), intent(in) :: b(2, n)
    integer(int16) :: t(2*n)
    if (audio == 0) return
    t = reshape(b, [2*n]); if (SDL_QueueAudio(audio, t, int(4*n, c_int32_t)) /= 0) continue
  end subroutine snd_queue
  integer function snd_waiting()                           ! pairs that are still to be played
    snd_waiting = 0; if (audio /= 0) snd_waiting = SDL_GetQueuedAudioSize(audio)/4
  end function snd_waiting
  function pref_path() result(r)                           ! the folder for settings and saved games
    character(len=:), allocatable :: r
    character(kind=c_char), pointer :: s(:)
    type(c_ptr) :: p
    integer :: n, i
    r = ''; p = SDL_GetPrefPath(''//c_null_char, 'doom-paint-fortran'//c_null_char); if (.not. c_associated(p)) return
    n = int(SDL_strlen(p)); call c_f_pointer(p, s, [n])
    do i = 1, n; r = r//s(i); end do
  end function pref_path
end module m_sdl
