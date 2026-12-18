! Platform layer test: window, palette conversion, events, timing, sound mixing.
! Usage: test_sdl [wadfile] [seconds]
program test_sdl
  use iso_c_binding
  use doomdata
  use wad
  use rdata
  use sound
  use i_sdl
  implicit none
  interface
    integer(c_int) function SDL_RenderReadPixels(ren, rect, fmt, pix, pitch) bind(C, name='SDL_RenderReadPixels')
      import :: c_ptr, c_int, c_int32_t
      type(c_ptr), value :: ren, rect
      integer(c_int32_t), value :: fmt
      integer(c_int32_t), dimension(*) :: pix
      integer(c_int), value :: pitch
    end function
    integer(c_int) function SDL_PushEvent(ev) bind(C, name='SDL_PushEvent')
      import :: c_int, c_int64_t
      integer(c_int64_t), dimension(7) :: ev
    end function
  end interface
  character(len=512) :: wadname, arg
  integer :: seconds, t0, t, lasttic, nframes, x, y, i, nbad, r, g, b, c, played
  integer(c_int32_t), allocatable :: rb(:)
  integer(c_int32_t) :: want

  wadname = trim(get_home()) // '/spec/iwads/freedoom2.wad'
  if (command_argument_count() >= 1) call get_command_argument(1, wadname)
  seconds = 3
  if (command_argument_count() >= 2) then
    call get_command_argument(2, arg); read(arg, *) seconds
  end if
  call init_tables()
  call W_AddFile(trim(wadname))
  write(*, '(a,i0,a)') 'lumps: ', numlumps

  call S_Init()
  call I_InitGraphics('test_sdl')
  write(*, '(a,l1)') 'sdl_available = ', sdl_available
  call I_InitSound()
  write(*, '(a,l1)') 'sound_available = ', sound_available

  call draw_title()
  call I_FinishUpdate()
  ! verify the presented picture through the palette (2x scale)
  if (sdl_available) then
    allocate(rb(640 * 400))
    if (SDL_RenderReadPixels(sdl_renderer, c_null_ptr, int(z'16362004', c_int32_t), rb, 640 * 4) == 0) then
      nbad = 0
      do y = 0, 199, 7
        do x = 0, 319, 11
          c = iand(int(screen(y * 320 + x)), 255)
          call palette_rgb(cur_palette, c, r, g, b)
          want = int(ior(ishft(r, 16), ior(ishft(g, 8), b)), c_int32_t)
          if (iand(rb(2*y*640 + 2*x + 1), int(z'00FFFFFF', c_int32_t)) /= want) nbad = nbad + 1
        end do
      end do
      write(*, '(a,i0)') 'readback mismatches: ', nbad
    else
      write(*, '(a)') 'readback not supported'
    end if
  end if

  ! synthetic input: expect keydown 173 (up), keydown 97 ('A'->'a'), keyup 182 (left shift),
  ! mouse buttons 1 then 3 (left+right), motion (+5,-3) -> one mouse report 3 5 3, then quit
  if (sdl_available) then
    gamestate = GS_LEVEL
    call I_StartTic()
    call push_key(int(z'300'), 82, int(z'40000052'))
    call push_key(int(z'300'), 4, iachar('A'))
    call push_key(int(z'301'), 225, int(z'400000E1'))
    call push_button(1)
    call push_button(3)
    call push_motion(5, -3)
    call I_StartTic()
    do while (eventtail /= eventhead)
      write(*, '(a,4(1x,i0))') 'injected event', events(eventtail)%type, events(eventtail)%data1, &
           events(eventtail)%data2, events(eventtail)%data3
      eventtail = iand(eventtail + 1, 63)
    end do
    gamestate = GS_DEMOSCREEN
  end if

  t0 = I_GetTime()
  lasttic = t0
  nframes = 0
  played = 0
  do
    t = I_GetTime()
    if (t - t0 >= 35 * seconds .or. i_quit_requested) exit
    if (t == lasttic) then
      call I_Sleep(1)
      cycle
    end if
    lasttic = t
    call I_StartTic()
    do while (eventtail /= eventhead)
      write(*, '(a,4(1x,i0))') 'event', events(eventtail)%type, events(eventtail)%data1, &
           events(eventtail)%data2, events(eventtail)%data3
      eventtail = iand(eventtail + 1, 63)
    end do
    if (mod(t - t0, 35) == 1 .and. played < seconds) then
      call S_StartSound(0, sfx_pistol)
      played = played + 1
    end if
    if (t - t0 >= 35) then
      call draw_bars(t - t0)
      cur_palette = mod((t - t0) / 6, 14)
    end if
    call S_UpdateSounds()
    call I_UpdateSound()
    call I_FinishUpdate()
    nframes = nframes + 1
  end do
  write(*, '(a,i0,a,i0)') 'frames: ', nframes, '  tics: ', I_GetTime() - t0
  do i = 0, numChannels - 1
    if (ch_sfx(i) /= 0) write(*, '(a,i0,a,f10.1,a,i0,a,l1)') 'channel ', i, ' pos ', ch_pos(i), &
         ' len ', ch_len(i), ' done ', ch_done(i)
  end do
  call I_ShutdownSound()
  call I_ShutdownGraphics()
  write(*, '(a)') 'ok'
