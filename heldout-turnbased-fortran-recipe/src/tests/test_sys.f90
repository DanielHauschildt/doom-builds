! System/sound test (headless): sound decisions of 11 §3 (draws, audibility, channels), mixing to /tmp/fortdoom_sfx.wav,
! a music render to /tmp/fortdoom_mus.wav, scripted input events, and (if SDL_VIDEODRIVER is set / a display exists) a window.
program test_sys
  use iso_fortran_env, only: int8, int16, int32, int64
  use m_defs
  use m_fixed
  use m_wad
  use m_data
  use m_deh
  use m_sound
  use m_video, only: screens
  use m_ui, only: event_t, EV_KEYDOWN, EV_KEYUP, EV_MOUSE
  use m_sys
  implicit none
  character(len=512) :: path, home
  logical :: ex, ok
  integer(int16), allocatable :: buf(:)
  integer :: i, before
  type(event_t) :: ev
  integer :: nfail = 0

  call get_environment_variable('HOME', home)
  path = trim(home) // '/spec/iwads/freedoom2.wad'
  inquire (file=trim(path), exist=ex)
  if (.not. ex) then
    write (*, '(a)') 'skipped (no IWAD)'
    stop
  end if
  call init_texts()
  if (.not. w_addfile(trim(path))) error stop 1
  call d_identify(trim(path), '', '')
  call d_apply_version_patches(trim(path))
  call d_init_data()
  call i_set_headless(.true.)

  ! ---- scripted input
  call write_script()
  call i_load_script('/tmp/fortdoom_script.txt', ok)
  call check(ok, 'script loaded')
  call i_set_script_tic(0); call i_get_events()
  call check(.not. i_pop_event(ev), 'nothing at tic 0')
  call i_set_script_tic(5); call i_get_events()
  call check(i_pop_event(ev) .and. ev%type == EV_KEYDOWN .and. ev%data1 == 119, 'keydown w at tic 5')
  call check(i_pop_event(ev) .and. ev%type == EV_MOUSE .and. ev%data2 == 7 .and. ev%data3 == -3, 'mousemove')
  call i_set_script_tic(9); call i_get_events()
  call check(i_pop_event(ev) .and. ev%type == EV_KEYUP, 'keyup at tic 9')
  call check(i_script_done(), 'script done')

  ! ---- sound decisions
  allocate(mobjs(3)); nummobjs = 3
  mobjs(1)%x = 0; mobjs(1)%y = 0; mobjs(1)%angle = 0
  mobjs(2)%x = 500 * 65536; mobjs(2)%y = 0
  mobjs(3)%x = 1300 * 65536; mobjs(3)%y = 0
  allocate(sectors(0:0)); sectors(0)%soundorg_x = 100 * 65536
  consoleplayer = 0; players(0)%mo = 1; gamemap = 1
  sfx_volume_set: block
    use m_ui, only: sfx_volume
    sfx_volume = 8
  end block sfx_volume_set
  call m_clearrandom()
  call s_init()
  call s_set_enabled(.true., .false.)
  call s_startsound(3, SFX_PISTOL)                 ! too far: nothing, no draw
  call check(rndindex == 0 .and. s_channels_busy() == 0, 'inaudible: no draw, no channel')
  call s_startsound(2, SFX_PISTOL)
  call check(rndindex == 1 .and. s_channels_busy() == 1, 'audible: one draw, one channel')
  call s_startsound(2, SFX_SHOTGN)                 ! same source: replaces
  call check(rndindex == 2 .and. s_channels_busy() == 1, 'same source replaced')
  call s_startsound(0, SFX_ITEMUP)                 ! no draw
  call check(rndindex == 2 .and. s_channels_busy() == 2, 'itemup: no draw')
  call s_startsound(1, SFX_OOF)                    ! listener
  call s_startsound_sector(0, SFX_DOROPN)
  call s_startsound_xy(0, 0, SFX_SWTCHN)
  call check(s_channels_busy() == 5, 'five channels')
  call s_stopsound(2)
  call check(s_channels_busy() == 4, 'stopsound')
  call s_updatesounds(1)

  ! ---- mixing to WAV
  call s_start_level()                              ! also starts D_RUNNIN (music off here)
  call s_stopsound(1)
  call s_startsound(0, SFX_PISTOL)
  allocate(buf(2 * 44100 * 2))
  call s_mix_render(buf(1:2*44100), 44100)
  call s_startsound(0, SFX_BAREXP)
  call s_startsound_sector(0, SFX_DOROPN)
  call s_mix_render(buf(2*44100+1:), 44100)
  call write_wav('/tmp/fortdoom_sfx.wav', buf, 2 * 44100)
  call check(maxval(abs(int(buf))) > 1000, 'sfx audible in output')

  ! ---- music
  call s_set_enabled(.false., .true.)
  call s_changemusic(MUS_RUNNIN + 1, .true.)
  deallocate(buf); allocate(buf(2 * 44100 * 12))
  call s_mix_render(buf, 44100 * 12)
  call write_wav('/tmp/fortdoom_mus.wav', buf, 12 * 44100)
  call check(maxval(abs(int(buf))) > 1000, 'music audible in output')

  ! ---- window (only if requested)
  call get_environment_variable('FORTDOOM_TEST_WINDOW', home, i)
  if (i > 0) then
    call i_set_headless(.false.)
    call i_init_graphics(2)
    screens(:, :, 0) = 4_int8
    call i_set_palette(0)
    call i_finish_update()
    call i_sleep_ms(300)
    ok = i_audio_open(44100)
    write (*, '(a,l1)') 'audio device open: ', ok
    call s_set_enabled(.true., .true.)
    call s_init()
    call s_startsound(0, SFX_BAREXP)
    call s_mix_and_queue(); call i_sleep_ms(50); call s_mix_and_queue()
    write (*, '(a,i0)') 'queued bytes: ', i_audio_queued_bytes()
    call i_get_events()
    write (*, '(a,l1)') 'window test done, quit requested: ', i_quit_requested()
    call i_quit()
  end if
  if (nfail == 0) write (*, '(a)') 'test_sys: all ok'
  if (nfail /= 0) error stop 1

contains
  subroutine check(c, msg)
    logical, intent(in) :: c
    character(len=*), intent(in) :: msg
    if (.not. c) then
      nfail = nfail + 1
      write (*, '(2a)') 'FAIL: ', msg
    end if
  end subroutine

  subroutine write_script()
    integer :: u
    open(newunit=u, file='/tmp/fortdoom_script.txt', status='replace')
    write (u, '(a)') '# test', '5 keydown 119', '5 mousemove 7 -3', '9 keyup 119'
    close (u)
  end subroutine

  subroutine write_wav(fname, d, nframes)
    character(len=*), intent(in) :: fname
    integer(int16), intent(in) :: d(:)
    integer, intent(in) :: nframes
    integer :: u, n
    n = nframes * 4
    open(newunit=u, file=fname, access='stream', form='unformatted', status='replace')
    write (u) 'RIFF', int(36 + n, int32), 'WAVE', 'fmt ', 16_int32, 1_int16, 2_int16, 44100_int32, 176400_int32, &
        4_int16, 16_int16, 'data', int(n, int32)
    write (u) d(1:2*nframes)
    close (u)
  end subroutine
end program test_sys
