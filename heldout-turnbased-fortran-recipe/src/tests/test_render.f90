! Renderer test: loads maps of an IWAD (FORTDOOM_IWAD or ~/spec/iwads/freedoom2.wad), places the eye at the player 1
! start (and other spots), spawns map things as plain sprites (without the playsim), renders and writes PPM files
! to FORTDOOM_RENDER_OUT (default /tmp/fortdoom_render). Also times 200 frames. Skips if the IWAD is missing.
! Optional env FORTDOOM_RENDER_MAPS="MAP01 MAP02" (list of map lump names).
program test_render
  use iso_fortran_env, only: int32, int8, int64
  use m_defs
  use m_fixed
  use m_wad
  use m_data
  use m_deh
  use m_video
  use m_render
  implicit none
  character(len=512) :: path, home, outdir, maps
  integer :: l, st, i, k, pos
  logical :: ex
  integer(int64) :: t0, t1, rate
  character(len=8) :: mapname, name_g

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
  call init_texts()
  if (.not. w_addfile(trim(path))) error stop 1
  call d_identify(trim(path), '', '')
  call d_apply_version_patches(trim(path))
  call d_init_data()
  call r_init()
  call pools_reset()
  call get_environment_variable('FORTDOOM_RENDER_MAPS', maps, l, st)
  if (st /= 0) then
    if (gamemode == GM_COMMERCIAL) then
      maps = 'MAP01'
    else
      maps = 'E1M1'
    end if
  end if
  gameepisode = 1; gamemap = 1
  call r_choosesky()

  pos = 1
  do
    do while (pos <= len_trim(maps) .and. maps(pos:pos) == ' ')
      pos = pos + 1
    end do
    if (pos > len_trim(maps)) exit
    k = index(maps(pos:), ' ')
    if (k == 0) k = len_trim(maps(pos:)) + 1
    mapname = maps(pos:pos + k - 2)
    pos = pos + k
    call render_map(trim(mapname))
  end do

  ! timing: 200 frames of the last map at the start view
  call system_clock(t0, rate)
  do i = 1, 200
    call r_renderplayerview(0)
  end do
  call system_clock(t1)
  call r_screenshot(trim(outdir) // '/shot.bmp', ex)
  if (.not. ex) error stop 'screenshot failed'
  write (*, '(a,f8.3,a)') 'render: ', real(t1 - t0) / real(rate) / 200.0 * 1000.0, ' ms per frame'

contains

  subroutine render_map(name)
    character(len=*), intent(in) :: name
    integer(int32) :: lump, mo, s, a, sz, n, j
    logical :: ok
    lump = w_getnumforname(name)
    name_g = name
    if (name(1:3) == 'MAP') then
      read (name(4:5), *) gamemap
    else
      read (name(2:2), *) gameepisode
      read (name(4:4), *) gamemap
    end if
    call r_choosesky()
    call pools_reset()
    call d_loadmap(lump)
    call spawn_things()
    mo = mobj_alloc()
    players(0)%mo = mo
    playeringame(0) = .true.
    j = -1
    do i = 0, nummapthings - 1
      if (mapthings(i)%type == 1) j = i
    end do
    if (j < 0) j = 0
    call place(mo, shiftl(mapthings(j)%x, 16), shiftl(mapthings(j)%y, 16), ANG45 * (mapthings(j)%angle / 45))
    players(0)%psprites(0)%state = weaponinfo(WP_PISTOL)%readystate
    players(0)%psprites(0)%sx = FRACUNIT
    players(0)%psprites(0)%sy = 32 * FRACUNIT
    ! 4 directions at the start, default size
    do a = 0, 3
      mobjs(mo)%angle = mobjs(mo)%angle + ANG90 * merge(0, 1, a == 0)
      screens(:, :, 0) = 0
      call r_drawviewborder()
      call r_renderplayerview(0)
      call v_write_ppm(trim(outdir) // '/' // name // '_start' // itoa(a) // '.ppm', ok)
    end do
    ! full size, low detail, small view
    do sz = 1, 3
      select case (sz)
      case (1); call r_setviewsize(11, 0)
      case (2); call r_setviewsize(10, 1)
      case (3); call r_setviewsize(5, 0)
      end select
      call r_executesetviewsize()
      screens(:, :, 0) = 0
      call r_drawviewborder()
      call r_renderplayerview(0)
      call v_write_ppm(trim(outdir) // '/' // name // '_size' // itoa(sz) // '.ppm', ok)
    end do
    call r_setviewsize(10, 0)
    call r_executesetviewsize()
    ! a few other places: at other things, looking at the map center
    n = 0
    do i = 0, nummapthings - 1, max(1, nummapthings / 6)
      n = n + 1
      if (n > 6) exit
      call place(mo, shiftl(mapthings(i)%x, 16), shiftl(mapthings(i)%y, 16), ANG45 * (mapthings(i)%angle / 45))
      s = subsectors(mobjs(mo)%subsector)%sector
      call r_renderplayerview(0)
      call v_write_ppm(trim(outdir) // '/' // name // '_thing' // itoa(n) // '.ppm', ok)
    end do
    call place(mo, shiftl(mapthings(j)%x, 16), shiftl(mapthings(j)%y, 16), ANG45 * (mapthings(j)%angle / 45))
    call showcase(mo)
    write (*, '(a)') 'rendered ' // name
  end subroutine render_map

  !> players in 4 colors and a spectre in front of the eye; weapon shown as shadow (invisibility)
  subroutine showcase(mo)
    integer(int32), intent(in) :: mo
    integer(int32) :: k, id, s, t, x, y, d
    logical :: ok
    do k = 0, 4
      id = mobj_alloc()
      t = MT_PLAYER
      if (k == 4) t = MT_SPECTRE
      d = 96 * FRACUNIT
      x = mobjs(mo)%x + fixedmul(d, fcos(mobjs(mo)%angle)) + fixedmul((k - 2) * 24 * FRACUNIT, fsin(mobjs(mo)%angle))
      y = mobjs(mo)%y + fixedmul(d, fsin(mobjs(mo)%angle)) - fixedmul((k - 2) * 24 * FRACUNIT, fcos(mobjs(mo)%angle))
      mobjs(id)%x = x; mobjs(id)%y = y
      mobjs(id)%angle = mobjs(mo)%angle + ANG180
      mobjs(id)%sprite = states(mobjinfo(t)%seestate)%sprite
      mobjs(id)%frame = states(mobjinfo(t)%seestate)%frame
      mobjs(id)%flags = mobjinfo(t)%flags
      if (k >= 1 .and. k <= 3) mobjs(id)%flags = ior(mobjs(id)%flags, shiftl(k, MF_TRANSSHIFT))
      mobjs(id)%subsector = r_pointinsubsector(x, y)
      s = subsectors(mobjs(id)%subsector)%sector
      mobjs(id)%z = sectors(s)%floorheight
      mobjs(id)%snext = sectors(s)%thinglist
      sectors(s)%thinglist = id
    end do
    call r_renderplayerview(0)
    call v_write_ppm(trim(outdir) // '/' // trim(name_g) // '_show.ppm', ok)
    players(0)%powers(PW_INVISIBILITY) = 1000
    call r_renderplayerview(0)
    call v_write_ppm(trim(outdir) // '/' // trim(name_g) // '_showinv.ppm', ok)
    players(0)%powers(PW_INVISIBILITY) = 0
  end subroutine showcase

  subroutine place(mo, x, y, ang)
    integer(int32), intent(in) :: mo, x, y, ang
    integer(int32) :: s
    mobjs(mo)%x = x; mobjs(mo)%y = y; mobjs(mo)%angle = ang
    mobjs(mo)%subsector = r_pointinsubsector(x, y)
    s = subsectors(mobjs(mo)%subsector)%sector
    mobjs(mo)%z = sectors(s)%floorheight
    players(0)%viewz = sectors(s)%floorheight + 41 * FRACUNIT
  end subroutine place

  !> plain sprites for the map things (no playsim): spawn state picture, linked at the head of the sector list
  subroutine spawn_things()
    integer(int32) :: i, t, id, s, st
    do i = 0, nummapthings - 1
      if (mapthings(i)%type <= 4 .or. mapthings(i)%type == 11) cycle
      do t = 0, NUMMOBJTYPES - 1
        if (mobjinfo(t)%doomednum == mapthings(i)%type) exit
      end do
      if (t >= NUMMOBJTYPES) cycle
      id = mobj_alloc()
      st = mobjinfo(t)%spawnstate
      mobjs(id)%type = t
      mobjs(id)%x = shiftl(mapthings(i)%x, 16)
      mobjs(id)%y = shiftl(mapthings(i)%y, 16)
      mobjs(id)%angle = ANG45 * (mapthings(i)%angle / 45)
      mobjs(id)%sprite = states(st)%sprite
      mobjs(id)%frame = states(st)%frame
      mobjs(id)%flags = mobjinfo(t)%flags
      mobjs(id)%height = mobjinfo(t)%height
      mobjs(id)%subsector = r_pointinsubsector(mobjs(id)%x, mobjs(id)%y)
      s = subsectors(mobjs(id)%subsector)%sector
      if (iand(mobjs(id)%flags, MF_HANGS_FROM_CEILING) /= 0) then
        mobjs(id)%z = sectors(s)%ceilingheight - mobjs(id)%height
      else
        mobjs(id)%z = sectors(s)%floorheight
      end if
      mobjs(id)%snext = sectors(s)%thinglist
      sectors(s)%thinglist = id
    end do
  end subroutine spawn_things
end program test_render
