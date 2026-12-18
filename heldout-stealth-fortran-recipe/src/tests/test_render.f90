! Renderer test: loads an IWAD and a map, places the map's objects, renders views to PPM files.
! usage: test_render <iwad> <map> <outprefix> [view list file]
! Each line of the view list: x y angle_deg dz blocks detail fixedcm extralight shadowpick colorpick weapon invis
!   (x, y in map units; "start" for x uses the player-1 start; dz = eye above floor in units)
program test_render
  use doomdata
  use wad
  use rdata
  use mapload
  use render
  implicit none
  character(len=512) :: iwad, mapname, prefix, listfile, line
  integer :: n, u, ios, k, nviews
  real :: px, py, ang, dz
  integer :: blocks, detail, fcm, xl, shadowpick, colorpick, weapon, invis
  integer(int64) :: t0, t1, rate
  integer :: startx, starty, startang, mk
  real :: mdist, worst = 0.0

  call get_command_argument(1, iwad)
  call get_command_argument(2, mapname)
  call get_command_argument(3, prefix)
  call get_command_argument(4, listfile)
  call W_AddFile(trim(iwad))
  call init_tables()
  call R_InitTextureNames()
  call R_InitFlatsAndSprites()
  call R_Init()
  if (mapname(1:3) == 'MAP') then
    skytexture = R_TextureNumForName('SKY1')
  else
    skytexture = R_TextureNumForName('SKY' // mapname(2:2))
  end if
  call get_environment_variable('SKYTEX', line, status=ios)
  if (ios == 0) skytexture = R_TextureNumForName(trim(line))
  call P_LoadMapGeometry(W_GetNumForName(trim(mapname)))
  call spawn_things()
  cur_palette = 0
  playeringame(0) = .true.

  nviews = 0
  open(newunit=u, file=trim(listfile), status='old', action='read')
  do
    read(u, '(a)', iostat=ios) line
    if (ios /= 0) exit
    if (len_trim(line) == 0) cycle
    if (line(1:1) == '#') cycle
    if (line(1:5) == 'start') then
      line(1:5) = '     '
      read(line, *) ang, dz, blocks, detail, fcm, xl, shadowpick, colorpick, weapon, invis
      px = real(startx); py = real(starty)
      ang = ang + real(startang)
    else if (line(1:3) == 'mon') then
      ! mon k dist: eye 'dist' units in front of the k-th monster, looking at it
      line(1:3) = '   '
      read(line, *) mk, mdist, ang, dz, blocks, detail, fcm, xl, shadowpick, colorpick, weapon, invis
      call monster_view(mk, mdist, px, py, ang)
    else
      read(line, *) px, py, ang, dz, blocks, detail, fcm, xl, shadowpick, colorpick, weapon, invis
    end if
    nviews = nviews + 1
    call setup_view(px, py, ang, dz, blocks, detail, fcm, xl, shadowpick, colorpick, weapon, invis)
    screen = 0
    call R_RenderPlayerView(0)
    call I_WritePPM(trim(prefix) // '_' // itoa(nviews) // '.ppm')
    call system_clock(t0, rate)
    do k = 1, 50
      call R_RenderPlayerView(0)
    end do
    call system_clock(t1)
    worst = max(worst, real(t1 - t0) / real(rate) * 1000.0 / 50.0)
  end do
  close(u)
  write(*, '(a,f8.3,a)') 'slowest listed view: ', worst, ' ms per frame'

  ! timing: full-size high detail at the start
  call setup_view(real(startx), real(starty), real(startang), 41.0, 11, 0, 0, 0, 0, 0, 1, 0)
  n = 500
  call system_clock(t0, rate)
  do k = 1, n
    mobjs(players(0)%mo)%angle = mobjs(players(0)%mo)%angle + ANG45 / 16
    call R_RenderPlayerView(0)
  end do
  call system_clock(t1)
  write(*, '(a,f8.3,a)') 'average frame time 320x200: ', real(t1 - t0) / real(rate) * 1000.0 / n, ' ms'

contains

  subroutine monster_view(k, dist, px, py, ang)
    integer, intent(in) :: k
    real, intent(in) :: dist
    real, intent(out) :: px, py
    real, intent(inout) :: ang
    integer :: i, cnt
    real :: a
    cnt = 0
    do i = 1, nummobjs
      if (iand(mi_flags(mobjs(i)%type), 4194304) == 0) cycle
      cnt = cnt + 1
      if (cnt == k) exit
    end do
    if (i > nummobjs) i = 1
    a = real(ishft(mobjs(i)%angle, -19)) / 8192.0 * 360.0
    px = real(mobjs(i)%x) / 65536.0 + dist * cos(a * 3.14159265 / 180.0)
    py = real(mobjs(i)%y) / 65536.0 + dist * sin(a * 3.14159265 / 180.0)
    ang = ang + a + 180.0
    write(*, '(a,i0,a,i0,a,2f9.1)') 'monster ', k, ' type ', mobjs(i)%type, ' eye at ', px, py
  end subroutine

  integer function point_in_subsector(x, y)
    integer, intent(in) :: x, y
    integer :: nn, side, dx, dy, left, right
    if (numnodes == 0) then
      point_in_subsector = 0
      return
    end if
    nn = numnodes - 1
    do while (iand(nn, 32768) == 0)
      associate (nd => nodes(nn))
        if (nd%dx == 0) then
          if (x <= nd%x) then
            side = merge(1, 0, nd%dy > 0)
          else
            side = merge(1, 0, nd%dy < 0)
          end if
        else if (nd%dy == 0) then
          if (y <= nd%y) then
            side = merge(1, 0, nd%dx < 0)
          else
            side = merge(1, 0, nd%dx > 0)
          end if
        else
          dx = x - nd%x; dy = y - nd%y
          if (ieor(ieor(nd%dy, nd%dx), ieor(dx, dy)) < 0) then
            side = merge(1, 0, ieor(nd%dy, dx) < 0)
          else
            left = fixmul(shifta(nd%dy, 16), dx)
            right = fixmul(dy, shifta(nd%dx, 16))
            side = merge(0, 1, right < left)
          end if
        end if
        nn = nd%children(side)
      end associate
    end do
    point_in_subsector = iand(nn, 32767)
  end function

  subroutine link_mobj(i)
    integer, intent(in) :: i
    integer :: ss, s
    ss = point_in_subsector(mobjs(i)%x, mobjs(i)%y)
    s = subsectors(ss)%sector
    mobjs(i)%subsector = ss
    mobjs(i)%sector = s
    mobjs(i)%sprev = 0
    mobjs(i)%snext = sectors(s)%thinglist
    if (sectors(s)%thinglist /= 0) mobjs(sectors(s)%thinglist)%sprev = i
    sectors(s)%thinglist = i
  end subroutine

  subroutine unlink_mobj(i)
    integer, intent(in) :: i
    integer :: s
    s = mobjs(i)%sector
    if (mobjs(i)%snext /= 0) mobjs(mobjs(i)%snext)%sprev = mobjs(i)%sprev
    if (mobjs(i)%sprev /= 0) then
      mobjs(mobjs(i)%sprev)%snext = mobjs(i)%snext
    else
      sectors(s)%thinglist = mobjs(i)%snext
    end if
  end subroutine

  integer function new_mobj(t, x, y, a)
    integer, intent(in) :: t, x, y, a
    integer :: i, st
    nummobjs = nummobjs + 1
    i = nummobjs
    mobjs(i) = mobj_t()
    mobjs(i)%type = t
    mobjs(i)%x = x; mobjs(i)%y = y
    mobjs(i)%angle = a
    st = mi_spawnstate(t)
    mobjs(i)%state = st
    mobjs(i)%sprite = st_sprite(st)
    mobjs(i)%frame = st_frame(st)
    mobjs(i)%flags = mi_flags(t)
    mobjs(i)%height = mi_height(t)
    mobjs(i)%radius = mi_radius(t)
    call link_mobj(i)
    if (iand(mobjs(i)%flags, MF_HANGS_FROM_CEILING) /= 0) then
      mobjs(i)%z = sectors(mobjs(i)%sector)%ceilingheight - mobjs(i)%height
    else
      mobjs(i)%z = sectors(mobjs(i)%sector)%floorheight
    end if
    new_mobj = i
  end function

  subroutine spawn_things()
    integer :: i, t, k, opt, dn
    if (allocated(mobjs)) deallocate(mobjs)
    allocate(mobjs(nummapthings + 10))
    nummobjs = 0
    do i = 0, numsectors
      sectors(i)%thinglist = 0
    end do
    do i = 1, nummapthings
      dn = mapthings(4, i)
      opt = mapthings(5, i)
      if (dn == 1) then
        startx = mapthings(1, i); starty = mapthings(2, i); startang = mapthings(3, i)
        k = new_mobj(MT_PLAYER, startx * FRACUNIT, starty * FRACUNIT, ANG45 * (startang / 45))
        players(0)%mo = k
        mobjs(k)%player = 1
        cycle
      end if
      if (dn >= 2 .and. dn <= 4) cycle
      if (dn == 11) cycle
      if (iand(opt, 16) /= 0) cycle
      if (iand(opt, 4) == 0) cycle
      t = -1
      do k = 0, NUMMOBJTYPES - 1
        if (mi_doomednum(k) == dn) then
          t = k; exit
        end if
      end do
      if (t < 0) cycle
      k = new_mobj(t, mapthings(1, i) * FRACUNIT, mapthings(2, i) * FRACUNIT, ANG45 * (mapthings(3, i) / 45))
      if (iand(opt, 8) /= 0) mobjs(k)%flags = ior(mobjs(k)%flags, MF_AMBUSH)
    end do
  end subroutine

  ! nearest object (other than the player) in front of the eye, k-th by distance
  integer function pick_object(kth)
    integer, intent(in) :: kth
    integer :: i, j, best, bd, d, mo, cnt
    logical :: used(nummobjs)
    mo = players(0)%mo
    used = .false.
    best = 0
    do cnt = 1, kth
      best = 0; bd = MAXINT
      do i = 1, nummobjs
        if (i == mo .or. used(i)) cycle
        if (iand(mobjs(i)%flags, 4194304) == 0) cycle    ! monsters only
        j = R_PointToAngle2(mobjs(mo)%x, mobjs(mo)%y, mobjs(i)%x, mobjs(i)%y) - mobjs(mo)%angle
        if (ugt(j, ANG45) .and. ult(j, -ANG45)) cycle
        d = P_AproxDistance(mobjs(i)%x - mobjs(mo)%x, mobjs(i)%y - mobjs(mo)%y)
        if (d < bd) then
          bd = d; best = i
        end if
      end do
      if (best /= 0) used(best) = .true.
    end do
    pick_object = best
  end function

  subroutine setup_view(px, py, ang, dz, blocks, detail, fcm, xl, shadowpick, colorpick, weapon, invis)
    real, intent(in) :: px, py, ang, dz
    integer, intent(in) :: blocks, detail, fcm, xl, shadowpick, colorpick, weapon, invis
    integer :: mo, i
    mo = players(0)%mo
    call unlink_mobj(mo)
    mobjs(mo)%x = nint(px * 65536.0)
    mobjs(mo)%y = nint(py * 65536.0)
    mobjs(mo)%angle = wrap32(int(real(ang, 8) / 360.0d0 * 4294967296.0d0, int64))
    call link_mobj(mo)
    mobjs(mo)%z = sectors(mobjs(mo)%sector)%floorheight
    players(0)%viewz = mobjs(mo)%z + nint(dz * 65536.0)
    players(0)%fixedcolormap = fcm
    players(0)%extralight = xl
    players(0)%powers(PW_INVISIBILITY) = invis
    do i = 1, nummobjs
      mobjs(i)%flags = iand(mi_flags(mobjs(i)%type), not(MF_COLOR))
    end do
    if (shadowpick > 0) then
      i = pick_object(shadowpick)
      if (i > 0) mobjs(i)%flags = ior(mobjs(i)%flags, MF_SHADOWED)
    end if
    if (colorpick > 0) then
      i = pick_object(colorpick)
      if (i > 0) then
        mobjs(i)%type = MT_PLAYER
        mobjs(i)%sprite = st_sprite(mi_spawnstate(MT_PLAYER))
        mobjs(i)%frame = st_frame(mi_spawnstate(MT_PLAYER))
        mobjs(i)%flags = ior(mi_flags(MT_PLAYER), 67108864 * 3)
      end if
    end if
    players(0)%psp_state = 0
    if (weapon >= 100) then
      players(0)%psp_state(0) = wp_atkstate(weapon - 100)
      players(0)%psp_state(1) = wp_flashstate(weapon - 100)
    else if (weapon >= 0) then
      players(0)%psp_state(0) = wp_readystate(weapon)
    end if
    players(0)%psp_sx = FRACUNIT
    players(0)%psp_sy = 32 * FRACUNIT
    if (blocks /= screenblocks .or. detail /= detaillevel .or. setsizeneeded) then
      screenblocks = blocks; detaillevel = detail
      call R_SetViewSize(blocks, detail)
      call R_ExecuteSetViewSize()
    end if
  end subroutine
end program test_render
