! Loads freedoom2.wad (FORTDOOM_IWAD or ~/spec/iwads/freedoom2.wad) and prints/checks some data. Skips if missing.
program test_data
  use iso_fortran_env, only: int32, int8
  use m_defs
  use m_wad
  use m_data
  use m_deh
  use m_play
  implicit none
  character(len=512) :: path, home
  integer :: l, st, i, nf
  logical :: ex
  integer(int8) :: col(0:127)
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
  call init_texts()
  if (.not. w_addfile(trim(path))) error stop 1
  call d_identify(trim(path), '', '')
  call d_apply_version_patches(trim(path))
  call d_init_data()
  nf = 0
  if (gamemode /= GM_COMMERCIAL .or. gameversion /= GV_1_9) nf = nf + 1
  if (states(47)%tics /= 4 .or. states(48)%tics /= 3) nf = nf + 1
  if (states(185)%frame /= 32773 .or. states(689)%frame /= 32773) nf = nf + 1
  write (*, '(a)') 'NIGHTMARE: [' // get_text(TXT_ASK_NIGHTMARE) // ']'
  write (*, '(a)') 'startup CD-ROM unchanged: [' // get_text(TXT_STARTUP_CD_ROM) // ']'
  write (*, '(a)') 'quit Doom II 0: [' // get_text(TXT_QUIT_DOOM_II_0) // ']'
  write (*, '(a,i0,a,i0)') 'PLAY frames ', sprites(SPR_PLAY)%numframes, ' rotate(0) ', sprites(SPR_PLAY)%frames(0)%rotate
  i = r_texturenumforname('STARTAN3')
  write (*, '(a,i0,a,i0,a,i0,a,i0)') 'STARTAN3 ', i, ' w ', textures(i)%width, ' h ', textures(i)%height, &
     ' composite bytes ', textures(i)%compositesize
  call r_texcolumn_fill(i, 0, col)
  write (*, '(a,8i5)') 'col0 ', col(0:7)
  call p_setuplevel(1, 1)
  write (*, '(a,i0,a,i0,a,i0)') 'MAP01 sector0 center ', sectors(0)%soundorg_x / 65536, ',', sectors(0)%soundorg_y / 65536, &
     ' reject len ', rejectlumplen
  write (*, '(a,i0)') 'subsector at first thing: ', r_pointinsubsector(shiftl(mapthings(0)%x, 16), shiftl(mapthings(0)%y, 16))
  if (nf > 0) error stop 1
  write (*, '(a)') 'all ok'
end program test_data