contains
  subroutine put32(b, off, v)
    integer(int8), intent(inout) :: b(0:55)
    integer, intent(in) :: off, v
    integer :: k
    do k = 0, 3
      b(off + k) = int(iand(ishft(v, -8 * k), 255), int8)
    end do
  end subroutine
  subroutine push(b)
    integer(int8), intent(in) :: b(0:55)
    integer(c_int64_t) :: e(7)
    e = transfer(b, e)
    if (SDL_PushEvent(e) < 0) write(*, '(a)') 'SDL_PushEvent failed'
  end subroutine
  subroutine push_key(typ, scan, sym)
    integer, intent(in) :: typ, scan, sym
    integer(int8) :: b(0:55)
    b = 0; call put32(b, 0, typ); call put32(b, 16, scan); call put32(b, 20, sym); call push(b)
  end subroutine
  subroutine push_button(btn)
    integer, intent(in) :: btn
    integer(int8) :: b(0:55)
    b = 0; call put32(b, 0, int(z'401')); b(16) = int(btn, int8); b(17) = 1_int8; call push(b)
  end subroutine
  subroutine push_motion(dx, dy)
    integer, intent(in) :: dx, dy
    integer(int8) :: b(0:55)
    b = 0; call put32(b, 0, int(z'400')); call put32(b, 28, dx); call put32(b, 32, dy); call push(b)
  end subroutine

  function get_home() result(h)
    character(len=256) :: h
    call get_environment_variable('HOME', h)
  end function

  subroutine draw_bars(phase)
    integer, intent(in) :: phase
    integer :: x, y
    do y = 0, SCREENHEIGHT - 1
      do x = 0, SCREENWIDTH - 1
        screen(y * SCREENWIDTH + x) = int(mod(x * 256 / SCREENWIDTH + y / 25 * 32 + phase, 256), int8)
      end do
    end do
  end subroutine

  ! draw the TITLEPIC patch (chapter 03 picture format) at 0,0
  subroutine draw_title()
    integer :: l, p, w, h, x, col, top, n, j, y
    screen = 0_int8
    l = W_CheckNumForName('TITLEPIC')
    if (l < 0) then
      call draw_bars(0); return
    end if
    p = lumppos(l)
    w = rd16(p); h = rd16(p + 2)
    do x = 0, min(w, SCREENWIDTH) - 1
      col = p + rd32(p + 8 + 4 * x)
      do
        top = rd8(col)
        if (top == 255) exit
        n = rd8(col + 1)
        do j = 0, n - 1
          y = top + j
          if (y < SCREENHEIGHT) screen(y * SCREENWIDTH + x) = wadbytes(col + 3 + j)
        end do
        col = col + n + 4
      end do
    end do
  end subroutine
end program test_sdl
