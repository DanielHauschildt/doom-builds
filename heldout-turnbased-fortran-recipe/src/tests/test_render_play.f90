! Renderer + playsim: p_setuplevel, scripted tics (walk, turn, fire), pictures at some tics to FORTDOOM_RENDER_OUT
! (default /tmp/fortdoom_render). IWAD from FORTDOOM_IWAD (default freedoom2), map FORTDOOM_RENDER_EPMAP="1 1".
! Skips if the IWAD is missing.
program test_render_play
  use iso_fortran_env, only: int32, int64
  use m_defs
  use m_fixed
  use m_wad
  use m_data
  use m_deh
  use m_play
  use m_video
  use m_render
  implicit none
  character(len=512) :: path, home, outdir, em
  integer :: l, st, tic, ep, mp
  logical :: ex, ok

  call get_environment_variable('FORTDOOM_IWAD', path, l, st)
  if (st /= 0) then
    call get_environment_variable('HOME', home)
    path = trim(home) // '/spec/iwads/freedoom2.wad'
  end if
  inquire (file=trim(path), exist=ex)
  if (.not. ex) then
    write (*, '(a)') 'skipped (no IWAD)'
    stop
  end if
  call get_environment_variable('FORTDOOM_RENDER_OUT', outdir, l, st)
  if (st /= 0) outdir = '/tmp/fortdoom_render'
  call execute_command_line('mkdir -p ' // trim(outdir))
  ep = 1; mp = 1
  call get_environment_variable('FORTDOOM_RENDER_EPMAP', em, l, st)
  if (st == 0) read (em, *) ep, mp
  call init_texts()
  if (.not. w_addfile(trim(path))) error stop 1
  call d_identify(trim(path), '', '')
  call d_apply_version_patches(trim(path))
  call d_init_data()
  call r_init()
  playeringame = .false.
  playeringame(0) = .true.
  consoleplayer = 0
  displayplayer = 0
  gameskill = SK_HARD
  players(0)%playerstate = PST_REBORN
  gamestate = GS_LEVEL
  gameepisode = ep
  gamemap = mp
  call r_choosesky()
  call p_setuplevel(ep, mp)
  call r_setviewsize(10, 0)
  call r_executesetviewsize()
  do tic = 0, 400
    players(0)%cmd = ticcmd_t()
    select case (tic)
    case (0:59)
      players(0)%cmd%forwardmove = 25
    case (60:89)
      players(0)%cmd%angleturn = 640
      if (mod(tic, 8) < 4) players(0)%cmd%buttons = BT_ATTACK
    case (90:200)
      players(0)%cmd%forwardmove = 50
      if (mod(tic, 30) < 10) players(0)%cmd%buttons = BT_ATTACK
    case default
      players(0)%cmd%angleturn = -320
      if (mod(tic, 20) < 6) players(0)%cmd%buttons = BT_ATTACK
    end select
    call p_ticker()
    if (mod(tic, 40) == 0 .or. (tic >= 60 .and. tic <= 70)) then
      call r_renderplayerview(0)
      call v_write_ppm(trim(outdir) // '/play_' // itoa(tic) // '.ppm', ok)
    end if
  end do
  write (*, '(a)') 'test_render_play done'
end program test_render_play
